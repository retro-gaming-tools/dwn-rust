//! How the game's picture is put in the window (user, 2026-12-19: "1 and a quick test with 2,
//! switchable via launcher row, also via hotkey in game"): the scaling and the vivid colours.
//!
//! The game draws 640 x 480 pixels in 16 bits (RGB565) and shows the top 432 rows. Scaling is the
//! window's size for them and the filter between the pixels. Both choices are kept here as the
//! player's (the launcher's rows, `--scaling=NAME`, `--vivid=NAME`, the hotkeys), which the
//! window reads on every frame, so a hotkey changes the picture at once. A debanding pass and a
//! CRT look were tried on this branch and removed again (user, 2026-12-20).

use std::sync::atomic::{AtomicU8, Ordering};

/// The window's use of the picture, as the launcher's row names them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// As large as fits with the shape kept, by an upscaler that follows the picture's edges and
    /// then sharpens (`fsr.rs`): crisp text and outlines. Only with OpenGL, else as Smooth.
    Enhanced,
    /// As large as fits, the pixels blended into each other (the first versions' only way).
    Smooth,
    /// As large as fits, the inside of each pixel kept flat and only its edge blended: crisp
    /// at a size that isn't a whole number of times the picture's.
    Sharp,
    /// A whole number of times the picture, never blended, with bars round it.
    Pixel,
}

/// The modes in the order the row and the hotkey step through them, the default first.
pub const MODES: [Mode; 4] = [Mode::Enhanced, Mode::Smooth, Mode::Sharp, Mode::Pixel];

/// User, 2026-12-23: "enhanced upscaling looks fine. make it the default". Smooth was it before.
/// Whatever it is, it fills the screen with the shape kept (user, 2026-12-19: Pixel-perfect "is
/// not full screen. we had fullscreen in correct aspect-ratio before ... that should be the
/// default"). A settings file that names a mode keeps it.
pub const DEFAULT: Mode = Mode::Enhanced;

/// What the shader does between two pixels (`u_filter` in `present.rs`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filter {
    Blend = 0,
    Flat = 1,
    Nearest = 2,
    /// `fsr.rs`; that shader isn't `present.rs`'s, which blends for this value.
    Edges = 3,
}

impl Mode {
    /// The name `settings.ini` and `--scaling=` use.
    pub fn name(self) -> &'static str {
        match self {
            Mode::Smooth => "smooth",
            Mode::Enhanced => "enhanced",
            Mode::Sharp => "sharp",
            Mode::Pixel => "pixel",
        }
    }

    /// The launcher's value text.
    pub fn label(self) -> &'static str {
        match self {
            Mode::Smooth => "Smooth",
            Mode::Enhanced => "Enhanced",
            Mode::Sharp => "Sharp",
            Mode::Pixel => "Pixel-perfect",
        }
    }

    pub fn from_name(text: &str) -> Option<Mode> {
        let text = text.trim();
        MODES.into_iter().find(|mode| mode.name().eq_ignore_ascii_case(text) || mode.label().eq_ignore_ascii_case(text))
    }

    /// The next mode, round; a `step` of 0 (Enter) is one on.
    pub fn after(self, step: i32) -> Mode {
        let at = MODES.iter().position(|mode| *mode == self).unwrap_or(0) as i32 + if step == 0 { 1 } else { step };
        MODES[at.rem_euclid(MODES.len() as i32) as usize]
    }
}

/// How much the colours are pushed (user, 2026-12-19: "is there any way to enhance the colors like
/// in the stonekeep port?", then "add it with three levels: off, light, strong"). Stonekeep
/// Recompiled's "Vivid color" pushes saturation 1.3 about the luma, then contrast 1.08 about the
/// middle grey (`present.frag` there, `docs/porting-notes.md`). Noir keeps the saturation and
/// drops the contrast (user, 2026-12-19: "with vivid colors strong the scenes are too dark, e.g.
/// the office"): the contrast pivots about 0.5, and Noir's scenes are mostly far below it (the
/// office's mean luma is 0.083), so it pulled 78% of that picture's pixels down and the mean to
/// 0.066 (`analysis/noir-graphics/vivid.py`); saturation alone leaves the brightness as it was.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vivid {
    Off,
    Light,
    Strong,
}

pub const VIVIDS: [Vivid; 3] = [Vivid::Off, Vivid::Light, Vivid::Strong];

impl Vivid {
    /// The name `settings.ini` and `--vivid=` use.
    pub fn name(self) -> &'static str {
        match self {
            Vivid::Off => "off",
            Vivid::Light => "light",
            Vivid::Strong => "strong",
        }
    }

    /// The launcher's value text.
    pub fn label(self) -> &'static str {
        match self {
            Vivid::Off => "Off",
            Vivid::Light => "Light",
            Vivid::Strong => "Strong",
        }
    }

    pub fn from_name(text: &str) -> Option<Vivid> {
        let text = text.trim();
        VIVIDS.into_iter().find(|vivid| vivid.name().eq_ignore_ascii_case(text) || vivid.label().eq_ignore_ascii_case(text))
    }

    /// The next level, round; a `step` of 0 (Enter) is one on.
    pub fn after(self, step: i32) -> Vivid {
        let at = VIVIDS.iter().position(|vivid| *vivid == self).unwrap_or(0) as i32 + if step == 0 { 1 } else { step };
        VIVIDS[at.rem_euclid(VIVIDS.len() as i32) as usize]
    }

    /// The saturation (1 keeps each colour's distance from grey) and the contrast (1 keeps each
    /// value's distance from the middle grey) the shader applies. The contrast stays 1 at every
    /// level: it darkened Noir's dark scenes.
    pub fn amounts(self) -> (f32, f32) {
        match self {
            Vivid::Off => (1.0, 1.0),
            Vivid::Light => (1.2, 1.0),
            Vivid::Strong => (1.4, 1.0),
        }
    }
}

/// An index into `MODES`; 0 is `DEFAULT` (a test keeps them together).
static MODE: AtomicU8 = AtomicU8::new(0);
/// An index into `VIVIDS`; 0 is Off.
static VIVID: AtomicU8 = AtomicU8::new(0);

/// The colour boost now.
pub fn vivid() -> Vivid {
    VIVIDS[VIVID.load(Ordering::Relaxed) as usize % VIVIDS.len()]
}

pub fn set_vivid(vivid: Vivid) {
    VIVID.store(VIVIDS.iter().position(|known| *known == vivid).unwrap_or(0) as u8, Ordering::Relaxed);
}

/// The scaling now.
pub fn mode() -> Mode {
    MODES[MODE.load(Ordering::Relaxed) as usize % MODES.len()]
}

pub fn set_mode(mode: Mode) {
    MODE.store(MODES.iter().position(|known| *known == mode).unwrap_or(0) as u8, Ordering::Relaxed);
}

/// Takes the choice the launcher (or a test) put in the environment, once the window opens.
pub fn from_environment() {
    if let Some(mode) = std::env::var("RECOMP_SCALING").ok().and_then(|text| Mode::from_name(&text)) {
        set_mode(mode);
    }
    if let Some(vivid) = std::env::var("RECOMP_VIVID").ok().and_then(|text| Vivid::from_name(&text)) {
        set_vivid(vivid);
    }
}

/// Where the picture is in a window of this size, for a picture of `shape` pixels: x, y, width
/// and height.
pub fn area(mode: Mode, window: (i32, i32), shape: (i32, i32)) -> (i32, i32, i32, i32) {
    match mode {
        Mode::Pixel => match whole_times(window, shape) {
            Some(times) => {
                let (width, height) = (shape.0 * times, shape.1 * times);
                ((window.0 - width) / 2, (window.1 - height) / 2, width, height)
            }
            // A window smaller than the picture: no whole number fits, so it's as large as fits.
            None => super::gl::letterbox(window, shape),
        },
        Mode::Smooth | Mode::Enhanced | Mode::Sharp => super::gl::letterbox(window, shape),
    }
}

/// How many whole times the picture fits in the window, if it does at all.
pub fn whole_times(window: (i32, i32), shape: (i32, i32)) -> Option<i32> {
    let times = (window.0 / shape.0.max(1)).min(window.1 / shape.1.max(1));
    (times >= 1).then_some(times)
}

/// What the shader does between pixels in a window of this size.
pub fn filter(mode: Mode, window: (i32, i32), shape: (i32, i32)) -> Filter {
    match mode {
        Mode::Smooth => Filter::Blend,
        // It only makes pictures larger.
        Mode::Enhanced if whole_times(window, shape).is_some() => Filter::Edges,
        Mode::Enhanced => Filter::Blend,
        Mode::Sharp => Filter::Flat,
        Mode::Pixel if whole_times(window, shape).is_some() => Filter::Nearest,
        Mode::Pixel => Filter::Flat,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHAPE: (i32, i32) = (640, 432);

    #[test]
    fn the_modes_are_told_by_name_and_by_label() {
        for mode in MODES {
            assert_eq!(Mode::from_name(mode.name()), Some(mode));
            assert_eq!(Mode::from_name(mode.label()), Some(mode));
        }
        assert_eq!(Mode::from_name(" SHARP "), Some(Mode::Sharp));
        assert_eq!(Mode::from_name("pixel-perfect"), Some(Mode::Pixel));
        assert_eq!(Mode::from_name("blurry"), None);
        assert_eq!(Mode::from_name(""), None);
    }

    #[test]
    fn the_row_steps_round_in_both_directions() {
        assert_eq!(Mode::Enhanced.after(0), Mode::Smooth);
        assert_eq!(Mode::Enhanced.after(1), Mode::Smooth);
        assert_eq!(Mode::Smooth.after(1), Mode::Sharp);
        assert_eq!(Mode::Sharp.after(1), Mode::Pixel);
        assert_eq!(Mode::Pixel.after(1), Mode::Enhanced);
        assert_eq!(Mode::Enhanced.after(-1), Mode::Pixel);
        let mut mode = Mode::Smooth;
        for _ in 0..MODES.len() {
            mode = mode.after(1);
        }
        assert_eq!(mode, Mode::Smooth);
    }

    #[test]
    fn the_enhanced_mode_is_the_default_and_the_first_of_the_row() {
        // The largest picture that fits, shape kept; the static starts at index 0.
        assert_eq!(DEFAULT, Mode::Enhanced);
        assert_eq!(area(DEFAULT, (1920, 1080), SHAPE), (160, 0, 1600, 1080));
        assert_eq!(MODES[0], DEFAULT);
        assert_eq!(MODES.iter().filter(|mode| **mode == DEFAULT).count(), 1);
        assert_eq!(Mode::from_name(DEFAULT.name()), Some(DEFAULT));
    }

    #[test]
    fn smooth_and_sharp_fill_the_shape_and_never_stretch_it() {
        for mode in [Mode::Smooth, Mode::Enhanced, Mode::Sharp] {
            assert_eq!(area(mode, (1920, 1080), SHAPE), (160, 0, 1600, 1080));
            assert_eq!(area(mode, (1280, 864), SHAPE), (0, 0, 1280, 864));
        }
        // Whatever the window's shape, the picture keeps its own: a wide window gets side bars,
        // a tall one bars above and below.
        assert_eq!(area(Mode::Smooth, (2560, 1080), SHAPE), (480, 0, 1600, 1080));
        assert_eq!(area(Mode::Smooth, (1280, 1200), SHAPE), (0, 168, 1280, 864));
    }

    #[test]
    fn the_fill_window_mode_is_gone() {
        // Earlier builds of this branch offered it; a settings file that names it is ignored.
        assert_eq!(Mode::from_name("fill"), None);
        assert_eq!(Mode::from_name("Fill window"), None);
        assert_eq!(MODES.len(), 4);
    }

    #[test]
    fn pixel_perfect_takes_whole_steps_and_centres_with_bars() {
        // 1080p: the height holds 2.5 times 432, so twice: 1280 x 864.
        assert_eq!(area(Mode::Pixel, (1920, 1080), SHAPE), (320, 108, 1280, 864));
        // 1440p: 3.33 times: three times, 1920 x 1296.
        assert_eq!(area(Mode::Pixel, (2560, 1440), SHAPE), (320, 72, 1920, 1296));
        // 4K: five times.
        assert_eq!(area(Mode::Pixel, (3840, 2160), SHAPE), (320, 0, 3200, 2160));
        // The window of the first start fits twice exactly.
        assert_eq!(area(Mode::Pixel, (1280, 864), SHAPE), (0, 0, 1280, 864));
        assert_eq!(filter(Mode::Pixel, (1920, 1080), SHAPE), Filter::Nearest);
    }

    #[test]
    fn pixel_perfect_in_a_small_window_is_sharp_and_as_large_as_fits() {
        assert_eq!(whole_times((600, 400), SHAPE), None);
        assert_eq!(area(Mode::Pixel, (600, 400), SHAPE), super::super::gl::letterbox((600, 400), SHAPE));
        assert_eq!(filter(Mode::Pixel, (600, 400), SHAPE), Filter::Flat);
        // A wide window too short for one step.
        assert_eq!(whole_times((2000, 431), SHAPE), None);
    }

    #[test]
    fn each_mode_has_its_filter() {
        assert_eq!(filter(Mode::Smooth, (1920, 1080), SHAPE), Filter::Blend);
        assert_eq!(filter(Mode::Sharp, (1920, 1080), SHAPE), Filter::Flat);
        assert_eq!(filter(Mode::Enhanced, (1920, 1080), SHAPE), Filter::Edges);
        assert_eq!(filter(Mode::Enhanced, (640, 432), SHAPE), Filter::Edges);
        // An upscaler has nothing to do in a window smaller than the picture.
        assert_eq!(filter(Mode::Enhanced, (600, 400), SHAPE), Filter::Blend);
    }

    #[test]
    fn the_vivid_levels_step_round_and_never_darken_a_dark_scene() {
        assert_eq!(VIVIDS[0], Vivid::Off);
        assert_eq!(Vivid::Off.after(0), Vivid::Light);
        assert_eq!(Vivid::Light.after(1), Vivid::Strong);
        assert_eq!(Vivid::Strong.after(1), Vivid::Off);
        assert_eq!(Vivid::Off.after(-1), Vivid::Strong);
        for vivid in VIVIDS {
            assert_eq!(Vivid::from_name(vivid.name()), Some(vivid));
            assert_eq!(Vivid::from_name(vivid.label()), Some(vivid));
        }
        assert_eq!(Vivid::from_name("loud"), None);
        // Off changes nothing; Light and Strong push only the saturation, more each. The contrast
        // is 1 at every level: about the middle grey it pulled a dark scene's pixels down (the
        // office's mean brightness fell by a fifth with 1.08; the user's "too dark").
        assert_eq!(Vivid::Off.amounts(), (1.0, 1.0));
        let (light, strong) = (Vivid::Light.amounts(), Vivid::Strong.amounts());
        assert!(light.0 > 1.0 && light.0 < strong.0);
        for vivid in VIVIDS {
            assert_eq!(vivid.amounts().1, 1.0, "{vivid:?}");
        }
    }

    #[test]
    fn the_environment_sets_both_choices() {
        std::env::set_var("RECOMP_SCALING", "sharp");
        std::env::set_var("RECOMP_VIVID", "strong");
        from_environment();
        assert_eq!((mode(), vivid()), (Mode::Sharp, Vivid::Strong));
        std::env::set_var("RECOMP_SCALING", "nonsense");
        std::env::set_var("RECOMP_VIVID", "nonsense");
        from_environment();
        // A name that isn't one leaves the choice as it was.
        assert_eq!((mode(), vivid()), (Mode::Sharp, Vivid::Strong));
        std::env::set_var("RECOMP_VIVID", "off");
        from_environment();
        assert_eq!(vivid(), Vivid::Off);
        std::env::remove_var("RECOMP_SCALING");
        std::env::remove_var("RECOMP_VIVID");
        set_mode(DEFAULT);
    }
}

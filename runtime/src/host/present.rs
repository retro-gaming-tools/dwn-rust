//! The shader that puts the game's picture in the window: the scaling's filter between pixels, and
//! the vivid colours (`scaling.rs` holds the choices). The *Enhanced* scaling has its own shaders
//! (`fsr.rs`).

use crate::host::fsr::Fsr;
use crate::host::gl::{self, Gl, COVER_VERTEX};
use crate::host::scaling::Filter;

/// The vivid colours, for every shader that draws the picture to the window.
macro_rules! vivid_glsl {
    () => {
        "// Saturation and contrast of the vivid colours; 1.0 and 1.0 change nothing.
uniform vec2 u_vivid;
// The vivid colours (after Stonekeep Recompiled's): each colour moves away from the grey of the
// same brightness (the luma, Rec. 601 weights), then every value away from the middle grey. Noir
// asks for the saturation only (the contrast is 1.0 at every level, so it changes nothing): about
// the middle grey it darkened the game's dark scenes.
vec3 vivid(vec3 color) {
    float luma = dot(color, vec3(0.299, 0.587, 0.114));
    color = mix(vec3(luma), color, u_vivid.x);
    return clamp((color - 0.5) * u_vivid.y + 0.5, 0.0, 1.0);
}
"
    };
}
pub(super) use vivid_glsl;

/// Reads the picture at the window's pixels. `u_view` is the part shown, in the texture's pixels;
/// `u_scale` is the window's pixels for one of the picture's.
const FILTER_FRAGMENT: &str = concat!(
    "#version 330 core
uniform sampler2D u_picture;
uniform vec2 u_texels;
uniform vec2 u_view;
uniform vec2 u_scale;
uniform int u_filter;
in vec2 v_at;
out vec4 o_color;
",
    vivid_glsl!(),
    "void main() {
    vec2 texel = v_at * u_view;
    vec2 at = texel;
    if (u_filter == 2) {
        // Whole pixels only.
        at = floor(texel) + 0.5;
    } else if (u_filter == 1) {
        // The inside of a pixel stays flat; only a band as wide as one window pixel is blended.
        vec2 scale = max(u_scale, vec2(1.0));
        vec2 range = 0.5 - 0.5 / scale;
        vec2 away = fract(texel) - 0.5;
        at = floor(texel) + 0.5 + (away - clamp(away, -range, range)) * scale;
    }
    vec3 color = texture(u_picture, at / u_texels).rgb;
    if (u_vivid != vec2(1.0)) {
        color = vivid(color);
    }
    o_color = vec4(color, 1.0);
}
"
);

/// The program and the vertex array it draws with.
pub struct Present {
    filter: u32,
    array: u32,
    /// The *Enhanced* scaling. None if this driver won't have it, and it looks like Smooth then.
    fsr: Option<Fsr>,
}

impl Present {
    pub fn new(gl: &Gl) -> Result<Present, String> {
        let filter = gl.program(COVER_VERTEX, FILTER_FRAGMENT, &[])?;
        let mut array = 0;
        unsafe {
            (gl.gen_vertex_arrays)(1, &mut array);
        }
        let fsr = match Fsr::new(gl) {
            Ok(fsr) => Some(fsr),
            Err(problem) => {
                crate::runlog::say(&format!("the Enhanced scaling looks like Smooth here: {problem}"));
                None
            }
        };
        Ok(Present { filter, array, fsr })
    }

    /// Draws the top `view` rows of a texture of `texels` pixels to `area` of the window (x, y,
    /// width and height in its pixels), with this filter between pixels, after the colours are
    /// pushed by `vivid` (saturation and contrast, `scaling::Vivid::amounts`).
    pub fn draw(&mut self, gl: &Gl, texture: u32, texels: (i32, i32), view: (f32, f32), area: (i32, i32, i32, i32), filter: Filter, vivid: (f32, f32)) {
        unsafe {
            (gl.bind_vertex_array)(self.array);
            (gl.active_texture)(gl::TEXTURE0);
            (gl.disable)(gl::DEPTH_TEST);
            (gl.disable)(gl::SCISSOR_TEST);
            (gl.color_mask)(1, 1, 1, 1);
            (gl.depth_mask)(0);
            if filter == Filter::Edges {
                if let Some(fsr) = self.fsr.as_mut() {
                    if fsr.draw(gl, texture, view, area, vivid) {
                        return;
                    }
                }
            }
            let (x, y, width, height) = area;
            (gl.viewport)(x, y, width, height);
            (gl.use_program)(self.filter);
            (gl.uniform_1i)(gl.uniform(self.filter, c"u_turn"), 1);
            (gl.uniform_2f)(gl.uniform(self.filter, c"u_texels"), texels.0 as f32, texels.1 as f32);
            (gl.uniform_2f)(gl.uniform(self.filter, c"u_view"), view.0, view.1);
            (gl.uniform_2f)(gl.uniform(self.filter, c"u_scale"), width as f32 / view.0, height as f32 / view.1);
            (gl.uniform_1i)(gl.uniform(self.filter, c"u_filter"), filter as i32);
            (gl.uniform_2f)(gl.uniform(self.filter, c"u_vivid"), vivid.0, vivid.1);
            (gl.bind_texture)(gl::TEXTURE_2D, texture);
            (gl.draw_arrays)(gl::TRIANGLES, 0, 3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_filter_shader_has_its_uniforms_and_the_cover_vertex_shader_its_turn() {
        assert!(COVER_VERTEX.contains("u_turn"));
        assert!(FILTER_FRAGMENT.contains("u_filter"));
        // Enhanced, where it can't be had, is neither 1 nor 2 there: the blend, as Smooth.
        assert!(![1, 2].contains(&(Filter::Edges as i32)));
    }

    #[test]
    fn debanding_and_the_crt_look_are_gone() {
        // Removed 2026-12-20 (user: "remove debanding and crt filter").
        assert!(!FILTER_FRAGMENT.contains("u_crt"));
        assert!(!FILTER_FRAGMENT.contains("crt("));
    }

    #[test]
    fn the_vivid_colours_change_nothing_at_one() {
        assert!(FILTER_FRAGMENT.contains("uniform vec2 u_vivid;"));
        // Stonekeep Recompiled's weights and the two steps, saturation and then contrast.
        assert!(FILTER_FRAGMENT.contains("vec3(0.299, 0.587, 0.114)"));
        assert!(FILTER_FRAGMENT.contains("mix(vec3(luma), color, u_vivid.x)"));
        assert!(FILTER_FRAGMENT.contains("(color - 0.5) * u_vivid.y + 0.5"));
        // At 1.0 and 1.0 the shader skips it, so Off is the picture as it was.
        assert!(FILTER_FRAGMENT.contains("if (u_vivid != vec2(1.0))"));
    }
}

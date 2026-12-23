//! The *Enhanced* scaling (user, 2026-12-23: "go for the enhanced scaling"): AMD FidelityFX Super
//! Resolution 1, an upscaler that follows the picture's edges (EASU) and then a sharpening that
//! adapts to the contrast (RCAS). Chosen over xBR and others in `docs/upscaler-plan.md`.
//!
//! The two shaders are written for OpenGL 3.3 after AMD's `ffx_fsr1.h` (FidelityFX SDK 1.1), with
//! exact divisions for its fast approximations and single reads for `textureGather`, which 3.3
//! doesn't have. AMD's licence for it:
//!
//! Copyright (c) 2021-2024 Advanced Micro Devices, Inc. All rights reserved.
//!
//! Permission is hereby granted, free of charge, to any person obtaining a copy
//! of this software and associated documentation files (the "Software"), to deal
//! in the Software without restriction, including without limitation the rights
//! to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
//! copies of the Software, and to permit persons to whom the Software is
//! furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in
//! all copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL THE
//! AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//! OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
//! THE SOFTWARE.

use crate::host::gl::{self, Gl, COVER_VERTEX};
use crate::host::present::vivid_glsl;

/// How much RCAS sharpens, in halvings of its strength: 0 is the most, 2 a quarter of it. AMD's
/// own default, 0.2, was tried first (user, 2026-12-23: "maybe a litte less sharpening?").
const SHARPNESS: f32 = 0.5;

/// Reads the game's picture and gives it at the target's size. Around each place it weighs twelve
/// pixels, by a kernel turned along the edge there and drawn out along it:
///
/// ```text
///     b c
///   e f g h
///   i j k l
///     n o
/// ```
///
/// Reads stop at the last row shown (`u_view`): the game's picture has black rows below.
const EASU_FRAGMENT: &str = "#version 330 core
uniform sampler2D u_picture;
uniform vec2 u_view;
in vec2 v_at;
out vec4 o_color;

vec3 pixel(ivec2 at) {
    return texelFetch(u_picture, clamp(at, ivec2(0), ivec2(u_view + 0.5) - 1), 0).rgb;
}

// Twice the brightness, with AMD's weights.
float luma(vec3 color) {
    return color.g + 0.5 * (color.r + color.b);
}

// Adds one pixel to the sum: `off` is its place seen from here, turned along the edge.
void tap(inout vec3 sum, inout float weights, vec2 off, float lobe, float limit, vec3 color) {
    float d2 = min(dot(off, off), limit);
    float base = 0.4 * d2 - 1.0;
    float window = lobe * d2 - 1.0;
    base = 1.5625 * base * base - 0.5625;
    float weight = base * window * window;
    sum += color * weight;
    weights += weight;
}

// Adds the direction and the strength of the edge at `c`, from the pixels above (a), left (b),
// right (d) and below (e).
void edge(inout vec2 dir, inout float len, float weight, float a, float b, float c, float d, float e) {
    vec2 along = vec2(d - b, e - a);
    vec2 most = vec2(max(abs(d - c), abs(c - b)), max(abs(e - c), abs(c - a)));
    vec2 strength = clamp(abs(along) / max(most, vec2(1e-7)), 0.0, 1.0);
    dir += along * weight;
    len += dot(strength, strength) * weight;
}

void main() {
    vec2 place = v_at * u_view - 0.5;
    ivec2 first = ivec2(floor(place));
    vec2 part = place - floor(place);

    vec3 b = pixel(first + ivec2(0, -1)), c = pixel(first + ivec2(1, -1));
    vec3 e = pixel(first + ivec2(-1, 0)), f = pixel(first), g = pixel(first + ivec2(1, 0)), h = pixel(first + ivec2(2, 0));
    vec3 i = pixel(first + ivec2(-1, 1)), j = pixel(first + ivec2(0, 1)), k = pixel(first + ivec2(1, 1)), l = pixel(first + ivec2(2, 1));
    vec3 n = pixel(first + ivec2(0, 2)), o = pixel(first + ivec2(1, 2));
    float bl = luma(b), cl = luma(c), el = luma(e), fl = luma(f), gl = luma(g), hl = luma(h);
    float il = luma(i), jl = luma(j), kl = luma(k), ll = luma(l), nl = luma(n), ol = luma(o);

    vec2 rest = 1.0 - part;
    vec2 dir = vec2(0.0);
    float len = 0.0;
    edge(dir, len, rest.x * rest.y, bl, el, fl, gl, jl);
    edge(dir, len, part.x * rest.y, cl, fl, gl, hl, kl);
    edge(dir, len, rest.x * part.y, fl, il, jl, kl, nl);
    edge(dir, len, part.x * part.y, gl, jl, kl, ll, ol);

    float size = dot(dir, dir);
    dir = size < 1.0 / 32768.0 ? vec2(1.0, 0.0) : dir * inversesqrt(size);
    len = 0.25 * len * len;
    float stretch = 1.0 / max(abs(dir.x), abs(dir.y));
    vec2 scale = vec2(1.0 + (stretch - 1.0) * len, 1.0 - 0.5 * len);
    float lobe = 0.5 - 0.29 * len;
    float limit = 1.0 / lobe;
    // From a pixel's place to the kernel's: turned, then stretched.
    mat2 turn = mat2(dir.x * scale.x, -dir.y * scale.y, dir.y * scale.x, dir.x * scale.y);

    vec3 sum = vec3(0.0);
    float weights = 0.0;
    tap(sum, weights, turn * (vec2(0.0, -1.0) - part), lobe, limit, b);
    tap(sum, weights, turn * (vec2(1.0, -1.0) - part), lobe, limit, c);
    tap(sum, weights, turn * (vec2(-1.0, 0.0) - part), lobe, limit, e);
    tap(sum, weights, turn * (vec2(0.0, 0.0) - part), lobe, limit, f);
    tap(sum, weights, turn * (vec2(1.0, 0.0) - part), lobe, limit, g);
    tap(sum, weights, turn * (vec2(2.0, 0.0) - part), lobe, limit, h);
    tap(sum, weights, turn * (vec2(-1.0, 1.0) - part), lobe, limit, i);
    tap(sum, weights, turn * (vec2(0.0, 1.0) - part), lobe, limit, j);
    tap(sum, weights, turn * (vec2(1.0, 1.0) - part), lobe, limit, k);
    tap(sum, weights, turn * (vec2(2.0, 1.0) - part), lobe, limit, l);
    tap(sum, weights, turn * (vec2(0.0, 2.0) - part), lobe, limit, n);
    tap(sum, weights, turn * (vec2(1.0, 2.0) - part), lobe, limit, o);

    // Never past the four pixels around the place: no halos.
    vec3 low = min(min(f, g), min(j, k));
    vec3 high = max(max(f, g), max(j, k));
    o_color = vec4(clamp(sum / weights, low, high), 1.0);
}
";

/// Sharpens what `EASU_FRAGMENT` drew, pixel for pixel, less where it would overshoot or where a
/// single pixel stands out (noise), and then pushes the colours.
const RCAS_FRAGMENT: &str = concat!(
    "#version 330 core
uniform sampler2D u_picture;
uniform vec2 u_view;
uniform float u_sharp;
in vec2 v_at;
out vec4 o_color;
",
    vivid_glsl!(),
    "
vec3 pixel(ivec2 at) {
    return texelFetch(u_picture, clamp(at, ivec2(0), ivec2(u_view + 0.5) - 1), 0).rgb;
}

float luma(vec3 color) {
    return dot(color, vec3(0.2126, 0.7152, 0.0722));
}

void main() {
    ivec2 at = ivec2(v_at * u_view);
    vec3 b = pixel(at + ivec2(0, -1));
    vec3 d = pixel(at + ivec2(-1, 0));
    vec3 e = pixel(at);
    vec3 f = pixel(at + ivec2(1, 0));
    vec3 h = pixel(at + ivec2(0, 1));

    float bl = luma(b), dl = luma(d), el = luma(e), fl = luma(f), hl = luma(h);
    float range = max(max(max(bl, dl), el), max(fl, hl)) - min(min(min(bl, dl), el), min(fl, hl));
    float noise = clamp(abs(0.25 * (bl + dl + fl + hl) - el) / max(range, 1e-7), 0.0, 1.0);

    vec3 low = min(min(b, d), min(f, h));
    vec3 high = max(max(b, d), max(f, h));
    vec3 room = min(min(low, e) / max(high, vec3(1e-7)), (1.0 - max(high, e)) / max(1.0 - low, vec3(1e-7)));
    float lobe = -min(0.1875, 0.25 * min(room.r, min(room.g, room.b))) * u_sharp * (1.0 - 0.5 * noise);
    vec3 color = (lobe * (b + d + f + h) + e) / (4.0 * lobe + 1.0);
    color = clamp(color, min(low, e), max(high, e));
    if (u_vivid != vec2(1.0)) {
        color = vivid(color);
    }
    o_color = vec4(color, 1.0);
}
"
);

/// The two programs, and the texture between them.
pub struct Fsr {
    easu: u32,
    rcas: u32,
    /// The picture at the window's size, not yet sharpened, with the game's top row first.
    between: u32,
    target: u32,
    /// The size `between` has now.
    size: (i32, i32),
}

impl Fsr {
    pub fn new(gl: &Gl) -> Result<Fsr, String> {
        let easu = gl.program(COVER_VERTEX, EASU_FRAGMENT, &[])?;
        let rcas = gl.program(COVER_VERTEX, RCAS_FRAGMENT, &[])?;
        let between = gl.texture(gl::NEAREST);
        let mut target = 0;
        unsafe { (gl.gen_framebuffers)(1, &mut target) };
        Ok(Fsr { easu, rcas, between, target, size: (0, 0) })
    }

    /// Makes the texture between the two passes this large. False if the driver can't.
    unsafe fn resize(&mut self, gl: &Gl, size: (i32, i32)) -> bool {
        if self.size == size {
            return true;
        }
        (gl.bind_texture)(gl::TEXTURE_2D, self.between);
        (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, size.0, size.1, 0, gl::RGBA, gl::UNSIGNED_BYTE, std::ptr::null());
        (gl.bind_framebuffer)(gl::FRAMEBUFFER, self.target);
        (gl.framebuffer_texture)(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, self.between, 0);
        let ready = (gl.check_framebuffer)(gl::FRAMEBUFFER) == gl::FRAMEBUFFER_COMPLETE;
        (gl.bind_framebuffer)(gl::FRAMEBUFFER, 0);
        self.size = if ready { size } else { (0, 0) };
        ready
    }

    /// Draws the top left `view` pixels of a texture to `area` of the window (x, y, width and
    /// height). The caller has bound the vertex array and turned off depth and scissor tests.
    /// False, with nothing drawn, if the driver can't.
    pub unsafe fn draw(&mut self, gl: &Gl, texture: u32, view: (f32, f32), area: (i32, i32, i32, i32), vivid: (f32, f32)) -> bool {
        let (x, y, width, height) = area;
        if !self.resize(gl, (width, height)) {
            return false;
        }
        (gl.bind_framebuffer)(gl::FRAMEBUFFER, self.target);
        (gl.viewport)(0, 0, width, height);
        (gl.use_program)(self.easu);
        (gl.uniform_1i)(gl.uniform(self.easu, c"u_turn"), 0);
        (gl.uniform_2f)(gl.uniform(self.easu, c"u_view"), view.0, view.1);
        (gl.bind_texture)(gl::TEXTURE_2D, texture);
        (gl.draw_arrays)(gl::TRIANGLES, 0, 3);

        (gl.bind_framebuffer)(gl::FRAMEBUFFER, 0);
        (gl.viewport)(x, y, width, height);
        (gl.use_program)(self.rcas);
        (gl.uniform_1i)(gl.uniform(self.rcas, c"u_turn"), 1);
        (gl.uniform_2f)(gl.uniform(self.rcas, c"u_view"), width as f32, height as f32);
        (gl.uniform_1f)(gl.uniform(self.rcas, c"u_sharp"), strength(SHARPNESS));
        (gl.uniform_2f)(gl.uniform(self.rcas, c"u_vivid"), vivid.0, vivid.1);
        (gl.bind_texture)(gl::TEXTURE_2D, self.between);
        (gl.draw_arrays)(gl::TRIANGLES, 0, 3);
        true
    }
}

/// RCAS's strength (0 to 1) for a sharpness in halvings.
fn strength(sharpness: f32) -> f32 {
    (-sharpness).exp2()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shaders_need_no_more_than_opengl_3_3() {
        for shader in [EASU_FRAGMENT, RCAS_FRAGMENT] {
            assert!(shader.starts_with("#version 330 core\n"));
            assert!(!shader.contains("textureGather") && !shader.contains("imageStore"));
        }
    }

    #[test]
    fn no_read_goes_past_the_rows_shown() {
        // The game's picture has 48 black rows below the 432 shown, and the window's edge has
        // nothing beyond it.
        for shader in [EASU_FRAGMENT, RCAS_FRAGMENT] {
            assert_eq!(shader.matches("texelFetch(").count(), 1);
            assert!(shader.contains("clamp(at, ivec2(0), ivec2(u_view + 0.5) - 1)"));
        }
    }

    #[test]
    fn the_vivid_colours_come_after_the_sharpening() {
        let sharpened = RCAS_FRAGMENT.find("4.0 * lobe + 1.0").unwrap();
        assert!(RCAS_FRAGMENT.find("color = vivid(color)").unwrap() > sharpened);
        assert!(!EASU_FRAGMENT.contains("vivid"));
    }

    #[test]
    fn a_sharpness_of_0_is_the_full_strength_and_1_is_half() {
        assert_eq!(strength(0.0), 1.0);
        assert_eq!(strength(1.0), 0.5);
        // A little less than AMD's default of 0.2.
        assert!(strength(SHARPNESS) > 0.65 && strength(SHARPNESS) < 0.75);
    }
}

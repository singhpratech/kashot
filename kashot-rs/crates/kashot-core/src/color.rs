//! 32-bit ARGB color, framework-agnostic. Same memory layout as System.Drawing.Color
//! so values round-trip when sharing settings JSON with the C# version.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const RED:   Rgba = Rgba::new_opaque(220,  38,  38);
    pub const WHITE: Rgba = Rgba::new_opaque(255, 255, 255);
    pub const BLACK: Rgba = Rgba::new_opaque(0,   0,   0);

    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn new_opaque(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Pack to a Win32 / .NET-compatible ARGB i32 (0xAARRGGBB).
    pub fn to_argb(self) -> i32 {
        i32::from_be_bytes([self.a, self.r, self.g, self.b])
    }

    pub fn from_argb(v: i32) -> Self {
        let [a, r, g, b] = v.to_be_bytes();
        Self { r, g, b, a }
    }

    pub fn with_alpha(self, alpha: u8) -> Self {
        Self { a: alpha, ..self }
    }

    /// Linear-mix `self` toward `other` by `t` in `[0, 1]`.
    pub fn lerp(self, other: Rgba, t: f32) -> Rgba {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| ((a as f32) * (1.0 - t) + (b as f32) * t).round() as u8;
        Rgba {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
            a: mix(self.a, other.a),
        }
    }

    /// Opaque color from hue (degrees), saturation and value (both `0..=1`).
    pub fn from_hsv(h: f32, s: f32, v: f32) -> Rgba {
        let (s, v) = (s.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
        let h = h.rem_euclid(360.0) / 60.0;
        let c = v * s;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let (r, g, b) = match h as i32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = v - c;
        let byte = |f: f32| ((f + m) * 255.0).round() as u8;
        Rgba::new_opaque(byte(r), byte(g), byte(b))
    }

    /// Hue (degrees), saturation, value. Greys have no hue and report `0`.
    pub fn to_hsv(self) -> (f32, f32, f32) {
        let [r, g, b, _] = self.to_rgba_f32();
        let max = r.max(g).max(b);
        let d   = max - r.min(g).min(b);
        let h = if d == 0.0 { 0.0 }
            else if max == r { 60.0 * ((g - b) / d).rem_euclid(6.0) }
            else if max == g { 60.0 * ((b - r) / d + 2.0) }
            else             { 60.0 * ((r - g) / d + 4.0) };
        (h, if max == 0.0 { 0.0 } else { d / max }, max)
    }

    pub fn to_rgba_f32(self) -> [f32; 4] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a as f32 / 255.0,
        ]
    }
}

impl Default for Rgba {
    fn default() -> Self {
        Rgba::RED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_palette_color_survives_a_trip_through_hsv() {
        for p in &crate::annotation::Palettes::ALL {
            for c in p.colors {
                let (h, s, v) = c.to_hsv();
                assert_eq!(Rgba::from_hsv(h, s, v), c.with_alpha(255));
            }
        }
    }

    #[test]
    fn hsv_corners() {
        assert_eq!(Rgba::from_hsv(0.0, 0.0, 1.0), Rgba::WHITE);
        assert_eq!(Rgba::from_hsv(123.0, 1.0, 0.0), Rgba::BLACK);
        assert_eq!(Rgba::from_hsv(360.0, 1.0, 1.0), Rgba::new_opaque(255, 0, 0));
        assert_eq!(Rgba::from_hsv(240.0, 1.0, 1.0), Rgba::new_opaque(0, 0, 255));
    }
}

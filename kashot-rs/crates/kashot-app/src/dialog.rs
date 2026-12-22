//! What every dialog window shares: size and placement, the drawing surface,
//! text, and the light / dark colors.
//!
//! Dialogs lay themselves out in *logical* pixels, a fixed `WIN_W × WIN_H`
//! grid. [`Canvas`] maps that grid onto however many device pixels the window
//! really has, so the same layout is readable on a 1x laptop and a 4K panel.
//! Text skips the grid and is rasterized at device resolution from the bundled
//! typeface.

use std::sync::atomic::{AtomicBool, Ordering};

use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use kashot_core::color::Rgba;
use kashot_core::ThemeName;

use crate::painter::Surface;

// ── theme ───────────────────────────────────────────────────────────────────

static LIGHT: AtomicBool = AtomicBool::new(false);

/// Switch every dialog's colors. Open windows pick it up on their next redraw.
pub fn set_theme(t: ThemeName) { LIGHT.store(t == ThemeName::Light, Ordering::Relaxed); }

/// One color role, as `0xRRGGBB` for the dark and the light theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ink { dark: u32, light: u32 }

impl Ink {
    const fn new(dark: u32, light: u32) -> Ink { Ink { dark, light } }
    /// "Don't fill": compared against, never painted.
    pub const NONE: Ink = Ink::new(u32::MAX, u32::MAX);
    fn rgb(self) -> u32 { if LIGHT.load(Ordering::Relaxed) { self.light } else { self.dark } }
}

pub const BG_TOP:        Ink = Ink::new(0x08_0c0a, 0xec_f3ef);
pub const BG_BODY:       Ink = Ink::new(0x0a_0e0c, 0xfa_fcfb);
pub const HEADER_RULE:   Ink = Ink::new(0x14_2a1f, 0xcb_dad2);
pub const PANEL_BORDER:  Ink = Ink::new(0x14_2a1f, 0xb9_cbc0);
pub const PANEL_FILL:    Ink = Ink::new(0x06_0a08, 0xff_ffff);
pub const FIELD_BG:      Ink = Ink::new(0x06_0a08, 0xff_ffff);
pub const FIELD_BORDER:  Ink = Ink::new(0x1c_2e25, 0xb9_cbc0);
pub const FIELD_FOCUS:   Ink = Ink::new(0x00_ff95, 0x00_7a4d);
pub const TEXT_BRIGHT:   Ink = Ink::new(0xe8_ffe8, 0x14_221a);
pub const TEXT_MUTED:    Ink = Ink::new(0x9c_b0a4, 0x46_594e);
pub const TEXT_DIM:      Ink = Ink::new(0x68_7a70, 0x6b_7c72);
pub const SECTION_TINT:  Ink = Ink::new(0x66_ffb6, 0x00_7a4d);
pub const LASER:         Ink = Ink::new(0x00_ff95, 0x00_7a4d);
pub const LASER_DIM:     Ink = Ink::new(0x00_8050, 0x5f_b894);
pub const HOVER_FILL:    Ink = Ink::new(0x10_2018, 0xe3_f1e9);
pub const PRIMARY_HOVER: Ink = Ink::new(0x00_2818, 0xd2_eee0);
pub const SELECTED_FILL: Ink = Ink::new(0x0c_2820, 0xd9_f2e6);
pub const TOGGLE_OFF:    Ink = Ink::new(0x14_1c18, 0xe2_e9e5);
pub const TOGGLE_ON:     Ink = Ink::new(0x00_5a36, 0xbf_e8d4);
pub const TOGGLE_KNOB:   Ink = Ink::new(0x00_ff95, 0x00_7a4d);
pub const TOGGLE_OFF_K:  Ink = Ink::new(0x4a_5a52, 0x8f_a196);
pub const DANGER:        Ink = Ink::new(0xff_7a6f, 0xb3_261e);
pub const OK_TINT:       Ink = Ink::new(0x4d_ffb0, 0x00_7a4d);
pub const SCROLLBAR_BG:  Ink = Ink::new(0x0c_1612, 0xe2_eae5);
pub const SCROLLBAR_FG:  Ink = Ink::new(0x00_8050, 0x5f_b894);

/// The color `ink` stands for in the current theme.
pub fn argb_to_kashot(ink: Ink) -> Rgba {
    let [_, r, g, b] = ink.rgb().to_be_bytes();
    Rgba::new_opaque(r, g, b)
}

// ── window ──────────────────────────────────────────────────────────────────

/// Room left for a title bar and a taskbar when fitting a dialog on screen.
const SCREEN_MARGIN: f64 = 90.0;

/// Size to request for a `w × h` dialog and the position that centers it on
/// the primary monitor. Shrunk evenly if the monitor is too short for it.
pub fn placement(loop_target: &ActiveEventLoop, w: u32, h: u32)
    -> (LogicalSize<f64>, PhysicalPosition<i32>)
{
    let monitor = loop_target.primary_monitor()
        .or_else(|| loop_target.available_monitors().next());
    let (pos, size, dpi) = match monitor {
        Some(m) => (m.position(), m.size(), m.scale_factor()),
        None    => (PhysicalPosition::new(0, 0), winit::dpi::PhysicalSize::new(1920, 1080), 1.0),
    };
    let fit = fit_scale(h, size.height as f64 / dpi);
    let logical = LogicalSize::new(w as f64 * fit, h as f64 * fit);
    let center = |start: i32, span: u32, len: f64| {
        start + ((span as f64 - len * dpi) / 2.0).max(0.0) as i32
    };
    (logical, PhysicalPosition::new(
        center(pos.x, size.width,  logical.width),
        center(pos.y, size.height, logical.height),
    ))
}

fn fit_scale(h: u32, screen_h: f64) -> f64 {
    ((screen_h - SCREEN_MARGIN) / h as f64).clamp(0.5, 1.0)
}

/// A cursor position in the dialog's own `win_w`-wide layout grid.
pub fn to_logical(window: &Window, win_w: u32, p: PhysicalPosition<f64>) -> (i32, i32) {
    let scale = window.inner_size().width.max(1) as f64 / win_w as f64;
    ((p.x / scale) as i32, (p.y / scale) as i32)
}

// ── drawing ─────────────────────────────────────────────────────────────────

/// A dialog's framebuffer, addressed in layout pixels.
pub struct Canvas<'a> {
    buf:   &'a mut [u32],
    pw:    i32,
    ph:    i32,
    scale: f32,
}

impl<'a> Canvas<'a> {
    /// `win_w` is the dialog's layout width; the scale follows from it.
    pub fn new(buf: &'a mut [u32], pw: usize, ph: usize, win_w: u32) -> Self {
        Canvas { buf, pw: pw as i32, ph: ph as i32, scale: pw as f32 / win_w as f32 }
    }

    /// Header band, body, and the rule between them.
    pub fn backdrop(&mut self, header_h: i32) {
        let split = (self.device(header_h).clamp(0, self.ph) * self.pw) as usize;
        self.buf[..split].fill(BG_TOP.rgb());
        self.buf[split..].fill(BG_BODY.rgb());
        let w = self.width();
        fill_rect(self, 0, header_h, w, 1, argb_to_kashot(HEADER_RULE));
    }

    fn device(&self, v: i32) -> i32 { (v as f32 * self.scale).floor() as i32 }

    /// Device pixels covered by layout pixel `v`: at least one, no gaps.
    fn span(&self, v: i32, max: i32) -> std::ops::Range<i32> {
        let a = self.device(v);
        a.max(0)..self.device(v + 1).max(a + 1).min(max)
    }
}

impl Surface for Canvas<'_> {
    fn width(&self)  -> i32 { (self.pw as f32 / self.scale).ceil() as i32 }
    fn height(&self) -> i32 { (self.ph as f32 / self.scale).ceil() as i32 }
    fn read(&self, x: i32, y: i32) -> [u8; 4] {
        let (x, y) = (self.device(x), self.device(y));
        if x < 0 || y < 0 || x >= self.pw || y >= self.ph { return [0, 0, 0, 255]; }
        let [_, r, g, b] = self.buf[(y * self.pw + x) as usize].to_be_bytes();
        [r, g, b, 255]
    }
    fn write(&mut self, x: i32, y: i32, [r, g, b, _]: [u8; 4]) {
        let v = u32::from_be_bytes([0, r, g, b]);
        for py in self.span(y, self.ph) {
            for px in self.span(x, self.pw) {
                self.buf[(py * self.pw + px) as usize] = v;
            }
        }
    }
    fn text(&mut self, x: i32, y: i32, size: i32, text: &str, color: Rgba) {
        let px    = font_px(size) * self.scale;
        let block = kashot_core::text::layout(text, px);
        // `y` is the top of the capitals, so labels center on what the eye
        // reads as the letter height.
        let baseline = (y + text_h(size)) as f32 * self.scale;
        let (ox, oy) = ((x as f32 * self.scale).round() as i32,
                        (baseline - block.ascent).round() as i32);
        let (pw, ph) = (self.pw, self.ph);
        let mut dev = crate::painter::U32Surface { buf: &mut *self.buf, stride: pw, height: ph };
        crate::painter::blit_text_block(&mut dev, ox, oy, &block, color);
    }
}

/// Em size for the two text sizes dialogs use: `1` body, `2` title.
fn font_px(size: i32) -> f32 { if size <= 1 { 13.0 } else { 20.0 } }

/// Height of the capitals at a text size, for centering labels in boxes.
pub const fn text_h(size: i32) -> i32 { if size <= 1 { TEXT_H } else { 14 } }
/// [`text_h`] of body text.
pub const TEXT_H: i32 = 9;

/// Width of `text` in layout pixels.
pub fn measure(text: &str, size: i32) -> i32 {
    kashot_core::text::measure(text, font_px(size)).0.ceil() as i32
}

pub fn draw_text<S: Surface>(s: &mut S, x: i32, y: i32, size: i32, text: &str, color: Rgba) {
    s.text(x, y, size, text, color);
}

pub fn fill_rect<S: Surface>(s: &mut S, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
    for yy in y..y + h { for xx in x..x + w { s.write(xx, yy, [c.r, c.g, c.b, 255]); } }
}

pub fn stroke_rect_argb<S: Surface>(s: &mut S, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
    fill_rect(s, x, y, w, 1, c);
    fill_rect(s, x, y + h - 1, w, 1, c);
    fill_rect(s, x, y, 1, h, c);
    fill_rect(s, x + w - 1, y, 1, h, c);
}

/// Shrink `s` to `max_px` of body text, eliding the middle: these are mostly
/// paths, and the name at the end is the part worth reading.
pub fn truncate_for(s: &str, max_px: i32) -> String {
    if measure(s, 1) <= max_px { return s.to_owned(); }
    let chars: Vec<char> = s.chars().collect();
    for keep in (1..chars.len()).rev() {
        let tail = (keep * 2).div_ceil(3);
        let out: String = chars[..keep - tail].iter().copied()
            .chain("...".chars())
            .chain(chars[chars.len() - tail..].iter().copied())
            .collect();
        if measure(&out, 1) <= max_px { return out; }
    }
    String::new()
}

// ── slider ──────────────────────────────────────────────────────────────────

/// Left edge and width of the slider track inside a value column. Drawing and
/// dragging both use it, so the knob lands under the pointer.
pub fn slider_track(val_x: i32, val_w: i32) -> (i32, i32) {
    (val_x + 4, val_w - 8 - measure("100%", 1) - 14)
}

/// Slider value (`0..=1`, whole percents) for a cursor at `x`.
pub fn slider_value((track_x, track_w): (i32, i32), x: i32) -> f32 {
    let t = (x - track_x) as f32 / (track_w - 1).max(1) as f32;
    (t.clamp(0.0, 1.0) * 100.0).round() / 100.0
}

/// Track, knob and percent readout for a value of `t` (`0..=1`).
pub fn draw_slider<S: Surface>(s: &mut S, val_x: i32, val_y: i32, val_w: i32, val_h: i32, t: f32) {
    let t = t.clamp(0.0, 1.0);
    let (x, w) = slider_track(val_x, val_w);
    let mid    = val_y + val_h / 2;
    let at     = x + ((w - 1) as f32 * t).round() as i32;
    fill_rect(s, x, mid - 3, w, 6, argb_to_kashot(FIELD_BG));
    stroke_rect_argb(s, x, mid - 3, w, 6, argb_to_kashot(FIELD_BORDER));
    fill_rect(s, x, mid - 3, at - x, 6, argb_to_kashot(LASER_DIM));
    fill_rect(s, at - 7, mid - 7, 14, 14, argb_to_kashot(LASER));
    stroke_rect_argb(s, at - 7, mid - 7, 14, 14, argb_to_kashot(TEXT_BRIGHT));
    draw_text(s, x + w + 14, val_y + (val_h - TEXT_H) / 2, 1,
              &format!("{}%", (t * 100.0).round() as i32), argb_to_kashot(TEXT_BRIGHT));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_knob_lands_under_the_pointer() {
        let track = slider_track(222, 392);
        for x in track.0..track.0 + track.1 {
            let knob = track.0 as f32 + (track.1 - 1) as f32 * slider_value(track, x);
            assert!((knob - x as f32).abs() <= 2.5, "pointer {x}, knob {knob}");
        }
        assert_eq!(slider_value(track, -100), 0.0);
        assert_eq!(slider_value(track, 9000), 1.0);
    }

    #[test]
    fn canvas_covers_every_device_pixel_at_any_scale() {
        for pw in [100usize, 125, 150, 175, 200, 300] {
            let mut buf = vec![0u32; pw * pw];
            let mut c = Canvas::new(&mut buf, pw, pw, 100);
            fill_rect(&mut c, 0, 0, 100, 100, Rgba::WHITE);
            assert!(buf.iter().all(|p| *p == 0xFF_FFFF), "gap at width {pw}");
        }
    }

    #[test]
    fn dialogs_shrink_only_when_the_screen_is_too_short() {
        assert_eq!(fit_scale(720, 1080.0), 1.0);
        assert!(720.0 * fit_scale(720, 768.0) <= 768.0 - SCREEN_MARGIN);
    }

    #[test]
    fn truncation_fits_and_keeps_the_file_name() {
        let p = "/home/someone/Pictures/a very long folder name/another one/shot.png";
        let t = truncate_for(p, 200);
        assert!(measure(&t, 1) <= 200 && t.ends_with("shot.png") && t.starts_with('/'), "{t}");
        assert_eq!(truncate_for("short", 200), "short");
    }
}

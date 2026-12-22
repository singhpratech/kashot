//! Toolbar icons: one line-icon family, drawn by the app itself so it looks
//! the same on every OS.
//!
//! Each icon is path data on a 24 x 24 grid (absolute `M`, `L`, `C`, `Z`, the
//! SVG syntax), stroked at one shared weight with round caps and joins, and
//! rasterized anti-aliased at whatever size the button is.

use kashot_core::tool::Tool;
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    /// The arrow pointer: pick and move ink, or the region itself.
    Select,
    Tool(Tool),
    Color,
    Thickness,
    Undo,
    Redo,
    Pin,
    Copy,
    Save,
    Close,
    Record,
}

const GRID:   f32 = 24.0;
const WEIGHT: f32 = 1.8;
/// Share of the button the icon grid fills: 24 px in a 36 px button.
const FILL:   f32 = 24.0 / 36.0;

const SELECT:  &str = "M6 4 L6 17.5 L9.6 14.3 L12 19.6 L14.6 18.4 L12.3 13.2 L17 12.8 Z";
const PEN:     &str = "M4.5 19.5 L5.5 15.3 L15.7 5.1 C16.5 4.3 17.8 4.3 18.6 5.1 L18.9 5.4 C19.7 6.2 19.7 7.5 18.9 8.3 L8.7 18.5 Z M13.8 7 L17 10.2";
const LINE:    &str = "M5.5 18.5 L18.5 5.5";
const ARROW:   &str = "M5.5 18.5 L18.5 5.5 M10.5 5.5 L18.5 5.5 L18.5 13.5";
const RECT:    &str = "M6.5 5.5 L17.5 5.5 C18.3 5.5 19 6.2 19 7 L19 17 C19 17.8 18.3 18.5 17.5 18.5 L6.5 18.5 C5.7 18.5 5 17.8 5 17 L5 7 C5 6.2 5.7 5.5 6.5 5.5 Z";
const ELLIPSE: &str = "M19.5 12 C19.5 16.1 16.1 19.5 12 19.5 C7.9 19.5 4.5 16.1 4.5 12 C4.5 7.9 7.9 4.5 12 4.5 C16.1 4.5 19.5 7.9 19.5 12 Z";
const MARKER:  &str = "M9 12.6 L15.6 5.3 C16.3 4.5 17.4 4.5 18.1 5.2 L19 6.1 C19.7 6.8 19.7 7.9 18.9 8.6 L11.6 15.2 Z M9 12.6 L7.2 14.6 L9.6 17 L11.6 15.2 M7.2 14.6 L4.5 17.8 L8.6 17.8 L9.6 17 M13 19.5 L19.5 19.5";
const TEXT:    &str = "M5.5 8 L5.5 5.5 L18.5 5.5 L18.5 8 M12 5.5 L12 18.5 M9.5 18.5 L14.5 18.5";
const STEP:    &str = "M10.4 9.9 L12.5 8.4 L12.5 15.6";
const MOSAIC:  &str = "M5 5 L9 5 L9 9 L5 9 Z M15 5 L19 5 L19 9 L15 9 Z M10 10 L14 10 L14 14 L10 14 Z M5 15 L9 15 L9 19 L5 19 Z M15 15 L19 15 L19 19 L15 19 Z";
const MOSAIC2: &str = "M10 5 L14 5 L14 9 L10 9 Z M5 10 L9 10 L9 14 L5 14 Z M15 10 L19 10 L19 14 L15 14 Z M10 15 L14 15 L14 19 L10 19 Z";
const UNDO:    &str = "M8.5 5 L4.5 9 L8.5 13 M4.5 9 L14.5 9 C17.3 9 19.5 11.2 19.5 14 C19.5 16.8 17.3 19 14.5 19 L10 19";
const REDO:    &str = "M15.5 5 L19.5 9 L15.5 13 M19.5 9 L9.5 9 C6.7 9 4.5 11.2 4.5 14 C4.5 16.8 6.7 19 9.5 19 L14 19";
const PIN:     &str = "M8.5 4.5 L15.5 4.5 M10 4.5 L10 10 L7 13.5 L17 13.5 L14 10 L14 4.5 M12 13.5 L12 20";
const COPY:    &str = "M10.5 9 L18 9 C18.8 9 19.5 9.7 19.5 10.5 L19.5 18 C19.5 18.8 18.8 19.5 18 19.5 L10.5 19.5 C9.7 19.5 9 18.8 9 18 L9 10.5 C9 9.7 9.7 9 10.5 9 Z M5.8 15 C5.1 15 4.5 14.4 4.5 13.6 L4.5 6 C4.5 5.2 5.2 4.5 6 4.5 L13.6 4.5 C14.4 4.5 15 5.1 15 5.8";
const SAVE:    &str = "M6 4.5 L15.5 4.5 L19.5 8.5 L19.5 18 C19.5 18.8 18.8 19.5 18 19.5 L6 19.5 C5.2 19.5 4.5 18.8 4.5 18 L4.5 6 C4.5 5.2 5.2 4.5 6 4.5 Z M8.5 4.5 L8.5 8.5 L14 8.5 L14 4.5 M8 19.5 L8 13.5 L16 13.5 L16 19.5";
const CLOSE:   &str = "M6.5 6.5 L17.5 17.5 M17.5 6.5 L6.5 17.5";

/// Path data (absolute `M L C Z`) to a path on the icon grid.
fn parse(d: &str) -> Option<Path> {
    let mut pb  = PathBuilder::new();
    let mut cmd = ' ';
    let mut n: Vec<f32> = Vec::with_capacity(6);
    for tok in d.split_whitespace() {
        let mut num = tok;
        if let Some(c) = tok.chars().next().filter(char::is_ascii_alphabetic) {
            cmd = c;
            num = &tok[1..];
            if c == 'Z' { pb.close(); }
        }
        if num.is_empty() { continue; }
        n.push(num.parse().ok()?);
        match (cmd, n.len()) {
            ('M', 2) => pb.move_to(n[0], n[1]),
            ('L', 2) => pb.line_to(n[0], n[1]),
            ('C', 6) => pb.cubic_to(n[0], n[1], n[2], n[3], n[4], n[5]),
            _ => continue,
        }
        n.clear();
    }
    pb.finish()
}

fn circle(r: f32) -> Option<Path> { PathBuilder::from_circle(GRID / 2.0, GRID / 2.0, r) }

/// Draw `icon` centered in the button `x0, y0, x1, y1`. `accent_rgba` colors
/// the Color disc and the Record dot; `thickness` sizes the Thickness bar.
pub fn render_icon(
    buf: &mut [u32], stride: usize, height: usize,
    x0: i32, y0: i32, x1: i32, y1: i32,
    icon: IconKind,
    fg_rgba:     [u8; 4],
    accent_rgba: Option<[u8; 4]>,
    thickness:   f32,
) {
    let (w, h) = ((x1 - x0).max(1) as u32, (y1 - y0).max(1) as u32);
    let Some(mut pixmap) = Pixmap::new(w, h) else { return; };
    let side  = w.min(h) as f32 * FILL;
    let place = Transform::from_scale(side / GRID, side / GRID)
        .post_translate((w as f32 - side) / 2.0, (h as f32 - side) / 2.0);

    let paint = |[r, g, b, a]: [u8; 4]| {
        let mut p = Paint { anti_alias: true, ..Default::default() };
        p.set_color_rgba8(r, g, b, a);
        p
    };
    let dim    = |k: f32| [fg_rgba[0], fg_rgba[1], fg_rgba[2], (fg_rgba[3] as f32 * k) as u8];
    let accent = accent_rgba.unwrap_or(fg_rgba);
    let mut stroke = |path: Option<Path>, width: f32, color: [u8; 4]| {
        let pen = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        if let Some(p) = path { pixmap.stroke_path(&p, &paint(color), &pen, place, None); }
    };

    let line = match icon {
        IconKind::Select                => SELECT,
        IconKind::Tool(Tool::Pen)       => PEN,
        IconKind::Tool(Tool::Line)      => LINE,
        IconKind::Tool(Tool::Arrow)     => ARROW,
        IconKind::Tool(Tool::Rectangle) => RECT,
        IconKind::Tool(Tool::Ellipse)   => ELLIPSE,
        IconKind::Tool(Tool::Marker)    => MARKER,
        IconKind::Tool(Tool::Text)      => TEXT,
        IconKind::Tool(Tool::Step)      => STEP,
        IconKind::Undo                  => UNDO,
        IconKind::Redo                  => REDO,
        IconKind::Pin                   => PIN,
        IconKind::Copy                  => COPY,
        IconKind::Save                  => SAVE,
        IconKind::Close                 => CLOSE,
        IconKind::Tool(Tool::Pixelate) | IconKind::Color
        | IconKind::Thickness | IconKind::Record => "",
    };
    if !line.is_empty() { stroke(parse(line), WEIGHT, fg_rgba); }
    match icon {
        IconKind::Tool(Tool::Step) | IconKind::Record => stroke(circle(7.5), WEIGHT, fg_rgba),
        // A ring in the icon color keeps a black or grey swatch visible.
        IconKind::Color     => stroke(circle(8.2), 1.3, dim(0.75)),
        IconKind::Thickness => stroke(parse("M5.5 12 L18.5 12"), thickness.clamp(2.0, 8.0) * 0.75, fg_rgba),
        _ => {}
    }

    let mut fill = |path: Option<Path>, color: [u8; 4]| {
        if let Some(p) = path { pixmap.fill_path(&p, &paint(color), FillRule::Winding, place, None); }
    };
    match icon {
        IconKind::Tool(Tool::Pixelate) => {
            fill(parse(MOSAIC),  fg_rgba);
            fill(parse(MOSAIC2), dim(0.4));
        }
        IconKind::Color  => fill(circle(6.2), accent),
        IconKind::Record => fill(circle(3.8), accent),
        _ => {}
    }

    blit_pixmap(buf, stride, height, x0, y0, &pixmap);
}

/// Source-over blit of a tiny-skia premultiplied pixmap into the softbuffer
/// u32 framebuffer. Premultiplied → straight blend formula:
///   `dst = src + dst * (1 - src.a)` with src already in `(R*A, G*A, B*A)`.
fn blit_pixmap(
    buf: &mut [u32], stride: usize, height: usize,
    x: i32, y: i32, pixmap: &Pixmap,
) {
    let pw = pixmap.width()  as i32;
    let ph = pixmap.height() as i32;
    let pixels = pixmap.pixels();
    for py in 0..ph {
        for px in 0..pw {
            let pix = pixels[(py * pw + px) as usize];
            let a = pix.alpha() as u32;
            if a == 0 { continue; }
            let dst_x = x + px;
            let dst_y = y + py;
            if dst_x < 0 || (dst_x as usize) >= stride { continue; }
            if dst_y < 0 || (dst_y as usize) >= height { continue; }
            let dst_idx = dst_y as usize * stride + dst_x as usize;
            let dst = buf[dst_idx];
            let dr = (dst >> 16) & 0xFF;
            let dg = (dst >> 8)  & 0xFF;
            let db =  dst        & 0xFF;
            let inv = 255 - a;
            // pix.red() etc. on PremultipliedColorU8 are already premultiplied.
            let r = (pix.red()   as u32) + (dr * inv + 127) / 255;
            let g = (pix.green() as u32) + (dg * inv + 127) / 255;
            let b = (pix.blue()  as u32) + (db * inv + 127) / 255;
            let r = r.min(255);
            let g = g.min(255);
            let b = b.min(255);
            buf[dst_idx] = (r << 16) | (g << 8) | b;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_path_parses_and_stays_on_the_grid() {
        for d in [SELECT, PEN, LINE, ARROW, RECT, ELLIPSE, MARKER, TEXT, STEP, MOSAIC, MOSAIC2,
                  UNDO, REDO, PIN, COPY, SAVE, CLOSE] {
            let b = parse(d).expect(d).bounds();
            assert!(b.left() >= 3.0 && b.top() >= 3.0 && b.right() <= 21.0 && b.bottom() <= 21.0, "{d}");
        }
    }
}

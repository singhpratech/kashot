//! Themed "Convert image" dialog. Same skin as Settings / About / Updates.
//!
//! Flow:
//!   1. Pick a source image (Browse… opens a native file dialog).
//!   2. Pick a target format (PNG · JPG · WEBP · BMP).
//!   3. (Optional) drag the quality slider for JPG / WEBP.
//!   4. Click Convert → writes the result next to the source as
//!      `<stem>.kashot.<ext>` and shows a success message.
//!
//! Encoding is done entirely via the `image` crate, which is already a
//! workspace dep. No bundled binary required.

use std::num::NonZeroU32;
use std::path::PathBuf;
use std::rc::Rc;

use anyhow::{anyhow, Result};
use softbuffer::{Context, Surface};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorIcon, Window, WindowAttributes, WindowId};


use crate::dialog::*;
use crate::painter;


const WIN_W: u32 = 720;
const WIN_H: u32 = 620;
const PAD:   i32 = 24;
const ROW_H: i32 = 36;
const LABEL_W: i32 = 150;
const BTN_H: i32 = 34;
const HEADER_H: i32 = 88;
/// Tall label-only format pill (no LABEL_W indent).
const FMT_PILL_H: i32 = 46;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ImgFormat { Png, Jpg, Webp, Bmp }

/// Image downscale preset. Downscale-only — picking 50 % on a 320 px source
/// halves it; "Source" leaves dimensions untouched. We don't expose upscale
/// because resampling-up on a screenshot just adds blur.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ImgResize { Source, P50, P25 }

impl ImgFormat {
    fn label(&self) -> &'static str {
        match self {
            ImgFormat::Png  => "PNG",
            ImgFormat::Jpg  => "JPG",
            ImgFormat::Webp => "WEBP",
            ImgFormat::Bmp  => "BMP",
        }
    }
    fn ext(&self) -> &'static str {
        match self {
            ImgFormat::Png  => "png",
            ImgFormat::Jpg  => "jpg",
            ImgFormat::Webp => "webp",
            ImgFormat::Bmp  => "bmp",
        }
    }
    fn supports_quality(self) -> bool {
        matches!(self, ImgFormat::Jpg | ImgFormat::Webp)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WidgetKind {
    Source,             // path display row + Browse button
    FormatPng,
    FormatJpg,
    FormatWebp,
    FormatBmp,
    Quality,            // slider
    ResizeSource,
    Resize50,
    Resize25,
    Convert,
    Close,
}

struct Row {
    kind:  WidgetKind,
    label: &'static str,
    rect:  (i32, i32, i32, i32),
}

#[derive(Clone)]
enum Status {
    Idle,
    Ok(PathBuf),
    Err(String),
}

pub enum ConvertImageOutcome {
    Closed,
}

pub struct ConvertImageView {
    window:  Rc<Window>,
    _ctx:    Context<Rc<Window>>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    source:  Option<PathBuf>,
    format:  ImgFormat,
    quality: u8,            // 0..=100 (JPG / WEBP)
    resize:  ImgResize,
    rows:    Vec<Row>,
    cursor:  (i32, i32),
    hover:   Option<usize>,
    dragging_quality: bool,
    status:  Status,
    pub outcome: Option<ConvertImageOutcome>,
}

impl ConvertImageView {
    pub fn new(loop_target: &ActiveEventLoop) -> Result<Self> {
        let (size, origin) = placement(loop_target, WIN_W, WIN_H);
        let attrs = WindowAttributes::default()
            .with_title("KAShot — Convert image")
            .with_decorations(true)
            .with_resizable(false)
            .with_inner_size(size)
            .with_position(origin)
            .with_window_icon(crate::brand_icon::shared());

        let window = loop_target
            .create_window(attrs)
            .map(Rc::new)
            .map_err(|e| anyhow!("create_window (convert-image): {e}"))?;
        // KAShot runs as a menu-bar/tray agent, so on macOS there is no Dock
        // icon to click if this opens behind the frontmost app. Ask for focus
        // explicitly; on Windows/Linux it is a harmless raise.
        window.focus_window();
        window.set_cursor(CursorIcon::Default);

        let ctx = Context::new(window.clone())
            .map_err(|e| anyhow!("softbuffer Context::new (convert-image): {e}"))?;
        let surface = Surface::new(&ctx, window.clone())
            .map_err(|e| anyhow!("softbuffer Surface::new (convert-image): {e}"))?;

        let mut me = ConvertImageView {
            window, _ctx: ctx, surface,
            source: None,
            format: ImgFormat::Png,
            quality: 90,
            resize:  ImgResize::Source,
            rows: Vec::new(),
            cursor: (0, 0),
            hover: None,
            dragging_quality: false,
            status: Status::Idle,
            outcome: None,
        };
        me.rows = me.build_rows();
        me.redraw();
        Ok(me)
    }

    pub fn window_id(&self) -> WindowId { self.window.id() }

    pub fn handle_event(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.outcome = Some(ConvertImageOutcome::Closed),
            WindowEvent::KeyboardInput {
                event: winit::event::KeyEvent {
                    logical_key: Key::Named(NamedKey::Escape),
                    state: ElementState::Pressed, ..
                }, ..
            } => self.outcome = Some(ConvertImageOutcome::Closed),
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = to_logical(&self.window, WIN_W, position);
                if self.dragging_quality {
                    self.set_quality_from_cursor();
                }
                let new_hover = self.hit_test(self.cursor.0, self.cursor.1);
                self.window.set_cursor(if new_hover.is_some() { CursorIcon::Pointer } else { CursorIcon::Default });
                if new_hover != self.hover {
                    self.hover = new_hover;
                    self.window.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left, ..
            } => {
                if let Some(i) = self.hit_test(self.cursor.0, self.cursor.1) {
                    self.activate(i);
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left, ..
            } => {
                if self.dragging_quality {
                    self.dragging_quality = false;
                    self.window.request_redraw();
                }
            }
            WindowEvent::Resized(_) | WindowEvent::RedrawRequested => self.redraw(),
            _ => {}
        }
    }

    fn hit_test(&self, x: i32, y: i32) -> Option<usize> {
        self.rows.iter().position(|r| {
            // The QUALITY row is rendered + active only when the chosen
            // format supports a quality knob; otherwise it's invisible
            // and shouldn't catch clicks.
            if r.kind == WidgetKind::Quality && !self.format.supports_quality() {
                return false;
            }
            let (rx, ry, rw, rh) = r.rect;
            x >= rx && x < rx + rw && y >= ry && y < ry + rh
        })
    }

    fn activate(&mut self, idx: usize) {
        let kind = self.rows[idx].kind;
        match kind {
            WidgetKind::Source => {
                let starting = self.source.clone()
                    .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                    .unwrap_or_else(|| {
                        directories::UserDirs::new()
                            .and_then(|u| u.picture_dir().map(|p| p.to_path_buf()))
                            .unwrap_or_else(std::env::temp_dir)
                    });
                if let Some(p) = rfd::FileDialog::new()
                    .set_title("Pick an image")
                    .set_directory(&starting)
                    .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp", "gif", "tiff", "tif"])
                    .pick_file()
                {
                    self.source = Some(p);
                    self.status = Status::Idle;
                }
            }
            WidgetKind::FormatPng  => { self.format = ImgFormat::Png;  self.status = Status::Idle; }
            WidgetKind::FormatJpg  => { self.format = ImgFormat::Jpg;  self.status = Status::Idle; }
            WidgetKind::FormatWebp => { self.format = ImgFormat::Webp; self.status = Status::Idle; }
            WidgetKind::FormatBmp  => { self.format = ImgFormat::Bmp;  self.status = Status::Idle; }
            WidgetKind::Quality => {
                self.dragging_quality = true;
                self.set_quality_from_cursor();
            }
            WidgetKind::ResizeSource => { self.resize = ImgResize::Source; }
            WidgetKind::Resize50     => { self.resize = ImgResize::P50;    }
            WidgetKind::Resize25     => { self.resize = ImgResize::P25;    }
            WidgetKind::Convert => {
                self.run_conversion();
            }
            WidgetKind::Close => {
                self.outcome = Some(ConvertImageOutcome::Closed);
                return;
            }
        }
        self.window.request_redraw();
    }

    fn set_quality_from_cursor(&mut self) {
        let Some(row) = self.rows.iter().find(|r| r.kind == WidgetKind::Quality) else { return; };
        let track = slider_track(row.rect.0 + LABEL_W, row.rect.2 - LABEL_W - 4);
        self.quality = (slider_value(track, self.cursor.0) * 100.0).round() as u8;
        self.window.request_redraw();
    }

    /// Run the conversion. Best-effort — populates `self.status` for the
    /// next paint pass so the user gets feedback either way. Output path
    /// is `<input-stem>.kashot.<ext>` next to the source, which keeps the
    /// original untouched and is obvious enough that the user can find it.
    fn run_conversion(&mut self) {
        let Some(src) = self.source.clone() else {
            self.status = Status::Err("Pick a source image first.".to_owned());
            return;
        };
        let dst = {
            let stem = src.file_stem().map(|s| s.to_string_lossy().to_string())
                                       .unwrap_or_else(|| "kashot".to_owned());
            let parent = src.parent().map(|p| p.to_path_buf())
                                     .unwrap_or_else(std::env::temp_dir);
            parent.join(format!("{stem}.kashot.{}", self.format.ext()))
        };

        match image::open(&src) {
            Ok(img) => {
                // Apply the user's resize choice before we encode. Lanczos3
                // is the highest-quality downsample image-rs offers — worth
                // it because users will sometimes use this for shrinking a
                // 4K screenshot down to embed in a doc.
                let img = match self.resize {
                    ImgResize::Source => img,
                    ImgResize::P50 => img.resize(
                        (img.width()  / 2).max(1),
                        (img.height() / 2).max(1),
                        image::imageops::FilterType::Lanczos3,
                    ),
                    ImgResize::P25 => img.resize(
                        (img.width()  / 4).max(1),
                        (img.height() / 4).max(1),
                        image::imageops::FilterType::Lanczos3,
                    ),
                };
                let res = match self.format {
                    // PNG / BMP — use the trait save which infers the format
                    // from the extension; both encoders are always-on in the
                    // `image` crate.
                    ImgFormat::Png | ImgFormat::Bmp => img.save(&dst).map_err(|e| e.to_string()),
                    ImgFormat::Jpg => {
                        // JpegEncoder lets us pick a quality factor (1..=100).
                        let mut buf: Vec<u8> = Vec::new();
                        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, self.quality);
                        let rgb = img.to_rgb8();
                        enc.encode(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8)
                            .map_err(|e| e.to_string())
                            .and_then(|_| std::fs::write(&dst, &buf).map_err(|e| e.to_string()))
                    }
                    ImgFormat::Webp => encode_webp(&img, self.quality, &dst),
                };
                self.status = match res {
                    Ok(_)  => Status::Ok(dst),
                    Err(e) => Status::Err(format!("Encode failed: {e}")),
                };
            }
            Err(e) => self.status = Status::Err(format!("Couldn't open image: {e}")),
        }
    }

    fn build_rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        let row_w = WIN_W as i32 - PAD * 2;

        // Header action bar — Close on the right; Convert primary just left
        // of it so the user's commit lives in the header alongside the
        // other themed dialogs.
        let header_btn_y = (HEADER_H - BTN_H) / 2 + 4;
        let close_w   = 110;
        let convert_w = 140;
        let close_x   = WIN_W as i32 - PAD - close_w;
        let convert_x = close_x - 10 - convert_w;
        rows.push(Row { kind: WidgetKind::Close,   label: "Close",       rect: (close_x,   header_btn_y, close_w,   BTN_H) });
        rows.push(Row { kind: WidgetKind::Convert, label: "Convert now", rect: (convert_x, header_btn_y, convert_w, BTN_H) });

        // Section: SOURCE
        let mut y = HEADER_H + 14 + 18;
        rows.push(Row { kind: WidgetKind::Source, label: "Source image", rect: (PAD, y, row_w, ROW_H) });
        y += ROW_H + 22;

        // Section: FORMAT — four big pills spanning the full content width
        // (FORMAT section header already names the section; no left-column
        // indent needed).
        y += 18;
        let fmt_y = y;
        let fmt_gap = 14;
        let count = 4;
        let content_w = WIN_W as i32 - PAD * 2;
        let _ = content_w; // used both here and by RESIZE row below
        let fmt_w = (content_w - fmt_gap * (count - 1)) / count;
        let fmt_x0 = PAD;
        rows.push(Row { kind: WidgetKind::FormatPng,  label: "PNG",  rect: (fmt_x0 + 0 * (fmt_w + fmt_gap), fmt_y, fmt_w, FMT_PILL_H) });
        rows.push(Row { kind: WidgetKind::FormatJpg,  label: "JPG",  rect: (fmt_x0 + 1 * (fmt_w + fmt_gap), fmt_y, fmt_w, FMT_PILL_H) });
        rows.push(Row { kind: WidgetKind::FormatWebp, label: "WEBP", rect: (fmt_x0 + 2 * (fmt_w + fmt_gap), fmt_y, fmt_w, FMT_PILL_H) });
        rows.push(Row { kind: WidgetKind::FormatBmp,  label: "BMP",  rect: (fmt_x0 + 3 * (fmt_w + fmt_gap), fmt_y, fmt_w, FMT_PILL_H) });
        y += FMT_PILL_H + 22;

        // Section: RESIZE (always available, downscale only).
        y += 18;
        let r_y = y;
        let r_gap = 14;
        let r_count = 3;
        let r_content_w = WIN_W as i32 - PAD * 2;
        let r_w = (r_content_w - r_gap * (r_count - 1)) / r_count;
        let r_x0 = PAD;
        rows.push(Row { kind: WidgetKind::ResizeSource, label: "Source", rect: (r_x0 + 0 * (r_w + r_gap), r_y, r_w, FMT_PILL_H) });
        rows.push(Row { kind: WidgetKind::Resize50,     label: "50%",    rect: (r_x0 + 1 * (r_w + r_gap), r_y, r_w, FMT_PILL_H) });
        rows.push(Row { kind: WidgetKind::Resize25,     label: "25%",    rect: (r_x0 + 2 * (r_w + r_gap), r_y, r_w, FMT_PILL_H) });
        y += FMT_PILL_H + 22;

        // Section: QUALITY — visible only when format supports it
        // (rendering + hit-test gate this row below).
        y += 18;
        rows.push(Row { kind: WidgetKind::Quality, label: "Quality", rect: (PAD, y, row_w, ROW_H) });
        rows
    }

    fn redraw(&mut self) {
        let phys = self.window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(phys.width), NonZeroU32::new(phys.height))
            else { return; };
        if let Err(e) = self.surface.resize(w, h) { eprintln!("convert-image: surface.resize: {e}"); return; }
        let mut buf = match self.surface.buffer_mut() {
            Ok(b) => b,
            Err(e) => { eprintln!("convert-image: buffer_mut: {e}"); return; }
        };
        let win_w = w.get() as usize;
        let win_h = h.get() as usize;
        let _ = PANEL_BORDER;

        let mut surf = Canvas::new(&mut buf, win_w, win_h, WIN_W);
        surf.backdrop(HEADER_H);

        // Title.
        draw_text(&mut surf, PAD, 22, 2, "KASHOT // CONVERT IMAGE", argb_to_kashot(LASER));
        draw_text(&mut surf, PAD, 50, 1, "Re-encode PNG / JPG / WEBP / BMP without leaving the tray.",
                  argb_to_kashot(TEXT_MUTED));

        // Section headers.
        if let Some(r) = self.rows.iter().find(|r| r.kind == WidgetKind::Source) {
            section_header(&mut surf, "SOURCE", r.rect.1 - 22);
        }
        if let Some(r) = self.rows.iter().find(|r| r.kind == WidgetKind::FormatPng) {
            section_header(&mut surf, "FORMAT", r.rect.1 - 22);
        }
        if let Some(r) = self.rows.iter().find(|r| r.kind == WidgetKind::ResizeSource) {
            section_header(&mut surf, "RESIZE  (downscale only)", r.rect.1 - 22);
        }
        // QUALITY section is meaningful only for formats with a quality
        // knob (JPG / WEBP). For PNG / BMP we skip both the section
        // header and the slider row entirely so the dialog doesn't show
        // a permanently-disabled control with an "n/a" placeholder.
        if self.format.supports_quality() {
            if let Some(r) = self.rows.iter().find(|r| r.kind == WidgetKind::Quality) {
                section_header(&mut surf, "QUALITY", r.rect.1 - 22);
            }
        }

        for (i, row) in self.rows.iter().enumerate() {
            if row.kind == WidgetKind::Quality && !self.format.supports_quality() { continue; }
            let hovered = self.hover == Some(i);
            render_row(&mut surf, row, hovered, &self.source, self.format, self.quality, self.resize);
        }

        // Status footer at the bottom.
        let footer_y = WIN_H as i32 - PAD - TEXT_H;
        match &self.status {
            Status::Idle => {}
            Status::Ok(path) => {
                let msg = format!("Saved: {}", path.display());
                draw_text(&mut surf, PAD, footer_y, 1, &msg, argb_to_kashot(OK_TINT));
            }
            Status::Err(e) => {
                draw_text(&mut surf, PAD, footer_y, 1, e, argb_to_kashot(DANGER));
            }
        }

        if let Err(e) = buf.present() { eprintln!("convert-image: buf.present: {e}"); }
    }
}

/// 100 % is lossless and needs nothing but the `image` crate. Below that the
/// bundled ffmpeg does the work, because `image` has no lossy WEBP encoder.
fn encode_webp(img: &image::DynamicImage, quality: u8, dst: &std::path::Path) -> Result<(), String> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    if quality >= 100 {
        return img.to_rgba8().save_with_format(dst, image::ImageFormat::WebP).map_err(|e| e.to_string());
    }
    let ffmpeg = crate::convert_video_form::locate_ffmpeg()
        .ok_or("ffmpeg not found. Set quality to 100% for lossless WEBP.")?;
    let rgba = img.to_rgba8();
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s"])
        .arg(format!("{}x{}", rgba.width(), rgba.height()))
        .args(["-i", "-", "-frames:v", "1", "-c:v", "libwebp", "-pix_fmt", "bgra", "-quality"])
        .arg(quality.to_string())
        .arg(dst)
        .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());
    // CREATE_NO_WINDOW: don't flash a console on Windows.
    #[cfg(target_os = "windows")]
    { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000); }
    let mut child = cmd.spawn().map_err(|e| format!("ffmpeg: {e}"))?;
    // Dropping stdin afterwards is what tells ffmpeg the picture is complete.
    let fed = child.stdin.take().map(|mut i| i.write_all(rgba.as_raw()));
    let out = child.wait_with_output().map_err(|e| format!("ffmpeg: {e}"))?;
    if out.status.success() && matches!(fed, Some(Ok(()))) { return Ok(()); }
    Err(webp_error(&String::from_utf8_lossy(&out.stderr)))
}

/// Some system ffmpeg builds (Homebrew's, for one) come without libwebp.
fn webp_error(stderr: &str) -> String {
    if stderr.contains("Unknown encoder") {
        return "this ffmpeg can't write WEBP. Set quality to 100% for lossless WEBP.".into();
    }
    stderr.lines().next().unwrap_or("ffmpeg failed").to_owned()
}

fn section_header<S: painter::Surface>(surf: &mut S, text: &str, y: i32) {
    draw_text(surf, PAD, y, 1, text, argb_to_kashot(SECTION_TINT));
    let tw = measure(text, 1);
    let rule_x0 = PAD + tw + 10;
    let rule_x1 = WIN_W as i32 - PAD;
    let rule_y  = y + TEXT_H / 2;
    fill_rect(surf, rule_x0, rule_y, rule_x1 - rule_x0, 1, argb_to_kashot(HEADER_RULE));
}

fn render_row<S: painter::Surface>(
    surf: &mut S, row: &Row,
    hovered: bool,
    source: &Option<PathBuf>,
    format: ImgFormat,
    quality: u8,
    resize:  ImgResize,
) {
    let (rx, ry, rw, rh) = row.rect;

    // Action-bar buttons.
    if matches!(row.kind, WidgetKind::Convert | WidgetKind::Close) {
        let is_primary = row.kind == WidgetKind::Convert;
        let border = if is_primary { LASER } else if hovered { LASER_DIM } else { PANEL_BORDER };
        let fill   = if is_primary && hovered { PRIMARY_HOVER } else if hovered { HOVER_FILL } else { Ink::NONE };
        if fill != Ink::NONE { fill_rect(surf, rx, ry, rw, rh, argb_to_kashot(fill)); }
        stroke_rect_argb(surf, rx, ry, rw, rh, argb_to_kashot(border));
        let tw = measure(row.label, 1);
        let tx = rx + (rw - tw) / 2;
        let ty = ry + (rh - TEXT_H) / 2;
        let color = if is_primary { LASER } else { TEXT_BRIGHT };
        draw_text(surf, tx, ty, 1, row.label, argb_to_kashot(color));
        return;
    }

    // Format + resize pills — common look, common picker.
    let format_pill = matches!(row.kind,
        WidgetKind::FormatPng | WidgetKind::FormatJpg
        | WidgetKind::FormatWebp | WidgetKind::FormatBmp);
    let resize_pill = matches!(row.kind,
        WidgetKind::ResizeSource | WidgetKind::Resize50 | WidgetKind::Resize25);
    if format_pill || resize_pill {
        let selected = match row.kind {
            WidgetKind::FormatPng  => format == ImgFormat::Png,
            WidgetKind::FormatJpg  => format == ImgFormat::Jpg,
            WidgetKind::FormatWebp => format == ImgFormat::Webp,
            WidgetKind::FormatBmp  => format == ImgFormat::Bmp,
            WidgetKind::ResizeSource => resize == ImgResize::Source,
            WidgetKind::Resize50     => resize == ImgResize::P50,
            WidgetKind::Resize25     => resize == ImgResize::P25,
            _                         => false,
        };
        let border = if selected { LASER } else if hovered { LASER_DIM } else { FIELD_BORDER };
        let fill   = if selected { SELECTED_FILL } else if hovered { HOVER_FILL } else { FIELD_BG };
        fill_rect(surf, rx, ry, rw, rh, argb_to_kashot(fill));
        stroke_rect_argb(surf, rx, ry, rw, rh, argb_to_kashot(border));
        // Format keeps the big 2x label; resize uses scale=1 so the
        // secondary control is visually subordinate to the format choice.
        let label_scale = if format_pill { 2 } else { 1 };
        let tw = measure(row.label, label_scale);
        let tx = rx + (rw - tw) / 2;
        let ty = ry + (rh - text_h(label_scale)) / 2;
        let color = if selected { LASER } else { TEXT_BRIGHT };
        draw_text(surf, tx, ty, label_scale, row.label, argb_to_kashot(color));
        return;
    }

    // Setting rows (Source, Quality) — label on the left.
    if hovered && row.kind == WidgetKind::Source {
        fill_rect(surf, rx, ry, rw, rh, argb_to_kashot(HOVER_FILL));
    }
    let label_y = ry + (rh - TEXT_H) / 2;
    draw_text(surf, rx + 6, label_y, 1, row.label, argb_to_kashot(TEXT_BRIGHT));

    let val_x = rx + LABEL_W;
    let val_w = rw - LABEL_W - 4;
    let val_y = ry + 4;
    let val_h = rh - 8;

    match row.kind {
        WidgetKind::Source => {
            let browse_w = 90;
            let path_w   = val_w - browse_w - 8;
            fill_rect(surf, val_x, val_y, path_w, val_h, argb_to_kashot(FIELD_BG));
            stroke_rect_argb(surf, val_x, val_y, path_w, val_h, argb_to_kashot(FIELD_BORDER));
            let val = source.as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| "(pick an image)".to_owned());
            let truncated = truncate_for(&val, path_w - 14);
            let ty = val_y + (val_h - TEXT_H) / 2;
            let color = if source.is_some() { TEXT_BRIGHT } else { TEXT_DIM };
            draw_text(surf, val_x + 7, ty, 1, &truncated, argb_to_kashot(color));
            let bx = val_x + path_w + 8;
            let by = val_y;
            let bw = browse_w;
            let bh = val_h;
            stroke_rect_argb(surf, bx, by, bw, bh, argb_to_kashot(if hovered { LASER_DIM } else { FIELD_BORDER }));
            let label = "Browse...";
            let tw = measure(label, 1);
            let tx = bx + (bw - tw) / 2;
            let ty = by + (bh - TEXT_H) / 2;
            draw_text(surf, tx, ty, 1, label, argb_to_kashot(TEXT_BRIGHT));
        }
        WidgetKind::Quality => {
            draw_slider(surf, val_x, val_y, val_w, val_h, quality as f32 / 100.0);
        }
        _ => {}
    }
}

// ── tiny rendering helpers ──────────────────────────────────────────────────

#[cfg(test)]
mod webp_tests {
    use super::*;

    #[test]
    fn a_missing_webp_encoder_says_what_to_do() {
        assert!(webp_error("[vost#0:0 @ 0x1] Unknown encoder 'libwebp'").contains("100%"));
        assert_eq!(webp_error("disk full\nmore"), "disk full");
        assert_eq!(webp_error(""), "ffmpeg failed");
    }

    #[test]
    fn webp_quality_changes_the_file_size() {
        if crate::convert_video_form::locate_ffmpeg().is_none() { return; }
        let img = image::DynamicImage::ImageRgba8(image::RgbaImage::from_fn(256, 256, |x, y| {
            image::Rgba([(x * y) as u8, (x * 7 ^ y) as u8, (x + y * 3) as u8, 255])
        }));
        let dir = std::env::temp_dir().join(format!("kashot-webp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let size = |q: u8| {
            let path = dir.join(format!("{q}.webp"));
            encode_webp(&img, q, &path).unwrap();
            assert_eq!(image::image_dimensions(&path).unwrap(), (256, 256));
            std::fs::metadata(&path).unwrap().len()
        };
        let (low, high, lossless) = (size(20), size(90), size(100));
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(low < high && high < lossless, "{low} {high} {lossless}");
    }
}

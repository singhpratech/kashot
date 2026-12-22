//! Real Kashot — Settings window.
//!
//! Borderless winit + softbuffer + the in-tree bitmap font. Same lifecycle
//! pattern as `PinView` / `Overlay`: TrayApp owns an `Option<SettingsView>`,
//! dispatches `WindowEvent`s by `WindowId`, and polls `outcome` after each
//! event to learn when the user saved or cancelled.
//!
//! Layout — four grouped sections, all keyboard- and mouse-driven:
//!
//!   PATHS         Screenshots folder (path display + Browse…)
//!                 Recordings folder  (path display + Browse…)
//!                 Save screenshots as (cycles PNG / JPG / BMP)
//!   HOTKEYS       Capture region     (live binding + REBIND button →
//!                                      capture next keypress)
//!                 Capture full screen (same, plus CLEAR — optional)
//!                 Record screen       (same, plus CLEAR — optional)
//!   WATERMARK     Enabled (toggle pill)
//!                 Text    (editable, focus on click, types live)
//!                 Position (cycles TopLeft → TopRight → BottomRight → BottomLeft)
//!                 Opacity  (cycles 25 / 50 / 75 / 100 %)
//!   APPEARANCE    Theme   (cycles Light / Dark)
//!                 Start with system (toggle pill)
//!
//! The "Edit as JSON" button in the action bar still opens settings.json in
//! the user's default editor — useful as an escape hatch when the rebind
//! widget doesn't know a particular key (the supported set covers letters,
//! digits, F1–F12, arrows, navigation cluster, PrintScreen, ScrollLock,
//! Pause).

use std::num::NonZeroU32;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use anyhow::{anyhow, Result};
use softbuffer::{Context, Surface};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};
use winit::window::{CursorIcon, Window, WindowAttributes, WindowId};

use kashot_core::{AppSettings, Hotkey, Modifiers as HkMods};
use kashot_core::hotkeys::{conflict_message, HotkeyAction};
use kashot_core::settings::{vk_label, ScreenshotFormat, WatermarkAnchor};
use kashot_core::ThemeName;

use crate::dialog::*;
use crate::painter;


// ── geometry ────────────────────────────────────────────────────────────────
const WIN_W: u32 = 640;
// Two extra hotkey rows over the single-binding layout this dialog started
// with, each ROW_H plus the 8 px inter-row gap. The bottom margin is a
// padding band rather than the taller footer strip the convert dialogs
// reserve: the only message this dialog shows inline is the hotkey-conflict
// one, and that renders under the HOTKEYS block next to the rows it is
// about. The window doesn't scroll, so on a screen too short for it
// `dialog::placement` shrinks the whole thing instead.
const WIN_H: u32 = 720;
const ROW_GAP: i32 = 6;
const PAD:   i32 = 22;
const ROW_H: i32 = 34;
const LABEL_W: i32 = 200;
const BTN_H: i32 = 30;
// Buttons that sit inside a hotkey row, right-anchored: REBIND on the edge,
// CLEAR to its left on the two optional actions.
const REBIND_W: i32 = 100;
const CLEAR_W:  i32 = 76;
// Header band carries the brand strip on top and the action buttons (Save /
// Cancel / Edit-as-JSON) anchored to its right side. Bigger than the body
// padding so the buttons have generous click targets.
const HEADER_H: i32 = 84;
// No footer rule anymore — the action buttons moved into the header.
const FOOTER_H: i32 = 28;

// Caret blink period (ms).
const CARET_BLINK_MS: u128 = 530;

#[derive(Clone, Copy, PartialEq, Eq)]
enum WidgetKind {
    SaveFolder,
    RecordingsFolder,
    /// File type screenshots are saved as; cycles PNG / JPG / BMP.
    Format,
    /// Read-out box for one action's binding.
    HotkeyDisplay(HotkeyAction),
    /// "REBIND" button: arms capture of the next keypress for that action.
    HotkeyRebind(HotkeyAction),
    /// "CLEAR" button, only laid out for the optional actions.
    HotkeyClear(HotkeyAction),
    WatermarkToggle,
    WatermarkText,
    WatermarkPos,
    WatermarkOpacity,
    ThemeCycle,
    StartWithOs,
    OpenJson,
    SaveBtn,
    CancelBtn,
}

struct Row {
    kind:  WidgetKind,
    label: &'static str,
    rect:  (i32, i32, i32, i32),
}

pub enum SettingsOutcome {
    /// User clicked [Save]; tray loop applies + persists.
    Saved(AppSettings),
    /// User clicked [Cancel] or hit Esc.
    Cancelled,
    /// User clicked [Edit as JSON]; tray loop should shell-open the config
    /// path. The view stays open so subsequent edits land in the draft when
    /// the user re-opens it.
    OpenJson,
}

pub struct SettingsView {
    window:  Rc<Window>,
    _ctx:    Context<Rc<Window>>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    draft:   AppSettings,
    rows:    Vec<Row>,
    cursor:  (i32, i32),
    hover:   Option<usize>,
    /// Index in `rows` of the watermark-text field while the user is editing.
    /// `None` if no input has focus.
    focus:   Option<usize>,
    /// Wall-clock at which the caret was last reset (used for blink phase).
    caret_t: Instant,
    /// True while the user is left-dragging the opacity slider knob. We
    /// capture the drag once mouse-down lands on the track and keep
    /// updating the opacity value as the cursor moves until release.
    dragging_opacity: bool,
    /// The action whose row is in "press a key" capture mode, if any. The
    /// next non-modifier `KeyboardInput::Pressed` event commits its binding;
    /// `Esc` cancels and reverts to `hotkey_before_capture`.
    capturing_hotkey: Option<HotkeyAction>,
    /// Snapshot of the binding the captured action had before the user
    /// pressed REBIND, so Esc can roll back the draft without disk
    /// persistence. `None` when that action was unbound.
    hotkey_before_capture: Option<Hotkey>,
    /// Latest live modifier state, tracked via `WindowEvent::ModifiersChanged`.
    /// The `KeyboardInput` event doesn't carry modifier info on its own.
    mods_state: ModifiersState,
    /// Inline validation message drawn under the HOTKEYS block, in the same
    /// tint the convert dialogs use for failures. Set when Save is refused
    /// because two actions share a chord; cleared by the next rebind or
    /// clear.
    error:   Option<String>,
    pub outcome: Option<SettingsOutcome>,
}

impl SettingsView {
    pub fn new(loop_target: &ActiveEventLoop, current: AppSettings) -> Result<Self> {
        let (size, origin) = placement(loop_target, WIN_W, WIN_H);
        let attrs = WindowAttributes::default()
            .with_title("KAShot — Settings")
            .with_decorations(true)
            .with_resizable(false)
            .with_inner_size(size)
            .with_position(origin)
            .with_window_icon(crate::brand_icon::shared());

        let window = loop_target
            .create_window(attrs)
            .map(Rc::new)
            .map_err(|e| anyhow!("create_window (settings): {e}"))?;

        // KAShot runs as a menu-bar/tray agent, so on macOS there is no Dock
        // icon to click if this opens behind the frontmost app. Ask for focus
        // explicitly; on Windows/Linux it is a harmless raise.
        window.focus_window();
        window.set_cursor(CursorIcon::Default);
        let ctx = Context::new(window.clone())
            .map_err(|e| anyhow!("softbuffer Context::new (settings): {e}"))?;
        let surface = Surface::new(&ctx, window.clone())
            .map_err(|e| anyhow!("softbuffer Surface::new (settings): {e}"))?;

        let mut me = SettingsView {
            window, _ctx: ctx, surface,
            draft: current,
            rows: Vec::new(),
            cursor: (0, 0),
            hover: None,
            focus: None,
            caret_t: Instant::now(),
            dragging_opacity: false,
            capturing_hotkey: None,
            hotkey_before_capture: None,
            mods_state: ModifiersState::empty(),
            error: None,
            outcome: None,
        };
        me.rows = me.build_rows();
        me.redraw();
        Ok(me)
    }

    pub fn window_id(&self) -> WindowId { self.window.id() }

    /// settings.json changed on disk while the dialog was open: show the new
    /// values, so Save doesn't put the old ones back.
    pub fn reload(&mut self, from_disk: AppSettings) {
        self.draft = from_disk;
        self.window.request_redraw();
    }

    pub fn handle_event(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.outcome = Some(SettingsOutcome::Cancelled);
            }
            WindowEvent::ModifiersChanged(mods) => {
                // Track the live modifier mask so the rebind capture step can
                // pair `Ctrl+Shift+P` together — `KeyboardInput` on its own
                // doesn't carry modifier info in winit 0.30.
                self.mods_state = mods.state();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = to_logical(&self.window, WIN_W, position);
                // Continue any active opacity drag — the slider tracks the
                // cursor's X coord even when the cursor leaves the row.
                if self.dragging_opacity {
                    self.set_opacity_from_cursor_x();
                }
                let new_hover = self.hit_test(self.cursor.0, self.cursor.1);
                let want_cursor = match new_hover.and_then(|i| Some(self.rows[i].kind)) {
                    Some(WidgetKind::WatermarkText) => CursorIcon::Text,
                    Some(_)                          => CursorIcon::Pointer,
                    None                             => CursorIcon::Default,
                };
                self.window.set_cursor(want_cursor);
                if new_hover != self.hover {
                    self.hover = new_hover;
                    self.window.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left, ..
            } => {
                if self.dragging_opacity {
                    self.dragging_opacity = false;
                    self.window.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left, ..
            } => {
                let hit = self.hit_test(self.cursor.0, self.cursor.1);
                // Focus management: clicking the text field focuses it; clicking
                // anything else (or empty space) defocuses.
                match hit.and_then(|i| Some(self.rows[i].kind)) {
                    Some(WidgetKind::WatermarkText) => {
                        self.focus = hit;
                        self.caret_t = Instant::now();
                        self.window.request_redraw();
                    }
                    _ => {
                        if self.focus.is_some() {
                            self.focus = None;
                            self.window.request_redraw();
                        }
                    }
                }
                if let Some(i) = hit {
                    self.activate(i);
                }
            }
            WindowEvent::KeyboardInput { event: key_ev, .. } => {
                if self.capturing_hotkey.is_some() {
                    self.on_capture_key(key_ev);
                } else {
                    self.on_key(key_ev);
                }
            }
            WindowEvent::Resized(_) | WindowEvent::RedrawRequested => self.redraw(),
            _ => {}
        }
    }

    fn on_key(&mut self, ev: winit::event::KeyEvent) {
        if ev.state != ElementState::Pressed { return; }
        // Esc always cancels.
        if matches!(ev.logical_key, Key::Named(NamedKey::Escape)) {
            if self.focus.is_some() {
                self.focus = None;
                self.window.request_redraw();
            } else {
                self.outcome = Some(SettingsOutcome::Cancelled);
            }
            return;
        }
        // Routing while a text field has focus.
        let Some(focus_idx) = self.focus else {
            // No focus — Enter saves, Tab moves nothing yet.
            if matches!(ev.logical_key, Key::Named(NamedKey::Enter)) {
                self.try_save();
            }
            return;
        };
        let kind = self.rows[focus_idx].kind;
        if kind != WidgetKind::WatermarkText { return; }
        match ev.logical_key {
            Key::Named(NamedKey::Enter) | Key::Named(NamedKey::Tab) => {
                self.focus = None;
                self.window.request_redraw();
            }
            Key::Named(NamedKey::Backspace) => {
                self.draft.watermark_text.pop();
                self.caret_t = Instant::now();
                self.window.request_redraw();
            }
            Key::Named(NamedKey::Space) => {
                if self.draft.watermark_text.len() < 64 {
                    self.draft.watermark_text.push(' ');
                    self.caret_t = Instant::now();
                    self.window.request_redraw();
                }
            }
            Key::Character(ref s) => {
                for ch in s.chars() {
                    if !ch.is_control() && self.draft.watermark_text.len() < 64 {
                        self.draft.watermark_text.push(ch);
                    }
                }
                self.caret_t = Instant::now();
                self.window.request_redraw();
            }
            _ => {}
        }
    }

    /// Hotkey-capture key handler. Active only while `capturing_hotkey` is
    /// set. Eats every key event so they don't fall through into the regular
    /// `on_key` text-input path.
    ///
    /// Behavior:
    /// - `Esc` cancels capture and rolls back to `hotkey_before_capture`.
    /// - A bare modifier press (Ctrl / Shift / Alt / Super) is ignored —
    ///   we want a real key alongside the modifiers.
    /// - Any supported `KeyCode` commits the binding using the live
    ///   `mods_state` mask. The draft is mutated; persistence waits for the
    ///   Save button (or rolls back on Cancel).
    /// - Unsupported keys ignore the press; the user can hit `Esc` and use
    ///   the "Edit as JSON" escape hatch for exotic keys.
    fn on_capture_key(&mut self, ev: winit::event::KeyEvent) {
        if ev.state != ElementState::Pressed { return; }
        let Some(action) = self.capturing_hotkey else { return; };
        // Esc always aborts capture and reverts the draft.
        if matches!(ev.logical_key, Key::Named(NamedKey::Escape)) {
            self.draft.set_hotkey_for(action, self.hotkey_before_capture);
            self.capturing_hotkey = None;
            self.window.request_redraw();
            return;
        }
        let PhysicalKey::Code(code) = ev.physical_key else {
            // Unidentified physical key — keep waiting.
            return;
        };
        // Bare modifier press → keep waiting for a non-modifier.
        if is_modifier_code(code) { return; }
        let Some(vk) = keycode_to_vk(code) else {
            // Unsupported key — hold the user in capture mode so they can
            // try another key or hit Esc.
            return;
        };
        let hk = Hotkey {
            modifiers:   mods_state_to_hk(self.mods_state),
            virtual_key: vk,
        };
        self.draft.set_hotkey_for(action, Some(hk));
        self.capturing_hotkey = None;
        // The binding just changed, so whatever the last Save complained
        // about may well be resolved — let the next Save re-check instead of
        // leaving a stale message on screen.
        self.error = None;
        self.window.request_redraw();
    }

    /// Commit the draft, unless two actions are bound to the same chord.
    ///
    /// A duplicate is not something the OS can arbitrate for us: on Windows
    /// the second `RegisterHotKey` just fails, and under X11 both grabs land
    /// on one key so whichever binding we happen to match first silently
    /// wins. Refusing the save and naming both rows is the only outcome the
    /// user can act on, so the dialog stays open with the message in the
    /// footer.
    fn try_save(&mut self) {
        if let Some((a, b)) = self.draft.hotkey_conflict() {
            let chord = self.draft.hotkey_for(a).unwrap_or_default();
            self.error = Some(conflict_message(a, b, chord));
            self.window.request_redraw();
            return;
        }
        self.error = None;
        self.outcome = Some(SettingsOutcome::Saved(self.draft.clone()));
    }

    /// Snap the watermark opacity to the cursor's X position on the slider.
    fn set_opacity_from_cursor_x(&mut self) {
        let Some(row) = self.rows.iter().find(|r| r.kind == WidgetKind::WatermarkOpacity) else { return; };
        let track = slider_track(row.rect.0 + LABEL_W, row.rect.2 - LABEL_W - 4);
        self.draft.watermark_opacity = slider_value(track, self.cursor.0);
        self.window.request_redraw();
    }

    fn hit_test(&self, x: i32, y: i32) -> Option<usize> {
        // Reverse so action-bar buttons on top of any overlapping layout win.
        self.rows.iter().enumerate().rev().find_map(|(i, r)| {
            let (rx, ry, rw, rh) = r.rect;
            if x >= rx && x < rx + rw && y >= ry && y < ry + rh { Some(i) } else { None }
        })
    }

    fn activate(&mut self, idx: usize) {
        let kind = self.rows[idx].kind;
        match kind {
            WidgetKind::SaveFolder => {
                let starting = if self.draft.save_directory.is_empty() {
                    directories::UserDirs::new()
                        .and_then(|u| u.picture_dir().map(|p| p.to_path_buf()))
                        .unwrap_or_else(std::env::temp_dir)
                } else {
                    PathBuf::from(&self.draft.save_directory)
                };
                if let Some(p) = rfd::FileDialog::new()
                    .set_title("KAShot — Screenshots folder")
                    .set_directory(&starting)
                    .pick_folder()
                {
                    self.draft.save_directory = p.to_string_lossy().to_string();
                }
            }
            WidgetKind::RecordingsFolder => {
                let starting = if self.draft.recordings_directory.is_empty() {
                    directories::UserDirs::new()
                        .and_then(|u| u.video_dir().map(|p| p.to_path_buf()))
                        .unwrap_or_else(std::env::temp_dir)
                } else {
                    PathBuf::from(&self.draft.recordings_directory)
                };
                if let Some(p) = rfd::FileDialog::new()
                    .set_title("KAShot — Recordings folder")
                    .set_directory(&starting)
                    .pick_folder()
                {
                    self.draft.recordings_directory = p.to_string_lossy().to_string();
                }
            }
            WidgetKind::ThemeCycle => {
                let next = match self.draft.theme() {
                    ThemeName::Dark  => ThemeName::Light,
                    ThemeName::Light => ThemeName::Dark,
                };
                self.draft.theme = next.as_str().to_owned();
                // Previewed right here; the tray loop puts the saved theme
                // back if the user cancels.
                set_theme(next);
            }
            WidgetKind::Format => {
                let next = ScreenshotFormat::parse(&self.draft.screenshot_format).next();
                self.draft.screenshot_format = next.as_str().to_owned();
            }
            WidgetKind::WatermarkToggle => {
                self.draft.watermark_enabled = !self.draft.watermark_enabled;
            }
            WidgetKind::WatermarkText => {
                // Click handled in MouseInput branch — focusing the field.
                // Nothing extra to do here.
            }
            WidgetKind::WatermarkPos => {
                let next = match WatermarkAnchor::parse(&self.draft.watermark_position) {
                    WatermarkAnchor::TopLeft     => "TopRight",
                    WatermarkAnchor::TopRight    => "BottomRight",
                    WatermarkAnchor::BottomRight => "BottomLeft",
                    WatermarkAnchor::BottomLeft  => "TopLeft",
                };
                self.draft.watermark_position = next.to_owned();
            }
            WidgetKind::WatermarkOpacity => {
                // Click anywhere on the slider track → jump to that value;
                // hold-and-drag → continue tracking the cursor until mouse
                // release. The drag flag is cleared on `MouseInput::Released`.
                self.dragging_opacity = true;
                self.set_opacity_from_cursor_x();
            }
            WidgetKind::StartWithOs => {
                self.draft.start_with_windows = !self.draft.start_with_windows;
            }
            WidgetKind::HotkeyDisplay(_) => {
                // Clicking the display box itself is a no-op — the user has
                // to hit REBIND. Avoids accidental re-capture from a stray
                // click on the green border.
            }
            WidgetKind::HotkeyRebind(action) => {
                // Snapshot the current binding so Esc during capture can
                // roll back. Tray-loop has already unregistered every global
                // hotkey while Settings is open, so the user can press the
                // current PrintScreen freely without it firing.
                self.hotkey_before_capture = self.draft.hotkey_for(action);
                self.capturing_hotkey = Some(action);
                // Drop any text-field focus so caret blink doesn't compete
                // for redraws.
                self.focus = None;
            }
            WidgetKind::HotkeyClear(action) => {
                // Only laid out for the optional actions, so this can never
                // strip the mandatory capture binding.
                self.draft.set_hotkey_for(action, None);
                self.capturing_hotkey = None;
                self.error = None;
            }
            WidgetKind::OpenJson => {
                self.outcome = Some(SettingsOutcome::OpenJson);
                return;
            }
            WidgetKind::SaveBtn => {
                self.try_save();
                return;
            }
            WidgetKind::CancelBtn => {
                self.outcome = Some(SettingsOutcome::Cancelled);
                return;
            }
        }
        self.window.request_redraw();
    }

    /// Lay out section headers + every row. Sections are spaced apart with
    /// a single section-rule line between them. Row rect spans the full
    /// content width; the value half is computed inside `render_row`.
    ///
    /// Action buttons (Save / Cancel / Edit as JSON) are pinned to the
    /// right side of the header band at the very top — clicking them is
    /// the user's commit/abort action so they want to be reachable
    /// without scrolling, like a real app's toolbar.
    fn build_rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        let x = PAD;
        let row_w = WIN_W as i32 - PAD * 2;

        // Header action bar — Edit-as-JSON sits leftmost on the right
        // side, then Cancel, then the primary Save button.
        let header_btn_y = (HEADER_H - BTN_H) / 2 + 4;
        let save_w   = 96;
        let cancel_w = 96;
        let edit_w   = 120;
        let save_x   = WIN_W as i32 - PAD - save_w;
        let cancel_x = save_x   - 10 - cancel_w;
        let edit_x   = cancel_x - 10 - edit_w;
        rows.push(Row { kind: WidgetKind::OpenJson,  label: "Edit as JSON", rect: (edit_x,   header_btn_y, edit_w,   BTN_H) });
        rows.push(Row { kind: WidgetKind::CancelBtn, label: "Cancel",       rect: (cancel_x, header_btn_y, cancel_w, BTN_H) });
        rows.push(Row { kind: WidgetKind::SaveBtn,   label: "Save",         rect: (save_x,   header_btn_y, save_w,   BTN_H) });

        // Content rows start below the header band + first section title.
        let mut y = HEADER_H + 14 + 18;

        // PATHS
        rows.push(Row { kind: WidgetKind::SaveFolder,       label: "Screenshots folder", rect: (x, y, row_w, ROW_H) }); y += ROW_H + ROW_GAP;
        rows.push(Row { kind: WidgetKind::RecordingsFolder, label: "Recordings folder",  rect: (x, y, row_w, ROW_H) }); y += ROW_H + ROW_GAP;
        rows.push(Row { kind: WidgetKind::Format, label: "Save screenshots as", rect: (x, y, row_w, ROW_H) }); y += ROW_H + 22;

        // HOTKEYS — one row per action: a display box filling the left part
        // of the value column, REBIND anchored to the right edge, and CLEAR
        // just inside it on the two optional actions. The buttons are their
        // own rows laid out over the display row's rect; `hit_test` scans in
        // reverse, so they win the click.
        y += 18;
        for action in HotkeyAction::ALL {
            rows.push(Row { kind:  WidgetKind::HotkeyDisplay(action),
                            label: action.label(),
                            rect:  (x, y, row_w, ROW_H) });
            let rebind_x = x + row_w - REBIND_W;
            rows.push(Row { kind:  WidgetKind::HotkeyRebind(action),
                            label: "REBIND",
                            rect:  (rebind_x, y, REBIND_W, ROW_H) });
            if action.is_optional() {
                rows.push(Row { kind:  WidgetKind::HotkeyClear(action),
                                label: "CLEAR",
                                rect:  (rebind_x - 8 - CLEAR_W, y, CLEAR_W, ROW_H) });
            }
            y += ROW_H + ROW_GAP;
        }
        // Taller than the usual inter-section gap: the hotkey-conflict
        // message renders in here, between the last binding row and the
        // WATERMARK header.
        y += 24;

        // WATERMARK header takes 18px above its first row.
        y += 18;
        rows.push(Row { kind: WidgetKind::WatermarkToggle,  label: "Enabled",   rect: (x, y, row_w, ROW_H) }); y += ROW_H + ROW_GAP;
        rows.push(Row { kind: WidgetKind::WatermarkText,    label: "Text",      rect: (x, y, row_w, ROW_H) }); y += ROW_H + ROW_GAP;
        rows.push(Row { kind: WidgetKind::WatermarkPos,     label: "Position",  rect: (x, y, row_w, ROW_H) }); y += ROW_H + ROW_GAP;
        rows.push(Row { kind: WidgetKind::WatermarkOpacity, label: "Opacity",   rect: (x, y, row_w, ROW_H) }); y += ROW_H + 22;

        // APPEARANCE
        y += 18;
        rows.push(Row { kind: WidgetKind::ThemeCycle,  label: "Theme",             rect: (x, y, row_w, ROW_H) }); y += ROW_H + ROW_GAP;
        rows.push(Row { kind: WidgetKind::StartWithOs, label: "Start with system", rect: (x, y, row_w, ROW_H) }); y += ROW_H;

        let _ = y;
        rows
    }

    fn redraw(&mut self) {
        let phys = self.window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(phys.width), NonZeroU32::new(phys.height))
            else { return; };
        if let Err(e) = self.surface.resize(w, h) {
            eprintln!("settings: surface.resize: {e}"); return;
        }
        let mut buf = match self.surface.buffer_mut() {
            Ok(b) => b,
            Err(e) => { eprintln!("settings: buffer_mut: {e}"); return; }
        };
        let win_w = w.get() as usize;
        let win_h = h.get() as usize;

        // Background — slim header band slightly lighter; body solid.
        let _ = FOOTER_H;

        let mut surf = Canvas::new(&mut buf, win_w, win_h, WIN_W);
        surf.backdrop(HEADER_H);

        // Title strip.
        draw_text(&mut surf, PAD, 18, 2, "KASHOT // SETTINGS",  argb_to_kashot(LASER));
        // Subtitle must clear the right-anchored action bar (Edit-as-JSON
        // starts at x=238). At scale 1 each glyph advances 6px from PAD=22,
        // so keep this string short enough to end well before the buttons.
        draw_text(&mut surf, PAD, 44, 1, "Capture, watermark, appearance.",
                  argb_to_kashot(TEXT_MUTED));

        // Section headers — anchored relative to their first row.
        if let Some(r) = self.rows.iter().find(|r| r.kind == WidgetKind::SaveFolder) {
            section_header(&mut surf, "PATHS", r.rect.1 - 22);
        }
        if let Some(r) = self.rows.iter().find(|r| matches!(r.kind, WidgetKind::HotkeyDisplay(_))) {
            section_header(&mut surf, "HOTKEYS", r.rect.1 - 22);
        }
        if let Some(r) = self.rows.iter().find(|r| r.kind == WidgetKind::WatermarkToggle) {
            section_header(&mut surf, "WATERMARK", r.rect.1 - 22);
        }
        if let Some(r) = self.rows.iter().find(|r| r.kind == WidgetKind::ThemeCycle) {
            section_header(&mut surf, "APPEARANCE", r.rect.1 - 22);
        }

        let caret_visible = ((self.caret_t.elapsed().as_millis() / CARET_BLINK_MS) % 2) == 0;
        let capturing = self.capturing_hotkey;
        for (i, row) in self.rows.iter().enumerate() {
            let hovered = self.hover == Some(i);
            let focused = self.focus == Some(i);
            render_row(&mut surf, row, hovered, focused, caret_visible, capturing, &self.draft);
        }

        // Inline validation, in the same danger tint the convert dialogs
        // use — but parked directly under the HOTKEYS block instead of at
        // the window's bottom edge, because that's the section it is about
        // and the gap before the WATERMARK header is already reserved.
        if let Some(msg) = &self.error {
            if let Some(r) = self.rows.iter().rev()
                .find(|r| matches!(r.kind, WidgetKind::HotkeyDisplay(_)))
            {
                draw_text(&mut surf, PAD, r.rect.1 + ROW_H + 6, 1, msg,
                          argb_to_kashot(DANGER));
            }
        }

        if let Err(e) = buf.present() {
            eprintln!("settings: buf.present: {e}");
        }

        // When the watermark text field is focused, keep the caret blink
        // animation going by requesting another redraw after the next blink
        // frame would land.
        if self.focus.is_some() {
            self.window.request_redraw();
        }
    }

}

fn section_header<S: painter::Surface>(surf: &mut S, text: &str, y: i32) {
    draw_text(surf, PAD, y, 1, text, argb_to_kashot(SECTION_TINT));
    let tw = measure(text, 1);
    // Right-side rule from after the section title to the content edge.
    let rule_x0 = PAD + tw + 10;
    let rule_x1 = WIN_W as i32 - PAD;
    let rule_y  = y + TEXT_H / 2;
    fill_rect(surf, rule_x0, rule_y, rule_x1 - rule_x0, 1, argb_to_kashot(HEADER_RULE));
}

fn render_row<S: painter::Surface>(
    surf: &mut S, row: &Row,
    hovered: bool, focused: bool, caret_visible: bool,
    capturing_hotkey: Option<HotkeyAction>,
    draft: &AppSettings,
) {
    let (rx, ry, rw, rh) = row.rect;

    // ── Action-bar buttons ─────────────────────────────────────────────────
    if matches!(row.kind, WidgetKind::SaveBtn | WidgetKind::CancelBtn | WidgetKind::OpenJson) {
        let is_primary = row.kind == WidgetKind::SaveBtn;
        let border = if is_primary { LASER } else if hovered { LASER_DIM } else { PANEL_BORDER };
        let fill   = if is_primary && hovered { PRIMARY_HOVER } else if hovered { HOVER_FILL } else { Ink::NONE };
        if fill != Ink::NONE {
            fill_rect(surf, rx, ry, rw, rh, argb_to_kashot(fill));
        }
        stroke_rect_argb(surf, rx, ry, rw, rh, argb_to_kashot(border));
        let tw = measure(row.label, 1);
        let tx = rx + (rw - tw) / 2;
        let ty = ry + (rh - TEXT_H) / 2;
        let color = if is_primary { LASER } else { TEXT_BRIGHT };
        draw_text(surf, tx, ty, 1, row.label, argb_to_kashot(color));
        return;
    }

    // ── CLEAR button (unbinds an optional action) ──────────────────────────
    if let WidgetKind::HotkeyClear(action) = row.kind {
        // Dimmed when there is nothing to clear, so the row reads as
        // "already unbound" rather than as a button that did nothing.
        let bound  = draft.hotkey_for(action).is_some();
        let border = if hovered && bound { LASER_DIM } else { FIELD_BORDER };
        if hovered && bound {
            fill_rect(surf, rx, ry, rw, rh, argb_to_kashot(HOVER_FILL));
        }
        stroke_rect_argb(surf, rx, ry, rw, rh, argb_to_kashot(border));
        let tw = measure(row.label, 1);
        let tx = rx + (rw - tw) / 2;
        let ty = ry + (rh - TEXT_H) / 2;
        let color = if bound { TEXT_BRIGHT } else { TEXT_DIM };
        draw_text(surf, tx, ty, 1, row.label, argb_to_kashot(color));
        return;
    }

    // ── REBIND button (sits to the right of the HotkeyDisplay box) ─────────
    if let WidgetKind::HotkeyRebind(action) = row.kind {
        let active = capturing_hotkey == Some(action);
        let border = if active { LASER } else if hovered { LASER_DIM } else { FIELD_BORDER };
        let fill   = if active { PRIMARY_HOVER } else if hovered { HOVER_FILL } else { Ink::NONE };
        if fill != Ink::NONE {
            fill_rect(surf, rx, ry, rw, rh, argb_to_kashot(fill));
        }
        stroke_rect_argb(surf, rx, ry, rw, rh, argb_to_kashot(border));
        // Label flips while we're listening for a key so the user knows the
        // button "armed" the capture state, even though the actual readout
        // lives in the display box to the left.
        let label = if active { "LISTENING" } else { row.label };
        let tw = measure(label, 1);
        let tx = rx + (rw - tw) / 2;
        let ty = ry + (rh - TEXT_H) / 2;
        let color = if active { LASER } else { TEXT_BRIGHT };
        draw_text(surf, tx, ty, 1, label, argb_to_kashot(color));
        return;
    }

    // ── Setting rows ───────────────────────────────────────────────────────
    if hovered { fill_rect(surf, rx, ry, rw, rh, argb_to_kashot(HOVER_FILL)); }

    let label_y = ry + (rh - TEXT_H) / 2;
    draw_text(surf, rx + 6, label_y, 1, row.label, argb_to_kashot(TEXT_BRIGHT));

    // Geometry of the value half: starts right of the label column, ends at
    // the row edge. Folder rows reserve a "Browse…" button on the right.
    let val_x = rx + LABEL_W;
    let val_w = rw - LABEL_W - 4;
    let val_y = ry + 4;
    let val_h = rh - 8;

    match row.kind {
        WidgetKind::SaveFolder | WidgetKind::RecordingsFolder => {
            let browse_w = 80;
            let path_w   = val_w - browse_w - 8;
            // path field
            fill_rect(surf, val_x, val_y, path_w, val_h, argb_to_kashot(FIELD_BG));
            stroke_rect_argb(surf, val_x, val_y, path_w, val_h, argb_to_kashot(FIELD_BORDER));
            let val = match row.kind {
                // Pre-populate both folder fields with the actual resolved
                // path when no explicit value is set, so users see exactly
                // where output is going (matches what `save_directory` /
                // `recordings_directory_for` in tray_loop.rs pick at
                // runtime).
                WidgetKind::SaveFolder => folder_or_default_picture(&draft.save_directory),
                _                      => folder_or_default_video(&draft.recordings_directory),
            };
            let truncated = truncate_for(&val, path_w - 16);
            let ty = val_y + (val_h - TEXT_H) / 2;
            // Dim the path when it's the resolved fallback (no explicit value
            // in settings) so the user can tell at a glance "this hasn't been
            // customized yet".
            let user_set = match row.kind {
                WidgetKind::SaveFolder       => !draft.save_directory.is_empty(),
                WidgetKind::RecordingsFolder => !draft.recordings_directory.is_empty(),
                _                            => true,
            };
            let color = if user_set { TEXT_BRIGHT } else { TEXT_MUTED };
            draw_text(surf, val_x + 8, ty, 1, &truncated, argb_to_kashot(color));
            // Browse… button
            let bx = val_x + path_w + 8;
            let by = val_y;
            let bw = browse_w;
            let bh = val_h;
            let b_border = if hovered { LASER_DIM } else { FIELD_BORDER };
            stroke_rect_argb(surf, bx, by, bw, bh, argb_to_kashot(b_border));
            let label = "Browse...";
            let tw = measure(label, 1);
            let tx = bx + (bw - tw) / 2;
            let ty = by + (bh - TEXT_H) / 2;
            draw_text(surf, tx, ty, 1, label, argb_to_kashot(TEXT_BRIGHT));
        }
        WidgetKind::HotkeyDisplay(action) => {
            // The display box sits in the value column but stops short of
            // the REBIND button (which is its own row laid out on top of
            // this rect, anchored right), and of CLEAR where that exists.
            // Reserve their footprints plus an 8 px gutter each so the
            // laser-green border doesn't run under either button.
            let reserved = REBIND_W + 8
                + if action.is_optional() { CLEAR_W + 8 } else { 0 };
            let box_w = val_w - reserved;
            let listening = capturing_hotkey == Some(action);
            // While in capture mode the border lights up bright laser-green
            // so the user can see the field is now listening. Otherwise we
            // use the standard field border with a brighter hover state.
            let border = if listening {
                FIELD_FOCUS
            } else if hovered {
                LASER_DIM
            } else {
                FIELD_BORDER
            };
            fill_rect(surf, val_x, val_y, box_w, val_h, argb_to_kashot(FIELD_BG));
            stroke_rect_argb(surf, val_x, val_y, box_w, val_h, argb_to_kashot(border));
            let (text, color) = if listening {
                ("[ PRESS A KEY ]".to_owned(), LASER)
            } else {
                match draft.hotkey_for(action) {
                    Some(hk) => (hk.describe(), TEXT_BRIGHT),
                    // Optional actions start out unbound; say so instead of
                    // showing an empty box that reads as a render bug.
                    None     => ("(not set)".to_owned(), TEXT_DIM),
                }
            };
            let truncated = truncate_for(&text, box_w - 16);
            let ty = val_y + (val_h - TEXT_H) / 2;
            draw_text(surf, val_x + 8, ty, 1, &truncated, argb_to_kashot(color));
        }
        WidgetKind::WatermarkToggle | WidgetKind::StartWithOs => {
            let on = match row.kind {
                WidgetKind::WatermarkToggle => draft.watermark_enabled,
                _                            => draft.start_with_windows,
            };
            draw_toggle(surf, val_x, val_y, val_h, on);
        }
        WidgetKind::WatermarkText => {
            let border = if focused { FIELD_FOCUS } else { FIELD_BORDER };
            fill_rect(surf, val_x, val_y, val_w, val_h, argb_to_kashot(FIELD_BG));
            stroke_rect_argb(surf, val_x, val_y, val_w, val_h, argb_to_kashot(border));
            let text = &draft.watermark_text;
            let truncated = truncate_for(text, val_w - 16);
            let ty = val_y + (val_h - TEXT_H) / 2;
            let placeholder = text.is_empty();
            let shown = if placeholder { "(empty)" } else { truncated.as_str() };
            let color = if placeholder { TEXT_DIM } else { TEXT_BRIGHT };
            draw_text(surf, val_x + 8, ty, 1, shown, argb_to_kashot(color));
            if focused && caret_visible {
                let caret_x = val_x + 8 + measure(&truncated, 1) + 1;
                let cy0 = val_y + 5;
                let cy1 = val_y + val_h - 5;
                fill_rect(surf, caret_x, cy0, 1, cy1 - cy0, argb_to_kashot(LASER));
            }
        }
        WidgetKind::WatermarkPos | WidgetKind::ThemeCycle | WidgetKind::Format => {
            // Cycle "pill": framed field + value + ↻ glyph on the right.
            fill_rect(surf, val_x, val_y, val_w, val_h, argb_to_kashot(FIELD_BG));
            stroke_rect_argb(surf, val_x, val_y, val_w, val_h, argb_to_kashot(FIELD_BORDER));
            let val = value_string(row.kind, draft);
            let ty = val_y + (val_h - TEXT_H) / 2;
            draw_text(surf, val_x + 8, ty, 1, &val, argb_to_kashot(TEXT_BRIGHT));
            // Cycle hint on the right edge — small text "↻" rendered as "[>]".
            let hint = "[>]";
            let tw = measure(hint, 1);
            draw_text(surf, val_x + val_w - tw - 8, ty, 1, hint, argb_to_kashot(LASER));
        }
        WidgetKind::WatermarkOpacity => {
            draw_slider(surf, val_x, val_y, val_w, val_h, draft.watermark_opacity);
        }
        _ => {}
    }
}

/// Draw an ON/OFF toggle pill anchored at (x, y) with the given height; width
/// is fixed at ~64 px. Knob slides to the right when on.
fn draw_toggle<S: painter::Surface>(s: &mut S, x: i32, y: i32, h: i32, on: bool) {
    let w = 64;
    let bg = if on { TOGGLE_ON } else { TOGGLE_OFF };
    fill_rect(s, x, y, w, h, argb_to_kashot(bg));
    let border = if on { LASER_DIM } else { FIELD_BORDER };
    stroke_rect_argb(s, x, y, w, h, argb_to_kashot(border));
    // Knob — small filled square that sits on left when off, right when on.
    let knob_w = h - 8;
    let knob_x = if on { x + w - knob_w - 4 } else { x + 4 };
    let knob_y = y + 4;
    let knob_color = if on { TOGGLE_KNOB } else { TOGGLE_OFF_K };
    fill_rect(s, knob_x, knob_y, knob_w, knob_w, argb_to_kashot(knob_color));
    // Label inside, opposite side of the knob.
    let label = if on { "ON" } else { "OFF" };
    let tw = measure(label, 1);
    let ty = y + (h - TEXT_H) / 2;
    let tx = if on { x + 8 } else { x + w - tw - 8 };
    let color = if on { TEXT_BRIGHT } else { TEXT_MUTED };
    draw_text(s, tx, ty, 1, label, argb_to_kashot(color));
}

fn value_string(kind: WidgetKind, draft: &AppSettings) -> String {
    match kind {
        WidgetKind::WatermarkPos     => human_position(&draft.watermark_position),
        WidgetKind::WatermarkOpacity => format!("{}%", (draft.watermark_opacity * 100.0).round() as i32),
        WidgetKind::ThemeCycle       => draft.theme().as_str().to_owned(),
        WidgetKind::Format           => ScreenshotFormat::parse(&draft.screenshot_format).as_str().to_owned(),
        _                            => String::new(),
    }
}

fn human_position(raw: &str) -> String {
    match WatermarkAnchor::parse(raw) {
        WatermarkAnchor::TopLeft     => "Top left",
        WatermarkAnchor::TopRight    => "Top right",
        WatermarkAnchor::BottomLeft  => "Bottom left",
        WatermarkAnchor::BottomRight => "Bottom right",
    }.to_owned()
}

/// Resolve the screenshots-folder display value: explicit `save_directory`
/// when set, otherwise the actual XDG Pictures dir on disk (with a generic
/// `~/Pictures` fallback if no UserDirs are available).
fn folder_or_default_picture(v: &str) -> String {
    if !v.is_empty() { return v.to_owned(); }
    directories::UserDirs::new()
        .and_then(|u| u.picture_dir().map(|p| p.to_string_lossy().to_string()))
        .unwrap_or_else(|| "~/Pictures".to_owned())
}

/// Resolve the recordings-folder display value: explicit
/// `recordings_directory` when set, otherwise the actual XDG Videos dir.
/// Mirrors `recordings_directory_for` in tray_loop.rs so what the user sees
/// here is what the recorder will actually use.
fn folder_or_default_video(v: &str) -> String {
    if !v.is_empty() { return v.to_owned(); }
    directories::UserDirs::new()
        .and_then(|u| u.video_dir().map(|p| p.to_string_lossy().to_string()))
        .unwrap_or_else(|| "~/Videos".to_owned())
}

// ── tiny rendering helpers, scoped to this file ─────────────────────────────








/// True for `KeyCode`s that represent a bare modifier — the rebind widget
/// rejects these because "Ctrl alone" is rarely a meaningful global hotkey
/// and would fire on every modifier press.
fn is_modifier_code(c: KeyCode) -> bool {
    matches!(
        c,
        KeyCode::ControlLeft | KeyCode::ControlRight
            | KeyCode::ShiftLeft | KeyCode::ShiftRight
            | KeyCode::AltLeft   | KeyCode::AltRight
            | KeyCode::SuperLeft | KeyCode::SuperRight
            | KeyCode::Meta      | KeyCode::Hyper
            | KeyCode::Fn        | KeyCode::FnLock
            | KeyCode::CapsLock  | KeyCode::NumLock
    )
}

/// Translate winit's `ModifiersState` mask into the kashot-core `Modifiers`
/// flag set whose bit layout matches Win32 `MOD_*` (the JSON wire format).
fn mods_state_to_hk(s: ModifiersState) -> HkMods {
    let mut out = HkMods::empty();
    if s.control_key() { out |= HkMods::CONTROL; }
    if s.shift_key()   { out |= HkMods::SHIFT; }
    if s.alt_key()     { out |= HkMods::ALT; }
    if s.super_key()   { out |= HkMods::SUPER; }
    out
}

/// Map a winit `KeyCode` to the Win32 virtual-key code we serialize in
/// settings.json (canonical wire format shared with the C# build).
///
/// Covers the common cases the rebind widget advertises: letters, digits,
/// F1–F12, the navigation cluster, PrintScreen, ScrollLock, Pause. Anything
/// else returns `None` and the widget holds the user in capture mode (they
/// can hit Esc and fall back to the "Edit as JSON" escape hatch).
fn keycode_to_vk(c: KeyCode) -> Option<u32> {
    Some(match c {
        // Letters
        KeyCode::KeyA => 0x41, KeyCode::KeyB => 0x42, KeyCode::KeyC => 0x43,
        KeyCode::KeyD => 0x44, KeyCode::KeyE => 0x45, KeyCode::KeyF => 0x46,
        KeyCode::KeyG => 0x47, KeyCode::KeyH => 0x48, KeyCode::KeyI => 0x49,
        KeyCode::KeyJ => 0x4A, KeyCode::KeyK => 0x4B, KeyCode::KeyL => 0x4C,
        KeyCode::KeyM => 0x4D, KeyCode::KeyN => 0x4E, KeyCode::KeyO => 0x4F,
        KeyCode::KeyP => 0x50, KeyCode::KeyQ => 0x51, KeyCode::KeyR => 0x52,
        KeyCode::KeyS => 0x53, KeyCode::KeyT => 0x54, KeyCode::KeyU => 0x55,
        KeyCode::KeyV => 0x56, KeyCode::KeyW => 0x57, KeyCode::KeyX => 0x58,
        KeyCode::KeyY => 0x59, KeyCode::KeyZ => 0x5A,
        // Digits (top row only — numpad omitted intentionally because Win32
        // splits those into VK_NUMPAD0–9 and the rebind widget doesn't yet
        // expose a distinction).
        KeyCode::Digit0 => 0x30, KeyCode::Digit1 => 0x31, KeyCode::Digit2 => 0x32,
        KeyCode::Digit3 => 0x33, KeyCode::Digit4 => 0x34, KeyCode::Digit5 => 0x35,
        KeyCode::Digit6 => 0x36, KeyCode::Digit7 => 0x37, KeyCode::Digit8 => 0x38,
        KeyCode::Digit9 => 0x39,
        // F-keys
        KeyCode::F1 => 0x70, KeyCode::F2 => 0x71, KeyCode::F3 => 0x72,
        KeyCode::F4 => 0x73, KeyCode::F5 => 0x74, KeyCode::F6 => 0x75,
        KeyCode::F7 => 0x76, KeyCode::F8 => 0x77, KeyCode::F9 => 0x78,
        KeyCode::F10 => 0x79, KeyCode::F11 => 0x7A, KeyCode::F12 => 0x7B,
        // Navigation / editing cluster
        KeyCode::PrintScreen => 0x2C,
        KeyCode::ScrollLock  => 0x91,
        KeyCode::Pause       => 0x13,
        KeyCode::Insert      => 0x2D,
        KeyCode::Delete      => 0x2E,
        KeyCode::Home        => 0x24,
        KeyCode::End         => 0x23,
        KeyCode::PageUp      => 0x21,
        KeyCode::PageDown    => 0x22,
        KeyCode::ArrowLeft   => 0x25,
        KeyCode::ArrowUp     => 0x26,
        KeyCode::ArrowRight  => 0x27,
        KeyCode::ArrowDown   => 0x28,
        // Anything else (Tab, Enter, Space, numpad, OEM punctuation, media
        // keys, etc.) falls through to None on purpose. Save people from
        // binding to keys they'll regret.
        _ => return None,
    })
}

/// Surface the `vk_label` map for any caller outside this module that needs
/// the same label table. Currently unused at module scope but kept here so
/// future code (e.g. tray tooltip) doesn't reach into kashot-core directly.
#[allow(dead_code)]
fn vk_label_or_hex(vk: u32) -> String {
    vk_label(vk).map(str::to_owned).unwrap_or_else(|| format!("(0x{:02X})", vk))
}


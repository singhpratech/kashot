//! One-time welcome window, shown on the very first launch.
//!
//! KAShot has no main window: after startup the only evidence it is alive is
//! a tray icon, and the "KAShot is running" line it prints goes to a console
//! that neither the Windows nor the macOS build has. A first-time user is
//! therefore left staring at a desktop that looks unchanged. This window is
//! that missing confirmation — it names the app, the hotkey and the save
//! folder, and says where on *this* OS the tray icon actually appears.
//!
//! Structure mirrors `about_form.rs` (same palette, same `BufferSurface`
//! painter, same `Option<View>` + `outcome` lifecycle in the tray app), with
//! one button instead of four. Unlike the tray-failure About fallback,
//! dismissing this window never exits the app.

use std::num::NonZeroU32;
use std::rc::Rc;

use anyhow::{anyhow, Result};
use softbuffer::{Context, Surface};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorIcon, Window, WindowAttributes, WindowId};


use crate::dialog::*;

// Colors — exact match to about_form.rs / settings_form.rs.

const WIN_W: u32 = 520;
const WIN_H: u32 = 310;
const PAD:   i32 = 22;
const HEADER_H: i32 = 84;
const BTN_W: i32 = 140;
const BTN_H: i32 = 34;
/// Left edge of the value column in the HOTKEY / SAVE TO rows.
const VALUE_X: i32 = PAD + 90;

pub enum FirstRunOutcome {
    /// User clicked "Got it" / hit Esc or Enter / closed the window. The tray
    /// app just drops the view — the app keeps running.
    Closed,
}

pub struct FirstRunView {
    window:  Rc<Window>,
    _ctx:    Context<Rc<Window>>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    hotkey:   String,
    save_dir: String,
    /// Where to look for the tray icon on this OS, one short line each.
    notes:    Vec<String>,
    btn:      (i32, i32, i32, i32),
    cursor:   (i32, i32),
    hover:    bool,
    pub outcome: Option<FirstRunOutcome>,
}

impl FirstRunView {
    /// `hotkey` is `settings.hotkey().describe()` and `save_dir` the resolved
    /// screenshot folder — both are passed in already rendered so this view
    /// never has to know how either is derived.
    pub fn new(
        loop_target: &ActiveEventLoop,
        hotkey:      &str,
        save_dir:    &str,
        wayland:     bool,
    ) -> Result<Self> {
        let (size, origin) = placement(loop_target, WIN_W, WIN_H);
        let attrs = WindowAttributes::default()
            .with_title("Welcome to KAShot")
            .with_decorations(true)
            .with_resizable(false)
            .with_inner_size(size)
            .with_position(origin)
            .with_window_icon(crate::brand_icon::shared());

        let window = loop_target
            .create_window(attrs)
            .map(Rc::new)
            .map_err(|e| anyhow!("create_window (firstrun): {e}"))?;

        // Same reason as the About window: KAShot is a tray/menu-bar agent
        // with no Dock icon, so a window that opens behind the frontmost app
        // is a window the user never finds.
        window.focus_window();
        window.set_cursor(CursorIcon::Default);
        let ctx = Context::new(window.clone())
            .map_err(|e| anyhow!("softbuffer Context::new (firstrun): {e}"))?;
        let surface = Surface::new(&ctx, window.clone())
            .map_err(|e| anyhow!("softbuffer Surface::new (firstrun): {e}"))?;

        let mut me = FirstRunView {
            window, _ctx: ctx, surface,
            hotkey:   hotkey.to_owned(),
            save_dir: save_dir.to_owned(),
            notes:    locator_notes(wayland),
            btn:      (WIN_W as i32 - PAD - BTN_W, WIN_H as i32 - PAD - BTN_H, BTN_W, BTN_H),
            cursor:   (0, 0),
            hover:    false,
            outcome:  None,
        };
        me.redraw();
        Ok(me)
    }

    pub fn window_id(&self) -> WindowId { self.window.id() }

    pub fn handle_event(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.outcome = Some(FirstRunOutcome::Closed),
            WindowEvent::KeyboardInput {
                event: winit::event::KeyEvent {
                    logical_key: Key::Named(NamedKey::Escape) | Key::Named(NamedKey::Enter),
                    state: ElementState::Pressed, ..
                }, ..
            } => self.outcome = Some(FirstRunOutcome::Closed),
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = to_logical(&self.window, WIN_W, position);
                let hovered = self.hit_test(self.cursor.0, self.cursor.1);
                self.window.set_cursor(if hovered { CursorIcon::Pointer } else { CursorIcon::Default });
                if hovered != self.hover {
                    self.hover = hovered;
                    self.window.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left, ..
            } => {
                if self.hit_test(self.cursor.0, self.cursor.1) {
                    self.outcome = Some(FirstRunOutcome::Closed);
                }
            }
            WindowEvent::Resized(_) | WindowEvent::RedrawRequested => self.redraw(),
            _ => {}
        }
    }

    fn hit_test(&self, x: i32, y: i32) -> bool {
        let (bx, by, bw, bh) = self.btn;
        x >= bx && x < bx + bw && y >= by && y < by + bh
    }

    fn redraw(&mut self) {
        let phys = self.window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(phys.width), NonZeroU32::new(phys.height))
            else { return; };
        if let Err(e) = self.surface.resize(w, h) { eprintln!("firstrun: surface.resize: {e}"); return; }
        let mut buf = match self.surface.buffer_mut() {
            Ok(b) => b,
            Err(e) => { eprintln!("firstrun: buffer_mut: {e}"); return; }
        };
        let win_w = w.get() as usize;
        let win_h = h.get() as usize;

        let mut surf = Canvas::new(&mut buf, win_w, win_h, WIN_W);
        surf.backdrop(HEADER_H);

        // Title strip.
        draw_text(&mut surf, PAD, 22, 2, "KASHOT // WELCOME", argb_to_kashot(LASER));
        let version = format!("v{}  //  first run", env!("CARGO_PKG_VERSION"));
        draw_text(&mut surf, PAD, 50, 1, &version, argb_to_kashot(TEXT_MUTED));

        // The one thing a first-time user needs to know.
        let mut y = HEADER_H + 26;
        draw_text(&mut surf, PAD, y, 1,
            "KAShot is running in your tray / menu bar.", argb_to_kashot(TEXT_BRIGHT));

        // Resolved settings, so the user can confirm both without opening the
        // Settings dialog.
        y += 30;
        draw_text(&mut surf, PAD, y, 1, "HOTKEY", argb_to_kashot(SECTION_TINT));
        draw_text(&mut surf, VALUE_X, y, 1, &self.hotkey, argb_to_kashot(TEXT_BRIGHT));
        y += 18;
        let dir_w = WIN_W as i32 - PAD - VALUE_X;
        draw_text(&mut surf, PAD, y, 1, "SAVE TO", argb_to_kashot(SECTION_TINT));
        draw_text(&mut surf, VALUE_X, y, 1, &truncate_for(&self.save_dir, dir_w),
            argb_to_kashot(TEXT_BRIGHT));

        // Where the icon actually is on this desktop.
        y += 32;
        for note in &self.notes {
            draw_text(&mut surf, PAD, y, 1, note, argb_to_kashot(TEXT_MUTED));
            y += 16;
        }

        let (bx, by, bw, bh) = self.btn;
        if self.hover { fill_rect(&mut surf, bx, by, bw, bh, argb_to_kashot(PRIMARY_HOVER)); }
        stroke_rect_argb(&mut surf, bx, by, bw, bh, argb_to_kashot(LASER));
        let label = "Got it";
        let tw = measure(label, 1);
        draw_text(&mut surf, bx + (bw - tw) / 2, by + (bh - TEXT_H) / 2, 1,
            label, argb_to_kashot(LASER));

        if let Err(e) = buf.present() { eprintln!("firstrun: buf.present: {e}"); }
    }
}

/// Where to look for the tray icon, per OS. `cfg!` rather than `#[cfg]` so
/// every branch is type-checked on every platform.
///
/// Wording is deliberately concrete: the single most common "KAShot didn't
/// start" report is a Windows icon sitting in the hidden-icons overflow.
fn locator_notes(wayland: bool) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    if cfg!(target_os = "windows") {
        notes.push("Windows hides new tray icons behind the taskbar chevron.".to_owned());
        notes.push("Click it, then drag the KAShot icon onto the bar to pin it.".to_owned());
    } else if cfg!(target_os = "macos") {
        notes.push("Look for the KAShot icon at the top right of the menu bar.".to_owned());
        notes.push("KAShot runs as a menu-bar agent - it has no Dock icon.".to_owned());
    } else {
        notes.push("The icon needs an AppIndicator / tray host on your desktop.".to_owned());
        notes.push("GNOME needs the AppIndicator extension to show it.".to_owned());
        if wayland {
            // Wayland has no key grab: the shortcut is requested from the
            // desktop's global-shortcuts portal, and the desktop has the final
            // say on what it ends up being.
            notes.push("On Wayland your desktop assigns the capture shortcut.".to_owned());
        }
    }
    notes
}

// ── tiny rendering helpers (same shape as about_form) ───────────────────────









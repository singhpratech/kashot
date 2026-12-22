//! The on-screen countdown for "Capture in 3s / 5s / 10s".
//!
//! A small always-on-top panel at the top of the screen. It never takes the
//! keyboard focus, because the point of the delay is to open a menu or hover
//! something that would close if it did. Clicking it cancels.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use softbuffer::{Context, Surface};
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::{CursorIcon, Window, WindowAttributes, WindowId, WindowLevel};

use crate::dialog::*;
use crate::painter::Surface as _;

const WIN_W: u32 = 230;
const WIN_H: u32 = 64;

pub struct CountdownView {
    window:  Rc<Window>,
    _ctx:    Context<Rc<Window>>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    until:   Instant,
    shown:   u64,
    pub cancelled: bool,
}

impl CountdownView {
    pub fn new(loop_target: &ActiveEventLoop, until: Instant) -> Result<Self> {
        let (size, centered) = placement(loop_target, WIN_W, WIN_H);
        let top = loop_target.primary_monitor().map_or(0, |m| m.position().y);
        let attrs = WindowAttributes::default()
            .with_title("KAShot — countdown")
            .with_decorations(false)
            .with_resizable(false)
            .with_active(false)
            .with_inner_size(size)
            .with_position(PhysicalPosition::new(centered.x, top + 48))
            .with_window_icon(crate::brand_icon::shared())
            .with_window_level(WindowLevel::AlwaysOnTop);
        // X11 window managers focus new windows whatever we ask for.
        #[cfg(target_os = "linux")]
        let attrs = {
            use winit::platform::x11::WindowAttributesExtX11;
            attrs.with_override_redirect(true)
        };
        let window = loop_target.create_window(attrs).map(Rc::new)
            .map_err(|e| anyhow!("create_window (countdown): {e}"))?;
        window.set_cursor(CursorIcon::Pointer);
        let ctx = Context::new(window.clone())
            .map_err(|e| anyhow!("softbuffer Context::new (countdown): {e}"))?;
        let surface = Surface::new(&ctx, window.clone())
            .map_err(|e| anyhow!("softbuffer Surface::new (countdown): {e}"))?;
        let mut me = CountdownView { window, _ctx: ctx, surface, until, shown: 0, cancelled: false };
        me.redraw();
        Ok(me)
    }

    pub fn window_id(&self) -> WindowId { self.window.id() }

    /// Repaint when the number changes.
    pub fn tick(&mut self) {
        if seconds_left(self.until, Instant::now()) != self.shown { self.window.request_redraw(); }
    }

    pub fn handle_event(&mut self, ev: WindowEvent) {
        match ev {
            WindowEvent::CloseRequested
            | WindowEvent::MouseInput { state: ElementState::Pressed, .. } => self.cancelled = true,
            WindowEvent::Resized(_) | WindowEvent::RedrawRequested => self.redraw(),
            _ => {}
        }
    }

    fn redraw(&mut self) {
        let phys = self.window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(phys.width), NonZeroU32::new(phys.height))
            else { return; };
        if self.surface.resize(w, h).is_err() { return; }
        let Ok(mut buf) = self.surface.buffer_mut() else { return; };
        self.shown = seconds_left(self.until, Instant::now());
        let mut c = Canvas::new(&mut buf, w.get() as usize, h.get() as usize, WIN_W);
        c.backdrop(0);
        let (cw, ch) = (c.width(), c.height());
        stroke_rect_argb(&mut c, 0, 0, cw, ch, argb_to_kashot(LASER));
        let n = self.shown.to_string();
        draw_text(&mut c, 36 - measure(&n, 2) / 2, (WIN_H as i32 - text_h(2)) / 2, 2, &n, argb_to_kashot(LASER));
        draw_text(&mut c, 68, 19, 1, "Capturing soon", argb_to_kashot(TEXT_BRIGHT));
        draw_text(&mut c, 68, 38, 1, "Click to cancel", argb_to_kashot(TEXT_MUTED));
        let _ = buf.present();
    }
}

impl Drop for CountdownView {
    /// Hide first: that reaches the display server at once, while the destroy
    /// request may sit in a buffer until after a capture has been taken.
    fn drop(&mut self) { self.window.set_visible(false); }
}

/// Whole seconds still to go, rounded up: a 3 s delay reads 3, 2, 1.
fn seconds_left(until: Instant, now: Instant) -> u64 {
    until.saturating_duration_since(now + Duration::from_millis(1)).as_secs() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_three_two_one() {
        let now = Instant::now();
        let left = |ms| seconds_left(now + Duration::from_millis(ms), now);
        assert_eq!([left(3000), left(2001), left(2000), left(1000), left(10)], [3, 3, 2, 1, 1]);
    }
}

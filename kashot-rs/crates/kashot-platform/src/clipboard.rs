//! Clipboard copy. Uses `arboard`, which speaks the platform-native
//! clipboard protocol (Win32 OLE, X11/Wayland selections, NSPasteboard).

use std::cell::RefCell;

use crate::{Error, Result};
use image::{ImageBuffer, Rgba};

thread_local! {
    /// On X11 and Wayland the *app* serves the clipboard, and `arboard` stops
    /// serving when its last handle is dropped. Held for the life of the
    /// process, so a copy survives without a clipboard manager running.
    static HANDLE: RefCell<Option<arboard::Clipboard>> = const { RefCell::new(None) };
}

fn with_clipboard(
    f: impl FnOnce(&mut arboard::Clipboard) -> std::result::Result<(), arboard::Error>,
) -> Result<()> {
    HANDLE.with_borrow_mut(|slot| {
        let mut cb = match slot.take() {
            Some(cb) => cb,
            None     => arboard::Clipboard::new()?,
        };
        // Put back only after a success: a broken connection is reopened on
        // the next copy.
        f(&mut cb)?;
        *slot = Some(cb);
        Ok(())
    }).map_err(|e: arboard::Error| Error::Clipboard(e.to_string()))
}

/// Copy `bitmap` to the system clipboard as image data.
pub fn copy_image_png(bitmap: &ImageBuffer<Rgba<u8>, Vec<u8>>) -> Result<()> {
    with_clipboard(|cb| cb.set_image(arboard::ImageData {
        width:  bitmap.width()  as usize,
        height: bitmap.height() as usize,
        bytes:  std::borrow::Cow::Borrowed(bitmap.as_raw()),
    }))
}

/// Copy `text` to the system clipboard.
///
/// Used by the Updates dialog to hand over the package-manager command for
/// installs the in-app updater must not touch. Same `arboard` backend as the
/// image path, so it behaves identically on all three platforms.
pub fn copy_text(text: &str) -> Result<()> {
    with_clipboard(|cb| cb.set_text(text.to_owned()))
}

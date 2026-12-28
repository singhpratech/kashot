//! Desktop notifications on Linux, sent straight to the desktop over D-Bus.
//!
//! Not through `notify-send`: a snap, a Flatpak and a minimal install all lack
//! it, and there every "saved to ..." message silently went nowhere.

use std::collections::HashMap;
use std::sync::Mutex;

use ashpd::zbus::{self, message::Flags, zvariant::Value, Connection, Message};

/// Kept open for the life of the process: GNOME drops a notification as soon
/// as the connection that sent it goes away.
static BUS: Mutex<Option<Connection>> = Mutex::new(None);

/// Show a notification. Returns once it is handed to the session bus and does
/// not wait for the desktop, so a hung notification service can't freeze the
/// caller, and a message sent right before exit still gets out.
pub fn send(title: &str, body: &str, timeout_ms: i32) -> zbus::Result<()> {
    let mut bus = BUS.lock().unwrap_or_else(|e| e.into_inner());
    pollster::block_on(async {
        // Each message is built right before it is sent. Building one hands it
        // the next serial number, and Flatpak's D-Bus filter hangs up on a
        // serial lower than one it has already seen on the connection.
        if let Some(conn) = bus.take() {
            if conn.send(&message(title, body, timeout_ms)?).await.is_ok() {
                *bus = Some(conn);
                return Ok(());
            }
        }
        let conn = Connection::session().await?;
        conn.send(&message(title, body, timeout_ms)?).await?;
        *bus = Some(conn);
        Ok(())
    })
}

fn message(title: &str, body: &str, timeout_ms: i32) -> zbus::Result<Message> {
    let replaces = 0u32;
    let icon     = "";
    let actions: &[&str] = &[];
    let hints:   HashMap<&str, Value> = HashMap::new();
    Message::method_call("/org/freedesktop/Notifications", "Notify")?
        .destination("org.freedesktop.Notifications")?
        .interface("org.freedesktop.Notifications")?
        .with_flags(Flags::NoReplyExpected)?
        .build(&("KAShot", replaces, icon, title, body, actions, hints, timeout_ms))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The desktop rejects a call whose types differ from the spec, and with
    /// no reply asked for, nothing would tell us.
    #[test]
    fn matches_the_notification_spec() {
        let m = message("Saved", "/home/me/Pictures/a.png", 3000).unwrap();
        assert_eq!(m.body().signature().to_string_no_parens(), "susssasa{sv}i");
    }
}

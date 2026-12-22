//! "Start with system": register or remove Kashot as a per-user login item.
//!
//! Each OS has one file or value that belongs to this app alone, and that is
//! all this touches:
//!
//! - Linux: `~/.config/autostart/kashot.desktop`. Snap picks the same file up
//!   from its own home through `autostart:` in snapcraft.yaml; Flatpak can't
//!   see the host's folder and asks the Background portal instead.
//! - Windows: the `KAShot` value under the user's `Run` key.
//! - macOS: `~/Library/LaunchAgents/org.kashot.Kashot.plist`.

use std::io;
use std::path::Path;

/// Turn the login item on or off. `exe` is what login should launch: the
/// `.AppImage` file for an AppImage, this binary otherwise. Turning it on
/// again is cheap and repairs an entry whose path went stale after an update.
pub fn set(enabled: bool, exe: &Path) -> io::Result<()> { imp::set(enabled, exe) }

#[cfg(unix)]
fn sync_file(path: &Path, content: Option<String>) -> io::Result<()> {
    match content {
        Some(c) if std::fs::read_to_string(path).is_ok_and(|old| old == c) => Ok(()),
        Some(c) => {
            if let Some(dir) = path.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(path, c)
        }
        None => match std::fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        },
    }
}

#[cfg(unix)]
fn home() -> io::Result<std::path::PathBuf> {
    std::env::var_os("HOME").map(Into::into).ok_or_else(|| io::Error::other("HOME is not set"))
}

/// A path as one quoted argument of a desktop-entry `Exec` line.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn desktop_exec(exe: &str) -> String {
    let mut out = String::from("\"");
    for c in exe.chars() {
        match c {
            // Escaped for the quoting rule, then again for the string rule.
            '"' | '`' | '$' => { out.push_str("\\\\"); out.push(c); }
            '\\' => out.push_str("\\\\\\\\"),
            '%'  => out.push_str("%%"),
            _    => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn launch_agent(exe: &str) -> String {
    let exe = exe.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>org.kashot.Kashot</string>
  <key>ProgramArguments</key><array><string>{exe}</string></array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
"#)
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;

    pub fn set(enabled: bool, exe: &Path) -> io::Result<()> {
        if Path::new("/.flatpak-info").exists() { return portal(enabled); }
        let (dir, exec) = if std::env::var_os("SNAP").is_some() {
            // snapd matches the command name against the snap's own apps.
            (home()?.join(".config"), "kashot".to_owned())
        } else {
            let dir = std::env::var_os("XDG_CONFIG_HOME")
                .filter(|v| !v.is_empty())
                .map_or_else(|| home().map(|h| h.join(".config")), |v| Ok(v.into()))?;
            (dir, desktop_exec(&exe.to_string_lossy()))
        };
        let entry = enabled.then(|| format!(
            "[Desktop Entry]\nType=Application\nName=KAShot\nComment=Screenshots and screen recording\n\
             Exec={exec}\nIcon=kashot\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"));
        sync_file(&dir.join("autostart").join("kashot.desktop"), entry)
    }

    fn portal(enabled: bool) -> io::Result<()> {
        use ashpd::desktop::background::Background;
        let granted = pollster::block_on(async {
            Background::request()
                .reason("Start KAShot when you log in")
                .auto_start(enabled)
                .command(&["kashot"])
                .send().await?
                .response()
        }).map_err(io::Error::other)?;
        if enabled && !granted.auto_start() {
            return Err(io::Error::other("the desktop refused permission to start at login"));
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;

    pub fn set(enabled: bool, exe: &Path) -> io::Result<()> {
        sync_file(&home()?.join("Library/LaunchAgents/org.kashot.Kashot.plist"),
                  enabled.then(|| launch_agent(&exe.to_string_lossy())))
    }
}

#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use std::os::windows::process::CommandExt;

    const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn reg(args: &[&str]) -> io::Result<bool> {
        Ok(std::process::Command::new("reg").args(args)
            .creation_flags(CREATE_NO_WINDOW).output()?.status.success())
    }

    pub fn set(enabled: bool, exe: &Path) -> io::Result<()> {
        if enabled {
            let cmd = format!("\"{}\"", exe.display());
            return match reg(&["add", RUN_KEY, "/v", "KAShot", "/t", "REG_SZ", "/d", &cmd, "/f"])? {
                true  => Ok(()),
                false => Err(io::Error::other("couldn't write the Run registry value")),
            };
        }
        // Nothing registered is already the state we want.
        if !reg(&["query", RUN_KEY, "/v", "KAShot"])? { return Ok(()); }
        match reg(&["delete", RUN_KEY, "/v", "KAShot", "/f"])? {
            true  => Ok(()),
            false => Err(io::Error::other("couldn't remove the Run registry value")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exec_line_survives_awkward_paths() {
        assert_eq!(desktop_exec("/opt/My Apps/kashot"), "\"/opt/My Apps/kashot\"");
        assert_eq!(desktop_exec("/a/100%/$x"), "\"/a/100%%/\\\\$x\"");
    }

    #[test]
    fn launch_agent_escapes_xml() {
        assert!(launch_agent("/Apps/A&B/kashot").contains("<string>/Apps/A&amp;B/kashot</string>"));
    }

    #[cfg(unix)]
    #[test]
    fn file_is_written_and_removed() {
        let dir  = std::env::temp_dir().join(format!("kashot-autostart-{}", std::process::id()));
        let path = dir.join("autostart/kashot.desktop");
        sync_file(&path, Some("x".into())).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "x");
        sync_file(&path, None).unwrap();
        assert!(!path.exists());
        sync_file(&path, None).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

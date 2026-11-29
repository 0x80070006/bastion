// SPDX-License-Identifier: GPL-3.0-or-later
//! Background mode: Bastion starts with the user session, hidden in the notification area, so
//! the embedded relay stays reachable by the phones even when no window is open.
//!
//! Nothing secret happens here. While the vault is locked the relay only stores the phones'
//! encrypted envelopes; they are decrypted once the owner unlocks (`THREAT_MODEL.md`).

use crate::error::{AppError, AppResult};

/// Command-line flag used by the login entry: start hidden in the notification area.
pub const BACKGROUND_ARG: &str = "--background";

/// Whether this process was started by the login entry.
#[must_use]
pub fn launched_in_background() -> bool {
    std::env::args().any(|a| a == BACKGROUND_ARG)
}

fn login_command() -> AppResult<String> {
    let exe = std::env::current_exe().map_err(|_| AppError::Internal)?;
    Ok(format!("\"{}\" {BACKGROUND_ARG}", exe.display()))
}

#[cfg(windows)]
mod platform {
    use std::os::windows::process::CommandExt as _;
    use std::process::Command;

    use crate::error::{AppError, AppResult};

    const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn reg(args: &[&str]) -> std::io::Result<std::process::Output> {
        Command::new("reg")
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
    }

    pub fn is_enabled(name: &str) -> bool {
        reg(&["query", RUN_KEY, "/v", name]).is_ok_and(|o| o.status.success())
    }

    pub fn enable(name: &str, command: &str) -> AppResult<()> {
        let out = reg(&[
            "add", RUN_KEY, "/v", name, "/t", "REG_SZ", "/d", command, "/f",
        ])
        .map_err(|_| AppError::Internal)?;
        if out.status.success() {
            Ok(())
        } else {
            Err(AppError::Internal)
        }
    }

    pub fn disable(name: &str) -> AppResult<()> {
        if !is_enabled(name) {
            return Ok(());
        }
        let out = reg(&["delete", RUN_KEY, "/v", name, "/f"]).map_err(|_| AppError::Internal)?;
        if out.status.success() {
            Ok(())
        } else {
            Err(AppError::Internal)
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use std::path::PathBuf;

    use crate::error::{AppError, AppResult};

    fn entry(name: &str) -> Option<PathBuf> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(
            base.join("autostart")
                .join(format!("{}.desktop", name.to_lowercase())),
        )
    }

    pub fn is_enabled(name: &str) -> bool {
        entry(name).is_some_and(|p| p.exists())
    }

    pub fn enable(name: &str, command: &str) -> AppResult<()> {
        let path = entry(name).ok_or(AppError::Internal)?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let body = format!(
            "[Desktop Entry]\nType=Application\nName={name}\nExec={command}\nX-GNOME-Autostart-enabled=true\n"
        );
        std::fs::write(path, body)?;
        Ok(())
    }

    pub fn disable(name: &str) -> AppResult<()> {
        match entry(name) {
            Some(path) if path.exists() => Ok(std::fs::remove_file(path)?),
            _ => Ok(()),
        }
    }
}

/// Whether Bastion starts with the user session.
#[must_use]
pub fn launch_at_login() -> bool {
    platform::is_enabled(crate::PRODUCT_NAME)
}

/// Adds or removes the login entry (per user, no elevation).
///
/// # Errors
/// [`AppError::Internal`] when the entry cannot be written.
pub fn set_launch_at_login(enabled: bool) -> AppResult<()> {
    if enabled {
        platform::enable(crate::PRODUCT_NAME, &login_command()?)
    } else {
        platform::disable(crate::PRODUCT_NAME)
    }
}

/// One-line status for the notification area.
#[must_use]
pub fn status_line(relay_port: Option<u16>, unlocked: bool, online: bool) -> String {
    let relay = relay_port.map_or_else(
        || "relais distant".to_owned(),
        |port| format!("relais local actif sur le port {port}"),
    );
    let link = match (unlocked, online) {
        (false, _) => "verrouillé, messages des téléphones mis en attente",
        (true, true) => "liaison avec les téléphones active",
        (true, false) => "relais injoignable, nouvelle tentative en cours",
    };
    format!("{relay} · {link}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_line_describes_each_state() {
        assert!(status_line(Some(8443), false, false).contains("port 8443"));
        assert!(status_line(Some(8443), false, false).contains("verrouillé"));
        assert!(status_line(None, true, true).starts_with("relais distant"));
        assert!(status_line(None, true, false).contains("injoignable"));
    }

    #[test]
    fn login_command_quotes_the_executable() {
        let command = login_command().unwrap_or_default();
        assert!(command.starts_with('"'));
        assert!(command.ends_with(BACKGROUND_ARG));
    }
}

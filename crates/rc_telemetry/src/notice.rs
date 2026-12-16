//! A window of the system that tells the player why the game closed, shown by the watcher once the
//! game is gone (`Run::explain`). Nothing of the game draws it: no GPU, no Bevy.

/// Shows `text` under `title` and waits for the player to close it. Nothing when the system has
/// nothing to show it with: the log and the report say the same.
pub fn show(title: &str, text: &str) {
    imp::show(title, text);
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONERROR, MB_OK, MB_SETFOREGROUND,
    };

    pub fn show(title: &str, text: &str) {
        let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (title, text) = (wide(title), wide(text));
        // SAFETY: both texts end with a NUL and live until the call returns
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
            );
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use std::process::{Command, Stdio};

    /// What can show it, the best first: GNOME's dialogs, KDE's, then a notification.
    #[cfg(not(target_os = "macos"))]
    fn commands(title: &str, text: &str) -> Vec<Vec<String>> {
        let own = |args: &[&str]| args.iter().map(|arg| arg.to_string()).collect();
        vec![
            own(&[
                "zenity",
                "--error",
                "--no-markup",
                "--width=440",
                &format!("--title={title}"),
                &format!("--text={text}"),
            ]),
            own(&["kdialog", "--title", title, "--error", text]),
            own(&["notify-send", "--app-name=rustcraft", title, text]),
        ]
    }

    #[cfg(target_os = "macos")]
    fn commands(title: &str, text: &str) -> Vec<Vec<String>> {
        // the texts are arguments of the script, never part of it
        let script = "on run argv\n\
            display dialog (item 2 of argv) with title (item 1 of argv) \
            buttons {\"OK\"} default button 1 with icon stop\n\
            end run";
        let own = |args: &[&str]| args.iter().map(|arg| arg.to_string()).collect();
        vec![own(&["osascript", "-e", script, title, text])]
    }

    pub fn show(title: &str, text: &str) {
        for command in commands(title, text) {
            let started = Command::new(&command[0])
                .args(&command[1..])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            // not installed: the next one
            if let Ok(mut child) = started {
                let _ = child.wait();
                return;
            }
        }
    }
}

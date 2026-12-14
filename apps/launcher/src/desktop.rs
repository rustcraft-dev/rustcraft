//! On Linux, a menu entry and an icon for the launcher, put in the user's folders at the first
//! start, and written again when the launcher moved (an AppImage downloaded again elsewhere).

#[cfg(target_os = "linux")]
pub fn install_entry(first_run: bool) -> std::io::Result<bool> {
    use std::path::PathBuf;

    // A developer's build leaves the entry of the launcher installed alone
    if !first_run && crate::selfupdate::is_dev(crate::selfupdate::VERSION) {
        return Ok(false);
    }
    let Some(data) = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    else {
        return Ok(false);
    };
    // In an AppImage, the AppImage: the binary is in a mount that is gone once it quits
    let exe = match crate::paths::appimage() {
        Some(image) => image,
        None => std::env::current_exe()?,
    };
    write_entry(&data, &exe, first_run)
}

#[cfg(not(target_os = "linux"))]
pub fn install_entry(_first_run: bool) -> std::io::Result<bool> {
    Ok(false)
}

/// Writes the entry of `exe` in the folder `data`: at the first start (`create`), or later in
/// place of an entry that names another file. One the player removed stays removed.
#[cfg(any(target_os = "linux", test))]
fn write_entry(
    data: &std::path::Path,
    exe: &std::path::Path,
    create: bool,
) -> std::io::Result<bool> {
    use std::fs;

    let path = data.join("applications/rustcraft-launcher.desktop");
    let entry = entry_text(exe);
    match fs::read_to_string(&path) {
        Ok(text) if text == entry => return Ok(false),
        Err(_) if !create => return Ok(false),
        _ => {}
    }
    let icon = data.join("icons/hicolor/256x256/apps/rustcraft-launcher.png");
    fs::create_dir_all(icon.parent().unwrap())?;
    fs::write(&icon, crate::ui::assets::ICON)?;
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(&path, entry)?;
    Ok(true)
}

#[cfg(any(target_os = "linux", test))]
fn entry_text(exe: &std::path::Path) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Rustcraft Launcher\n\
         Comment=Install and play the builds of Rustcraft\n\
         Exec={}\nIcon=rustcraft-launcher\nCategories=Game;\nTerminal=false\n\
         StartupWMClass=rustcraft-launcher\n",
        exec_argument(&exe.to_string_lossy())
    )
}

/// A path as one argument of `Exec`: quoted, its `"`, `` ` ``, `$` and `\` escaped, and its `%`
/// doubled (the Desktop Entry Specification).
#[cfg(any(target_os = "linux", test))]
fn exec_argument(path: &str) -> String {
    let mut quoted = String::from('"');
    for c in path.chars() {
        match c {
            '"' | '`' | '$' | '\\' => {
                quoted.push('\\');
                quoted.push(c);
            }
            '%' => quoted.push_str("%%"),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    // The escapes of a quoted argument are those of a string of the file too: `\` again
    quoted.replace('\\', "\\\\")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn the_entry_follows_the_launcher_when_it_moves_but_never_comes_back_once_removed() {
        let data = tempfile::tempdir().unwrap();
        let entry = data.path().join("applications/rustcraft-launcher.desktop");
        let first = data.path().join("Downloads/Rustcraft.AppImage");
        let moved = data.path().join("Games/Rustcraft.AppImage");
        // Not at a later start when there is none
        assert!(!write_entry(data.path(), &first, false).unwrap());
        assert!(!entry.exists());
        assert!(write_entry(data.path(), &first, true).unwrap());
        assert!(!write_entry(data.path(), &first, false).unwrap());
        assert!(write_entry(data.path(), &moved, false).unwrap());
        let text = fs::read_to_string(&entry).unwrap();
        assert!(text.contains(&*moved.to_string_lossy()));
        fs::remove_file(&entry).unwrap();
        assert!(!write_entry(data.path(), &first, false).unwrap());
        assert!(!entry.exists());
    }

    #[test]
    fn a_path_with_spaces_quotes_and_percents_is_one_argument_of_exec() {
        assert_eq!(exec_argument("/home/a b/x"), r#""/home/a b/x""#);
        assert_eq!(exec_argument(r#"/a"$%b"#), r#""/a\\"\\$%%b""#);
    }
}

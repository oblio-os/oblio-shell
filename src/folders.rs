use std::{
    env, fs,
    path::{Path, PathBuf},
};

/// The folder of what's on your desktop. You can choose another one, or it has a name in your own language: a file says so. Usually it's
/// Desktop, in your home folder.
pub fn desktop() -> Option<PathBuf> {
    let set = |name| env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    let home = set("HOME")?;
    let settings = set("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
    let chosen = fs::read_to_string(settings.join("user-dirs.dirs")).ok();
    Some(chosen.and_then(|text| chosen_in(&text, &home)).unwrap_or_else(|| home.join("Desktop")))
}

/// The line is like `XDG_DESKTOP_DIR="$HOME/Desktop"`. Only a whole path counts, or one from your home folder.
fn chosen_in(text: &str, home: &Path) -> Option<PathBuf> {
    let value = text
        .lines()
        .rev()
        .find_map(|line| line.trim().strip_prefix("XDG_DESKTOP_DIR=")?.strip_prefix('"')?.strip_suffix('"'))?;
    // A backslash says that the next letter is only a letter.
    let mut letters = value.chars();
    let mut path = String::new();
    while let Some(letter) = letters.next() {
        path.push(if letter == '\\' { letters.next()? } else { letter });
    }
    match path.strip_prefix("$HOME") {
        Some("") => Some(home.to_owned()),
        Some(inside) => Some(home.join(inside.strip_prefix('/')?.trim_start_matches('/'))),
        None => Some(PathBuf::from(path)).filter(|path| path.is_absolute()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_finds_the_folder_that_you_chose() {
        let chosen = |value: &str| {
            let text = format!("# hi\nXDG_MUSIC_DIR=\"$HOME/Music\"\nXDG_DESKTOP_DIR={value}\n");
            chosen_in(&text, Path::new("/home/me"))
        };
        let is = |path: &str| Some(PathBuf::from(path));
        assert_eq!(chosen(r#""$HOME/Desktop""#), is("/home/me/Desktop"));
        assert_eq!(chosen(r#""$HOME/Mein \"B\"""#), is("/home/me/Mein \"B\""));
        assert_eq!(chosen(r#""/mnt/desk""#), is("/mnt/desk"));
        assert_eq!([chosen(r#""$HOME/""#), chosen(r#""$HOME""#)], [is("/home/me/"), is("/home/me")]);
        for nonsense in ["", "Desktop", r#""Desktop""#, r#""$HOMEWORK/x""#, r#""""#] {
            assert_eq!(chosen(nonsense), None, "{nonsense}");
        }
        assert_eq!(chosen_in("", Path::new("/home/me")), None);
    }
}

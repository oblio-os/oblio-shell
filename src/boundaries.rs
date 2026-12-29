use std::{
    fs,
    path::{Path, PathBuf},
};

/// What each part may know of the others: every folder and file next to this one.
///
/// Only `app` knows all of them, and none of them knows `app`. A new part that isn't here makes the test fail, so this is the place to
/// think about what it needs.
const MAY_KNOW: [(&str, &[&str]); 17] = [
    // Small things that others share.
    ("thing", &[]),
    ("action", &["thing", "world"]),
    ("motion", &[]),
    ("folders", &[]),
    ("world", &[]),
    ("line", &["world", "folders"]),
    // Drawing.
    ("picture", &[]),
    ("icon", &["picture"]),
    ("theme", &["picture", "text"]),
    ("text", &["picture"]),
    // Something on the screen, with parts that you can click.
    ("surface", &["action", "thing", "picture", "icon", "text"]),
    // What's on the screen, and your hand on it.
    ("hand", &["thing", "surface"]),
    ("background", &["action", "picture", "theme", "surface"]),
    ("panel", &["theme", "surface"]),
    ("bar", &["action", "panel", "picture", "theme", "surface", "world"]),
    ("notifications", &["action", "motion", "icon", "picture", "text", "theme", "surface"]),
    ("menu", &["action", "thing", "icon", "picture", "text", "theme", "surface", "hand", "world"]),
];

/// These may know everything: the start, where it all meets, and the tests.
const KNOW_ALL: [&str; 3] = ["main", "app", "boundaries"];

fn code() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Every file of code in this folder and the ones in it, with its name from there.
fn files(folder: &Path) -> Vec<(String, String)> {
    let inside = fs::read_dir(folder).unwrap().map(|file| file.unwrap().path());
    let files = inside.flat_map(|path| match path.is_dir() {
        true => files(&path),
        false if path.extension().is_some_and(|kind| kind == "rs") => {
            let name = path.strip_prefix(code()).unwrap().to_str().unwrap().to_owned();
            // The tests in it may use what they need.
            let text = fs::read_to_string(&path).unwrap();
            vec![(name, text.split("#[cfg(test)]\nmod tests {").next().unwrap().to_owned())]
        }
        false => Vec::new(),
    });
    files.collect()
}

/// The part that a file belongs to: the folder that it's in, or the file itself.
fn part(name: &str) -> &str {
    name.split(['/', '.']).next().unwrap()
}

/// The other parts that this code uses: `crate::theme::Theme`, `crate::theme`, or a few together in `crate::{...}`. There can be names
/// in it that aren't parts.
fn known(code: &str) -> Vec<&str> {
    let uses = code.split("crate::").skip(1).flat_map(|rest| match rest.strip_prefix('{') {
        Some(list) => list.split("};").next().unwrap_or_default().split([' ', '\n', '{']).collect(),
        None => vec![rest],
    });
    let is_name = |letter: char| letter.is_ascii_lowercase() || letter == '_';
    let names = uses.map(|path| path.split(|letter| !is_name(letter)).next().unwrap_or_default());
    names.filter(|name| !name.is_empty()).collect()
}

#[test]
fn every_part_only_knows_what_it_may() {
    let files = files(&code());
    let parts: Vec<&str> = files.iter().map(|(name, _)| part(name)).collect();
    for (name, text) in files.iter().filter(|(name, _)| !KNOW_ALL.contains(&part(name))) {
        let Some((_, may_know)) = MAY_KNOW.iter().find(|(of, _)| *of == part(name)) else {
            panic!("{name} is new: say in MAY_KNOW what it may know");
        };
        for other in known(text).into_iter().filter(|other| *other != part(name) && parts.contains(other)) {
            // Inside a list there can be paths of the part itself, like `gles::GlesFrame`. Those aren't parts.
            assert!(may_know.contains(&other), "{name} may not know {other}");
        }
    }
    // What isn't used any more goes away here too.
    for (of, may_know) in MAY_KNOW {
        for other in may_know {
            let uses = files.iter().any(|(name, text)| part(name) == of && known(text).contains(other));
            assert!(uses, "{of} doesn't use {other}, so it needn't be in MAY_KNOW");
        }
    }
}

#[test]
fn nothing_goes_round_in_a_circle() {
    // Take away what knows nothing of what's left, again and again. A circle is what stays.
    let mut left: Vec<_> = MAY_KNOW.iter().filter(|(_, may_know)| !may_know.contains(&"app")).collect();
    while !left.is_empty() {
        let names: Vec<&str> = left.iter().map(|(name, _)| *name).collect();
        let before = left.len();
        left.retain(|(_, may_know)| may_know.iter().any(|other| names.contains(other)));
        assert!(left.len() < before, "these know each other in a circle: {names:?}");
    }
}

#[test]
fn the_check_sees_every_way_to_use_another_part() {
    let code = "use crate::text::Text;\nuse crate::{\n    surface::{Part, View},\n    settings,\n    theme::hex,\n};\nlet x = crate::world::line();";
    assert_eq!(known(code), ["text", "surface", "settings", "theme", "world"]);
    assert_eq!(["app/wayland.rs", "thing.rs"].map(part), ["app", "thing"]);
}

/// Everyone else gets the values that they need. And no test can ever read your own file.
#[test]
fn only_the_start_knows_where_your_settings_are() {
    let files =
        files(&code()).into_iter().filter(|(name, text)| part(name) != "boundaries" && text.contains("SettingsFile"));
    assert_eq!(files.map(|(name, _)| name).collect::<Vec<_>>(), ["app/run.rs"]);
}

/// The library that talks to the compositor. Everything else runs in a test, without a screen.
#[test]
fn only_a_few_files_know_wayland() {
    let files = files(&code());
    let know: Vec<&str> =
        files.iter().filter(|(_, text)| text.contains("use smithay_client_toolkit")).map(|(name, _)| &**name).collect();
    assert!(!know.is_empty());
    for name in know.into_iter().filter(|name| part(name) != "boundaries") {
        assert!(
            [
                "app/run.rs",
                "app/wayland.rs",
                "line/line.rs",
                "line/protocol.rs",
                "surface/sheet.rs",
                "surface/stretch.rs",
                "surface/surfaces.rs"
            ]
            .contains(&name),
            "{name} may not know Wayland"
        );
    }
}

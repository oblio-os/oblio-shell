use std::time::Duration;

use crate::{icon::Icon, picture::Image};

/// What someone wants to say.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// Who says it.
    pub app: String,
    pub icon: Option<Sign>,
    pub title: String,
    /// It can have a few lines.
    pub body: String,
    /// The most lines of the body that you see.
    pub most_lines: usize,
    pub picture: Option<Image>,
    pub lifetime: Lifetime,
    /// Something is really wrong, like an empty battery.
    pub is_urgent: bool,
    /// What a click on the card itself does, by the app's own name for it. Without one, it does nothing.
    pub opens: Option<String>,
    pub choices: Vec<Choice>,
}

/// The small icon in front of the app's name.
#[derive(Clone, Debug, PartialEq)]
pub enum Sign {
    Ours(Icon),
    Theirs(Image),
}

/// How long a card stays by itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lifetime {
    /// This long, and a line on the card shows what's left of it.
    Time(Duration),
    /// Until you close it, or until it isn't true any more.
    Stays,
}

/// A button on the card.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    /// What the app calls it.
    pub name: String,
    pub text: String,
}

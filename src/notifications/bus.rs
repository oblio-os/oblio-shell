// How apps get here: org.freedesktop.Notifications on D-Bus, which every Linux desktop has. What it says is on
// https://specifications.freedesktop.org/notification-spec/latest/

use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU32, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
    thread,
    time::Duration,
};

use zbus::{Structure, Variant, block_on, connection::Builder, interface};

use super::{
    note::{Choice, Lifetime, Note, Sign},
    pictures,
};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

/// How long a card stays when its app doesn't say, and the least that we give it when it does.
const TIME: Duration = Duration::from_secs(7);
const LEAST: Duration = Duration::from_secs(3);

/// More text than this never fits on a card.
const LONGEST: usize = 1000;
const MOST_LINES: usize = 5;
const MOST_CHOICES: usize = 5;

/// What an app wants. The number is how we call its notification.
pub enum Heard {
    Show(u32, Box<Note>),
    /// It isn't needed any more.
    Close(u32),
}

/// What the app hears about it.
#[derive(Clone, Debug, PartialEq)]
pub enum Tell {
    /// You chose this. The name is the app's own.
    Chosen(u32, String),
    Ended(u32, End),
}

/// Why it's gone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Expired,
    ByYou,
    ByApp,
}

/// From now on, `hear` gets what apps want, on another thread: a slow app or a big picture never holds up the shell. What they have to hear
/// goes into what this returns.
pub fn listen(hear: impl Fn(Heard) + Send + Sync + 'static) -> Sender<Tell> {
    let (tell, tells) = channel();
    let started = thread::Builder::new().name("notifications".into()).spawn(move || {
        if let Err(error) = serve(hear, &tells) {
            oblio_say::say!("apps can't show notifications: {error}");
        }
    });
    if let Err(error) = started {
        oblio_say::say!("apps can't show notifications: {error}");
    }
    tell
}

fn serve(hear: impl Fn(Heard) + Send + Sync + 'static, tells: &Receiver<Tell>) -> zbus::Result<()> {
    let server = Server { hear, last: AtomicU32::new(0) };
    // When another program has the name already, like the desktop around our window, we wait for it.
    let bus = block_on(Builder::session().name(NAME).serve_at(PATH, server).build())?;
    // Until the shell ends.
    for tell in tells {
        let told = match tell {
            Tell::Chosen(number, name) => {
                block_on(bus.emit_signal(None::<&str>, PATH, NAME, "ActionInvoked", &(number, name)))
            }
            Tell::Ended(number, end) => {
                let why: u32 = match end {
                    End::Expired => 1,
                    End::ByYou => 2,
                    End::ByApp => 3,
                };
                block_on(bus.emit_signal(None::<&str>, PATH, NAME, "NotificationClosed", &(number, why)))
            }
        };
        if let Err(error) = told {
            oblio_say::say!("an app doesn't hear about its notification: {error}");
        }
    }
    Ok(())
}

struct Server<H> {
    hear: H,
    /// The last number that we gave.
    last: AtomicU32,
}

// The names and the order come from the specification.
#[interface(name = "org.freedesktop.Notifications")]
impl<H: Fn(Heard) + Send + Sync + 'static> Server<H> {
    #[allow(clippy::too_many_arguments)]
    fn notify(
        &self,
        app_name: &str,
        replaces_id: u32,
        app_icon: &str,
        summary: &str,
        body: &str,
        actions: Vec<String>,
        hints: HashMap<String, Variant<'_>>,
        expire_timeout: i32,
    ) -> u32 {
        let number = match replaces_id {
            // Zero means that it's a new one, so we never give that.
            0 => self.last.fetch_add(1, Ordering::Relaxed).wrapping_add(1).max(1),
            before => before,
        };
        let sent = Sent { app: app_name, icon: app_icon, title: summary, body, actions, hints, time: expire_timeout };
        (self.hear)(Heard::Show(number, Box::new(sent.note())));
        number
    }

    fn close_notification(&self, id: u32) {
        (self.hear)(Heard::Close(id));
    }

    /// What we can do. Apps leave out the rest.
    fn get_capabilities(&self) -> Vec<&'static str> {
        vec!["actions", "body", "icon-static"]
    }

    fn get_server_information(&self) -> (&'static str, &'static str, &'static str, &'static str) {
        ("Oblio", "Oblio", env!("CARGO_PKG_VERSION"), "1.2")
    }
}

/// Just as the app sent it. There can be anything in it.
struct Sent<'a> {
    app: &'a str,
    icon: &'a str,
    title: &'a str,
    body: &'a str,
    /// A name and a text, a name and a text.
    actions: Vec<String>,
    hints: HashMap<String, Variant<'a>>,
    time: i32,
}

impl Sent<'_> {
    fn note(&self) -> Note {
        let hint = |name: &str| match self.hints.get(name) {
            Some(Variant::Str(text)) => text.as_str(),
            _ => "",
        };
        let is_urgent = matches!(self.hints.get("urgency"), Some(Variant::U8(2)));
        let lifetime = match self.time {
            _ if is_urgent => Lifetime::Stays,
            0 => Lifetime::Stays,
            1.. => Lifetime::Time(Duration::from_millis(self.time as u64).max(LEAST)),
            _ => Lifetime::Time(TIME),
        };

        let (mut opens, mut choices) = (None, Vec::new());
        for pair in self.actions.as_chunks::<2>().0 {
            let [name, text] = pair;
            // This one is for the card itself.
            if name == "default" {
                opens = Some(name.clone());
            } else if choices.len() < MOST_CHOICES && !line(text).is_empty() {
                choices.push(Choice { name: name.clone(), text: line(text) });
            }
        }

        let program = hint("desktop-entry");
        let icon = [self.icon, program, self.app].into_iter().find_map(pictures::sign);
        let sent = ["image-data", "image_data", "icon_data"].into_iter().find_map(|name| match self.hints.get(name) {
            Some(Variant::Structure(image)) => image_data(image),
            _ => None,
        });
        let picture =
            sent.or_else(|| ["image-path", "image_path"].into_iter().find_map(|name| pictures::picture(hint(name))));
        let app = line(self.app);
        Note {
            app: if app.is_empty() { "Notification".into() } else { app },
            icon: icon.map(Sign::Theirs),
            title: line(self.title),
            body: plain(self.body),
            most_lines: MOST_LINES,
            picture,
            lifetime,
            is_urgent,
            opens,
            choices,
        }
    }
}

/// A picture as plain pixels: how wide and tall, how many bytes a row has, whether it can be see-through, how many bits a colour has, how
/// many colours, and the pixels.
fn image_data(sent: &Structure<'_>) -> Option<crate::picture::Image> {
    type Parts = (i32, i32, i32, bool, i32, i32, Vec<u8>);
    let (width, height, row, _, bits, colors, bytes) = Parts::try_from(sent.try_clone().ok()?).ok()?;
    (bits == 8).then(|| pictures::from_pixels((width, height), row, colors, &bytes))?
}

/// One line of plain text.
fn line(text: &str) -> String {
    let text: String =
        text.chars().take(LONGEST).map(|letter| if letter.is_control() { ' ' } else { letter }).collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Plain text with its lines. We say that we don't know markup, and some apps send it anyway: then the words stay and the rest goes.
fn plain(text: &str) -> String {
    const MARKS: [&str; 10] = ["b", "i", "u", "a", "p", "br", "img", "span", "strong", "em"];
    let (mut plain, mut rest) = (String::new(), text.char_indices().nth(LONGEST).map_or(text, |(end, _)| &text[..end]));
    while let Some(start) = rest.find('<') {
        let (before, mark) = rest.split_at(start);
        plain.push_str(before);
        let inside = mark[1..].split('>').next().unwrap_or_default();
        let name = inside.trim_start_matches('/').split([' ', '/']).next().unwrap_or_default().to_ascii_lowercase();
        if MARKS.contains(&name.as_str()) && mark.len() > inside.len() + 1 {
            plain.push_str(if name == "br" || name == "p" { "\n" } else { "" });
            rest = &mark[inside.len() + 2..];
        } else {
            plain.push('<');
            rest = &mark[1..];
        }
    }
    plain.push_str(rest);
    for (code, letter) in
        [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&apos;", "'"), ("&#39;", "'"), ("&amp;", "&")]
    {
        plain = plain.replace(code, letter);
    }
    plain.lines().map(line).filter(|line| !line.is_empty()).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sent<'a>(time: i32, hints: &[(&str, Variant<'a>)]) -> Sent<'a> {
        let hints = hints.iter().map(|(name, value)| ((*name).to_owned(), value.try_clone().unwrap())).collect();
        Sent { app: "An app", icon: "", title: "Hi", body: "", actions: Vec::new(), hints, time }
    }

    #[test]
    fn it_stays_as_long_as_its_app_says_but_you_get_time_to_read_it() {
        let time = |millis, hints: &[_]| sent(millis, hints).note().lifetime;
        let seconds = |seconds| Lifetime::Time(Duration::from_secs(seconds));
        assert_eq!([-1, 10_000, 5].map(|millis| time(millis, &[])), [seconds(7), seconds(10), seconds(3)]);
        assert_eq!(time(0, &[]), Lifetime::Stays);
        // Something urgent stays, whatever it says.
        let note = sent(500, &[("urgency", Variant::U8(2))]).note();
        assert_eq!((note.lifetime, note.is_urgent), (Lifetime::Stays, true));
        assert!(!sent(500, &[("urgency", Variant::U8(1))]).note().is_urgent);
    }

    #[test]
    fn a_click_on_the_card_and_the_buttons_are_what_the_app_says() {
        let actions = ["default", "Open", "yes", "Answer", "no", "", "alone"].map(String::from).to_vec();
        let note = Sent { actions, ..sent(0, &[]) }.note();
        assert_eq!(note.opens.as_deref(), Some("default"));
        assert_eq!(note.choices, [Choice { name: "yes".into(), text: "Answer".into() }]);
    }

    #[test]
    fn text_from_outside_is_only_text() {
        assert_eq!(
            plain("a <b>bold</b> <a href=\"x\">link</a><br/>next &amp;lt; &lt;b&gt;"),
            "a bold link\nnext &lt; <b>"
        );
        assert_eq!(plain("1 < 2 and <unknown> <b"), "1 < 2 and <unknown> <b");
        assert_eq!(plain("<img src=\"http://somewhere/x.png\">\n\n\0hi"), "hi");
        assert_eq!(line("two\nlines\t\u{1b}[31m"), "two lines [31m");
        assert_eq!(plain(&"é".repeat(5000)).chars().count(), LONGEST);
        assert_eq!(Sent { app: " ", ..sent(0, &[]) }.note().app, "Notification");
    }

    #[test]
    fn a_picture_that_makes_no_sense_isnt_there() {
        let picture = |width: i32, height: i32, row: i32, bytes: usize| {
            let parts = (width, height, row, true, 8, 4, vec![255u8; bytes]);
            sent(0, &[("image-data", Variant::from(Structure::from(parts)))]).note().picture.is_some()
        };
        assert!(picture(10, 10, 40, 400));
        for (width, height, row, bytes) in
            [(10, 10, 40, 399), (0, 0, 0, 0), (-1, -1, -4, 4), (10, 10, 4, 400), (i32::MAX, i32::MAX, i32::MAX, 400)]
        {
            assert!(!picture(width, height, row, bytes), "{width} {height} {row} {bytes}");
        }
        assert!(sent(0, &[("image-path", Variant::from("/dev/zero"))]).note().picture.is_none());
    }
}

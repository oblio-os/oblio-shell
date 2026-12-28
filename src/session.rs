use std::{
    env,
    fs::File,
    io::Write,
    os::{
        fd::{FromRawFd, OwnedFd},
        unix::process::parent_id,
    },
};

use rustix::io::{FdFlags, fcntl_setfd};

/// Our line to `oblio-session`: with it we say how we're doing, one word on a line. `OBLIO_SESSION_LINE` has the process that gave it,
/// and the number of an open file. How it works is in oblio-compositor, in `crates/oblio-session/src/lib.rs`.
///
/// When something else started us, or an older one, nobody listens, and that's fine.
pub struct Line(Option<File>);

impl Line {
    /// Take it, once, right at the start.
    pub fn take() -> Self {
        Self(env::var("OBLIO_SESSION_LINE").ok().and_then(|text| number(&text, parent_id())).and_then(open))
    }

    /// We can't show anything yet, and that's not a problem. Without a compositor, this can take long.
    pub fn waits(&mut self) {
        self.say("waits");
    }

    /// You can see us. There's nothing more to say after this, so only the first time counts.
    pub fn works(&mut self) {
        self.say("works");
        self.0 = None;
    }

    fn say(&mut self, word: &str) {
        if let Some(line) = &mut self.0 {
            // Without anyone to hear it, we go on.
            let _ = line.write_all(format!("{word}\n").as_bytes());
        }
    }
}

/// Only when it's from who started us. It could be left over from someone else, and then that number is another file.
fn number(text: &str, parent: u32) -> Option<i32> {
    let (process, number) = text.split_once(':')?;
    (process.parse() == Ok(parent)).then(|| number.parse().ok()).flatten().filter(|number| *number > 2)
}

fn open(number: i32) -> Option<File> {
    // SAFETY: `oblio-session` gave it to us, and nothing else here knows about it.
    let line = unsafe { OwnedFd::from_raw_fd(number) };
    // What we start doesn't get it.
    fcntl_setfd(&line, FdFlags::CLOEXEC).ok()?;
    Some(line.into())
}

#[cfg(test)]
mod tests {
    use super::number;

    #[test]
    fn a_line_from_someone_else_isnt_ours() {
        assert_eq!(number("40:7", 40), Some(7));
        for text in ["41:7", "40:2", "7", "40:", ""] {
            assert_eq!(number(text, 40), None, "{text}");
        }
    }
}

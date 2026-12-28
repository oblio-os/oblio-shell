use std::{
    fmt::{Arguments, Display},
    io::{self, Write},
};

/// Say that something is wrong. It ends up in the log.
///
/// `eprintln!` stops the whole program when it can't write, like on a full disk. That one isn't allowed here (`print_stderr` in
/// Cargo.toml). With this, when nobody can hear it, we go on.
macro_rules! say {
    ($($what:tt)*) => { $crate::say::line(format_args!($($what)*)) };
}
pub(crate) use say;

/// In one go, so that lines of two programs don't end up in each other.
pub fn line(what: Arguments) {
    let _ = io::stderr().write_all(format!("{what}\n").as_bytes());
}

/// Something that we try again and again. When it goes wrong, you hear it once, and not every time.
#[derive(Default)]
pub struct Trouble(Vec<(String, String)>);

impl Trouble {
    /// How it went this time. `what` is what's wrong if it didn't work, and each has its own trouble.
    pub fn hear<T>(&mut self, what: &str, result: Result<T, impl Display>) -> Option<T> {
        let (fine, error) = match result {
            Ok(fine) => (Some(fine), None),
            Err(error) => (None, Some(error.to_string())),
        };
        if let Some(news) = self.news(what, error) {
            say!("{what}: {news}");
        }
        fine
    }

    /// Only if it's something else than the last time.
    fn news(&mut self, what: &str, error: Option<String>) -> Option<String> {
        let before = self.0.iter().position(|(other, _)| other == what).map(|at| self.0.remove(at).1);
        let error = error?;
        self.0.push((what.to_owned(), error.clone()));
        Some(error).filter(|error| before.as_ref() != Some(error))
    }
}

#[cfg(test)]
mod tests {
    use super::Trouble;

    #[test]
    fn you_hear_the_same_trouble_once_until_it_works_again() {
        let mut trouble = Trouble::default();
        let mut says = |what, error: Option<&str>| trouble.news(what, error.map(str::to_owned)).is_some();
        assert_eq!(
            [says("bar", Some("full")), says("bar", Some("full")), says("dock", Some("full"))],
            [true, false, true]
        );
        assert_eq!([says("bar", None), says("bar", Some("full")), says("dock", Some("full"))], [false, true, false]);
    }
}

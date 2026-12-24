use std::{
    error::Error,
    ffi::OsString,
    fs,
    mem::MaybeUninit,
    os::{
        fd::{AsFd, BorrowedFd, OwnedFd},
        unix::ffi::OsStrExt,
    },
};

use rustix::fs::inotify::{self, CreateFlags, WatchFlags};

use super::settings::path;

/// Something to wait on: it has news when a file in the settings folder changed.
pub struct News {
    news: OwnedFd,
    /// What the settings file is called. If it's a link, also what the real one is called.
    names: Vec<OsString>,
}

/// Most editors put a new file in place of the old one, so we watch the folder. If the file is a link, also the folder where the
/// real one is. And only when a file is finished: halfway through saving it can be empty.
pub fn watch() -> Result<News, Box<dyn Error>> {
    let news = inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC)?;
    let (path, mut names) = (path()?, Vec::new());
    for file in [Some(path.clone()), fs::canonicalize(path).ok()].into_iter().flatten() {
        if let (Some(folder), Some(name)) = (file.parent(), file.file_name()) {
            inotify::add_watch(&news, folder, WatchFlags::CLOSE_WRITE | WatchFlags::MOVED_TO)?;
            names.push(name.to_owned());
        }
    }
    Ok(News { news, names })
}

impl News {
    /// Take all the news. Returns whether some of it is about the settings file: editors keep other files next to it.
    pub fn is_about_settings(&self) -> bool {
        let mut room = [MaybeUninit::uninit(); 4096];
        let mut all = inotify::Reader::new(&self.news, &mut room);
        let mut found = false;
        while let Ok(news) = all.next() {
            found |=
                self.names.iter().any(|name| news.file_name().is_some_and(|file| file.to_bytes() == name.as_bytes()));
        }
        found
    }
}

impl AsFd for News {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.news.as_fd()
    }
}

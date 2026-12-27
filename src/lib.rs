//!  # WatchIt!
//!
//! We've got our eyes on your files. WatchIt will run your callback when a file changes. It's easy to use and simple to understand. WatchIt is built on [notify](https://crates.io/crates/notify); its tests run on Linux, macOS and Windows.
//!
//! ## Usage
//!
//! Add watchit to your `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//!     watchit = "0.3"
//! ```
//!
//! Create a watcher with a callback, then add the files to watch:
//!
//! ```no_run
//! use watchit::Watcher;
//!
//! fn main() -> Result<(), watchit::Error> {
//!     let mut watcher = Watcher::new(|result| println!("{result:?}"))?;
//!     watcher.watch("config")?; // a folder that exists
//!     // Events arrive while `watcher` is alive.
//!     loop {
//!         std::thread::park(); // may wake on its own, hence the loop
//!     }
//! }
//! ```

/// Compiles the README examples.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;

use std::{path::Path, time::Duration};

pub use notify::Error;
use notify::RecursiveMode;
use notify_debouncer_full::new_debouncer;
pub use notify_debouncer_full::{DebounceEventHandler, DebounceEventResult, DebouncedEvent};

/// A watcher that monitors files for changes and debounces events.
///
/// The `Watcher` struct is responsible for setting up a file watcher and debouncing
/// file change events. It uses the `notify` crate to watch for file changes, and the
/// `notify-debouncer-full` crate to debounce those events.
pub struct Watcher {
    debouncer: notify_debouncer_full::Debouncer<
        notify::RecommendedWatcher,
        notify_debouncer_full::RecommendedCache,
    >,
}

impl Watcher {
    /// Creates a new file watcher with the provided debounce event handler.
    ///
    /// The file watcher will debounce events for 2 seconds before triggering the provided handler.
    /// This helps to reduce the number of events that need to be processed, especially when
    /// many files are being watched and modified in quick succession.
    ///
    /// # Arguments
    /// * `handler` - The debounce event handler to call when a file change is detected.
    ///
    /// # Returns
    /// A new instance of the file watcher.
    ///
    /// # Errors
    /// Returns an error if the platform watcher cannot start.
    pub fn new(handler: impl DebounceEventHandler) -> Result<Self, Error> {
        let result = Self {
            debouncer: new_debouncer(Duration::from_secs(2), None, handler)?,
        };
        tracing::debug!("Created new file watcher");
        Ok(result)
    }

    /// Watches a file or folder for changes.
    ///
    /// Changes are reported to the handler given to [`Watcher::new`]. A folder watch
    /// reports its direct entries only.
    ///
    /// # Errors
    /// Returns an error if the path cannot be watched, such as when it does not exist.
    pub fn watch(&mut self, path: impl AsRef<Path>) -> Result<(), Error> {
        self.add(path.as_ref(), RecursiveMode::NonRecursive)
    }

    /// Watches a folder and everything below it.
    ///
    /// # Errors
    /// Returns an error if the path cannot be watched, such as when it does not exist.
    pub fn watch_recursive(&mut self, path: impl AsRef<Path>) -> Result<(), Error> {
        self.add(path.as_ref(), RecursiveMode::Recursive)
    }

    /// Stops watching a path given to [`Watcher::watch`] or [`Watcher::watch_recursive`].
    ///
    /// # Errors
    /// Returns an error if the path is not being watched.
    pub fn unwatch(&mut self, path: impl AsRef<Path>) -> Result<(), Error> {
        self.debouncer.unwatch(path.as_ref())
    }

    fn add(&mut self, path: &Path, mode: RecursiveMode) -> Result<(), Error> {
        let result = self.debouncer.watch(path, mode);
        tracing::debug!("Watching for changes: {}", path.display());
        result
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, io::Write as _, sync::mpsc, time::Instant};

    use super::*;

    #[test]
    fn reports_a_write_to_a_watched_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("watched");
        fs::write(&path, b"before").unwrap();
        let (sender, receiver) = mpsc::channel();
        let mut watcher = Watcher::new(move |result: DebounceEventResult| {
            let _ = sender.send(result);
        })
        .unwrap();
        watcher.watch(path.to_str().unwrap()).unwrap();

        let mut file = fs::OpenOptions::new().append(true).open(&path).unwrap();
        file.write_all(b"after").unwrap();
        drop(file);

        let events = receiver.recv_timeout(Duration::from_secs(20));
        let events = events.expect("no event").expect("watch error");
        assert!(events
            .iter()
            .any(|e| e.kind.is_modify() || e.kind.is_create()));
    }

    #[test]
    fn events_arrive_after_the_two_second_debounce() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("watched");
        fs::write(&path, b"before").unwrap();
        let (sender, receiver) = mpsc::channel();
        let mut watcher = Watcher::new(move |result: DebounceEventResult| {
            let _ = sender.send(result);
        })
        .unwrap();
        watcher.watch(path.to_str().unwrap()).unwrap();

        let start = Instant::now();
        fs::write(&path, b"after").unwrap();

        receiver
            .recv_timeout(Duration::from_secs(20))
            .expect("no event")
            .expect("watch error");
        assert!(start.elapsed() >= Duration::from_secs(2));
    }

    #[test]
    fn a_folder_watch_does_not_report_files_in_subfolders() {
        let folder = tempfile::tempdir().unwrap();
        let sub = folder.path().join("sub");
        fs::create_dir(&sub).unwrap();
        let (sender, receiver) = mpsc::channel();
        let mut watcher = Watcher::new(move |result: DebounceEventResult| {
            let _ = sender.send(result);
        })
        .unwrap();
        watcher.watch(folder.path().to_str().unwrap()).unwrap();

        fs::write(sub.join("deep"), b"x").unwrap();
        fs::write(folder.path().join("direct"), b"x").unwrap();

        let mut names = Vec::new();
        while let Ok(result) = receiver.recv_timeout(Duration::from_secs(6)) {
            for event in result.expect("watch error") {
                for path in &event.paths {
                    names.extend(path.file_name().map(|n| n.to_owned()));
                }
            }
        }
        assert!(names.iter().any(|n| n == "direct"), "{names:?}");
        assert!(!names.iter().any(|n| n == "deep"), "{names:?}");
    }

    #[test]
    fn dropping_the_watcher_stops_the_callbacks() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("watched");
        fs::write(&path, b"before").unwrap();
        let (sender, receiver) = mpsc::channel::<DebounceEventResult>();
        let mut watcher = Watcher::new(move |result| {
            let _ = sender.send(result);
        })
        .unwrap();
        watcher.watch(path.to_str().unwrap()).unwrap();
        drop(watcher);

        fs::write(&path, b"after").unwrap();

        // The handler, and its sender, are dropped with the watcher.
        assert!(receiver.recv_timeout(Duration::from_secs(5)).is_err());
    }

    #[test]
    fn a_deleted_file_is_a_remove_event() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("doomed");
        fs::write(&path, b"x").unwrap();
        let (sender, receiver) = mpsc::channel();
        let mut watcher = Watcher::new(move |result: DebounceEventResult| {
            let _ = sender.send(result);
        })
        .unwrap();
        watcher.watch(folder.path().to_str().unwrap()).unwrap();

        fs::remove_file(&path).unwrap();

        let mut kinds = Vec::new();
        while let Ok(result) = receiver.recv_timeout(Duration::from_secs(6)) {
            kinds.extend(result.expect("watch error").into_iter().map(|e| e.kind));
        }
        assert!(kinds.iter().any(|k| k.is_remove()), "{kinds:?}");
    }

    #[test]
    fn one_watcher_watches_two_paths() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let (sender, receiver) = mpsc::channel();
        let mut watcher = Watcher::new(move |result: DebounceEventResult| {
            let _ = sender.send(result);
        })
        .unwrap();
        watcher.watch(first.path().to_str().unwrap()).unwrap();
        watcher.watch(second.path().to_str().unwrap()).unwrap();

        fs::write(first.path().join("one"), b"x").unwrap();
        fs::write(second.path().join("two"), b"x").unwrap();

        let mut names = Vec::new();
        while let Ok(result) = receiver.recv_timeout(Duration::from_secs(6)) {
            for event in result.expect("watch error") {
                for path in &event.paths {
                    names.extend(path.file_name().map(|n| n.to_owned()));
                }
            }
        }
        for expected in ["one", "two"] {
            assert!(names.iter().any(|n| n == expected), "{names:?}");
        }
    }

    #[test]
    fn a_missing_file_is_an_error() {
        let mut watcher = Watcher::new(|_: DebounceEventResult| {}).unwrap();
        assert!(watcher.watch("no-such-file.watchit").is_err());
        assert!(watcher.watch_recursive("no-such-file.watchit").is_err());
    }

    fn channel_watcher() -> (Watcher, mpsc::Receiver<DebounceEventResult>) {
        let (sender, receiver) = mpsc::channel();
        let watcher = Watcher::new(move |result: DebounceEventResult| {
            let _ = sender.send(result);
        })
        .unwrap();
        (watcher, receiver)
    }

    fn paths(receiver: &mpsc::Receiver<DebounceEventResult>) -> Vec<std::path::PathBuf> {
        let mut paths = Vec::new();
        // A deadline, so that a stream of events cannot keep this waiting for ever.
        let deadline = Instant::now() + Duration::from_secs(30);
        while let Ok(result) = receiver.recv_timeout(Duration::from_secs(6)) {
            for event in result.expect("watch error") {
                paths.extend(event.event.paths);
            }
            if Instant::now() > deadline {
                break;
            }
        }
        paths
    }

    fn names(receiver: &mpsc::Receiver<DebounceEventResult>) -> Vec<std::ffi::OsString> {
        paths(receiver)
            .iter()
            .filter_map(|p| p.file_name().map(|n| n.to_owned()))
            .collect()
    }

    #[test]
    fn a_recursive_watch_reports_files_in_subfolders() {
        let folder = tempfile::tempdir().unwrap();
        let sub = folder.path().join("sub");
        fs::create_dir(&sub).unwrap();
        let (mut watcher, receiver) = channel_watcher();
        watcher.watch_recursive(folder.path()).unwrap();

        fs::write(sub.join("deep"), b"x").unwrap();

        let names = names(&receiver);
        assert!(names.iter().any(|n| n == "deep"), "{names:?}");
    }

    #[test]
    fn unwatch_stops_one_path_and_keeps_the_others() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let (mut watcher, receiver) = channel_watcher();
        watcher.watch(first.path()).unwrap();
        watcher.watch(second.path()).unwrap();
        watcher.unwatch(first.path()).unwrap();

        fs::write(first.path().join("one"), b"x").unwrap();
        fs::write(second.path().join("two"), b"x").unwrap();

        let names = names(&receiver);
        assert!(names.iter().any(|n| n == "two"), "{names:?}");
        assert!(!names.iter().any(|n| n == "one"), "{names:?}");
    }

    #[test]
    fn a_relative_path_is_resolved_against_the_current_directory() {
        // Under the current directory, so that nothing has to change it.
        let folder = tempfile::tempdir_in(".").unwrap();
        let relative = Path::new(folder.path().file_name().unwrap());
        let (mut watcher, receiver) = channel_watcher();
        watcher.watch(relative).unwrap();

        fs::write(relative.join("inside"), b"x").unwrap();

        let paths = paths(&receiver);
        let expected = std::env::current_dir().unwrap().join(relative);
        let expected = expected.canonicalize().unwrap();
        assert!(
            paths.iter().any(|p| p.ends_with("inside")
                && p.parent()
                    .and_then(|d| d.canonicalize().ok())
                    .is_some_and(|d| d == expected)),
            "{paths:?}"
        );
    }

    #[test]
    fn a_renamed_file_is_reported_under_its_new_name() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("old"), b"x").unwrap();
        let (mut watcher, receiver) = channel_watcher();
        watcher.watch(folder.path()).unwrap();

        fs::rename(folder.path().join("old"), folder.path().join("new")).unwrap();

        let paths = paths(&receiver);
        assert!(paths.iter().any(|p| p.ends_with("new")), "{paths:?}");
    }

    #[test]
    fn unwatching_an_unwatched_path_is_an_error() {
        let folder = tempfile::tempdir().unwrap();
        let (mut watcher, _receiver) = channel_watcher();
        assert!(watcher.unwatch(folder.path()).is_err());
    }
}

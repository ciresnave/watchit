//!  # WatchIt!
//!
//! We've got our eyes on your files. WatchIt will run your callback when a file changes. It's easy to use and simple to understand. WatchIt is built on [notify](https://crates.io/crates/notify); its tests run on Linux, macOS and Windows.
//!
//! ## Usage
//!
//! Add watchit to your cargo.toml:
//!
//! ```toml
//! [dependencies]
//!     watchit = "0.2"
//! ```
//!
//! Create a watcher with a callback, then add the files to watch:
//!
//! ```no_run
//! use watchit::Watcher;
//!
//! let mut watcher = Watcher::new(|result| println!("{result:?}"));
//! watcher.watch("file.txt").unwrap();
//! // Events arrive while `watcher` is alive.
//! std::thread::park();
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
    /// # Panics
    /// Panics if the platform watcher cannot start.
    pub fn new(handler: impl DebounceEventHandler) -> Self {
        let result = Self {
            debouncer: new_debouncer(Duration::from_secs(2), None, handler).unwrap(),
        };
        tracing::debug!("Created new file watcher");
        result
    }

    /// Watches the specified file for changes.
    ///
    /// This function sets up a file watcher to monitor the specified file for any changes.
    /// Changes are reported to the handler given to [`Watcher::new`].
    /// The function returns a `Result` indicating whether the file watcher was successfully set up.
    ///
    /// # Arguments
    /// * `filename` - The path to the file to be watched.
    ///
    /// # Returns
    /// A `Result` containing either an empty `()` value on success, or an `Error` on failure.
    pub fn watch(&mut self, filename: &str) -> Result<(), Error> {
        let result = self
            .debouncer
            .watch(Path::new(filename), RecursiveMode::NonRecursive);

        tracing::debug!("Watching file for changes: {}", filename);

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
        });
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
        });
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
        });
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
        });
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
        });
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
        });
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
        let mut watcher = Watcher::new(|_: DebounceEventResult| {});
        assert!(watcher.watch("no-such-file.watchit").is_err());
    }
}

//!  # WatchIt!
//!
//! We've got our eyes on your files. WatchIt will run your callback when a file changes. It's easy to use and simple to understand. WatchIt is cross platform and works on Linux, BSD, Mac and Windows.
//!
//! ## Usage
//!
//! Add watchit to your cargo.toml:
//!
//! ```toml
//! [dependencies]
//!     watchit = "0.1"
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
    use std::{fs, io::Write as _, sync::mpsc};

    use super::*;

    #[test]
    fn reports_a_write_to_a_watched_file() {
        let path = std::env::temp_dir().join(format!("watchit-test-{}", std::process::id()));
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
        fs::remove_file(&path).unwrap();
        assert!(!events.expect("no event").expect("watch error").is_empty());
    }

    #[test]
    fn a_missing_file_is_an_error() {
        let mut watcher = Watcher::new(|_: DebounceEventResult| {});
        assert!(watcher.watch("no-such-file.watchit").is_err());
    }
}

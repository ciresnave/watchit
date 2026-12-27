use std::{fs, sync::mpsc, thread, time::Duration};

use watchit::{DebounceEventResult, Watcher};

fn channel_watcher() -> (
    Watcher,
    mpsc::Receiver<(thread::ThreadId, DebounceEventResult)>,
) {
    let (sender, receiver) = mpsc::channel();
    let watcher = Watcher::new(move |result: DebounceEventResult| {
        let _ = sender.send((thread::current().id(), result));
    })
    .unwrap();
    (watcher, receiver)
}

#[test]
fn the_callback_runs_on_another_thread_and_gets_notify_kinds() {
    let folder = tempfile::tempdir().unwrap();
    let (mut watcher, receiver) = channel_watcher();
    watcher.watch(folder.path()).unwrap();

    fs::write(folder.path().join("made"), b"x").unwrap();

    let (id, result) = receiver.recv_timeout(Duration::from_secs(20)).unwrap();
    assert_ne!(id, thread::current().id());
    // Compiles only if the kinds are those of the `notify` named in the manifest.
    assert!(result
        .unwrap()
        .iter()
        .any(|e| matches!(e.kind, notify::EventKind::Create(_))));
}

#[test]
fn a_folder_watch_sees_a_file_saved_by_replacing_it() {
    let folder = tempfile::tempdir().unwrap();
    let saved = folder.path().join("app.toml");
    fs::write(&saved, b"before").unwrap();
    let (mut watcher, receiver) = channel_watcher();
    watcher.watch(folder.path()).unwrap();

    // Twice, as a watch on the file itself could survive the first.
    for round in 0..2 {
        let temporary = folder.path().join("app.toml.tmp");
        fs::write(&temporary, b"after").unwrap();
        fs::rename(&temporary, &saved).unwrap();

        let mut seen = false;
        while let Ok((_, result)) = receiver.recv_timeout(Duration::from_secs(6)) {
            seen |= result.unwrap().iter().any(|e| {
                (e.kind.is_create() || e.kind.is_modify())
                    && e.paths.iter().any(|p| p.ends_with("app.toml"))
            });
        }
        assert!(seen, "save {round} was not reported");
    }
}

#[test]
fn a_channel_sender_is_a_handler() {
    let folder = tempfile::tempdir().unwrap();
    let (sender, receiver) = mpsc::channel::<DebounceEventResult>();
    let mut watcher = Watcher::new(sender).unwrap();
    watcher.watch(folder.path()).unwrap();

    fs::write(folder.path().join("made"), b"x").unwrap();

    let events = receiver.recv_timeout(Duration::from_secs(20));
    assert!(!events.expect("no event").expect("watch error").is_empty());
}

# WatchIt! :eye:

We've got our eyes on your files. WatchIt will run your callback when a file changes. It's easy to use and simple to understand. WatchIt is cross platform and works on Linux, BSD, Mac and Windows.

## Usage

Add watchit to your cargo.toml:

```toml
[dependencies]
    watchit = "0.1"
```

Create a watcher with a callback, then add the files to watch:

```rust,no_run
use watchit::Watcher;

let mut watcher = Watcher::new(|result| println!("{result:?}"));
watcher.watch("file.txt").unwrap();
// Events arrive while `watcher` is alive.
std::thread::park();
```

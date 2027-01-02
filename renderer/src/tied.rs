//! Python scripts the app runs in the background (the BTD6 mod import) end with the app, and with everything they started:
//! quit, crashed or ended from the task manager. Left alone, an import went on by itself after the app was gone, and the
//! next start put a second one beside it on the same folders.
//! Windows: a job object that ends its processes when the app's handle to it is gone. Elsewhere: a pipe only the app holds
//! open; the script's process watches it and ends its process group when it closes.
use std::path::Path;
use std::process::{Child, Command};

#[cfg(unix)]
const WATCH: &str = r#"import os, runpy, signal, sys, threading
fd = os.dup(0)
null = os.open(os.devnull, os.O_RDONLY)
os.dup2(null, 0)
def watch():
    try:
        while os.read(fd, 64):
            pass
    except OSError:
        pass
    os.killpg(0, signal.SIGKILL)
threading.Thread(target=watch, daemon=True).start()
sys.argv = sys.argv[1:]
runpy.run_path(sys.argv[0], run_name="__main__")
"#;

/// `python -I script`, to be started with `spawn`.
pub fn script(python: &Path, script: &Path) -> Command {
    let mut cmd = Command::new(python);
    cmd.arg("-I");
    // (No console window: CREATE_NO_WINDOW.)
    #[cfg(windows)] { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000); }
    #[cfg(unix)] { use std::os::unix::process::CommandExt; cmd.process_group(0).args(["-c", WATCH]).stdin(std::process::Stdio::piped()); }
    cmd.arg(script);
    cmd
}

/// What keeps a started script alive: hold it until the script has ended.
pub struct Tie(#[cfg(unix)] #[allow(dead_code)] Option<std::process::ChildStdin>);

pub fn spawn(cmd: &mut Command) -> std::io::Result<(Child, Tie)> {
    let mut child = cmd.spawn()?;
    let tie = tie(&mut child);
    Ok((child, tie))
}
#[cfg(windows)]
fn tie(child: &mut Child) -> Tie {
    crate::mem_guard::end_with_app(child);
    Tie()
}
#[cfg(unix)]
fn tie(child: &mut Child) -> Tie {
    Tie(child.stdin.take())
}

/// The one turn for importing into a data folder, whichever window of the game asks: a lock of the system's, gone with the
/// program that had it, so a crash leaves none behind. Waits for the other (`waiting` is told once). A disk without locks: no turn.
pub fn turn(file: &Path, waiting: impl FnOnce()) -> Option<std::fs::File> {
    let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(file).ok()?;
    let mut waiting = Some(waiting);
    loop {
        match lock.try_lock() {
            Ok(()) => return Some(lock),
            Err(std::fs::TryLockError::WouldBlock) => {
                if let Some(tell) = waiting.take() { tell(); }
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
            Err(_) => return None,
        }
    }
}

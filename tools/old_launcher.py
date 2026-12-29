"""An update run by a launcher up to 0.876. That launcher is already on the players' computers and can't be
changed, but it runs the *new* release's setup (tools/extract_all.py), which does here what it leaves out:

- the game still open when the update is swapped in: Windows refuses to move its data, and the whole update
  would be thrown away. Setup waits at its end until the game is closed (this also keeps a match saved meanwhile).
- a virus scanner still reading the new files: the same. Setup waits until the folder can be moved.
- a full disk: said before the work, by its real size (that launcher asks for 7 GB only).
- the computer falling asleep: that launcher then counts the setup as stuck. It is kept awake.
- a failed update: that launcher starts the old version without a word. A message says why.

Newer launchers do all of this themselves and set RRBTD6_LAUNCHER_ASKS. Standard library only.
"""
import contextlib
import os
import shutil
import subprocess
import sys
import threading
import time
from pathlib import Path

GAME = "rrbtd6.exe" if os.name == "nt" else "rrbtd6"
# The most a full export takes on the disk (measured 2026-12-27 and 28: 14 GB, 6.7 of them the temporary unpacked bundles).
EXPORT_GB = 15


def install_being_updated(root):
    """The install whose update is prepared in `root` (<install>/update/payload) by an older launcher, else None."""
    root = Path(root)
    if os.environ.get("RRBTD6_LAUNCHER_ASKS") or root.name != "payload" or root.parent.name != "update":
        return None
    install = root.parent.parent
    return install if (install / "local_extracted").is_dir() else None


@contextlib.contextmanager
def awake():
    """The computer doesn't fall asleep by itself meanwhile (closing a laptop's lid still does it)."""
    helper = None
    if os.name == "nt":
        import ctypes
        ctypes.windll.kernel32.SetThreadExecutionState(0x80000001)  # ES_CONTINUOUS | ES_SYSTEM_REQUIRED
    elif sys.platform == "darwin":
        with contextlib.suppress(OSError):
            helper = subprocess.Popen(["caffeinate", "-i", "-w", str(os.getpid())])
    try:
        yield
    finally:
        if os.name == "nt":
            ctypes.windll.kernel32.SetThreadExecutionState(0x80000000)
        if helper:
            helper.terminate()


def folder_gb(folder):
    total = 0
    for at, _, names in os.walk(folder):
        for name in names:
            with contextlib.suppress(OSError):
                total += os.lstat(os.path.join(at, name)).st_size
    return total / 2**30


def check_space(out):
    """That launcher has copied the installed data to `out` by now; the export removes the copy before it starts."""
    need = max(3, round(EXPORT_GB - folder_gb(out)))
    free = shutil.disk_usage(out if out.is_dir() else out.parent).free / 2**30
    if free < need:
        sys.exit(f"Not enough free disk space: the update needs about {need} GB more on the drive with "
                 f"{out.parent.parent.parent}, and {free:.1f} GB are free.")


def is_open(program):
    """Whether Windows refuses to write to `program` because it is running (or read by something)."""
    import ctypes
    from ctypes import wintypes
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.CreateFileW.restype = wintypes.HANDLE
    kernel.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    handle = kernel.CreateFileW(str(program), 0x40000000, 7, None, 3, 0, None)  # GENERIC_WRITE, shared, OPEN_EXISTING
    if handle == wintypes.HANDLE(-1).value:
        return ctypes.get_last_error() == 32  # ERROR_SHARING_VIOLATION
    kernel.CloseHandle(handle)
    return False


def say_waiting(words):
    # The setup window shows a progress line's middle part; the other line tells the launcher setup isn't stuck.
    print(f"[###########################-]  99.9% | {words} | ETA: waiting for you", flush=True)
    print("== waiting", flush=True)


def wait_until_closed(install, pause=3.0):
    """macOS and Linux move the files of an open game without trouble."""
    if os.name != "nt":
        return
    program = install / GAME
    while is_open(program):
        say_waiting("Close the game to finish the update")
        time.sleep(pause)


def wait_until_movable(folder, seconds=120.0, pause=1.0):
    """Tries the move the launcher is about to make, on the update's own copy."""
    if os.name != "nt":
        return
    aside = folder.with_name(folder.name + ".moving")
    end = time.monotonic() + seconds
    while True:
        try:
            os.rename(folder, aside)
            break
        except OSError as error:
            if time.monotonic() > end:
                print(f"== {folder.name} is still in use: {error}", flush=True)
                return
            say_waiting("Finishing the update")
            time.sleep(pause)
    while True:
        try:
            os.rename(aside, folder)
            return
        except OSError:
            if time.monotonic() > end + seconds:
                raise
            time.sleep(pause)


def reason(error):
    """The failure in the player's words."""
    text = str(error.code if isinstance(error, SystemExit) else error)
    low = f"{type(error).__name__}: {text}".lower()
    if any(w in low for w in ("not enough free disk space", "no space left", "winerror 112", "errno 28")):
        own = text if text.startswith("Not enough free") else "The disk is full."
        return f"{own} Free up some space, then start RustTD6 again."
    if any(w in low for w in ("memoryerror", "out of memory", "unable to allocate", "winerror 1455")):
        return "Your PC ran out of memory. Close other programs (browsers and games especially), then start RustTD6 again."
    if "btd6's files are incomplete" in low:
        return "BTD6 is still downloading or updating. Let Steam or Epic finish, then start RustTD6 again."
    if any(w in low for w in ("winerror 5]", "winerror 32]", "winerror 225", "permissionerror")):
        return "Windows or an antivirus program stopped RustTD6 from using one of its files. If it keeps happening, allow RustTD6's folder in your antivirus."
    return "Something went wrong while reading BTD6. If it keeps happening, ask for help on Discord (discord.gg/GBah4crmpC) and attach setup.log from RustTD6's folder."


def failed(out, error):
    """Says why the update failed, and gives back the space its half-made data takes (the launcher deletes it
    only at its next start). The launcher starts the installed version afterwards."""
    text = (f"The RustTD6 update didn't finish. {reason(error)}\n\nYou can still play the version you have. "
            "RustTD6 offers the update again next time you start it.")
    print(f"== {text}".replace("\n\n", " "), flush=True)
    shutil.rmtree(out, ignore_errors=True)
    if os.name != "nt" or os.environ.get("RRBTD6_NO_DIALOGS"):
        return
    import ctypes
    box = threading.Thread(target=ctypes.windll.user32.MessageBoxW, args=(None, text, "RustTD6 update", 0x50030), daemon=True)  # warning, in front
    box.start()
    while box.is_alive():
        box.join(5)
        print("== waiting", flush=True)

"""Runs a command, and every program it starts, on a Windows desktop of its own that is never shown: games draw
normally there (real OpenGL, real window sizes) and nothing appears on the owner's screen.

  python tools/coop_soak/hidden_desktop.py <command...>      waits; exits with the command's code
"""
import ctypes as c, os, subprocess, sys
from ctypes import wintypes as w
class SI(c.Structure):
    _fields_ = [("cb", w.DWORD), ("r", w.LPWSTR), ("desktop", w.LPWSTR), ("title", w.LPWSTR), *[(n, w.DWORD) for n in ("x", "y", "xs", "ys", "xc", "yc", "fill", "flags")],
                ("show", w.WORD), ("r2", w.WORD), ("r3", c.c_void_p), ("i", w.HANDLE), ("o", w.HANDLE), ("e", w.HANDLE)]
class PI(c.Structure): _fields_ = [("p", w.HANDLE), ("t", w.HANDLE), ("pid", w.DWORD), ("tid", w.DWORD)]
u, k = c.WinDLL("user32", use_last_error=True), c.WinDLL("kernel32", use_last_error=True)
u.CreateDesktopW.restype = w.HANDLE; u.CreateDesktopW.argtypes = [w.LPCWSTR, c.c_void_p, c.c_void_p, w.DWORD, w.DWORD, c.c_void_p]
k.CreateProcessW.argtypes = [w.LPCWSTR, w.LPWSTR, c.c_void_p, c.c_void_p, w.BOOL, w.DWORD, c.c_void_p, w.LPCWSTR, c.POINTER(SI), c.POINTER(PI)]
k.GetStdHandle.restype = w.HANDLE; k.WaitForSingleObject.argtypes = [w.HANDLE, w.DWORD]; k.GetExitCodeProcess.argtypes = [w.HANDLE, c.POINTER(w.DWORD)]
k.SetHandleInformation.argtypes = [w.HANDLE, w.DWORD, w.DWORD]
name = f"rusttd6-coop-{os.getpid()}"
desk = u.CreateDesktopW(name, None, None, 0, 0x10000000, None)  # GENERIC_ALL
if not desk: raise c.WinError(c.get_last_error())
si = SI(); si.cb = c.sizeof(SI); si.desktop = name; si.flags = 0x100  # STARTF_USESTDHANDLES
si.i, si.o, si.e = (k.GetStdHandle(w.DWORD(n)) for n in (-10 & 0xffffffff, -11 & 0xffffffff, -12 & 0xffffffff))
for h in (si.i, si.o, si.e): k.SetHandleInformation(h, 1, 1)
pi = PI(); line = c.create_unicode_buffer(subprocess.list2cmdline(sys.argv[1:]))
if not k.CreateProcessW(None, line, None, None, True, 0x08000000, None, None, c.byref(si), c.byref(pi)): raise c.WinError(c.get_last_error())
k.WaitForSingleObject(pi.p, 0xffffffff); code = w.DWORD(); k.GetExitCodeProcess(pi.p, c.byref(code)); sys.exit(code.value)

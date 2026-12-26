"""Where a running Windows game crashes: attaches to it as a debugger, waits for its fatal exception and
prints the crashing thread's calls (every code address on its stack, from the program's .pdb; some are old).

  python tools/crash_stack.py <pid> [<program's .pdb folder>]

It only watches: the game goes on and ends as it would alone. Ends with the game.
"""
import ctypes as C, struct, sys, collections
from ctypes import wintypes as W
k = C.WinDLL("kernel32", use_last_error=True); d = C.WinDLL("dbghelp", use_last_error=True)
pid = int(sys.argv[1]); where = sys.argv[2] if len(sys.argv) > 2 else None
for f, r, a in ((k.OpenProcess, W.HANDLE, [W.DWORD, W.BOOL, W.DWORD]), (k.OpenThread, W.HANDLE, [W.DWORD, W.BOOL, W.DWORD]), (k.GetThreadContext, W.BOOL, [W.HANDLE, C.c_void_p]),
                (k.ReadProcessMemory, W.BOOL, [W.HANDLE, C.c_uint64, C.c_void_p, C.c_size_t, C.c_void_p]), (d.SymInitialize, W.BOOL, [W.HANDLE, C.c_char_p, W.BOOL]),
                (d.SymFromAddr, W.BOOL, [W.HANDLE, C.c_uint64, C.c_void_p, C.c_void_p]), (d.SymGetModuleBase64, C.c_uint64, [W.HANDLE, C.c_uint64])): f.restype, f.argtypes = r, a
proc = k.OpenProcess(0x1FFFFF, False, pid)
if not proc or not k.DebugActiveProcess(pid): sys.exit(f"can't attach: error {C.get_last_error()}")
k.DebugSetProcessKillOnExit(False); print("watching", pid, flush=True)
def read(at, n):
    b = C.create_string_buffer(n); got = C.c_size_t()
    k.ReadProcessMemory(proc, at, b, n, C.byref(got)); return b.raw[:got.value]
def name(a):
    b = C.create_string_buffer(88 + 512); struct.pack_into("<I", b, 0, 88); struct.pack_into("<I", b, 80, 500); off = C.c_uint64()
    return b.raw[84:].split(b"\0")[0].decode(errors="replace") + f"+{off.value:#x}" if d.SymFromAddr(proc, a, C.byref(off), b) else None
def report(tid, code, at):
    d.SymInitialize(proc, where.encode() if where else None, True)
    th = k.OpenThread(0x1FFFFF, False, tid); raw = C.create_string_buffer(1232 + 16); base = (C.addressof(raw) + 15) & ~15
    C.memset(base, 0, 1232); struct.pack_into("<I", (C.c_char * 1232).from_address(base), 0x30, 0x10000B); k.GetThreadContext(th, base)
    ctx = C.string_at(base, 1232); rsp, rip = struct.unpack_from("<Q", ctx, 0x98)[0], struct.unpack_from("<Q", ctx, 0xF8)[0]
    print(f"exception {code:#x} at {at:#x} in {name(at)}, thread {tid}, stack pointer {rsp:#x}", flush=True)
    main = d.SymGetModuleBase64(proc, at); data, p = b"", rsp
    while len(data) < 70 << 20:
        b = read(p, 4096 - p % 4096)
        if not b: break
        data += b; p += len(b)
    print(f"{len(data) / 1024:.0f} KB of stack in use"); calls, seen = [], collections.Counter()
    for i in range(0, len(data) - 7, 8):
        v = struct.unpack_from("<Q", data, i)[0]
        if 0x7FF000000000 <= v < 0x800000000000 and (n := name(v)) and read(v - 5, 1) == b"\xe8": calls.append((i, n)); seen[n.split("+")[0]] += 1
    print("most often:"); [print(f"  {c:6} {n}") for n, c in seen.most_common(12)]
    print("top of the stack:"); [print(f"  {i:#9x} {n}") for i, n in calls[:60]]
    print("bottom:"); [print(f"  {i:#9x} {n}") for i, n in calls[-25:]]; sys.stdout.flush()
ev = C.create_string_buffer(256)
while k.WaitForDebugEvent(ev, 0xFFFFFFFF):
    code, p, tid = struct.unpack_from("<III", ev, 0); go = 0x00010002
    if code == 1:
        ex, = struct.unpack_from("<I", ev, 16); at, = struct.unpack_from("<Q", ev, 32); first, = struct.unpack_from("<I", ev, 16 + 152)
        if ex == 0x80000003: go = 0x00010002
        else:
            go = 0x80010001
            if ex == 0xC00000FD or not first: report(tid, ex, at)
    k.ContinueDebugEvent(p, tid, go)
    if code == 5: print("ended, exit code %#x" % struct.unpack_from("<I", ev, 16)[0]); break

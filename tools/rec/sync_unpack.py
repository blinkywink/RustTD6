"""sync_unpack.py <tar file or -> : unpacks sources over the current folder, writing only files whose CONTENT changed, with the
time of now. (tar keeps the commit's times; cargo then took sources newer than its last build for older ones and handed out the
program of the build before: 3007d8c27 held three other branches' rules, 2026-12-23.)"""
import os, sys, tarfile
t = tarfile.open(sys.argv[1]) if sys.argv[1] != "-" else tarfile.open(fileobj=sys.stdin.buffer, mode="r|")
n = 0
for m in t:
    p = os.path.normpath(m.name)
    if p.split(os.sep)[0] in ("research", "local_extracted", "..") or os.path.isabs(p): continue
    if m.issym():
        if not (os.path.islink(p) and os.readlink(p) == m.linkname):
            if os.path.lexists(p): os.remove(p)
            os.makedirs(os.path.dirname(p) or ".", exist_ok=True); os.symlink(m.linkname, p); n += 1
    elif m.isfile():
        d = t.extractfile(m).read()
        try: same = open(p, "rb").read() == d
        except OSError: same = False
        if not same:
            os.makedirs(os.path.dirname(p) or ".", exist_ok=True)
            with open(p, "wb") as f: f.write(d)
            n += 1
        if m.mode & 0o111 and not os.access(p, os.X_OK): os.chmod(p, 0o755)
print("sources: %d files changed" % n)

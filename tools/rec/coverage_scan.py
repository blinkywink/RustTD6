"""Headers of every recording, for coverage_matrix.py. Runs on the Mac (one process, first lines only):

    scp tools/rec/coverage_scan.py evan@10.1.10.221:  &&  ssh ... 'nice python3 coverage_scan.py'

Writes ~/coverage_hdr.jsonl.gz: set, name, size, the gzip's own time (the recording's date, kept when files
are copied), the scenario settings, and the newest result of the runs named in ~/catchup_cov.py.
"""
import glob
import gzip
import json
import os
import re
import struct

H = os.path.expanduser("~")
R = H + "/rrbtd6-regress/research/dumps/recordings/pending"
KEEP = {"tower", "checked", "refused", "target", "camo", "knowledge", "boss"}
res = {}
for run in re.findall(r"'([0-9a-f]+@[^']+)'", open(H + "/catchup_cov.py").read()):
    for f in glob.glob(f"{H}/catchup/{run}/res.*"):
        for line in open(f, errors="replace"):
            p = line.rstrip("\n").split("|")
            if len(p) > 1 and "/pending/" in p[0] and p[1].split():
                res[p[0].split("/pending/")[1]] = p[1][:120]
n = 0
with gzip.open(H + "/coverage_hdr.jsonl.gz", "wt") as out:
    for key, r in sorted(res.items()):
        p = f"{R}/{key}"
        if not os.path.exists(p):
            continue
        b = open(p, "rb").read(8)
        gz = b[:2] == b"\x1f\x8b"
        o = dict(key=re.sub(r"\.rec(\.gz)?$", "", key), size=os.path.getsize(p), date=struct.unpack("<I", b[4:8])[0] if gz else 0, res=r, h={})
        with gzip.open(p, "rt", errors="replace") if gz else open(p, errors="replace") as f:
            for k, line in enumerate(f):
                if line.startswith("F ") or k > 4000:
                    break
                if line.startswith("REU") and "calls" not in o:
                    o["calls"] = line.split("@")[-1].split()[:4]
                if line.startswith("# "):
                    a = line[2:].rstrip("\r\n").split(" ", 1)
                    if a[0] == "SimRecorder":
                        o["head"] = a[1]
                    elif a[0] in KEEP:
                        o["h"].setdefault(a[0], []).append(a[1] if len(a) > 1 else "")
        out.write(json.dumps(o) + "\n")
        n += 1
print(n)

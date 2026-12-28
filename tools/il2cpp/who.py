"""Name the methods that contain given addresses, e.g. the return addresses of a recording's XS lines.

    python -I tools/il2cpp/who.py 0x18115a56a 0x181174e84
"""
import bisect
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
from methods_of import methods_of  # noqa: E402

rows = sorted((va, tn.split(".")[-1] + "::" + mn) for tn, mn, _, va, _, _ in methods_of("~Assets.Scripts") if va)
starts = [r[0] for r in rows]
for arg in sys.argv[1:]:
    a = int(arg, 16)
    i = bisect.bisect_right(starts, a) - 1
    if i >= 0 and a - starts[i] < 0x6000:  # further off: engine or library code
        print(hex(a), hex(starts[i]), rows[i][1])

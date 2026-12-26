"""Compares co-op soak clients' per-frame digests (renderer/src/coop_soak.rs digests.log).

Usage: python compare.py <digests.log> <digests.log> [...]
Prints the frames every log has, the first frame where any two differ (with each log's round, cash,
towers and bloons there) and exits 1 on a difference. A frame played again after a resync or a
rejoin's replay counts by its last line. A match whose round doesn't change for STILL frames is a
standing one, which proves nothing: STANDSTILL, exit 1.
"""
import sys

STILL = 3000


def load(path):
    frames = {}
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            parts = line.split()
            if len(parts) >= 2 and parts[0].isdigit():
                frames[int(parts[0])] = parts[1:]
    return frames


def main(paths):
    logs = [load(p) for p in paths]
    common = set(logs[0])
    for log in logs[1:]:
        common &= set(log)
    if not common:
        print("no common frames")
        return 1
    for frame in sorted(common):
        values = [log[frame][0] for log in logs]
        if len(set(values)) > 1:
            print(f"DIFFER at frame {frame} (of {len(common)} common, {min(common)}..{max(common)})")
            for p, log in zip(paths, logs):
                print(f"  {p}: {' '.join(log[frame])}")
            return 1
    since, at = None, None
    for frame in sorted(set().union(*logs)):
        values = next(log[frame] for log in logs if frame in log)
        round_ = values[1] if len(values) > 1 else None
        if round_ != at:
            since, at = frame, round_
        elif round_ is not None and frame - since > STILL:
            print(f"STANDSTILL: round {round_[1:]} from frame {since} to {frame} and on; the frames up to {since} match")
            return 1
    print(f"MATCH {len(common)} common frames {min(common)}..{max(common)}; per log: " + ", ".join(str(len(l)) for l in logs))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

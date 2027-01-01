"""Interface texts that run past their box worse than in English: reads the logs of runs with RRBTD6_TEXT_CHECK=<frames>
(renderer/src/text_check.rs: every language after the other), one per screen, named <screen>.log.

    python tools/ui/text_check.py <folder of logs> [least excess, default 0.1]
"""
import collections
import sys
from pathlib import Path


def read(log):
    """language -> node -> its texts' (excess, text), in drawing order."""
    out = collections.defaultdict(lambda: collections.defaultdict(list))
    for line in log.read_text(encoding="utf8", errors="replace").splitlines():
        if line.startswith("text over: "):
            lang, node, w, h, _, text = line[11:].split(" | ", 5)
            out[lang][node].append((max(float(w), float(h)), text))
    return out


def findings(folder, least=0.1):
    """(excess past English, screen, language, node, text), the worst first."""
    out = []
    for p in Path(folder).glob("*.log"):
        by = read(p)
        english = by.pop("English", {})
        for lang, nodes in by.items():
            for node, texts in nodes.items():
                base = max((e for e, _ in english.get(node, [])), default=0.0)
                e, text = max(texts)
                if e - base >= least:
                    out.append((round(e - base, 2), p.stem, lang, node, text))
    return sorted(out, reverse=True)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf8")
    for f in findings(sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 0.1):
        print(*f, sep=" | ")

"""Find your way in the game's code without reading the big files. Always up to date: it reads the source each time.

  python tools/code_map.py                  the source files: lines, functions, their longest function
  python tools/code_map.py <word> [word]    functions, types and rules (P-NAME) with all these words, as file:first-last
  python tools/code_map.py --in <function>  the parts of one long function: its "// SECTION: ..." labels and its rules, in order

Mark the parts of a long function with a comment line `// SECTION: what this part does`.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIRS = ("renderer/src", "coop/src", "launcher/src", "engine/src")
ITEM = re.compile(r"^(\s*)(?:pub(?:\([^)]*\))? )?(?:const |unsafe |async )*(fn|struct|enum|trait|macro_rules!) ?(\w+)")
RULE = re.compile(r"\bP-[A-Z][A-Z0-9]{2,}\b")
LIMIT = 40


def items(text):
    """[kind, name, first line, last line, its comment's first line] of each function and type, in order."""
    lines, out = text.splitlines(), []
    for n, line in enumerate(lines):
        m = ITEM.match(line)
        if not m:
            continue
        indent, end = m[1], n
        if not line.rstrip().endswith((";", "}")):
            # rustfmt puts the closing bracket at the item's own indent
            end = next((k for k in range(n + 1, len(lines)) if lines[k].startswith((indent + "}", indent + ");"))), n)
        k = n
        while k and lines[k - 1].strip().startswith(("///", "#[")):
            k -= 1
        doc = next((x.strip()[3:].strip() for x in lines[k:n] if x.strip().startswith("///")), "")
        out.append((m[2], m[3], n + 1, end + 1, doc))
    return out


def inside(its, line):
    """The innermost function around a line."""
    best = [i for i in its if i[0] == "fn" and i[2] <= line <= i[3]]
    return max(best, key=lambda i: i[2], default=None)


def sources(root=ROOT):
    for d in DIRS:
        for p in sorted((root / d).rglob("*.rs")):
            yield p.relative_to(root).as_posix(), p.read_text(encoding="utf8", errors="replace")


def overview(src):
    for name, text in src:
        fns = [i for i in items(text) if i[0] == "fn"]
        top = max(fns, key=lambda i: i[3] - i[2], default=None)
        yield f"{len(text.splitlines()):6} lines {len(fns):5} fn  {name}" + (f"  (longest: {top[1]}, {top[3] - top[2] + 1})" if top else "")


def find(src, words):
    words = [w.lower() for w in words]
    exact, rest, rules = [], [], []
    for name, text in src:
        its = items(text)
        for kind, n, a, b, doc in its:
            if all(w in f"{n} {doc}".lower() for w in words):
                row = f"{name}:{a}-{b}  {kind} {n}  {doc[:90]}"
                (exact if all(w in n.lower() for w in words) else rest).append(row)
        seen = set()
        for k, line in enumerate(text.splitlines(), 1):
            for r in RULE.findall(line):
                if r not in seen and all(w in line.lower() for w in words):
                    seen.add(r)
                    f = inside(its, k)
                    rules.append(f"{name}:{k}  {r} in {f[1] if f else 'the file'}  {line.strip().lstrip('/ ')[:100]}")
    return exact + rest + rules


def parts(src, function):
    for name, text in src:
        lines = text.splitlines()
        for kind, n, a, b, _ in items(text):
            if kind != "fn" or n != function:
                continue
            yield f"{name}:{a}-{b}  fn {n}"
            for k in range(a, b + 1):
                line = lines[k - 1].strip()
                if line.startswith("// SECTION:"):
                    yield f"{k:7}  {line[3:]}"
                elif line.startswith("//") and RULE.search(line):
                    yield f"{k:7}      {RULE.search(line)[0]}  {line.lstrip('/ ')[:100]}"


def main(args):
    if args[:1] == ["--in"] and len(args) == 2:
        rows, limit = list(parts(sources(), args[1])), 400
    elif args and not args[0].startswith("-"):
        rows, limit = find(sources(), args), LIMIT
    elif not args:
        rows, limit = list(overview(sources())), 400
    else:
        print(__doc__)
        return 2
    print("\n".join(rows[:limit]) or "nothing found")
    if len(rows) > limit:
        print(f"... {len(rows) - limit} more: add a word")
    return 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main(sys.argv[1:]))

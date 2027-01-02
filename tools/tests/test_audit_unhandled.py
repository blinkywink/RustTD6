"""tools/assets/audit_unhandled.py finds what nothing of ours handles; and in the game's own model there is nothing new, i.e. nothing that
isn't on the reviewed list (tools/assets/audit_unhandled.json). The second part needs a full setup's data (RRBTD6_REC_DATA or local_extracted)."""
import json
import os
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "assets"))
import audit_unhandled as audit  # noqa: E402

GUID = "5e1f00d5e1f00d5e1f00d5e1f00d5e1f"
NOBODY = "Zqx" + "NeverSeenModel"   # (in two pieces, so that no source has the word)


def small_model(data):
    """A game with one tower: a type of ours, one nobody knows, an effect that was never exported."""
    lists = list(audit.LISTS)
    objs = [{"i": 0, "type": "GameModel", "f": {k: {"$ref": 100 + n} for n, k in enumerate(lists)}},
            {"i": 1, "type": "TowerModel", "f": {"baseId": "DartMonkey", "behaviors": {"$ref": 200}}},
            {"i": 2, "type": NOBODY, "f": {"effect": GUID}},
            {"i": 3, "type": "AttackModel", "f": {}}]
    boxes = {str(100 + n): {"items": [1] if k == "towers" else []} for n, k in enumerate(lists)} | {"200": {"items": [2, 3]}}
    named = Path(data, "decoded", "named")
    named.mkdir(parents=True)
    (named / "objects.jsonl").write_text("\n".join(map(json.dumps, objs)), encoding="utf-8")
    (named / "containers.json").write_text(json.dumps(boxes), encoding="utf-8")
    Path(data, "catalog_guids.json").write_text(json.dumps({GUID: "Zqx" + "Burst"}), encoding="utf-8")


with tempfile.TemporaryDirectory() as t:
    small_model(t)
    rows = audit.find(t)
    assert [r[:2] for r in rows] == [("not exported", "Zqx" + "Burst"), ("type", NOBODY)], rows
    assert rows[1][3] == ["tower DartMonkey"], rows
    assert audit.unreviewed(rows, {NOBODY: "why"}) == [rows[0]]
    os.makedirs(os.path.join(t, "effects", "Zqx" + "Burst"))
    assert [r[0] for r in audit.find(t)] == ["never named", "type"]

# The Monkey Knowledge tables count, packed as a fresh setup leaves them.
try:
    import zstandard
except ImportError:
    zstandard = None
if zstandard:
    with tempfile.TemporaryDirectory() as t:
        small_model(t)
        os.makedirs(os.path.join(t, "effects", "Zqx" + "Burst"))
        os.makedirs(os.path.join(t, "game"))
        Path(t, "game", "game_mk.json.zst").write_bytes(zstandard.ZstdCompressor().compress(json.dumps({"mk": "Zqx" + "Burst"}).encode()))
        assert [r[0] for r in audit.find(t)] == ["type"]

reviewed = json.loads(Path(audit.REVIEWED).read_text(encoding="utf-8"))
assert all(isinstance(v, str) and v.strip() for v in reviewed.values()), "every reviewed name says why it is left"

data = os.environ.get("RRBTD6_REC_DATA") or str(ROOT / "local_extracted")
try:
    rows = audit.find(data)
except (FileNotFoundError, ImportError) as e:
    print(f"SKIP: no decoded model ({e}); the small model passed")
    sys.exit(3)
new = audit.unreviewed(rows, reviewed)
assert not new, "never handled and not reviewed (tools/assets/audit_unhandled.py): " + "; ".join(f"{r[0]} {r[1]} <{r[3][0]}>" for r in new[:20])
print(f"ok: {len(rows)} known")

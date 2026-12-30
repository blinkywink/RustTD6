"""What each BTD6 mod package of a folder does in RustTD6: comes in whole, comes in but leaves something
out, or is refused, and then EVERY reason (the importer itself stops at the first stage that fails).

    python tools/assets/mod_survey.py <local_extracted> <folder or files...> --json out.json [--again]

Writes one entry per package after each one, and goes on where it stopped (--again: all of them anew).
`root` gets temporary folders: point it at a private copy, never at a shared one. No network."""
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import official_mods as om  # noqa: E402


def everything_refused(imp, pkg):
    """The reasons of every stage and rule, each on the model the ones before left (a rule that needs a node
    a refused one would have made says so too)."""
    why = []

    def say(e):
        why.append(str(e) if isinstance(e, om.Unsupported) else f"crash: {type(e).__name__}: {str(e)[:120]}")
    try:
        why += om.check(pkg)
    except Exception as e:  # noqa: BLE001
        say(e)
    model = imp.model()
    names, clones, no = imp.round_roots([pkg])
    why += no
    undo, made = [], {}
    model.family_ops, model.family_bases = {}, {}
    real = {n: getattr(om, n) for n in ("apply", "apply_rules", "apply_logic", "add_rule", "retype_rule")}
    remove, bundle_run = om.RuleEngine.remove_rule, om.RuleEngine.run_bundle

    def quiet(fn, empty=None):
        def run(*a, **kw):
            try:
                return fn(*a, **kw)
            except Exception as e:  # noqa: BLE001
                say(e)
                return empty
        return run

    def staged(fn):
        def run(*a, **kw):
            try:
                why.extend(fn(*a, **kw) or [])
            except Exception as e:  # noqa: BLE001
                say(e)
            return []
        return run

    def bundles(self, bundle, protected, undo_, where, off=()):
        n = len(bundle.get("rules") or [])
        for k in range(n):  # (one rule at a time: two that fold into one field are refused no differently)
            if k in off:
                continue
            try:
                bundle_run(self, bundle, protected, undo_, where, set(range(n)) - {k})
            except Exception as e:  # noqa: BLE001
                say(e)
    try:
        for n in names:
            imp.round_set_records(model, n)
        for rid, src in clones:
            imp.round_set_records(model, src)
            made[rid] = om.clone_round_set(model, rid, src)
        for n in ("add_rule", "retype_rule"):
            setattr(om, n, quiet(real[n]))
        for n in ("apply", "apply_rules", "apply_logic"):
            setattr(om, n, staged(real[n]))
        om.RuleEngine.remove_rule, om.RuleEngine.run_bundle = quiet(remove), bundles
        try:
            why += om.apply_packages([pkg], model, imp.fields, undo, imp.setters, imp.chains, imp.field_info,
                                     imp.stored, imp.getters, imp.flags, imp.enums) or []
        except Exception as e:  # noqa: BLE001
            say(e)
    finally:
        for n, f in real.items():
            setattr(om, n, f)
        om.RuleEngine.remove_rule, om.RuleEngine.run_bundle = remove, bundle_run
        om.restore(undo)
        for rid, ids in made.items():
            om.drop_round_clone(model, rid, ids)
        model.family_ops, model.family_bases, model.values_changed = {}, {}, False
    out = {}
    for w in why:
        out[w] = out.get(w, 0) + 1
    return out


def survey(imp, path):
    with open(path, "rb") as f:
        pkg = om.read_package(f.read())
    m = pkg.get("manifest") or {}
    r = {"name": m.get("name"), "types": m.get("contentTypes"), "size": os.path.getsize(path),
         "ops": sum(1 for _ in om.operations(pkg)),
         "rules": sum(len(b.get("rules") or []) for b in pkg.get("modifiers") or [] if isinstance(b, dict))}
    t0 = time.time()
    try:
        manifest, why = imp.convert(pkg)
    except Exception as e:  # noqa: BLE001
        manifest, why = None, [f"crash: {type(e).__name__}: {str(e)[:200]}"]
    if manifest is not None:
        lost = imp.last_lost
        r.update(result="partly" if lost else "fully", edits=len(manifest["content"]), lost=lost,
                 only_looks=bool(lost) and all(om.LOOKS.search(k.split(".")[1]) or k in om.LOOKS_ONLY for k in lost), note=om.lost_note(lost))
    else:
        r.update(result="refused", why=why)
        if r["ops"] < 1500:  # (rule by rule it is slow: 20 minutes for 5,600 operations)
            r["all_why"] = everything_refused(imp, pkg)
    r["seconds"] = round(time.time() - t0, 1)
    return r


def main():
    args = sys.argv[1:]
    again = "--again" in args
    args = [a for a in args if a != "--again"]
    k = args.index("--json")
    out = args[k + 1]
    del args[k:k + 2]
    files = []
    for a in args[1:]:
        files += [os.path.join(a, n) for n in sorted(os.listdir(a)) if n.endswith(".json") and n[0] != "_"] if os.path.isdir(a) else [a]
    done = {}
    if os.path.exists(out) and not again:
        with open(out, encoding="utf-8") as f:
            done = json.load(f)
    imp = om.Importer(args[0], os.path.join(args[0], "_survey_mods_unused"))
    for path in files:
        code = os.path.splitext(os.path.basename(path))[0]
        if code in done:
            continue
        try:
            done[code] = survey(imp, path)
        except Exception as e:  # noqa: BLE001
            done[code] = {"result": "unreadable", "why": [f"{type(e).__name__}: {str(e)[:200]}"]}
        with open(out + ".tmp", "w", encoding="utf-8") as f:
            json.dump(done, f, indent=1, ensure_ascii=False, default=str)
        os.replace(out + ".tmp", out)
        print(code, done[code]["result"], done[code].get("seconds"), flush=True)


if __name__ == "__main__":
    main()

"""The real number of an extraction step, from tools/extract_all.py on stdin:
  git show pubsync:tools/extract_all.py | python -I tools/rec/step_version.py bloon_models        (no name: all, as JSON)
Runs the file's own lines about STEP_VERSIONS and nothing else. (next_step.sh added them up by their text and missed the ones in
loops: bloon_models-22, 23 and 24 were given out while the step already stood at 26, so they changed nothing.)"""
import ast
import builtins
import json
import sys


def versions(source):
    # STEPS is a list of the step functions themselves: here only their names are needed.
    class Names(dict):
        def __missing__(self, name):
            if hasattr(builtins, name):
                raise KeyError(name)
            return type(name, (), {"__name__": name})
    space = Names()
    for node in ast.parse(source).body:
        names = {n.id for n in ast.walk(node) if isinstance(n, ast.Name)}
        if {"STEP_VERSIONS", "STEPS"} & names and not isinstance(node, (ast.FunctionDef, ast.ClassDef, ast.Try)):
            exec(compile(ast.Module([node], []), "extract_all.py", "exec"), space)
    return space["STEP_VERSIONS"]


if __name__ == "__main__":
    found = versions(sys.stdin.buffer.read().decode("utf-8"))
    print(found.get(sys.argv[1], "") if len(sys.argv) > 1 else json.dumps(found))

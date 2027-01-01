"""A pool's workers end when the program that started them is killed."""
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

ASSETS = Path(__file__).resolve().parents[1] / "assets"
PROGRAM = """
import os, sys, time
sys.path.insert(0, sys.argv[1])
from worker_pool import pool

def note(folder):
    open(os.path.join(folder, str(os.getpid())), "w").close()
    time.sleep(0.5)

if __name__ == "__main__":
    with pool(3) as p:
        list(p.map(note, [sys.argv[2]] * 6))
        print("ready", flush=True)
        time.sleep(600)
"""


def alive(pid):
    if os.name == "nt":
        out = subprocess.run(["tasklist", "/FI", f"PID eq {pid}", "/NH"], capture_output=True, text=True).stdout
        return "python" in out.lower()
    try:
        os.kill(pid, 0)
        return True
    except OSError:
        return False


class Pool(unittest.TestCase):
    def test_workers_end_when_their_program_is_killed(self):
        with tempfile.TemporaryDirectory() as folder:
            program = Path(folder, "program.py")
            program.write_text(PROGRAM, encoding="utf-8")
            notes = Path(folder, "notes")
            notes.mkdir()
            child = subprocess.Popen([sys.executable, str(program), str(ASSETS), str(notes)], stdout=subprocess.PIPE, text=True)
            try:
                self.assertEqual(child.stdout.readline().strip(), "ready")
            finally:
                child.kill()
                child.stdout.close()
                child.wait()
            workers = [int(p.name) for p in notes.iterdir()]
            self.assertTrue(workers)
            until = time.time() + 15
            while time.time() < until and any(map(alive, workers)):
                time.sleep(0.2)
            self.assertEqual([p for p in workers if alive(p)], [])


if __name__ == "__main__":
    unittest.main()

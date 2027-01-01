"""A process pool whose workers end with the program that started them.

Python's own wait for work for ever when that program is killed or crashes: each holds the other end of the pipe they
wait on, so it never closes. They kept memory and files until the next restart of the computer."""
from concurrent.futures import ProcessPoolExecutor
import multiprocessing
import os
import threading


def _watch(parent):
    parent.join()
    os._exit(1)


def _begin(initializer, initargs):
    parent = multiprocessing.parent_process()
    if parent is not None:
        threading.Thread(target=_watch, args=(parent,), daemon=True).start()
    if initializer is not None:
        initializer(*initargs)


def pool(workers, initializer=None, initargs=()):
    return ProcessPoolExecutor(workers, initializer=_begin, initargs=(initializer, initargs))

"""Command line. Plain ``python -m isosim`` opens the window."""
import argparse
import json
import sys
from pathlib import Path


def main(argv=None):
    p = argparse.ArgumentParser(prog="isosim", description="Foragers that learn to live on procedurally built islands.")
    sub = p.add_subparsers(dest="command")

    play = sub.add_parser("play", help="open the window (the default)")
    play.add_argument("--island", type=int, default=1, help="which island to start on")
    play.add_argument("--match", type=int, default=0, choices=range(4),
                      help="0 learned vs greedy, 1 learned vs planner, 2 everyone, 3 learned alone")
    play.add_argument("--model", help="weights file, as written by train")
    play.add_argument("--size", help="window size, such as 1280x800")

    train = sub.add_parser("train", help="train a network from scratch (needs the Rust engine)")
    train.add_argument("--out", default="forager.npz")
    train.add_argument("--steps", type=float, default=60e6, help="agent decisions to learn from")
    train.add_argument("--seed", type=int, default=0)
    train.add_argument("--threads", type=int, default=0, help="0 uses every core")

    ev = sub.add_parser("evaluate", help="score the policies on islands nobody trained on")
    ev.add_argument("--model")
    ev.add_argument("--worlds", type=int, default=512)
    ev.add_argument("--out", help="also write the numbers to this JSON file")

    bench = sub.add_parser("bench", help="measure the engines on this machine")
    bench.add_argument("--out", help="also write the numbers to this JSON file")

    a = p.parse_args(argv)
    result = None
    if a.command in (None, "play"):
        from .app.main import main as open_window
        options = {}
        if a.command:
            size = None
            if a.size:
                try:
                    size = tuple(int(v) for v in a.size.lower().split("x"))
                    assert len(size) == 2
                except (ValueError, AssertionError):
                    p.error("--size looks like 1280x800")
            options = dict(seed=a.island, matchup=a.match, model=a.model, size=size)
        try:
            open_window(**options)
        except (ValueError, OSError) as e:
            sys.exit(f"isosim: {e}")
        return
    if a.command in ("train", "evaluate"):
        from . import engine
        if engine.rust is None:
            sys.exit("This needs the Rust engine. With Rust installed (https://rustup.rs): pip install ./engine")
    if a.command == "train":
        from .train import train as run
        run(a.out, int(a.steps), a.seed, a.threads)
    elif a.command == "evaluate":
        from .evaluate import report
        result = report(a.model, a.worlds)
    elif a.command == "bench":
        from .bench import main as run
        result = run()
    if result and a.out:
        Path(a.out).write_text(json.dumps(result, indent=2) + "\n")

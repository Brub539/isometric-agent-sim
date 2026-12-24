"""Command line. Plain ``python -m isosim`` opens the page."""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FOUNDERS = ROOT / "web/data/founders.bin"


def main(argv=None):
    p = argparse.ArgumentParser(prog="isosim", description="Foragers whose brains evolve and learn on islands that differ in what is true.")
    sub = p.add_subparsers(dest="command")

    show = sub.add_parser("open", help="open the page in your browser (the default)")
    show.add_argument("--port", type=int, default=8000)
    show.add_argument("--no-browser", action="store_true", help="serve the page without opening it")

    ev = sub.add_parser("evolve", help="evolve brains on many islands at once")
    ev.add_argument("--out", default="founders.npy")
    ev.add_argument("--ticks", type=float, default=300_000)
    ev.add_argument("--living", action="store_true", help="the second stage: islands with births and deaths, where nobody is chosen")
    ev.add_argument("--islands", type=int, default=64)
    ev.add_argument("--chance", action="store_true", help="choose parents by chance alone: what still changes is drift")
    ev.add_argument("--stock", help="go on from the brains in this file")
    ev.add_argument("--seed", type=int, default=1)
    ev.add_argument("--keep", type=float, nargs="*", default=(), help="ticks at which to save a copy on the way")
    ev.add_argument("--off", type=int, default=0, help="parts of the brain to switch off, as bits (see nursery.py)")
    ev.add_argument("--rate", type=float, default=0.01, help="share of genes that change in a child")
    ev.add_argument("--size", type=float, default=0.1, help="how much they change")

    sch = sub.add_parser("school", help="train the first genome by gradient, through the brain that grows from it")
    sch.add_argument("--out", default="school.npy")
    sch.add_argument("--steps", type=float, default=6e7, help="forager-steps of experience")
    sch.add_argument("--seed", type=int, default=1)
    sch.add_argument("--stock", help="go on from the first genome in this file")
    sch.add_argument("--living", action="store_true", help="on islands with births, to learn growing up and raising children too")
    sch.add_argument("--islands", type=int, default=64)

    base = sub.add_parser("baseline", help="train one shared network with PPO, to compare with")
    base.add_argument("--out", default="ppo.npy")
    base.add_argument("--steps", type=float, default=3e8, help="forager-steps of experience")
    base.add_argument("--seed", type=int, default=1)
    base.add_argument("--notes", action="store_true", help="let it remember tastes, fears, places and others during a life")

    pack = sub.add_parser("pack", help="make these the first brains of the page; then run web/build.py")
    pack.add_argument("stock")

    rec = sub.add_parser("record", help="let one island live with births and deaths, and write down everything")
    rec.add_argument("--out", default="island.iso")
    rec.add_argument("--stock", help="founders, as written by evolve")
    rec.add_argument("--ticks", type=float, default=12_000)
    rec.add_argument("--size", type=int, default=96)
    rec.add_argument("--shape", default="island")
    rec.add_argument("--seed", type=int, default=1)
    rec.add_argument("--every", type=int, default=25, help="ticks between two notes of where everyone is; more makes a smaller file")
    rec.add_argument("--follow", type=int, nargs=3, metavar=("FORAGER", "FROM", "UNTIL"), help="write down everything in one head between two ticks; find its number in an earlier record of the same island")

    ex = sub.add_parser("experiments", help="switch each part off and on, and measure")
    ex.add_argument("--stock", required=True)
    ex.add_argument("--out", default=str(ROOT / "web/data/experiments.json"))
    ex.add_argument("--drift", help="brains bred for as long as --bred, from the same start, with parents chosen by chance")
    ex.add_argument("--bred", help="brains bred for as long as --drift, with parents chosen by success")
    ex.add_argument("--start", help="the brains that both of those began with")
    ex.add_argument("--baseline", help="weights written by baseline, to compare with")
    ex.add_argument("--baseline-notes", help="the same, trained with --notes")
    ex.add_argument("--twin", help="brains that evolved without learning, for as long as --twin-of")
    ex.add_argument("--twin-of", help="brains that evolved with learning, for as long as --twin")
    ex.add_argument("--curve", nargs="*", default=(), metavar="NAME=FILE[,FILE]", help="learning curves to show, as JSON files written while training")
    ex.add_argument("--living", help="a recorded run to compare with published biology")
    ex.add_argument("--stages", nargs="*", default=(), metavar="NAME=FILE", help="the brains each stage of training left behind, in order")

    bio = sub.add_parser("biology", help="compare a recorded run with published biology")
    bio.add_argument("file")

    bench = sub.add_parser("bench", help="measure the engines on this machine")
    bench.add_argument("--out", help="also write the numbers to this JSON file")

    a = p.parse_args(argv)
    if a.command in (None, "open"):
        from .page import serve
        return serve(getattr(a, "port", 8000), not getattr(a, "no_browser", False))
    from .simulation import rust
    if rust is None:
        sys.exit("This needs the Rust engine. With Rust installed (https://rustup.rs): pip install ./engine")
    if a.command == "evolve":
        from .nursery import FIXED, WHOLE, evolve, island, read_stock
        evolve(a.out, int(a.ticks), a.seed, a.islands, read_stock(a.stock), [int(k) for k in a.keep], (island(48) if a.living else FIXED).but(**({"selection": "chance"} if a.chance else {})), brain=WHOLE & ~a.off, rate=a.rate, size=a.size)
    elif a.command == "school":
        from .nursery import FIXED, island, read_stock, school
        school(a.out, a.steps, a.seed, a.islands, stock=read_stock(a.stock), settings=island(48) if a.living else FIXED)
    elif a.command == "baseline":
        from .baseline import train
        train(a.out, a.steps, a.seed, notes=a.notes)
    elif a.command == "pack":
        from .nursery import read_stock, write_founders
        write_founders(read_stock(a.stock), FOUNDERS)
    elif a.command == "record":
        from .nursery import live, read_stock
        whom = (*a.follow, 100) if a.follow else (-1, 0, 0, 0)
        live(a.out, read_stock(a.stock or FOUNDERS), int(a.ticks), a.seed, a.size, a.shape, (a.every, 5 * a.every, 25), whom)
    elif a.command == "experiments":
        from .experiments import run
        run(a.stock, a.out, [s.split("=", 1) for s in a.stages], (a.baseline, a.baseline_notes), (a.twin_of, a.twin) if a.twin and a.twin_of else None,
            (a.start, a.bred, a.drift) if a.start and a.bred and a.drift else None,
            [(name, files.split(",")) for name, files in (c.split("=", 1) for c in a.curve)], a.living)
    elif a.command == "biology":
        from .biology import show
        show(a.file)
    elif a.command == "bench":
        from .bench import main as run
        found = run()
        if a.out:
            Path(a.out).write_text(json.dumps(found, indent=2) + "\n")

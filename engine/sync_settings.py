"""Writes src/constants.rs from isosim/settings.py, so that every number has one home.

Run it after changing a number there:  python engine/sync_settings.py
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
from isosim import settings as S  # noqa: E402

BYTES = {*S.TERRAIN_NAMES, "SEA", "FRESH", "SAND", "GRASS", "FOREST", "MARSH", "ROCK", "SNOW", "REST", "EAT", "DRINK_UP", "TAKE", "DROP",
         "GIVE", "HIT", "CRACK", "SOAK", "COOK", "LIGHT", "PLANT", "BUILD", "CALL", "LIVING", "STARVED", "OLD", "THIRST",
         "EXPOSURE", "KILLED", "ILLNESS", "BURNED", "POISONED", "FOUGHT", "STALKER", "CHASER", "GRAZER", "BOAR", "STAPLE",
         "SWEET", "ROOT", "JUICY", "FILLER", "POISON", "SLY", "HEALER", "MEAT", "HERD", "STEP_TO_ACTION"}
SIZES = {"MIN_SIZE", "SPREAD_REACH", "LOOKS", "HACNS1", "BIPEDALISM", "DIET", "BOND", "SIZE", "COAT", "RESISTANCE", "FACE",
         "BODY_GENES", "N_GENES", "N_CALLS", "TOURNAMENT", "MOBBING", "PLACES", "PLACE", "SELF", "SENSES", "N_ACTIONS", "DID"}
SWITCHES = {n for n, v in vars(S).items() if n.isupper() and isinstance(v, int) and v and v & (v - 1) == 0
            and n.lower().rstrip("s") in {p.rstrip("s") for p in (*S.PARTS, "thirsty", "treatments", "buildings")}}


def kind(name, value):
    if isinstance(value, float):
        return "f64"
    if name in BYTES:
        return "u8"
    if name in SIZES or name[:2] in ("P_", "S_"):
        return "usize"
    return "i32"


def line(name, value):
    if name in SWITCHES:
        return f"pub const {name}: u32 = 1 << {value.bit_length() - 1};"
    if not isinstance(value, tuple):
        return f"pub const {name}: {kind(name, value)} = {value!r};"
    if isinstance(value[0], str):
        return None
    if isinstance(value[0], tuple):
        rows = ",\n    ".join(str(list(row)) for row in value)
        return f"pub const {name}: [[f64; {len(value[0])}]; {len(value)}] = [\n    {rows},\n];"
    return f"pub const {name}: [{kind(name, value[0])}; {len(value)}] = {list(value)};"


lines = [line(n, v) for n, v in vars(S).items() if n.isupper() and isinstance(v, (int, float, tuple))]
head = "//! Written by engine/sync_settings.py from isosim/settings.py, which explains every number.\n#![allow(dead_code)]\n\n"
(ROOT / "engine/src/constants.rs").write_text(head + "\n".join(x for x in lines if x) + "\n")

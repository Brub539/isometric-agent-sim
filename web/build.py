"""Packs the page into one file that needs nothing else: python web/build.py [output]

Inlines the style, the scripts, the compiled engine, the brain at points of its training and the results. Modules are joined
in the order they depend on each other, so names must be unique across them; the build stops if they are not.
"""
import base64
import gzip
import json
import re
import subprocess
import sys
from pathlib import Path

from results import played

WEB = Path(__file__).resolve().parent
WASM = WEB.parent / "target/wasm32-unknown-unknown/release/isosim_engine.wasm"
LINE = re.compile(r'^import (?:\* as (\w+)|\{([^}]*)\}) from "\./(\w+)\.js";$', re.M)


def order(name, done):
    """This module's dependencies, then the module."""
    for *_, needed in LINE.findall((WEB / "src" / f"{name}.js").read_text()):
        if needed not in done:
            order(needed, done)
    if name not in done:
        done.append(name)
    return done


def bundle():
    """Every module as a function that returns what it exports, so that private names never collide."""
    out = []
    for name in order("main", []):
        text = (WEB / "src" / f"{name}.js").read_text()
        exports = re.findall(r"^export (?:async )?(?:const|function|class) (\w+)", text, re.M)
        for group in re.findall(r"^export const (?!\w+ = [^;]*\()([^;]*);", text, re.M):
            exports += re.findall(r"(?:^|, )(\w+) = [\d\[]", group)
        exports += [n.strip() for group in re.findall(r"^export const \[([^\]]*)\]", text, re.M) for n in group.split(",")]
        text = LINE.sub(lambda m: f"const {m[1] or '{' + m[2].replace(' as ', ': ') + '}'} = {m[3]}_;", text)
        text = re.sub(r"^export ", "", text, flags=re.M)
        found = ", ".join(dict.fromkeys(exports))
        out.append(f"const {name}_ = (() => {{\n{text}\nreturn {{ {found} }};\n}})();")
    return "\n".join(out)


def pack(data):
    return base64.b64encode(gzip.compress(data, 9)).decode()


def main(target):
    subprocess.run(["cargo", "build", "--release", "--lib", "--target", "wasm32-unknown-unknown"], cwd=WEB.parent, check=True)
    files = {"engine.wasm": WASM.read_bytes()}
    grown = WEB / "data/grown.bin"  # the village that the page opens on: it fits this engine alone, so it is made anew
    if "--bare" in sys.argv:
        print("Without a grown village: the page opens on day 1.")
    else:
        subprocess.run(["node", WEB / "keep.mjs", WASM, grown], check=True)
        files["data/grown.bin"] = grown.read_bytes()
    for name in ["data/school.bin", "data/results.json", "data/learned.json", "data/advances.json"]:
        files[name] = (WEB / name).read_bytes()
    if json.loads(files["data/results.json"])["about"]["brain"] != played():
        print("Careful: the results are of another brain than the one that the page plays, and the page will say so.")
    page = (WEB / "index.html").read_text()
    page = page.replace('<link rel="stylesheet" href="style.css" />', f"<style>\n{(WEB / 'style.css').read_text()}</style>")
    packed = "globalThis.PACKED = " + json.dumps({name: pack(data) for name, data in files.items()}) + ";"
    script = bundle().replace("</script", "<\\/script")
    page = page.replace('<script type="module" src="src/main.js"></script>', f"<script>{packed}</script>\n<script type=\"module\">\n{script}\n</script>")
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(page)
    print(f"{target}: {len(page) / 1e6:.1f} MB")


if __name__ == "__main__":
    main(Path(sys.argv[1]) if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else WEB.parent / "docs/index.html")

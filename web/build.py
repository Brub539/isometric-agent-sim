"""Packs the page into one file that needs nothing else: python web/build.py [output]

Inlines the style, the scripts, the compiled engine, the evolved founders and the recorded runs. Modules are joined
in the order they depend on each other, so names must be unique across them; the build stops if they are not.
"""
import base64
import gzip
import json
import re
import subprocess
import sys
from pathlib import Path

WEB = Path(__file__).resolve().parent
ENGINE = WEB.parent / "engine"
WASM = ENGINE / "target/wasm32-unknown-unknown/release/isosim_engine.wasm"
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
    subprocess.run(["cargo", "build", "--release", "--target", "wasm32-unknown-unknown", "--no-default-features"], cwd=ENGINE, check=True)
    data = WEB / "data"
    files = {"engine.wasm": WASM.read_bytes()}
    for name in ["founders.bin", "experiments.json", "runs.json", *(run["file"] for run in json.loads((data / "runs.json").read_text()))]:
        files[name] = (data / name).read_bytes()
    page = (WEB / "index.html").read_text()
    page = page.replace('<link rel="stylesheet" href="style.css">', f"<style>\n{(WEB / 'style.css').read_text()}</style>")
    packed = "globalThis.PACKED = " + json.dumps({name: pack(data) for name, data in files.items()}) + ";"
    script = bundle().replace("</script", "<\\/script")
    page = page.replace('<script type="module" src="src/main.js"></script>', f"<script>{packed}</script>\n<script type=\"module\">\n{script}\n</script>")
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(page)
    print(f"{target}: {len(page) / 1e6:.1f} MB")


if __name__ == "__main__":
    main(Path(sys.argv[1]) if len(sys.argv) > 1 else WEB.parent / "docs/index.html")

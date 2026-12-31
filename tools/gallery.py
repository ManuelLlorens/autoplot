"""Regenerates the images of paquete/README.md from its own examples.

Every ```typ block is compiled; the image linked right after it (docs/name.png) is its result.
Run from the repository root:  python tools/gallery.py
"""
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

root = pathlib.Path(__file__).resolve().parent.parent
package = root / "paquete"
version = tomllib.loads((package / "typst.toml").read_text(encoding="utf-8"))["package"]["version"]
readme = (package / "README.md").read_text(encoding="utf-8")
examples = re.findall(r"```typ\n(.*?)```\s*!\[[^\]]*\]\(docs/([\w-]+)\.png\)", readme, re.S)
blocks = readme.count("```typ\n")
if len(examples) != blocks:
    sys.exit(f"{blocks} examples but {len(examples)} with an image")
wrong = set(re.findall(r"autoplot:(\d+\.\d+\.\d+)", readme)) - {version}
if wrong:
    sys.exit(f"the README imports {wrong}, typst.toml says {version}")

shutil.rmtree(package / "docs", ignore_errors=True)
(package / "docs").mkdir()
with tempfile.TemporaryDirectory() as tmp:
    local = pathlib.Path(tmp) / "preview" / "autoplot" / version
    shutil.copytree(package, local, ignore=shutil.ignore_patterns("docs"))
    for code, name in examples:
        source = pathlib.Path(tmp) / "example.typ"
        source.write_text('#set page(width: 13cm, height: auto, margin: 4mm, fill: white)\n' + code, encoding="utf-8")
        result = subprocess.run(["typst", "compile", "--package-path", tmp, str(source),
                                 str(package / "docs" / f"{name}.png"), "--ppi", "110"], capture_output=True, text=True)
        if result.returncode:
            sys.exit(f"{name}: {result.stderr}")
print(f"{len(examples)} images")

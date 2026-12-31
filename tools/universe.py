"""Prepares (and, with --enviar, submits) the Typst Universe pull request. See MANTENIMIENTO.md.

Copies paquete/ into a sparse clone of your fork of typst/packages (../typst-packages), runs
typst-package-check and, if asked, commits, pushes the branch and opens the pull request.
"""
import pathlib
import shutil
import subprocess
import sys
import tomllib

root = pathlib.Path(__file__).resolve().parent.parent
clone = root.parent / "typst-packages"
package = root / "paquete"
info = tomllib.loads((package / "typst.toml").read_text(encoding="utf-8"))["package"]
name, version = info["name"], info["version"]
folder = f"packages/preview/{name}/{version}"
branch = f"{name}-{version}"
title = f"{name}:{version}"


def run(*command, cwd=clone, capture=False):
    result = subprocess.run(command, cwd=cwd, text=True, encoding="utf-8", capture_output=capture)
    if result.returncode:
        sys.exit((result.stderr or "") + f"\nFailed: {' '.join(command)}")
    return result.stdout.strip() if capture else ""


user = run("gh", "api", "user", "--jq", ".login", cwd=root, capture=True)
if not clone.exists():
    run("gh", "repo", "fork", "typst/packages", "--clone=false", cwd=root)
    run("git", "clone", "--filter=blob:none", "--no-checkout", "--depth=1",
        f"https://github.com/{user}/packages.git", str(clone), cwd=root)
    run("git", "sparse-checkout", "set", f"packages/preview/{name}")
    run("git", "remote", "add", "upstream", "https://github.com/typst/packages.git")
# Same author as in this repository (the public noreply address)
for key in ("user.name", "user.email"):
    run("git", "config", key, run("git", "config", key, cwd=root, capture=True))

run("git", "fetch", "--depth=1", "upstream", "main")
remote = run("git", "ls-remote", "--heads", "origin", branch, capture=True)
if remote:
    run("git", "fetch", "--depth=1", "origin", branch)
run("git", "checkout", "-B", branch, "FETCH_HEAD")

target = clone / folder
shutil.rmtree(target, ignore_errors=True)
shutil.copytree(package, target)
run("typst-package-check", "check", f"@preview/{name}:{version}", "--package-path", "packages")

if "--enviar" not in sys.argv:
    print(f"Checked. Copy in {target}. Run again with --enviar to submit.")
    sys.exit()

run("git", "add", folder)
if run("git", "status", "--porcelain", capture=True):
    run("git", "commit", "-q", "-m", title)
run("git", "push", "origin", branch)

if run("gh", "pr", "list", "--repo", "typst/packages", "--head", branch, "--author", user,
       "--json", "url", "--jq", ".[].url", capture=True):
    print("The pull request already existed: updated.")
    sys.exit()

new = len(list(target.parent.iterdir())) == 1
body = f"""Description: {name} draws the graph and writes the complete study (domain, symmetry, intercepts, asymptotes,
monotonicity, extrema, concavity, inflection points) of functions of x, without asking for ranges, domains or
samples. The maths runs in a small WebAssembly plugin written in Rust
(source: https://github.com/{user}/{name}); drawing uses the native `curve`. Texts follow `text.lang`
(nine languages). It is meant for teachers and students.
"""
if new:
    body += """
I have read and followed the submission guidelines and, in particular, I
- [x] selected a name that isn't the most obvious or canonical name for what the package does
  - Explanation: `autoplot` is a neologism from "automatic" and "plot": what sets it apart from plotting
    libraries is that nothing has to be configured. It is not a generic plotting name such as `plot` or `graph`.
- [x] added a `typst.toml` file with all required keys
- [x] added a `README.md` with documentation for my package
- [x] have chosen a license and added a `LICENSE` file
- [x] tested my package locally on my system and it worked
- [x] `exclude`d PDFs or README images, if any, but not the LICENSE
"""
else:
    body += "\nUpdate. Changes: see the README and the commit history of the source repository.\n"
message = root / "tools" / ".pr.md"
extra = root / "tools" / "pr-extra.md"
message.write_text(body + (extra.read_text(encoding="utf-8") if extra.exists() else ""), encoding="utf-8")
run("gh", "pr", "create", "--repo", "typst/packages", "--head", f"{user}:{branch}", "--base", "main",
    "--title", title, "--body-file", str(message))
message.unlink()

"""Build and test the standalone Windows game with both maps."""
from __future__ import annotations

import json
import os
from pathlib import Path
import subprocess
from zipfile import ZipFile, ZIP_DEFLATED

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "out" / "lobby"
TARGET = ROOT / "target" / "share"
ZIP = OUT / "Harmony-Arena-Multiplayer-Windows.zip"
PLATFORM = "x86_64-pc-windows-msvc"
EXE = TARGET / PLATFORM / "release" / "field.exe"


def cargo_environment():
    env = os.environ.copy()
    home = Path.home()
    cargo = Path(env.get("CARGO_HOME", home / ".cargo"))
    rustup = Path(env.get("RUSTUP_HOME", home / ".rustup"))
    env["CARGO_TARGET_DIR"] = str(TARGET)
    # Apply static runtime flags to the Windows executable, leaving the
    # compiler's host tools and proc macros on their normal runtime.
    env["CARGO_BUILD_TARGET"] = PLATFORM
    paths = [(home, "home"), (ROOT, "arena"), (cargo, "cargo"), (rustup, "rustup")]
    flags = [f"--remap-path-prefix={src}={dest}" for src, dest in paths]
    flags.append("-Clink-arg=/PDBALTPATH:%_PDB%")
    flags.append("-Ctarget-feature=+crt-static")
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    return env


def utf8(text):
    return text.replace("\r\n", "\n").replace("\n", "\r\n").encode("utf-8-sig")


def crate_notices(env, platform=PLATFORM):
    def cargo(*args):
        return subprocess.check_output(["cargo", *args], cwd=ROOT, env=env).decode("utf8")

    meta = json.loads(cargo("metadata", "--locked", "--offline", "--format-version", "1",
                            "--filter-platform", platform))
    tree = cargo("tree", "--locked", "--offline", "--target", platform, "-e", "normal",
                 "--format", "{p}", "--prefix", "none")
    used = {tuple(line.split()[:2]) for line in tree.splitlines()}
    crates = {p["name"] + "-" + p["version"]: p for p in meta["packages"]
              if (p["name"], "v" + p["version"]) in used}
    assert len(used) == len(crates), "dependency list incomplete"
    files = {}
    references = {}
    parts = [
        "AFOR — Ancient Fighters of The Realm / Third-party notices",
        "Susuki is included under its own MIT license in Susuki-LICENSE.txt.",
        f"The entries below correspond to the locked {platform} dependency set.",
        "For unmodified MPL components the corresponding versioned source archive is linked in each entry.",
        "The full Mozilla Public License text is from https://spdx.org/licenses/MPL-2.0.html.",
    ]
    for key, pkg in sorted(crates.items()):
        if pkg["id"] in meta["workspace_members"] or pkg["name"] == "susuki":
            continue
        base = Path(pkg["manifest_path"]).parent
        name, version = pkg["name"], pkg["version"]
        items = [file for file in sorted(base.iterdir())
                 if file.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT"))]
        docs = [file for item in items
                for file in ([item] if item.is_file() else item.rglob("*")) if file.is_file()]
        for file in docs:
            body = file.read_text(encoding="utf-8-sig", errors="replace").strip()
            if body:
                files.setdefault(key, []).append(body)
                if body.startswith("Apache License") and "Version 2.0" in body:
                    references["Apache-2.0"] = body
                if body.startswith("Boost Software License - Version 1.0"):
                    references["BSL-1.0"] = body
    references["MPL-2.0"] = (HERE / "MPL-2.0.txt").read_text(encoding="utf8").strip()
    references["Unlicense"] = "The Unlicense (public domain dedication) — https://unlicense.org/"
    texts = {}
    for key, pkg in sorted(crates.items()):
        if pkg["id"] in meta["workspace_members"] or pkg["name"] == "susuki":
            continue
        name, version = pkg["name"], pkg["version"]
        terms = pkg["license"]
        current = list(files.get(key, []))
        if not current:
            choice = next((t for t in ("Apache-2.0", "BSL-1.0", "MPL-2.0", "Unlicense") if t in terms), None)
            if choice is None:
                raise RuntimeError(f"No notice available for {name} {version}")
            current.append(references[choice])
        ids = [texts.setdefault(body, len(texts) + 1) for body in current]
        parts += ["", f"{name} {version}  /  {terms}",
                  f"https://crates.io/api/v1/crates/{name}/{version}/download"]
        if pkg.get("authors"):
            parts.append(", ".join(pkg["authors"]))
        parts.append("Text " + ", ".join(str(i) for i in ids))
    for body, idx in texts.items():
        parts += ["", "=" * 76, f"Text {idx}", "", body]
    print(f"{len(crates)-2} dependencies, {len(texts)} distinct notice texts")
    return utf8("\n".join(parts) + "\n")


def main():
    env = cargo_environment()
    for args in (["build", "--release", "--locked", "--bin", "field"],
                 ["test", "--release", "--locked", "--no-fail-fast"]):
        subprocess.run(["cargo", *args], cwd=ROOT, env=env, check=True)
    OUT.mkdir(parents=True, exist_ok=True)
    binary = EXE.read_bytes()
    assert binary[:2] == b"MZ"
    assert str(Path.home()).encode() not in binary, "build directory was not remapped"
    assert b"vcruntime140.dll\0" not in binary.lower(), "external MSVC runtime required"
    files = {"Harmony-Arena.exe": binary,
             "BASLA.txt": utf8((HERE / "BASLA.txt").read_text(encoding="utf8")),
             "Susuki-LICENSE.txt": (ROOT / "vendor/susuki/LICENSE").read_bytes(),
             "Third-Party-Notices.txt": crate_notices(env)}
    pending = ZIP.with_suffix(".part")
    with ZipFile(pending, "w", ZIP_DEFLATED, compresslevel=6) as z:
        for name, data in files.items():
            z.writestr(name, data)
    with ZipFile(pending) as z:
        assert set(z.namelist()) == set(files)
        assert z.testzip() is None
        for name, data in files.items():
            assert z.read(name) == data
    pending.replace(ZIP)
    print(f"{ZIP.name}  {ZIP.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()

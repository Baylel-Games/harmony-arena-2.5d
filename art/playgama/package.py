"""Create and verify the desktop Playgama ZIP locally, without uploading it."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[2]
build = ROOT / "out" / "playgama"
manifest = json.loads((build / "pkg/parts.json").read_text())
target = build.parent / f"AFOR-Playgama-v{manifest['version']}.zip"
files = {
    "index.html", "favicon.svg", "notices.txt", "playgama-license.txt",
    "playgama-bridge.js", "playgama-bridge-config.json", "platform.js",
    "rooms.js", "pkg/field.js", "pkg/parts.json",
}
files.update("pkg/" + name for name in manifest["parts"])
found = {p.relative_to(build).as_posix() for p in build.rglob("*") if p.is_file()}
if found != files:
    raise ValueError(f"Check missing or unexpected files: {found ^ files}")
if sum((build / name).stat().st_size for name in files) > 300_000_000:
    raise ValueError("Exceeded the Playgama uncompressed file limit")
with ZipFile(target, "w", compression=ZIP_DEFLATED, compresslevel=6) as archive:
    for name in sorted(files):
        archive.write(build / name, name)
with ZipFile(target) as archive:
    if archive.testzip() is not None or set(archive.namelist()) != files:
        raise ValueError("ZIP file integrity check failed")
    if b'./playgama-bridge.js' not in archive.read("index.html"):
        raise ValueError("Missing Bridge loader")
    if not json.loads(archive.read("playgama-bridge-config.json"))["saas"]["publicToken"]:
        raise ValueError("Missing public room configuration")
    if b"aforPG.open(" not in archive.read("pkg/field.js"):
        raise ValueError("Wrong multiplayer transport")
    size = 0
    for part in manifest["parts"]:
        payload = archive.read("pkg/" + part)
        if sha256(payload).hexdigest()[:16] != part.split(".")[2]:
            raise ValueError("Invalid wasm chunk " + part)
        size += len(payload)
    if size != manifest["size"]:
        raise ValueError("Incomplete wasm module")
print(f"Verified {target.name} ({target.stat().st_size / 2**20:.1f} MiB, {len(files)} files)")

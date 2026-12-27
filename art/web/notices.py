"""Include the dependency licenses for the WebAssembly release."""
import os
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "art/windows"))
from package import crate_notices

platform = "playgama" if "--playgama" in sys.argv else "web"
output = ROOT / "out" / platform / "notices.txt"
license_text = (ROOT / "vendor/susuki/LICENSE").read_text(encoding="utf-8")
notices = crate_notices(os.environ.copy(), "wasm32-unknown-unknown").decode("utf-8-sig")
notices = notices.replace("in Susuki-LICENSE.txt.", "at the end of this file.")
output.write_text(notices + "\nSusuki\n\n" + license_text, encoding="utf-8", newline="")

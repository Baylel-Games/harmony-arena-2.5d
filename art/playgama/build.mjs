import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
export function install(out) {
  const sdk = path.join(here, "node_modules/@playgama/bridge");
  fs.copyFileSync(path.join(sdk, "dist/playgama-bridge.js"), path.join(out, "playgama-bridge.js"));
  fs.copyFileSync(path.join(sdk, "LICENSE"), path.join(out, "playgama-license.txt"));
  for (const file of ["playgama-bridge-config.json", "platform.js", "rooms.js"]) {
    fs.copyFileSync(path.join(here, file), path.join(out, file));
  }
  const index = path.join(out, "index.html");
  let html = fs.readFileSync(index, "utf8");
  for (const [marker, code] of [
    ["<!-- platform-sdk -->", '<script src="./playgama-bridge.js"></script>'],
    ["// platform-init", `import { initialize } from "./platform.js";
  let platform;
  try {
    platform = await initialize(window.bridge, canvas);
  } catch (e) {
    fail("Playgama could not start. Check your connection and try again.");
    throw e;
  }`],
    ["// platform-progress", "platform.progress(at / total);"],
    ["// platform-ready", "await platform.ready;"],
  ]) {
    if (!html.includes(marker)) throw new Error("Missing loader marker " + marker);
    html = html.replace(marker, code);
  }
  fs.writeFileSync(index, html);
}

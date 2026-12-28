// Builds the browser game into out/web: index.html, favicon.svg and pkg/.
//   node art/web/build.mjs    then    node art/web/serve.mjs
// One-time setup: rustup target add wasm32-unknown-unknown, cargo install wasm-bindgen-cli with the
// wasm-bindgen version in Cargo.lock, and clang on PATH (the ring crate compiles C for the browser).
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import { createHash } from "node:crypto";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.join(here, "..", "..");
const out = path.join(root, "out", "web");
const pkg = path.join(out, "pkg");
// Static hosts cap the size of one file. Cloudflare's limit is 25 MiB.
const PART = 20 * 1024 * 1024;

const env = { ...process.env };
const llvm = "C:\\Program Files\\LLVM\\bin";
if (process.platform === "win32" && fs.existsSync(llvm)) {
  // Windows treats Path and PATH as the same key. A spread copy does not.
  const key = Object.keys(env).find(k => k.toLowerCase() === "path") || "Path";
  env[key] = llvm + path.delimiter + (env[key] || "");
}
env.CARGO_BUILD_JOBS ||= "1";
// Strip machine-specific paths from panic locations in the published binary.
const flags = env.CARGO_ENCODED_RUSTFLAGS?.split("\x1f") || env.RUSTFLAGS?.split(/\s+/).filter(Boolean) || [];
flags.push("--remap-path-prefix=" + os.homedir() + "=home", "--remap-path-prefix=" + root + "=arena");
env.CARGO_ENCODED_RUSTFLAGS = flags.join("\x1f");
const run = (cmd, args) => execFileSync(cmd, args, { cwd: root, stdio: "inherit", env });

const build = execFileSync("cargo", [
  "build", "--release", "--locked", "--target", "wasm32-unknown-unknown",
  "--bin", "field", "--message-format=json-render-diagnostics",
], { cwd: root, env, stdio: ["ignore", "pipe", "inherit"], encoding: "utf8", maxBuffer: 8 * 1024 * 1024 });
const artifact = build.trim().split("\n").map(line => JSON.parse(line))
  .find(item => item.reason === "build-script-executed" && item.out_dir &&
    fs.existsSync(path.join(item.out_dir, "field.pack")));
if (!artifact) throw new Error("Missing browser asset pack");
fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(pkg, { recursive: true });
const target = process.env.CARGO_TARGET_DIR || path.join(root, "target");
run("wasm-bindgen", ["--target", "web", "--no-typescript", "--out-dir", pkg, path.join(target, "wasm32-unknown-unknown", "release", "field.wasm")]);

const wasm = path.join(pkg, "field_bg.wasm");
const bytes = fs.readFileSync(wasm);
if (bytes.includes(Buffer.from(os.homedir() + path.sep))) throw new Error("Unmapped home directory in build");
fs.rmSync(wasm);
function split(bytes, kind) {
  const names = [];
  for (let at = 0; at < bytes.length; at += PART) {
    const chunk = bytes.subarray(at, at + PART);
    const hash = createHash("sha256").update(chunk).digest("hex").slice(0, 16);
    const name = `${kind}.${names.length}.${hash}.bin`;
    fs.writeFileSync(path.join(pkg, name), chunk);
    names.push(name);
  }
  return names;
}
const parts = split(bytes, "field");
const pack = fs.readFileSync(path.join(artifact.out_dir, "field.pack"));
const art = { size: pack.length, parts: split(pack, "art") };
// wasm-bindgen reuses inline0.js when exports change. A returning player
// must fetch the snippets that match the entry module, even on a same-version release.
const loader = path.join(pkg, "field.js");
fs.writeFileSync(loader, fs.readFileSync(loader, "utf8").replace(
  /(from ['"]\.\/snippets\/[^'"]+\.js)(['"])/g, "$1?v=" + parts[0] + "$2",
));
const version = /^version = "(.+)"$/m.exec(fs.readFileSync(path.join(root, "Cargo.toml"), "utf8"))[1];
fs.writeFileSync(path.join(pkg, "parts.json"), JSON.stringify({ version, size: bytes.length, parts, art }));
for (const file of ["index.html", "favicon.svg"]) {
  fs.copyFileSync(path.join(here, file), path.join(out, file));
}
fs.cpSync(path.join(here, "menu"), path.join(out, "menu"), { recursive: true });
fs.copyFileSync(path.join(root, "services/matchmaking/client/baylel-id.js"), path.join(out, "menu/baylel-id.js"));
for (const hero of ["saya", "varek", "ghoul", "boran", "liora"]) {
  fs.copyFileSync(path.join(here, "..", hero + "_ui.png"), path.join(out, "menu", hero + ".png"));
}
console.log(`built out/web: ${((bytes.length + art.size) / 1048576).toFixed(1)} MiB in ${parts.length + art.parts.length} parts`);

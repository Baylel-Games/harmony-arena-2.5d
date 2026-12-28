// Builds the browser game into out/web: index.html, favicon.svg and pkg/.
//   node art/web/build.mjs    then    node art/web/serve.mjs
// One-time setup: rustup target add wasm32-unknown-unknown, cargo install wasm-bindgen-cli with the
// wasm-bindgen version in Cargo.lock, and clang on PATH (the ring crate compiles C for the browser).
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import { createHash } from "node:crypto";
import { gzipSync } from "node:zlib";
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
const target = path.resolve(root, env.CARGO_TARGET_DIR || "target");
const prepared = path.join(target, "afor-prepared");
const run = (cmd, args) => execFileSync(cmd, args, { cwd: root, stdio: "inherit", env });
// Compile only the host asset tool here. The standalone game embeds the full
// source pack and is not needed for web releases.
run("cargo", ["run", "--release", "--locked", "--bin", "bake-atlas", "--", prepared]);
// Strip machine-specific paths from panic locations in the published binary.
const flags = env.CARGO_ENCODED_RUSTFLAGS?.split("\x1f") || env.RUSTFLAGS?.split(/\s+/).filter(Boolean) || [];
flags.push("--remap-path-prefix=" + os.homedir() + "=home", "--remap-path-prefix=" + root + "=arena");
env.CARGO_ENCODED_RUSTFLAGS = flags.join("\x1f");
run("cargo", ["build", "--release", "--locked", "--target", "wasm32-unknown-unknown", "--bin", "field"]);
fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(pkg, { recursive: true });
run("wasm-bindgen", ["--target", "web", "--no-typescript", "--out-dir", pkg, path.join(target, "wasm32-unknown-unknown", "release", "field.wasm")]);

const wasm = path.join(pkg, "field_bg.wasm");
const bytes = fs.readFileSync(wasm);
if (bytes.includes(Buffer.from(os.homedir() + path.sep))) throw new Error("Unmapped home directory in build");
fs.rmSync(wasm);
function writePart(chunk, kind, i) {
  if (chunk.length > PART) throw new Error("Browser part exceeds host budget");
  const hash = createHash("sha256").update(chunk).digest("hex").slice(0, 16);
  const name = `${kind}.${i}.${hash}.bin`;
  fs.writeFileSync(path.join(pkg, name), chunk);
  return name;
}
function split(bytes, kind) {
  const names = [];
  for (let at = 0; at < bytes.length; at += PART) {
    const chunk = bytes.subarray(at, at + PART);
    names.push(writePart(chunk, kind, names.length));
  }
  return names;
}
const parts = split(bytes, "field");
// Each gzip stream stands alone. The client can unpack a chunk while it
// downloads the next one, without keeping the whole texture in JS memory.
const art = { format: 1, size: 0, parts: [], lengths: [] };
function compress(raw) {
  if (!raw.length || raw.length > PART) throw new Error("Unpacked texture part exceeds browser budget");
  const data = gzipSync(raw, { level: 6 });
  art.parts.push(writePart(data, "art", art.parts.length));
  art.lengths.push(raw.length);
  art.size += data.length;
}
compress(fs.readFileSync(path.join(prepared, "index.bin")));
for await (const pixels of fs.createReadStream(path.join(prepared, "pixels.bin"), {
  highWaterMark: 16 * 1024 * 1024,
})) compress(pixels);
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

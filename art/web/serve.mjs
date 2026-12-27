// Serves out/web at http://localhost:8787 (or the port given): node art/web/serve.mjs [port]
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), "..", "..", "out", "web");
const port = Number(process.argv[2] || process.env.PORT || 8787);
const types = {
  ".html": "text/html",
  ".css": "text/css",
  ".js": "text/javascript",
  ".json": "application/json",
  ".wasm": "application/wasm",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".webp": "image/webp",
  ".woff2": "font/woff2",
  ".txt": "text/plain",
};
http.createServer((req, res) => {
  let name;
  try { name = decodeURIComponent(req.url.split("?")[0]); }
  catch { res.writeHead(400).end(); return; }
  const file = path.join(root, name.endsWith("/") ? name + "index.html" : name);
  if (!file.startsWith(root + path.sep) || file.includes("\0")) { res.writeHead(403).end(); return; }
  fs.readFile(file, (err, data) => {
    if (err) { res.writeHead(404).end("not found"); return; }
    res.writeHead(200, { "Content-Type": types[path.extname(file)] || "application/octet-stream", "Content-Length": data.length, "Cache-Control": "no-store" }).end(data);
  });
}).listen(port, "127.0.0.1", () => console.log("http://localhost:" + port));

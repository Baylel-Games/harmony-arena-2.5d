import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { resolve } from "node:path";
const require = createRequire(import.meta.url);
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");

export function local(port = 0) {
  const root = fileURLToPath(new URL("../", import.meta.url));
  return new Miniflare(convertV4MiniflareOptions({
    host: "127.0.0.1", port, workers: [{name:"baylel-matchmaking", compatibilityDate: "2026-12-28",
    modulesRoot: root, modules: ["worker.mjs","rules.mjs"].map(name => ({
      type: "ESModule", path: resolve(root, name),
    })),
    bindings: {ORIGINS: "https://baylel.games,https://www.baylel.games"},
    durableObjects: {MATCHES: {className:"GamePool", useSQLite: true}},
    }],
  }));
}

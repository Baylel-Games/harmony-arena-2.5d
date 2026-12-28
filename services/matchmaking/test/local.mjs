import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const require = createRequire(import.meta.url);
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");

export function local(port = 0, {bindings = {}, outboundService, secondGame = false} = {}) {
  const root = fileURLToPath(new URL("../", import.meta.url));
  return new Miniflare(convertV4MiniflareOptions({
    host: "127.0.0.1", port, workers: [{name:"baylel-matchmaking", compatibilityDate: "2026-12-28",
    modulesRoot: root, modules: ["worker.mjs","rules.mjs","identity.mjs"].map(name => ({
      type: "ESModule", path: resolve(root, name),
      ...(secondGame && name === "rules.mjs" ? {
        contents:readFileSync(resolve(root,name),"utf8") + "\ngames.demo = {...games.afor,protocol:'1'};"
      } : {}),
    })),
    ratelimits: {LOGIN_LIMIT:{namespace_id:"91702",simple:{limit:12,period:60}}},
    outboundService,
    bindings: {...bindings, ORIGINS: "https://baylel.games,https://www.baylel.games"},
    durableObjects: {IDENTITIES: {className:"IdentityDirectory", useSQLite: true}, MATCHES: {className:"GamePool", useSQLite: true}},
    }],
  }));
}

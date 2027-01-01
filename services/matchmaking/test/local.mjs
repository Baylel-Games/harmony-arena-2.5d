import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const require = createRequire(import.meta.url);
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");

export function local(port = 0, options = {}) {
  return new Miniflare(localOptions(port, options));
}

export function localOptions(port = 0, {bindings = {}, outboundService, secondGame = false, protocol} = {}) {
  const root = fileURLToPath(new URL("../", import.meta.url));
  return convertV4MiniflareOptions({
    host: "127.0.0.1", port, workers: [{name:"baylel-matchmaking", compatibilityDate: "2026-12-28",
    modulesRoot: root, modules: ["worker.mjs","rules.mjs","identity.mjs"].map(name => ({
      type: "ESModule", path: resolve(root, name),
      ...(name === "rules.mjs" ? {
        contents:readFileSync(resolve(root,name),"utf8")
          + (protocol ? "\ngames.afor.protocol = " + JSON.stringify(protocol) + ";" : "")
          + (secondGame ? "\ngames.demo = {...games.afor,protocol:'1',previousProtocols:undefined,untaggedProtocol:undefined};" : ""),
      } : {}),
      // Reproduce the original protocol 44 storage format before upgrading the worker.
      ...(name === "worker.mjs" && protocol === "44" ? {
        contents:readFileSync(resolve(root,name),"utf8").replace("protocol: game.protocol, mode, slots:", "mode, slots:"),
      } : {}),
    })),
    ratelimits: {LOGIN_LIMIT:{namespace_id:"91702",simple:{limit:12,period:60}}},
    outboundService,
    bindings: {...bindings, ORIGINS: "https://baylel.games,https://www.baylel.games"},
    durableObjects: {IDENTITIES: {className:"IdentityDirectory", useSQLite: true}, MATCHES: {className:"GamePool", useSQLite: true}},
    }],
  });
}

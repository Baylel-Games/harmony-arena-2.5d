import { createHash } from "node:crypto";

// Outbound Miniflare transport, used only in tests. Real callback, OAuth
// parameters, cookies, database and game RPC calls still run in workerd.
export function discord() {
  const calls = [];
  const options = {
    bindings:{DISCORD_CLIENT_ID:"1234567",DISCORD_CLIENT_SECRET:"test-only"},
    outboundService:async request => {
      const url = new URL(request.url);
      if (url.origin !== "https://discord.com") throw Error("Unexpected network request");
      if (url.pathname === "/api/oauth2/token") {
        const form = Object.fromEntries(new URLSearchParams(await request.text()));
        calls.push({type:"token",form,method:request.method,content:request.headers.get("content-type"),
          challenge:createHash("sha256").update(form.code_verifier).digest("base64url")});
        if (form.code === "denied") return Response.json({error:"invalid_grant"},{status:400});
        return Response.json({token_type:"Bearer",access_token:"test-access-"+form.code,scope:"identify"});
      }
      if (url.pathname === "/api/v10/users/@me") {
        const bearer = request.headers.get("authorization");
        calls.push({type:"user",bearer});
        if (bearer === "Bearer test-access-invalid") return Response.json({username:"missing-id"});
        const other = bearer === "Bearer test-access-second";
        return Response.json({id:other ? "201000000000000001" : "101000000000000001",
          username:other ? "river" : "sky"});
      }
      throw Error("Unexpected Discord endpoint");
    },
  };
  return {calls,options};
}

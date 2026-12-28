import { DurableObject } from "cloudflare:workers";

// Identity is shared across games. Per-game data and guest transfers stay in
// each GamePool. Never expose the account key or Discord subject to a client.
const FLOW = 5 * 60, SESSION = 30 * 24 * 60 * 60;
const callback = "/id/discord/callback";
const tokenPattern = /^[A-Za-z0-9_-]{43}$/;
const encode = bytes => btoa(String.fromCharCode(...bytes))
  .replaceAll("+","-").replaceAll("/","_").replaceAll("=","");
const token = () => encode(crypto.getRandomValues(new Uint8Array(32)));
async function digest(value) {
  return new Uint8Array(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(value)));
}
export async function hash(value) {
  return [...await digest(value)].map(b => b.toString(16).padStart(2,"0")).join("");
}

export class IdentityDirectory extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.sql = ctx.storage.sql;
    this.sql.exec(
      "CREATE TABLE IF NOT EXISTS accounts(subject TEXT PRIMARY KEY, account TEXT NOT NULL UNIQUE);" +
      "CREATE TABLE IF NOT EXISTS flows(state TEXT PRIMARY KEY, binding TEXT NOT NULL, expires INTEGER NOT NULL);" +
      "CREATE INDEX IF NOT EXISTS flow_expiry ON flows(expires);" +
      "CREATE TABLE IF NOT EXISTS sessions(id TEXT PRIMARY KEY, account TEXT NOT NULL, handle TEXT NOT NULL, tag TEXT NOT NULL, expires INTEGER NOT NULL);" +
      "CREATE INDEX IF NOT EXISTS session_expiry ON sessions(expires);"
    );
  }
  async schedule() {
    if (await this.ctx.storage.getAlarm() === null) {
      await this.ctx.storage.setAlarm(Date.now() + FLOW * 1000);
    }
  }
  async alarm() {
    const now = Date.now();
    this.sql.exec("DELETE FROM flows WHERE expires<=?",now);
    this.sql.exec("DELETE FROM sessions WHERE expires<=?",now);
    const next = this.sql.exec("SELECT min(t) AS at FROM (SELECT min(expires) AS t FROM flows UNION ALL SELECT min(expires) FROM sessions)").one().at;
    if (next !== null) await this.ctx.storage.setAlarm(Math.max(now + 60000,next));
  }
  async begin(state, binding) {
    const expires = Date.now() + FLOW * 1000;
    this.sql.exec("INSERT INTO flows VALUES(?,?,?)",state,binding,expires);
    const next = await this.ctx.storage.getAlarm();
    if (next === null || next > expires) await this.ctx.storage.setAlarm(expires);
  }
  consume(state, binding) {
    return this.sql.exec("DELETE FROM flows WHERE state=? AND binding=? AND expires>? RETURNING state",
      state,binding,Date.now()).toArray().length === 1;
  }
  async login(subject, handle, id, old) {
    this.ctx.storage.transactionSync(() => {
      this.sql.exec("INSERT OR IGNORE INTO accounts VALUES(?,?)",subject,crypto.randomUUID());
      const {account} = this.sql.exec("SELECT account FROM accounts WHERE subject=?",subject).one();
      if (old) this.logout(old);
      this.sql.exec("INSERT INTO sessions VALUES(?,?,?,?,?)",id,account,handle,crypto.randomUUID(),Date.now()+SESSION*1000);
    });
    await this.schedule();
  }
  session(id) {
    return this.sql.exec("SELECT account,handle,tag FROM sessions WHERE id=? AND expires>?",id,Date.now()).toArray()[0];
  }
  logout(id) {
    this.sql.exec("DELETE FROM sessions WHERE id=?",id);
  }
}

function cookies(request, local) {
  const secure = new URL(request.url).protocol === "https:";
  const prefix = secure ? "__Host-baylel-" : "baylel-local-";
  const values = (request.headers.get("Cookie") || "").split(/;\s*/);
  return {
    get(key) {
      if (!secure && !local) return;
      const name = prefix + key + "=";
      const value = values.find(c=>c.startsWith(name))?.slice(name.length);
      return value && tokenPattern.test(value) ? value : undefined;
    },
    set(key, value, age) {
      return prefix + key + "=" + value + "; Path=/; HttpOnly; SameSite=Lax; Max-Age=" + age + (secure ? "; Secure" : "");
    },
  };
}

function settings(env, url, local) {
  if (!env.DISCORD_CLIENT_ID || !env.DISCORD_CLIENT_SECRET) return;
  const redirect = env.DISCORD_REDIRECT_URI || (local && url.origin + callback);
  if (!redirect || redirect !== url.origin + callback || (!local && url.protocol !== "https:")) return;
  return {client_id:env.DISCORD_CLIENT_ID,redirect_uri:redirect};
}

export function identity(request, env, local) {
  const url = new URL(request.url);
  const config = settings(env,url,local);
  const jar = cookies(request,local);
  const sessionKey = jar.get("session");
  const directory = () => env.IDENTITIES.getByName("baylel-id/v1");
  const current = async () => sessionKey && directory().session(await hash(sessionKey));

  async function api(headers) {
    const response = (data, status=200) => Response.json(data,{headers,status});
    switch (url.pathname) {
      case "/id/session": {
        const s = await current();
        return response({available:!!config, pending:!!jar.get("flow"), user:s ? {handle:s.handle, tag:s.tag} : null});
      }
      case "/id/logout": {
        if (sessionKey) await directory().logout(await hash(sessionKey));
        headers["set-cookie"] = jar.set("session","",0);
        return response({signedOut:true});
      }
      case "/id/discord/start": {
        if (!config) return response({error:"Discord sign-in is unavailable. You can play as a guest."},503);
        // This short-lived abuse limit is independent of player identity.
        const key = await hash("discord-start/" + (request.headers.get("CF-Connecting-IP") || "local"));
        if (!(await env.LOGIN_LIMIT.limit({key})).success) {
          return response({error:"Too many sign-in attempts. Try again in a minute."},429);
        }
        if (await current()) return response({error:"Already signed in. Reopen your profile."},409);
        const state = token(), verifier = token();
        await directory().begin(await hash(state),await hash(verifier));
        const query = new URLSearchParams({...config,scope:"identify",response_type:"code",state,
          code_challenge_method:"S256",code_challenge:encode(await digest(verifier))});
        headers["set-cookie"] = jar.set("flow",verifier,FLOW);
        return response({url:"https://discord.com/oauth2/authorize?" + query});
      }
      default: return response({error:"Unknown identity endpoint."},404);
    }
  }

  async function complete() {
    const state = url.searchParams.get("state"), code = url.searchParams.get("code");
    const verifier = jar.get("flow");
    const nonce = token();
    const headers = new Headers({
      "Cache-Control":"no-store", "Referrer-Policy":"no-referrer",
      "Content-Type":"text/html; charset=utf-8", "X-Content-Type-Options":"nosniff",
      "Content-Security-Policy":"default-src 'none'; script-src 'nonce-" + nonce + "'; frame-ancestors 'none'; base-uri 'none'",
    });
    // The popup never receives provider tokens, account IDs or a return URL.
    const finish = (ok) => new Response("<!doctype html><meta charset=utf-8><title>Baylel ID</title><h1>Baylel ID</h1><p>" +
      (ok ? "Signed in. Return to your game." : "Sign-in cancelled or expired. Close this window and try again.") +
      "</p><script nonce='" + nonce + "'>history.replaceState(null,'','/id/discord/callback');setTimeout(()=>window.close(),900)</script>",
      {status:ok ? 200 : 400,headers});
    if (request.method !== "GET" || !config || !verifier || !tokenPattern.test(state || "")) return finish(false);
    if (!await directory().consume(await hash(state),await hash(verifier))) return finish(false);
    headers.append("Set-Cookie",jar.set("flow","",0));
    if (!code || code.length>1024 || url.searchParams.has("error")) return finish(false);
    try {
      const exchange = await fetch("https://discord.com/api/oauth2/token", {
        method:"POST", redirect:"error", signal:AbortSignal.timeout(8000),
        body:new URLSearchParams({...config,client_secret:env.DISCORD_CLIENT_SECRET,
          grant_type:"authorization_code",code,code_verifier:verifier}),
      });
      if (!exchange.ok) return finish(false);
      const auth = await exchange.json();
      if (typeof auth.access_token !== "string" || !auth.access_token ||
          auth.token_type?.toLowerCase() !== "bearer" || !auth.scope?.split(" ").includes("identify")) return finish(false);
      const user = await fetch("https://discord.com/api/v10/users/@me", {
        redirect:"error",signal:AbortSignal.timeout(8000),headers:{Authorization:"Bearer " + auth.access_token},
      });
      if (!user.ok) return finish(false);
      const person = await user.json();
      if (typeof person.id !== "string" || !/^\d{1,20}$/.test(person.id) || person.bot ||
          typeof person.username !== "string" || !person.username || person.username.length>64) return finish(false);
      const secret = token();
      await directory().login(await hash("discord/"+person.id),person.username,await hash(secret),
        sessionKey ? await hash(sessionKey) : null);
      headers.append("Set-Cookie",jar.set("session",secret,SESSION));
      return finish(true);
    } catch { return finish(false); }
  }
  return {api, current, complete, callback:url.pathname === callback};
}

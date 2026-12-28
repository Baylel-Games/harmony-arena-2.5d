// Standalone browser client for Baylel games. The session secret stays in an
// HttpOnly cookie. The opaque session tag prevents stale tabs changing profiles.
export function baylelID({game,protocol,origin,guestKey = game+".anonymous.v1"}) {
  if (!/^[a-z0-9-]+$/.test(game)) throw new Error("Invalid game");
  const base = new URL(origin);
  if (base.protocol !== "https:" && !["localhost","127.0.0.1"].includes(base.hostname)) {
    throw new Error("Baylel ID needs HTTPS.");
  }
  let session = null;
  let guest;
  try { guest = localStorage.getItem(guestKey); } catch {}
  function rotate() {
    guest = crypto.randomUUID();
    try { localStorage.setItem(guestKey,guest); } catch {}
  }
  if (!/^[a-f0-9-]{36}$/.test(guest || "")) rotate();

  async function post(path, body, headers={}, keepalive=false) {
    const response = await fetch(new URL(path,base), {
      method:"POST", cache:"no-store", credentials:"include", keepalive,
      headers:{"Content-Type":"application/json",...headers},
      body:JSON.stringify(body), signal:AbortSignal.timeout(10000),
    });
    let result;
    try { result = await response.json(); }
    catch { throw new Error("Baylel service unavailable. Please try again."); }
    if (!response.ok) {
      const error = new Error(result.error || "Baylel service unavailable.");
      error.retired = result.retired;
      error.changed = result.changed;
      throw error;
    }
    return result;
  }

  async function refresh() {
    const data = await post("/id/session",{});
    session = data.user;
    return {available:data.available, handle:session?.handle};
  }

  // Call synchronously from a user click. Discord may sever window.opener.
  // Read completion from our own server, never from messages or URL tokens.
  async function signIn(signal) {
    const popup = window.open("about:blank","_blank","popup,width=510,height=730");
    if (!popup) throw new Error("Allow pop-ups to sign in with Discord.");
    popup.opener = null;
    try {
      const start = await post("/id/discord/start",{});
      const authorize = new URL(start.url);
      if (authorize.origin !== "https://discord.com" || authorize.pathname !== "/oauth2/authorize") {
        throw new Error("Unexpected Discord sign-in address.");
      }
      signal?.throwIfAborted();
      popup.location.replace(authorize.href);
      const deadline = Date.now()+300000;
      while (Date.now()<deadline) {
        await new Promise(resolve=>setTimeout(resolve,2000));
        signal?.throwIfAborted();
        const data = await post("/id/session",{});
        signal?.throwIfAborted();
        if (data.user) {
          session = data.user;
          return {available:data.available, handle:session.handle};
        }
        if (!data.pending) throw new Error("Sign-in cancelled or cookies blocked. Try again or play as guest.");
      }
      throw new Error("Discord sign-in timed out. Please try again.");
    } finally { popup.close(); }
  }

  async function signOut() {
    await post("/id/logout",{});
    session = null;
  }

  async function request(op, args={}, keepalive=false) {
    const transfer = ["previewLink","linkGuest"].includes(op);
    if (transfer && !session) throw new Error("Sign in before linking a guest.");
    const headers = {};
    if (session) headers["X-Baylel-Session"] = session.tag;
    if (!session || transfer) headers.Authorization = "Bearer " + guest;
    try {
      const data = await post("/v1/"+game,{...args,protocol,op},headers,keepalive);
      if (op === "linkGuest" && data.linked) rotate();
      return data;
    } catch (error) {
      if (error.retired && op === "profile") {
        try {
          const saved = localStorage.getItem(guestKey);
          if (saved && saved !== guest) guest = saved;
          else rotate();
        } catch { rotate(); }
        return post("/v1/"+game,{protocol,op},{Authorization:"Bearer "+guest});
      }
      throw error;
    }
  }

  return {refresh,signIn,signOut,request,
    previewLink:()=>request("previewLink"),linkGuest:review=>request("linkGuest",{review})};
}

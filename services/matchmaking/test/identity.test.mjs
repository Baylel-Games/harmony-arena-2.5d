import test from "node:test";
import assert from "node:assert/strict";
import { local } from "./local.mjs";
import { discord } from "./discord.mjs";

const origin = "http://127.0.0.1:8080";
const cookie = (response, name) => response.headers.getSetCookie()
  .find(item=>item.includes(name+"="))?.split(";")[0];

async function browser(mf) {
  const base = await mf.ready;
  async function post(path, body={}, headers={}) {
    return mf.dispatchFetch(new URL(path,base), {method:"POST",
      headers:{Origin:origin,"Content-Type":"application/json",...headers},body:JSON.stringify(body)});
  }
  async function start() {
    const response = await post("/id/discord/start");
    assert.equal(response.status,200);
    const flow = cookie(response,"flow");
    assert.match(flow,/flow=.+/);
    const url = new URL((await response.json()).url);
    assert.equal(url.origin+url.pathname,"https://discord.com/oauth2/authorize");
    const q = Object.fromEntries(url.searchParams);
    assert.equal(q.redirect_uri,new URL("/id/discord/callback",base).href);
    assert.equal(q.scope,"identify");
    assert.equal(q.response_type,"code");
    assert.equal(q.code_challenge_method,"S256");
    assert.equal(q.client_id,"1234567");
    assert.ok(!url.href.includes("test-only"));
    return {flow,q};
  }
  const callback = ({q, flow}, code="first") =>
    mf.dispatchFetch(q.redirect_uri+"?"+new URLSearchParams({state:q.state,code}),{headers:{Cookie:flow}});
  async function login(code="first") {
    const flow = await start();
    const response = await callback(flow,code);
    assert.equal(response.status,200);
    const Cookie = cookie(response,"session");
    assert.ok(Cookie);
    const session = await (await post("/id/session",{},{Cookie})).json();
    assert.equal(session.user.handle,code === "second" ? "river" : "sky");
    return {Cookie,"X-Baylel-Session":session.user.tag};
  }
  async function game(headers,op,body={},expected=200) {
    const response = await post("/v1/afor",{protocol:"46",op,...body},headers);
    const result = await response.json();
    assert.equal(response.status,expected,JSON.stringify(result));
    return result;
  }
  return {post,start,callback,login,game};
}

test("unconfigured Worker keeps guest access, blocks OAuth and foreign origins",async t=>{
  const mf = local();
  t.after(()=>mf.dispose());
  const {post,game} = await browser(mf);
  assert.equal((await post("/id/discord/start")).status,503);
  assert.equal((await post("/id/session",{}, {Origin:"https://other.invalid"})).status,403);
  assert.deepEqual(await (await post("/id/session")).json(),{available:false,pending:false,user:null});
  assert.equal((await game(guest(),"profile")).state,"new");
});

test("Discord login binds single-use state, verifies PKCE and revokes sessions",async t=>{
  const {options,calls} = discord();
  const mf = local(0,options);
  t.after(()=>mf.dispose());
  const {start,callback,post,game} = await browser(mf);
  const a = await start(), b = await start();
  assert.equal((await callback({...a,flow:b.flow})).status,400);
  assert.equal(calls.length,0);
  const ok = await callback(a);
  assert.equal(ok.status,200);
  assert.equal(calls[0].method,"POST");
  assert.match(calls[0].content,/application\/x-www-form-urlencoded/);
  assert.equal(calls[0].challenge,a.q.code_challenge);
  assert.equal(calls[0].form.client_secret,"test-only");
  assert.equal(calls[0].form.redirect_uri,a.q.redirect_uri);
  assert.equal(calls[1].bearer,"Bearer test-access-first");
  assert.match(ok.headers.getSetCookie().join(" "),/session=.*HttpOnly; SameSite=Lax/);
  assert.equal((await callback(a)).status,400);
  assert.equal((await callback(b,"denied")).status,400);
  assert.equal((await callback(await start(),"invalid")).status,400);
  const Cookie = cookie(ok,"session");
  const res = await post("/id/session",{},{Cookie});
  assert.equal(res.headers.get("access-control-allow-credentials"),"true");
  const {user} = await res.json();
  assert.deepEqual(Object.keys(user).sort(),["handle","tag"]);
  await game({Cookie},"profile",{},401);
  const headers = {Cookie,"X-Baylel-Session":user.tag};
  assert.equal((await game(headers,"profile")).state,"new");
  assert.equal((await post("/id/logout",{},{Cookie,Origin:"https://x.invalid"})).status,403);
  await post("/id/logout",{},{Cookie});
  await game(headers,"profile",{},401);
  assert.equal((await (await post("/id/session",{},{Cookie})).json()).user,null);
});

function guest() { return {Authorization:"Bearer "+crypto.randomUUID()}; }

async function earned(game, name) {
  const a = guest(), b = guest();
  await game(a,"save",{name,hero:10});
  await game(b,"save",{name:"Opponent",hero:11});
  await game(a,"queue",{mode:"arena"});
  const {match} = await game(b,"queue",{mode:"arena"});
  const host = (await game(a,"poll")).seat === 0 ? a : b;
  await game(host,"offer",{match,code:"ABCD-EFGH-JKLM"});
  for (const p of [a,b]) await game(p,"play",{match});
  for (const p of [a,b]) await game(p,"finish",{match,winner:1});
  for (const p of [a,b]) assert.equal((await game(p,"exit",{match})).me.level,2);
  return a;
}

test("transfer preserves earned levels and works across devices without exposing a guest key",async t=>{
  const mf = local(0,discord().options);
  t.after(()=>mf.dispose());
  const {game,login} = await browser(mf);
  const a = await earned(game,"Traveler");
  const account = await login(), other = await login("second");
  const both = {...a,...account};
  await game(a,"linkGuest",{},401);
  await game(account,"linkGuest",{},401);
  await game({...both,Cookie:other.Cookie},"linkGuest",{},401);
  await game(both,"save",{name:"Spoof",hero:2},401);
  const from = (await game(a,"profile")).me;
  const review = await game(both,"previewLink");
  assert.deepEqual(review,{guest:from,account:null});
  assert.equal((await game(account,"profile")).state,"new");
  await game(a,"create");
  await game(both,"linkGuest",{},409);
  await game(a,"leave");
  await game(a,"queue",{mode:"arena"});
  await game(both,"linkGuest",{},409);
  await game(a,"cancel");
  await game(a,"save",{name:"Renamed",hero:10});
  assert.equal((await game(both,"linkGuest",{review},409)).changed,true);
  await game(a,"save",{name:"Traveler",hero:10});
  assert.deepEqual((await game(both,"linkGuest",{review,completed:999})).me,from);
  assert.equal((await game(a,"profile",{},409)).retired,true);
  await game(a,"save",{name:"Reuse",hero:0},409);
  await game(both,"linkGuest",{},409);
  const device = await login();
  assert.deepEqual((await game(device,"profile")).me,from);
  assert.equal((await game(other,"profile")).state,"new");
  const fresh = await earned(game,"Another");
  const merge = {...device,...fresh};
  await game(account,"create");
  await game(merge,"linkGuest",{},409);
  await game(account,"leave");
  const updated = await game(merge,"previewLink");
  assert.equal(updated.guest.name,"Another");
  assert.deepEqual((await game(merge,"linkGuest",{review:updated})).me,{...from,level:3});
  assert.equal((await game(account,"profile")).me.level,3);
  assert.equal((await game(other,"profile")).state,"new");
});

test("competing accounts cannot both claim a guest",async t=>{
  const mf = local(0,discord().options);
  t.after(()=>mf.dispose());
  const {login,game,post} = await browser(mf);
  const guestSave = await earned(game,"Fighter");
  const sessions = [await login(),await login("second")];
  const review = await game({...guestSave,...sessions[0]},"previewLink");
  const results = await Promise.all(sessions.map(s=>
    post("/v1/afor",{protocol:"46",op:"linkGuest",review},{...guestSave,...s})));
  assert.deepEqual(results.map(r=>r.status).sort(),[200,409]);
  const profiles = await Promise.all(sessions.map(s=>game(s,"profile")));
  assert.deepEqual(profiles.map(p=>p.me?.level||0).sort(),[0,2]);
});

test("public callback uses Secure host-only cookies and exact configured URI",async t=>{
  const {options} = discord();
  const uri = "https://match.baylel.games/id/discord/callback";
  options.bindings.DISCORD_REDIRECT_URI = uri;
  const mf = local(0,options);
  t.after(()=>mf.dispose());
  const start = target => mf.dispatchFetch("https://"+target+"/id/discord/start",
    {method:"POST",headers:{Origin:"https://baylel.games"}});
  assert.equal((await start("other.baylel.games")).status,503);
  const response = await start("match.baylel.games");
  assert.equal(response.status,200);
  const state = new URL((await response.json()).url).searchParams.get("state");
  const callback = await mf.dispatchFetch(uri+"?code=first&state="+state,
    {headers:{Cookie:cookie(response,"flow")}});
  assert.equal(callback.status,200);
  const set = callback.headers.getSetCookie().find(s=>s.startsWith("__Host-baylel-session="));
  assert.match(set,/Path=\/; HttpOnly; SameSite=Lax; Max-Age=2592000; Secure/);
  assert.doesNotMatch(set,/Domain/i);
  assert.equal(callback.headers.get("referrer-policy"),"no-referrer");
});

test("one login across games keeps names, levels and guest keys isolated",async t=>{
  const mf = local(0,{...discord().options,secondGame:true});
  t.after(()=>mf.dispose());
  const {login,game,post} = await browser(mf);
  const a = await login();
  const g = await earned(game,"Traveler");
  const demo = async (headers,op,args={})=>{
    const r = await post("/v1/demo",{op,protocol:"1",...args},headers);
    assert.equal(r.status,200);
    return r.json();
  };
  assert.equal((await demo(g,"profile")).state,"new");
  await demo(g,"save",{name:"Demo",hero:0});
  const review = await game({...a,...g},"previewLink");
  await game({...a,...g},"linkGuest",{review});
  assert.equal((await demo(g,"profile")).me.name,"Demo");
  assert.equal((await demo(a,"profile")).state,"new");
  await demo(a,"save",{name:"Bob",hero:2});
  const b = await login();
  assert.equal((await demo(b,"profile")).me.level,1);
  assert.equal((await demo(b,"profile")).me.name,"Bob");
  assert.equal((await game(b,"profile")).me.level,2);
  assert.equal((await game(b,"profile")).me.name,"Traveler");
});

test("repeated sign-in attempts are limited without blocking guest profiles",async t=>{
  const mf = local(0,discord().options);
  t.after(()=>mf.dispose());
  const {post,game} = await browser(mf);
  for (let i=0;i<12;i++) assert.equal((await post("/id/discord/start")).status,200);
  assert.equal((await post("/id/discord/start")).status,429);
  assert.equal((await game(guest(),"profile")).state,"new");
});

import test from "node:test";
import assert from "node:assert/strict";
import { games, chooseTeams, assign } from "../rules.mjs";
import { local, localOptions } from "./local.mjs";

const game = games.afor;

test("bot fill waits for two humans and the grace period, then covers every vacancy", () => {
  for (const size of [2,3]) {
    const mode = game.modes["gates" + size];
    for (let n = 1; n <= 2*size; ++n) {
      const entries = Array.from({length:n}, (_,i) => ({
        members:[{id:i,hero:i,queued:0,completed:0}],
      }));
      if (n < 2*size) assert.equal(chooseTeams(entries,mode,19999,true),undefined);
      const teams = chooseTeams(entries,mode,20000,true);
      if (n === 1) { assert.equal(teams,undefined); continue; }
      const slots = assign(teams,game,size);
      assert.equal(slots.length,2*size);
      assert.equal(slots.filter(s => s.bot).length,2*size-n);
      assert.deepEqual(slots.slice(0,2).map(s=>!!s.bot),[false,false]);
      assert.equal(new Set(slots.map(s=>s.hero)).size,2*size);
    }
  }
});

test("parties never split, mirrors may face each other, and Arena never adds bots", () => {
  const members = [0,1,2].map(hero=>({hero,id:hero,completed:0,queued:0}));
  assert.equal(chooseTeams([{members:[members[0]]}],game.modes.arena,999999,true),undefined);
  for (const size of [2,3]) {
    const groups = [{members:members.slice(0,size)}];
    const mode = game.modes["gates" + size];
    const allFriends = assign(chooseTeams(groups,mode,21000,true),game,size);
    assert.deepEqual(allFriends.map(s => !!s.bot),Array.from({length:size*2},(_,i)=>!!(i%2)));
    groups.push({members:members.slice(0,size).map(p=>({...p,id:p.id+size}))});
    const teams = chooseTeams(groups,mode,0,true);
    assert.deepEqual(teams[0].map(p=>p.id),members.slice(0,size).map(p=>p.id));
    assert.deepEqual(teams[0].map(p=>p.hero), teams[1].map(p=>p.hero));
  }
});

async function clients(mf) {
  function player() {
    const id = crypto.randomUUID();
    return async (op, args = {}) => {
      const url = new URL("/v1/afor",await mf.ready);
      const response = await mf.dispatchFetch(url, {
        method:"POST", headers:{ Origin:"http://127.0.0.1:8080", Authorization:"Bearer " + id },
        body:JSON.stringify({protocol:"48",op,...args}),
      });
      if (![200,409].includes(response.status)) throw Error(await response.text());
      return response.json();
    };
  }
  return player;
}

test("real worker isolates queues, reserves seats, cancels and awards each completion once", async () => {
  const mf = local();
  try {
    const player = await clients(mf);
    const a=player(), b=player(), c=player(), d=player();
    assert.equal((await a("profile")).state,"new");
    assert.ok((await a("save",{name:"<>",hero:0})).error);
    for (const [i,p] of [a,b,c,d].entries()) {
      assert.equal((await p("save",{hero:i,name:"Fighter"+i})).me.level,1);
    }
    assert.ok((await b("queue",{mode:"arena",protocol:"0"})).error);
    const code = (await a("create")).party;
    assert.equal((await b("join",{code})).members.length,2);
    assert.ok((await b("queue",{mode:"gates2"})).error);
    assert.ok((await a("queue",{mode:"arena"})).error);
    await a("queue",{mode:"gates2"});
    assert.equal((await c("queue",{mode:"arena"})).waiting,1);
    await c("cancel");
    await c("queue",{mode:"gates2"});
    await d("queue",{mode:"gates2"});
    const players = [a,b,c,d];
    const data = await Promise.all(players.map(p=>p("poll")));
    assert.equal(new Set(data.map(s=>s.match)).size,1);
    const {match}=data[0];
    assert.ok(match);
    assert.equal(data[0].seat%2,data[1].seat%2);
    const host = players[data.findIndex(s=>s.seat===0)];
    const guest = players.find(p=>p!==host);
    assert.ok((await guest("offer",{match,code:"ABCD-EFGH-JKLM"})).error);
    const offer = await host("offer",{match,code:"ABCD-EFGH-JKLM"});
    for (const p of players) {
      const s=await p("poll");
      if (p!==host) assert.deepEqual(s.lineup.passes,[offer.lineup.passes[s.seat-1]]);
      assert.equal(JSON.stringify(s.players).includes("pass"),false);
      await p("play",{match});
    }
    assert.equal((await a("finish",{match,winner:1})).state,"reporting");
    assert.equal((await b("poll")).level,1);
    for (const p of players) await p("finish",{match,winner:1});
    assert.equal((await a("finish",{match,winner:1})).level,2);
    for (const p of players) {
      assert.equal((await p("exit",{match})).me.level,2);
      assert.ok((await p("finish",{match,winner:1})).error);
    }
    assert.equal((await a("profile")).members.length,2);
    await b("leave");
    await a("leave");
    await a("queue",{mode:"arena"});
    const duel = await b("queue",{mode:"arena"});
    await b("exit",{match:duel.match});
    assert.equal((await a("profile")).me.level,2);
  } finally { await mf.dispose(); }
});

test("real worker fills the fourth and sixth seats without splitting friends", async () => {
  const mf = local();
  try {
    const player = await clients(mf);
    const groups = [];
    for (const size of [2,3]) {
      const mode = "gates" + size;
      const people = Array.from({length:2*size - 1}, () => player());
      for (const [i,p] of people.entries()) await p("save", {hero:i, name:"Player"+i});
      const {party} = await people[0]("create");
      for (const p of people.slice(1,size)) await p("join", {code:party});
      for (const p of [people[0], ...people.slice(size)]) {
        assert.equal((await p("queue",{mode})).state, "queued");
      }
      groups.push({size, people, mode});
    }
    const wait = ms => new Promise(resolve => setTimeout(resolve,ms));
    await wait(10000);
    for (const {people} of groups) {
      for (const p of people) assert.equal((await p("poll")).state,"queued");
    }
    await wait(10500);
    for (const {size, people, mode} of groups) {
      const replies = await Promise.all(people.map(p => p("poll")));
      const host = replies[0];
      assert.ok(host.match);
      assert.equal(host.mode,mode);
      assert.equal(host.lineup.human_mask, (1 << people.length)-1);
      assert.equal(host.players.length,2*size);
      assert.equal(host.players.filter(p => p.bot).length,1);
      assert.equal(host.players.at(-1).bot,true);
      assert.equal(new Set(replies.map(s=>s.seat)).size,people.length);
      for (const [i,s] of replies.entries()) {
        assert.equal(s.match,host.match);
        assert.equal(s.seat % 2, i < size ? 0 : 1);
      }
    }
  } finally { await mf.dispose(); }
});

for (const protocol of ["44", "45", "46", "47"]) {
  test(`protocol ${protocol} upgrade drains old rounds without mixing queues or losing completion credit`, async t => {
    await upgrade(t, protocol);
  });
}

async function upgrade(t, protocol) {
  const mf = local(0, {protocol});
  t.after(() => mf.dispose());
  const player = await clients(mf);
  const a = player(), b = player(), c = player(), d = player();
  const old = {protocol};
  for (const [i,p] of [a,b,c,d].entries()) {
    await p("save", {...old, hero:i, name:"Player"+i});
  }
  await a("queue", {...old, mode:"arena"});
  const {match} = await b("queue", {...old, mode:"arena"});
  assert.ok(match);
  const host = (await a("poll", old)).seat === 0 ? a : b;
  await host("offer", {...old, match, code:"ABCD-EFGH-JKLM"});
  for (const p of [a,b]) assert.equal((await p("play", {...old, match})).state, "playing");
  await c("queue", {...old, mode:"arena"});
  await d("create", old);

  await mf.setOptions(localOptions());
  assert.equal((await d("profile")).party, null);
  assert.equal((await d("queue", {mode:"arena"})).waiting, 1);
  assert.ok((await c("queue", {...old, mode:"arena"})).error);
  assert.ok((await c("poll", {...old, match})).error);
  const next = await c("queue", {mode:"arena"});
  assert.ok(next.match && next.match !== match);
  assert.ok((await c("exit", {...old, match:next.match})).error);
  assert.equal((await c("poll")).match, next.match);
  assert.ok((await a("poll", {protocol:protocol === "44" ? "45" : "44", match})).error);
  assert.ok((await a("poll", {match})).error);
  assert.equal((await a("poll", {...old, match})).state, "playing");
  assert.ok((await a("finish", {match, winner:1})).error);
  for (const p of [a,b]) await p("finish", {...old, match, winner:1});
  assert.equal((await b("poll", {...old, match})).credit, true);
  await a("exit", {...old, match});
  assert.equal((await a("profile")).me.level, 2);
  assert.ok((await a("poll", {...old, match})).error);
}

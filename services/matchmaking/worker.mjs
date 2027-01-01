import { DurableObject } from "cloudflare:workers";
import { games, chooseTeams, assign } from "./rules.mjs";
import { hash, identity } from "./identity.mjs";
export { IdentityDirectory } from "./identity.mjs";

const SECOND = 1000, MINUTE = 60 * SECOND;
const ttl = 22 * SECOND;
const publicPlayer = p => ({ name: p.name, hero: p.hero, level: p.completed + 1 });
const fail = error => ({ error });
const codePattern = /^[A-F0-9]{10}$/;
const uuid = /^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/;
const verbs = new Set(["profile","save","create","join","leave","queue","cancel","poll","offer","play","finish","exit"]);

export class GamePool extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.sql = ctx.storage.sql;
    ctx.blockConcurrencyWhile(async () => {
      this.sql.exec(`
        CREATE TABLE IF NOT EXISTS retired_guests(id TEXT PRIMARY KEY);
        CREATE TABLE IF NOT EXISTS players(
          id TEXT PRIMARY KEY, name TEXT NOT NULL, hero INTEGER NOT NULL,
          completed INTEGER NOT NULL DEFAULT 0, party TEXT, joined INTEGER,
          mode TEXT, queued INTEGER, seen INTEGER NOT NULL, match TEXT
        );
        CREATE INDEX IF NOT EXISTS party_members ON players(party,joined);
        CREATE INDEX IF NOT EXISTS waiting ON players(mode,queued);
        CREATE INDEX IF NOT EXISTS active_queue ON players(seen)
          WHERE match IS NULL AND (mode IS NOT NULL OR party IS NOT NULL);
        CREATE INDEX IF NOT EXISTS reserved ON players(match) WHERE match IS NOT NULL;
        CREATE TABLE IF NOT EXISTS rounds(id TEXT PRIMARY KEY, data TEXT NOT NULL, expires INTEGER NOT NULL);
        CREATE INDEX IF NOT EXISTS expiry ON rounds(expires);
      `);
    });
  }

  row(query, ...args) { return this.sql.exec(query, ...args).toArray()[0]; }
  player(id) { return this.row("SELECT * FROM players WHERE id=?", id); }
  party(p) {
    return p.party ? this.sql.exec("SELECT * FROM players WHERE party=? ORDER BY joined,rowid", p.party).toArray() : [p];
  }
  round(id) {
    const row = this.row("SELECT data FROM rounds WHERE id=?", id);
    return row && JSON.parse(row.data);
  }
  save(m) {
    this.sql.exec("INSERT OR REPLACE INTO rounds VALUES(?,?,?)", m.id, JSON.stringify(m), m.expires);
  }
  unqueue(p) {
    this.sql.exec("UPDATE players SET queued=NULL,mode=NULL WHERE id=? OR party=?", p.id, p.party);
  }
  abandon(m) {
    this.sql.exec("UPDATE players SET match=NULL WHERE match=?", m.id);
    this.sql.exec("DELETE FROM rounds WHERE id=?", m.id);
  }
  expire(now) {
    const rows = this.sql.exec("SELECT id FROM rounds WHERE expires<=? LIMIT 100", now).toArray();
    for (const r of rows) this.abandon(r);
    const stale = this.sql.exec(`SELECT * FROM players WHERE match IS NULL
      AND (mode IS NOT NULL OR party IS NOT NULL) AND seen<? LIMIT 200`, now - ttl).toArray();
    for (const p of stale) {
      this.unqueue(p);
      this.sql.exec("UPDATE players SET party=NULL,joined=NULL WHERE id=?", p.id);
    }
  }
  async alarm() {
    const now = Date.now();
    this.ctx.storage.transactionSync(() => this.expire(now));
    if (this.row("SELECT 1 FROM rounds LIMIT 1") ||
        this.row("SELECT 1 FROM players WHERE match IS NULL AND (mode IS NOT NULL OR party IS NOT NULL) LIMIT 1")) {
      await this.ctx.storage.setAlarm(now + MINUTE);
    }
  }

  // Both player rows live in this game's object. The client never supplies
  // account keys or XP. The retired guest key cannot access either save.
  transfer(gameId, protocol, account, guest, op, review) {
    if (games[gameId]?.protocol !== protocol) return fail("Please update the game.");
    return this.ctx.storage.transactionSync(() => {
      const now = Date.now();
      this.expire(now);
      const source = this.player(guest);
      const target = this.player(account);
      const snapshot = {
        guest:source ? publicPlayer(source) : null,
        account:target ? publicPlayer(target) : null,
      };
      if (op === "previewLink") return snapshot;
      if (!source) return fail("Guest progress has already moved or is unavailable.");
      if ([source,target].some(p=>p && (p.mode || p.match || p.party))) {
        return fail("Leave your party, queue or match before linking progress.");
      }
      // Compare both saves inside the same transaction as the transfer.
      // Never use any client-provided totals to award progress.
      if (JSON.stringify(review) !== JSON.stringify(snapshot)) {
        return {error:"Progress changed. Review the current saves before linking.", changed:true};
      }
      if (target) {
        this.sql.exec("UPDATE players SET completed=completed+?,seen=? WHERE id=?",source.completed,now,account);
        this.sql.exec("DELETE FROM players WHERE id=?",guest);
      } else {
        this.sql.exec("UPDATE players SET id=?,seen=? WHERE id=?",account,now,guest);
      }
      this.sql.exec("INSERT INTO retired_guests VALUES(?)",guest);
      return {linked:true, me:publicPlayer(this.player(account))};
    });
  }

  async command(gameId, id, body) {
    const game = games[gameId];
    if (!game) return fail("Please update the game.");
    // Previous clients may only service their own existing reservation.
    // They cannot queue, change a profile, join a party or start a new round.
    const current = body.protocol === game.protocol;
    const previous = body.protocol && (game.previousProtocols?.includes(body.protocol) || body.protocol === game.untaggedProtocol);
    if (!current && (!previous ||
        !body.match || !["poll","offer","play","finish","exit"].includes(body.op))) {
      return fail("Please refresh the game.");
    }
    if ((await this.ctx.storage.getAlarm()) === null) await this.ctx.storage.setAlarm(Date.now() + MINUTE);
    // No await inside the decision. Expiry, selecting both sides, reserving
    // seats and claiming completion all commit as a single transaction.
    return this.ctx.storage.transactionSync(() => {
      // The pool persists across deployments. Clear old searches and party
      // codes exactly once without touching reservations or earned levels.
      const kv = this.ctx.storage.kv;
      if (kv.get("queueProtocol") !== game.protocol) {
        this.sql.exec(`UPDATE players SET mode=NULL,queued=NULL,party=NULL,joined=NULL
          WHERE mode IS NOT NULL OR party IS NOT NULL`);
        kv.put("queueProtocol", game.protocol);
      }
      return this.run(game, id, body, Date.now());
    });
  }

  form(game, mode, now) {
    const rows = this.sql.exec(`SELECT * FROM players WHERE mode=? AND seen>=?
      ORDER BY queued,joined,rowid LIMIT 128`, mode, now - ttl).toArray();
    const groups = new Map();
    for (const p of rows) {
      const key = p.party || p.id;
      if (!groups.has(key)) groups.set(key, { members: [] });
      groups.get(key).members.push(p);
    }
    const waiting = [...groups.values()].filter(g => {
      const first = g.members[0];
      return !first.party || this.party(first).length === g.members.length;
    });
    const spec = game.modes[mode];
    const teams = chooseTeams(waiting, spec, now, game.unique);
    if (!teams) return;
    const m = { id: crypto.randomUUID(), protocol: game.protocol, mode, slots: assign(teams, game, spec.size),
      expires: now + 55 * SECOND, created: now };
    for (const slot of m.slots) {
      if (!slot.bot) this.sql.exec("UPDATE players SET match=?,mode=NULL,queued=NULL WHERE id=?", m.id, slot.id);
    }
    this.save(m);
  }

  run(game, id, b, now) {
    const op = b.op;
    this.expire(now);
    let p = this.player(id);
    if (b.protocol !== game.protocol && (!p?.match || p.match !== b.match)) {
      return fail("Please refresh the game.");
    }
    if (!p && this.row("SELECT 1 FROM retired_guests WHERE id=?",id)) {
      return {error:"Guest progress was transferred. Reopen your profile.",retired:true};
    }
    if (!p && !["profile","save"].includes(op)) return fail("Open your player profile first.");
    if (op === "save") {
      if (typeof b.name !== "string" || !/^[\p{L}\p{N}][\p{L}\p{N}_ -]{1,15}$/u.test(b.name.trim()) ||
          !Number.isInteger(b.hero) || b.hero < 0 || b.hero >= game.heroes) return fail("Use 2–16 letters or numbers for your name.");
      if (p?.match || p?.mode) return fail("Leave the queue to change your fighter.");
      this.sql.exec(`INSERT INTO players(id,name,hero,seen) VALUES(?,?,?,?)
        ON CONFLICT(id) DO UPDATE SET name=excluded.name,hero=excluded.hero,seen=excluded.seen`, id, b.name.trim(), b.hero, now);
      p = this.player(id);
    }
    if (!p) return { state: "new" };
    if (p.match && p.match !== b.match && !["profile","poll","cancel"].includes(op)) return fail("Match changed.");
    if (now - p.seen >= 5000) this.sql.exec("UPDATE players SET seen=? WHERE id=?", now, id);
    const party = this.party(p);
    const lead = party[0].id === id;
    if (p.match) {
      const m = this.round(p.match);
      const protocol = m.protocol ?? game.untaggedProtocol;
      // A refreshed tab may leave an older reservation but must never
      // receive credentials for a peer using a different protocol.
      const incompatible = protocol !== b.protocol;
      if (incompatible && (b.protocol !== game.protocol || !["cancel", "exit", "profile"].includes(op))) {
        return fail("Please refresh the game.");
      }
      const seat = m.slots.findIndex(s => s.id === id);
      const slot = m.slots[seat];
      const members = m.slots.filter(s => !s.bot);
      if (op === "exit" || op === "cancel") {
        if (!m.done) this.abandon(m);
        else this.sql.exec("UPDATE players SET match=NULL WHERE id=?", id);
      } else {
        if (op === "offer") {
          if (seat !== 0 || typeof b.code !== "string" || !game.invite.test(b.code) ||
              (m.code && m.code !== b.code)) return fail("Invalid host offer.");
          m.code = b.code;
          this.save(m);
        } else if (op === "play" && m.code && !slot.live) {
          slot.live = now;
          if (members.every(s => s.live)) {
            m.started = now;
            m.expires = now + 3 * 60 * MINUTE;
          }
          this.save(m);
        } else if (op === "finish" && !m.done) {
          if (!slot.live || ![0, 1, 2].includes(b.winner)) return fail("No active match.");
          if (slot.result === undefined) {
            slot.result = b.winner;
            m.expires = now + MINUTE;
            if (members.every(s => s.result !== undefined)) {
              m.done = true;
              m.credit = !!m.started && members.every(s => s.result === b.winner);
              if (m.credit) {
                this.sql.exec("UPDATE players SET completed=completed+1 WHERE match=?", m.id);
              }
            }
            this.save(m);
          }
        }
        const data = {
          match: m.id, mode: m.mode, seat,
          state: m.done ? "done" : slot.result !== undefined ? "reporting" :
            slot.live ? "playing" : seat === 0 || m.code ? "connect" : "waiting",
          players: m.slots.map(({name,level,hero,bot}) => ({name,level,hero,bot})),
          level: this.player(id).completed + 1, credit: m.credit,
        };
        if (incompatible && !m.done) data.state = "playing";
        if (data.state === "connect") {
          data.lineup = {
            heroes: m.slots.map(s => s.hero), seat,
            human_mask: m.slots.reduce((mask,s,i) => s.bot ? mask : mask | (1 << i), 0),
            code: seat === 0 ? null : m.code,
            passes: seat === 0 ? m.slots.slice(1).map(s => s.pass || "") : [slot.pass],
          };
        }
        return data;
      }
    } else if (["play","offer","finish"].includes(op)) return fail("Match expired or a player left.");
    else if (op === "leave" || op === "cancel") {
      this.unqueue(p);
      if (op === "leave") this.sql.exec("UPDATE players SET party=NULL,joined=NULL WHERE id=?", id);
    } else if (op === "create" || op === "join") {
      if (p.party || p.mode) return fail("Leave your current party or queue first.");
      let code = b.code;
      if (op === "create") {
        do { code = crypto.randomUUID().replaceAll("-", "").slice(0, 10).toUpperCase(); }
        while (this.row("SELECT 1 FROM players WHERE party=?", code));
      } else {
        if (typeof code !== "string" || !codePattern.test(code)) return fail("Check the party code.");
        const others = this.party({ party: code });
        if (!others.length) return fail("Party not found.");
        if (others.length >= game.maxParty || others.some(q => q.match || q.mode)) return fail("Party full or already searching.");
      }
      this.sql.exec("UPDATE players SET party=?,joined=?,seen=? WHERE id=?", code, now, now, id);
    } else if (op === "queue") {
      if (!lead || p.mode || typeof b.mode !== "string" || !Object.hasOwn(game.modes, b.mode)) return fail("Only the leader can start a search.");
      if (party.length > game.modes[b.mode].size) return fail("Choose a larger team size.");
      if (party.some(q => q.match)) return fail("Waiting for your party to return.");
      if (game.unique && new Set(party.map(q => q.hero)).size !== party.length) return fail("Teammates need different fighters.");
      this.sql.exec("UPDATE players SET mode=?,queued=?,seen=? WHERE id=? OR party=?", b.mode, now, now, id, p.party);
    }
    p = this.player(id);
    if (p.mode) {
      this.form(game, p.mode, now);
      if (this.player(id).match) return this.run(game, id, { op:"poll", protocol:game.protocol }, now);
    }
    const group = this.party(p);
    return {
      state: p.mode ? "queued" : "idle", mode: p.mode, party: p.party,
      members: group.map(publicPlayer), leader: group[0].id === id, me: publicPlayer(p),
      position: group.findIndex(q => q.id === id),
      waiting: p.mode ? this.row("SELECT count(*) AS n FROM players WHERE mode=?", p.mode).n : 0,
      waited: p.mode ? Math.floor((now - p.queued) / SECOND) : 0,
    };
  }
}

async function parse(request) {
  const limit = 1024;
  if (!request.body || Number(request.headers.get("content-length")) > limit) return;
  const reader = request.body.getReader();
  const bytes = new Uint8Array(limit);
  let length = 0;
  for (;;) {
    const {value, done} = await reader.read();
    if (done) break;
    if (length + value.length > limit) { await reader.cancel(); return; }
    bytes.set(value, length);
    length += value.length;
  }
  try { return JSON.parse(new TextDecoder().decode(bytes.subarray(0,length))); }
  catch { return; }
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const origin = request.headers.get("Origin");
    const local = ["127.0.0.1", "localhost"].includes(url.hostname);
    const auth = identity(request,env,local);
    if (auth.callback) return auth.complete();
    const idRoute = url.pathname.startsWith("/id/");
    const game = /^\/v1\/([a-z0-9-]+)$/.exec(url.pathname)?.[1];
    if (!idRoute && (!game || !Object.hasOwn(games, game))) return new Response(null,{status:404});
    const allowed = origin && (env.ORIGINS.split(",").includes(origin) ||
      (local && /^http:\/\/(127\.0\.0\.1|localhost)(:\d+)?$/.test(origin)));
    if (!allowed) return new Response(null,{status:403});
    const headers = {
      "access-control-allow-origin":origin, "vary":"Origin", "cache-control":"no-store",
      "access-control-allow-credentials":"true",
      "access-control-allow-methods":"POST, OPTIONS", "access-control-max-age":"600",
      "access-control-allow-headers":"authorization, content-type, x-baylel-session",
    };
    if (request.method === "OPTIONS") return new Response(null,{status:204, headers});
    if (request.method !== "POST") return new Response(null,{status:405,headers});
    if (idRoute) return auth.api(headers);

    const body = await parse(request);
    const transfer = ["previewLink","linkGuest"].includes(body?.op);
    if (!body || !(transfer || verbs.has(body.op))) return new Response(null,{status:400,headers});
    const key = request.headers.get("Authorization");
    const guest = key?.startsWith("Bearer ") && uuid.test(key.slice(7))
      ? await hash(game + "/" + key.slice(7)) : null;
    // A session tag binds a tab to the identity it displayed. An expired
    // session or a different login in another tab must never fall back to a
    // guest save or accidentally merge into a different Discord account.
    const tag = request.headers.get("X-Baylel-Session");
    const session = tag && await auth.current();
    if ((tag !== null && (!session || session.tag !== tag)) ||
        (transfer && !(session && guest)) || (!session && !guest) || (session && key && !transfer)) {
      return Response.json({error:"Session changed. Reopen your profile."},{headers,status:401});
    }
    const pool = env.MATCHES.getByName("game/" + game);
    const id = session ? await hash("baylel-id/" + game + "/" + session.account) : guest;
    const result = transfer
      ? await pool.transfer(game,body.protocol,id,guest,body.op,body.review)
      : await pool.command(game,id,body);
    return Response.json(result, {headers, status:result.error ? 409 : 200});
  },
};

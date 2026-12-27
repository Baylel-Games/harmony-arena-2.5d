import { test } from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { setImmediate as tick } from "node:timers/promises";
import { rooms } from "./rooms.js";

function fixture(owner) {
  const events = ["MESSAGE_RECEIVED", "PLAYER_LEFT", "HOST_CHANGED", "ROOM_LEFT", "STATE_CHANGED"];
  const sent = [];
  const multiplayer = Object.assign(new EventEmitter(), {
    isSupported: true,
    isHost: owner, hostId: "h", playerId: owner ? "h" : "g",
    players: [{ id: "h" }, { id: "g" }, { id: "z" }],
    async createRoom(opts) {
      assert.equal(opts.isVisible, false);
      this.isInRoom = true;
      return "ABCDEFGH";
    },
    async joinRoom() { this.isInRoom = true; },
    leaveRoom() { this.isInRoom = false; this.emit("ROOM_LEFT"); },
    send(type, data, { to }) { sent.push({ type, data, to }); },
  });
  const api = rooms({
    multiplayer,
    EVENT_NAME: Object.fromEntries(events.map(e => ["MULTIPLAYER_" + e, e])),
  });
  const receive = (from, data) => multiplayer.emit("MESSAGE_RECEIVED", { from, data, type: "afor16" });
  return { api, multiplayer, sent, receive };
}

test("unavailable multiplayer does not prevent offline startup", () => {
  const api = rooms({ multiplayer: { isSupported: false } });
  assert.equal(api.available(), false);
  assert.equal(api.ha_invite(), "");
});

test("guest sends zero hero, accepts only the host, stops on migration", async () => {
  const { api, multiplayer, sent, receive } = fixture(false);
  const id = api.open("ABCDEFGH", 0);
  await tick();
  assert.deepEqual(sent, [{ type: "afor16", data: 0, to: "h" }]);
  const data = Buffer.alloc(32, 1).toString("base64");
  receive("z", data);
  receive("h", "!");
  receive("h", data.repeat(20));
  assert.equal(api.poll(id), "");
  receive("h", data);
  assert.deepEqual(JSON.parse(api.poll(id)), { Data: ["h", Array(32).fill(1)] });
  multiplayer.hostId = "z";
  multiplayer.emit("HOST_CHANGED");
  assert.deepEqual(JSON.parse(api.poll(id)), { Error: "host" });
  assert.equal(api.send(id, "", new Uint8Array(32)), false);
  api.leave(id);
});

test("host isolates directed input batches and preserves order on a roster change", async () => {
  const { api, sent, receive, multiplayer } = fixture(true);
  const id = api.open("", 3);
  await tick();
  assert.deepEqual(JSON.parse(api.poll(id)), { Created: "ABCDEFGH" });
  receive("unknown", 1);
  receive("g", 2);
  assert.deepEqual(JSON.parse(api.poll(id)), { Join: ["g", 2] });
  const bytes = new Uint8Array(32);
  for (const [to, type, value] of [["g", 2, 1], ["z", 2, 2], ["g", 2, 3], ["g", 1, 4]]) {
    bytes[0] = type;
    bytes[8] = value;
    assert(api.send(id, to, bytes));
  }
  assert.deepEqual(sent.map(msg => [msg.to, ...Buffer.from(msg.data, "base64").filter((_, i) => i % 32 === 8)]),
    [["g", 1, 3, 4], ["z", 2]]);
  multiplayer.emit("PLAYER_LEFT", { id: "g" });
  assert.deepEqual(JSON.parse(api.poll(id)), { Gone: "g" });
  api.leave(id);
  assert(!multiplayer.isInRoom);
});

test("cancel and rejoin cannot leak events to the replacement room", async () => {
  const { api, multiplayer } = fixture(true);
  let finish;
  const create = multiplayer.createRoom;
  multiplayer.createRoom = () => new Promise(resolve => { finish = resolve; });
  const old = api.open("", 1);
  await tick();
  api.leave(old);
  multiplayer.createRoom = create;
  const id = api.open("", 2);
  finish("OLDROOM1");
  await tick();
  assert.equal(api.poll(old), "");
  assert.deepEqual(JSON.parse(api.poll(id)), { Created: "ABCDEFGH" });
  api.leave(old);
  assert(multiplayer.isInRoom);
  multiplayer.emit("STATE_CHANGED", "reconnecting");
  assert.deepEqual(JSON.parse(api.poll(id)), { Error: "lost" });
  api.leave(id);
});

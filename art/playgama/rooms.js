// A room carries AFOR's ordered 32-byte frames. Bridge supplies sender IDs.
// Only the original host publishes rosters or relays another player's input.
const protocol = "afor16";
const maxBatch = 16;
export function rooms(bridge) {
  const m = bridge.multiplayer;
  const available = () => Boolean(m?.isSupported);
  if (!available()) return { available, ha_invite: () => "" };

  let current, next = 0, pending = Promise.resolve();
  const on = (name, fn) => m.on(bridge.EVENT_NAME["MULTIPLAYER_" + name], fn);
  function fail(s, reason) {
    if (!s || s.failed || current !== s) return;
    s.failed = true;
    clearTimeout(s.deadline);
    clearTimeout(s.timer);
    s.queue = [JSON.stringify({ Error: reason })];
  }
  function push(s, item) {
    if (s.failed) return;
    if (s.queue.length >= 512) return fail(s, "stalled");
    s.queue.push(JSON.stringify(item));
  }

  on("MESSAGE_RECEIVED", ({ type, from, data }) => {
    const s = current;
    if (!s?.host || s.failed || type !== protocol || from === m.playerId) return;
    if (s.owner) {
      if (!m.players.some(p => p.id === from)) return;
      if (Number.isInteger(data) && data >= 0 && data <= 255) {
        push(s, { Join: [from, data] });
        return;
      }
    } else if (from !== s.host) return;
    if (typeof data !== "string" || data.length > 4 * Math.ceil(32 * maxBatch / 3)) return;
    let bytes;
    try { bytes = atob(data); } catch { return; }
    if (!bytes.length || bytes.length % 32 || bytes.length > 32 * maxBatch) return;
    if (!s.owner) clearTimeout(s.deadline);
    for (let i = 0; i < bytes.length; i += 32) {
      const frame = Array.from(bytes.slice(i, i + 32), c => c.charCodeAt(0));
      push(s, { Data: [from, frame] });
    }
  });
  on("PLAYER_LEFT", player => {
    const s = current;
    if (!s?.host) return;
    if (player.id === s.host) return fail(s, "host");
    if (s.owner) {
      s.out.delete(player.id);
      push(s, { Gone: player.id });
    }
  });
  on("HOST_CHANGED", () => {
    if (current?.host && m.hostId !== current.host) fail(current, "host");
  });
  on("ROOM_LEFT", () => {
    if (current?.host) fail(current, "lost");
  });
  on("STATE_CHANGED", state => {
    // Bridge can reconnect, but can't replay missing lockstep frames.
    if (current?.host && state === "reconnecting") fail(current, "lost");
  });

  function flush(s) {
    clearTimeout(s.timer);
    s.timer = null;
    if (current !== s || s.failed) return;
    try {
      for (const [to, bytes] of s.out) m.send(protocol, btoa(bytes), { to });
      s.out.clear();
    } catch { fail(s, "lost"); }
  }
  function send(handle, player, bytes) {
    const s = current;
    if (s?.handle !== handle || !s.host || s.failed || bytes.length !== 32) return false;
    const to = s.owner ? player : s.host;
    // Copy before returning to wasm. Batch only inputs and flush them before
    // a roster change so a new generation never overtakes an old frame.
    const batch = (s.out.get(to) || "") + String.fromCharCode(...bytes);
    s.out.set(to, batch);
    if (bytes[0] !== 2 || batch.length >= maxBatch * 32) flush(s);
    else s.timer ??= setTimeout(() => flush(s), 20);
    return !s.failed;
  }

  function leave(handle) {
    const s = current;
    if (s?.handle !== handle) return;
    current = undefined;
    clearTimeout(s.timer);
    clearTimeout(s.deadline);
    if (m.isInRoom) m.leaveRoom();
  }
  function open(code, hero) {
    if (current) leave(current.handle);
    const s = current = { handle: ++next, owner: !code, queue: [], out: new Map() };
    s.deadline = setTimeout(() => fail(s, "timeout"), 25000);
    // Bridge has one active room per client. Serialize rapid cancel/retry.
    pending = pending.then(async () => {
      if (current !== s || s.failed) return;
      try {
        const id = s.owner
          ? await m.createRoom({ maxPlayers: 4, isVisible: false, properties: { protocol } })
          : await m.joinRoom(code);
        if (current !== s || s.failed) {
          if (m.isInRoom) m.leaveRoom();
          return;
        }
        if (!m.hostId || m.isHost !== s.owner) return fail(s, "host");
        s.host = m.hostId;
        if (s.owner) {
          clearTimeout(s.deadline);
          push(s, { Created: id });
        } else {
          m.send(protocol, hero, { to: s.host });
        }
      } catch (e) {
        const reason = String(e?.code ?? e?.message ?? e);
        fail(s, reason.includes("FULL") ? "full" : reason.includes("CLOSED") ? "closed"
          : reason.includes("NOT_FOUND") ? "missing" : "lost");
      }
    });
    return s.handle;
  }
  return {
    available, open, leave, send,
    poll: handle => current?.handle === handle ? current.queue.shift() || "" : "",
    ha_invite: () => m.launchRoomId || "",
  };
}

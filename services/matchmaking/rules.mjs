// A pool owns all modes of one game, so one identity can't enter two
// queues. Wire versions are allowlisted; changing a game never mixes builds.
export const games = {
  afor: {
    protocol: "48", previousProtocols: ["45", "46", "47"], untaggedProtocol: "44",
    heroes: 12, maxParty: 3, unique: true,
    invite: /^[2-9A-HJ-NP-Z]{4}(?:-[2-9A-HJ-NP-Z]{4}){2}$/,
    modes: {
      arena: { size: 1 },
      gates2: { size: 2, fill: 20_000 },
      gates3: { size: 3, fill: 20_000 },
    },
  },
};

export function chooseTeams(groups, mode, now, unique) {
  // At most (size+1)^2 occupancies without hero restrictions. Keep a
  // bounded frontier of legal hero sets when the game forbids duplicates.
  const key = team => unique ? team.map(p => p.hero).sort().join(".") : team.length;
  const states = new Map([["", [[], []]]]);
  for (const { members } of groups) {
    for (const pair of [...states.values()]) {
      for (let side = 0; side <= (pair[0].length ? 1 : 0); ++side) {
        if (pair[side].length + members.length > mode.size) continue;
        const team = pair[side].concat(members);
        if (unique && new Set(team.map(p => p.hero)).size < team.length) continue;
        const candidate = [...pair];
        candidate[side] = team;
        const [a, b] = candidate;
        if (a.length + b.length === 2 * mode.size) return candidate;
        const id = key(a) + "/" + key(b);
        if (!states.has(id) && states.size < 320) states.set(id, candidate);
      }
    }
  }
  if (!mode.fill) return;
  let best, score = -Infinity;
  for (const pair of states.values()) {
    const [a, b] = pair;
    const humans = [...a, ...b];
    if (humans.length < 2 || now - humans[0].queued < mode.fill) continue;
    // Prefer more humans, then even sides, then the earliest party.
    const rank = 10 * humans.length - Math.abs(a.length - b.length);
    if (rank > score) { best = pair; score = rank; }
  }
  return best;
}

export function assign(teams, game, size) {
  const slots = [];
  for (let row = 0; row < size; row++) {
    for (const team of teams) {
      const member = team[row];
      if (member) {
        slots.push({ id: member.id, name: member.name, hero: member.hero,
          level: member.completed + 1, pass: crypto.randomUUID() });
      } else {
        const used = new Set(slots.map(s => s.hero));
        for (const p of teams.flat()) used.add(p.hero);
        const pool = Array.from({length: game.heroes}, (_, h) => h);
        const free = pool.filter(h => !used.has(h));
        const allowed = free.length ? free : pool.filter(h => !team.some(p => p.hero === h));
        const hero = allowed[crypto.getRandomValues(new Uint32Array(1))[0] % allowed.length];
        slots.push({ name: "Bot", hero, bot: true });
        team.push({ hero });
      }
    }
  }
  return slots;
}

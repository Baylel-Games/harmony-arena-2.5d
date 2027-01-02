# Baylel matchmaking

[Baylel ID](BAYLEL-ID.md) provides optional Discord login, shared sessions and guest save linking. The game works without Discord credentials.

The Worker assigns players to public matches. One SQLite Durable Object per game owns its profiles, parties, queues and reservations. Gameplay runs on the game's own transport. AFOR uses iroh and deterministic simulation on each peer, including bot inputs.

## Local development

Use a current Node.js LTS release. From this directory run

```sh
npm ci
npm test
npm run dev
```

The test suite runs the actual Worker and SQLite class in Miniflare. One test waits through the 20-second grace period. The development Worker listens at `http://127.0.0.1:8787`. In another terminal, at the repository root, follow the [browser prerequisites](../../README.md) and run

```sh
node art/web/build.mjs
python art/web/notices.py
node art/web/serve.mjs 8080
```

Open [AFOR](http://127.0.0.1:8080/) in two **separate browser profiles** with WebGPU enabled. Tabs on the same origin share one player identity. An internet connection is required for the game's relay even with a local Worker.

- For Arena 1v1, queue solo on both clients. Both must be human.
- From **Choose mode**, click **Create party** and copy the ten-character code. On the other client click **Join party**, enter the code and press Enter. Pick different portraits and save changes. The leader chooses Twin Gates 2v2 or 3v3 and starts the search for everyone. Any member can cancel.
- Full compatible matches start immediately. After the earliest selected player waits 20 seconds, two or more humans can start with bots in all open seats. Three in 2v2 and five in 3v3 each get one bot. The matcher keeps parties intact and balances human counts where possible. A lone party of friends can face a team of bots. Teammates must have distinct heroes, so incompatible players can remain queued.
- Check **Players** in-game. F9 leaves early. Each participant starts at level 1 and gains one level per completed, unanimously confirmed match, win or lose. The hero level within Twin Gates resets independently.

New AFOR searches require protocol 48. Players on protocols 44, 45, 46 and 47 can finish their existing matches and receive credit. Rounds without a protocol tag belong to protocol 44. Players who were waiting or in a party should refresh and regroup.

## Client contract

Send JSON via `POST /v1/afor` with the game's Origin and `Content-Type: application/json`. Guests use `Authorization: Bearer <random UUID>`. For signed-in players use the [Baylel ID client](BAYLEL-ID.md#add-a-game) and credentialed requests. Bodies are limited to 1024 bytes. Include `protocol: "48"` and a string `op`. A conflict returns HTTP 409 with an `error` message. Only expose display names, hero picks and levels to other clients.

1. Read `profile`. Call `save` with `name` and numeric `hero`. A new profile must be saved before queuing. For guests the browser keeps an anonymous credential in local storage. The object stores only a game-specific digest. Clearing site data loses access to unlinked guest saves. Names are display labels, not unique accounts.
2. Optionally `create` a party or `join` with its `code`. Use `leave` to leave the group. The leader calls `queue` with `mode` set to `arena`, `gates2` or `gates3`. Use `cancel` to stop searching. Poll via `poll` every 1.6 seconds in a group or during search and connection. Queue and party presence expire after 22 seconds without a heartbeat.
3. On reservation, use the returned `match` identifier for match operations. Seat zero hosts and sends `offer` with a transport `code`. Others wait for `connect`. Seats alternate between sides. The host checks per-seat passes supplied in `lineup`. A connecting guest gets only its own pass. Keep these private. A connection has 55 seconds to start.
4. Send `play` once the simulation starts. Continue polling during play, every 12 seconds. Active matches have a three-hour lifetime. Send `finish` with a confirmed `winner` of 0, 1 or 2 (draw). The first report starts a one-minute confirmation window. All human peers must agree. Retries cannot award extra levels. `exit` releases the reservation and an early exit voids the match. There is no mid-game reconnection.

## Reusing the service

Add a game ID and rules to [rules.mjs](rules.mjs). Define its protocol, hero count, party cap, teammate uniqueness, transport code format and team sizes. Set `fill` in milliseconds to allow bots. Use a distinct browser storage key, update the origin allowlist and connect a game-specific transport adapter to the API. This matcher currently assumes two sides, integer hero IDs and a bit mask for human seats. Keep the hero pool at least as large as a team. Add Worker and gameplay tests for new modes.

## Release considerations

The production Worker serves `match.baylel.games` with public preview URLs disabled. AFOR uses `https://match.baylel.games/v1/afor` outside localhost. Check the custom domain, allowed origins and abuse limits when deploying to another environment. The service is intended for casual play. Peer agreement cannot prevent collusion or verify a legitimate game against modified clients. Guest profiles are browser-bound. Linked players can sign in again via Discord. There is no rating. The pool examines up to 128 waiting players per search and should be load-tested before increasing concurrency.

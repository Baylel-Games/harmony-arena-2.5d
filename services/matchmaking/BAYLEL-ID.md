# Baylel ID

Players can join immediately as guests. **Choose mode → Profile → Sign in with Discord** signs them into a shared Baylel ID. Each game keeps its own progress, fighter and display name. Other players see only the game's profile. The Discord handle is visible to the account holder in the profile panel.

## Linking saves

Signing in never automatically transfers guest progress. A player with a saved guest profile can choose **Keep separate**, return later via **Link guest progress**, or confirm **Link progress**. Signing out restores a separate guest save if it was kept. After a successful transfer the browser gets a new guest key.

- A new account profile inherits the guest's saved name, fighter and completed matches.
- An existing profile keeps its name and fighter and gains the guest's completed matches. Two level-2 profiles become one level-3 profile because both started at level 1.
- Both profiles must be outside any party, search and match. The game object checks the reviewed profiles and moves progress in one SQLite transaction. If a save changed, review it again. The old guest key is retired, so retries cannot award the same progress twice.
- Signing in on another device with the same Discord account restores the linked profile. Guest saves still depend on the browser's local data. Clearing a guest credential before linking loses access to that save.

## Discord application setup

The Worker runs with guest access when Discord credentials are absent. Tests use an outbound fixture in Miniflare and require no real Discord account. For an interactive provider test, configure a [Discord developer application](https://discord.com/developers/applications) for the [authorization code flow](https://docs.discord.com/developers/topics/oauth2).

1. Register the exact redirect URI for the environment. The local URI is `http://127.0.0.1:8787/id/discord/callback`. The public URI is `https://match.baylel.games/id/discord/callback`. Use a separate development application for local testing.
2. For local testing, put these settings in an untracked `.dev.vars` file next to `wrangler.jsonc`. Use the same hostname for the game and Worker.

```dotenv
DISCORD_CLIENT_ID=<application ID>
DISCORD_CLIENT_SECRET=<client secret>
DISCORD_REDIRECT_URI=http://127.0.0.1:8787/id/discord/callback
```

3. Run [the local game and Worker](README.md#local-development) and open `http://127.0.0.1:8080/`. Allow the sign-in popup. Save a guest name, sign in, check the review and try both choices. Check recovery in a different browser profile. Confirm provider denial and sign-out leave guest play available.
4. For production, set `DISCORD_CLIENT_ID` and `DISCORD_CLIENT_SECRET` as Worker secrets. The custom domain and public redirect are in `wrangler.jsonc`. Keep the local redirect in `.dev.vars` out of production. Keep callback query parameters, cookies, bearer tokens and secrets out of logs. Verify the rate limit namespace is unused on the target account. Review privacy, data retention and account deletion before enabling public use.

## Add a game

Use the same identity service origin and `IDENTITIES` namespace for all games. Add its exact trusted web origin to `ORIGINS`. Serve games over HTTPS on Baylel subdomains so the session cookie is same-site. Third-party embeds may need a separate authentication flow. Only trusted first-party games should be allowed to make credentialed requests.

The browser module [client/baylel-id.js](client/baylel-id.js) has no AFOR or framework dependencies. Copy it into the game's build. Register a game ID and protocol in [rules.mjs](rules.mjs) to use the current game profile and matchmaking API. Games with other progression rules can use the same identity routes and implement their own transfer policy in their own game object.

```js
import { baylelID } from "./baylel-id.js";

const id = baylelID({
  game: "afor",
  protocol: "48",
  origin: "https://match.baylel.games",
});
const { available, handle } = await id.refresh();
const profile = await id.request("profile");
```

- Call `refresh()` when opening a profile. Use `available` to decide whether to offer sign-in. Call `signIn(abortSignal)` directly in the button handler so the browser can open the popup. Use `signOut()` to revoke this browser session across games. Reload the profile after a change.
- Use `previewLink()` after login. If there is a guest, show both saves. Pass the original review to `linkGuest(review)` only after explicit confirmation. Refresh the preview if the error has `changed` set.
- Call `request(op, args)` for game actions. The default guest key is `<game>.anonymous.v1`, preserving existing AFOR guests. Override `guestKey` for games with an existing storage key. Render user fields as text.
- The identity routes are credentialed POSTs to `/id/session`, `/id/discord/start` and `/id/logout` plus the GET callback. The Worker resolves the session and derives an internal player key for each game. A non-secret session tag in `X-Baylel-Session` pins requests to the signed-in profile. The tag alone cannot authenticate a player. Only the two link operations send the guest bearer and session tag together.

## Security and operations

Discord sign-in requests only `identify`, with S256 PKCE, a single-use state and a five-minute browser-bound flow. The Worker checks Discord's current user and discards the provider tokens. The shared directory maps a digest of Discord's immutable user ID to an internal account key. Sessions store a digest of the random session credential, the Discord username, a tag and an expiry. Production cookies are host-only, Secure, HttpOnly and SameSite=Lax. Sessions expire after 30 days or on logout. Each game stores its own profile and a digest of any retired guest key.

The login start route limits attempts to 12 per minute per hashed network address at a Cloudflare location. IP addresses do not identify players. Signed-in game requests use an extra directory lookup to check revocation. Include these Durable Object calls in capacity estimates. A single directory serves the current small deployment. Load-test it before a wider launch. The game still uses peer-agreed results for casual progression. Linking does not validate gameplay against cheating.

Run `npm test` from this directory. The identity tests cover cross-game isolation, replay and CSRF checks, cookie flags, logout, guest access, link conflicts and duplicate claims. The test provider and second game exist only in the local test harness.

// The Worker handles party membership and seat reservation. Gameplay stays
// on the engine's ordered iroh connections, including mixed human/bot teams.
import { baylelID } from "./baylel-id.js?v=id1";
const $ = id => document.getElementById("q-" + id);
const local = ["127.0.0.1", "localhost"].includes(location.hostname);
const id = baylelID({game:"afor",protocol:"45",
  origin:local ? "http://" + location.hostname + ":8787" : "https://match.baylel.games"});
const {request} = id;
const labels = {arena: "Arena 1v1", gates2: "Twin Gates 2v2", gates3: "Twin Gates 3v3"};
const sizes = {arena: 1, gates2: 2, gates3: 3};
const defaultName = "Fighter" + crypto.randomUUID().slice(0,4);

export function matchmaking(start, startSolo) {
  const dialog = document.getElementById("quick");
  const title = document.getElementById("queue-title");
  const modes = [...dialog.querySelectorAll("[data-queue]")];
  let roster, mode, state, timer, started, cancel, epoch = 0, back, outcome;
  let chain = Promise.resolve();
  let errors = 0;

  function errorMessage(e) {
    return e instanceof TypeError || e.name === "TimeoutError" ?
      "Matchmaking is unavailable. Try again shortly." : e.message;
  }
  function status(text) { $("status").textContent = text; }
  let account = {}, preview, signingIn, profileReady = false;
  function showIdentity() {
    const signed = !!account.handle;
    const unavailable = local ? "Discord isn’t configured locally" : "Discord sign-in unavailable";
    $("who").textContent = signed ? "@" + account.handle :
      account.available === undefined ? "Checking sign-in…" :
      !account.available ? "Guest · " + unavailable :
      state?.party ? "Guest · Leave the party to sign in" : "Guest · This browser";
    $("signin").hidden = signed || !!signingIn;
    $("signin").disabled = !account.available || !!state?.party || $("action").disabled;
    $("signout").hidden = !signed || !!state?.party;
    $("review").hidden = !signed || !preview?.guest || !!state?.party;
  }
  async function loadIdentity() {
    account = await id.refresh();
    preview = account.handle ? await id.previewLink() : null;
    showIdentity();
  }
  function review() {
    const {guest,account:current} = preview;
    const finalLevel = guest.level + (current?.level || 1) - 1;
    $("source").textContent = guest.name + " · Lv " + guest.level;
    $("target").textContent = "@" + account.handle + (current ? " · " + current.name + " · Lv " + current.level : " · New profile");
    $("result").textContent = (current
      ? "Combine completed matches. " + current.name + " will be level " + finalLevel + "."
      : "Keep " + guest.name + " at level " + finalLevel + " with the same fighter.") +
      " This permanently moves this guest save to Baylel ID.";
    $("transfer").showModal();
  }
  $("review").onclick = review;
  $("later").onclick = () => $("transfer").close();
  $("confirm").onclick = () => {
    $("transfer").close();
    changeAccount("link");
  };
  $("signin").onclick = () => changeAccount("login");
  $("signout").onclick = () => changeAccount("logout");
  $("cancel-login").onclick = () => signingIn?.abort();
  async function changeAccount(action) {
    if (state?.match || state?.party || state?.state === "queued" || $("action").disabled) return;
    pending(true);
    let linked = false;
    try {
      if (action === "login") {
        signingIn = new AbortController();
        $("cancel-login").hidden = false;
        $("cancel-login").disabled = false;
        $("signin").hidden = true;
        status("Finish signing in with Discord in the other window.");
        await id.signIn(signingIn.signal);
      } else if (action === "logout") await id.signOut();
      else linked = (await id.linkGuest(preview)).linked;
      profileReady = false;
      await loadIdentity();
      const profile = await request("profile");
      $("name").value = defaultName;
      apply(profile,"profile");
      if (profile.me) $("hero").value = profile.me.hero;
      if (!profile.match && !profile.party && profile.state !== "queued") {
        if (linked) status("Progress linked · Level " + profile.me.level);
        else if (action === "login" && preview?.guest) review();
        else status(action === "logout" ? "Signed out · Playing as guest" : "Signed in with Discord");
      }
    } catch (e) {
      if (e.changed) {
        preview = await id.previewLink().catch(() => null);
        if (preview?.guest) review();
      }
      status(e.name === "AbortError" ? "Sign-in cancelled." : errorMessage(e));
    } finally {
      signingIn = null;
      $("cancel-login").hidden = true;
      showIdentity();
      pending(false);
    }
  }
  function modeHint() {
    for (const b of modes) {
      b.setAttribute("aria-pressed", String(mode === b.dataset.queue));
      b.disabled = sizes[b.dataset.queue] < (state?.members?.length || 1) || state?.leader === false;
    }
    $("solo").hidden = mode === "arena" || !!state?.party || !!state?.match || state?.state === "queued";
    $("solo").textContent = "Play " + sizes[mode] + "v" + sizes[mode] + " solo vs bots";
    $("hint").textContent = mode === "arena" ? "Solo queue · Two human players" :
      "Friends stay together · With 2+ players, bots fill open seats after 20s.";
  }
  for (const button of modes) button.onclick = () => { mode = button.dataset.queue; modeHint(); };
  function row(player, you = false) {
    const line = document.createElement("div");
    const who = document.createElement("strong"), hero = document.createElement("span");
    who.textContent = player.bot ? "BOT" : player.name + " · Lv " + player.level + (you ? " · You" : "");
    hero.textContent = roster[player.hero].name;
    line.append(who,hero);
    return line;
  }
  function show(s) {
    showIdentity();
    const queued = s.state === "queued";
    title.textContent = queued ? "Searching · " + labels[s.mode] : "Find a match";
    $("setup").hidden = queued;
    $("party").hidden = !!s.party;
    $("save").hidden = s.leader === false;
    $("group").hidden = !s.party;
    $("leave").hidden = queued;
    $("copy").textContent = "Copy code · " + (s.party || "");
    $("members").replaceChildren(...(s.party ? s.members.map((p,i) => row(p,i === s.position)) : []));
    $("action").textContent = queued ? "Cancel search" : s.leader === false ? "Save fighter" : "Find match";
    $("level").textContent = "Lv " + (s.me?.level || 1);
    if (s.mode) mode = s.mode;
    if (s.members?.length > sizes[mode]) mode = s.members.length > 2 ? "gates3" : "gates2";
    modeHint();
    if (queued) {
      const remaining = Math.max(0,20-s.waited);
      const fill = s.waiting < 2 ? " · Waiting for a second player" :
        remaining ? " · Bot fill in " + remaining + "s" : "";
      status(s.waiting + " searching · " + s.waited + "s" + (mode === "arena" ? "" : fill));
    } else status(s.leader === false ? "Party leader starts the search." : "");
  }
  function panel(s) {
    dialog.close();
    $("overlay").hidden = false;
    $("panel").hidden = false;
    $("title").textContent = labels[s.mode];
    $("message").textContent = "Connecting players…";
    $("return").hidden = false;
    $("return").disabled = false;
    $("return").textContent = "Cancel";
    showTeams(s);
  }
  function showTeams(s, board) {
    const teams = [0,1].map(index => {
      const side = index ^ (s.seat & 1);
      const group = document.createElement("div");
      const heading = document.createElement("h3");
      heading.textContent = index === 0 ? "Your team" : "Rivals";
      if (board) {
        const [kills, deaths] = board.teams[side];
        heading.textContent += " · " + kills + " K / " + deaths + " D";
      }
      group.append(heading);
      s.players.forEach((p,i) => {
        if ((i & 1) !== side) return;
        const stats = board?.players[i];
        const line = row(stats ? { ...p, hero: stats.hero } : p, i === s.seat);
        if (stats) line.lastChild.textContent += " · " + stats.kills + " K / " + stats.deaths + " D";
        group.append(line);
      });
      return group;
    });
    $("roster").replaceChildren(...teams);
  }
  function schedule() {
    clearTimeout(timer);
    if (!state || (!dialog.open && $("overlay").hidden) || state.state === "done") return;
    if (state.state === "idle" && !state.party) return;
    timer = setTimeout(() => send("poll"), state.state === "playing" ? 12000 : 1600);
  }
  function stop(text) {
    ++epoch;
    clearTimeout(timer);
    // Finish releasing the previous reservation before loading the profile again.
    const previous = state;
    if (previous?.match || previous?.state === "queued") {
      chain = chain.then(() => previous.match
        ? request("exit", {match:previous.match}) : request("cancel")).catch(() => {});
    }
    state = null;
    dialog.close();
    $("overlay").hidden = true;
    if (started) cancel = true;
    started = false;
    if (text) {
      const box = document.getElementById("status");
      box.textContent = text;
      setTimeout(() => { if (box.textContent === text) box.textContent = ""; }, 6000);
    }
  }
  function apply(s, op) {
    const old = state;
    state = s;
    if (op === "profile") profileReady = true;
    if (!s.match) {
      if (preview && s.me) preview.account = s.me;
      if (old?.match) { stop("Match closed. Find another match when ready."); return; }
      if (s.state === "new") { show(s); return; }
      if (op === "profile" && s.me) {
        $("name").value = s.me.name;
        if (s.party || s.state === "queued") $("hero").value = s.me.hero;
      }
      show(s);
    } else {
      if (!old?.match) panel(s);
      if (!started && ["playing","reporting","done"].includes(s.state)) {
        // A refresh loses the in-memory peer connection.
        $("message").textContent = s.state === "done" ? "Match complete · Level " + s.level : "The previous session is no longer connected.";
        $("return").textContent = "Back to matchmaking";
        return;
      }
      if (s.state === "connect" && !started) {
        started = true;
        start(s.lineup);
      } else if (s.state === "done") {
        $("message").textContent = s.credit ? "Match complete · Level " + s.level : "Results disagreed · No level awarded";
        $("return").disabled = false;
      }
    }
    schedule();
  }

  // Serialise poll/offer/cancel to avoid applying a stale queue response
  // after a newer action. The generation also invalidates a closed dialog.
  function pending(value) {
    $("close").disabled = value;
    $("signin").disabled = value || !profileReady || !account.available || !!state?.party;
    $("solo").disabled = value;
    for (const key of ["action", "create", "join", "leave", "save", "signout", "review", "name", "hero"]) {
      $(key).disabled = value || !profileReady;
    }
  }
  function send(op, data = {}) {
    const serial = epoch;
    clearTimeout(timer);
    chain = chain.then(async () => {
      if (epoch !== serial) return;
      const match = state?.match;
      const interactive = !["poll","play","offer","finish"].includes(op);
      if (interactive) pending(true);
      try {
        if (op === "profile") await loadIdentity();
        if (["queue","join","create","save"].includes(op)) {
          const s = await request("save", {hero:Number($("hero").value),name:$("name").value.trim()});
          if (epoch !== serial) return;
          if (op === "save") { apply(s,op); status("Profile saved"); return; }
        }
        let s;
        for (let attempt=0; ; ++attempt) {
          try { s = await request(op,{match,...data}); break; }
          catch (e) {
            if (attempt || !["play","offer","finish"].includes(op)) throw e;
          }
        }
        if (serial !== epoch) return;
        errors = 0;
        apply(s,op);
      } catch (e) {
        if (serial !== epoch) return;
        const text = errorMessage(e);
        if (op === "poll" && ++errors < 3) { schedule(); return; }
        if (match) { stop(text); return; }
        if (op === "profile" && account.available === undefined) {
          $("who").textContent = "Sign-in service unavailable";
        }
        status(text);
        if (op !== "poll") schedule();
      } finally {
        if (interactive && serial === epoch) pending(false);
      }
    });
  }
  function open(heroes, hero, twin, party) {
    if (dialog.open || started) return;
    ++epoch;
    account = {}; preview = null; profileReady = false;
    state = null; cancel = false; outcome = null; errors = 0;
    roster = heroes;
    mode = party || twin ? "gates2" : "arena";
    $("hero").replaceChildren(...heroes.map((h,i) => new Option(h.name,i)));
    $("hero").value = hero;
    $("name").value = defaultName;
    $("code").value = "";
    pending(true);
    show({});
    dialog.showModal();
    send("profile");
  }
  $("solo").onclick = () => {
    if (mode === "arena" || state?.party || state?.match || state?.state === "queued") return;
    const hero = Number($("hero").value);
    stop();
    startSolo(hero, sizes[mode]);
  };
  $("action").onclick = () => {
    if (state?.state === "queued") send("cancel");
    else if (state?.leader === false) send("save");
    else send("queue",{mode});
  };
  $("save").onclick = () => send("save");
  $("join").onclick = () => send("join", {code:$("code").value.trim().toUpperCase()});
  $("create").onclick = () => send("create");
  $("copy").onclick = async () => {
    try { await navigator.clipboard.writeText(state.party); status("Party code copied"); }
    catch { status("Share the code shown above."); }
  };
  $("leave").onclick = () => send("leave");
  const close = () => {
    if (signingIn) { signingIn.abort(); return; }
    if ($("close").disabled) return;
    if (state?.state === "queued") { send("cancel"); return; }
    if (state?.party) { status("Leave the party first, or stay to play with friends."); return; }
    stop();
  };
  $("close").onclick = close;
  dialog.oncancel = e => { e.preventDefault(); close(); };
  $("return").onclick = () => {
    back = !!state?.match;
    stop();
    if (!cancel) returned();
  };
  function returned() {
    if (back) {
      back = false;
      const previous = mode;
      open(roster, Number($("hero").value), mode !== "arena", false);
      mode = previous;
      modeHint();
    }
  }
  window.addEventListener("pagehide", () => {
    if (state?.match) request("exit",{match:state.match},true).catch(() => {});
    else if (state?.party || state?.mode) request("leave",{},true).catch(() => {});
  });
  function event(kind, value) {
    if (kind === "left" || kind === "error") { stop(kind === "error" ? value : ""); return; }
    if (!state?.match) return;
    if (kind === "code") send("offer",{code:value});
    if (kind === "playing") {
      $("panel").hidden = true;
      document.getElementById("game").focus({preventScroll:true});
      $("return").hidden = true;
      $("message").textContent = "Press F9 to leave the match.";
      send("play");
    }
    if (kind === "finished" && outcome === null) {
      outcome = Number(value);
      $("title").textContent = outcome === 2 ? "Draw" : outcome === (state.seat & 1) ? "Victory" : "Defeat";
      $("message").textContent = "Confirming result…";
      $("panel").hidden = false;
      $("return").hidden = false;
      $("return").disabled = true;
      $("return").textContent = "Back to matchmaking";
      send("finish",{winner:outcome});
    }
  }
  return {
    open, event, returned, busy: () => dialog.open || !$("overlay").hidden,
    players(board) {
      if (!state?.match) return;
      if (board) showTeams(state, board);
      return state.players;
    },
    takeCancel() { const value = !!cancel; cancel = false; return value; },
  };
}

// The Worker handles party membership and seat reservation. Gameplay stays
// on the engine's ordered iroh connections, including mixed human/bot teams.
import { baylelID } from "./baylel-id.js?v=id1";
const $ = id => document.getElementById("q-" + id);
const local = ["127.0.0.1", "localhost"].includes(location.hostname);
const id = baylelID({game:"afor",protocol:"48",
  origin:local ? "http://" + location.hostname + ":8787" : "https://match.baylel.games"});
const {request} = id;
const labels = {arena: "Arena 1v1", gates2: "Twin Gates 2v2", gates3: "Twin Gates 3v3"};
const sizes = {arena: 1, gates2: 2, gates3: 3};
const defaultName = "Fighter" + crypto.randomUUID().slice(0,4);

export function matchmaking(start, startSolo, portraitURL) {
  const dialog = document.getElementById("quick");
  const title = document.getElementById("queue-title");
  const modes = [...dialog.querySelectorAll("[data-queue]")];
  let roster, mode, state, timer, started, cancel, epoch = 0, back, outcome;
  let chain = Promise.resolve();
  let errors = 0, selected, initial, displayName, loading, memberKey;
  let noticeTimer;

  function errorMessage(e) {
    return e instanceof TypeError || e.name === "TimeoutError" ?
      "Matchmaking is unavailable. Try again shortly." : e.message;
  }
  function status(text, persistent = false) {
    clearTimeout(noticeTimer);
    $("status").textContent = text;
    if (text && !persistent) noticeTimer = setTimeout(() => { $("status").textContent = ""; }, 4800);
  }
  let account = {}, preview, signingIn, profileReady = false;
  function showIdentity() {
    const signed = !!account.handle;
    const unavailable = local ? "Discord isn’t configured locally" : "Discord sign-in unavailable";
    $("who").textContent = signed ? "@" + account.handle :
      account.available === undefined ? (loading ? "Checking sign-in…" : "Service unavailable") :
      state?.party ? "Guest · Leave the party to sign in" :
      !account.available ? "Guest · " + unavailable : "Guest · This browser";
  }
  async function loadIdentity() {
    account = await id.refresh();
    preview = account.handle ? await id.previewLink() : null;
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
    if (state?.match || state?.party || state?.state === "queued" || loading || !profileReady) return;
    pending(true);
    let linked = false;
    try {
      if (action === "login") {
        signingIn = new AbortController();
        $("cancel-login").hidden = false;
        $("cancel-login").disabled = false;
        $("signin").hidden = true;
        status("Finish signing in with Discord in the other window.", true);
        await id.signIn(signingIn.signal);
      } else if (action === "logout") await id.signOut();
      else linked = (await id.linkGuest(preview)).linked;
      profileReady = false;
      await loadIdentity();
      const profile = await request("profile");
      apply(profile,"profile","profile");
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
      pending(false);
    }
  }
  function portrait(el, index) {
    const art = portraitURL(index);
    el.style.backgroundImage = art ? 'url("' + art + '")' : "";
    el.style.backgroundSize = art ? "100% auto" : "";
    el.style.backgroundPositionX = art ? "center" : (100 * index / 6) + "%";
  }
  function picker() {
    const group = $("hero");
    group.replaceChildren(...roster.map((_, i) => {
      const button = document.createElement("button");
      button.className = "q-avatar";
      button.dataset.hero = i;
      portrait(button, i);
      button.onclick = () => {
        selected = i;
        status("");
        show();
      };
      return button;
    }));
    group.onkeydown = e => {
      const delta = {ArrowLeft:-1, ArrowRight:1, ArrowDown:6, ArrowUp:-6}[e.key];
      if (!delta) return;
      e.preventDefault();
      const next = group.children[(Number(e.target.dataset.hero) + delta + roster.length) % roster.length];
      next.click();
      next.focus();
    };
  }
  function playerRow(player, you = false, captain = false) {
    const row = document.createElement("div");
    const avatar = document.createElement("span");
    avatar.className = "q-avatar";
    portrait(avatar, player.hero);
    const name = document.createElement("strong");
    name.textContent = player.bot ? "Bot" : player.name;
    const tag = document.createElement("small");
    tag.textContent = player.bot ? "" : "Lv " + player.level + (you ? " · You" : "");
    const hero = document.createElement("span");
    hero.textContent = roster[player.hero].name;
    if (captain) {
      const crown = document.createElementNS("http://www.w3.org/2000/svg", "svg");
      const glyph = document.createElementNS(crown.namespaceURI, "use");
      glyph.setAttribute("href","#i-crown");
      crown.append(glyph);
      crown.setAttribute("class","pixel");
      crown.setAttribute("aria-label","Party leader");
      name.prepend(crown);
    }
    row.append(avatar,name,tag,hero);
    return row;
  }
  function invite(open) {
    $("invite").hidden = !open;
    $("party").hidden = open || !!state?.party;
    $("enter").setAttribute("aria-expanded", String(open));
    if (open) $("code").focus();
  }
  function editName(open) {
    $("editor").hidden = !open;
    $("edit").hidden = open;
    if (open) $("name").select();
    else $("name").value = displayName;
  }
  function show() {
    const s = state || {};
    const queued = s.state === "queued";
    const follower = s.leader === false;
    const party = !!s.party;
    const members = s.members || [];
    const size = members.length || 1;
    const locked = loading || !profileReady || queued;
    const dirty = selected !== s.me?.hero || !$("editor").hidden;
    const otherPicks = members.filter((_,i) => i !== s.position).map(p => p.hero);
    const duplicate = new Set([selected,...otherPicks]).size < size;
    const editing = !$("editor").hidden;
    const offline = !loading && (!profileReady || errors >= 3);
    const fighter = roster[selected];
    if (s.mode) mode = s.mode;
    if (size > sizes[mode]) mode = size > 2 ? "gates3" : "gates2";
    title.textContent = queued ? "Searching · " + s.waited + "s" : party ? "Party lobby" : "Battle lobby";
    dialog.classList.toggle("q-queued",queued);
    $("close").disabled = loading;
    $("back").textContent = queued ? "Cancel" : "Back";
    $("team-title").textContent = queued && !party ? "Matchmaking" : "Your party";
    $("player").textContent = displayName;
    $("level").textContent = "Lv " + (s.me?.level || 1);
    $("fighter").textContent = fighter.name;
    $("type").textContent = fighter.type;
    $("hp").textContent = fighter.hp + " HP";
    portrait($("face"), selected);
    for (const [i, button] of [...$("hero").children].entries()) {
      button.disabled = locked && !offline;
      button.setAttribute("aria-pressed", String(selected === i));
      button.tabIndex = selected === i ? 0 : -1;
      const taken = otherPicks.includes(i);
      button.classList.toggle("taken", taken);
      button.setAttribute("aria-label", roster[i].name + (taken ? " · Teammate pick" : ""));
    }
    for (const b of modes) {
      b.setAttribute("aria-pressed", String(mode === b.dataset.queue && (!follower || queued)));
      b.disabled = loading || queued || follower || sizes[b.dataset.queue] < size;
      b.classList.toggle("q-eligible", follower && !queued && sizes[b.dataset.queue] >= size);
    }
    for (const key of ["create","enter","join","code","leave","save","review","signout","name","edit","apply"]) {
      $(key).disabled = locked;
    }
    $("save").hidden = queued || follower || editing || selected === (s.me?.hero ?? initial);
    $("signin").disabled = locked || party || !account.available;
    $("signout").hidden = !account.handle || party || queued;
    $("review").hidden = !account.handle || !preview?.guest || party || queued;
    $("signin").hidden = !!account.handle || !!signingIn || party || queued;
    $("copy").hidden = !party;
    $("party-code").textContent = s.party || "";
    $("leave").hidden = !party || queued;
    if (party || queued) invite(false);
    $("party").hidden = party || queued || !$("invite").hidden;
    $("count").textContent = party ? size + "/3" : "";
    const key = JSON.stringify([s.party, s.position, members, queued]);
    if (key !== memberKey) {
      const rows = party ? members.map((p,i) => playerRow(p,i === s.position,i === 0)) : [];
      if (party && size < 3 && !queued) {
        const empty = document.createElement("button");
        empty.className = "q-open";
        empty.textContent = "+  Invite a friend";
        empty.onclick = copyCode;
        rows.push(empty);
      }
      $("members").replaceChildren(...rows);
      memberKey = key;
    }
    const solo = !party && !queued && mode !== "arena";
    $("solo").hidden = !solo;
    $("solo").disabled = loading;
    $("solo-label").textContent = sizes[mode] + "v" + sizes[mode] + " vs bots";
    $("action").disabled = loading || (!offline && !queued && (follower ? !dirty : duplicate));
    $("action").classList.toggle("q-wait", follower && !dirty && !queued && !offline);
    $("action-label").textContent = offline ? "Retry connection" : queued ? "Cancel search" :
      follower ? (dirty ? "Save changes" : "Waiting for leader") : "Find match";
    $("hint").textContent = queued ? (s.waiting + " searching · " + labels[mode] +
      (mode === "arena" ? "" : s.waiting < 2 ? " · Waiting for a rival" :
      " · Bots in " + Math.max(0,20-s.waited) + "s")) :
      duplicate ? "Teammates need different fighters. Choose another portrait." :
      follower ? (dirty ? "Save your pick to update the party." : "Your leader chooses the mode and starts the search.") :
      mode === "arena" ? "One fighter against one rival. No bots." :
      "With 2+ players, bots fill open slots after 20s.";
    $("hint").classList.toggle("q-warning",duplicate && !queued);
    $("hint").classList.toggle("q-priority",duplicate && !queued && !editing);
    showIdentity();
  }
  for (const button of modes) button.onclick = () => {
    mode = button.dataset.queue;
    status("");
    show();
  };
  function panel(s) {
    dialog.close();
    $("overlay").hidden = false;
    $("panel").hidden = false;
    $("main").hidden = true;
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
        const line = playerRow(stats ? { ...p, hero: stats.hero } : p, i === s.seat);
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
    if (!state.party && (state.state === "idle" || state.state === "new")) return;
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
  function apply(s, op, entry) {
    const old = state;
    state = s;
    if (op === "profile") profileReady = true;
    if (!s.match) {
      if (preview && s.me) preview.account = s.me;
      if (old?.match) { stop("Match closed. Find another match when ready."); return; }
      if (op === "profile" || op === "save" || s.state === "queued") {
        displayName = s.me?.name || defaultName;
        if (s.me && (entry !== "match" || s.party || s.state === "queued")) selected = s.me.hero;
        editName(false);
      }
      if (op !== "poll" || old?.state !== s.state) status("");
      show();
    } else {
      if (!old?.match) panel(s);
      if (!started && ["playing","reporting","done"].includes(s.state)) {
        // A refresh loses the in-memory peer connection.
        $("message").textContent = s.state === "done" ? "Match complete · Level " + s.level : "The previous session is no longer connected.";
        $("main").hidden = false;
        $("return").textContent = "Back to matchmaking";
        return;
      }
      if (s.state === "connect" && !started) {
        started = true;
        start(s.lineup);
      } else if (s.state === "done") {
        $("message").textContent = s.credit ? "Match complete · Level " + s.level : "Results disagreed · No level awarded";
        $("return").disabled = false;
        $("main").hidden = false;
      }
    }
    schedule();
  }

  // Serialise poll/offer/cancel to avoid applying a stale queue response
  // after a newer action. The generation also invalidates a closed dialog.
  function pending(value) {
    loading = value;
    if (!state?.match) show();
  }
  function send(op, data = {}, entry) {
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
          const s = await request("save", {hero:selected,name:$("name").value.trim()});
          if (epoch !== serial) return;
          errors = 0;
          apply(s,"save");
          if (op === "save") { status("Profile saved"); return; }
          clearTimeout(timer);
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
        apply(s,op,entry);
        // A shortcut first restores the account. Never create a second party,
        // queue or save on top of a reservation recovered by the profile read.
        if (op === "profile" && !s.party && !s.match && s.state !== "queued") {
          if (entry === "create") send("create");
          if (entry === "join") invite(true);
        }
      } catch (e) {
        if (serial !== epoch) return;
        const text = errorMessage(e);
        if (op === "poll" && ++errors < 3) { schedule(); return; }
        if (match) { stop(text); return; }
        status(text);
        if (op === "poll") show();
        else schedule();
      } finally {
        if (interactive && serial === epoch) {
          pending(false);
          if (entry === "join" && !$("invite").hidden) $("code").focus();
        }
      }
    });
  }
  function open(heroes, hero, twin, entry = "match") {
    if (dialog.open || started) return;
    ++epoch;
    account = {}; preview = null; profileReady = false;
    state = null; cancel = false; outcome = null; errors = 0;
    roster = heroes;
    selected = initial = hero;
    displayName = defaultName;
    mode = entry !== "match" || twin ? "gates2" : "arena";
    picker();
    invite(false);
    editName(false);
    $("code").value = "";
    status("");
    pending(true);
    dialog.showModal();
    dialog.scrollTop = 0;
    send("profile",{},entry);
  }
  $("solo").onclick = () => {
    if (mode === "arena" || state?.party || state?.match || state?.state === "queued") return;
    stop();
    startSolo(selected, sizes[mode]);
  };
  $("action").onclick = () => {
    if (!profileReady || errors >= 3) send("profile",{},"profile");
    else if (state?.state === "queued") send("cancel");
    else if (state?.leader === false) send("save");
    else send("queue",{mode});
  };
  $("edit").onclick = () => { editName(true); show(); };
  $("discard").onclick = () => { editName(false); show(); $("edit").focus(); };
  $("name").onkeydown = e => {
    if (e.key === "Enter" && !e.isComposing) $("apply").click();
  };
  $("apply").onclick = $("save").onclick = () => send("save");
  $("enter").onclick = () => invite(true);
  $("dismiss").onclick = () => { invite(false); $("enter").focus(); };
  $("code").onkeydown = e => {
    if (e.key === "Enter" && !e.isComposing) $("join").click();
  };
  $("join").onclick = () => {
    const code = $("code").value.trim().toUpperCase();
    if (!/^[0-9A-F]{10}$/.test(code)) {
      status("Enter the 10-character code from your party leader.");
      $("code").select();
      return;
    }
    send("join", {code});
  };
  $("create").onclick = () => send("create");
  async function copyCode() {
    try { await navigator.clipboard.writeText(state.party); status("Party code copied. Send it to a friend."); }
    catch { status("Share the code next to Your party."); }
  }
  $("copy").onclick = copyCode;
  $("leave").onclick = () => send("leave");
  const close = () => {
    if (signingIn) { signingIn.abort(); return; }
    if (loading) return;
    if (!$("editor").hidden) { $("discard").click(); return; }
    if (!$("invite").hidden) { $("dismiss").click(); return; }
    if (errors >= 3) { stop(); return; }
    if (state?.state === "queued") { send("cancel"); return; }
    if (state?.party) {
      $("leave").focus();
      status("Leave the party to return to the menu.");
      return;
    }
    stop();
  };
  $("close").onclick = close;
  dialog.oncancel = e => { e.preventDefault(); close(); };
  // Keep the result submission alive until the server has settled the match.
  $("main").onclick = () => {
    back = false;
    stop();
  };
  window.addEventListener("keydown", e => {
    if (e.code !== "F9" || e.repeat || $("overlay").hidden || $("panel").hidden || $("main").hidden) return;
    e.preventDefault();
    e.stopPropagation();
    $("main").click();
  }, true);
  $("return").onclick = () => {
    back = !!state?.match;
    stop();
    if (!cancel) returned();
  };
  function returned() {
    if (back) {
      back = false;
      const previous = mode;
      open(roster, selected, mode !== "arena");
      mode = previous;
      show();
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
      $("main").hidden = true;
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

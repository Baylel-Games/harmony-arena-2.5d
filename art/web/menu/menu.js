// Susuki advances the game, opens its own audio device and owns gameplay input.
// Keep page-local navigation out of the combat and network state.
import { matchmaking } from "./queue.js?v=lobby2-p48";
import { scoreboard } from "./scores.js?v=dengeli1";
const root = document.querySelector("#menu");
const canvas = document.querySelector("#game");
const find = (selector) => root.querySelector(selector);
const options = find("#options");
const reduced = matchMedia("(prefers-reduced-motion: reduce)");

// Position of each carved figure in the original square painting, in percent.
// Hero order is shared with the portrait sheet and the baked idle animations.
const statues = [
  [6.1, 25.6, 50.2, "#ffca6d"],
  [17.4, 18, 44.5, "#ff8847"],
  [32.2, 15.9, 39.7, "#d89aff"],
  [50.1, 10.9, 39.5, "#71dcff"],
  [68.1, 15.8, 39.6, "#c4e577"],
  [83.7, 18.4, 44.4, "#ffe691"],
  [94.5, 24.2, 49.5, "#98ea9f"],
];
// Later fighters have separate UI atlases. Their idle poses use the same
// numbered WebP files as the rest of the roster.
const atlases = [
  ["saya", "#ff8e72"],
  ["varek", "#ffb56e"],
  ["ghoul", "#79eaff"],
  ["boran", "#b28bff"],
  ["liora", "#ff93a5"],
].map(([name, color]) => ({ url: new URL("./" + name + ".png", import.meta.url), color }));
const letterKeys = ["N", "B", "L"];
const atlas = (i) => atlases[i - statues.length];
const portraitURL = i => atlas(i)?.url;
const scores = scoreboard(canvas, portraitURL);
const keys = ["LMB", "RMB", "C", "Q", "E", "R", "Shift", "Space"];
const fighters = find("#fighters-panel");
const abilities = find("#abilities-panel");
const guide = find(".guide");

let heroes, hero, bot, twin;
let solo = false;
let screen = "start";
let active = false,
  failed = false;
let pending = null,
  leaving = false;

// A fast sweep across the roster should only preview the most recent pick.
// A request to enter the game is final until Rust hands control back.
function send(intent, lineup) {
  if (!active || leaving) return;
  pending = JSON.stringify({ intent, hero, twin, bot, lineup });
  if (["play", "team2", "team", "quick", "audio", "trailer"].includes(intent)) {
    leaving = true;
    options.close();
    if (intent !== "audio") screen = "modes";
  }
}

function button(label, className, onClick) {
  const b = document.createElement("button");
  b.type = "button";
  b.className = className;
  b.setAttribute("aria-label", label);
  b.onclick = onClick;
  return b;
}

function idleURL(index) {
  const name = index + (reduced.matches ? "-still" : "") + ".webp";
  return new URL("./idle/" + name, import.meta.url);
}

function setIdle() {
  if (hero == null) return;
  find(".actor").style.backgroundImage = 'url("' + idleURL(hero) + '")';
}
reduced.addEventListener("change", setIdle);

function pulse(target, frames, duration) {
  if (!reduced.matches) target.animate(frames, { duration, easing: "ease-out" });
}

function awaken() {
  pulse(find(".column"), [{ opacity: 0 }, { opacity: 0.54, offset: 0.23 }, { opacity: 0.21 }], 520);
  pulse(find(".spirit"), [{ scale: ".25 1" }, { scale: "1.3 1.4", offset: 0.35 }, { scale: "1" }], 440);
  pulse(
    find(".hall .actor"),
    [{ opacity: 0, filter: "brightness(3)" }, { opacity: 1, filter: "brightness(1.4)", offset: 0.5 }, {}],
    340,
  );
}

// The guide is optional. Only request the selected fighter's stills when
// it is opened. Move names, bindings and advice follow the game's HUD order.
function renderGuide() {
  const fighter = heroes[hero];
  // abilities.png uses the same hero IDs and eight slots as the combat belt.
  // CSS background percentages position the last cell at 100%.
  guide.style.setProperty("--tile-y", hero / 11 * 100 + "%");
  find(".guide-hero").textContent = fighter.name;
  const template = find("#ability").content;
  guide.replaceChildren(
    ...fighter.moves.map((name, i) => {
      const entry = template.cloneNode(true);
      entry.querySelector(".glyph").style.setProperty("--tile-x", i / 7 * 100 + "%");
      const image = entry.querySelector("img");
      if (hero < statues.length) {
        image.src = new URL(`./attacks/${hero}-${i}.webp`, import.meta.url);
        image.alt = `${fighter.name} — ${name}`;
      } else {
        image.remove();
      }
      entry.querySelector(".binding").textContent = keys[i];
      entry.querySelector(".name").textContent = name;
      entry.querySelector(".desc").textContent = fighter.help[i];
      const stats = fighter.stats?.[i];
      if (stats) {
        entry.querySelector(".cooldown").hidden = false;
        entry.querySelector(".cooldown span").textContent = stats.cooldown;
        entry.querySelector(".skill-stats").hidden = false;
        entry.querySelector(".skill-range dd").textContent = stats.range;
        entry.querySelector(".skill-damage").hidden = !stats.damage;
        entry.querySelector(".skill-damage dd").textContent = stats.damage;
        entry.querySelector(".skill-effect").hidden = !stats.value;
        entry.querySelector(".skill-effect dt").textContent = stats.effect;
        entry.querySelector(".skill-effect dd").textContent = stats.value;
      }
      return entry;
    }),
  );
  guide.scrollTop = 0;
}

function showAbilities(open, notify = true) {
  if (fighters.hidden === open) return;
  abilities.hidden = !open;
  fighters.hidden = open;
  for (const tab of root.querySelectorAll('[role="tab"]')) {
    const selected = tab.id === (open ? "abilities-tab" : "fighters-tab");
    tab.setAttribute("aria-selected", selected);
    tab.tabIndex = selected ? 0 : -1;
  }
  if (open) renderGuide();
  if (notify) send(open ? "forward" : "back");
}

function choose(index, notify = true) {
  hero = (index + heroes.length) % heroes.length;
  const fighter = heroes[hero];
  root.style.setProperty("--tone", atlas(hero)?.color ?? statues[hero][3]);
  setIdle();
  find(".hero").textContent = fighter.name;
  find(".element").textContent = fighter.type;
  find(".hp").textContent = fighter.hp + " HP";
  Array.from(find(".faces").children).forEach((face, i) => face.setAttribute("aria-pressed", i === hero));
  if (!abilities.hidden) renderGuide();
  if (notify) {
    send("select");
    if (!fighters.hidden) awaken();
  }
}

function renderMode() {
  const map = twin ? "Twin Gates" : "Arena";
  const path = solo ? (twin ? "Vs bots" : "Practice") : "Online";
  find("#map").textContent = map;
  find("#mode").textContent = map + " / " + path;
  find("#bot").hidden = !(twin && solo);
  find("#bot").textContent = "Bot / " + heroes[bot].name;
  find(".bot-sizes").hidden = !(twin && solo);
  find(".forward").hidden = twin && solo;
  find(".forward span").textContent = solo ? "Practice" : "Find match";
  for (const choice of root.querySelectorAll("[data-path]")) {
    const selected = !!choice.closest(".siege") === twin && (choice.dataset.path === "solo") === solo;
    choice.classList.toggle("selected", selected);
  }
}

function selectPath(siege, local) {
  twin = siege;
  solo = local;
  renderMode();
}

const queue = matchmaking(lineup => {
  options.close();
  solo = false;
  twin = lineup.heroes.length > 2;
  choose(lineup.heroes[lineup.seat], false);
  send("quick", lineup);
}, (index, size) => {
  selectPath(true, true);
  choose(index, false);
  send(size === 2 ? "team2" : "team");
}, portraitURL);
function openParty(entry) {
  options.close();
  queue.open(heroes, hero, twin, entry);
}
find("#party-menu").onclick = find("#party-options").onclick = () => openParty("profile");
find("#party-create").onclick = () => openParty("create");
find("#party-join").onclick = () => openParty("join");
function launch() {
  if (solo) send("play");
  else queue.open(heroes, hero, twin);
}

function changeBot() {
  bot = (bot + 1) % heroes.length;
  renderMode();
  send("mode");
}

function renderStage() {
  for (const section of root.querySelectorAll(".stage")) section.hidden = section.dataset.key !== screen;
  root.focus({ preventScroll: true });
}

const previous = { hall: "modes", modes: "start" };
function go(next) {
  const back = next === previous[screen];
  screen = next;
  renderStage();
  send(back ? "back" : "forward");
  if (screen === "hall") awaken();
  else showAbilities(false, false);
}

for (const el of root.querySelectorAll("[data-go]")) el.onclick = () => go(el.dataset.go);
for (const el of root.querySelectorAll("[data-action]")) el.onclick = () => send(el.dataset.action);
find("#fighters-tab").onclick = () => showAbilities(false);
find("#abilities-tab").onclick = () => showAbilities(true);
find("#mode").onclick = find("#switch").onclick = () => {
  options.close();
  go("modes");
};
for (const choice of root.querySelectorAll("[data-path]")) {
  const siege = !!choice.closest(".siege");
  const local = choice.dataset.path === "solo";
  const highlight = () => {
    if (twin !== siege || solo !== local) selectPath(siege, local);
  };
  choice.onpointermove = highlight;
  choice.onfocus = highlight;
  choice.onclick = () => {
    highlight();
    go("hall");
  };
}
find(".forward").onclick = launch;
find("#bot").onclick = changeBot;
find("#more").onclick = () => {
  options.showModal();
  send("forward");
};
find("#close").onclick = () => {
  options.close();
  send("back");
};
options.oncancel = () => send("back");
options.onclick = (e) => {
  if (e.target !== options) return;
  const r = options.getBoundingClientRect();
  if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom)
    find("#close").click();
};

// A click on a map or portrait must not leave Enter bound to that control.
// Keyboard users can still activate focused controls in the dialog.
root.addEventListener("click", (event) => {
  if (event.detail && active && !options.open) root.focus({ preventScroll: true });
});

const shortcuts = { F10: "trailer", KeyM: "mute" };
document.addEventListener("keydown", (e) => {
  if (queue.busy() || !active || leaving || e.metaKey || e.altKey || e.ctrlKey || e.defaultPrevented) return;
  const code = e.code;
  const arrow = code === "ArrowLeft" || code === "ArrowRight";
  if (e.repeat && !arrow) {
    e.preventDefault();
    return;
  }
  if (shortcuts[code]) send(shortcuts[code]);
  else if (options.open) return;
  else if (code === "Escape") {
    if (screen === "start") send("audio");
    else if (screen === "hall" && !abilities.hidden) showAbilities(false);
    else go(previous[screen]);
  } else if (code === "Enter" || code === "NumpadEnter") {
    if (e.target.matches("button:focus-visible")) return;
    if (screen === "hall") launch();
    else go(screen === "start" ? "modes" : "hall");
  } else if (screen === "start") {
    if (code === "Space") go("modes");
    else return;
  } else if (screen === "modes") {
    if (arrow) selectPath(code === "ArrowRight", solo);
    else if (code === "ArrowUp" || code === "ArrowDown") selectPath(twin, code === "ArrowDown");
    else return;
    send("mode");
  } else if (arrow) choose(hero + (code === "ArrowLeft" ? -1 : 1));
  else if (/^(Digit[1-9]|F[1-6])$/.test(code)) choose(+code.at(-1) - 1);
  else if (code.startsWith("Key") && letterKeys.includes(code.slice(3))) choose(9 + letterKeys.indexOf(code.slice(3)));
  else if (code === "Tab" && !e.shiftKey) showAbilities(abilities.hidden);
  else if (code === "KeyY" && twin && solo) changeBot();
  else if (code === "KeyO") find("#more").click();
  else if (!abilities.hidden && ["ArrowUp", "ArrowDown", "PageUp", "PageDown"].includes(code)) {
    const by = code.startsWith("Page") ? guide.clientHeight : guide.firstElementChild.offsetHeight;
    guide.scrollBy(0, code.endsWith("Up") ? -by : by);
  } else return;
  if (!options.open) root.focus({ preventScroll: true });
  e.preventDefault();
});

// Anchors follow the square source art, even when the viewport crops its edges.
for (const [i, [x, y]] of [
  [10, 33.5],
  [26.6, 31],
  [57.5, 25],
  [59.1, 25],
  [60.2, 25],
  [69.3, 32.4],
  [29.5, 50.5],
  [33.5, 50],
  [72.3, 55.1],
  [75.2, 60],
  [19.9, 69.6],
  [80.5, 63.4],
].entries()) {
  const flame = document.createElement("i");
  flame.style.left = x + "%";
  flame.style.top = y + "%";
  flame.style.animationDelay = -i * 0.17 + "s";
  find(".torches").append(flame);
}
for (const section of root.querySelectorAll(".stage")) {
  const lights = document.createElement("div");
  lights.className = "motes";
  lights.setAttribute("aria-hidden", "true");
  for (let i = 0; i < 26; i++) {
    const spark = document.createElement("i");
    spark.style.left = ((i * 47 + 9) % 100) + "%";
    spark.style.top = 27 + ((i * 23) % 68) + "%";
    spark.style.animationDelay = -(i * 3.17) + "s";
    spark.style.animationDuration = 3 + (i % 6) + "s";
    lights.append(spark);
  }
  section.append(lights);
}

// Called by session/web_menu.rs. Never synthesize key or mouse events, and
// never let a hidden canvas receive a character pick as a combat action.
export const menu = {
  scores(json) {
    const board = json ? JSON.parse(json) : null;
    scores.update(board, heroes, queue.players(board));
  },
  quick: queue.event,
  quickCancel: queue.takeCancel,
  warmup() {
    // Fetch the remaining scene and poses alongside the much larger WASM
    // download, so a new selection doesn't briefly show an empty plinth.
    const scenes = ["hall", "faces", "court"].map(
      (name) => new URL("./" + name + ".webp", import.meta.url),
    );
    const poses = Array.from({length:statues.length + atlases.length}, (_, i) => idleURL(i));
    for (const url of [...scenes, ...poses, ...atlases.map(a => a.url)]) {
      const image = new Image();
      image.fetchPriority = "low";
      image.src = url;
    }
  },
  roster(json) {
    heroes = JSON.parse(json);
    heroes.forEach((fighter, i) => {
      const select = () => choose(i);
      const face = button(fighter.name, "portrait", select);
      face.title = fighter.name + " (" + (letterKeys[i - 9] ?? i + 1) + ")";
      find(".faces").append(face);
      const art = atlas(i);
      if (art) {
        face.style.setProperty("--faces", 'url("' + art.url + '")');
        face.classList.add("illustrated");
        return;
      }
      face.style.setProperty("--face", (100 * i) / (statues.length - 1) + "%");
      const plinth = button(fighter.name + " statue", "plinth", select);
      const left = i === 0 ? 0 : (statues[i][0] + statues[i - 1][0]) / 2;
      const right = i === statues.length - 1 ? 100 : (statues[i][0] + statues[i + 1][0]) / 2;
      plinth.style.width = right - left + "%";
      plinth.style.top = statues[i][1] - 5 + "cqw";
      plinth.style.height = statues[i][2] - statues[i][1] + 2 + "cqw";
      plinth.tabIndex = -1;
      find(".statues").append(plinth);
    });
  },
  present(show, selection, siege, opponent) {
    if (failed) return;
    active = show;
    leaving = false;
    pending = null;
    root.hidden = !active;
    canvas.inert = active;
    find("#load").hidden = true;
    find(".start .launch").hidden = false;
    if (!active) {
      if (hero == null) screen = "modes";
      if (screen === "modes") showAbilities(false, false);
      canvas.focus({ preventScroll: true });
      return;
    }
    bot = opponent;
    twin = siege;
    choose(selection, false);
    renderMode();
    renderStage();
    queue.returned();
  },
  take() {
    const cmd = pending;
    pending = null;
    return cmd;
  },
  failed() {
    failed = true;
    active = false;
    options.close();
    root.hidden = false;
    canvas.inert = true;
    screen = "start";
    renderStage();
    find("#load").hidden = false;
    find(".start .launch").hidden = true;
  },
};

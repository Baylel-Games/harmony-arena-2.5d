// Match statistics come from the simulation. The roster only supplies public
// names and account levels, using the same seat order as the game.
function node(tag, name, text) {
  const el = document.createElement(tag);
  el.className = name;
  if (text !== undefined) el.textContent = text;
  return el;
}

export function scoreboard(canvas, atlas) {
  const panel = document.getElementById("scores");
  const button = document.getElementById("q-toggle");
  const lobby = document.getElementById("q-panel");
  const overlay = document.getElementById("q-overlay");
  let held = false, pinned = false;

  function display() {
    panel.hidden = !(held || pinned);
    button.setAttribute("aria-expanded", String(!panel.hidden));
  }
  function dismiss() {
    held = pinned = false;
    display();
  }
  button.onclick = () => {
    pinned = !pinned;
    display();
    canvas.focus({ preventScroll: true });
  };
  window.addEventListener("keydown", event => {
    if (button.hidden || canvas.inert || (!overlay.hidden && !lobby.hidden) ||
        event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.code === "Tab") {
      if (!event.repeat) {
        held = true;
        pinned = false;
        display();
      }
    } else if (event.code === "Escape" && !panel.hidden) {
      dismiss();
    } else return;
    event.preventDefault();
    event.stopPropagation();
  }, true);
  window.addEventListener("keyup", event => {
    if (event.code !== "Tab" || !held) return;
    held = false;
    display();
    event.preventDefault();
    event.stopPropagation();
  }, true);
  window.addEventListener("blur", dismiss);

  function fighter(stats, hero, person, local) {
    const row = node("div", local ? "score-row local" : "score-row");
    const portrait = node("span", "score-face");
    const art = atlas(stats.hero);
    if (art) portrait.style.background = 'url("' + art + '") center top / 100% auto no-repeat';
    else portrait.style.backgroundPositionX = (100 * stats.hero / 6) + "%";
    const identity = node("div", "score-player");
    const name = stats.bot ? hero.name : person?.name || (local ? "You" : "Rival");
    const label = node("strong", "", name);
    if ((local && person) || stats.bot) label.append(" ", node("small", "", stats.bot ? "Bot" : "You"));
    identity.append(label);
    if (!stats.bot) {
      identity.append(node("span", "", hero.name + (person?.level ? " · Lv " + person.level : "")));
    }
    row.append(portrait, identity, node("b", "", stats.kills), node("b", "", stats.deaths));
    return row;
  }

  return {
    update(board, heroes, people) {
      button.hidden = !board;
      if (!board) {
        dismiss();
        panel.replaceChildren();
        return;
      }
      const mode = board.siege ? "Twin Gates" : "Arena";
      const size = board.players.length / 2;
      const title = node("header", "", mode + "  ·  " + size + "v" + size);
      const teams = [0, 1].map(index => {
        const side = index ^ (board.local & 1);
        const team = node("div", "score-team");
        const [kills, deaths] = board.teams[side];
        const head = node("div", "score-heading");
        head.append(node("h3", "", index === 0 ? "Your team" : "Rivals"));
        for (const [value, stat] of [[kills, "Kills"], [deaths, "Deaths"]]) {
          const cell = node("b", "", value);
          cell.append(node("small", "", stat));
          head.append(cell);
        }
        team.append(head);
        board.players.forEach((stats, seat) => {
          if ((seat & 1) === side) {
            team.append(fighter(stats, heroes[stats.hero], people?.[seat], seat === board.local));
          }
        });
        return team;
      });
      const body = node("div", "score-sheet");
      body.append(title, ...teams);
      panel.replaceChildren(body);
    },
  };
}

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

  // Align the DOM button with the other belt hints in picture pixels.
  // Susuki uses a 2x picture until the window falls below 640 by 360.
  function alignButton() {
    const scale = canvas.width >= 640 && canvas.height >= 360 ? 2 : 1;
    const wide = canvas.width >= 640 * scale && canvas.height >= 332 * scale;
    button.classList.toggle("belt", wide);
    if (wide) {
      button.style.setProperty("--unit", (scale * canvas.clientWidth / canvas.width) + "px");
    }
  }
  new MutationObserver(alignButton).observe(canvas, { attributeFilter: ["width", "height"] });
  window.addEventListener("resize", alignButton);
  alignButton();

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
    const name = node("strong", "", hero.name);
    const detail = node("span", "");
    const tag = local ? "You" : stats.bot ? "Bot" : person?.name || "Player";
    const player = node("span", !stats.bot && !local && person?.name ? "nickname" : "", tag);
    detail.append(player);
    if (local && person?.name) detail.append(node("span", "nickname", person.name));
    // In-match progression in Twin Gates, account level when playing Arena.
    const level = stats.level || (!stats.bot && person?.level);
    if (level) detail.append(node("span", "level", "Lv " + level));
    identity.append(name, detail);
    row.append(portrait, identity, node("b", "", stats.kills), node("b", "", stats.deaths));
    return row;
  }

  function clock(board) {
    if (!board.siege) return "Round " + board.round;
    const two = n => String(n).padStart(2, "0");
    return two(Math.floor(board.seconds / 60)) + ":" + two(board.seconds % 60);
  }

  let previous = "";
  return {
    update(board, heroes, people) {
      button.hidden = !board;
      if (!board) {
        dismiss();
        panel.replaceChildren();
        previous = "";
        return;
      }
      const signature = JSON.stringify([board.players, board.teams, board.siege, board.local, people]);
      if (previous === signature) {
        panel.querySelector("time").textContent = clock(board);
        return;
      }
      previous = signature;
      const mode = board.siege ? "Twin Gates" : "Arena";
      const size = board.players.length / 2;
      const ffa = !board.siege && size > 1;
      const title = node("header", "");
      title.append(node("span", "", ffa ? "FFA" : size + "v" + size),
        node("strong", "", mode), node("time", "", clock(board)));
      const teams = (ffa ? [0] : [0, 1]).map(index => {
        const side = index ^ (board.local & 1);
        const team = node("div", "score-team");
        const [kills, deaths] = board.teams[side];
        const head = node("div", "score-heading");
        head.append(node("h3", "", ffa ? "Fighters" : index === 0 ? "Your team" : "Rivals"));
        for (const [value, stat] of [[kills, "Kills"], [deaths, "Deaths"]]) {
          const cell = node("b", "", ffa ? "" : value);
          cell.append(node("small", "", stat));
          head.append(cell);
        }
        team.append(head);
        board.players.forEach((stats, seat) => {
          if (ffa || (seat & 1) === side) {
            team.append(fighter(stats, heroes[stats.hero], people?.[seat], seat === board.local));
          }
        });
        return team;
      });
      const body = node("div", ffa ? "score-sheet solo" : "score-sheet");
      const footer = node("footer", "");
      footer.append(node("kbd", "", "Tab"), "Scoreboard");
      body.append(title, ...teams, footer);
      panel.replaceChildren(body);
    },
  };
}

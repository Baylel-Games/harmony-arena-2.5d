// Run against the local compiled build. Requires Chrome, Playwright and
// network access. Creates one hidden, temporary Bridge room, never uploads.
import { createRequire } from "node:module";
import assert from "node:assert/strict";
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as wait } from "node:timers/promises";

const { chromium } = createRequire(import.meta.url)("playwright");
const root = fileURLToPath(new URL("../../out/playgama", import.meta.url));
const shots = path.join(root, "../pg-test");
fs.mkdirSync(shots, { recursive: true });
const types = { ".svg": "image/svg+xml", ".html": "text/html", ".js": "text/javascript", ".json": "application/json" };
const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://localhost").pathname;
  const file = path.join(root, name === "/" ? "index.html" : name);
  if (!file.startsWith(root + path.sep) || !fs.statSync(file, { throwIfNoEntry: false })?.isFile()) {
    res.writeHead(404).end();
    return;
  }
  res.writeHead(200, {
    "Content-Type": types[path.extname(file)] || "application/octet-stream",
    "Content-Length": fs.statSync(file).size,
  });
  fs.createReadStream(file).pipe(res);
});
const errors = [], sockets = new Set(), pages = [];
let browser, base;
async function snap(page, name) {
  await page.screenshot({ path: path.join(shots, name + ".png"), timeout: 5000 });
}
async function client(id) {
  const context = await browser.newContext({
    viewport: id === "square" ? { width: 640, height: 640 } : { width: 960, height: 540 },
  });
  await context.addInitScript(() => {
    const instantiate = WebAssembly.instantiate;
    WebAssembly.instantiate = async (...args) => {
      const result = await instantiate(...args);
      const memory = (result.instance ?? result).exports.memory;
      if (memory) window.gameMemory = memory;
      return result;
    };
  });
  const page = await context.newPage();
  pages.push(page);
  page.setDefaultTimeout(20000);
  page.on("pageerror", e => {
    if (!e.message.includes("Using exceptions for control flow")) {
      console.error(id, e.stack.slice(0, 360));
      errors.push(e.message);
    }
  });
  page.on("websocket", ws => {
    const host = new URL(ws.url()).hostname;
    sockets.add(host);
    console.log(id, "socket", host);
  });
  page.on("console", m => {
    if (m.type() === "error") console.log(id, m.text().slice(0, 180));
  });
  await page.goto(base, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.querySelector("#load").style.display === "none"
    || !document.querySelector("#retry").hidden, null, { timeout: 55000 });
  assert(await page.locator("#load").isHidden(), await page.locator("#what").textContent());
  console.log(id, await page.evaluate(async () => {
    const gpu = await navigator.gpu.requestAdapter();
    return [gpu.info.vendor, bridge.version, bridge.platform.id, aforPG.available(),
      "wasm MiB", Math.round(gameMemory.buffer.byteLength / 1048576)];
  }));
  await page.evaluate(() => {
    // Observe the wasm boundary without providing any synthetic room events.
    const { frame, send, poll } = aforPG;
    const obs = window.obs = { sent: 0, received: 0, gaps: 0, sequences: {}, ticks: 0 };
    aforPG.frame = (...args) => {
      [obs.play, obs.online, obs.menu, obs.typing] = args;
      obs.ticks++;
      frame(...args);
    };
    aforPG.send = (...args) => {
      if (args[2][0] === 2) obs.sent++;
      return send(...args);
    };
    aforPG.poll = handle => {
      const item = poll(handle);
      if (item) {
        const { Data, Error } = JSON.parse(item);
        if (Error) obs.error = Error;
        if (Data && Data[1][0] === 2) {
          const wire = Data[1], data = new DataView(new Uint8Array(wire).buffer);
          const key = data.getUint32(4, true) + "/" + wire[1];
          const seq = data.getUint32(8, true);
          if ((obs.sequences[key] ?? 0) !== seq) obs.gaps++;
          obs.sequences[key] = seq + 1;
          obs.received++;
        }
      }
      return item;
    };
  });
  await page.waitForFunction(() => obs.ticks > 5);
  // The SDK splash can still intercept clicks after the first wasm frame.
  await page.waitForFunction(() => document.elementFromPoint(10, 10)?.id === "game");
  await page.locator("#game").focus();
  await snap(page, id + "-start");
  return page;
}
async function main() {
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  base = "http://127.0.0.1:" + server.address().port + "/";
  browser = await chromium.launch({
    channel: "chrome", chromiumSandbox: true, headless: true,
    args: ["--enable-gpu", "--mute-audio", "--no-first-run", "--disable-background-networking",
      "--disable-background-timer-throttling", "--disable-renderer-backgrounding"],
  });
  if (process.argv.includes("--square")) {
    // Playgama checks the whole flow with pointer input at 640×640.
    const p = await client("square");
    const click = async (x, y) => {
      await p.mouse.click(x, y, { delay: 75 });
      await wait(250);
    };
    const menu = async open => p.waitForFunction(value => obs.menu === value, open);
    await click(572, 25);
    await menu(true);
    await click(520, 415);
    await menu(false);
    await click(492, 170);
    await click(165, 266);
    await p.waitForFunction(() => obs.play);
    await wait(3200);
    await click(308, 568);
    await p.mouse.move(350, 334);
    await snap(p, "square-playing");
    await click(69, 180);
    await menu(true);
    await snap(p, "square-paused");
    await click(520, 467);
    await menu(false);
    await click(68, 182);
    await menu(true);
    await click(120, 467);
    await p.waitForFunction(() => !obs.menu && !obs.play);
    assert.deepEqual(errors, []);
    console.log("PASS square menu, Twin Gates, pause, resume and return by mouse");
    return;
  }
  const host = await client("host");
  await host.keyboard.press("Escape");
  await wait(300);
  assert.equal(await host.evaluate(() => obs.menu), false);
  await host.keyboard.press("p");
  await host.waitForFunction(() => obs.menu);
  await host.keyboard.press("ArrowLeft");
  await host.waitForFunction(() => JSON.parse(aforPG.ha_load("afor-audio") || "{}").master === 95);
  assert.equal(await host.evaluate(async () => {
    await bridge.storage.flush();
    const [stored] = await bridge.storage.get(["afor-audio"]);
    return (typeof stored === "string" ? JSON.parse(stored) : stored).master;
  }), 95);
  await host.keyboard.press("p");
  await host.waitForFunction(() => !obs.menu);
  console.log("Menu, storage and reserved Escape passed");
  const guest = await client("guest");
  await host.keyboard.press("F7");
  await host.waitForFunction(() => bridge.multiplayer.isHost && bridge.multiplayer.roomId);
  await wait(650);
  const code = await host.evaluate(() => bridge.multiplayer.roomId);
  assert.match(code, /^[0-9A-Z]{8}$/);
  await host.mouse.click(292, 113);
  await wait(500);
  await snap(host, "host-room");
  await guest.keyboard.press("F8");
  await guest.waitForFunction(() => obs.typing);
  for (const c of code) await guest.keyboard.press(c.toLowerCase(), { delay: 50 });
  await guest.keyboard.press("Enter");
  await guest.waitForFunction(() => bridge.multiplayer.isInRoom);
  await host.waitForFunction(() => bridge.multiplayer.players.length === 2);
  await wait(1000);
  await host.keyboard.press("F2");
  await guest.keyboard.press("F6");
  await wait(700);
  await guest.keyboard.press("Enter");
  await wait(800);
  await snap(host, "host-ready");
  await host.keyboard.press("Enter");
  for (const p of pages) await p.waitForFunction(() => obs.play && obs.online && obs.received >= 45);
  console.log("Both clients in match");
  await wait(3000);
  await host.keyboard.down("d");
  await guest.keyboard.down("a");
  try { await wait(1100); } finally {
    await host.keyboard.up("d");
    await guest.keyboard.up("a");
  }
  await host.mouse.move(765, 270);
  await host.mouse.down();
  try { await wait(2300); } finally { await host.mouse.up(); }
  for (const [i, p] of pages.entries()) {
    await snap(p, i ? "guest-match" : "host-match");
    const obs = await p.evaluate(() => window.obs);
    console.log("P" + (i + 1), JSON.stringify(obs));
    assert(obs.play && obs.sent >= 120 && obs.received >= 120 && obs.gaps === 0 && !obs.error);
  }
  await host.keyboard.press("F8");
  for (const p of pages) await p.waitForFunction(() => !obs.play && bridge.multiplayer.isInRoom);
  await wait(600);
  await host.keyboard.press("Tab");
  await wait(750);
  await guest.keyboard.press("Enter");
  await wait(750);
  await host.keyboard.press("Enter");
  for (const p of pages) await p.waitForFunction(() => obs.play && Object.keys(obs.sequences).length >= 2);
  await host.keyboard.down("w");
  try { await wait(2600); } finally { await host.keyboard.up("w"); }
  for (const [i, p] of pages.entries()) {
    await snap(p, i ? "guest-gates" : "host-gates");
    const obs = await p.evaluate(() => window.obs);
    assert(obs.play && obs.gaps === 0 && !obs.error && Object.values(obs.sequences).at(-1) > 60);
    console.log("Twin Gates P" + (i + 1), JSON.stringify(obs.sequences));
  }
  await host.keyboard.press("F8");
  for (const p of pages) await p.waitForFunction(() => !obs.play && bridge.multiplayer.isInRoom);
  await guest.keyboard.press("F9");
  await host.waitForFunction(() => bridge.multiplayer.players.length === 1);
  await host.keyboard.press("F9");
  for (const p of pages) await p.waitForFunction(() => !bridge.multiplayer.isInRoom && !obs.online);
  assert(sockets.size && [...sockets].every(host => /(^|\.)playgama\.com$/.test(host)));
  assert.deepEqual(errors, []);
  console.log("PASS private room, ordered inputs, return, guest leave and cleanup");
}
try {
  await main();
} catch (e) {
  for (const [i, p] of pages.entries()) {
    console.log("failure", i, await p.evaluate(() => [window.obs, window.bridge?.multiplayer?.state,
      document.querySelector("#what")?.innerText]).catch(() => null));
    await snap(p, "failure" + i).catch(() => {});
  }
  throw e;
} finally {
  for (const p of pages) await p.evaluate(() => { if (bridge.multiplayer.isInRoom) bridge.multiplayer.leaveRoom(); }).catch(() => {});
  await browser?.close();
  server.close();
  server.closeAllConnections();
}

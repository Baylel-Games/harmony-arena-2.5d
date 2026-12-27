import { test } from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { setImmediate as tick } from "node:timers/promises";
import { initialize } from "./platform.js";

test("Bridge startup, volume, pause and natural break ads", async () => {
  const calls = [], writes = [];
  const canvas = { addEventListener() {}, focus() {} };
  globalThis.window = { addEventListener() {} };
  globalThis.document = { hidden: false, getElementById: () => ({}) };
  globalThis.requestAnimationFrame = fn => setImmediate(fn);
  const bridge = {
    async initialize() { calls.push("init"); },
    setGameLoadingProgress(n) { calls.push(n); },
    EVENT_NAME: { AUDIO_STATE_CHANGED: "audio", PAUSE_STATE_CHANGED: "pause", INTERSTITIAL_STATE_CHANGED: "ad" },
    platform: Object.assign(new EventEmitter(), {
      isAudioEnabled: false, isPaused: false, language: "en",
      async sendMessage(name) { calls.push(name); },
    }),
    advertisement: Object.assign(new EventEmitter(), {
      isInterstitialSupported: true,
      showInterstitial() { calls.push("interstitial"); },
    }),
    storage: {
      async get(keys) { assert.deepEqual(keys, ["afor-audio"]); return [{ master: 80 }]; },
      async set(keys, values) { writes.push([keys, values]); },
    },
  };
  const loader = await initialize(bridge, canvas);
  const pg = window.aforPG;
  loader.progress(0.5);
  loader.progress(1);
  pg.frame(false, false, false, false);
  await loader.ready;
  await tick();
  assert.deepEqual(calls, ["init", 0, 47, 95, 100, "game_ready"]);
  assert(pg.muted());
  bridge.platform.emit("audio", true);
  assert(!pg.muted());
  assert.equal(pg.ha_load("afor-audio"), '{"master":80}');
  pg.ha_store("afor-audio", '{"master":75}');
  pg.ha_store("afor-audio", '{"master":75}');
  await tick();
  assert.deepEqual(writes, [[["afor-audio"], ['{"master":75}']]]);
  pg.frame(true, true, false, false);
  pg.frame(false, true, false, false);
  pg.frame(false, false, false, false);
  assert(!calls.includes("interstitial"));
  pg.frame(true, false, false, false);
  bridge.platform.emit("pause", true);
  assert(pg.paused() && pg.muted());
  bridge.platform.emit("pause", false);
  assert(!pg.paused() && !pg.muted());
  pg.frame(false, false, false, false);
  assert.equal(calls.at(-1), "interstitial");
  assert(pg.paused() && pg.muted());
  bridge.advertisement.emit("ad", "failed");
  assert(!pg.paused() && !pg.muted());
  document.hidden = true;
  assert(pg.paused() && pg.muted());
  assert.equal(pg.ha_load("afor-audio"), '{"master":75}');
  assert.equal(calls.filter(v => v === "game_ready").length, 1);
});

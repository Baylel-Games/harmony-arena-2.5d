import { rooms } from "./rooms.js";

export async function initialize(bridge, canvas) {
  await bridge.initialize();
  const { platform, advertisement: ads, storage, EVENT_NAME: events } = bridge;
  const network = rooms(bridge);
  const language = platform.language?.split("-")[0];
  const copy = {
    en: ["Room code copied", "Share the room code on screen.", "Clipboard unavailable. Type the room code.", "Audio settings could not be saved."],
    tr: ["Oda kodu kopyalandı", "Ekrandaki oda kodunu paylaş.", "Panoya erişilemiyor. Oda kodunu yaz.", "Ses ayarları kaydedilemedi."],
  };
  const [copied, share, clipboardError, saveError] = copy[language] || copy.en;
  const values = new Map();
  const key = "afor-audio";
  // AFOR stores only mixer settings. The synchronous wasm API reads the
  // prefetched value and writes through to Bridge when a slider is released.
  try {
    const [saved] = await storage.get([key], false);
    if (saved != null) values.set(key, typeof saved === "string" ? saved : JSON.stringify(saved));
  } catch { /* use game defaults when storage is disabled */ }

  let noticeTimer;
  function notice(message) {
    const el = document.getElementById("status");
    el.textContent = message;
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => { el.textContent = ""; }, 3500);
  }
  const message = type => platform.sendMessage(type).catch(() => {});
  let audio = platform.isAudioEnabled !== false;
  let suspended = Boolean(platform.isPaused), ad = false, editing = false;
  const paused = () => suspended || document.hidden || ad;
  const muted = () => !audio || paused();
  platform.on(events.AUDIO_STATE_CHANGED, enabled => { audio = enabled; });
  platform.on(events.PAUSE_STATE_CHANGED, value => { suspended = value; });
  ads.on(events.INTERSTITIAL_STATE_CHANGED, state => {
    ad = state === "loading" || state === "opened";
    if (!ad && !document.hidden) canvas.focus();
  });
  function interstitial() {
    if (paused() || !ads.isInterstitialSupported) return;
    ad = true;
    try { ads.showInterstitial(); } catch { ad = false; }
  }

  // Escape belongs to the portal. P opens AFOR's menu, except while typing a
  // room code. Keep the synthetic back key inside the game canvas.
  const back = event => {
    if (event.code === "Escape" && event.isTrusted) {
      event.stopImmediatePropagation();
    } else if (event.code === "KeyP" && !editing && !event.ctrlKey && !event.metaKey && !event.altKey) {
      event.stopImmediatePropagation();
      if (!event.repeat) canvas.dispatchEvent(new KeyboardEvent(event.type, {
        code: "Escape", key: "Escape", bubbles: true, cancelable: true,
      }));
    }
  };
  window.addEventListener("keydown", back, true);
  window.addEventListener("keyup", back, true);
  canvas.addEventListener("contextmenu", e => e.preventDefault());
  let percent = -1;
  function progress(fraction) {
    const next = Math.min(95, Math.floor(fraction * 95));
    if (next > percent) bridge.setGameLoadingProgress(percent = next);
  }
  progress(0);
  let resolveReady;
  const ready = new Promise(resolve => { resolveReady = resolve; });
  let first = true, live = false, lastSolo = false;
  function frame(playing, online, menu, typing) {
    editing = typing;
    if (first) {
      first = false;
      requestAnimationFrame(() => {
        bridge.setGameLoadingProgress(percent = 100);
        resolveReady();
        requestAnimationFrame(() => message("game_ready"));
      });
    }
    const active = playing && !paused() && (!menu || online);
    if (active !== live) {
      live = active;
      message(active ? "gameplay_started" : "gameplay_stopped");
    }
    // Never interrupt a round, a lobby or a network match with advertising.
    if (lastSolo && !playing && !online) interstitial();
    lastSolo = playing && !online;
  }
  let save = Promise.resolve();
  window.aforPG = {
    ...network, frame, paused, muted,
    ha_load: k => values.get(k),
    ha_store(k, value) {
      if (k !== key) return false;
      if (values.get(k) === value) return true;
      values.set(k, value);
      save = save.then(() => storage.set([k], [value])).catch(() => {
        if (values.get(k) === value) values.delete(k);
        notice(saveError);
      });
      return true;
    },
    ha_read: () => bridge.clipboard.read().catch(() => {
      notice(clipboardError);
      return null;
    }),
    ha_link: code => code,
    ha_write(code) {
      if (!bridge.clipboard.isSupported) return notice(share);
      bridge.clipboard.write(code).then(
        () => notice(copied),
        () => notice(share),
      );
    },
  };
  document.getElementById("status").lang = copy[language] ? language : "en";
  return { ready, progress };
}

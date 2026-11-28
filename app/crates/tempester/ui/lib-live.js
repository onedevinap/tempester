/* The tools of « Live » on the Tempest side, one strip per kind, shown under the Live list: what was last fetched or
   opened (one line, the full text in its tooltip), « Ask the Tempest » (fetch without saving: the Live row then names
   the current item and says whether the library has it), a .syx file opened here and sent to the machine after the
   look at what it replaces, the MIDI export of the fetched beat, the send progress and the beat's Voice Assign strip.
   The project's strip is project-ui.js. Saving Live's item to the library is Fetch (lib-panes.js).
   Loaded after project-ui.js and lib-flow.js. */
"use strict";
window.Tempester = window.Tempester || {};
window.Tempester.liblive = (function () {
  const { el, formatBytes } = window.Tempester.kit;
  const bridge = window.Tempester.bridge;
  const kit = window.Tempester.kit;
  const icons = window.Tempester.icons;
  const flow = window.Tempester.libflow;

  const UNNAMED = "(unnamed)";
  const beatSummary = (m) => '"' + (m.name || UNNAMED) + '", ' + m.events + " events, " + formatBytes(m.size) + ".";

  const SOUND = {
    kind: "sound",
    list: "sounds",
    nothing: "Not asked yet.",
    askLabel: "Ask the Tempest which sound plays",
    openLabel: "Open a sound file",
    sendLabel: "Send the open file to Live...",
    commands: { fetch: "fetch_sound", open: "open_sound" },
    events: { fetched: "sound", opened: "sound_opened" },
    fetchedInfo: (m) => 'Live: "' + (m.name || UNNAMED) + '".',
    openedInfo: (m) => "Opened " + m.file + ': "' + (m.name || UNNAMED) + '".',
  };

  const BEAT = {
    kind: "beat",
    list: "beats",
    nothing: "Not asked yet.",
    askLabel: "Ask the Tempest which beat plays",
    openLabel: "Open a beat file",
    sendLabel: "Send the open file to Live...",
    exportLabel: "Export Live's beat as MIDI",
    commands: { fetch: "fetch_beat", open: "open_beat" },
    events: { fetched: "beat", opened: "beat_opened" },
    fetchedInfo: (m) => "Live: " + beatSummary(m),
    openedInfo: (m) => "Opened " + m.file + ": " + beatSummary(m),
  };

  function assignStrip(values) {
    const title = "Voice Assign per pad";
    return el(
      "div",
      { class: "assign strip", role: "img", "aria-label": title },
      values.map((voice, pad) => el("span", { class: voice ? "on" : "", title: "Pad " + (pad + 1) + ": voice " + voice })),
    );
  }

  /* A button that opens the file picker and hands the picked file's {name, hex} to `onFile`. */
  function filePickerButton(label, onFile) {
    const input = el("input", { type: "file", accept: ".syx", class: "hidden-input", tabindex: "-1" });
    input.addEventListener("change", async () => {
      const file = input.files[0];
      input.value = "";
      if (file) onFile(await bridge.readFileHex(file));
    });
    return el("span", {}, icons.button("open", label, () => input.click()), input);
  }

  function controls(cfg, els) {
    els.ask = icons.button("refresh", cfg.askLabel, () => bridge.send(cfg.commands.fetch));
    els.export = cfg.exportLabel ? icons.button("export", cfg.exportLabel, () => bridge.send("lib_export_midi", "")) : null;
    els.send = icons.button("send", cfg.sendLabel, () => flow.sendCheck(cfg.list, ""), { variant: "danger" });
    els.progress = el("span", { class: "chip", hidden: true });
    els.assign = el("div", { class: "lib-assign" });
    return el(
      "div",
      { class: "toolbar" },
      els.ask,
      filePickerButton(cfg.openLabel, (file) => bridge.send(cfg.commands.open, file.name, file.hex)),
      els.send,
      els.export,
      els.progress,
      cfg.exportLabel ? els.assign : null,
    );
  }

  /* One strip; `cfg` is SOUND or BEAT. */
  function strip(cfg) {
    const els = {};
    const state = { fetched: false, opened: false };
    const told = { fetched: "", opened: "" };
    els.status = el("p", { class: "lib-card-status", role: "status" }, cfg.nothing);
    const node = el("div", { class: "lib-live-tools" }, els.status, controls(cfg, els));
    function refreshButtons(session) {
      els.ask.disabled = !session.connected;
      if (els.export) els.export.disabled = !state.fetched;
      els.send.disabled = !state.opened || !session.connected;
    }
    /* The latest of "fetched" and "opened" on one line; the tooltip tells both. */
    function say(which, text) {
      told[which] = text;
      els.status.textContent = text;
      els.status.setAttribute("title", [told.fetched, told.opened].filter(Boolean).join("\n"));
    }
    bridge.on(cfg.events.fetched, (m) => {
      state.fetched = true;
      say("fetched", cfg.fetchedInfo(m));
      if (m.voice_assign) els.assign.replaceChildren(assignStrip(m.voice_assign));
      refreshButtons(kit.session);
    });
    bridge.on(cfg.events.opened, (m) => {
      state.opened = true;
      say("opened", cfg.openedInfo(m));
      refreshButtons(kit.session);
    });
    bridge.on("sent", (m) => {
      if (m.kind === cfg.kind) els.progress.hidden = true;
    });
    bridge.on("progress", (m) => {
      if (m.kind !== cfg.kind) return;
      els.progress.hidden = false;
      els.progress.textContent = "Sending " + Math.round((m.sent * 100) / m.total) + " %";
    });
    kit.onSession(refreshButtons);
    refreshButtons(kit.session);
    return node;
  }

  /* The three strips, by kind. */
  function create() {
    return { sounds: strip(SOUND), beats: strip(BEAT), projects: window.Tempester.project.tools() };
  }

  /* The commands whose errors are toasted by the page. */
  const COMMANDS = ["fetch_sound", "open_sound", "save_sound", "fetch_beat", "open_beat", "save_beat"];

  return { create, COMMANDS };
})();

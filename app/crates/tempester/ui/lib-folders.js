/* The folders of the two-pane Library page, with no DOM: the machine's folders of each kind, the computer's folders
   that mirror them (plus « Unsorted »), the folder an item is shown in, whether an item is also on the other side, and
   what « Store → » and « ← Fetch » would do with what is checked. The panes (lib-browser.js, lib-tempest-pane.js) and
   the column between them (lib-panes.js) draw what this decides; ui-tests/lib-panes.test.js checks it. Loaded before
   the panes. */
"use strict";
window.Tempester = window.Tempester || {};
window.Tempester.libfolders = (function () {
  /* The machine's order (tempest-proto folder_codes: SOUND_FOLDERS, ALL_BEAT_FOLDERS, ALL_PROJECT_FOLDERS). */
  const SOUND_FOLDERS = [
    "Kicks",
    "Snares",
    "HiHats",
    "Toms",
    "Cymbals",
    "Percussion",
    "Noise",
    "Bass",
    "Lead",
    "Misc",
    "User 1",
    "User 2",
    "User 3",
    "User 4",
  ];
  const numbered = (word) => [1, 2, 3, 4, 5, 6, 7, 8, 9].map((n) => word + " " + n);
  const MACHINE = {
    sounds: SOUND_FOLDERS,
    beats: numbered("Beats"),
    projects: numbered("Projects"),
  };
  const UNSORTED = "Unsorted";
  const LIVE = "Live";
  /* The machine's own beats and projects, and the files beside its numbered folders (« Init Beat »): listed and
     fetched on the Tempest side, never written. */
  const FACTORY = "Factory";
  const TOP = "Top level";
  const READ_ONLY = [FACTORY, TOP];
  const ONE = { sounds: "sound", beats: "beat", projects: "project" };

  /* The computer's folders of a kind: the machine's, then Unsorted. */
  function computerFolders(kind) {
    return MACHINE[kind].concat([UNSORTED]);
  }

  /* The Tempest's folders of a kind (Live comes before them, apart). */
  function tempestFolders(kind) {
    return kind === "sounds" ? MACHINE.sounds.slice() : [FACTORY].concat(MACHINE[kind], [TOP]);
  }

  /* The folder an item is shown in. Rust sends it (`machine_folder`); an older answer without it is derived the same
     way as library/machine_folder.rs: the Sound Type of a sound, else Unsorted. */
  function folderOf(item) {
    if (item.machine_folder) return item.machine_folder;
    if (item.kind === "sounds" && SOUND_FOLDERS.includes(item.sound_type)) return item.sound_type;
    return UNSORTED;
  }

  function counts(items) {
    const out = {};
    for (const item of items) out[folderOf(item)] = (out[folderOf(item)] || 0) + 1;
    return out;
  }

  /* The first folder holding something, else the first one. */
  function firstFolder(kind, items) {
    const held = counts(items);
    return computerFolders(kind).find((f) => held[f]) || MACHINE[kind][0];
  }

  /* The folder « Same folder → » opens on the right, or null (Unsorted has no counterpart on the machine). */
  function sameFolder(kind, left) {
    return MACHINE[kind].includes(left) ? left : null;
  }

  return {
    MACHINE,
    UNSORTED,
    LIVE,
    FACTORY,
    TOP,
    READ_ONLY,
    ONE,
    computerFolders,
    tempestFolders,
    folderOf,
    counts,
    firstFolder,
    sameFolder,
  };
})();

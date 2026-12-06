/* What the page knows of the machine, for the Tempest pane and the marks of the Computer pane: the folder listings
   Rust answered (`machine_folder`, one per kind and folder), the file count of every folder (`machine_counts`, one
   answer for all, asked with `lib_machine_counts`; an OS before 1.7.1.0 has none) and the machine's current sound and
   beat (`sound` / `beat` events, with their hash). Listing is `lib_machine_list <kind> <folder>`; the names checked
   are fetched with `lib_machine_fetch` (names in hex: a machine name may hold any byte). A name the machine cannot be
   asked for (a byte above 0x7F, more than 27 bytes) is shown, never fetched. The decisions are plain functions
   (`fetchArgs`, `countText`, `totalText`) so that the tests drive them without the page. Loaded after lib-folders.js. */
"use strict";
window.Tempester = window.Tempester || {};
window.Tempester.libmachine = (function () {
  const bridge = window.Tempester.bridge;
  const F = window.Tempester.libfolders;

  const listings = { sounds: {}, beats: {}, projects: {} };
  const live = { sounds: null, beats: null, projects: null };
  const asked = { sounds: {}, beats: {}, projects: {} };
  /* The last `machine_counts` answer, or null. */
  let counts = null;
  const listeners = [];

  function changed() {
    listeners.forEach((fn) => fn());
  }

  function onChange(fn) {
    listeners.push(fn);
  }

  /* Asks Rust for a folder of the machine; the answer replaces what was known of it. */
  function request(kind, folder) {
    asked[kind][folder] = true;
    bridge.send("lib_machine_list", kind, folder);
  }

  /* `waiting` while asked and not answered, else the listing or null. */
  function listing(kind, folder) {
    if (listings[kind][folder]) return listings[kind][folder];
    return asked[kind][folder] ? "waiting" : null;
  }

  /* The arguments of `lib_machine_fetch` for the checked names of a listing, or null when none can be fetched. */
  function fetchArgs(listing, checked) {
    const hexes = listing.names
      .filter((n, i) => n.requestable && checked[i])
      .map((n) => n.hex);
    return hexes.length ? [listing.kind || "sounds", listing.folder_name, hexes.join(",")] : null;
  }

  /* Asks Rust for the file count of every folder. */
  function askCounts() {
    bridge.send("lib_machine_counts");
  }

  /* The count shown beside a folder: its listing's when it was listed, else the counts answer's, else "". A folder
     the machine could not open has no count; `many` stands for that many files or more. */
  function countText(kind, folder) {
    const l = listings[kind][folder];
    if (l) return String(l.total);
    const n = counts && counts[kind] ? counts[kind][folder] : null;
    if (typeof n !== "number") return "";
    return n >= counts.many ? n + "+" : String(n);
  }

  /* The files of a kind on the machine, every folder added up (the page's kind tabs): null while the counts are not
     known (no answer yet, an OS before 1.7.1.0), else the number, followed by "+" when it is a minimum (a folder that
     holds `many` files or more, or that the machine could not open). A listed folder counts by its listing. */
  function totalText(kind) {
    if (!counts || !counts.available || !counts[kind]) return null;
    let sum = 0;
    let atLeast = false;
    for (const folder of F.tempestFolders(kind)) {
      const l = listings[kind][folder];
      const n = l ? l.total : counts[kind][folder];
      if (typeof n !== "number") atLeast = true;
      else {
        sum += n;
        if (!l && n >= counts.many) atLeast = true;
      }
    }
    return sum + (atLeast ? "+" : "");
  }

  /* What the Computer pane compares with: the current item and the listings of a kind. */
  function known(kind) {
    return { live: live[kind], listings: listings[kind] };
  }

  if (bridge && bridge.on) {
    bridge.on("machine_folder", (m) => {
      const kind = m.kind || "sounds";
      if (!listings[kind]) return;
      listings[kind][m.folder_name] = Object.assign({}, m, { kind });
      changed();
    });
    bridge.on("machine_counts", (m) => {
      counts = m;
      changed();
    });
    bridge.on("sound", (m) => {
      live.sounds = { name: m.name || "", hash: m.hash || null };
      changed();
    });
    bridge.on("beat", (m) => {
      live.beats = { name: m.name || "", hash: m.hash || null };
      changed();
    });
    // A project has no name of its own: Live names it by its beats.
    bridge.on("project_asked", (m) => {
      const names = (m.names || []).filter((n) => n);
      const shown = names.slice(0, 3).join(", ") + (names.length > 3 ? ", ..." : "");
      live.projects = { name: m.beats + " beats: " + shown, hash: null };
      changed();
    });
    bridge.on("error", (m) => {
      if (m.during !== "lib") return;
      for (const kind of Object.keys(asked)) asked[kind] = {};
      changed();
    });
  }

  return { listings, live, request, listing, fetchArgs, askCounts, countText, totalText, known, onChange };
})();

/* What is on both sides of the Library page and what a move between them would do, with no DOM. An item is matched
   by content (the hash) when both sides know it, by name otherwise, and every mark says which in its tooltip. Store
   (→) and Fetch (←) are described by `storePlan` and `fetchPlan`, whose hints are the captions under the buttons;
   « Delete from the Tempest » by `deletePlan` and the lines of its confirmation by `deleteLines`.
   Loaded after lib-folders.js. */
"use strict";
window.Tempester = window.Tempester || {};
window.Tempester.libmoves = (function () {
  const F = window.Tempester.libfolders;

  const BY_NAME = " (by name)";
  const BY_CONTENT = " (by content)";

  const trimmed = (text) => String(text || "").trim();

  /* Where a library item is on the machine, as far as the page knows. `machine`: {live: {name, hash} | null,
     listings: {folder: listing}} of the item's kind. Returns {mark, how, on}. A folder listing carries names only,
     the machine's current sound and beat carry their hash: the tooltip says which was compared. */
  function onMachine(item, machine) {
    const live = machine.live;
    if (live && live.hash && live.hash === item.hash)
      return { mark: "Live", how: "Playing now on the Tempest" + BY_CONTENT + ".", on: true };
    const own = F.folderOf(item);
    const folders = own === F.UNSORTED ? Object.keys(machine.listings) : [own];
    const listed = folders.map((f) => machine.listings[f]).filter(Boolean);
    if (!listed.length) return { mark: "not checked", how: "Open " + own + " on the Tempest to check.", on: false };
    const name = trimmed(item.name);
    const where = listed.find((l) => l.names.some((n) => trimmed(n.name) === name));
    if (where)
      return {
        mark: own === F.UNSORTED ? "in " + where.folder_name : "yes",
        how: '"' + name + '" is in ' + where.folder_name + BY_NAME + ".",
        on: true,
      };
    return { mark: "no", how: 'No "' + name + '" in ' + folders.join(", ") + BY_NAME + ".", on: false };
  }

  /* Whether something of the machine (`entry` {name, hash?}) is in the library (`items` of its kind). */
  function inLibrary(entry, items) {
    const kept = items.filter((i) => !i.slot);
    if (entry.hash) {
      const same = kept.find((i) => i.hash === entry.hash);
      return same
        ? { mark: "yes", how: 'Same as "' + same.name + '"' + BY_CONTENT + ".", on: true }
        : { mark: "no", how: "Not on the computer" + BY_CONTENT + ".", on: false };
    }
    const name = trimmed(entry.name);
    const same = name && kept.find((i) => trimmed(i.name) === name);
    return same
      ? { mark: "yes", how: '"' + name + '" is on the computer' + BY_NAME + ".", on: true }
      : { mark: "no", how: 'No "' + name + '" on the computer' + BY_NAME + ".", on: false };
  }

  /* « Store »: the items checked on the left (auto backups never go) to the folder open on the right. The hint is
     the caption under the button. */
  function storePlan(kind, items, right) {
    const kept = items.filter((i) => !i.slot);
    const n = kept.length;
    if (!n) return { ready: false, hint: "nothing checked" };
    if (right === F.LIVE)
      return n === 1
        ? { ready: true, mode: "live", items: kept, hint: "→ Live (replaces it)" }
        : { ready: false, hint: "Live takes one" };
    if (F.READ_ONLY.includes(right)) return { ready: false, hint: right + " is read-only" };
    return { ready: true, mode: "folder", items: kept, folder: right, hint: n + " → " + right };
  }

  /* « Fetch »: what is checked on the right (Live: its current item) to the folder open on the left. */
  function fetchPlan(kind, right, checkedCount, left) {
    if (right === F.LIVE) return { ready: true, mode: "live", folder: left, hint: "Live → " + left };
    if (!checkedCount) return { ready: false, hint: "nothing checked" };
    return { ready: true, mode: "folder", folder: left, hint: checkedCount + " → " + left };
  }

  const DELETE_NAMES_SHOWN = 8;

  /* « Delete from the Tempest »: the files checked in the folder open on the right. `gate` = {on, why}: whether the
     Tempest's OS has the request (Tempester 1.7.2.0), else why not. Never Live (it has no file), never Factory nor
     the top level (the Tempest refuses them). `hint` says why the button is off, or what it will do. */
  function deletePlan(right, count, gate, connected, busy) {
    if (!gate.on) return { ready: false, hint: gate.why };
    if (right === F.LIVE) return { ready: false, hint: "Live has no file to delete: open a folder" };
    if (F.READ_ONLY.includes(right)) return { ready: false, hint: right + " is read-only" };
    if (!connected) return { ready: false, hint: "connect the Tempest" };
    if (busy) return { ready: false, hint: "the Tempest is deleting" };
    if (!count) return { ready: false, hint: "check the files to delete" };
    return { ready: true, hint: count + " from " + right + " (asks first)" };
  }

  /* The confirmation of a delete: {title, lines}. It names the folder and the count, the files when they are few,
     and says that nothing brings them back. `left`: checked names the request cannot carry. */
  function deleteLines(kind, folder, names, left) {
    const one = F.ONE[kind];
    const what = names.length === 1 ? '"' + names[0] + '"' : names.length + " " + one + "s";
    const shown = names.slice(0, DELETE_NAMES_SHOWN).map((n) => '"' + n + '"').join(", ");
    const more = names.length - DELETE_NAMES_SHOWN;
    const lines = [];
    if (names.length > 1) lines.push(shown + (more > 0 ? " and " + more + " more." : "."));
    lines.push(
      (names.length === 1 ? "It is removed from the Tempest itself and cannot" : "They are removed from the Tempest itself and cannot") +
        " be brought back: the Tempest has no trash.",
      "To keep a copy, cancel and fetch " + (names.length === 1 ? "it" : "them") + " to the computer first (←).",
      "Stop the sequencer and leave the Save / Load screen on the Tempest first, or it refuses.",
    );
    if (left > 0)
      lines.push(left + " checked " + (left === 1 ? "file is" : "files are") + " left out: the Tempest cannot be asked to delete a name like that.");
    return { title: "Delete " + what + " from " + folder + " on the Tempest?", lines };
  }

  return { onMachine, inLibrary, storePlan, fetchPlan, deletePlan, deleteLines };
})();

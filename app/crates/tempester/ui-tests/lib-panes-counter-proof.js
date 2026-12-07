/* Counter-proof of lib-panes.test.js: copies of the page scripts with one behaviour of the two panes broken must make
   the checks fail. `node lib-panes-counter-proof.js <ui folder> <scratch folder>` exits 1 when a variant is accepted
   or does not change the file. */
"use strict";
const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");
const { ALL } = require("./library-files.js");

const [uiDir, scratch] = process.argv.slice(2);
const FOLDERS = "lib-folders.js";
const MOVES = "lib-moves.js";
const PANES = "lib-panes.js";
const TEMPEST = "lib-tempest-pane.js";
const ACTIONS = "lib-actions.js";
const MACHINE = "lib-machine.js";
const PAGE = "page-library.js";

const variants = {
  "Unsorted dropped from the computer's folders": [FOLDERS, "return MACHINE[kind].concat([UNSORTED]);", "return MACHINE[kind].slice();"],
  "Same folder offered for Unsorted": [FOLDERS, "return MACHINE[kind].includes(left) ? left : null;", "return left;"],
  "the Live mark compares names, not content": [MOVES, "if (live && live.hash && live.hash === item.hash)", "if (live && live.name === item.name)"],
  "the tooltip does not say how it compared": [MOVES, 'const BY_NAME = " (by name)";', 'const BY_NAME = "";'],
  "an auto backup counts as in the library": [MOVES, "const kept = items.filter((i) => !i.slot);\n    if (entry.hash)", "const kept = items;\n    if (entry.hash)"],
  "several items sent to Live": [MOVES, "return n === 1\n", "return n >= 1\n"],
  "Factory can be written": [MOVES, 'if (F.READ_ONLY.includes(right)) return { ready: false, hint: right + " is read-only" };', ""],
  "the top level can be written": [FOLDERS, "const READ_ONLY = [FACTORY, TOP];", "const READ_ONLY = [FACTORY];"],
  "no top level on the Tempest": [FOLDERS, ".concat(MACHINE[kind], [TOP])", ".concat(MACHINE[kind])"],
  "the Store caption does not say where": [MOVES, 'hint: n + " → " + right', 'hint: "Store"'],
  "Store to a folder without confirmation": [ACTIONS, "if (ok) for (const item of items)", "for (const item of items)"],
  "the store confirmation does not say what is replaced": [ACTIONS, '"A sound of the same name there is replaced; Live is not.",', '"Stored.",'],
  "Store drawn with the wrong arrow": [PANES, 'bigButton("store", "Store on the Tempest", "arrow-out", store)', 'bigButton("store", "Store on the Tempest", "arrow-in", store)'],
  "Fetch without its tooltip": [PANES, 'node.setAttribute("aria-describedby", "lib-" + cls + "-hint");', 'node.setAttribute("aria-describedby", "lib-" + cls + "-hint");\n      node.removeAttribute("data-tip");'],
  "same folder to the left does nothing": [PANES, "computer.openFolder(F.sameFolder(kind(), tempest.folder()))", "null"],
  "same folder to the left offered for Live": [PANES, "els.toLeft.disabled = F.sameFolder(kind(), tempest.folder()) === null;", "els.toLeft.disabled = false;"],
  "the folders keep following each other": [PANES, "      computer.onChange(update);\n", "      computer.onChange(() => { update(); if (F.sameFolder(kind(), computer.folder())) tempest.open(computer.folder()); });\n"],
  "Store to Live skips the send check": [PANES, 'if (plan.mode === "live") computer.actions.sendToMachine(plan.items[0]);', 'if (plan.mode === "live") bridge.send("send_sound");'],
  "the fetched names go to no folder": [PANES, '        bridge.send("lib_fetch_into", k, plan.folder);\n        bridge.send("lib_machine_fetch", ...args);', '        bridge.send("lib_machine_fetch", ...args);'],
  "save_sound removed": [PANES, 'sounds: "save_sound"', 'sounds: "x"'],
  "fetch_sound removed": [PANES, 'sounds: "fetch_sound"', 'sounds: "x"'],
  "fetch_project removed": [PANES, 'bridge.send("fetch_project");', 'bridge.send("x");'],
  "every sound answer is saved": [PANES, "if (!pendingSave || pendingSave.kind !== k) return;", "if (!pendingSave) pendingSave = { kind: k, folder: \"Unsorted\" };"],
  "an unnamed sound saved without a name": [PANES, "  if (!chosen)\n        chosen = await", "  if (false)\n        chosen = await"],
  "the folder is not listed when opened": [TEMPEST, "if (folder !== F.LIVE && kit.session.connected) machine.request(state.kind, folder);", ""],
  "Live does not stay open on a kind change": [TEMPEST, "if (was === F.LIVE) {", "if (false) {"],
  "a name that cannot be asked for can be checked": [TEMPEST, "box.disabled = !entry.requestable;", "box.disabled = false;"],
  "check all checks a name that cannot be asked for": [TEMPEST, "(entry.requestable && (!query ||", "((!query ||"],
  "check all ignores the search": [TEMPEST, "(!query || entry.name.toLowerCase().includes(query)) ? i : -1", "true) ? i : -1"],
  "the count does not follow the rows": [TEMPEST, "        renderBar();\n        told();", "        told();"],
  "check all offered with nothing to check": [TEMPEST, "els.checkAll.disabled = !fetchableShown().length;", "els.checkAll.disabled = false;"],
  "uncheck all offered with nothing checked": [TEMPEST, "els.clear.disabled = !count;", "els.clear.disabled = false;"],
  "uncheck all leaves the boxes checked": [TEMPEST, "state.checked = [];\n      renderList();", "renderList();"],
  "the tabs do not count the Tempest": [PAGE, "(kit.session.connected ? machine.totalText(kind) : null)", "null"],
  "a tab keeps its count when disconnected": [PAGE, "(kit.session.connected ? machine.totalText(kind) : null)", "machine.totalText(kind)"],
  "the tabs do not follow the counts answer": [PAGE, "    machine.onChange(renderKinds);\n", ""],
  "the tabs do not follow the connection": [PAGE, "    kit.onSession(renderKinds);\n", ""],
  "a tab counts the auto backups": [PAGE, "const local = items[kind].filter((i) => !i.slot).length;", "const local = items[kind].length;"],
  "a folder not opened is not marked in the total": [MACHINE, 'if (typeof n !== "number") atLeast = true;\n      else {', 'if (typeof n === "number") {'],
  "a full folder is not marked in the total": [MACHINE, "if (!l && n >= counts.many) atLeast = true;", ""],
  "the total ignores a listing": [MACHINE, "const n = l ? l.total : counts[kind][folder];", "const n = counts[kind][folder];"],
  "nothing is asked when the Tempest gets connected": [TEMPEST, "if (justConnected && state.shown) show();\n      else renderList();", "renderList();"],
  "the counts are asked at every session change": [TEMPEST, "const justConnected = session.connected && !state.wasConnected;", "const justConnected = session.connected;"],
  "the counts are not shown": [MACHINE, "const n = counts && counts[kind] ? counts[kind][folder] : null;", "const n = null;"],
  "an unopened folder shows a count": [MACHINE, 'if (typeof n !== "number") return "";', 'if (n === undefined) return "";'],
  "a listing does not win over the counts": [MACHINE, "if (l) return String(l.total);", ""],
  "the counts are not asked on a kind change": [TEMPEST, "      state.kind = kind;\n      askCounts();", "      state.kind = kind;"],
  "the counts are not asked when the pane is shown": [TEMPEST, "      state.shown = true;\n      askCounts();", "      state.shown = true;"],
};

let failed = 0;
for (const [name, [file, from, to]] of Object.entries(variants)) {
  const dir = fs.mkdtempSync(path.join(scratch, "lib-panes-variant-"));
  for (const f of ALL.concat(["index.html"])) fs.copyFileSync(path.join(uiDir, f), path.join(dir, f));
  const source = fs.readFileSync(path.join(dir, file), "utf8");
  const broken = source.replace(from, to);
  if (broken === source) {
    console.log("variant did not change the file: " + name);
    failed += 1;
    continue;
  }
  fs.writeFileSync(path.join(dir, file), broken);
  const run = spawnSync("node", [path.join(__dirname, "lib-panes.test.js"), dir], { encoding: "utf8" });
  if (run.status === 0) {
    console.log("broken page accepted: " + name);
    failed += 1;
  }
}
console.log(Object.keys(variants).length + " variants checked");
process.exit(failed ? 1 : 0);

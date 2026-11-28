/* Counter-proof of library-browser.test.js: copies of the page scripts and styles with one behaviour broken must
   make the checks fail. `node library-counter-proof.js <ui folder> <scratch folder>` exits 1 when a variant is
   accepted or does not change the file. */
"use strict";
const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");
const { ALL } = require("./library-files.js");

const [uiDir, scratch] = process.argv.slice(2);
const MODEL = "lib-model.js";
const DIALOGS = "lib-dialogs.js";
const FLOW = "lib-flow.js";
const BROWSER = "lib-browser.js";
const ACTIONS = "lib-actions.js";
const FOLDERS = "lib-folders.js";
const LIVE = "lib-live.js";
const PROJECT = "project-ui.js";
const PAGE = "page-library.js";
const CSS = "library.css";

const variants = {
  "search matches any word instead of every word": [MODEL, "words.every(", "words.some("],
  "search ignores the tags": [MODEL, 'item.tags.join(" "),', '"",'],
  "search ignores the note": [MODEL, "item.note,", '"",'],
  "search ignores the sub-folder": [MODEL, "item.folder,\n      item.tags", '"",\n      item.tags'],
  "favourites filter off": [MODEL, "if (f.favourites && !item.favourite) return false;", ""],
  "tag filter off": [MODEL, "if (f.tag && !item.tags.includes(f.tag)) return false;", ""],
  "source filter off": [MODEL, "if (f.source && item.source !== f.source) return false;", ""],
  "Sound Type filter off": [MODEL, "if (f.soundType && item.sound_type !== f.soundType) return false;", ""],
  "oscillator filter off": [MODEL, "if (f.osc && !item.osc.includes(f.osc)) return false;", ""],
  "date range end ignored": [MODEL, "if (to !== null && item.modified >= to + 86400) return false;", ""],
  "date range start ignored": [MODEL, "if (from !== null && item.modified < from) return false;", ""],
  "sort direction ignored": [MODEL, 'const sign = direction === "desc" ? -1 : 1;', "const sign = 1;"],
  "backups item no longer first": [MODEL, "if (a.slot !== b.slot) return a.slot ? -1 : 1;", ""],
  "shift click selects one row": [MODEL, "const [lo, hi] = a < b ? [a, b] : [b, a];", "const [lo, hi] = [b, b];"],
  "ctrl click does not toggle": [MODEL, "if (sel.ids.has(id)) sel.ids.delete(id);", "if (false) sel.ids.delete(id);"],
  "select all selects nothing": [MODEL, "sel.ids = new Set(orderedIds);", "sel.ids = new Set();"],
  "name length not checked": [MODEL, "if (name.length > NAME_MAX)", "if (false)"],
  "name characters not checked": [MODEL, 'if (c < " " || c > "~")', "if (false)"],
  "name spaces not checked": [MODEL, "if (name !== name.trim())", "if (false)"],
  "review defaults changed": [
    DIALOGS,
    "select.value = group.choices[0][0];",
    "select.value = group.choices[group.choices.length - 1][0];",
  ],
  "review does not warn about an older version": [DIALOGS, "OLDER: it would replace a newer one", "newer"],
  "send without backup not asked as such": [DIALOGS, 'okLabel: risky ? "Send without a backup" : "Send"', 'okLabel: "Send"'],
  "identical send still asks to send": [DIALOGS, 'if (plan.status === "identical") {', "if (false) {"],
  "dismissed review not cancelled": [FLOW, 'else bridge.send("lib_cancel");', "else void 0;"],
  "review choices not sent": [FLOW, 'bridge.send("lib_apply", choice.new,', 'bridge.send("lib_apply_x", choice.new,'],
  "send token not returned": [
    FLOW,
    'bridge.send("lib_send_apply", plan.kind, plan.id, plan.token)',
    'bridge.send("lib_send_apply", plan.kind, plan.id, "")',
  ],
  "send check lost": [FLOW, 'bridge.send("lib_send_check", kind, id || "")', 'bridge.send("lib_send_check_x", kind, id || "")'],
  "problems not logged": [FLOW, 'add({ title: "Not done"', 'void ({ title: "Not done"'],
  "delete without confirmation": [ACTIONS, 'if (ok) send("lib_delete", idsOf(items));', 'send("lib_delete", idsOf(items));'],
  "rename not validated": [ACTIONS, ': model.nameRefusal(text)', ": null"],
  "sorting accepts any folder": [ACTIONS, '(folders.includes(text) ? null : "pick a folder of the left column")', "null"],
  "batch sends only the first id": [ACTIONS, 'items.map((i) => i.id).join(",")', 'items.slice(0, 1).map((i) => i.id).join(",")'],
  "store offers the first folder, not the item's own": [ACTIONS, "value: folders.includes(own) ? own : folders[0],", "value: folders[0],"],
  "arrow down does nothing": [BROWSER, 'ArrowDown: "down", ', ""],
  "escape does not clear": [BROWSER, '} else if (e.key === "Escape") {', '} else if (e.key === "Escape" && false) {'],
  "search box does nothing": [BROWSER, "state.query = els.search.value;", ""],
  "header click does not sort": [BROWSER, "onclick: () => setSort(key)", "onclick: () => {}"],
  "rows without the machine mark": [BROWSER, "        markCell(item),\n", ""],
  "the folder column ignores the search": [
    BROWSER,
    "renderFolders(F.counts(matched.filter((i) => !i.slot)));",
    "renderFolders(F.counts(state.items[state.kind].filter((i) => !i.slot)));",
  ],
  "every folder shows every item": [BROWSER, "matched.filter((i) => i.slot || F.folderOf(i) === open)", "matched"],
  "the filed folder is ignored": [FOLDERS, "if (item.machine_folder) return item.machine_folder;", ""],
  "a sound without a Sound Type is not Unsorted": [
    FOLDERS,
    'if (item.kind === "sounds" && SOUND_FOLDERS.includes(item.sound_type)) return item.sound_type;',
    'if (item.kind === "sounds") return item.sound_type || "Kicks";',
  ],
  "the journal shows nothing": [PAGE, "      text.textContent = line;\n", ""],
  "head and rows no longer share a grid": [CSS, ".lib-head, .lib-row {", ".lib-row {"],
  "rows without a fixed height": ["compact.css", "align-items: center; height: 44px;", "align-items: center; height: auto;"],
  "journal without a fixed height": [CSS, "gap: 10px; height: 48px;", "gap: 10px;"],
  "row icon buttons too small": [CSS, ".lib-row .ibtn { width: 40px; height: 40px; }", ".lib-row .ibtn { width: 28px; height: 28px; }"],
  "pane bodies without a fixed height": [CSS, "height: clamp(460px,", "min-height: clamp(460px,"],
  "folder names smaller than 17 px": [CSS, "font: 500 17px/1.2 var(--font); text-align: left;", "font: 500 14px/1.2 var(--font); text-align: left;"],
  "fetch_sound removed": [LIVE, 'fetch: "fetch_sound"', 'fetch: "x"'],
  "fetch_beat removed": [LIVE, 'fetch: "fetch_beat"', 'fetch: "x"'],
  "opened file sent straight out": [LIVE, 'flow.sendCheck(cfg.list, "")', "void cfg"],
  "receive_project removed": [PROJECT, 'bridge.send("receive_project")', 'bridge.send("x")'],
  "project_cancel removed": [PROJECT, ': "project_cancel"', ': "x"'],
  "fake_project_send removed": [PROJECT, 'bridge.send("fake_project_send")', 'bridge.send("x")'],
  "fake_project_send_partial removed": [PROJECT, 'bridge.send("fake_project_send_partial")', 'bridge.send("x")'],
  "every Live strip shown at once": [
    "lib-tempest-pane.js",
    "node.hidden = !(state.folder === F.LIVE && kind === state.kind);",
    "node.hidden = false;",
  ],
};

let failed = 0;
for (const [name, [file, from, to]] of Object.entries(variants)) {
  const dir = fs.mkdtempSync(path.join(scratch, "library-variant-"));
  for (const f of ALL) fs.copyFileSync(path.join(uiDir, f), path.join(dir, f));
  const source = fs.readFileSync(path.join(dir, file), "utf8");
  const broken = source.replace(from, to);
  if (broken === source) {
    console.log("variant did not change the file: " + name);
    failed += 1;
    continue;
  }
  fs.writeFileSync(path.join(dir, file), broken);
  const run = spawnSync("node", [path.join(__dirname, "library-browser.test.js"), dir], { encoding: "utf8" });
  if (run.status === 0) {
    console.log("broken page accepted: " + name);
    failed += 1;
  }
}
console.log(Object.keys(variants).length + " variants checked");
process.exit(failed ? 1 : 0);

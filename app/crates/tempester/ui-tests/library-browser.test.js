/* The Computer pane of the Library page on the fake DOM (no dependency, run by tools/test_app.sh with node):
   `node library-browser.test.js <ui folder>`. The logic (search, filters, sort, selection, name rules), then the pane
   with 320 sounds sorted into the machine's folders: the folder column and its counts, search as you type, filters,
   sort, keyboard, check boxes and the batch commands, the item actions, the review of a batch, the look at the machine
   before a send, the journal, the commands of Live, and the fixed geometry. The ui folder is a parameter so that
   library-counter-proof.js can run the same checks on copies with one behaviour broken: they must fail there. */
"use strict";
const fs = require("fs");
const path = require("path");
const assert = require("assert");
const { all, textOf, isShown, load, tick, controls } = require("./fake-dom.js");
const { SCRIPTS } = require("./library-files.js");

const labelled = (root, label) => all(root).filter((n) => n.attrs && n.attrs["aria-label"] === label);
const withClass = (root, cls) =>
  all(root).filter((n) => (n.attrs && n.attrs.class ? n.attrs.class.split(" ") : []).includes(cls));

function sound(i) {
  return {
    id: "s" + i,
    kind: "sounds",
    name: (i % 7 ? "" : "Pack/") + "Sound " + i + ".syx",
    display: "Sound " + i,
    folder: i % 7 ? "" : "Pack",
    size: 200,
    hash: "h" + i,
    favourite: i % 10 === 0,
    tags: i % 5 === 0 ? ["kick"] : [],
    note: i === 42 ? "find the needle" : "",
    source: i % 3 === 0 ? "machine" : "file import",
    created: 1e9 + i * 3600,
    modified: 1e9 + i * 86400,
    fetched: null,
    history: 0,
    capture: null,
    beats: null,
    sound_type: ["Kicks", "Snares", "Bass", ""][i % 4],
    osc: ["Shape " + (i % 3), "Shape 0", "Sample/Noise 1", "Sample/Noise 0"],
    slot: false,
  };
}

const SOUNDS = Array.from({ length: 320 }, (_, i) => sound(i));
const KICKS = SOUNDS.filter((s) => s.sound_type === "Kicks");

/* ---- the logic ---------------------------------------------------------------------------------------------- */

function checkSearchAndFilters(M) {
  const ids = (items) => items.map((i) => i.id);
  assert.strictEqual(M.filterItems(SOUNDS, "", {}).length, 320);
  assert.deepStrictEqual(ids(M.filterItems(SOUNDS, "needle", {})), ["s42"], "search finds the note");
  assert.strictEqual(
    M.filterItems(SOUNDS, "KICK", {}).length,
    128,
    "search finds the tag (64) or the Sound Type Kicks (80), any case; 16 have both",
  );
  assert.strictEqual(M.filterItems(SOUNDS, "pack", {}).length, 46, "search finds the sub-folder");
  assert.deepStrictEqual(ids(M.filterItems(SOUNDS, "sound 42 needle", {})), ["s42"], "every word must match");
  assert.deepStrictEqual(ids(M.filterItems(SOUNDS, "sound 42 nothing", {})), [], "a missing word excludes");
  assert.strictEqual(M.filterItems(SOUNDS, "", { favourites: true }).length, 32, "favourites");
  assert.strictEqual(M.filterItems(SOUNDS, "", { folder: "Pack" }).length, 46, "sub-folder");
  assert.strictEqual(M.filterItems(SOUNDS, "", { folder: "(none)" }).length, 274, "main sub-folder");
  assert.strictEqual(M.filterItems(SOUNDS, "", { tag: "kick" }).length, 64, "tag");
  assert.strictEqual(M.filterItems(SOUNDS, "", { source: "machine" }).length, 107, "source");
  assert.strictEqual(M.filterItems(SOUNDS, "", { soundType: "Bass" }).length, 80, "Sound Type");
  assert.strictEqual(M.filterItems(SOUNDS, "", { osc: "Shape 2" }).length, 106, "oscillator type");
  const day = (n) => M.formatDate(1e9 + n * 86400).slice(0, 10);
  assert.strictEqual(M.filterItems(SOUNDS, "", { from: day(10), to: day(19) }).length, 10, "date range, both ends included");
  assert.strictEqual(M.filterItems(SOUNDS, "", { from: day(300) }).length, 20, "from only");
  assert.strictEqual(M.filterItems(SOUNDS, "", { to: day(4) }).length, 5, "to only");
  assert.strictEqual(
    M.filterItems(SOUNDS, "kick", { favourites: true, soundType: "Kicks" }).length,
    16 /* every 20th */,
    "filters and search combine",
  );
}

function checkSort(M) {
  const byName = M.sortItems(SOUNDS, "name", "asc");
  assert.strictEqual(byName[0].display, "Sound 0");
  assert.strictEqual(byName[2].display, "Sound 10", "text order, not numeric");
  assert.strictEqual(M.sortItems(SOUNDS, "name", "desc")[0].display, "Sound 99");
  assert.strictEqual(M.sortItems(SOUNDS, "date", "desc")[0].id, "s319", "newest first");
  assert.strictEqual(M.sortItems(SOUNDS, "date", "asc")[0].id, "s0");
  assert.strictEqual(M.sortItems(SOUNDS, "folder", "desc")[0].folder, "Pack");
  assert.strictEqual(M.sortItems(SOUNDS, "favourite", "asc")[0].favourite, true, "favourites first");
  const slot = Object.assign({}, sound(500), { slot: true, display: "Zzz backups" });
  assert.strictEqual(M.sortItems([...SOUNDS, slot], "name", "asc")[0].id, "s500", "the backups item stays first");
  const options = M.facetOptions(SOUNDS);
  assert.deepStrictEqual(Array.from(options.soundTypes), ["Bass", "Kicks", "Snares"]);
  assert.deepStrictEqual(Array.from(options.tags), ["kick"]);
  assert.ok(options.hasRoot && options.folders.includes("Pack"));
  assert.strictEqual(M.activeFilterCount({ favourites: true, tag: "x" }), 2);
}

function checkSelectionAndNames(M) {
  const order = ["a", "b", "c", "d", "e", "f"];
  const sel = M.createSelection();
  M.selectClick(sel, order, "b", {});
  M.selectClick(sel, order, "d", { shift: true });
  assert.deepStrictEqual([...sel.ids].sort(), ["b", "c", "d"], "shift selects the range");
  M.selectClick(sel, order, "f", { ctrl: true });
  assert.deepStrictEqual([...sel.ids].sort(), ["b", "c", "d", "f"], "ctrl adds");
  M.selectClick(sel, order, "c", { ctrl: true });
  assert.deepStrictEqual([...sel.ids].sort(), ["b", "d", "f"], "ctrl again removes");
  M.selectClick(sel, order, "e", {});
  assert.deepStrictEqual([...sel.ids], ["e"], "a plain click selects only that one");
  M.selectMove(sel, order, "down", false);
  assert.strictEqual(sel.active, "f");
  M.selectMove(sel, order, "down", false);
  assert.strictEqual(sel.active, "f", "stops at the end");
  M.selectMove(sel, order, "home", true);
  assert.deepStrictEqual([...sel.ids].sort(), order, "shift+Home extends to the top");
  M.selectMove(sel, order, "up", false);
  assert.deepStrictEqual([...sel.ids], ["a"], "a plain move selects only the new row");
  M.pruneSelection(sel, ["x", "y"]);
  assert.strictEqual(sel.ids.size, 0, "rows that disappeared leave the selection");
  // names: the same rules as library::rename::name_refusal in Rust
  for (const bad of ["", "   ", "x".repeat(21), "Café", "tab\there", " lead", "trail "])
    assert.ok(M.nameRefusal(bad), "refused: " + JSON.stringify(bad));
  for (const good of ["Big Kick", "x".repeat(20), "A~z !"]) assert.strictEqual(M.nameRefusal(good), null, "accepted: " + good);
  assert.ok(M.nameRefusal("x".repeat(24)).includes("24 characters"));
}

/* ---- the pane ------------------------------------------------------------------------------------------------ */

function setup(uiDir) {
  const env = load(uiDir, SCRIPTS);
  env.root = env.roots.library;
  env.T = env.window.Tempester;
  env.kit.updateSession({ connected: true, fake: true });
  env.receive({ event: "library", kind: "sounds", files: SOUNDS, trash: 2 });
  env.receive({ event: "library", kind: "beats", files: [], trash: 2 });
  env.receive({ event: "library", kind: "projects", files: [], trash: 2 });
  return env;
}

const rowsOf = (env) => withClass(withClass(env.root, "computer")[0], "lib-row");
const listbox = (env) => all(env.root).find((n) => n.attrs && n.attrs.role === "listbox");
const folderButton = (env, side, name) =>
  withClass(withClass(env.root, side)[0], "lib-folder").find((n) => textOf(withClass(n, "lib-folder-name")[0]) === name);
const countOf = (env, name) => textOf(withClass(folderButton(env, "computer", name), "lib-folder-count")[0]);
const first = (env) => textOf(withClass(rowsOf(env)[0], "lib-name-text")[0]);
const kindButton = (env, label) =>
  all(env.root).find((n) => n.tagName === "BUTTON" && (n.attrs["aria-label"] || "").startsWith(label + ": "));

function type(env, text) {
  env.byId["lib-search"].value = text;
  env.byId["lib-search"].fire("input");
}

function setFilter(env, label, value) {
  const select = labelled(env.root, label)[0];
  assert.ok(select, "no filter " + label);
  select.value = value;
  select.fire("change");
}

function checkFolders(env) {
  assert.ok(labelled(env.root, "Sounds: 320 on the computer, not known on the Tempest")[0], "the kind selector counts");
  assert.strictEqual(rowsOf(env).length, 80, "the first folder holding something opens: Kicks");
  assert.ok(textOf(env.root).includes("80 in Kicks"), "the count line names the folder");
  assert.strictEqual(countOf(env, "Snares"), "80");
  assert.strictEqual(countOf(env, "Unsorted"), "80", "no Sound Type: Unsorted");
  assert.strictEqual(countOf(env, "User 4"), "0");
  folderButton(env, "computer", "Unsorted").click();
  assert.strictEqual(rowsOf(env).length, 80);
  assert.strictEqual(folderButton(env, "computer", "Unsorted").attrs["aria-current"], "true");
  // an item filed by the user (machine_folder) is shown there, over its Sound Type
  const filed = SOUNDS.map((s) => (s.id === "s0" ? Object.assign({}, s, { machine_folder: "User 4" }) : s));
  env.receive({ event: "library", kind: "sounds", files: filed, trash: 2 });
  assert.strictEqual(countOf(env, "User 4"), "1", "machine_folder wins");
  assert.strictEqual(countOf(env, "Kicks"), "79");
  env.receive({ event: "library", kind: "sounds", files: SOUNDS, trash: 2 });
  folderButton(env, "computer", "Kicks").click();
}

/* The « On the Tempest » column: by content against what the machine plays now, by name against a folder listing,
   and the tooltip says which. */
function checkMarks(env) {
  const mark = (name) => {
    const row = rowsOf(env).find((r) => textOf(withClass(r, "lib-name-text")[0]) === name);
    return withClass(row, "col-mark")[0];
  };
  assert.strictEqual(textOf(mark("Sound 0")), "not checked", "nothing listed: says so");
  assert.strictEqual(mark("Sound 0").attrs.title, "Open Kicks on the Tempest to check.", "and how to check");
  env.receive({
    event: "machine_folder",
    kind: "sounds",
    folder_name: "Kicks",
    available: true,
    total: 1,
    names: [{ name: "Sound 0", hex: "53", requestable: true }],
  });
  assert.strictEqual(textOf(mark("Sound 0")), "yes");
  assert.ok(mark("Sound 0").attrs.title.includes("(by name)"), "the tooltip says it is by name");
  assert.strictEqual(textOf(mark("Sound 4")), "no");
  env.receive({ event: "sound", name: "Whatever", hash: "h4" });
  assert.strictEqual(textOf(mark("Sound 4")), "Live", "same content as Live, whatever its name");
  assert.ok(mark("Sound 4").attrs.title.includes("(by content)"), "the tooltip says it is by content");
}

function checkSearch(env) {
  type(env, "needle");
  assert.strictEqual(rowsOf(env).length, 0, "s42 is a Bass: not in Kicks");
  assert.ok(textOf(env.root).includes("No match in this folder."), "an empty result says so");
  assert.strictEqual(countOf(env, "Bass"), "1", "the folder column counts the matches");
  folderButton(env, "computer", "Bass").click();
  assert.strictEqual(rowsOf(env).length, 1, "search as you type");
  type(env, "");
  folderButton(env, "computer", "Kicks").click();
  assert.strictEqual(rowsOf(env).length, 80);
  const expect = (fn) => KICKS.filter(fn).length;
  setFilter(env, "Tag", "kick");
  assert.strictEqual(rowsOf(env).length, expect((s) => s.tags.includes("kick")), "tag filter");
  setFilter(env, "Tag", "");
  setFilter(env, "Sub-folder or project", "Pack");
  assert.strictEqual(rowsOf(env).length, expect((s) => s.folder === "Pack"), "sub-folder filter");
  setFilter(env, "Sub-folder or project", "");
  withClass(env.root, "chip").find((n) => textOf(n) === "Favourites only").fire("click");
  assert.strictEqual(rowsOf(env).length, expect((s) => s.favourite), "favourites filter");
  labelled(env.root, "Clear all filters")[0].fire("click");
  assert.strictEqual(rowsOf(env).length, 80, "clearing the filters restores the list");
}

function checkSortAndGeometry(env) {
  assert.strictEqual(first(env), "Sound 0");
  setFilter(env, "Sort by", "date");
  labelled(env.root, "Sort direction: ascending")[0].fire("click");
  assert.strictEqual(first(env), "Sound 316", "date, newest first");
  labelled(env.root, "Sort direction: descending")[0].fire("click");
  assert.strictEqual(first(env), "Sound 0", "the direction button reverses");
  withClass(env.root, "lib-head-btn").find((n) => textOf(n) === "Name").fire("click");
  assert.strictEqual(first(env), "Sound 0", "a header click sorts by name");
  withClass(env.root, "lib-head-btn").find((n) => textOf(n) === "Name").fire("click");
  assert.strictEqual(first(env), "Sound 96", "a second click reverses");
  withClass(env.root, "lib-head-btn").find((n) => textOf(n) === "Name").fire("click");
  const shapes = new Set(rowsOf(env).map((r) => r.children.map((c) => (c.attrs.class || c.tagName).split(" ")[0]).join("|")));
  assert.strictEqual(shapes.size, 1, "all rows have the same cells");
}

function checkKeyboard(env) {
  const list = listbox(env);
  list.fire("keydown", { key: "ArrowDown" });
  assert.ok(textOf(env.root).includes("1 checked"), "ArrowDown checks the first row");
  list.fire("keydown", { key: "ArrowDown", shiftKey: true });
  list.fire("keydown", { key: "ArrowDown", shiftKey: true });
  assert.ok(textOf(env.root).includes("3 checked"), "shift+arrows extend");
  assert.ok(textOf(env.root).includes("3 items selected"), "the details pane offers the batch actions");
  list.fire("keydown", { key: "Escape" });
  assert.ok(!/\d+ checked/.test(textOf(env.root)), "Escape clears");
  list.fire("keydown", { key: "a", ctrlKey: true });
  assert.ok(textOf(env.root).includes("80 checked"), "ctrl+A checks all shown");
  list.fire("keydown", { key: "Escape" });
}

async function checkBatch(env, play) {
  env.sent.length = 0;
  rowsOf(env)[1].fire("click", {});
  rowsOf(env)[3].fire("click", { shiftKey: true });
  assert.ok(textOf(env.root).includes("3 checked"));
  play.answers.push("batch-tag", "Moved Folder", "User 2", true);
  labelled(env.root, "Add a tag to all...")[0].fire("click");
  await tick();
  labelled(env.root, "Move all to a sub-folder...")[0].fire("click");
  await tick();
  labelled(env.root, "Sort all into a folder...")[0].fire("click");
  await tick();
  labelled(env.root, "Favourite / unfavourite all")[0].fire("click");
  labelled(env.root, "Move all to the trash...")[0].fire("click");
  await tick();
  const ids = "s100,s104,s108";
  assert.deepStrictEqual(
    Array.from(env.sent),
    [
      "lib_tag\t" + ids + "\tadd\tbatch-tag",
      "lib_move\t" + ids + "\tMoved Folder",
      "lib_sort_into\t" + ids + "\tUser 2",
      "lib_favourite\t" + ids + "\t1",
      "lib_delete\t" + ids,
    ],
    "the batch commands carry every checked id",
  );
  const sortSpec = play.prompts.at(-2);
  assert.ok(sortSpec.validate("Beats 1"), "a beat folder is refused for sounds");
  assert.strictEqual(sortSpec.validate("Unsorted"), null);
  assert.ok(sortSpec.lines.join(" ").includes("the files stay where they are"), "sorting says no file moves");
  assert.ok(play.prompts.at(-1).lines.join(" ").includes("restore it from the trash"), "the delete says it goes to the trash");
  assert.strictEqual(play.prompts.at(-1).title, "Move 3 items to the trash?");
  env.sent.length = 0;
  play.answers.push(false);
  labelled(env.root, "Move all to the trash...")[0].fire("click");
  await tick();
  assert.deepStrictEqual(Array.from(env.sent), [], "a refusal deletes nothing");
  listbox(env).fire("keydown", { key: "Escape" });
}

async function checkRenameAndStore(env, play) {
  env.sent.length = 0;
  rowsOf(env)[0].fire("click", {});
  play.answers.push(null);
  labelled(env.root, "Rename...")[0].fire("click");
  await tick();
  const spec = play.prompts.at(-1);
  assert.ok(spec.validate("x".repeat(21)), "the rename dialog refuses a long name");
  assert.strictEqual(spec.validate("Fine"), null);
  assert.deepStrictEqual(Array.from(env.sent), [], "dismissed: nothing sent");
  play.answers.push("New name");
  labelled(env.root, "Rename...")[0].fire("click");
  await tick();
  assert.deepStrictEqual(Array.from(env.sent), ["lib_rename\ts0\tNew name"]);
  assert.ok(play.prompts.at(-1).lines.join(" ").includes("stays in its history"));
  // a sound stored in a folder of the machine (issue #10): only the 14 folders, its own folder offered first
  folderButton(env, "computer", "Snares").click();
  rowsOf(env)[0].fire("click", {});
  play.answers.push(null);
  labelled(env.root, "Store on the Tempest...")[0].fire("click");
  await tick();
  const store = play.prompts.at(-1);
  assert.strictEqual(store.okLabel, "Store", "the button says its action");
  assert.ok(store.validate("User 5"), "an unknown folder is refused");
  assert.ok(store.validate("../B"), "a path is refused");
  assert.strictEqual(store.validate("User 2"), null);
  assert.strictEqual(store.options.length, 14, "the 14 Sound folders");
  assert.strictEqual(store.value, "Snares", "its own folder first");
  play.answers.push("User 2");
  labelled(env.root, "Store on the Tempest...")[0].fire("click");
  await tick();
  assert.strictEqual(Array.from(env.sent).at(-1), "lib_store_on_machine\ts1\tUser 2");
  folderButton(env, "computer", "Kicks").click();
  assert.ok(play.prompts.at(-1).lines.join(" ").includes("confirms from Tempester 1.7.1.0"), "the dialog says when the machine confirms");
}

async function checkOtherKinds(env, play) {
  const beat = { ...sound(0), id: "b0", kind: "beats", name: "Groove.syx", display: "Groove", sound_type: "", osc: [] };
  env.receive({ event: "library", kind: "beats", files: [beat], trash: 2 });
  kindButton(env, "Beats").click();
  assert.strictEqual(folderButton(env, "computer", "Beats 9") !== undefined, true, "the beat folders");
  assert.strictEqual(countOf(env, "Unsorted"), "1", "a beat from no machine folder is Unsorted");
  rowsOf(env)[0].fire("click", {});
  play.answers.push(null);
  labelled(env.root, "Store on the Tempest...")[0].fire("click");
  await tick();
  const beatStore = play.prompts.at(-1);
  assert.ok(beatStore.validate("Factory"), "Factory is refused for a beat");
  assert.ok(beatStore.validate("User 1"), "a Sound folder is refused for a beat");
  assert.strictEqual(beatStore.validate("Beats 9"), null);
  assert.strictEqual(beatStore.options.length, 9, "Beats 1 to Beats 9");
  assert.ok(beatStore.lines.join(" ").includes("Load Beat"), "the free-space trap is said");
  const song = { ...sound(0), id: "p0", kind: "projects", name: "Song.syx", display: "Song", sound_type: "", osc: [], beats: 16, machine_folder: "Projects 3" };
  env.receive({ event: "library", kind: "projects", files: [song], trash: 2 });
  kindButton(env, "Projects").click();
  assert.strictEqual(rowsOf(env).length, 1, "a project filed in Projects 3 opens there");
  rowsOf(env)[0].fire("click", {});
  play.answers.push("Projects 3");
  labelled(env.root, "Store on the Tempest...")[0].fire("click");
  await tick();
  const projectStore = play.prompts.at(-1);
  assert.ok(projectStore.validate("Beats 1"), "a beat folder is refused for a project");
  assert.strictEqual(projectStore.options.length, 9, "Projects 1 to Projects 9");
  assert.ok(projectStore.lines.join(" ").includes("a minute or more"), "the duration is said");
  assert.strictEqual(Array.from(env.sent).at(-1), "lib_store_on_machine\tp0\tProjects 3");
  kindButton(env, "Sounds").click();
}

async function checkPane(env) {
  const play = { prompts: [], answers: [] };
  env.T.dialogs.prompt = async (spec) => (play.prompts.push(spec), play.answers.shift());
  env.T.dialogs.confirm = async (spec) => (play.prompts.push(spec), play.answers.shift());
  checkFolders(env);
  checkMarks(env);
  checkSearch(env);
  checkSortAndGeometry(env);
  checkKeyboard(env);
  await checkBatch(env, play);
  await checkRenameAndStore(env, play);
  await checkOtherKinds(env, play);
}

/* ---- the dialogs and what they send --------------------------------------------------------------------------- */

const planEntry = (label, verdict, extra) =>
  Object.assign(
    { label, kind: "beats", verdict, name: null, place: null, in_batch: false, existing_date: null, candidate_date: 1e9, newer: true },
    extra,
  );

const PLAN = {
  event: "lib_plan",
  title: "Project 2026-11-08",
  source: "project",
  new: 2,
  identical: 3,
  modified: 1,
  entries: [
    planEntry("a", "new"),
    planEntry("b", "identical", { name: "B", place: "x/b.syx", existing_date: 1e9 }),
    planEntry("c", "modified", { name: "C", place: "x/c.syx", existing_date: 1e9 + 86400 * 5, newer: false }),
  ],
};

async function checkReview(env, asked, choice) {
  env.sent.length = 0;
  env.receive(PLAN);
  await tick();
  const body = textOf({ children: asked.at(-1).body, text: undefined });
  assert.ok(body.includes("2 new") && body.includes("3 identical") && body.includes("1 modified"), "the summary counts each group");
  assert.ok(body.includes("OLDER: it would replace a newer one"), "an older replacement is warned about, with both dates");
  assert.ok(body.includes("Nothing is saved until you apply"), "nothing is written before");
  assert.deepStrictEqual(Array.from(env.sent), ["lib_cancel"], "dismissing the review writes nothing");
  assert.deepStrictEqual(Array.from(asked.at(-1).buttons, (b) => b.value), ["cancel", "ok"]);
  assert.deepStrictEqual(Array.from(asked.at(-1).buttons, (b) => b.label), ["Cancel", "Apply"]);
  env.sent.length = 0;
  choice.value = () => "ok";
  env.receive(PLAN);
  await tick();
  assert.deepStrictEqual(Array.from(env.sent), ["lib_apply\twrite\tskip\tupdate"], "the defaults");
  env.sent.length = 0;
  choice.value = (s) => {
    all({ children: s.body })
      .filter((n) => n.tagName === "SELECT")
      .forEach((n, i) => (n.value = ["skip", "copy", "new"][i]));
    return "ok";
  };
  env.receive(PLAN);
  await tick();
  assert.deepStrictEqual(Array.from(env.sent), ["lib_apply\tskip\tcopy\tnew"], "one choice per group");
}

const sendPlan = (extra) =>
  Object.assign(
    {
      event: "lib_send_plan",
      kind: "sounds",
      id: "s1",
      status: "unknown",
      changed: false,
      item: "Kick",
      from: "sounds/Kick.syx",
      machine: "Fake",
      token: "a".repeat(64),
      lines: ["It will be saved as an auto backup first."],
    },
    extra,
  );

async function checkSendPlan(env, asked, choice) {
  env.sent.length = 0;
  choice.value = () => "ok";
  env.receive(sendPlan({}));
  await tick();
  assert.ok(textOf({ children: asked.at(-1).body }).includes("auto backup first"), "the confirmation says where the backup goes");
  assert.strictEqual(asked.at(-1).title, 'Send "Kick" to Live?', "the title names what goes to Live");
  assert.deepStrictEqual(Array.from(env.sent), ["lib_send_apply\tsounds\ts1\t" + "a".repeat(64)]);
  env.sent.length = 0;
  choice.value = () => "cancel";
  env.receive(sendPlan({}));
  await tick();
  assert.deepStrictEqual(Array.from(env.sent), [], "declined: nothing is sent");
  choice.value = () => "ok";
  env.receive(sendPlan({ status: "identical", lines: ["The machine already holds exactly this sound: nothing to send."] }));
  await tick();
  assert.deepStrictEqual(Array.from(env.sent), [], "identical: nothing to send, said so, no apply");
  assert.ok(asked.at(-1).title.includes("Nothing to send"));
  assert.deepStrictEqual(Array.from(asked.at(-1).buttons, (b) => b.label), ["Close"], "never « OK »");
  env.receive(sendPlan({ status: "no_answer", token: "none", lines: ["The machine did not answer."] }));
  await tick();
  assert.ok(asked.at(-1).buttons.some((b) => b.label === "Send without a backup"), "no answer: explicit consent");
  assert.deepStrictEqual(Array.from(env.sent), ["lib_send_apply\tsounds\ts1\tnone"]);
}

function checkJournal(env) {
  env.receive({ event: "lib_done", title: "Rename", lines: ['Renamed sound "A" to "B". To undo: rename it back.'] });
  assert.ok(env.T.libflow.log[0].lines[0].includes("To undo"));
  const journal = withClass(env.root, "lib-status")[0];
  assert.ok(textOf(journal).includes("Rename: Renamed sound"), "the last message shows in the journal");
  env.receive({ event: "error", during: "lib", code: "invalid", message: '"x" is refused: the name is empty' });
  assert.ok(env.T.libflow.log[0].bad && textOf(journal).includes("is refused"), "a refusal is shown with its reason");
}

async function checkFlows(env) {
  const asked = [];
  const choice = { value: () => "cancel" };
  env.T.dialogs.ask = async (spec) => (asked.push(spec), choice.value(spec));
  await checkReview(env, asked, choice);
  await checkSendPlan(env, asked, choice);
  checkJournal(env);
}

/* ---- Live: every command of the old Sound, Beat and Project cards is still sent ---------------------------------- */

function checkLive(env) {
  const need = [
    "fetch_sound",
    "lib_send_check\tsounds\t",
    "fetch_beat",
    "lib_send_check\tbeats\t",
    "receive_project",
    "project_cancel",
    "fake_project_send",
    "fake_project_send_partial",
  ];
  env.sent.length = 0;
  const press = (label) => {
    const found = controls(env.root, label);
    assert.ok(found.length, "no visible button " + label);
    found[0].click();
  };
  env.receive({ event: "sound_opened", file: "k.syx", name: "Kick", size: 300 });
  const beat = { event: "beat", name: "Groove", events: 10, assigned: 2, pads: 32, size: 3000, voice_assign: new Array(32).fill(1) };
  env.receive(Object.assign({}, beat, { event: "beat_opened", file: "g.syx" }));
  press("Ask the Tempest which sound plays");
  press("Send the open file to Live...");
  kindButton(env, "Beats").click();
  press("Ask the Tempest which beat plays");
  press("Send the open file to Live...");
  kindButton(env, "Projects").click();
  press("Wait for Send Project from the Tempest");
  env.receive({ event: "project", state: "listening", mode: "receive", beats: 0, beat: 0, total: 16 });
  press("Cancel");
  press("Play the machine's Send Project (fake machine)");
  press("Play a Send Project with absent beats (fake machine)");
  const sent = new Set(env.sent);
  const missing = need.filter((c) => !sent.has(c));
  assert.deepStrictEqual(missing, [], "commands no longer sent: " + missing);
  assert.ok(
    controls(env.root, "Ask the Tempest which sound plays").every((n) => !isShown(n)),
    "only the strip of the kind shown is visible",
  );
  kindButton(env, "Sounds").click();
  return need.length;
}

function checkCss(uiDir) {
  const css = fs.readFileSync(path.join(uiDir, "library.css"), "utf8");
  const compact = fs.readFileSync(path.join(uiDir, "compact.css"), "utf8");
  assert.ok(/^\.lib-head, \.lib-row \{[^}]*grid-template-columns: ([^;]+);/m.test(css), "head and rows share one grid template");
  assert.ok(/^\.lib-head\.tempest, \.lib-row\.tempest \{[^}]*grid-template-columns/m.test(css), "so do the Tempest pane's");
  assert.ok(/\.dense \.row-item \{[^}]*height: 44px/.test(compact), "rows have a fixed height");
  assert.ok(/\.lib-status \{[^}]*height: 48px/.test(css), "the journal has a fixed height");
  assert.ok(/\.lib-pane-body \{[^}]*; height: clamp\(/.test(css), "the pane bodies have a fixed height");
  assert.ok(/\.lib-list \{[^}]*flex: 1 1 0; min-height: 0;/.test(css), "the list takes what is left and scrolls inside");
  assert.ok(/\.lib-folder \{[^}]*min-height: 44px/.test(css), "folder buttons are at least 44 px");
  assert.ok(/\.lib-row \.ibtn \{ width: 40px; height: 40px; \}/.test(css), "row icon buttons are at least 40 px");
  assert.ok(/\.lib-folder \{[^}]*font: 500 17px/.test(css), "folder names are 17 px");
}

async function main() {
  const uiDir = process.argv[2];
  const env = setup(uiDir);
  assert.deepStrictEqual(Array.from(env.kit.pages, (p) => p.id), ["library"], "one Library page");
  checkSearchAndFilters(env.T.libmodel);
  checkSort(env.T.libmodel);
  checkSelectionAndNames(env.T.libmodel);
  await checkPane(env);
  await checkFlows(env);
  const commands = checkLive(env);
  checkCss(uiDir);
  console.log("ok: logic, 320-item pane in folders, flows, journal, " + commands + " Live commands, geometry");
}

main().catch((e) => {
  console.error(e.stack);
  process.exit(1);
});

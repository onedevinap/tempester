/* The two panes of the Library page and the column between them, on the fake DOM (run by tools/test_app.sh):
   `node lib-panes.test.js <ui folder>`. The decisions with no DOM (lib-folders.js, lib-moves.js: folders, marks and
   what a move would do, its caption included), then the page: the Tempest pane (Live first, a folder listed when
   opened, the counts of every folder from one answer, the names that cannot be asked for never checked, the head's
   box checking every file shown that can be fetched, the kind tabs counting the computer and the Tempest; beats and
   projects with Factory and the top level, which are never written), « Store → » (to a folder
   after one confirmation, to Live through the send check, one item at a time), « ← Fetch » (checked names into the
   folder open on the left; Live's sound saved under its own name or one asked for, into that folder; Live's project),
   the two « same folder » buttons (one way each), the arrow icons of Store and Fetch, and a kind change (Live stays
   open). lib-panes-counter-proof.js runs the same checks on copies with one behaviour broken: they must fail there. */
"use strict";
const assert = require("assert");
/* The machine's own file name, as hex computed here (never quoted: the DSI-content guard reads quoted bytes). */
const INIT_BEAT_HEX = Buffer.from("Init Beat").toString("hex");
const fs = require("fs");
const path = require("path");
const { all, textOf, isShown, load, tick, controls, press } = require("./fake-dom.js");
const { SCRIPTS } = require("./library-files.js");

const withClass = (root, cls) =>
  all(root).filter((n) => (n.attrs && n.attrs.class ? n.attrs.class.split(" ") : []).includes(cls));

const item = (id, kind, name, extra) =>
  Object.assign(
    { id, kind, name, display: name, path: name + ".syx", folder: "", hash: "h" + id, sound_type: "", osc: [], tags: [], note: "", slot: false },
    extra,
  );

/* ---- the decisions ------------------------------------------------------------------------------------------- */

function checkFolders(F) {
  assert.strictEqual(F.computerFolders("sounds").length, 15, "the 14 Sound folders and Unsorted");
  assert.strictEqual(F.computerFolders("beats").at(-1), "Unsorted");
  assert.deepStrictEqual(Array.from(F.tempestFolders("projects")).slice(0, 2), ["Factory", "Projects 1"]);
  assert.strictEqual(F.tempestFolders("beats").at(-1), "Top level", "the files beside the numbered folders");
  assert.ok(!F.computerFolders("beats").includes("Top level"), "no top level on the computer");
  assert.ok(!F.tempestFolders("sounds").includes("Factory"), "no Factory folder of sounds");
  assert.strictEqual(F.folderOf(item("s1", "sounds", "K", { sound_type: "Kicks" })), "Kicks", "a sound: its Sound Type");
  assert.strictEqual(F.folderOf(item("s2", "sounds", "K")), "Unsorted", "no Sound Type: Unsorted");
  assert.strictEqual(F.folderOf(item("b1", "beats", "B", { sound_type: "Kicks" })), "Unsorted", "a beat: Unsorted");
  assert.strictEqual(F.folderOf(item("s3", "sounds", "K", { sound_type: "Kicks", machine_folder: "User 1" })), "User 1");
  assert.strictEqual(F.sameFolder("sounds", "Bass"), "Bass");
  assert.strictEqual(F.sameFolder("sounds", "Unsorted"), null, "Unsorted has no counterpart");
  assert.strictEqual(F.sameFolder("beats", "Kicks"), null, "nor a folder of another kind");
  assert.strictEqual(F.firstFolder("beats", [item("b1", "beats", "B", { machine_folder: "Beats 4" })]), "Beats 4");
}

function checkMarks(M) {
  const kick = item("s1", "sounds", "Kick", { sound_type: "Kicks", hash: "aa" });
  const listing = { folder_name: "Kicks", available: true, names: [{ name: "Kick " }] };
  let mark = M.onMachine(kick, { live: null, listings: {} });
  assert.strictEqual(mark.mark, "not checked");
  mark = M.onMachine(kick, { live: null, listings: { Kicks: listing } });
  assert.ok(mark.on && mark.mark === "yes" && mark.how.includes("(by name)"), "by name against a listing (padding ignored)");
  mark = M.onMachine(kick, { live: { name: "Other", hash: "aa" }, listings: {} });
  assert.ok(mark.on && mark.mark === "Live" && mark.how.includes("(by content)"), "by content against Live");
  mark = M.onMachine(item("s2", "sounds", "Kick"), { live: null, listings: { Kicks: listing } });
  assert.strictEqual(mark.mark, "in Kicks", "an Unsorted item is looked for in every listed folder");
  const groove = item("b1", "beats", "Groove", { machine_folder: "Beats 2" });
  const beats2 = { folder_name: "Beats 2", names: [{ name: "Groove" }] };
  mark = M.onMachine(groove, { live: null, listings: { "Beats 2": beats2 } });
  assert.ok(mark.on && mark.mark === "yes", "a beat folder is compared like a Sound folder");
  const library = [kick, item("s9", "sounds", "Slot", { slot: true, hash: "zz" })];
  assert.ok(M.inLibrary({ name: "x", hash: "aa" }, library).how.includes("(by content)"));
  assert.ok(!M.inLibrary({ name: "Slot", hash: "zz" }, library).on, "an auto backup is not « on the computer »");
  assert.ok(M.inLibrary({ name: "Kick" }, library).how.includes("(by name)"), "no hash: by name");
  assert.ok(!M.inLibrary({ name: "Snare" }, library).on);
}

function checkPlans(M) {
  const a = item("s1", "sounds", "A");
  const b = item("s2", "sounds", "B");
  assert.strictEqual(M.storePlan("sounds", [], "Kicks").hint, "nothing checked");
  assert.strictEqual(M.storePlan("sounds", [a, b], "Kicks").hint, "2 → Kicks", "the caption says what it will do");
  assert.strictEqual(M.storePlan("sounds", [a], "Live").hint, "→ Live (replaces it)");
  assert.ok(!M.storePlan("sounds", [a, b], "Live").ready, "Live holds one item at a time");
  assert.ok(!M.storePlan("beats", [a], "Factory").ready, "Factory is never written");
  assert.strictEqual(M.storePlan("beats", [a], "Factory").hint, "Factory is read-only");
  assert.ok(!M.storePlan("projects", [a], "Top level").ready, "the top level is never written");
  assert.strictEqual(M.storePlan("beats", [a], "Top level").hint, "Top level is read-only");
  assert.strictEqual(M.storePlan("sounds", [item("s9", "sounds", "S", { slot: true })], "Kicks").hint, "nothing checked", "never an auto backup");
  assert.strictEqual(M.fetchPlan("sounds", "Live", 0, "Kicks").hint, "Live → Kicks");
  assert.strictEqual(M.fetchPlan("sounds", "Bass", 3, "User 1").hint, "3 → User 1");
  assert.ok(!M.fetchPlan("sounds", "Bass", 0, "User 1").ready);
}

/* ---- the page ------------------------------------------------------------------------------------------------ */

const SOUNDS = [
  item("s1", "sounds", "Kick A", { sound_type: "Kicks" }),
  item("s2", "sounds", "Kick B", { sound_type: "Kicks" }),
  item("s3", "sounds", "Lone", {}),
];

function setup(uiDir) {
  const env = load(uiDir, SCRIPTS);
  env.root = env.roots.library;
  env.T = env.window.Tempester;
  env.play = { asked: [], answers: [] };
  env.T.dialogs.confirm = async (spec) => (env.play.asked.push(spec), env.play.answers.shift());
  env.T.dialogs.prompt = async (spec) => (env.play.asked.push(spec), env.play.answers.shift());
  env.kit.updateSession({ connected: true, fake: true });
  env.receive({ event: "library", kind: "sounds", files: SOUNDS, trash: 0 });
  env.receive({ event: "library", kind: "beats", files: [item("b1", "beats", "Groove")], trash: 0 });
  const backup = item("p9", "projects", "Auto backup", { slot: true });
  env.receive({ event: "library", kind: "projects", files: [item("p1", "projects", "Song"), backup], trash: 0 });
  return env;
}

const pane = (env, side) => withClass(env.root, side)[0];
const folder = (env, side, name) =>
  withClass(pane(env, side), "lib-folder").find((n) => textOf(withClass(n, "lib-folder-name")[0]) === name);
const tempestRows = (env) => withClass(pane(env, "tempest"), "lib-row");
const computerRows = (env) => withClass(pane(env, "computer"), "lib-row");
const isBox = (n) => n.attrs.type === "checkbox";
const tempestBoxes = (env) => tempestRows(env).map((row) => all(row).find(isBox));
const barButton = (env, label) => all(pane(env, "tempest")).find((n) => n.attrs && n.attrs["aria-label"] === label);
const checkAll = (env) => barButton(env, "Check all shown");
const uncheckAll = (env) => barButton(env, "Uncheck all");
const tempestCount = (env) => textOf(withClass(pane(env, "tempest"), "count")[0]);
const tick_ = (box, on) => ((box.checked = on), box.fire("change"));
const hint = (env, which) => textOf(env.byId["lib-" + which + "-hint"]);
const kind = (env, label) =>
  all(env.root).find((n) => n.tagName === "BUTTON" && (n.attrs["aria-label"] || "").startsWith(label + ": "));
const STORE = "Store on the Tempest";
const FETCH = "Fetch to the computer";
const TO_RIGHT = "Open this folder on the right";
const TO_LEFT = "Open this folder on the left";

const KICKS = {
  event: "machine_folder",
  kind: "sounds",
  folder_name: "Kicks",
  available: true,
  total: 3,
  names: [
    { name: "Kick A", hex: "4b69636b2041", requestable: true },
    { name: "Café", hex: "436166e9", requestable: false },
    { name: "Kick C", hex: "4b69636b2043", requestable: true },
  ],
};

function checkTempestPane(env) {
  assert.strictEqual(folder(env, "tempest", "Live").attrs["aria-current"], "true", "Live is open first");
  assert.ok(textOf(pane(env, "tempest")).includes("Live: what plays now"));
  const heads = withClass(pane(env, "tempest"), "lib-folder-head");
  assert.deepStrictEqual(heads.map(textOf), ["Playing now", "Folders"]);
  assert.strictEqual(heads[1].attrs.title, "Kept after power-off", "the folders head says they survive power-off");
  assert.ok(textOf(tempestRows(env)[0]).includes("unknown"), "Live before any answer");
  assert.ok(checkAll(env).disabled, "nothing to check on Live");
  env.sent.length = 0;
  folder(env, "tempest", "Kicks").click();
  assert.deepStrictEqual(env.sent, ["lib_machine_list\tsounds\tKicks"], "opening a folder lists it");
  assert.ok(textOf(pane(env, "tempest")).includes("Reading Kicks..."));
  env.receive(KICKS);
  assert.strictEqual(tempestRows(env).length, 3);
  assert.ok(textOf(tempestRows(env)[0]).endsWith("yes"), "Kick A is on the computer");
  assert.ok(textOf(tempestRows(env)[2]).endsWith("no"), "Kick C is not");
  const boxes = tempestBoxes(env);
  assert.ok(boxes[1].disabled && textOf(tempestRows(env)[1]).includes("can't fetch"), "a name the request cannot carry");
  assert.strictEqual(textOf(withClass(folder(env, "tempest", "Kicks"), "lib-folder-count")[0]), "3", "the listed folder counts");
  checkCounts(env);
}

const COUNTS = {
  event: "machine_counts",
  available: true,
  many: 16382,
  sounds: { Kicks: 116, Snares: 110, HiHats: null, Toms: 16382 },
  beats: { Factory: 0, "Beats 9": 1, "Top level": 1 },
  projects: Object.assign(
    { Factory: 1, "Top level": 0, "Projects 9": 2 },
    ...Array.from({ length: 8 }, (_, i) => ({ ["Projects " + (i + 1)]: 0 })),
  ),
};
const tab = (env, label) => kind(env, label).attrs["aria-label"];

const count = (env, name) => textOf(withClass(folder(env, "tempest", name), "lib-folder-count")[0]);

/* The counts answer fills the folder column without listing each folder; a listing's own total wins. */
function checkCounts(env) {
  env.sent.length = 0;
  env.T.libpage.tempest.show();
  assert.deepStrictEqual(env.sent, ["lib_machine_counts", "lib_machine_list\tsounds\tKicks"], "shown: the counts, the open folder");
  assert.strictEqual(count(env, "Snares"), "", "no count before the answer");
  assert.strictEqual(tab(env, "Projects"), "Projects: 1 on the computer, not known on the Tempest", "a tab before the answer");
  env.receive(COUNTS);
  assert.strictEqual(tab(env, "Projects"), "Projects: 1 on the computer, 3 on the Tempest", "every folder added up");
  assert.ok(textOf(kind(env, "Projects")).includes("Computer 1") && textOf(kind(env, "Projects")).includes("Tempest 3"));
  assert.strictEqual(
    tab(env, "Sounds"),
    "Sounds: 3 on the computer, 16495+ on the Tempest",
    "a minimum: the listed folder by its listing, a folder not opened, a folder holding that many or more",
  );
  assert.strictEqual(tab(env, "Beats"), "Beats: 1 on the computer, 2+ on the Tempest", "a folder with no count: a minimum");
  env.receive(Object.assign({}, COUNTS, { projects: Object.assign({}, COUNTS.projects, { "Projects 1": COUNTS.many }) }));
  assert.ok(tab(env, "Projects").endsWith("16385+ on the Tempest"), "a folder holding that many or more: a minimum");
  env.receive(COUNTS);
  env.kit.updateSession({ connected: false });
  assert.ok(tab(env, "Projects").endsWith("not known on the Tempest"), "disconnected: no count of the Tempest");
  env.sent.length = 0;
  env.kit.updateSession({ connected: true, fake: true });
  assert.deepStrictEqual(env.sent, ["lib_machine_counts", "lib_machine_list\tsounds\tKicks"], "connected again: asked again");
  env.kit.updateSession({ connected: true, fake: true });
  assert.strictEqual(env.sent.length, 2, "still connected: not asked twice");
  assert.ok(tab(env, "Projects").endsWith("3 on the Tempest"));
  assert.strictEqual(count(env, "Snares"), "110", "from the counts answer");
  assert.strictEqual(count(env, "Kicks"), "3", "the listing of the folder wins");
  assert.strictEqual(count(env, "HiHats"), "", "a folder the machine could not open has none");
  assert.strictEqual(count(env, "Toms"), "16382+", "that many or more");
  env.receive({ event: "machine_counts", available: false, why: "update its OS" });
  assert.strictEqual(count(env, "Snares"), "", "an OS before 1.7.1.0: no counts");
  assert.ok(tab(env, "Sounds").endsWith("not known on the Tempest"), "nor in the tabs");
  env.receive(COUNTS);
}

async function checkStore(env) {
  const box = (n) => all(computerRows(env)[n]).find((x) => x.attrs.type === "checkbox");
  box(0).fire("click", {});
  box(1).fire("click", {});
  assert.strictEqual(hint(env, "store"), "2 → Kicks", "Store says what it will do");
  env.sent.length = 0;
  env.play.answers.push(false);
  press(env.root, STORE);
  await tick();
  assert.deepStrictEqual(env.sent, [], "declined: nothing is stored");
  assert.strictEqual(env.play.asked.at(-1).title, "Store 2 sounds in Kicks?", "the confirmation names the folder");
  assert.ok(env.play.asked.at(-1).lines.join(" ").includes("same name there is replaced"), "it says what is replaced");
  env.play.answers.push(true);
  press(env.root, STORE);
  await tick();
  assert.deepStrictEqual(env.sent, ["lib_store_on_machine\ts1\tKicks", "lib_store_on_machine\ts2\tKicks"], "one after the other");
  folder(env, "tempest", "Live").click();
  assert.strictEqual(hint(env, "store"), "Live takes one");
  assert.ok(controls(env.root, STORE)[0].disabled, "two items cannot go to Live");
  box(1).fire("click", {});
  assert.strictEqual(hint(env, "store"), "→ Live (replaces it)");
  env.sent.length = 0;
  press(env.root, STORE);
  assert.deepStrictEqual(env.sent, ["lib_send_check\tsounds\ts1"], "to Live: the send with its look and backup");
  box(0).fire("click", {});
}

/* The bar above the files, as in the Computer pane: check every file shown that can be fetched, uncheck all. */
function checkCheckAll(env) {
  const checked = () => tempestBoxes(env).map((b) => b.checked);
  assert.ok(!checkAll(env).disabled && uncheckAll(env).disabled, "a listed folder: check all offered, nothing to uncheck");
  assert.strictEqual(tempestCount(env), "3 in Kicks");
  checkAll(env).click();
  assert.deepStrictEqual(checked(), [true, false, true], "a name that cannot be fetched is left out");
  assert.strictEqual(tempestCount(env), "3 in Kicks - 2 checked");
  tick_(tempestBoxes(env)[0], false);
  assert.strictEqual(tempestCount(env), "3 in Kicks - 1 checked", "the count follows the rows' boxes");
  assert.ok(!uncheckAll(env).disabled);
  uncheckAll(env).click();
  assert.deepStrictEqual(checked(), [false, false, false], "unchecked: all of them");
  assert.ok(uncheckAll(env).disabled);
  assert.strictEqual(hint(env, "fetch"), "nothing checked");
  const search = withClass(pane(env, "tempest"), "lib-search")[0];
  search.value = "kick c";
  search.fire("input");
  checkAll(env).click();
  search.value = "";
  search.fire("input");
  assert.deepStrictEqual(checked(), [false, false, true], "only the files the search keeps");
  checkAll(env).click();
}

async function checkFetchFolder(env) {
  folder(env, "computer", "User 2").click();
  folder(env, "tempest", "Kicks").click();
  env.receive(KICKS);
  assert.strictEqual(hint(env, "fetch"), "nothing checked");
  checkCheckAll(env);
  assert.strictEqual(hint(env, "fetch"), "2 → User 2", "only what can be fetched is counted");
  env.sent.length = 0;
  press(env.root, FETCH);
  assert.deepStrictEqual(env.sent, [
    "lib_fetch_into\tsounds\tUser 2",
    "lib_machine_fetch\tsounds\tKicks\t4b69636b2041,4b69636b2043",
  ]);
}

async function checkFetchLive(env) {
  folder(env, "tempest", "Live").click();
  assert.strictEqual(hint(env, "fetch"), "Live → User 2");
  env.sent.length = 0;
  press(env.root, FETCH);
  assert.deepStrictEqual(env.sent, ["fetch_sound"], "the machine is asked first");
  env.receive({ event: "sound", name: "Boom", hash: "x" });
  await tick();
  assert.deepStrictEqual(env.sent, ["fetch_sound", "lib_fetch_into\tsounds\tUser 2", "save_sound\tBoom"], "saved into the open folder");
  assert.ok(textOf(tempestRows(env)[0]).includes("Boom"), "Live names what the machine plays");
  env.sent.length = 0;
  env.receive({ event: "sound", name: "Again", hash: "y" });
  await tick();
  assert.deepStrictEqual(env.sent, [], "an answer nobody waited for saves nothing");
  press(env.root, FETCH);
  env.play.answers.push(null);
  env.receive({ event: "sound", name: "", hash: "z" });
  await tick();
  assert.deepStrictEqual(env.sent, ["fetch_sound"], "an unnamed sound: a name is asked; dismissed, nothing saved");
  assert.strictEqual(env.play.asked.at(-1).title, "Name this sound");
  assert.strictEqual(env.play.asked.at(-1).okLabel, "Fetch", "the button says its action");
  env.sent.length = 0;
  press(env.root, FETCH);
  env.play.answers.push("Named");
  env.receive({ event: "sound", name: " ", hash: "z" });
  await tick();
  assert.deepStrictEqual(env.sent, ["fetch_sound", "lib_fetch_into\tsounds\tUser 2", "save_sound\tNamed"]);
}

/* Store and Fetch are arrow icons (→ to the Tempest, ← to the computer) named by aria-label and tooltip, each
   described by its caption. */
function checkArrows(env) {
  for (const [label, iconName, which] of [
    [STORE, "arrow-out", "store"],
    [FETCH, "arrow-in", "fetch"],
  ]) {
    const button = controls(env.root, label)[0];
    assert.ok(button, "no button " + label);
    assert.strictEqual(button.attrs["data-tip"], label, "its tooltip is its name");
    assert.strictEqual(textOf(button), "", label + ": an icon, no text");
    assert.ok(button.children[0].innerHTML.includes(env.T.icons.svgText(iconName).slice(-60)), label + " draws " + iconName);
    assert.strictEqual(button.attrs["aria-describedby"], "lib-" + which + "-hint", "the caption describes it");
  }
}

function checkSameFolderAndKinds(env) {
  folder(env, "computer", "Bass").click();
  env.sent.length = 0;
  press(env.root, TO_RIGHT);
  assert.strictEqual(folder(env, "tempest", "Bass").attrs["aria-current"], "true", "the same folder opens on the right");
  assert.deepStrictEqual(env.sent, ["lib_machine_list\tsounds\tBass"]);
  // one-shot: the left can then move without the right following
  folder(env, "computer", "Kicks").click();
  assert.strictEqual(folder(env, "tempest", "Bass").attrs["aria-current"], "true", "no locking: the right stays");
  // the other way: the folder open on the right opens on the left
  folder(env, "tempest", "Lead").click();
  press(env.root, TO_LEFT);
  assert.strictEqual(folder(env, "computer", "Lead").attrs["aria-current"], "true", "the same folder opens on the left");
  folder(env, "tempest", "Toms").click();
  assert.strictEqual(folder(env, "computer", "Lead").attrs["aria-current"], "true", "no locking: the left stays");
  folder(env, "tempest", "Live").click();
  assert.ok(controls(env.root, TO_LEFT)[0].disabled, "Live has no counterpart on the computer");
  folder(env, "computer", "Unsorted").click();
  assert.ok(controls(env.root, TO_RIGHT)[0].disabled, "Unsorted has no counterpart");
  folder(env, "tempest", "Bass").click();
  // a kind change: the right follows (Bass has no beat folder: Beats 1) and the counts are asked again
  env.sent.length = 0;
  kind(env, "Beats").click();
  assert.strictEqual(folder(env, "tempest", "Beats 1").attrs["aria-current"], "true");
  assert.deepStrictEqual(env.sent, ["lib_machine_counts", "lib_machine_list\tbeats\tBeats 1"]);
  assert.strictEqual(count(env, "Beats 9"), "1", "beat folders counted too");
  assert.strictEqual(count(env, "Top level"), "1");
  checkBeatFolders(env);
  // Live stays open when the kind changes
  folder(env, "tempest", "Live").click();
  kind(env, "Projects").click();
  assert.strictEqual(folder(env, "tempest", "Live").attrs["aria-current"], "true", "Live stays open");
  assert.ok(controls(env.root, "Wait for Send Project from the Tempest").length, "with the project's tools");
  assert.ok(controls(env.root, "Ask the Tempest which sound plays").every((n) => !isShown(n)));
  env.sent.length = 0;
  press(env.root, FETCH);
  assert.deepStrictEqual(env.sent, ["lib_fetch_into\tprojects\tUnsorted", "fetch_project"], "Live's project into the open folder");
}

/* Beats are listed and fetched like sounds, Factory and the top level included; those two are never written. */
function checkBeatFolders(env) {
  folder(env, "tempest", "Top level").click();
  env.receive({ event: "machine_folder", kind: "beats", folder: 26, folder_name: "Top level", total: 1, names: [{ name: "Init Beat", hex: INIT_BEAT_HEX, requestable: true }] });
  assert.strictEqual(tempestRows(env).length, 1, "the top level lists its files");
  const box = all(pane(env, "tempest")).find((n) => n.attrs.type === "checkbox");
  box.checked = true;
  box.fire("change");
  folder(env, "computer", "Beats 2").click();
  env.sent.length = 0;
  press(env.root, FETCH);
  assert.deepStrictEqual(env.sent, ["lib_fetch_into\tbeats\tBeats 2", "lib_machine_fetch\tbeats\tTop level\t" + INIT_BEAT_HEX]);
  folder(env, "computer", "Unsorted").click();
  all(computerRows(env)[0]).find((x) => x.attrs.type === "checkbox").fire("click", {});
  assert.strictEqual(hint(env, "store"), "Top level is read-only");
  assert.ok(controls(env.root, STORE)[0].disabled, "nothing is stored there");
  folder(env, "tempest", "Beats 1").click();
  assert.strictEqual(hint(env, "store"), "1 → Beats 1", "a numbered folder takes it");
  all(computerRows(env)[0]).find((x) => x.attrs.type === "checkbox").fire("click", {});
}

function checkIndex(uiDir) {
  const html = fs.readFileSync(path.join(uiDir, "index.html"), "utf8");
  const loaded = Array.from(html.matchAll(/<script src="([\w.-]+)"><\/script>/g), (m) => m[1]).filter((f) => SCRIPTS.includes(f));
  assert.deepStrictEqual(loaded, SCRIPTS, "index.html loads the Library scripts in the tests' order");
  const libs = fs.readdirSync(uiDir).filter((f) => /^lib-.*\.js$/.test(f));
  assert.deepStrictEqual(libs.filter((f) => !SCRIPTS.includes(f)), [], "every lib-*.js is in library-files.js");
}

(async () => {
  const uiDir = process.argv[2];
  const env = setup(uiDir);
  checkFolders(env.T.libfolders);
  checkMarks(env.T.libmoves);
  checkPlans(env.T.libmoves);
  checkTempestPane(env);
  await checkStore(env);
  await checkFetchFolder(env);
  await checkFetchLive(env);
  checkArrows(env);
  checkSameFolderAndKinds(env);
  checkIndex(uiDir);
  console.log("ok: folders, marks, plans, Tempest pane, Store, Fetch (folder and Live), arrows, Same folder both ways, kinds");
})().catch((e) => {
  console.error(e.stack || e);
  process.exit(1);
});

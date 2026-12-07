/* The kit builder (lib-kit.js) and the export buttons of the Library, on the fake DOM (run by tools/test_app.sh):
   `node lib-kit.test.js <ui folder>`. The decisions (what goes on which pad, the 32 entries Rust takes), the dialog
   (select then click, drag and drop, 16 or 32 pads, Cancel sends nothing; the category, tag and favourites filters
   narrow the list and what Fill takes; Listen plays a selected sound on a lent pad and gives it back) and the two-step flow with Rust (check,
   then apply with the token the check returned, never when the plan is declined). lib-kit-counter-proof.js runs these
   checks on copies with one behaviour broken: they must fail there. */
"use strict";
const assert = require("assert");
const { all, textOf, load, tick, press } = require("./fake-dom.js");
const { SCRIPTS } = require("./library-files.js");

const FILES = SCRIPTS;

const sound = (n, type) => ({
  id: "s" + n,
  display: "Sound " + n,
  sound_type: type || "Kicks",
  folder: "",
  slot: false,
});
const SOUNDS = [sound(1), sound(2, "Snares"), sound(3, "HiHats"), sound(4)];
const KEEP32 = (entries) =>
  Array.from({ length: 32 }, (_, i) => entries[i] || "_").join(",");

function checkModel(libkit) {
  const k = libkit.createKit(16);
  libkit.assign(k, 0, SOUNDS[0]);
  libkit.assign(k, 20, SOUNDS[1]);
  assert.strictEqual(libkit.ids(k), KEEP32({ 0: "s1" }), "pad 21 is out of 16");
  libkit.setCount(k, 32);
  libkit.assign(k, 31, SOUNDS[1]);
  assert.strictEqual(libkit.ids(k), KEEP32({ 0: "s1", 31: "s2" }));
  assert.strictEqual(libkit.filled(k), 2);
  libkit.setCount(k, 16);
  assert.strictEqual(libkit.ids(k), KEEP32({ 0: "s1" }), "pads 17-32 dropped");
  libkit.setCount(k, 32);
  assert.strictEqual(libkit.filled(k), 1, "pad 32 is empty again after 16 -> 32");
  libkit.setCount(k, 16);
  const many = Array.from({ length: 20 }, (_, i) => sound(100 + i));
  libkit.fill(k, many);
  libkit.setCount(k, 32);
  assert.strictEqual(libkit.filled(k), 16, "fill stops at the 16 pads in use");
  libkit.setCount(k, 16);
  libkit.clearAll(k);
  libkit.fill(k, SOUNDS);
  assert.strictEqual(
    libkit.ids(k),
    KEEP32({ 0: "s1", 1: "s2", 2: "s3", 3: "s4" }),
    "fill in order",
  );
  libkit.clear(k, 1);
  assert.strictEqual(libkit.ids(k).split(",")[1], "_");
  libkit.clearAll(k);
  assert.strictEqual(libkit.filled(k), 0);
  assert.deepStrictEqual(
    libkit.matching(SOUNDS, "snares").map((s) => s.id),
    ["s2"],
    "search by type",
  );
  assert.deepStrictEqual(
    libkit.matching([Object.assign({}, SOUNDS[0], { slot: true })], ""),
    [],
    "an auto backup slot is not a sound to pick",
  );
}

/* A library as the Library page holds it: Sound Types, a sound fetched from a machine folder, tags, a favourite. */
const lib = (n, extra) => Object.assign(sound(n), { kind: "sounds", tags: [] }, extra);
const TAGGED = [
  lib(1, { tags: ["deep"], favourite: true }),
  lib(2, { sound_type: "Snares", tags: ["live", "deep"] }),
  lib(3, { machine_folder: "User 1" }),
  lib(4, { sound_type: "" }),
  lib(5, { sound_type: "Bass", tags: ["hidden"], slot: true }),
];

function checkFilters(libkit) {
  const ids = (filters, query) => libkit.matching(TAGGED, query || "", filters).map((s) => s.id);
  assert.deepStrictEqual(ids({}), ["s1", "s2", "s3", "s4"], "no filter: every sound");
  assert.deepStrictEqual(ids({ category: "Kicks" }), ["s1"], "a category: the Library's folder, not the Sound Type alone");
  assert.deepStrictEqual(ids({ category: "User 1" }), ["s3"], "the machine folder a sound was fetched from");
  assert.deepStrictEqual(ids({ category: "Unsorted" }), ["s4"]);
  assert.deepStrictEqual(ids({ tag: "deep" }), ["s1", "s2"]);
  assert.deepStrictEqual(ids({ tag: "deep", category: "Snares" }), ["s2"], "filters add up");
  assert.deepStrictEqual(ids({ favourites: true }), ["s1"]);
  assert.deepStrictEqual(ids({}, "live"), ["s2"], "the search reads the tags");
  assert.deepStrictEqual(ids({ tag: "deep" }, "sound 1"), ["s1"], "search and filter together");
  assert.strictEqual(
    JSON.stringify(libkit.facets(TAGGED)),
    JSON.stringify({ categories: ["Kicks", "Snares", "User 1", "Unsorted"], tags: ["deep", "live"] }),
    "the menus: categories in the Library's order, tags in use, never from an auto backup",
  );
}

async function checkFilterDialog(env) {
  const libkit = env.window.Tempester.libkit;
  const names = (root) => byClass(root, "kit-sound").map((n) => textOf(n.children[0]));
  const menu = (root, label) => all(root).find((n) => n.tagName === "SELECT" && n.attrs["aria-label"] === label);
  const choose = (select, value) => ((select.value = value), select.fire("change"));
  const start = env.sent.length;
  playUser(env, (root) => {
    assert.deepStrictEqual(
      menu(root, "Category").children.map(textOf),
      ["All categories", "Kicks", "Snares", "User 1", "Unsorted"],
    );
    choose(menu(root, "Tag"), "deep");
    assert.deepStrictEqual(names(root), ["Sound 1", "Sound 2"], "the tag narrows the list");
    choose(menu(root, "Category"), "Snares");
    assert.deepStrictEqual(names(root), ["Sound 2"]);
    choose(menu(root, "Category"), "");
    choose(menu(root, "Tag"), "");
    const fav = all(root).find((n) => textOf(n) === "Favourites only" && n.tagName === "BUTTON");
    fav.fire("click");
    assert.strictEqual(fav.attrs["aria-pressed"], "true");
    assert.deepStrictEqual(names(root), ["Sound 1"], "favourites only");
    press(root, "Fill the pads with the listed sounds");
    return "write";
  });
  await libkit.open(TAGGED);
  assert.deepStrictEqual(Array.from(env.sent).slice(start), ["lib_kit_check\t" + KEEP32({ 0: "s1" })], "Fill takes the filtered list");
  playUser(env, (root) => {
    assert.ok(!menu(root, "Tag"), "no tag in the library: no tag menu");
    return "cancel";
  });
  await libkit.open(SOUNDS);
}

const byClass = (root, name) =>
  all(root).filter((n) => (n.attrs.class || "").split(/\s+/).includes(name));

/* Plays the user in the dialog: `script(body, buttons)` acts, and the answer is the button value it returns. */
function playUser(env, script) {
  const dialogs = env.window.Tempester.dialogs;
  dialogs.ask = async (spec) => {
    const root = { children: spec.body, attrs: {}, tagName: "DIV" };
    return script(root, spec);
  };
}

async function checkDialog(env) {
  const libkit = env.window.Tempester.libkit;
  const dialogs = env.window.Tempester.dialogs;
  const start = env.sent.length;
  let seen = null;
  playUser(env, (root, spec) => {
    const rows = byClass(root, "kit-sound");
    assert.strictEqual(rows.length, 4, "the four sounds are listed");
    rows[1].fire("click"); // Sound 2
    let tiles = byClass(root, "kit-pad");
    assert.strictEqual(tiles.length, 16, "16 pads at first");
    tiles[0].fire("click"); // pad 1 gets Sound 2
    byClass(root, "kit-sound")[2].fire("dragstart", {
      dataTransfer: { setData() {} },
    });
    byClass(root, "kit-pad")[9].fire("drop", {
      dataTransfer: { getData: () => "s3" },
      preventDefault() {},
    });
    const seg = byClass(root, "seg")[0].children;
    seg[1].fire("click"); // 32 pads
    assert.strictEqual(byClass(root, "kit-pad").length, 32);
    tiles = byClass(root, "kit-pad");
    tiles[31].fire("click"); // Sound 3 is still selected (drag selected it)
    assert.ok(
      textOf(tiles[0]).includes("Sound 2") || textOf(byClass(root, "kit-pad")[0]).includes("Sound 2"),
      "the pad shows the sound's name",
    );
    assert.ok(
      textOf(byClass(root, "kit-pad")[0]).includes("Snares"),
      "and its type",
    );
    seen = textOf(byClass(root, "kit-count")[0]);
    return "write";
  });
  await libkit.open(SOUNDS);
  assert.ok(seen.includes("3 of 32"), "count shown: " + seen);
  assert.deepStrictEqual(Array.from(env.sent).slice(start), [
    "lib_kit_check\t" + KEEP32({ 0: "s2", 9: "s3", 31: "s3" }),
  ]);

  const before = env.sent.length;
  playUser(env, (root) => {
    byClass(root, "kit-sound")[0].fire("click");
    byClass(root, "kit-pad")[0].fire("click");
    return "cancel";
  });
  await libkit.open(SOUNDS);
  assert.strictEqual(env.sent.length, before, "Cancel sends nothing");

  const plan = {
    event: "lib_kit_plan",
    kind: "beats",
    status: "unknown",
    changed: false,
    item: "Kit of 3 sound(s)",
    from: "the library",
    machine: "Beat",
    token: "a".repeat(64),
    lines: ["x"],
  };
  const confirmed = [];
  dialogs.sendPlan = async (p) => (confirmed.push(p), true);
  env.receive(plan);
  await tick();
  assert.strictEqual(confirmed.length, 1);
  assert.strictEqual(
    env.sent.at(-1),
    "lib_kit_apply\t" + KEEP32({ 0: "s2", 9: "s3", 31: "s3" }) + "\t" + "a".repeat(64),
    "the apply carries the kit asked for and the token the check saw",
  );
  const sentCount = env.sent.length;
  dialogs.sendPlan = async () => false;
  env.receive(plan);
  await tick();
  assert.strictEqual(env.sent.length, sentCount, "declined: nothing is applied");
}

/* Listen: off at first; on, a sound that gets selected is played (Rust finds the pad); Rust's answer and its refusal
   show in the dialog; closing puts the pad's sound back before the kit is checked, and only when a pad was lent. */
async function checkListen(env) {
  const libkit = env.window.Tempester.libkit;
  const labelled = (root, start) => all(root).find((n) => (n.attrs["aria-label"] || "").startsWith(start));
  const start = env.sent.length;
  const said = [];
  playUser(env, (root) => {
    const rows = () => byClass(root, "kit-sound");
    const status = () => textOf(byClass(root, "kit-heard")[0]);
    rows()[0].fire("click");
    assert.strictEqual(env.sent.length, start, "Listen is off at first: a selection sends nothing");
    const toggle = labelled(root, "Listen:");
    toggle.fire("click");
    assert.strictEqual(toggle.attrs["aria-pressed"], "true");
    assert.strictEqual(toggle.attrs["aria-label"], "Stop listening");
    rows()[1].fire("click");
    rows()[1].fire("click"); // deselected: nothing to hear
    rows()[2].fire("click");
    rows()[3].fire("dragstart", { dataTransfer: { setData() {} } });
    env.receive({ event: "lib_audition", id: "s3", pad: 4 });
    said.push(status());
    env.receive({ event: "error", during: "lib", code: "none", message: "set Pad Function to 16 Sounds" });
    said.push(status());
    env.receive({ event: "error", during: "fetch_sound", code: "none", message: "elsewhere" });
    said.push(status());
    byClass(root, "kit-pad")[0].fire("click");
    return "write";
  });
  await libkit.open(SOUNDS);
  assert.deepStrictEqual(Array.from(env.sent).slice(start), [
    "lib_audition\ts2",
    "lib_audition\ts3",
    "lib_audition_end",
    "lib_kit_check\t" + KEEP32({ 0: "s4" }),
  ]);
  assert.deepStrictEqual(said, [
    "Playing Sound 3 on pad 5.",
    "set Pad Function to 16 Sounds",
    "set Pad Function to 16 Sounds",
  ]);
  env.receive({ event: "lib_audition", id: "s3", pad: 4 }); // a late answer finds no dialog: nothing breaks

  const before = env.sent.length;
  playUser(env, (root) => {
    labelled(root, "Listen:").fire("click");
    return "cancel";
  });
  await libkit.open(SOUNDS);
  assert.strictEqual(env.sent.length, before, "no pad was lent: nothing to put back");
}

async function checkExport(env) {
  const root = env.roots.library;
  const exportButton = "Export Live's beat as MIDI";
  assert.ok(
    all(root).some((n) => n.attrs["aria-label"] === exportButton && n.disabled),
    "the export button of Live's beat strip starts disabled",
  );
  all(root)
    .find((n) => n.tagName === "BUTTON" && (n.attrs["aria-label"] || "").startsWith("Beats: "))
    .click();
  env.receive({
    event: "beat",
    name: "Groove",
    events: 4,
    assigned: 1,
    pads: 32,
    size: 100,
    voice_assign: new Array(32).fill(1),
  });
  const before = env.sent.length;
  press(root, exportButton);
  assert.deepStrictEqual(Array.from(env.sent).slice(before), ["lib_export_midi\t"]);
  const kitButton = all(root).find((n) =>
    (n.attrs["aria-label"] || "").startsWith("Kit builder"),
  );
  assert.ok(kitButton && kitButton.disabled, "the kit builder needs a connection");
  env.kit.updateSession({ connected: true });
  assert.ok(!kitButton.disabled, "and is enabled once connected");
  env.kit.updateSession({ connected: false });
  assert.ok(kitButton.disabled, "and disabled again when the machine goes away");
}

(async () => {
  const env = load(process.argv[2], FILES);
  checkModel(env.window.Tempester.libkit);
  checkFilters(env.window.Tempester.libkit);
  await checkDialog(env);
  await checkFilterDialog(env);
  await checkListen(env);
  await checkExport(env);
  console.log("ok: kit model, filters, dialog, listen, two-step flow, export buttons");
})().catch((e) => {
  console.error(e.stack || e);
  process.exit(1);
});

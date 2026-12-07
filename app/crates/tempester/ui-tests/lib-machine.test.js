/* What the page knows of the machine (lib-machine.js) on the fake DOM, run by tools/test_app.sh:
   `node lib-machine.test.js <ui folder>`. The folder asked for (kind and name), the listing kept per kind and folder
   (a beat folder included), « waiting » until the answer, the names fetched (only the checked ones the machine can be
   asked for, in hex), the names deleted (only the checked ones a delete request can carry), a listing forgotten when
   the folder was not read again after a delete, the counts of every folder, the machine's current sound and beat with
   their hash. The
   counter-proof runs the
   same checks on a copy that also offers the names the machine cannot be asked for: they must fail there. */
"use strict";
const assert = require("assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { load } = require("./fake-dom.js");
const { SCRIPTS } = require("./library-files.js");

const LISTING = {
  event: "machine_folder",
  kind: "sounds",
  folder: 13,
  folder_name: "User 4",
  available: true,
  total: 3,
  names: [
    { name: "TPTEST A", hex: "5450544553542041", requestable: true },
    { name: "Café", hex: "436166e9", requestable: false },
    { name: "Bass 2", hex: "426173732032", requestable: true },
  ],
};

async function check(uiDir) {
  const env = load(uiDir, SCRIPTS);
  const m = env.window.Tempester.libmachine;

  assert.deepStrictEqual(
    Array.from(m.fetchArgs(LISTING, [true, true, true])),
    ["sounds", "User 4", "5450544553542041,426173732032"],
    "only the names the machine can be asked for are fetched",
  );
  assert.strictEqual(m.fetchArgs(LISTING, [false, true, false]), null, "a name that cannot be asked for is never sent");

  // a delete takes the checked names its request can carry (Rust marks them), and says how many it leaves out
  const marked = Object.assign({}, LISTING, { names: LISTING.names.map((n, i) => Object.assign({ deletable: i === 2 }, n)) });
  const pick = m.deletePick(marked, [true, true, true]);
  assert.deepStrictEqual(Array.from(pick.args), ["sounds", "User 4", "426173732032"]);
  assert.deepStrictEqual([Array.from(pick.names), pick.left], [["Bass 2"], 2]);
  assert.strictEqual(m.deletePick(marked, [true, true, false]).args, null, "nothing a delete can carry: nothing to send");
  assert.strictEqual(m.deletePick(LISTING, [true, true, true]).args, null, "a listing of an older app side marks none");

  // a folder is asked for by kind and name; it is « waiting » until Rust answers, then kept
  env.sent.length = 0;
  m.request("sounds", "User 4");
  assert.deepStrictEqual(env.sent, ["lib_machine_list\tsounds\tUser 4"]);
  assert.strictEqual(m.listing("sounds", "User 4"), "waiting");
  env.receive(LISTING);
  assert.strictEqual(m.listing("sounds", "User 4").total, 3);
  assert.strictEqual(m.listing("beats", "User 4"), null, "kept per kind");

  // after a delete the Tempest did not answer, the folder is not shown as it was; one that was read again is kept
  env.receive({ event: "machine_deleted", kind: "sounds", folder_name: "User 4", listed: true });
  assert.strictEqual(m.listing("sounds", "User 4").total, 3);
  env.receive({ event: "machine_deleted", kind: "sounds", folder_name: "User 4", listed: false });
  assert.strictEqual(m.listing("sounds", "User 4"), null, "forgotten: neither listed nor waiting");
  env.receive(LISTING);

  // a beat folder: listed like a Sound folder
  m.request("beats", "Beats 2");
  env.receive({ event: "machine_folder", kind: "beats", folder: 18, folder_name: "Beats 2", total: 1, names: [{ name: "Groove", hex: "47726f6f7665", requestable: true }] });
  assert.deepStrictEqual(Array.from(m.fetchArgs(m.listing("beats", "Beats 2"), [true])), ["beats", "Beats 2", "47726f6f7665"]);

  // the counts of every folder: asked once, shown beside the folders not listed
  env.sent.length = 0;
  m.askCounts();
  assert.deepStrictEqual(env.sent, ["lib_machine_counts"]);
  assert.strictEqual(m.countText("projects", "Projects 9"), "", "nothing before the answer");
  env.receive({ event: "machine_counts", available: true, many: 16382, sounds: { Kicks: 116 }, beats: { "Beats 2": 5 }, projects: { "Projects 9": 2 } });
  assert.strictEqual(m.countText("projects", "Projects 9"), "2");
  assert.strictEqual(m.countText("beats", "Beats 2"), "1", "the folder's own listing wins");
  m.request("beats", "Beats 3");
  env.receive({ event: "error", during: "lib", code: "precondition", message: "x" });
  assert.strictEqual(m.listing("beats", "Beats 3"), null, "an error ends the wait");

  // the machine's current sound and beat, with their hash, for the marks
  env.receive({ event: "sound", name: "Kick", hash: "ab" });
  assert.deepStrictEqual(Object.assign({}, m.known("sounds").live), { name: "Kick", hash: "ab" });
  assert.strictEqual(m.known("beats").live, null);
}

async function counterProof(uiDir) {
  const copy = fs.mkdtempSync(path.join(os.tmpdir(), "lib-machine-"));
  for (const file of SCRIPTS) fs.copyFileSync(path.join(uiDir, file), path.join(copy, file));
  const source = fs.readFileSync(path.join(copy, "lib-machine.js"), "utf8");
  const broken = source.replace(".filter((n, i) => n.requestable && checked[i])", ".filter((n, i) => checked[i])");
  assert.notStrictEqual(broken, source, "the counter-proof's edit must apply");
  fs.writeFileSync(path.join(copy, "lib-machine.js"), broken);
  let failure = "";
  try {
    await check(copy);
  } catch (e) {
    failure = String(e.message);
  }
  fs.rmSync(copy, { recursive: true, force: true });
  assert.ok(
    failure.includes("can be asked for"),
    "a copy offering the names the machine cannot be asked for must fail on that check: " + failure,
  );
}

(async () => {
  const uiDir = process.argv[2];
  await check(uiDir);
  await counterProof(uiDir);
  console.log("ok: folder asked for, listings kept, names fetched, current items; 1 broken copy refused");
})().catch((e) => {
  console.error(e);
  process.exit(1);
});

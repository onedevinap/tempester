/* The column between the two panes: two « same folder » buttons (the folder open on one side opens on the other,
   once: each side then chooses freely), Store (→: the items checked on the left go to the folder open on the right;
   to Live, the send to the machine with its look at what is replaced and its backup, one item at a time) and Fetch
   (←: what is checked on the right, or Live's current item, goes into the folder open on the left, through the usual
   save review). Store and Fetch are large arrow icons; the caption under each says what it will do (lib-moves.js).
   Loaded after both panes. */
"use strict";
window.Tempester = window.Tempester || {};
window.Tempester.libpanes = (function () {
  const { el } = window.Tempester.kit;
  const bridge = window.Tempester.bridge;
  const kit = window.Tempester.kit;
  const icons = window.Tempester.icons;
  const dialogs = window.Tempester.dialogs;
  const F = window.Tempester.libfolders;
  const moves = window.Tempester.libmoves;

  const FETCH = { sounds: "fetch_sound", beats: "fetch_beat" };
  const SAVE = { sounds: "save_sound", beats: "save_beat" };

  function create(computer, tempest) {
    const els = {};
    const kind = () => computer.state.kind;
    /* A Live fetch of a sound or a beat: saved when the machine's answer arrives (its own name, or one asked for). */
    let pendingSave = null;

    const storePlan = () => moves.storePlan(kind(), computer.checked(), tempest.folder());
    const fetchPlan = () => moves.fetchPlan(kind(), tempest.folder(), tempest.checkedCount(), computer.folder());

    function store() {
      const plan = storePlan();
      if (!plan.ready) return;
      if (plan.mode === "live") computer.actions.sendToMachine(plan.items[0]);
      else computer.actions.storeIn(plan.items, plan.folder);
    }

    function fetch() {
      const plan = fetchPlan();
      if (!plan.ready) return;
      const k = kind();
      if (plan.mode === "folder") {
        const args = tempest.fetchArgs();
        if (!args) return;
        bridge.send("lib_fetch_into", k, plan.folder);
        bridge.send("lib_machine_fetch", ...args);
      } else if (k === "projects") {
        bridge.send("lib_fetch_into", k, plan.folder);
        bridge.send("fetch_project");
      } else {
        pendingSave = { kind: k, folder: plan.folder };
        bridge.send(FETCH[k]);
      }
    }

    /* The machine's sound or beat arrived for a Live fetch: it goes to the save review, filed in the folder. */
    async function saveFetched(k, name) {
      if (!pendingSave || pendingSave.kind !== k) return;
      const into = pendingSave.folder;
      pendingSave = null;
      let chosen = String(name || "").trim();
      if (!chosen)
        chosen = await dialogs.prompt({
          title: "Name this " + F.ONE[k],
          lines: ["It has no name on the Tempest."],
          label: "Name (20 characters)",
          value: "",
          okLabel: "Fetch",
          validate: (text) => window.Tempester.libmodel.nameRefusal(text),
        });
      if (chosen === null) return;
      bridge.send("lib_fetch_into", k, into);
      bridge.send(SAVE[k], chosen);
    }

    function update() {
      const s = storePlan();
      const f = fetchPlan();
      const connected = kit.session.connected;
      els.store.disabled = !s.ready || !connected;
      els.fetch.disabled = !f.ready || !connected;
      els.storeHint.textContent = s.hint;
      els.fetchHint.textContent = f.hint;
      els.toRight.disabled = F.sameFolder(kind(), computer.folder()) === null;
      els.toLeft.disabled = F.sameFolder(kind(), tempest.folder()) === null;
    }

    /* Store or Fetch: a large arrow, named by its aria-label and tooltip; the caption under it is its hint. */
    function bigButton(cls, label, iconName, run) {
      const node = icons.button(iconName, label, run);
      node.setAttribute("class", "ibtn lib-move-btn " + cls);
      node.setAttribute("aria-describedby", "lib-" + cls + "-hint");
      return node;
    }

    function build() {
      els.toRight = icons.button("same-right", "Open this folder on the right", () =>
        tempest.open(F.sameFolder(kind(), computer.folder())),
      );
      els.toLeft = icons.button("same-left", "Open this folder on the left", () =>
        computer.openFolder(F.sameFolder(kind(), tempest.folder())),
      );
      els.store = bigButton("store", "Store on the Tempest", "arrow-out", store);
      els.fetch = bigButton("fetch", "Fetch to the computer", "arrow-in", fetch);
      els.storeHint = el("span", { class: "lib-move-hint", id: "lib-store-hint", role: "status" });
      els.fetchHint = el("span", { class: "lib-move-hint", id: "lib-fetch-hint", role: "status" });
      bridge.on("sound", (m) => saveFetched("sounds", m.name));
      bridge.on("beat", (m) => saveFetched("beats", m.name));
      bridge.on("error", (m) => {
        if (pendingSave && m.during === FETCH[pendingSave.kind]) pendingSave = null;
      });
      computer.onChange(update);
      tempest.onChange(update);
      kit.onSession(update);
      update();
      return el(
        "div",
        { class: "lib-move", role: "group", "aria-label": "Store and fetch" },
        el("div", { class: "lib-same" }, els.toRight, els.toLeft),
        els.store,
        els.storeHint,
        els.fetch,
        els.fetchHint,
      );
    }

    return { build, store, fetch, update };
  }

  return { create };
})();

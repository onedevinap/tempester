/* The Tempest pane of the Library page, built like the Computer pane: a header with a search box, a folder column
   (first « Live », what the machine plays now; then its folders, kept after power-off), and the files of the open
   folder with check boxes and a mark saying whether each one is also in the library; above them, as in the Computer
   pane, the count and three buttons: check every file shown (those the search keeps), uncheck all, and delete the
   checked files from the Tempest (Tempester 1.7.2.0; asked first, never on Live, Factory or the top level: lib-moves.js
   `deletePlan`). A listing that changes unchecks everything: a box never stays on another file. Opening a folder lists it
   (lib-machine.js). The folder column shows how many files each folder holds, from one request for all of them
   (Tempester 1.7.1.0), asked when the pane is shown, when the kind changes and when the Tempest gets connected
   after the pane was shown. Live shows the machine's current item
   and its tools (lib-live.js). The kind is the page's; Live stays open when it changes. Loaded after lib-live.js. */
"use strict";
window.Tempester = window.Tempester || {};
window.Tempester.libtempest = (function () {
  const { el } = window.Tempester.kit;
  const icons = window.Tempester.icons;
  const kit = window.Tempester.kit;
  const F = window.Tempester.libfolders;
  const moves = window.Tempester.libmoves;
  const machine = window.Tempester.libmachine;
  const bridge = window.Tempester.bridge;
  const dialogs = window.Tempester.dialogs;

  const S = {
    title: "Tempest",
    subtitle: "Live and its folders",
    liveHead: "Playing now",
    liveTitle: "Live: what plays now",
    foldersHead: "Folders",
    foldersHow: "Kept after power-off",
    current: { sounds: "Current sound", beats: "Current beat", projects: "Current project" },
    notAsked: "unknown",
    notAskedHow: "« Ask the Tempest » below names it.",
    cannot: "can't fetch",
    cannotHow: "Its name has a character the Tempest can't send.",
    checkAll: "Check all shown",
    uncheckAll: "Uncheck all",
    remove: "Delete from the Tempest",
    removeOk: "Delete from the Tempest",
  };

  /* `libraryItems(kind)`: the Computer pane's items, for the « On the computer » marks. */
  function create(libraryItems) {
    const state = { kind: "sounds", folder: F.LIVE, checked: [], query: "" };
    const els = {};
    const listeners = [];
    let live = null;
    const features = window.Tempester.panelPerform.createFeatures();
    const told = () => listeners.forEach((fn) => fn());
    const current = () => machine.listing(state.kind, state.folder);

    function open(folder) {
      state.folder = folder;
      state.checked = [];
      if (folder !== F.LIVE && kit.session.connected) machine.request(state.kind, folder);
      render();
    }

    function askCounts() {
      if (kit.session.connected) machine.askCounts();
    }

    /* The pane comes into view: the counts of every folder, and the open folder listed again. */
    function show() {
      state.shown = true;
      askCounts();
      open(state.folder);
    }

    /* The Tempest gets connected once the pane was shown: what `show` could not ask then is asked now. */
    function onSession(session) {
      const justConnected = session.connected && !state.wasConnected;
      state.wasConnected = session.connected;
      features.setFake(session.fake);
      if (!session.connected) state.deleting = false;
      if (justConnected && state.shown) show();
      else renderList();
    }

    /* Live stays open; another folder follows the kind (the same name when it has one, else its first folder). */
    function setKind(kind) {
      const was = state.folder;
      state.kind = kind;
      askCounts();
      if (was === F.LIVE) {
        state.checked = [];
        render();
      } else open(F.tempestFolders(kind).includes(was) ? was : F.MACHINE[kind][0]);
    }

    function folderButton(name, count) {
      return el(
        "button",
        { type: "button", class: "lib-folder", "aria-current": String(name === state.folder), onclick: () => open(name) },
        el("span", { class: "lib-folder-name" }, name),
        el("span", { class: "lib-folder-count" }, count),
      );
    }

    function renderFolders() {
      els.folders.replaceChildren(
        el("span", { class: "lib-folder-head" }, S.liveHead),
        folderButton(F.LIVE, ""),
        el("span", { class: "lib-folder-head", title: S.foldersHow }, S.foldersHead),
        ...F.tempestFolders(state.kind).map((name) => folderButton(name, machine.countText(state.kind, name))),
      );
    }

    function row(name, mark, box) {
      return el(
        "label",
        { class: "row-item lib-row tempest" + (box.checked ? " active" : "") },
        el("span", { class: "col-check" }, box),
        el("span", { class: "col-name" + (box.disabled && !box.checked ? " mid" : ""), title: name }, name),
        el("span", { class: "col-mark" + (mark.on ? " on" : " mid"), title: mark.how }, mark.mark),
      );
    }

    function liveRow() {
      const known = machine.live[state.kind];
      const box = el("input", { type: "checkbox", "aria-label": "Live's item: Fetch takes it" });
      box.disabled = true;
      box.checked = true;
      const name = known ? known.name || "(unnamed)" : S.current[state.kind];
      const mark = known
        ? moves.inLibrary(known, libraryItems(state.kind))
        : { mark: S.notAsked, how: S.notAskedHow, on: false };
      return row(name, mark, box);
    }

    function listingRow(entry, i) {
      const box = el("input", { type: "checkbox", "aria-label": "Check " + entry.name });
      box.disabled = !entry.requestable;
      box.checked = !!state.checked[i];
      box.addEventListener("change", () => {
        state.checked[i] = box.checked;
        renderBar();
        told();
      });
      const mark = entry.requestable
        ? moves.inLibrary(entry, libraryItems(state.kind))
        : { mark: S.cannot, how: S.cannotHow, on: false };
      return row(entry.name, mark, box);
    }

    /* The line in place of the files, or "" when there are files to show. */
    function note(l, rows) {
      if (state.folder === F.LIVE) return "";
      if (l === "waiting") return "Reading " + state.folder + "...";
      if (!l) return kit.session.connected ? "Not read. The journal below says why." : "Connect the Tempest to see this folder.";
      if (!l.names.length) return "This folder is empty.";
      return rows.length ? "" : "No match.";
    }

    /* The places, in the open folder's listing, of the files the search keeps and Fetch can ask for. */
    function fetchableShown() {
      const l = current();
      if (state.folder === F.LIVE || !l || l === "waiting") return [];
      const query = state.query.trim().toLowerCase();
      return l.names
        .map((entry, i) => (entry.requestable && (!query || entry.name.toLowerCase().includes(query)) ? i : -1))
        .filter((i) => i >= 0);
    }

    /* The bar's count and buttons, as in the Computer pane; Live has one item, always taken: nothing to check. */
    function renderBar() {
      const l = current();
      const listed = state.folder !== F.LIVE && l && l !== "waiting";
      const count = checkedCount();
      els.count.textContent = listed ? l.names.length + " in " + state.folder + (count ? " - " + count + " checked" : "") : "";
      els.checkAll.disabled = !fetchableShown().length;
      els.clear.disabled = !count;
      const plan = deletePlan();
      els.remove.disabled = !plan.ready;
      icons.relabel(els.remove, S.remove + ": " + plan.hint);
    }

    /* What « Delete from the Tempest » would do now, or why it is off. */
    function deletePlan() {
      const l = current();
      const listed = state.folder !== F.LIVE && l && l !== "waiting";
      const count = listed ? machine.deletePick(l, state.checked).names.length : 0;
      return moves.deletePlan(state.folder, count, features.status("file_delete"), kit.session.connected, state.deleting);
    }

    /* Deletes the checked files of the open folder on the Tempest, after one confirmation that names them. What is
       sent is what the confirmation showed: the names are taken before it opens. */
    async function removeChecked() {
      if (!deletePlan().ready) return;
      const kind = state.kind;
      const folder = state.folder;
      const pick = machine.deletePick(current(), state.checked);
      const text = moves.deleteLines(kind, folder, pick.names, pick.left);
      const ok = await dialogs.confirm({ title: text.title, lines: text.lines, okLabel: S.removeOk, danger: true });
      if (!ok) return;
      state.deleting = true;
      state.checked = [];
      bridge.send("lib_machine_delete", ...pick.args);
      renderList();
      told();
    }

    /* The delete is over (answered, or refused before anything was sent): the button is offered again. */
    function deleteDone() {
      if (!state.deleting) return;
      state.deleting = false;
      renderBar();
    }

    function checkAllShown() {
      for (const i of fetchableShown()) state.checked[i] = true;
      renderList();
      told();
    }

    function uncheckAll() {
      state.checked = [];
      renderList();
      told();
    }

    function renderList() {
      const l = current();
      // The boxes are kept by place in the listing: another listing (read again, files gone) unchecks them all.
      if (l !== state.listed) {
        state.listed = l;
        state.checked = [];
      }
      const query = state.query.trim().toLowerCase();
      const rows =
        state.folder === F.LIVE
          ? [liveRow()]
          : l && l !== "waiting"
            ? l.names.map(listingRow).filter((r, i) => !query || l.names[i].name.toLowerCase().includes(query))
            : [];
      els.list.replaceChildren(...rows);
      renderBar();
      const text = note(l, rows);
      els.note.textContent = text;
      els.note.hidden = !text;
      els.folderTitle.textContent = state.folder === F.LIVE ? S.liveTitle : state.folder;
    }

    function renderLive() {
      for (const [kind, node] of Object.entries(live)) node.hidden = !(state.folder === F.LIVE && kind === state.kind);
    }

    function render() {
      renderFolders();
      renderList();
      renderLive();
      told();
    }

    function buildHead() {
      const search = el("input", { type: "text", class: "lib-search", placeholder: "Search...", "aria-label": "Search the Tempest" });
      search.addEventListener("input", () => {
        state.query = search.value;
        renderList();
      });
      return el(
        "div",
        { class: "lib-pane-head" },
        el("h2", {}, S.title),
        el("span", { class: "lib-pane-sub" }, S.subtitle),
        el("span", { class: "grow" }),
        search,
      );
    }

    function build() {
      live = window.Tempester.liblive.create();
      els.folders = el("nav", { class: "lib-folders", "aria-label": "Tempest folders" });
      els.folderTitle = el("span", {});
      els.list = el("div", { class: "lib-list dense tempest", "aria-label": "Files on the Tempest" });
      els.note = el("p", { class: "lib-empty mid", hidden: true });
      els.count = el("span", { class: "count", role: "status" });
      els.checkAll = icons.button("select-all", S.checkAll, checkAllShown);
      els.clear = icons.button("close", S.uncheckAll, uncheckAll);
      els.remove = icons.button("trash", S.remove, removeChecked, { variant: "danger" });
      const bar = el("div", { class: "toolbar lib-bar" }, els.count, el("span", { class: "grow" }), els.checkAll, els.clear, els.remove);
      const main = el(
        "div",
        { class: "lib-pane-main" },
        bar,
        el("div", { class: "lib-listwrap" }, el("div", { class: "lib-head tempest" }, el("span", {}), els.folderTitle, el("span", {}, "On the computer")), els.list, els.note),
        el("div", { class: "lib-live" }, ...Object.values(live)),
      );
      machine.onChange(render);
      state.wasConnected = kit.session.connected;
      features.setFake(kit.session.fake);
      kit.onSession(onSession);
      const take = (m) => {
        if (!m.features) return;
        features.set(m.features, m.os_known);
        renderBar();
      };
      bridge.on("state", take);
      bridge.on("installed", take);
      bridge.on("identity", (m) => {
        features.setIdentity(!!m.tempester);
        renderBar();
      });
      bridge.on("machine_deleted", deleteDone);
      bridge.on("error", (m) => {
        if (m.during === "lib") deleteDone();
      });
      render();
      return el("section", { class: "lib-pane tempest", "aria-label": S.title }, buildHead(), el("div", { class: "lib-pane-body" }, els.folders, main));
    }

    /* The names checked in the open folder, as many as can be fetched. */
    function checkedCount() {
      const l = current();
      if (!l || l === "waiting") return 0;
      return l.names.filter((n, i) => n.requestable && state.checked[i]).length;
    }

    return {
      build,
      state,
      open,
      show,
      setKind,
      refresh: render,
      folder: () => state.folder,
      checkedCount,
      fetchArgs: () => {
        const l = current();
        return l && l !== "waiting" ? machine.fetchArgs(l, state.checked) : null;
      },
      onChange: (fn) => listeners.push(fn),
    };
  }

  return { create };
})();

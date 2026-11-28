/* What can be done to library items, each one asking first when it writes or replaces: open, send to the machine
   (Live), store in a folder of the machine, rename, tag, move to a sub-folder, sort into a machine folder, duplicate,
   trash, favourite, restore a version, the trash and the messages. The row menu, the details pane, the batch bar and
   the « Store → » button all call these, so each rule is written once. `state` is the Computer pane's (kind, items,
   history, trash). Loaded after the dialogs and lib-folders.js, before lib-browser.js. */
"use strict";
window.Tempester = window.Tempester || {};
window.Tempester.libactions = (function () {
  const { el } = window.Tempester.kit;
  const bridge = window.Tempester.bridge;
  const model = window.Tempester.libmodel;
  const dialogs = window.Tempester.dialogs;
  const flow = window.Tempester.libflow;
  const F = window.Tempester.libfolders;

  const count = (items) => (items.length === 1 ? "1 item" : items.length + " items");
  /* Two short lines per kind: what is replaced (and what is not), then what to do first. */
  const STORE_LINES = {
    sounds: [
      "A sound of the same name there is replaced; Live is not.",
      "Stop the sequencer first. The Tempest confirms from Tempester 1.7.1.0.",
    ],
    beats: [
      "A beat of the same name there is replaced; Live is not. The Tempest does not confirm.",
      "Stop the sequencer and open Load Beat once first, or it may be refused silently.",
    ],
    projects: [
      "A project of the same name there is replaced; Live is not.",
      "Takes a minute or more. Stop the clock and the sequencer first.",
    ],
  };

  function create(state) {
    const send = (name, ...args) => bridge.send(name, ...args);
    const idsOf = (items) => items.map((i) => i.id).join(",");

    function open(item) {
      if (item.kind === "projects" || item.slot) return;
      send("lib_open", item.id);
    }

    /* Live: a project goes back whole (its file, never the as-received capture); an auto backup from its history. */
    function sendToMachine(item) {
      if (item.slot) return;
      if (item.kind === "projects") flow.projectCheck(item.id, null);
      else flow.sendCheck(item.kind, item.id);
    }

    /* Stores `items` in `folder` of the machine after one confirmation; they go one after the other. */
    async function storeIn(items, folder) {
      const one = F.ONE[items[0].kind];
      const ok = await dialogs.confirm({
        title: "Store " + (items.length === 1 ? '"' + items[0].name + '"' : items.length + " " + one + "s") + " in " + folder + "?",
        lines: STORE_LINES[items[0].kind],
        okLabel: "Store",
      });
      if (ok) for (const item of items) send("lib_store_on_machine", item.id, folder);
    }

    /* The folder asked for, then the same store (the row menu and the details pane). */
    async function storeOnMachine(item) {
      const folders = F.MACHINE[item.kind];
      const own = F.folderOf(item);
      const folder = await dialogs.prompt({
        title: 'Store "' + item.name + '" on the Tempest',
        lines: STORE_LINES[item.kind],
        label: "Folder",
        value: folders.includes(own) ? own : folders[0],
        okLabel: "Store",
        options: folders,
        validate: (text) => (folders.includes(text) ? null : "pick a folder from the list"),
      });
      if (folder !== null) send("lib_store_on_machine", item.id, folder);
    }

    async function rename(item) {
      const project = item.kind === "projects";
      const name = await dialogs.prompt({
        title: 'Rename "' + item.name + '"',
        lines: project ? ["Only its file name changes."] : ["The old name stays in its history."],
        label: project ? "New name" : "New name (20 characters)",
        value: item.name,
        okLabel: "Rename",
        validate: (text) => (project ? (text.trim() ? null : "the name is empty") : model.nameRefusal(text)),
      });
      if (name !== null && name !== item.name) send("lib_rename", item.id, name);
    }

    async function tag(items) {
      const text = await dialogs.prompt({
        title: "Tag " + count(items),
        lines: ["The files are not changed."],
        label: "Tag",
        value: "",
        okLabel: "Add tag",
        options: model.facetOptions(state.items[state.kind]).tags,
        validate: (t) => (!t.trim() || t.includes(",") || t.length > 32 ? "1 to 32 characters, no commas" : null),
      });
      if (text !== null) send("lib_tag", idsOf(items), "add", text);
    }

    async function move(items) {
      const folder = await dialogs.prompt({
        title: "Move " + count(items) + " to a sub-folder",
        lines: ["The files move on the computer; empty means the main folder.", "Nothing is overwritten."],
        label: "Sub-folder",
        value: "",
        okLabel: "Move",
        options: model.facetOptions(state.items[state.kind]).folders,
        validate: () => null,
      });
      if (folder !== null) send("lib_move", idsOf(items), folder);
    }

    /* Files items in one of the folders of the left column (the index only: no file moves). */
    async function sortInto(items) {
      const folders = F.computerFolders(state.kind);
      const folder = await dialogs.prompt({
        title: "Sort " + count(items) + " into a folder",
        lines: ["Only the sorting changes: the files stay where they are."],
        label: "Folder",
        value: F.folderOf(items[0]),
        okLabel: "Sort",
        options: folders,
        validate: (text) => (folders.includes(text) ? null : "pick a folder of the left column"),
      });
      if (folder !== null) send("lib_sort_into", idsOf(items), folder);
    }

    async function remove(items) {
      const ok = await dialogs.confirm({
        title: "Move " + (items.length === 1 ? '"' + items[0].name + '"' : count(items)) + " to the trash?",
        lines: ["You can restore it from the trash, with its history."],
        okLabel: "Move to trash",
        danger: true,
      });
      if (ok) send("lib_delete", idsOf(items));
    }

    function favourite(items) {
      const all = items.every((i) => i.favourite);
      send("lib_favourite", idsOf(items), all ? "0" : "1");
    }

    async function restoreVersion(item, version) {
      const v = state.history[item.id].versions[version];
      const ok = await dialogs.confirm({
        title: "Restore the version of " + model.formatDate(v.date) + "?",
        lines: ['"' + item.name + '" goes back to it.', "The current version stays in its history."],
        okLabel: "Restore",
        danger: true,
      });
      if (ok) send("lib_restore", item.id, String(version));
    }

    function showTrash() {
      dialogs.trash(state.trash, {
        restore: (id) => send("lib_restore_trash", id),
        empty: (count) => send("lib_empty_trash", String(count)),
      });
    }

    return {
      open,
      sendToMachine,
      storeIn,
      storeOnMachine,
      rename,
      tag,
      move,
      sortInto,
      remove,
      favourite,
      restoreVersion,
      showTrash,
      duplicate: (item) => send("lib_duplicate", item.id),
      exportMidi: (item) => send("lib_export_midi", item.id),
    };
  }

  /* Every message of the library, newest first (the journal under the panes shows only the last one). */
  function showLog() {
    const rows = flow.log.length
      ? flow.log.map((e) =>
          el(
            "li",
            { class: e.bad ? "older" : "" },
            el("strong", {}, e.title),
            e.lines.map((line) => el("div", { class: "mid" }, line)),
          ),
        )
      : [el("li", {}, "Nothing yet.")];
    dialogs.ask({
      title: "Messages",
      className: "wide",
      body: [el("ul", { class: "lib-entries log" }, rows)],
      buttons: [{ label: "Close", value: "cancel" }],
    });
  }

  return { create, showLog, STORE_LINES };
})();

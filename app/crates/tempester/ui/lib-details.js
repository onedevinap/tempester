/* The details pane under the Computer list: the selected item (its actions, facts, tags, note, history with compare,
   open and restore) or, for several, the batch actions. It draws from the Computer pane's `state` and calls the item
   actions of lib-actions.js. Loaded before lib-browser.js. */
"use strict";
window.Tempester = window.Tempester || {};
window.Tempester.libdetails = (function () {
  const { el } = window.Tempester.kit;
  const bridge = window.Tempester.bridge;
  const icons = window.Tempester.icons;
  const model = window.Tempester.libmodel;
  const flow = window.Tempester.libflow;
  const F = window.Tempester.libfolders;

  const KIND_ICON = { sounds: "sound", beats: "beat", projects: "project" };
  const send = (name, ...args) => bridge.send(name, ...args);

  function fact(label, value) {
    return [el("dt", {}, label), el("dd", { title: String(value) }, value)];
  }

  function versionButtons(item, v, act) {
    return [
      icons.button("compare", "Compare with now", () => send("lib_compare", item.id, String(v.index))),
      item.kind === "projects"
        ? icons.button("send", "Send this version to Live...", () =>
            flow.projectCheck(item.id, v.index),
          )
        : icons.button("open", "Open this version in Live", () =>
            send("lib_open_version", item.id, String(v.index)),
          ),
      item.slot ? null : icons.button("restore", "Restore this version...", () => act.restoreVersion(item, v.index)),
    ];
  }

  function versionRows(item, state, act) {
    const known = state.history[item.id];
    if (!known) return [el("li", { class: "mid" }, item.history ? "Loading..." : "No older version.")];
    if (!known.versions.length) return [el("li", { class: "mid" }, "No older version.")];
    return known.versions.map((v) => {
      const diff = state.compare[item.id + ":" + v.index];
      return el(
        "li",
        { class: "lib-version" },
        el(
          "div",
          { class: "lib-version-head" },
          el("span", { title: v.label }, model.formatDate(v.date) + (v.same_as_current ? " (same as now)" : "")),
          versionButtons(item, v, act),
        ),
        el("div", { class: "mid" }, v.label),
        diff ? el("ul", { class: "lib-diff" }, diff.map((line) => el("li", {}, line))) : null,
      );
    });
  }

  function actionBar(item, act) {
    if (item.slot) return el("div", { class: "toolbar lib-actions" });
    const open = icons.button(
      "open",
      item.kind === "projects" ? "Open (not for projects)" : "Open in Live",
      () => act.open(item),
    );
    open.disabled = item.kind === "projects";
    return el(
      "div",
      { class: "toolbar lib-actions" },
      open,
      icons.button(
        "send",
        "Send to Live...",
        () => act.sendToMachine(item),
      ),
      icons.button("save", "Store on the Tempest...", () => act.storeOnMachine(item)),
      item.kind === "beats" ? icons.button("export", "Export as a MIDI file", () => act.exportMidi(item)) : null,
      icons.button("rename", "Rename...", () => act.rename(item)),
      icons.button("tag", "Add a tag...", () => act.tag([item])),
      icons.button("folder", "Sort into a folder...", () => act.sortInto([item])),
      icons.button("move", "Move to a sub-folder...", () => act.move([item])),
      icons.button("duplicate", "Duplicate", () => act.duplicate(item)),
      icons.button("trash", "Move to the trash...", () => act.remove([item]), { variant: "danger" }),
    );
  }

  function facts(item) {
    return el(
      "dl",
      { class: "lib-facts" },
      item.slot ? [] : fact("File", item.kind + "/" + item.path),
      item.slot ? [] : fact("Folder", F.folderOf(item)),
      item.slot ? [] : fact("Sub-folder", item.folder || "(main folder)"),
      fact("Modified", model.formatDate(item.modified)),
      fact("Created", model.formatDate(item.created)),
      item.fetched ? fact("Fetched", model.formatDate(item.fetched)) : [],
      fact("Source", item.source),
      item.slot ? [] : fact("Size", item.size + " bytes"),
      item.hash ? fact("Content ID", item.hash.slice(0, 16)) : [],
      item.sound_type ? fact("Sound Type", item.sound_type) : [],
      item.osc.length ? fact("Oscillators", item.osc.join(", ")) : [],
      item.beats !== null && item.kind === "projects" ? fact("Beats", item.beats + " of 16") : [],
      item.kind === "projects" && item.quantize ? fact("Quantize", item.quantize) : [],
      item.capture ? fact("Capture", item.capture) : [],
    );
  }

  function tagsAndNote(item) {
    if (item.slot) return [el("p", { class: "mid" }, item.note)];
    const note = el("textarea", { class: "lib-note", rows: "3", "aria-label": "Note", maxlength: "2000" });
    note.value = item.note;
    note.addEventListener("blur", () => {
      if (note.value !== item.note) send("lib_note", item.id, note.value);
    });
    const tags = item.tags.map((t) =>
      el(
        "button",
        { class: "chip on", type: "button", title: 'Remove the tag "' + t + '"', onclick: () => send("lib_tag", item.id, "remove", t) },
        t + " x",
      ),
    );
    return [el("div", { class: "lib-tags" }, tags.length ? tags : el("span", { class: "mid" }, "No tag")), note];
  }

  function single(item, state, act) {
    const star = item.slot
      ? null
      : icons.button(
          item.favourite ? "star-filled" : "star",
          item.favourite ? "Remove from favourites" : "Add to favourites",
          () => act.favourite([item]),
        );
    if (star && item.favourite) star.setAttribute("class", star.getAttribute("class") + " star-on");
    return [
      el("div", { class: "lib-title" }, icons.icon(KIND_ICON[item.kind]), el("h3", { title: item.name }, item.name), star),
      actionBar(item, act),
      facts(item),
      ...tagsAndNote(item),
      el(
        "div",
        { class: "lib-hist-head" },
        el("strong", {}, "History (" + item.history + ")"),
        icons.info(
          "Older versions, kept each time something replaced it.",
        ),
      ),
      el(
        "ul",
        { class: "lib-versions" },
        item.history || item.slot ? versionRows(item, state, act) : [el("li", { class: "mid" }, "No older version.")],
      ),
    ];
  }

  function many(items, act) {
    return [
      el("div", { class: "lib-title" }, el("h3", {}, items.length + " items selected")),
      el(
        "div",
        { class: "toolbar lib-actions" },
        icons.button("tag", "Add a tag to all...", () => act.tag(items)),
        icons.button("star", "Favourite / unfavourite all", () => act.favourite(items)),
        icons.button("folder", "Sort all into a folder...", () => act.sortInto(items)),
        icons.button("move", "Move all to a sub-folder...", () => act.move(items)),
        icons.button("trash", "Move all to the trash...", () => act.remove(items), { variant: "danger" }),
      ),
      el("p", { class: "mid" }, "→ stores them in the folder open on the Tempest."),
    ];
  }

  /* What the pane shows for `picked` (the checked items) and `item` (the active one). */
  function content(picked, item, state, act) {
    if (picked.length > 1) return many(picked.filter((i) => !i.slot), act);
    if (item) return single(item, state, act);
    return [el("p", { class: "mid" }, "Select an item to see its details.")];
  }

  return { content };
})();

/* The kit builder: put sounds of the library on the pads of the machine's current beat. A dialog with the sounds of the
   library on one side (search as you type; a category, a tag or the favourites narrow the list, as in the Library) and
   the pads on the other (16 or 32, with each pad's sound name and type).
   A sound goes to a pad by selecting it and then clicking the pad, or by dragging it onto the pad; "Fill" puts the
   listed sounds on the pads in order. Nothing is written here: « Write to the machine's beat » asks Rust to look at the
   machine's beat (`lib_kit_check`); what would be replaced is confirmed in the usual send dialog (lib-flow.js), and
   only the sounds change in the beat. The decisions are plain functions (`createKit`, `assign`, `ids`...) so that the
   tests can drive them without a dialog.
   « Listen » (off at first): a sound selected in the list is played on the Tempest. Rust lends it the pad selected
   on the machine (`lib_audition id`: the pad's own sound is kept, see machine/audition.rs) and puts the pad's sound
   back when the dialog closes (`lib_audition_end`), before anything else is asked.
   Loaded after lib-flow.js and lib-folders.js. */
"use strict";
window.Tempester = window.Tempester || {};
window.Tempester.libkit = (function () {
  const { el, errorText } = window.Tempester.kit;
  const bridge = window.Tempester.bridge;
  const icons = window.Tempester.icons;
  const dialogs = window.Tempester.dialogs;
  const flow = window.Tempester.libflow;
  const F = window.Tempester.libfolders;

  const PADS = 32;
  const KEEP = "_";
  const S = {
    title: "Kit builder",
    lead: "Pick a sound per pad, then send them to the beat on Live. Only those pads change; the beat is backed up first if needed. With Listen on, a sound you select plays on the Tempest: it borrows the pad selected on the machine (Pad Function 16 Sounds), and that pad gets its own sound back when this closes.",
    listenOff: "Listen: play the sound you select on the Tempest",
    listenOn: "Stop listening",
    listenText: "Listen",
    heard: (name, pad) => "Playing " + name + " on pad " + (pad + 1) + ".",
    search: "Search sounds...",
    category: "Category",
    allCategories: "All categories",
    tag: "Tag",
    allTags: "All tags",
    favourites: "Favourites only",
    list: "Sounds on the computer",
    none: "No sound on the computer yet.",
    noMatch: "No match.",
    empty: "empty",
    fill: "Fill the pads with the listed sounds",
    clear: "Clear all pads",
    write: "Send to Live...",
    cancel: "Cancel",
    pads16: "16 pads",
    pads32: "32 pads",
  };

  /* The open dialog's status line: Rust's answers reach it while the dialog is open (the bridge keeps its handlers). */
  let heard = null;
  bridge.on("lib_audition", (m) => {
    if (heard) heard(m);
  });
  bridge.on("error", (m) => {
    if (heard && m.during === "lib") heard({ error: errorText(m) });
  });

  /* ---- the decisions ---------------------------------------------------------------------------------------- */

  /* A kit: one slot per pad (a library sound item or null) and how many pads are in use (16 or 32). */
  function createKit(count) {
    return { slots: new Array(PADS).fill(null), count: count || 16 };
  }

  function assign(kitState, pad, item) {
    if (pad >= 0 && pad < kitState.count) kitState.slots[pad] = item;
  }

  function clear(kitState, pad) {
    kitState.slots[pad] = null;
  }

  function clearAll(kitState) {
    kitState.slots.fill(null);
  }

  /* The listed sounds on the pads from pad 1, as many as there are pads in use or sounds; pads beyond the list keep
     what they have. */
  function fill(kitState, items) {
    for (let pad = 0; pad < kitState.count && pad < items.length; pad++)
      kitState.slots[pad] = items[pad];
  }

  /* Pads 17-32 left out when only 16 are in use: their sounds are not kept, so they cannot be written. */
  function setCount(kitState, count) {
    kitState.count = count;
    for (let pad = count; pad < PADS; pad++) kitState.slots[pad] = null;
  }

  function filled(kitState) {
    return kitState.slots.slice(0, kitState.count).filter(Boolean).length;
  }

  /* What `lib_kit_check` takes: 32 entries, an item id per pad or `_` to keep the pad's sound. */
  function ids(kitState) {
    return kitState.slots
      .map((item, pad) => (item && pad < kitState.count ? item.id : KEEP))
      .join(",");
  }

  const tagsOf = (item) => item.tags || [];

  /* The sounds that match the search (name, type, folder, tags) and the filters, by name. `filters`: a category (the
     Library's folder of the sound: its Sound Type, or the machine folder it was fetched from), a tag, the favourites
     only; each one left empty filters nothing. */
  function matching(sounds, query, filters) {
    const words = query.toLowerCase().split(/\s+/).filter(Boolean);
    const f = filters || {};
    return sounds
      .filter((item) => !item.slot)
      .filter((item) => !f.category || F.folderOf(item) === f.category)
      .filter((item) => !f.tag || tagsOf(item).includes(f.tag))
      .filter((item) => !f.favourites || item.favourite)
      .filter((item) => {
        const text = [item.display, item.sound_type || "", item.folder, tagsOf(item).join(" ")]
          .join(" ")
          .toLowerCase();
        return words.every((w) => text.includes(w));
      })
      .sort((a, b) => a.display.localeCompare(b.display));
  }

  /* What the filter menus offer: the categories that hold a sound, in the Library's order, and the tags in use. */
  function facets(sounds) {
    const kept = sounds.filter((item) => !item.slot);
    const held = new Set(kept.map(F.folderOf));
    return {
      categories: F.computerFolders("sounds").filter((name) => held.has(name)),
      tags: Array.from(new Set(kept.flatMap(tagsOf))).sort((a, b) => a.localeCompare(b, "en", { sensitivity: "base" })),
    };
  }

  /* ---- the dialog ------------------------------------------------------------------------------------------- */

  function typeOf(item) {
    return item.sound_type || "";
  }

  async function open(sounds) {
    const state = createKit(16);
    const view = { query: "", selected: null, filters: { category: "", tag: "", favourites: false } };
    const els = {};
    const listening = { on: false, asked: false };

    function listen(item) {
      if (!listening.on) return;
      listening.asked = true;
      bridge.send("lib_audition", item.id);
    }

    function buildListen() {
      const toggle = icons.button(
        "play",
        S.listenOff,
        () => {
          listening.on = !listening.on;
          toggle.setAttribute("aria-pressed", String(listening.on));
          toggle.setAttribute("aria-label", listening.on ? S.listenOn : S.listenOff);
          toggle.setAttribute("data-tip", listening.on ? S.listenOn : S.listenOff);
        },
        { pressed: false, text: S.listenText },
      );
      return toggle;
    }

    function listed() {
      return matching(sounds, view.query, view.filters);
    }

    function filterSelect(key, label, allLabel, values) {
      const select = el(
        "select",
        { "aria-label": label },
        ...[["", allLabel], ...values.map((v) => [v, v])].map(([value, text]) => el("option", { value }, text)),
      );
      select.addEventListener("change", () => {
        view.filters[key] = select.value;
        renderList();
      });
      return select;
    }

    function favouriteChip() {
      const chip = el("button", { class: "chip", type: "button", "aria-pressed": "false" }, S.favourites);
      chip.addEventListener("click", () => {
        view.filters.favourites = !view.filters.favourites;
        chip.setAttribute("aria-pressed", String(view.filters.favourites));
        chip.setAttribute("class", "chip" + (view.filters.favourites ? " on" : ""));
        renderList();
      });
      return chip;
    }

    /* The filters: a menu is left out when it would offer nothing (no tag in the library). */
    function buildFilters() {
      const f = facets(sounds);
      return el(
        "div",
        { class: "lib-filters" },
        f.categories.length ? filterSelect("category", S.category, S.allCategories, f.categories) : null,
        f.tags.length ? filterSelect("tag", S.tag, S.allTags, f.tags) : null,
        favouriteChip(),
      );
    }

    function renderList() {
      const items = listed();
      els.list.replaceChildren(
        ...(items.length
          ? items.map((item) => soundRow(item))
          : [el("li", { class: "lib-empty" }, sounds.length ? S.noMatch : S.none)]),
      );
    }

    function soundRow(item) {
      const row = el(
        "li",
        {
          class: "row-item kit-sound",
          role: "option",
          draggable: "true",
          "aria-selected": String(view.selected === item.id),
          title: item.display + " " + typeOf(item),
        },
        el("span", {}, item.display),
        el("span", { class: "mid" }, typeOf(item)),
      );
      row.addEventListener("click", () => {
        view.selected = view.selected === item.id ? null : item.id;
        renderList();
        if (view.selected === item.id) listen(item);
      });
      row.addEventListener("dragstart", (e) => {
        if (e.dataTransfer) e.dataTransfer.setData("text/plain", item.id);
        view.selected = item.id;
      });
      return row;
    }

    const byId = (id) => sounds.find((s) => s.id === id) || null;

    function padTile(pad) {
      const item = state.slots[pad];
      const tile = el(
        "button",
        {
          type: "button",
          class: "kit-pad" + (item ? " set" : ""),
          "aria-label":
            "Pad " + (pad + 1) + ": " + (item ? item.display + " " + typeOf(item) : S.empty),
          title: item ? item.display + " " + typeOf(item) : S.empty,
        },
        el("span", { class: "kit-pad-no" }, String(pad + 1)),
        el("span", { class: "kit-pad-name" }, item ? item.display : S.empty),
        el("span", { class: "kit-pad-type mid" }, item ? typeOf(item) : ""),
      );
      tile.addEventListener("click", () => {
        const chosen = view.selected ? byId(view.selected) : null;
        if (chosen) assign(state, pad, chosen);
        else clear(state, pad);
        renderGrid();
      });
      tile.addEventListener("dragover", (e) => {
        if (e.preventDefault) e.preventDefault();
      });
      tile.addEventListener("drop", (e) => {
        if (e.preventDefault) e.preventDefault();
        const id = e.dataTransfer ? e.dataTransfer.getData("text/plain") : "";
        const dropped = byId(id);
        if (dropped) assign(state, pad, dropped);
        renderGrid();
      });
      return tile;
    }

    function renderGrid() {
      els.grid.replaceChildren(
        ...Array.from({ length: state.count }, (_, pad) => padTile(pad)),
      );
      els.count.textContent =
        filled(state) + " of " + state.count + " pads set.";
      if (els.write) els.write.disabled = filled(state) === 0;
      for (const [n, button] of Object.entries(els.seg))
        button.setAttribute("aria-pressed", String(Number(n) === state.count));
    }

    els.search = el("input", {
      type: "text",
      class: "lib-search",
      placeholder: S.search,
      "aria-label": S.search,
    });
    els.search.addEventListener("input", () => {
      view.query = els.search.value;
      renderList();
    });
    els.seg = {};
    const seg = el("div", { class: "seg", role: "group", "aria-label": "Pads" });
    for (const [count, label] of [
      [16, S.pads16],
      [32, S.pads32],
    ]) {
      els.seg[count] = el("button", { type: "button" }, label);
      els.seg[count].addEventListener("click", () => {
        setCount(state, count);
        renderGrid();
      });
      seg.append(els.seg[count]);
    }
    els.list = el("ul", { class: "dense kit-list", role: "listbox", "aria-label": S.list });
    els.grid = el("div", { class: "kit-grid" });
    els.count = el("p", { class: "kit-count", role: "status" });
    els.heard = el("p", { class: "kit-count kit-heard", role: "status" });
    heard = (m) => {
      const item = m.error ? null : byId(m.id);
      els.heard.textContent = m.error || S.heard(item ? item.display : "the sound", m.pad);
    };
    renderList();
    renderGrid();

    const body = [
      el("p", {}, S.lead),
      el(
        "div",
        { class: "toolbar" },
        els.search,
        seg,
        icons.button("kit", S.fill, () => {
          fill(state, listed());
          renderGrid();
        }),
        icons.button("trash", S.clear, () => {
          clearAll(state);
          renderGrid();
        }),
        el("span", { class: "grow" }),
        buildListen(),
      ),
      buildFilters(),
      el("div", { class: "kit-cols" }, els.list, els.grid),
      els.count,
      els.heard,
    ];
    const answer = await dialogs.ask({
      title: S.title,
      className: "wide kit",
      body,
      buttons: [
        { label: S.cancel, value: "cancel" },
        { label: S.write, value: "write", variant: "primary", disabled: true },
      ],
      onReady: ({ buttons }) => {
        els.write = buttons.write;
        renderGrid();
      },
    });
    heard = null;
    if (listening.asked) bridge.send("lib_audition_end");
    if (answer === "write" && filled(state) > 0) flow.kitCheck(ids(state));
    return answer === "write" ? ids(state) : null;
  }

  return { open, createKit, assign, clear, clearAll, fill, setCount, filled, ids, matching, facets };
})();

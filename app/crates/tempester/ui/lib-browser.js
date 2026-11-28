/* The Computer pane of the Library page: the library of the kind chosen at the top, sorted into the machine's folders
   (lib-folders.js), with search as you type, filters, sort, counts, keyboard navigation, check boxes (what « Store → »
   takes), a mark saying whether each item is also on the machine (lib-moves.js), a row menu, and the details pane
   under the list (lib-details.js). The decisions (what matches, what order, what is selected) are in lib-model.js,
   the item actions in lib-actions.js. Rows have a fixed height and columns of fixed width: nothing moves when a name,
   a date or a mark changes. */
"use strict";
window.Tempester = window.Tempester || {};
window.Tempester.libbrowser = (function () {
  const { el } = window.Tempester.kit;
  const bridge = window.Tempester.bridge;
  const icons = window.Tempester.icons;
  const model = window.Tempester.libmodel;
  const flow = window.Tempester.libflow;
  const F = window.Tempester.libfolders;
  const moves = window.Tempester.libmoves;
  const machine = window.Tempester.libmachine;
  const details = window.Tempester.libdetails;
  const libactions = window.Tempester.libactions;

  const KINDS = ["sounds", "beats", "projects"];
  const SORT_LABEL = { name: "Name", date: "Date modified", folder: "Sub-folder" };
  const S = {
    title: "Computer",
    subtitle: "your library",
    search: "Search name, tag, note...",
    none: "Empty. Fetch from the Tempest, or import a file.",
    noMatch: "No match in this folder.",
  };

  function clickHandler(fn) {
    return (e) => {
      if (e && e.stopPropagation) e.stopPropagation();
      fn(e || {});
    };
  }

  function create() {
    const state = {
      kind: "sounds",
      folders: { sounds: null, beats: null, projects: null },
      items: { sounds: [], beats: [], projects: [] },
      query: "",
      filters: Object.assign({}, model.NO_FILTERS),
      sort: { key: "name", dir: "asc" },
      sel: model.createSelection(),
      showFilters: false,
      trash: [],
      history: {},
      compare: {},
    };
    const act = libactions.create(state);
    const els = {};
    const listeners = [];
    let shown = [];
    let menu = null;
    let detailsKey = "";

    const send = (name, ...args) => bridge.send(name, ...args);
    const idsShown = () => shown.map((i) => i.id);
    const selected = () => shown.filter((i) => state.sel.ids.has(i.id));
    const active = () => shown.find((i) => i.id === state.sel.active) || null;
    const filed = () => state.items[state.kind].filter((i) => !i.slot);
    const folder = () => state.folders[state.kind] || F.firstFolder(state.kind, filed());
    const told = () => listeners.forEach((fn) => fn());

    /* ---- menu ----------------------------------------------------------------------------------------------- */

    function closeMenu() {
      if (!menu) return;
      if (menu.remove) menu.remove();
      menu = null;
    }

    function placeMenu(anchor, count) {
      const box = anchor.getBoundingClientRect ? anchor.getBoundingClientRect() : null;
      if (!box) return;
      const up = box.bottom + count * 44 + 8 > window.innerHeight;
      menu.style.top = (up ? Math.max(8, box.top - count * 44 - 8) : box.bottom + 4) + "px";
      menu.style.left = Math.max(8, box.right - 280) + "px";
    }

    function openMenu(anchor, entries) {
      closeMenu();
      menu = el(
        "div",
        { class: "lib-menu", role: "menu" },
        entries.map(([iconName, label, run, danger]) =>
          el(
            "button",
            {
              class: "lib-menu-item" + (danger ? " danger" : ""),
              role: "menuitem",
              type: "button",
              onclick: () => {
                closeMenu();
                run();
              },
            },
            icons.icon(iconName),
            label,
          ),
        ),
      );
      placeMenu(anchor, entries.length);
      (document.body || els.root).append(menu);
    }

    function rowMenu(item, anchor) {
      const entries = [];
      if (!item.slot) {
        if (item.kind !== "projects") entries.push(["open", "Open in Live", () => act.open(item)]);
        entries.push(["send", "Send to Live...", () => act.sendToMachine(item)]);
        entries.push(["save", "Store on the Tempest...", () => act.storeOnMachine(item)]);
        entries.push([item.favourite ? "star-filled" : "star", item.favourite ? "Remove from favourites" : "Add to favourites", () => act.favourite([item])]);
        entries.push(["rename", "Rename...", () => act.rename(item)]);
        entries.push(["tag", "Add a tag...", () => act.tag([item])]);
        entries.push(["folder", "Sort into a folder...", () => act.sortInto([item])]);
        entries.push(["move", "Move to a sub-folder...", () => act.move([item])]);
        entries.push(["duplicate", "Duplicate", () => act.duplicate(item)]);
        if (item.kind === "beats") entries.push(["export", "Export as a MIDI file", () => act.exportMidi(item)]);
      }
      entries.push(["history", "History", () => showHistory(item)]);
      if (!item.slot) entries.push(["trash", "Move to the trash...", () => act.remove([item]), true]);
      openMenu(anchor, entries);
    }

    if (document.addEventListener) {
      document.addEventListener("keydown", (e) => {
        if (e.key === "Escape") closeMenu();
      });
      document.addEventListener("click", (e) => {
        if (menu && !(menu.contains && menu.contains(e.target))) closeMenu();
      });
    }

    /* ---- the list ------------------------------------------------------------------------------------------- */

    function nameCell(item) {
      return el(
        "span",
        { class: "col-name", title: item.name + (item.path ? "  (" + item.path + ")" : "") },
        item.slot ? icons.icon("history") : null,
        item.favourite ? el("span", { class: "lib-fav", "aria-label": "favourite" }, "★") : null,
        el("span", { class: "lib-name-text" }, item.name),
      );
    }

    function markCell(item) {
      if (item.slot) return el("span", { class: "col-mark mid" }, "backups");
      const mark = moves.onMachine(item, machine.known(state.kind));
      return el("span", { class: "col-mark" + (mark.on ? " on" : " mid"), title: mark.how }, mark.mark);
    }

    function row(item) {
      const picked = state.sel.ids.has(item.id);
      const box = el("input", { type: "checkbox", "aria-label": "Check " + item.name });
      box.checked = picked;
      box.addEventListener("click", (e) => {
        if (e && e.stopPropagation) e.stopPropagation();
        select(item, { ctrl: true });
      });
      const node = el(
        "div",
        {
          class: "row-item lib-row" + (item.id === state.sel.active ? " active" : ""),
          role: "option",
          "aria-selected": String(picked),
          "data-id": item.id,
        },
        el("span", { class: "col-check" }, box),
        nameCell(item),
        markCell(item),
        el(
          "span",
          { class: "col-act" },
          icons.button("more", "More actions", clickHandler((e) => rowMenu(item, (e && e.currentTarget) || node))),
        ),
      );
      node.libBox = box;
      node.addEventListener("click", (e) => select(item, e || {}));
      node.addEventListener("dblclick", () => act.open(item));
      return node;
    }

    function select(item, mods) {
      model.selectClick(state.sel, idsShown(), item.id, {
        shift: !!mods.shiftKey || !!mods.shift,
        ctrl: !!mods.ctrlKey || !!mods.metaKey || !!mods.ctrl,
      });
      afterSelection();
    }

    /* A selection change only re-marks the rows (the list keeps its scroll position and focus). */
    function markRows() {
      let activeNode = null;
      for (const node of Array.from(els.list.children)) {
        const id = node.getAttribute("data-id");
        if (id === null) continue;
        const picked = state.sel.ids.has(id);
        node.setAttribute("aria-selected", String(picked));
        node.setAttribute("class", "row-item lib-row" + (id === state.sel.active ? " active" : ""));
        if (node.libBox) node.libBox.checked = picked;
        if (id === state.sel.active) activeNode = node;
      }
      return activeNode;
    }

    function afterSelection() {
      const node = markRows();
      renderDetails();
      renderBar();
      if (node && node.scrollIntoView) node.scrollIntoView({ block: "nearest" });
      const it = active();
      if (it && !it.slot && !state.history[it.id] && it.history > 0) send("lib_history", it.id);
      told();
    }

    function renderList() {
      if (!shown.length) {
        els.list.replaceChildren(el("div", { class: "lib-empty mid" }, filed().length ? S.noMatch : S.none));
        return;
      }
      els.list.replaceChildren(...shown.map(row));
    }

    function renderFolders(counts) {
      const open = folder();
      els.folders.replaceChildren(
        el("span", { class: "lib-folder-head" }, "Folders"),
        ...F.computerFolders(state.kind).map((name) =>
          el(
            "button",
            {
              type: "button",
              class: "lib-folder" + (name === F.UNSORTED ? " unsorted" : ""),
              "aria-current": String(name === open),
              onclick: () => openFolder(name),
            },
            el("span", { class: "lib-folder-name" }, name),
            el("span", { class: "lib-folder-count" }, String(counts[name] || 0)),
          ),
        ),
      );
    }

    function renderBar() {
      const count = state.sel.ids.size;
      els.count.textContent =
        shown.filter((i) => !i.slot).length + " in " + folder() + (count ? " - " + count + " checked" : "");
      els.clear.disabled = !count;
      els.filterButton.setAttribute("aria-pressed", String(state.showFilters));
      const n = model.activeFilterCount(state.filters);
      els.filterCount.textContent = n ? String(n) : "";
      els.filterCount.hidden = !n;
      els.filters.hidden = !state.showFilters;
      els.dir.replaceChildren(icons.icon(state.sort.dir === "asc" ? "sort-asc" : "sort-desc"));
      els.dir.setAttribute("aria-label", "Sort direction: " + (state.sort.dir === "asc" ? "ascending" : "descending"));
      els.dir.setAttribute("data-tip", els.dir.getAttribute("aria-label"));
      for (const [key, node] of Object.entries(els.heads))
        node.setAttribute(
          "aria-sort",
          state.sort.key === key ? (state.sort.dir === "asc" ? "ascending" : "descending") : "none",
        );
    }

    function showHistory(item) {
      state.sel.ids = new Set([item.id]);
      state.sel.active = item.id;
      delete state.history[item.id];
      send("lib_history", item.id);
      afterSelection();
    }

    function renderDetails() {
      const picked = selected();
      const item = active();
      /* A child that is null would be written as the text "null" by replaceChildren. */
      els.details.replaceChildren(...details.content(picked, item, state, act).filter(Boolean));
      /* A different selection starts at the top of the pane; a refresh of the same one keeps its place. */
      const key = picked.length > 1 ? "many" : item ? item.id : "";
      if (key !== detailsKey) els.details.scrollTop = 0;
      detailsKey = key;
    }

    /* ---- filters and the toolbar ---------------------------------------------------------------------------- */

    function menuSelect(label, key, allLabel) {
      const select = el("select", { "aria-label": label });
      select.addEventListener("change", () => {
        state.filters[key] = select.value;
        refresh();
      });
      els.filterSelects[key] = { select, allLabel };
      return select;
    }

    function fillSelect(key, values, extra) {
      const { select, allLabel } = els.filterSelects[key];
      const current = state.filters[key];
      const all = [["", allLabel], ...(extra || []), ...values.map((v) => [v, v])];
      select.replaceChildren(...all.map(([value, text]) => el("option", { value }, text)));
      select.value = all.some(([value]) => value === current) ? current : "";
      state.filters[key] = select.value;
    }

    function fillFilters() {
      const f = model.facetOptions(state.items[state.kind]);
      fillSelect("folder", f.folders, f.hasRoot ? [["(none)", "Main sub-folder"]] : []);
      fillSelect("tag", f.tags);
      fillSelect("source", f.sources);
      fillSelect("soundType", f.soundTypes);
      fillSelect("osc", f.oscs);
      const sounds = state.kind === "sounds";
      els.soundOnly.forEach((node) => (node.hidden = !sounds));
    }

    function favouriteChip() {
      const fav = el("button", { class: "chip", type: "button", "aria-pressed": "false" }, "Favourites only");
      fav.addEventListener("click", () => {
        state.filters.favourites = !state.filters.favourites;
        fav.setAttribute("aria-pressed", String(state.filters.favourites));
        fav.setAttribute("class", "chip" + (state.filters.favourites ? " on" : ""));
        refresh();
      });
      return fav;
    }

    function clearFilters() {
      state.filters = Object.assign({}, model.NO_FILTERS);
      els.from.value = "";
      els.to.value = "";
      els.favChip.setAttribute("class", "chip");
      els.favChip.setAttribute("aria-pressed", "false");
    }

    function buildFilters() {
      els.filterSelects = {};
      const dateInput = (key, label) => {
        const input = el("input", { type: "date", "aria-label": label });
        input.addEventListener("change", () => {
          state.filters[key] = input.value;
          refresh();
        });
        return input;
      };
      const type = menuSelect("Sound Type", "soundType", "Any Sound Type");
      const osc = menuSelect("Oscillator type", "osc", "Any oscillator type");
      els.soundOnly = [type, osc];
      els.favChip = favouriteChip();
      els.from = dateInput("from", "Modified from");
      els.to = dateInput("to", "Modified until");
      const clear = icons.button("close", "Clear all filters", () => {
        clearFilters();
        refresh();
      });
      return el(
        "div",
        { class: "lib-filters", hidden: true },
        els.favChip,
        menuSelect("Sub-folder or project", "folder", "Any sub-folder"),
        menuSelect("Tag", "tag", "Any tag"),
        menuSelect("Source", "source", "Any source"),
        type,
        osc,
        el("label", {}, "Modified from"),
        els.from,
        el("label", {}, "until"),
        els.to,
        clear,
      );
    }

    function setSort(key) {
      if (state.sort.key === key) state.sort.dir = state.sort.dir === "asc" ? "desc" : "asc";
      else state.sort = { key, dir: key === "date" ? "desc" : "asc" };
      els.sortSelect.value = state.sort.key;
      refresh();
    }

    function buildHead() {
      els.search = el("input", {
        type: "text",
        id: "lib-search",
        class: "lib-search",
        placeholder: S.search,
        "aria-label": "Search the library",
      });
      els.search.addEventListener("input", () => {
        state.query = els.search.value;
        refresh();
      });
      return el(
        "div",
        { class: "lib-pane-head" },
        el("h2", {}, S.title),
        el("span", { class: "lib-pane-sub" }, S.subtitle),
        el("span", { class: "grow" }),
        els.search,
      );
    }

    function importButton() {
      const picker = el("input", { type: "file", accept: ".syx", multiple: true, class: "hidden-input", tabindex: "-1" });
      picker.addEventListener("change", async () => {
        const files = Array.from(picker.files || []);
        picker.value = "";
        flow.importFiles(await Promise.all(files.map((f) => bridge.readFileHex(f))));
      });
      return el("span", {}, icons.button("import", "Import files...", () => picker.click()), picker);
    }

    function sortControls() {
      els.sortSelect = el(
        "select",
        { "aria-label": "Sort by" },
        Object.entries(SORT_LABEL).map(([value, text]) => el("option", { value }, "Sort: " + text)),
      );
      els.sortSelect.value = "name";
      els.sortSelect.addEventListener("change", () => {
        state.sort.key = els.sortSelect.value;
        refresh();
      });
      els.dir = icons.button("sort-asc", "Sort direction", () => {
        state.sort.dir = state.sort.dir === "asc" ? "desc" : "asc";
        refresh();
      });
      return [els.sortSelect, els.dir];
    }

    function buildToolbar() {
      els.filterButton = icons.button("filter", "Filters", () => {
        state.showFilters = !state.showFilters;
        renderBar();
      }, { pressed: false });
      els.filterCount = el("span", { class: "chip on lib-fcount", hidden: true });
      els.kitButton = icons.button(
        "kit",
        "Kit builder: sounds onto the pads...",
        () => window.Tempester.libkit.open(state.items.sounds),
      );
      els.kitButton.disabled = !window.Tempester.kit.session.connected;
      window.Tempester.kit.onSession((session) => (els.kitButton.disabled = !session.connected));
      els.trashButton = icons.button("trash", "Trash", () => act.showTrash());
      els.trashCount = el("span", { class: "chip", hidden: true });
      return el(
        "div",
        { class: "toolbar lib-toolbar" },
        els.filterButton,
        els.filterCount,
        ...sortControls(),
        el("span", { class: "grow" }),
        importButton(),
        els.kitButton,
        el("span", { class: "with-count" }, els.trashButton, els.trashCount),
        toolsButton(),
      );
    }

    /* The rarely used tools, in a menu: the toolbar must fit a pane of the default window (1320 px). */
    function toolsButton() {
      return icons.button(
        "more",
        "More",
        clickHandler((e) =>
          openMenu(e.currentTarget || els.root, [
            ["refresh", "Refresh", () => requestAll()],
            ["reveal", "Show the folder on disk", () => send("reveal", state.kind)],
          ]),
        ),
      );
    }

    /* The count and the check-all / clear buttons; what to do with several checked items is in the details pane
       (lib-details.js), which shows the batch actions as soon as two are checked. */
    function buildBar() {
      els.count = el("span", { class: "count", role: "status" });
      els.clear = icons.button("close", "Uncheck all", () => {
        state.sel = model.createSelection();
        afterSelection();
      });
      const all = icons.button("select-all", "Check all shown", () => {
        model.selectAll(state.sel, idsShown());
        afterSelection();
      });
      return el("div", { class: "toolbar lib-bar" }, els.count, el("span", { class: "grow" }), all, els.clear);
    }

    function buildHeads() {
      els.heads = {};
      const head = (key, text) => {
        els.heads[key] = el("button", { type: "button", class: "lib-head-btn", onclick: () => setSort(key) }, text);
        return els.heads[key];
      };
      return el(
        "div",
        { class: "lib-head" },
        el("span", {}),
        head("name", "Name"),
        el("span", { title: "By content for Live, by name for folders" }, "On the Tempest"),
        el("span", {}),
      );
    }

    /* ---- wiring ---------------------------------------------------------------------------------------------- */

    function setKind(kind) {
      state.kind = kind;
      state.sel = model.createSelection();
      clearFilters();
      refresh();
    }

    function openFolder(name) {
      state.folders[state.kind] = name;
      state.sel = model.createSelection();
      refresh();
    }

    function refresh() {
      fillFilters();
      const matched = model.filterItems(state.items[state.kind], state.query, state.filters);
      const open = folder();
      shown = model.sortItems(
        matched.filter((i) => i.slot || F.folderOf(i) === open),
        state.sort.key,
        state.sort.dir,
      );
      model.pruneSelection(state.sel, idsShown());
      renderFolders(F.counts(matched.filter((i) => !i.slot)));
      renderList();
      renderDetails();
      renderBar();
      told();
    }

    function requestAll() {
      for (const kind of KINDS) send("library", kind);
      send("lib_trash");
    }

    const KEYS = { ArrowDown: "down", ArrowUp: "up", Home: "home", End: "end", PageDown: "pageDown", PageUp: "pageUp" };

    function onKey(e) {
      const ids = idsShown();
      const stop = () => e.preventDefault && e.preventDefault();
      if (KEYS[e.key]) {
        stop();
        model.selectMove(state.sel, ids, KEYS[e.key], !!e.shiftKey);
      } else if (e.key === " " && state.sel.active) {
        stop();
        model.selectClick(state.sel, ids, state.sel.active, { ctrl: true });
      } else if ((e.key === "a" || e.key === "A") && (e.ctrlKey || e.metaKey)) {
        stop();
        model.selectAll(state.sel, ids);
      } else if (e.key === "Escape") {
        state.sel = model.createSelection();
      } else if (e.key === "Enter" && active()) {
        stop();
        return act.open(active());
      } else if ((e.key === "Delete" || e.key === "Backspace") && selected().length) {
        stop();
        return act.remove(selected().filter((i) => !i.slot));
      } else return;
      afterSelection();
    }

    function listen() {
      bridge.on("library", (m) => {
        if (!state.items[m.kind]) return;
        /* Rust sends the file path as `name` and the internal name as `display`; the page says name and path. */
        state.items[m.kind] = m.files.map((f) => Object.assign({}, f, { path: f.name, name: f.display }));
        if (typeof m.trash === "number") setTrashCount(m.trash);
        refresh();
      });
      bridge.on("lib_trash", (m) => {
        state.trash = m.items;
        setTrashCount(m.items.length);
      });
      bridge.on("lib_history", (m) => {
        state.history[m.id] = m;
        renderDetails();
      });
      bridge.on("lib_compare", (m) => {
        state.compare[m.id + ":" + m.version] = m.lines;
        renderDetails();
      });
      bridge.on("lib_done", () => {
        state.history = {};
        state.compare = {};
        const it = active();
        if (it && it.history) send("lib_history", it.id);
      });
      machine.onChange(() => renderList());
    }

    function build() {
      els.filters = buildFilters();
      els.list = el("div", {
        class: "lib-list dense",
        role: "listbox",
        tabindex: "0",
        "aria-multiselectable": "true",
        "aria-label": "Library items",
      });
      els.list.addEventListener("keydown", onKey);
      els.folders = el("nav", { class: "lib-folders", "aria-label": "Computer folders" });
      els.details = el("aside", { class: "lib-details", "aria-label": "Details" });
      els.root = el(
        "section",
        { class: "lib-pane computer", "aria-label": S.title },
        buildHead(),
        el(
          "div",
          { class: "lib-pane-body" },
          els.folders,
          el(
            "div",
            { class: "lib-pane-main" },
            buildToolbar(),
            els.filters,
            buildBar(),
            el("div", { class: "lib-listwrap" }, buildHeads(), els.list),
            els.details,
          ),
        ),
      );
      listen();
      refresh();
      return els.root;
    }

    function setTrashCount(n) {
      if (!els.trashCount) return;
      els.trashCount.textContent = String(n);
      els.trashCount.hidden = !n;
      state.trashCount = n;
    }

    return {
      build,
      state,
      requestAll,
      refresh,
      setKind,
      openFolder,
      folder,
      checked: () => selected().filter((i) => !i.slot),
      onChange: (fn) => listeners.push(fn),
      actions: act,
      onKey,
    };
  }

  return { create };
})();

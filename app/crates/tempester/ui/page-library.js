/* Library page, two panes built the same way: « Computer » (the library, lib-browser.js) on the left, « Tempest »
   (what the machine plays now and its folders, lib-tempest-pane.js) on the right, one kind selector for both at the
   top, Store (→) and Fetch (←) between them (lib-panes.js), and a journal line at the bottom with the last thing
   the library did. Sending to the machine always goes through a look at what the machine holds (lib-flow.js). */
"use strict";
(function () {
  const { el, toast, errorText } = window.Tempester.kit;
  const bridge = window.Tempester.bridge;
  const kit = window.Tempester.kit;
  const icons = window.Tempester.icons;
  const flow = window.Tempester.libflow;

  const KINDS = [
    ["sounds", "Sounds"],
    ["beats", "Beats"],
    ["projects", "Projects"],
  ];
  const S = {
    title: "Library",
    lead: "Left: the computer, in the Tempest's folders. Right: the Tempest. Live is what plays now; its folders are kept after power-off. Check items, then press → to store or ← to fetch: anything that replaces something asks first. To read the Tempest, update its OS (Tempester 1.5.2.0; folders: 1.7.1.0).",
    journalIdle: "What the library does shows here.",
  };

  function kindSelector(onPick) {
    const buttons = {};
    const group = el("div", { class: "seg lib-kinds", role: "group", "aria-label": "Kind" });
    for (const [kind, label] of KINDS) {
      buttons[kind] = el("button", { type: "button", onclick: () => onPick(kind) }, label);
      group.append(buttons[kind]);
    }
    function render(current, items) {
      for (const [kind, label] of KINDS) {
        buttons[kind].textContent = label + " (" + items[kind].filter((i) => !i.slot).length + ")";
        buttons[kind].setAttribute("aria-pressed", String(kind === current));
      }
    }
    return { node: group, render };
  }

  function journal() {
    const text = el("span", { class: "lib-status-text mid" }, S.journalIdle);
    const mark = el("span", {}, icons.icon("info"));
    const more = el("span", { class: "chip", hidden: true });
    const node = el(
      "footer",
      { class: "lib-status", role: "status", "aria-label": "Journal" },
      el("span", { class: "lib-journal-label" }, "Journal"),
      mark,
      text,
      more,
      icons.button("list", "All messages", () => window.Tempester.libactions.showLog()),
    );
    flow.onLog((log) => {
      const last = log[0];
      const line = last ? last.title + ": " + (last.lines[0] || "") : "";
      text.textContent = line;
      text.setAttribute("title", line);
      text.setAttribute("class", "lib-status-text");
      mark.replaceChildren(icons.icon(last && last.bad ? "warning" : "check"));
      more.textContent = last && last.lines.length > 1 ? "+" + (last.lines.length - 1) + " more" : "";
      more.hidden = !(last && last.lines.length > 1);
      node.setAttribute("class", "lib-status" + (last && last.bad ? " bad" : ""));
    });
    return node;
  }

  function build(root) {
    const computer = window.Tempester.libbrowser.create();
    const tempest = window.Tempester.libtempest.create((kind) => computer.state.items[kind]);
    const panes = window.Tempester.libpanes.create(computer, tempest);
    const kinds = kindSelector((kind) => {
      computer.setKind(kind);
      tempest.setKind(kind);
    });
    computer.onChange(() => kinds.render(computer.state.kind, computer.state.items));
    root.append(
      el(
        "div",
        { class: "lib-title-row" },
        el("h2", {}, S.title),
        icons.info(S.lead, "About the library"),
        kinds.node,
      ),
      el("div", { class: "lib-panes" }, computer.build(), panes.build(), tempest.build()),
      journal(),
    );
    kinds.render(computer.state.kind, computer.state.items);
    bridge.on("error", (m) => {
      if (window.Tempester.liblive.COMMANDS.includes(m.during) || m.during === "open_library") toast(errorText(m));
    });
    window.Tempester.libpage = { browser: computer, tempest, panes };
  }

  kit.registerPage({
    id: "library",
    title: S.title,
    build,
    onShow: () => {
      window.Tempester.libpage.browser.requestAll();
      window.Tempester.libpage.tempest.show();
    },
  });
})();

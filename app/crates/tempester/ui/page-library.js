/* Library page, two panes built the same way: « Computer » (the library, lib-browser.js) on the left, « Tempest »
   (what the machine plays now and its folders, lib-tempest-pane.js) on the right, one kind selector for both at the
   top (each tab says how many items of its kind are on the computer and on the Tempest, whatever is open below), Store (→) and Fetch (←) between them (lib-panes.js), and a journal line at the bottom with the last thing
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
    computer: "Computer",
    tempest: "Tempest",
    unknown: "?",
    unknownHow: "Not known: connect the Tempest (its folders are counted from Tempester 1.7.1.0).",
    tempestHow: "Files in the Tempest's folders, kept after power-off.",
    spoken: (label, here, there) =>
      label + ": " + here + " on the computer, " + (there === null ? "not known" : there) + " on the Tempest",
  };

  /* One tab per kind, each with its two counts: the library's items (auto backups left out) and the files in the
     Tempest's folders (null while not known: not connected, or an OS that does not count them). */
  function kindSelector(onPick) {
    const tabs = {};
    const group = el("div", { class: "seg lib-kinds", role: "group", "aria-label": "Kind" });
    const count = (side) => {
      const n = el("strong", {});
      return { n, node: el("span", { class: "lib-kind-count" }, side + " ", n) };
    };
    for (const [kind, label] of KINDS) {
      const here = count(S.computer);
      const there = count(S.tempest);
      const button = el(
        "button",
        { type: "button", onclick: () => onPick(kind) },
        el("span", { class: "lib-kind-name" }, label),
        el("span", { class: "lib-kind-counts" }, here.node, there.node),
      );
      tabs[kind] = { button, here, there };
      group.append(button);
    }
    function render(current, items, onTempest) {
      for (const [kind, label] of KINDS) {
        const { button, here, there } = tabs[kind];
        const local = items[kind].filter((i) => !i.slot).length;
        const remote = onTempest(kind);
        here.n.textContent = String(local);
        there.n.textContent = remote === null ? S.unknown : remote;
        there.node.setAttribute("title", remote === null ? S.unknownHow : S.tempestHow);
        button.setAttribute("aria-label", S.spoken(label, local, remote));
        button.setAttribute("aria-pressed", String(kind === current));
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
    const machine = window.Tempester.libmachine;
    const onTempest = (kind) => (kit.session.connected ? machine.totalText(kind) : null);
    const renderKinds = () => kinds.render(computer.state.kind, computer.state.items, onTempest);
    computer.onChange(renderKinds);
    machine.onChange(renderKinds);
    kit.onSession(renderKinds);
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
    renderKinds();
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

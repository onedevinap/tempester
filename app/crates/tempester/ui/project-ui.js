/* The whole project, for the Library page: the strip of « Live » for projects on the Tempest side (« ← Fetch » asks
   the machine for it, lib-panes.js; here: wait for the menu's Send Project, the progress, and the progress, cancel and
   « fetch it back and compare » of a project sent back from the library), whose long explanations are in an info
   badge. What to keep of what arrives is decided in the review dialog, what a send replaces in the project dialog
   (lib-dialogs.js). Loaded before the page. */
"use strict";
window.Tempester = window.Tempester || {};
window.Tempester.project = (function () {
  const { el, toast } = window.Tempester.kit;
  const bridge = window.Tempester.bridge;
  const kit = window.Tempester.kit;
  const icons = window.Tempester.icons;

  const S = {
    title: "Project",
    lead: "← fetches the whole project (its beats and sounds) into the folder open on the computer; a review comes first. Update the Tempest's OS for this (Tempester 1.6.1.0).",
    receiveHint: "With an older OS: press Wait, then choose Send Project in the Tempest's menu.",
    note: "Its beats and sounds also appear under Beats and Sounds, in a folder named after it.",
    sendNote:
      "To send one back: check it on the computer, open Live, press →. The Tempest's project is backed up first.",
    ask: "Ask the Tempest for its project",
    open: "Open a project file (goes to Unsorted)",
    receive: "Wait for Send Project from the Tempest",
    cancel: "Cancel",
    fakeButton: "Play the machine's Send Project (fake machine)",
    fakePartialButton: "Play a Send Project with absent beats (fake machine)",
    fakeDefectOff:
      "The fake machine reads Play Lists correctly. Click to make it read them like the stock OS (n°28 defect).",
    fakeDefectOn:
      "The fake machine reads Play Lists like the stock OS (n°28 defect). Click to make it read them correctly.",
    cancelSend: "Stop sending",
    verify: "Check what the Tempest received",
    sending: (m) => (m.message ? "Sending: beat " + m.message + " of " + m.beats + "." : "Sending: project settings."),
    sent: (m) => "Project sent: " + m.beats + " beat(s).",
    sendCancelled: () => "Send cancelled. The Tempest's project is now a mix of old and new.",
    listening: "Waiting: choose Send Project in the Tempest's menu.",
    asking: "Asking the Tempest for its project...",
    receiving: (m) => "Receiving: beat " + m.beat + ".",
    header: "Receiving: project settings.",
    review: "Received. Choose what to keep.",
    absent: (m) => " Incomplete: beat" + (m.absent_beats.length > 1 ? "s " : " ") + m.absent_beats.join(", ") + " missing.",
    saved: (m) =>
      "Project saved: " + m.written + " new, " + m.updated + " updated, " + m.skipped + " skipped (" + m.beats +
      " of " + m.total + " beats, " + m.sounds + " sounds" + (m.duplicates ? ", " + m.duplicates + " repeats not kept twice" : "") +
      ")." + (m.partial ? S.absent(m) : ""),
    idle: "Nothing fetched yet.",
    cancelled: "Cancelled. Nothing saved.",
  };

  function tools() {
    const els = {};
    els.status = el("p", { class: "lib-card-status", role: "status" }, S.idle);
    els.status.setAttribute("title", S.idle);
    /* One line with an ellipsis: the full text is the tooltip. */
    function say(text) {
      els.status.textContent = text;
      els.status.setAttribute("title", text);
    }
    els.bar = el("div");
    els.meter = el("div", { class: "progress slim", hidden: true }, els.bar);
    els.ask = icons.button("refresh", S.ask, () => bridge.send("ask_project"));
    const picker = el("input", { type: "file", accept: ".syx", class: "hidden-input", tabindex: "-1" });
    picker.addEventListener("change", async () => {
      const file = picker.files[0];
      picker.value = "";
      if (file) window.Tempester.libflow.importFiles([await bridge.readFileHex(file)]);
    });
    els.open = el("span", {}, icons.button("open", S.open, () => picker.click()), picker);
    els.receive = icons.button(
      "play",
      S.receive,
      () => bridge.send("receive_project"),
      { text: "Wait" },
    );
    let sending = false;
    els.cancel = icons.button("close", S.cancel, () =>
      bridge.send(sending ? "lib_project_cancel" : "project_cancel"),
    );
    els.cancel.hidden = true;
    els.verify = icons.button(
      "compare",
      S.verify,
      () => bridge.send("lib_project_verify"),
    );
    els.verify.disabled = true;
    let defect = false;
    els.defect = icons.button("warning", S.fakeDefectOff, () =>
      bridge.send("fake_project_defect", defect ? 0 : 1),
    );
    els.defect.hidden = true;
    els.fake = icons.button("play", S.fakeButton, () =>
      bridge.send("fake_project_send"),
    );
    els.fakePartial = icons.button("warning", S.fakePartialButton, () =>
      bridge.send("fake_project_send_partial"),
    );
    els.fake.hidden = true;
    els.fakePartial.hidden = true;
    const node = el(
      "div",
      { class: "lib-live-tools" },
      els.status,
      el(
        "div",
        { class: "toolbar" },
        els.ask,
        els.open,
        els.receive,
        els.verify,
        // after the others: appearing while a project moves, it shifts none of them
        els.cancel,
        el("span", { class: "grow lib-meter" }, els.meter),
        els.fake,
        els.fakePartial,
        els.defect,
        icons.info(
          S.lead + " " + S.receiveHint + " " + S.note + " " + S.sendNote,
          "About the project",
        ),
      ),
    );

    let verifiable = false;
    function busy(on) {
      els.receive.disabled = on || !kit.session.connected;
      els.ask.disabled = on || !kit.session.connected;
      els.cancel.hidden = !on;
      els.verify.disabled = on || !verifiable || !kit.session.connected;
    }

    /* After a send: offer to fetch the project back and compare (it changes nothing on the machine). */
    async function offerVerify() {
      const ok = await window.Tempester.dialogs.confirm({
        title: "Project sent",
        lines: ["Check what the Tempest received? This only reads it."],
        okLabel: "Check",
        noLabel: "Not now",
      });
      if (ok) bridge.send("lib_project_verify");
    }

    function onSend(m) {
      const running = m.state === "started" || m.state === "sending";
      sending = running;
      if (m.state === "started") verifiable = false;
      if (m.state === "done") verifiable = true;
      busy(running);
      els.meter.hidden = !running;
      els.bar.style.width = ((m.sent * 100) / Math.max(m.total, 1)).toFixed(1) + "%";
      if (running) say(S.sending(m));
      else if (m.state === "done") {
        say(S.sent(m));
        offerVerify();
      }
      else if (m.state === "cancelled")
        say(S.sendCancelled(m));
      else {
        say(m.message);
        toast(m.message);
      }
    }

    function onProject(m) {
      const running = m.state === "listening" || m.state === "receiving";
      busy(running);
      els.meter.hidden = !running;
      els.bar.style.width = ((m.beat * 100) / m.total).toFixed(1) + "%";
      if (m.state === "listening")
        say(m.mode === "fetch" ? S.asking : S.listening);
      else if (m.state === "receiving")
        say(m.beat ? S.receiving(m) : S.header);
      else if (m.state === "review") say(S.review);
      else if (m.state === "failed") {
        say(m.message);
        toast(m.message);
      } else if (m.state === "idle") say(S.cancelled);
    }

    bridge.on("project", onProject);
    bridge.on("project_send", onSend);
    bridge.on("fake_project_defect", (m) => {
      defect = m.on;
      const label = m.on ? S.fakeDefectOn : S.fakeDefectOff;
      els.defect.setAttribute("title", label);
      els.defect.setAttribute("aria-label", label);
      els.defect.setAttribute("aria-pressed", String(m.on));
    });
    bridge.on("project_saved", (m) => {
      say(S.saved(m));
    });
    bridge.on("error", (m) => {
      if (
        ["receive_project", "fetch_project", "fake_project_send"].includes(
          m.during,
        )
      )
        toast(kit.errorText(m));
    });
    kit.onSession((session) => {
      busy(!els.cancel.hidden);
      els.fake.hidden = !session.fake;
      els.fakePartial.hidden = !session.fake;
      els.defect.hidden = !session.fake;
    });
    busy(false);
    return node;
  }

  return { tools };
})();

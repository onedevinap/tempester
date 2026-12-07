/* The files of the Library page, in the order ui/index.html loads them, for every Library test and its counter-proof
   (one list: a module added to the page is added here once). lib-panes.test.js checks that index.html loads every
   lib-*.js named here, in this order. */
"use strict";

const SCRIPTS = [
  "bridge.js",
  "icons.js",
  "kit.js",
  "project-ui.js",
  "panel-perform.js",
  "lib-model.js",
  "lib-dialogs.js",
  "lib-flow.js",
  "lib-folders.js",
  "lib-kit.js",
  "lib-moves.js",
  "lib-machine.js",
  "lib-actions.js",
  "lib-details.js",
  "lib-browser.js",
  "lib-live.js",
  "lib-tempest-pane.js",
  "lib-panes.js",
  "page-library.js",
];

const STYLES = ["library.css", "compact.css"];

module.exports = { SCRIPTS, STYLES, ALL: SCRIPTS.concat(STYLES) };

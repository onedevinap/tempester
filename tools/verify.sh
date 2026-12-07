#!/bin/bash
# Full check of the repository, to run before every commit. Red at the first failure (non-zero exit code).
#
# usage: tools/verify.sh <folder of the DSI .syx files> [--long | --scope <base ref> | --archive] [--no-cache]
# The 1.x line is frozen and the 2.x line is open (refs/adr/003-os-2-line.md): by default each frozen version (Main
# 1.5.1.0 to 1.6.9.0, test builds included, Tempester Voice 1.5.1.0 to 1.5.1.2) is only rebuilt from its recipes and
# compared with its recorded hashes, pinned by versions/frozen.tsv; a 2.x version is proved by a word diff against
# 1.6.9.0 and by its own new patches' simulations. Nothing of the old line is proved again.
#   --long: adds the layout counter-proofs of the app's page (TEMPESTER_LONG=1).
#   --archive: adds every proof of the frozen line, as it was before the freeze (the unions of the combined releases,
#      the Tempester Voice proofs and counter-proofs per version, the simulations of steps 6-17 and the exports read by
#      the app, hours of simulation): never run by default, by --long or by --scope; implies --long.
#   --scope <base ref>: for an agent's commit in its own copy of the repository: when nothing changed since <base ref>
#      can reach the app step (tools/verify_scope.py: documentation and tools the app never runs), step 5 is skipped
#      and the last line says so instead of "all green"; the steps that prove the shared tools themselves (marked
#      "tools" below) run only when the change reaches tools/, tests/, patch/, versions/, refs/symbols*.tsv or
#      public-src/ (verify_scope.py --tools), and a run that skipped them does not end with "all green" either.
#      The merged tree always gets the full run before a push.
#      When every change is a page file of the app (ui/, ui-tests/) or documentation, only what a page file reaches
#      runs (tools/verify_ui_scope.sh: tools compile, the Python tests that read the page, the page tests and the Rust
#      tests of src/ui, through the registry: only the page tests that read a changed file run), and the last line is
#      "all green".
#   --no-cache (anywhere): no result of an earlier run is reused (VERIFY_CACHE=cold): for a public release or before an
#      OS goes to the machine. Otherwise (the run before a push included) a simulation, a node page test, a browser layout
#      test or a Rust test binary whose every traced input is byte-identical to a green run is not run again, marked
#      "(cached, key …)": tools/verify_cache.sh for the simulations, tools/verify_cache_app.py for the app step.
# Checks:
#   1. round trip dsi_unpack -> dsi_pack identical to the byte on the four stock OSes;
#   2. the frozen line intact (tools/frozen_line.py: every 1.x manifest's hashes = versions/frozen.tsv, no new 1.x
#      version); every Main manifest of line 1 or 2, named after its version, each number once (line_diff.py --list);
#      every version of versions/*.json and versions/archive/*.json built with all its checks
#      (build_version.py, in parallel), including its recorded hashes sha256_image / sha256_image_written / sha256_syx
#      (stale or edited: red; new 2.x version: build_version.py --record);
#   2b. the 2.x line, found by the manifests' version field: each 2.x version keeps every recipe of 1.6.9.0 (its digits
#      recipe apart) and differs from 1.6.9.0's image only by its new recipes' words and the version digits
#      (tools/line_diff.py; tools: 1.6.8.0's image as the base, an altered word, a 1.6.9.0 recipe dropped and a malformed
#      number each refused, the same manifest in versions/archive/ accepted), and its new patches' simulations with
#      their counter-proofs, which declare exactly the new recipes they prove (sims_line2 in tools/verify_simulations.sh);
#   2c. the additions admitted to the frozen line (a 1.x later than 1.6.9.0, each admitted by its own row of
#      versions/frozen.tsv: 1.6.9.1, refs/adr/004-1691-correction.md; 1.7.0.0-a and 1.7.0.0,
#      refs/adr/005-1700-indexed-sysex.md; 1.7.1.0-a and 1.7.1.0, refs/adr/007-171-files-on-the-machine.md; 1.7.2.0-a
#      and 1.7.2.0, refs/adr/008-172-test-build.md; 1.7.3.0-a and 1.7.3.0, refs/adr/009-173-test-build.md): its image
#      differs from its declared base (1.6.9.1: 1.6.9.0; 1.7.0.0-a and 1.7.0.0: 1.6.9.1; 1.7.1.0-a and 1.7.1.0:
#      1.7.0.0; 1.7.2.0-a and 1.7.2.0: 1.7.1.0; 1.7.3.0-a and 1.7.3.0: 1.7.2.0) by the words of its declared
#      fix recipes and the version digits only (line_diff.py --correction; tools: 1.6.8.0's image as the base, an
#      altered word, the base's image as the version, a recipe it does not list as the fix, 2.0.0.0 as a correction
#      each refused), and its fix's simulations with their counter-proofs (sims_line1fix);
#   3. (tools) counter-proofs of build_version.py: two patches on the same address, flasher page touched, hash altered
#      or missing, a recipe of a frozen version altered -> refused (the message names the manifest and the field);
#   3b. every patch is a canonical recipe (classify_patches.py --check) and nothing publishable holds DSI firmware
#      content (dsi_content_guard.py on the default tree); (tools) the guard's counter-proofs;
#   3c. Voice recipes: (tools) a test recipe written and built as a Voice version, the forbidden writes refused
#      (voice_recipe_counter_proofs.py) and the hand encoder's self-test on DSI's image (pic24_asm.py); the Voice
#      sources rebuilt to their recipes, the release table regenerated, patch/voice/ canonical and versions/voice/
#      built and compared with their hashes; a Voice version of the open line (2.x) also gets the simulated update and
#      the Tempester Voice proofs;
#   4. the Python tools compile; (tools) verify_scope.py's self-test, tempest_midi.swift compiles (nothing is sent to
#      the machine), tests/test_*.py pass (the ones that read the app's page always), the Voice simulator's
#      self-checks on DSI's image;
#   5. Rust workspace app/ (tools/test_app.sh): generated tables up to date, cargo fmt, clippy -D warnings, tests, and the
#      #[ignore] tests on the real DSI files in <folder> (TEMPESTER_DSI_SYX), with a disposable HOME, built in this copy's
#      own app/target; the node page tests, the browser layout tests and each Rust test binary go through the registry of
#      proven results (tools/verify_cache_app.py: a CSS change re-runs the tests that read it, a change in one crate the
#      test binaries that link it);
#   6.-17. option --archive: the simulations of the frozen line and their counter-proofs (tools/verify_simulations.sh,
#      private: they run the image's code at DSI's routine addresses; the public tree has no simulator and says so).
# Works in a temporary folder; writes nothing in the repository outside work/ (decoded images, not versioned).
set -euo pipefail
P="$(cd "$(dirname "$0")/.." && pwd)"
ARGS=()
for a in "$@"; do if [ "$a" = --no-cache ]; then export VERIFY_CACHE=cold; else ARGS+=("$a"); fi; done
# Set before the scope dispatch: the UI scope (tools/verify_ui_scope.sh, which ends the run) reaches test_app.sh, whose
# app tests go through the registry only when VERIFY_CACHE is on or cold.
export VERIFY_CACHE=${VERIFY_CACHE:-on}
set -- ${ARGS[@]+"${ARGS[@]}"}
SYX=${1:?"folder of the DSI .syx files expected"}
LONG=0 ARCHIVE=0 TOOLS=1 SCOPE=full BASE_REF=${3:-}
case "${2:-}" in
  "") ;;
  --long) LONG=1 ;;
  --archive) ARCHIVE=1 LONG=1 ;;
  --scope)
    python3 -I "$P/tools/verify_scope.py" "$P" "${3:?"base ref expected after --scope"}" > "${TMPDIR:-/tmp}/verify_scope.$$" \
      || { cat "${TMPDIR:-/tmp}/verify_scope.$$"; rm -f "${TMPDIR:-/tmp}/verify_scope.$$"; exit 1; }
    SCOPE=$(head -1 "${TMPDIR:-/tmp}/verify_scope.$$")
    echo "scope since $3: $SCOPE"; tail -n +2 "${TMPDIR:-/tmp}/verify_scope.$$"
    python3 -I "$P/tools/verify_scope.py" "$P" "$3" --tools > "${TMPDIR:-/tmp}/verify_scope.$$" \
      || { cat "${TMPDIR:-/tmp}/verify_scope.$$"; rm -f "${TMPDIR:-/tmp}/verify_scope.$$"; exit 1; }
    [ "$(head -1 "${TMPDIR:-/tmp}/verify_scope.$$")" = tools ] || TOOLS=0
    echo "tool proofs since $3: $([ "$TOOLS" = 1 ] && echo run || echo skipped)"; tail -n +2 "${TMPDIR:-/tmp}/verify_scope.$$"
    rm -f "${TMPDIR:-/tmp}/verify_scope.$$"
    ;;
  *) echo "unknown option ${2}: expected --long, --scope <base ref> or --archive"; exit 1 ;;
esac
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
ok() { printf '  ✔ %s\n' "$1"; }
skipped() { echo "  - $1: skipped, no tool, test, recipe or manifest changed since $BASE_REF (verify_scope.py --tools)"; }
# shellcheck source=tools/verify_ui_scope.sh
if [ "$SCOPE" = ui ]; then . "$P/tools/verify_ui_scope.sh"; fi
# The firmware simulations (tools/verify_simulations.sh) run the code of the user's own image at the addresses of
# DSI's routines: they stay in the private repository. The public export writes SIMULATIONS=withheld on the next line
# (then the verifier says they are not in the tree); with SIMULATIONS=required a missing driver is red.
SIMULATIONS=withheld
if [ "$SIMULATIONS" = required ]; then
  # shellcheck source=tools/verify_simulations.sh
  . "$P/tools/verify_simulations.sh"
  # shellcheck source=tools/verify_cache.sh
  . "$P/tools/verify_cache.sh"
fi
simulations() {
  if [ "$SIMULATIONS" = required ]; then
    "sims_$1"
  elif [ "$1" = line2 ] || [ "$1" = line1fix ]; then
    echo "  - firmware simulations: not in this tree (kept private, see docs/testing.md)"
  fi
}
# Builds the manifests given into <output folder>, as many at once as the machine has processors (the builds are
# independent: each writes its own files), then prints their first lines in the order given; red at the first one
# refused, with its message.
JOBS=$(getconf _NPROCESSORS_ONLN 2> /dev/null || echo 4)
build_versions() {
  local stock=$1 out=$2 logs="$2.logs" v n
  shift 2
  mkdir -p "$logs"
  printf '%s\0' "$@" | BV_TOOL="$P/tools/build_version.py" BV_STOCK="$stock" BV_OUT="$out" BV_LOGS="$logs" \
    xargs -0 -n 1 -P "$JOBS" sh -c 'n=$(basename "$1" .json)
python3 -I "$BV_TOOL" "$1" "$BV_STOCK" "$BV_OUT" > "$BV_LOGS/$n.txt" 2>&1 || : > "$BV_LOGS/$n.failed"' sh
  for v in "$@"; do
    n=$(basename "$v" .json)
    if [ -e "$logs/$n.failed" ] || [ ! -s "$logs/$n.txt" ]; then cat "$logs/$n.txt"; echo "  ✘ $n.json"; exit 1; fi
    head -1 "$logs/$n.txt" | sed 's/^/  ✔ /'
  done
}
version_of_manifest() { python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' "$1"; }

echo "1. round trip of the stock OSes"
for f in Main_1.5.0.2:71 Voice_1.5:72 Panel_1.3:73 Sam_1.1:74; do
  name=${f%%:*}; id=${f##*:}
  python3 -I "$P/tools/dsi_unpack.py" "$SYX/Tempest_$name.syx" "$T/$name.bin" > /dev/null
  python3 -I "$P/tools/dsi_pack.py" "$T/$name.bin" "$id" "$T/$name.syx" > /dev/null
  cmp -s "$T/$name.syx" "$SYX/Tempest_$name.syx" || { echo "  ✘ $name: the rebuilt .syx differs"; exit 1; }
  ok "$name"
done
mkdir -p "$P/work"; cp "$T/Main_1.5.0.2.bin" "$P/work/Main_1.5.0.2.bin"

echo "2. versions"
python3 -I "$P/tools/frozen_line.py" "$P" --check > "$T/frozen.txt" || { cat "$T/frozen.txt"; exit 1; }
ok "$(cat "$T/frozen.txt")"
# Every Main manifest is of line 1 (frozen) or 2 (open), named after its version, with a number of its own (the builds
# below write Main_<version>.bin side by side); the 2.x ones, found by their version field, are proved in step 2b.
python3 -I "$P/tools/line_diff.py" --list "$P" > "$T/line2.tsv" || { cat "$T/line2.tsv"; exit 1; }
ok "manifests named after their versions, each number once, lines 1 and 2 only; 2.x: $(cut -f1 "$T/line2.tsv" | paste -sd ' ' -)"
# Each build also compares its image and .syx SHA-256 with the ones recorded in the manifest (stale or edited -> red,
# the message names the manifest, the field and the command that records the fresh value).
build_versions "$T/Main_1.5.0.2.bin" "$T/versions" "$P"/versions/*.json "$P"/versions/archive/*.json
V=$T/versions
if [ "$ARCHIVE" = 1 ]; then
  # A combined release is exactly the union of its test builds (each made on the previous release) plus its version
  # digits: no word changed by two test builds, every test build's word in the release, nothing else changed.
  U165=("$V/Main_1.6.4.0.bin" "$V/Main_1.6.5.0.bin" "$P/patch/version_1.6.5.0.json")
  python3 -I "$P/tools/version_union.py" "${U165[@]}" "$V"/Main_1.6.5.0-[f-j].bin > "$T/union.txt" || { cat "$T/union.txt"; exit 1; }
  ok "1.6.5.0 = 1.6.4.0 + $(tail -1 "$T/union.txt")"
  U163=("$V/Main_1.6.2.0.bin" "$V/Main_1.6.3.0.bin" "$P/patch/version_1.6.3.0.json")
  python3 -I "$P/tools/version_union.py" "${U163[@]}" "$V/Main_1.6.3.0-a.bin" "$V/Main_1.6.3.0-b.bin" "$V/Main_1.6.3.0-c.bin" \
    > "$T/union.txt" || { cat "$T/union.txt"; exit 1; }
  ok "1.6.3.0 = 1.6.2.0 + $(tail -1 "$T/union.txt")"
  U162=("$V/Main_1.6.1.0.bin" "$V/Main_1.6.2.0.bin" "$P/patch/version_1.6.2.0.json")
  python3 -I "$P/tools/version_union.py" "${U162[@]}" "$V"/Main_1.6.1.[1-5].bin > "$T/union.txt" || { cat "$T/union.txt"; exit 1; }
  ok "1.6.2.0 = 1.6.1.0 + $(tail -1 "$T/union.txt")"
  # Counter-proofs: a test build left out, a test build given twice, the base as the release, one word of the release
  # altered, each refused.
  python3 -I - "$V/Main_1.6.3.0.bin" "$T/altered.bin" <<'EOF'
import sys
b = bytearray(open(sys.argv[1], 'rb').read())
b[0x7E000] ^= 1                              # erased flash that no patch writes
open(sys.argv[2], 'wb').write(b)
EOF
  refused() { if python3 -I "$P/tools/version_union.py" "$@" > /dev/null 2>&1; then echo "  ✘ union: accepted: $*"; exit 1; fi; }
  refused "${U163[@]}" "$V/Main_1.6.3.0-a.bin" "$V/Main_1.6.3.0-b.bin"
  refused "${U163[@]}" "$V/Main_1.6.3.0-a.bin" "$V/Main_1.6.3.0-b.bin" "$V/Main_1.6.3.0-c.bin" "$V/Main_1.6.3.0-c.bin"
  refused "$V/Main_1.6.2.0.bin" "$V/Main_1.6.2.0.bin" "$P/patch/version_1.6.3.0.json" "$V/Main_1.6.3.0-a.bin"
  refused "$V/Main_1.6.2.0.bin" "$T/altered.bin" "$P/patch/version_1.6.3.0.json" "$V/Main_1.6.3.0-a.bin" \
    "$V/Main_1.6.3.0-b.bin" "$V/Main_1.6.3.0-c.bin"
  ok "version_union.py: a test build left out, given twice, the base as the release, one altered word: each refused"
  # 1.6.6.0: its test builds are stacked (1.6.6.0-b = 1.6.6.0-a + n°63): each owns what it changes from the previous one.
  U166=("$V/Main_1.6.5.0.bin" "$V/Main_1.6.6.0.bin" "$P/patch/version_1.6.6.0.json")
  python3 -I "$P/tools/version_union.py" --stacked "${U166[@]}" "$V/Main_1.6.6.0-a.bin" "$V/Main_1.6.6.0-b.bin" \
    > "$T/union.txt" || { cat "$T/union.txt"; exit 1; }
  ok "1.6.6.0 = 1.6.5.0 + $(tail -1 "$T/union.txt") (stacked test builds)"
  refused --stacked "${U166[@]}" "$V/Main_1.6.6.0-a.bin"
  refused --stacked "${U166[@]}" "$V/Main_1.6.6.0-b.bin" "$V/Main_1.6.6.0-a.bin"
  refused "${U166[@]}" "$V/Main_1.6.6.0-a.bin" "$V/Main_1.6.6.0-b.bin"
  ok "version_union.py --stacked: 1.6.6.0-b left out, the builds in the wrong order, the stacked builds read as side by side: each refused"
  # 1.6.7.0: one test build, 1.6.7.0-a = 1.6.6.0 + n°63 in its 1.6.7.0 form + n°64.
  U167=("$V/Main_1.6.6.0.bin" "$V/Main_1.6.7.0.bin" "$P/patch/version_1.6.7.0.json")
  python3 -I "$P/tools/version_union.py" "${U167[@]}" "$V/Main_1.6.7.0-a.bin" > "$T/union.txt" || { cat "$T/union.txt"; exit 1; }
  ok "1.6.7.0 = 1.6.6.0 + $(tail -1 "$T/union.txt")"
  refused "${U167[@]}" "$V/Main_1.6.6.0-b.bin"
  refused "$V/Main_1.6.6.0.bin" "$V/Main_1.6.6.0.bin" "$P/patch/version_1.6.7.0.json" "$V/Main_1.6.7.0-a.bin"
  ok "version_union.py: 1.6.7.0 with 1.6.6.0-b in place of 1.6.7.0-a, the base as the release: each refused"
  # 1.6.8.0: one test build, 1.6.8.0-a = 1.6.7.0 with n°62 in its 1.6.8.0 form (patch/full_backup_1680.json).
  U168=("$V/Main_1.6.7.0.bin" "$V/Main_1.6.8.0.bin" "$P/patch/version_1.6.8.0.json")
  python3 -I "$P/tools/version_union.py" "${U168[@]}" "$V/Main_1.6.8.0-a.bin" > "$T/union.txt" || { cat "$T/union.txt"; exit 1; }
  ok "1.6.8.0 = 1.6.7.0 + $(tail -1 "$T/union.txt")"
  refused "${U168[@]}" "$V/Main_1.6.7.0-a.bin"
  refused "$V/Main_1.6.7.0.bin" "$V/Main_1.6.7.0.bin" "$P/patch/version_1.6.8.0.json" "$V/Main_1.6.8.0-a.bin"
  ok "version_union.py: 1.6.8.0 with 1.6.7.0-a in place of 1.6.8.0-a, the base as the release: each refused"
  # 1.6.9.0: one test build, 1.6.9.0-a = 1.6.8.0 with n°63 and n°62 in their 1.6.9.0 forms (n°65); the words it changes
  # from 1.6.8.0 are exactly VOICE_CHECK's (0x9d07be04-0x9d07be3c) and ALIGN's range test (0x9d07ace4-0x9d07acf4).
  U169=("$V/Main_1.6.8.0.bin" "$V/Main_1.6.9.0.bin" "$P/patch/version_1.6.9.0.json")
  python3 -I "$P/tools/version_union.py" "${U169[@]}" "$V/Main_1.6.9.0-a.bin" > "$T/union.txt" || { cat "$T/union.txt"; exit 1; }
  ok "1.6.9.0 = 1.6.8.0 + $(tail -1 "$T/union.txt")"
  refused "${U169[@]}" "$V/Main_1.6.8.0-a.bin"
  refused "$V/Main_1.6.8.0.bin" "$V/Main_1.6.8.0.bin" "$P/patch/version_1.6.9.0.json" "$V/Main_1.6.9.0-a.bin"
  ok "version_union.py: 1.6.9.0 with 1.6.8.0-a in place of 1.6.9.0-a, the base as the release: each refused"
  n65_words() {
    python3 -I -c 'import sys
a, b = (open(f, "rb").read() for f in sys.argv[1:3])
got = [0x9D000000 + i for i in range(0, len(a), 4) if a[i:i + 4] != b[i:i + 4]]
want = list(range(0x9D07ACE4, 0x9D07ACF8, 4)) + list(range(0x9D07BE04, 0x9D07BE40, 4))
sys.exit(0 if got == want else "words " + ", ".join(map(hex, got[:8])))' "$1" "$2"
  }
  n65_words "$V/Main_1.6.8.0.bin" "$V/Main_1.6.9.0-a.bin" || exit 1
  if n65_words "$V/Main_1.6.7.0.bin" "$V/Main_1.6.9.0-a.bin" 2> /dev/null; then echo "  ✘ n°65 words: 1.6.7.0 accepted"; exit 1; fi
  ok "n°65: 1.6.9.0-a differs from 1.6.8.0 by VOICE_CHECK and ALIGN's range test only (20 words); 1.6.7.0 as the base refused"
fi

echo "2b. the 2.x line (base 1.6.9.0: every recipe of it, then only its new recipes' words and the version digits)"
LINE_BASE=1.6.9.0
LINE_DIFF=("$P/tools/line_diff.py" "$T/Main_1.5.0.2.bin" "$P/versions/$LINE_BASE.json" "$V/Main_$LINE_BASE.bin")
# Red unless the refusal of line_diff.py names what it was planted for ($1 = the words expected, then its arguments).
line_refused() {
  local want=$1
  shift
  if python3 -I "$P/tools/line_diff.py" "$@" > "$T/line_cp.txt" 2>&1; then
    echo "  ✘ line_diff.py accepted: $want"; exit 1
  fi
  if grep -q Traceback "$T/line_cp.txt" || ! grep -q "$want" "$T/line_cp.txt"; then
    cat "$T/line_cp.txt"; echo "  ✘ line_diff.py: not refused for \"$want\""; exit 1
  fi
}
while IFS=$'\t' read -r v m; do
  [ -n "$v" ] || continue
  python3 -I "${LINE_DIFF[@]}" "$P/$m" "$V/Main_$v.bin" > "$T/line_new_$v.txt" || { cat "$T/line_new_$v.txt"; exit 1; }
  ok "$(head -1 "$T/line_new_$v.txt") ($(tail -1 "$T/line_new_$v.txt"))"
  [ "$TOOLS" = 1 ] || continue
  # Counter-proofs of the base rule, each refused for its own reason: 1.6.8.0 given as the base image, one word of
  # erased flash flipped in the version's image, the version without one recipe of 1.6.9.0 (roll_scan.json), a
  # malformed version number (no traceback); and the same manifest as a test build in versions/archive/ accepted (the
  # repository found from there).
  python3 -I -c 'import sys
b = bytearray(open(sys.argv[1], "rb").read()); b[0x7E000] ^= 1; open(sys.argv[2], "wb").write(b)' "$V/Main_$v.bin" "$T/line_altered.bin"
  mkdir -p "$T/line_cp/versions/archive"
  [ -e "$T/line_cp/patch" ] || ln -s "$P/patch" "$T/line_cp/patch"
  python3 -I - "$P/$m" "$T/line_cp" <<'EOF'
import json, sys
m = json.load(open(sys.argv[1]))
json.dump(m, open(f'{sys.argv[2]}/versions/archive/{m["version"]}.json', 'w'))
json.dump(dict(m, patches=[p for p in m['patches'] if p != 'patch/roll_scan.json']),
          open(f'{sys.argv[2]}/versions/dropped.json', 'w'))
json.dump(dict(m, version='2.0.x.0'), open(f'{sys.argv[2]}/versions/malformed.json', 'w'))
EOF
  line_refused "is not the image of" "$T/Main_1.5.0.2.bin" "$P/versions/$LINE_BASE.json" "$V/Main_1.6.8.0.bin" \
    "$P/$m" "$V/Main_$v.bin"
  line_refused "outside its new recipes" "${LINE_DIFF[@]:1}" "$P/$m" "$T/line_altered.bin"
  line_refused "drops 1 recipe(s) of its base $LINE_BASE: patch/roll_scan.json" "${LINE_DIFF[@]:1}" \
    "$T/line_cp/versions/dropped.json" "$V/Main_$v.bin"
  line_refused "is not four numbers" "${LINE_DIFF[@]:1}" "$T/line_cp/versions/malformed.json" "$V/Main_$v.bin"
  python3 -I "${LINE_DIFF[@]}" "$T/line_cp/versions/archive/$v.json" "$V/Main_$v.bin" > "$T/line_cp.txt" 2>&1 \
    || { cat "$T/line_cp.txt"; echo "  ✘ line_diff.py: $v refused as a test build in versions/archive/"; exit 1; }
  ok "line_diff.py: $v against 1.6.8.0's image, with one word outside its recipes, without roll_scan.json, with a malformed number: each refused for its reason; as a test build in versions/archive/: accepted"
done < "$T/line2.tsv"
simulations line2

echo "2c. additions admitted to the frozen line (each with its own row of versions/frozen.tsv: refs/adr/004-1691-correction.md, refs/adr/005-1700-indexed-sysex.md, refs/adr/007-171-files-on-the-machine.md, refs/adr/008-172-test-build.md, refs/adr/009-173-test-build.md)"
# The fix recipes each one declares: its image differs from its base by their words and the version digits only.
correction_fixes() {
  case "$1" in
    1.6.9.1) echo "patch/pad_settings_knob_order.json" ;;
    1.7.0.0-a | 1.7.0.0) echo "patch/indexed_sound_store.json patch/indexed_sysex.json" ;;
    1.7.1.0-a | 1.7.1.0) echo "patch/beat_project_file_request.json patch/beat_project_folder_list.json patch/beat_request_status.json patch/folder_counts.json patch/sound_file_request.json patch/sound_folder_list.json patch/sysex_path_clamp.json" ;;
    1.7.2.0-a | 1.7.2.0) echo "patch/file_delete_request.json patch/file_request_no_backslash.json patch/pad_channel_in.json patch/receiving_screen_passthrough.json" ;;
    1.7.3.0-a | 1.7.3.0) echo "patch/pad_channel_panel.json" ;;
    *) return 1 ;;
  esac
}
# Its base: 1.6.9.1 = 1.6.9.0 + n°69 (ADR 004); 1.7.0.0-a and 1.7.0.0 = 1.6.9.1 + n°74 / n°75 (ADR 005), the release
# with its own version digits; 1.7.1.0-a = 1.7.0.0 + n°76-n°82 (ADR 007), 1.7.0.0's digits kept, and the release
# 1.7.1.0 = the same with its own digits; 1.7.2.0-a = 1.7.1.0 + n°83-n°86 (ADR 008), 1.7.1.0's digits kept, and the
# release 1.7.2.0 = the same with its own digits; 1.7.3.0-a = 1.7.2.0 + n°87 (ADR 009), 1.7.2.0's digits kept, and the
# release 1.7.3.0 = the same with its own digits.
correction_base() {
  case "$1" in
    1.6.9.1) echo 1.6.9.0 ;;
    1.7.0.0-a | 1.7.0.0) echo 1.6.9.1 ;;
    1.7.1.0-a | 1.7.1.0) echo 1.7.0.0 ;;
    1.7.2.0-a | 1.7.2.0) echo 1.7.1.0 ;;
    1.7.3.0-a | 1.7.3.0) echo 1.7.2.0 ;;
    *) return 1 ;;
  esac
}
python3 -I "$P/tools/line_diff.py" --corrections "$P" > "$T/line1fix.tsv" || { cat "$T/line1fix.tsv"; exit 1; }
# Red unless the refusal of line_diff.py --correction names what it was planted for ($1 = the words expected).
correction_refused() {
  local want=$1
  shift
  if python3 -I "$P/tools/line_diff.py" --correction "$@" > "$T/line1_cp.txt" 2>&1; then
    echo "  ✘ line_diff.py --correction accepted: $want"; exit 1
  fi
  if grep -q Traceback "$T/line1_cp.txt" || ! grep -q "$want" "$T/line1_cp.txt"; then
    cat "$T/line1_cp.txt"; echo "  ✘ line_diff.py --correction: not refused for \"$want\""; exit 1
  fi
}
while IFS=$'\t' read -r v m; do
  [ -n "$v" ] || continue
  fixes=$(correction_fixes "$v") || { echo "  ✘ $v: no fix recipe declared for it (correction_fixes in tools/verify.sh)"; exit 1; }
  base=$(correction_base "$v") || { echo "  ✘ $v: no base declared for it (correction_base in tools/verify.sh)"; exit 1; }
  LINE1_DIFF=("$P/tools/line_diff.py" --correction "$T/Main_1.5.0.2.bin" "$P/versions/$base.json" "$V/Main_$base.bin")
  # shellcheck disable=SC2086 # one word per fix recipe
  python3 -I "${LINE1_DIFF[@]}" "$P/$m" "$V/Main_$v.bin" $fixes > "$T/line1fix_$v.txt" || { cat "$T/line1fix_$v.txt"; exit 1; }
  ok "$(head -1 "$T/line1fix_$v.txt") ($(tail -1 "$T/line1fix_$v.txt"))"
  [ "$TOOLS" = 1 ] || continue
  # Counter-proofs, each refused for its own reason: 1.6.8.0 given as the base image, one word of erased flash flipped
  # in the version's image, its base's image as the version (the fix's words unchanged), a recipe of 1.6.9.0 the version
  # does not list declared as the fix, the 2.0.0.0 manifest as a correction (another line).
  python3 -I -c 'import sys
b = bytearray(open(sys.argv[1], "rb").read()); b[0x7E000] ^= 1; open(sys.argv[2], "wb").write(b)' "$V/Main_$v.bin" "$T/line1_altered.bin"
  # shellcheck disable=SC2086
  {
    correction_refused "is not the image of" "$T/Main_1.5.0.2.bin" "$P/versions/$base.json" "$V/Main_1.6.8.0.bin" \
      "$P/$m" "$V/Main_$v.bin" $fixes
    correction_refused "outside its fix recipes" "${LINE1_DIFF[@]:2}" "$P/$m" "$T/line1_altered.bin" $fixes
    correction_refused "equal to $base's" "${LINE1_DIFF[@]:2}" "$P/$m" "$V/Main_$base.bin" $fixes
    correction_refused "fix recipes patch/pad_settings.json" "${LINE1_DIFF[@]:2}" "$P/$m" "$V/Main_$v.bin" \
      patch/pad_settings.json
    correction_refused "is not a later version of its base" "${LINE1_DIFF[@]:2}" "$P/versions/2.0.0.0.json" \
      "$V/Main_2.0.0.0.bin" $fixes
  }
  ok "line_diff.py --correction: $v against 1.6.8.0's image, with one word outside its fix, $base's image as $v, a recipe it does not list as the fix, 2.0.0.0 as a correction: each refused for its reason"
done < "$T/line1fix.tsv"
simulations line1fix

echo "3. counter-proofs of build_version.py"
if [ "$TOOLS" = 0 ]; then
  skipped "build_version.py counter-proofs"
else
mkdir -p "$T/ce/versions"
python3 -I - "$P" "$T/ce" <<'EOF'
import json, sys
p, ce = sys.argv[1], sys.argv[2]
base = json.load(open(f'{p}/patch/beat_frame.json'))
flasher = dict(base, edits=[{'at': '0x9d07f000', 'word': '01020304', 'why': 'counter-proof'}])
json.dump(flasher, open(f'{ce}/flasher.json', 'w'))
json.dump(base, open(f'{ce}/double_a.json', 'w')); json.dump(base, open(f'{ce}/double_b.json', 'w'))
for name, patches in (('flasher', ['flasher.json']), ('overlap', ['double_a.json', 'double_b.json'])):
    json.dump({'version': '0.0.0.0', 'name': name, 'description': '', 'patches': patches}, open(f'{ce}/versions/{name}.json', 'w'))
EOF
for case_name in flasher overlap; do
  if python3 -I "$P/tools/build_version.py" "$T/ce/versions/$case_name.json" "$T/Main_1.5.0.2.bin" "$T/ce/x" > /dev/null 2>&1; then
    echo "  ✘ $case_name: wrongly accepted"; exit 1
  fi
  ok "$case_name refused"
done

# Counter-proof of the recorded hashes: a manifest with one hash altered, or missing, must be refused, and the message
# must name the manifest and the field. The patches are reached through a link so that the copy builds for real.
mkdir -p "$T/ce_hash/versions"
ln -s "$P/patch" "$T/ce_hash/patch"
for case_name in sha256_image sha256_image_written sha256_syx missing missing_written; do
  python3 -I - "$P/versions/1.5.1.0.json" "$T/ce_hash/versions/1.5.1.0.json" "$case_name" <<'EOF'
import json, sys
m = json.load(open(sys.argv[1]))
if sys.argv[3] == 'missing':
    del m['sha256_syx']
elif sys.argv[3] == 'missing_written':
    del m['sha256_image_written']
else:
    m[sys.argv[3]] = ('0' if m[sys.argv[3]][0] != '0' else '1') + m[sys.argv[3]][1:]
json.dump(m, open(sys.argv[2], 'w'))
EOF
  if python3 -I "$P/tools/build_version.py" "$T/ce_hash/versions/1.5.1.0.json" "$T/Main_1.5.0.2.bin" "$T/ce_hash/x" \
    > /dev/null 2> "$T/ce_hash/err.txt"; then
    echo "  ✘ altered hash ($case_name) accepted"; exit 1
  fi
  field=$case_name; [ "$case_name" = missing ] && field=sha256_syx; [ "$case_name" = missing_written ] && field=sha256_image_written
  grep -q "1.5.1.0.json : $field " "$T/ce_hash/err.txt" || { cat "$T/ce_hash/err.txt"; echo "  ✘ message lacks manifest and field"; exit 1; }
  ok "recorded hash: $case_name case refused, message names the manifest and the field"
done
# The freeze, on the build side: a frozen version whose recipe is altered (one literal word of its version digits) no
# longer builds to its recorded image; the manifest's own hashes are pinned by tools/frozen_line.py (tests/test_frozen_line.py).
mkdir -p "$T/ce_frozen/versions"
cp -R "$P/patch" "$T/ce_frozen/patch"
cp "$P/versions/1.5.1.0.json" "$T/ce_frozen/versions/"
python3 -I - "$T/ce_frozen/patch/version_1.5.1.0.json" <<'EOF'
import json, sys
r = json.load(open(sys.argv[1]))
edit = next(e for e in r['edits'] if e.get('word') == '01000424')
edit['word'] = '02000424'                    # digit 3 shown as 2: 1.5.2.0's digits in 1.5.1.0's manifest
json.dump(r, open(sys.argv[1], 'w'))
EOF
if python3 -I "$P/tools/build_version.py" "$T/ce_frozen/versions/1.5.1.0.json" "$T/Main_1.5.0.2.bin" "$T/ce_frozen/x" \
  > /dev/null 2> "$T/ce_frozen/err.txt"; then
  echo "  ✘ frozen 1.5.1.0 with an altered recipe accepted"; exit 1
fi
grep -q "1.5.1.0.json : sha256_image records" "$T/ce_frozen/err.txt" || { cat "$T/ce_frozen/err.txt"; echo "  ✘ not refused by its hash"; exit 1; }
ok "frozen line: 1.5.1.0 built with one recipe word altered refused by its recorded sha256_image"
fi

echo "3b. recipes and publishable content (no DSI byte)"
# Every patch is a canonical recipe (tools/classify_patches.py: each word classified, a DSI-derived word stored as an
# operation on the image, never as bytes), and nothing that would be published holds DSI firmware content.
python3 -I "$P/tools/classify_patches.py" "$T/Main_1.5.0.2.bin" --check "$P"/patch/*.json > "$T/classes.txt" \
  || { tail -3 "$T/classes.txt"; echo "  ✘ patches are not canonical recipes"; exit 1; }
ok "$(ls "$P"/patch/*.json | wc -l | tr -d ' ') canonical recipes (classify_patches.py --check)"
python3 -I "$P/tools/dsi_content_guard.py" "$SYX" --quiet > "$T/guard.txt" || { cat "$T/guard.txt"; exit 1; }
ok "$(tail -1 "$T/guard.txt")"
if [ "$TOOLS" = 0 ]; then
  skipped "guard counter-proofs"
else
  python3 -I "$P/tools/dsi_content_guard_counter_proofs.py" "$SYX" "$T/guard_cp" > "$T/guard_cp.txt" \
    || { cat "$T/guard_cp.txt"; exit 1; }
  ok "guard counter-proofs: a planted DSI fragment refused in 6 forms and a Voice pair in 2 (broken copies accepted), a .syx refused, the patches in the former format and their Rust table refused"
fi

echo "3c. Voice recipes and builds (dsPIC33F)"
# tools/sim_voice_tempester.py --counter-proofs: 11 checks on DSI's image + 22 planted defects (1.5.1.0: the reset past the
# end of the flash); a version with patch/voice/dump_wrap.json (1.5.1.1 on) is run with --wrap: 11 + 23 (the wrap
# removed, the wrap one instruction early). A version with patch/voice/version_reply_1512.json (1.5.1.2) is run with
# --reply 0x17 (its counter-proof: the image answering 0x16).
VOICE_TEMPESTER_COUNTER_PROOFS=33
VOICE_TEMPESTER_COUNTER_PROOFS_WRAP=34
# The Voice recipe rules (reset goto, update entry, nothing at or above PC 0xA400) and the Voice build path (.syx id 72):
# a test recipe written and built, each forbidden write refused (tools/voice_recipe_counter_proofs.py); then the Voice
# recipes and versions of the repository, if any (patch/voice/, versions/voice/: out of the app's tables). The
# counter-proof tool names DSI routine addresses: private like the simulations (SIMULATIONS above).
# The static rules do not protect the update path (the SPI1 ISR, its vector, the SPI1 set-up): every Voice version of
# the open line must also pass the simulated update (sim_voice_os.py --only update: 0xF6A5, 0xF700, pages 0-40 written
# to the image sent, nothing at or above PC 0xA400, reset), private like the simulators; the frozen ones passed it and
# keep their hashes (--archive runs it again).
if [ "$TOOLS" = 0 ]; then
  skipped "Voice recipe counter-proofs and the hand encoder's self-test"
elif [ "$SIMULATIONS" = required ]; then
  "$SIM_PY" -I "$P/tools/voice_recipe_counter_proofs.py" "$T/Voice_1.5.bin" "$T/Main_1.5.0.2.bin" "$T/voice_recipes" \
    > "$T/vr.txt" || { cat "$T/vr.txt"; exit 1; }
  ok "Voice recipe: written, built (id 72 round trip, hashes, simulated update); writes at PC 0-2, in the update entry, at or above 0xA400 and $(grep -c '  ok  refused\|  ok  built-image\|  ok  update path' "$T/vr.txt") wrong cases refused"
else
  echo "  - Voice recipe counter-proofs and simulated updates: not in this tree (kept private, see docs/testing.md)"
fi
if ls "$P"/patch/voice/*.s > /dev/null 2>&1; then
  # The Voice recipes come from their sources through the hand encoder (no xc16-as): the encoder gives DSI's own
  # words on every DSI instruction it encodes and refuses a word that does not read back; each recipe equals its
  # source rebuilt; the release table of release_curve.s is the generator's (0-100 = DSI, 101-127 to 60 s, ≤ 1 %).
  if [ "$TOOLS" = 1 ]; then
    python3 -I "$P/tools/pic24_asm.py" --self-test "$T/Voice_1.5.bin" > "$T/va.txt" || { cat "$T/va.txt"; exit 1; }
    cat "$T/va.txt"
  fi
  python3 -I "$P/tools/voice_recipe_build.py" "$T/Voice_1.5.bin" "$T/voice_sources" --check > "$T/vs.txt" \
    || { cat "$T/vs.txt"; exit 1; }
  cat "$T/vs.txt"
  python3 -I "$P/tools/voice_release_table.py" "$T/Voice_1.5.bin" --check > "$T/vt.txt" || { cat "$T/vt.txt"; exit 1; }
  cat "$T/vt.txt"
fi
for r in "$P"/patch/voice/*.json; do
  [ -e "$r" ] || continue
  python3 -I "$P/tools/classify_patches.py" "$T/Voice_1.5.bin" --voice --check "$r" > "$T/vc.txt" \
    || { cat "$T/vc.txt"; echo "  ✘ $(basename "$r") is not a canonical Voice recipe"; exit 1; }
  ok "$(basename "$r"): canonical Voice recipe"
done
VOICE_MANIFESTS=()
for v in "$P"/versions/voice/*.json; do [ -e "$v" ] && VOICE_MANIFESTS+=("$v"); done
[ ${#VOICE_MANIFESTS[@]} -eq 0 ] || build_versions "$T/Voice_1.5.bin" "$T/versions_voice" "${VOICE_MANIFESTS[@]}"
for v in ${VOICE_MANIFESTS[@]+"${VOICE_MANIFESTS[@]}"}; do
  version=$(version_of_manifest "$v")
  [ "$SIMULATIONS" = required ] || continue
  # A frozen Voice version (1.x) passed every proof below when it was made and keeps its hashes (step 2's freeze):
  # only --archive proves it again.
  [ "${version%%.*}" != 1 ] || [ "$ARCHIVE" = 1 ] || continue
  built="$T/versions_voice/Voice_$version.bin"
  "$SIM_PY" -I "$P/tools/sim_voice_os.py" "$built" --only update > "$T/vu.txt" \
    || { cat "$T/vu.txt"; echo "  ✘ $(basename "$v"): the simulated update fails"; exit 1; }
  ok "$(basename "$v"): simulated update through the built image's own boot path"
  # The fixes of the Tempester Voice OS on the simulator (tools/sim_voice_tempester.py), each with DSI's image and
  # planted defects as counter-proofs; the real calibration pages of the author's backup when present (local only).
  VT=("$built" "$T/Voice_1.5.bin")
  WRAP=() expected=$VOICE_TEMPESTER_COUNTER_PROOFS
  if grep -q '"patch/voice/dump_wrap.json"' "$v"; then WRAP=(--wrap) expected=$VOICE_TEMPESTER_COUNTER_PROOFS_WRAP; fi
  if grep -q '"patch/voice/version_reply_1512.json"' "$v"; then WRAP+=(--reply 0x17); fi
  VT+=(${WRAP[@]+"${WRAP[@]}"})
  if [ -d "$P/work/backup-2026-11-13/decoded" ]; then
    VT+=(--backup "$P/work/backup-2026-11-13/decoded")
  else
    echo "  - the six real calibration pages: skipped, work/backup-2026-11-13/decoded is not in this copy (private, local)"
  fi
  [ "$ARCHIVE" = 1 ] && VT+=(--long)
  "$SIM_PY" -I "$P/tools/sim_voice_tempester.py" "${VT[@]}" > "$T/vte.txt" \
    || { cat "$T/vte.txt"; echo "  ✘ $(basename "$v"): a Tempester Voice proof fails"; exit 1; }
  sed 's/: .*//' "$T/vte.txt" | tr -d '\n' | sed 's/  ✔ / /g; s/^/  ✔ Tempester Voice proofs:/'; echo
  "$SIM_PY" -I "$P/tools/sim_voice_tempester.py" "$built" "$T/Voice_1.5.bin" ${WRAP[@]+"${WRAP[@]}"} --counter-proofs > "$T/vtc.txt" \
    || { cat "$T/vtc.txt"; echo "  ✘ $(basename "$v"): a counter-proof passed"; exit 1; }
  # The number of counter-proofs is fixed: one dropped silently from the tool turns the step red.
  n=$(grep -c '✔' "$T/vtc.txt")
  [ "$n" -eq "$expected" ] || { cat "$T/vtc.txt"; echo "  ✘ $n counter-proofs, $expected expected"; exit 1; }
  ok "$(basename "$v"): $n counter-proofs refused by their own check (DSI's image, planted defects)"
done
# Tempester Voice 1.5.1.2 = 1.5.1.1 with the version word alone (n°66): the two built images differ at PC 0x669C only
# (the 0xFE00 reply; boot page and calibration are build_version.py's rule above). Counter-proof: 1.5.1.0 against
# 1.5.1.2 (the dump wrap besides the word) refused.
if [ "$ARCHIVE" = 1 ] && [ -f "$T/versions_voice/Voice_1.5.1.2.bin" ]; then
  voice_diff() {
    python3 -I -c 'import sys
a, b = (open(f, "rb").read() for f in sys.argv[1:3])
pcs = sorted({i // 3 * 2 for i in range(len(a)) if a[i] != b[i]})
sys.exit(0 if len(a) == len(b) and pcs == [0x669C] else "PCs " + ", ".join(map(hex, pcs[:6])))' "$1" "$2"
  }
  voice_diff "$T/versions_voice/Voice_1.5.1.1.bin" "$T/versions_voice/Voice_1.5.1.2.bin" || exit 1
  if voice_diff "$T/versions_voice/Voice_1.5.1.0.bin" "$T/versions_voice/Voice_1.5.1.2.bin" 2> /dev/null; then
    echo "  ✘ Voice diff: 1.5.1.0 against 1.5.1.2 accepted"; exit 1
  fi
  ok "Voice 1.5.1.2 = 1.5.1.1 but PC 0x669C (the 0xFE00 reply 0x17); 1.5.1.0 against it refused (counter-proof)"
fi

echo "4. tools"
for f in "$P"/tools/*.py; do python3 -I -m py_compile "$f"; done
rm -rf "$P/tools/__pycache__"
ok "Python"
if [ "$TOOLS" = 1 ]; then
  python3 -I "$P/tools/verify_scope.py" "$P" --self-test || exit 1
  ok "verify_scope.py: the files the app step reads found, a change reaching them refused, the UI scope only for page files and documentation, the tool proofs only for tools, tests, recipes and manifests"
  swiftc -O -o "$T/tempest_midi" "$P/tools/tempest_midi.swift" 2> "$T/swift.log" || { cat "$T/swift.log"; exit 1; }
  ok "tempest_midi.swift"
  TESTS=("$P"/tests/test_*.py)
else
  skipped "verify_scope.py self-test, tempest_midi.swift, the tool tests"
  # The tests that read the app's page follow the page, not the tools.
  TESTS=()
  for t in $(python3 -I "$P/tools/verify_scope.py" "$P" --ui-tests); do TESTS+=("$P/$t"); done
fi
for t in ${TESTS[@]+"${TESTS[@]}"}; do
  python3 -I "$t" > "$T/test.log" 2>&1 || { cat "$T/test.log"; echo "  ✘ $(basename "$t")"; exit 1; }
  ok "$(basename "$t")"
done
if [ "$TOOLS" = 1 ]; then simulations tools; fi

APP_START=$SECONDS
if [ "$SCOPE" = docs ]; then
  echo "5. Tempester app (Rust): skipped, nothing since $3 reaches it (tools/verify_scope.py)"
else
  echo "5. Tempester app (Rust)"
  [ "$ARCHIVE" = 1 ] && simulations exports
  [ "$LONG" = 1 ] && export TEMPESTER_LONG=1
  "$P/tools/test_app.sh" "$SYX"
fi
echo "  - time: $SECONDS s in all, of which $((SECONDS - APP_START)) s for the app step and what follows"

if [ "$ARCHIVE" = 1 ]; then
  simulations archive
fi
if [ "$SIMULATIONS" = required ] && [ "$VERIFY_CACHE" != off ]; then verify_cache_summary; fi
# The exact last line on success: the workflow and the published docs (public-src/) check it word for word. A run that
# skipped the app step or the tool proofs must not print it.
if [ "$SCOPE" = docs ] && [ "$TOOLS" = 0 ]; then
  echo "green, app step and tool proofs skipped (docs scope, no tool change since $3): run the full verifier on the merged tree"
elif [ "$SCOPE" = docs ]; then
  echo "green, app step skipped (docs scope since $3): run the full verifier on the merged tree"
elif [ "$TOOLS" = 0 ]; then
  echo "green, tool proofs skipped (no tool change since $3): run the full verifier on the merged tree"
else
  echo "all green"
fi

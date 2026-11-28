#!/usr/bin/env python3
"""The frozen 1.x line (refs/adr/003-os-2-line.md): every Main and Voice version numbered 1.x keeps the hashes it was
proved and installed with.

usage: frozen_line.py <repository> --check     every 1.x manifest equals its row of versions/frozen.tsv
       frozen_line.py <repository> --write     writes versions/frozen.tsv from the manifests, only when it does not
                                               exist (once, when the line was frozen); refused afterwards

versions/frozen.tsv lists, per frozen manifest (versions/*.json, versions/archive/*.json, versions/voice/*.json whose
version starts with `1.`): the OS, the version, the manifest path and its three recorded SHA-256 (sha256_image,
sha256_image_written, sha256_syx). tools/build_version.py compares a fresh build with the manifest's hashes;
this check pins the manifest's hashes themselves, so a frozen version cannot be rebuilt differently and re-recorded
(`build_version.py --record`) without editing this file too. Refused, naming the manifest and the field:
  - a 1.x manifest whose hash differs from its row, or which has no row (the line is frozen: a new version is 2.x);
  - a row whose manifest is missing;
  - a row that names another OS or version than its manifest.
The old line's simulations and counter-proofs run only with tools/verify.sh --archive; by default each frozen version
is only rebuilt and compared with these hashes (verify.sh step 2)."""
import json
import sys
from pathlib import Path

FROZEN_MAJOR = '1'
HASH_KEYS = ('sha256_image', 'sha256_image_written', 'sha256_syx')
COLUMNS = ('os', 'version', 'manifest') + HASH_KEYS
FOLDERS = ('versions', 'versions/archive', 'versions/voice')
TABLE = 'versions/frozen.tsv'
HEADER = ('# The frozen 1.x line (refs/adr/003-os-2-line.md): the recorded hashes of every Main and Voice version 1.x.\n'
          '# Checked by tools/frozen_line.py --check (verify.sh step 2). Never rewritten to make a check pass.\n')


def is_frozen(version: str) -> bool:
    return version.split('.')[0] == FROZEN_MAJOR


def manifests(root: Path) -> dict[str, dict]:
    """The frozen-line manifests on disk, by repository-relative path."""
    found = {}
    for folder in FOLDERS:
        for path in sorted((root / folder).glob('*.json')):
            spec = json.loads(path.read_text())
            if is_frozen(str(spec.get('version', ''))):
                found[path.relative_to(root).as_posix()] = spec
    return found


def row_of(path: str, spec: dict) -> dict[str, str]:
    return {'os': spec.get('os', 'main'), 'version': spec['version'], 'manifest': path,
            **{key: spec.get(key, '') for key in HASH_KEYS}}


def read_table(root: Path) -> dict[str, dict[str, str]]:
    rows = {}
    for number, line in enumerate((root / TABLE).read_text().splitlines(), 1):
        if not line or line.startswith('#') or line.startswith('os\t'):
            continue
        fields = line.split('\t')
        if len(fields) != len(COLUMNS):
            sys.exit(f'refused: {TABLE} line {number}: {len(fields)} columns, {len(COLUMNS)} expected')
        row = dict(zip(COLUMNS, fields))
        rows[row['manifest']] = row
    return rows


def check(root: Path) -> list[str]:
    """The refusals, one per manifest and field; empty when the line is intact."""
    if not (root / TABLE).is_file():
        return [f'{TABLE} is missing: the frozen line has no reference']
    table, found = read_table(root), manifests(root)
    errors = []
    for path, spec in found.items():
        row = table.get(path)
        if row is None:
            errors.append(f'{path}: version {spec["version"]} is not in {TABLE}: the 1.x line is frozen, '
                          f'a new version opens on the 2.x line')
            continue
        for key, value in row_of(path, spec).items():
            if row[key] != value:
                errors.append(f'{path} : {key} is {value or "missing"} but {TABLE} records {row[key]} '
                              f'(a frozen version is never rebuilt differently)')
    errors += [f'{path}: in {TABLE} but the manifest is missing' for path in table if path not in found]
    return errors


def write(root: Path) -> int:
    if (root / TABLE).exists():
        sys.exit(f'refused: {TABLE} exists: the frozen line is written once, never again to make a check pass '
                 f'(changing a frozen version is a deliberate edit of the table, refs/adr/003-os-2-line.md)')
    rows =[row_of(path, spec) for path, spec in manifests(root).items()]
    body = ''.join('\t'.join(row[c] for c in COLUMNS) + '\n' for row in rows)
    (root / TABLE).write_text(HEADER + '\t'.join(COLUMNS) + '\n' + body)
    print(f'{TABLE}: {len(rows)} frozen versions written')
    return 0


def main() -> int:
    if len(sys.argv) != 3 or sys.argv[2] not in ('--check', '--write'):
        sys.exit(__doc__)
    root = Path(sys.argv[1]).resolve()
    if sys.argv[2] == '--write':
        return write(root)
    errors = check(root)
    for error in errors:
        print(f'refused: {error}')
    if errors:
        return 1
    found = manifests(root)
    voice = sum(1 for spec in found.values() if spec.get('os') == 'voice')
    print(f'frozen 1.x line: {len(found) - voice} Main and {voice} Voice versions, hashes = {TABLE}')
    return 0


if __name__ == '__main__':
    sys.exit(main())

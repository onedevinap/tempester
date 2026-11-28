#!/usr/bin/env python3
"""The base rule of the 2.x line (refs/adr/003-os-2-line.md): a 2.x version is its base, the frozen 1.6.9.0, plus its
own new recipes, and differs from it only by their words and by the version digits.

usage: line_diff.py <stock Main_1.5.0.2.bin> <base manifest> <base.bin> <version manifest> <version.bin>
       line_diff.py --new-recipes <base manifest> <version manifest>
       line_diff.py --list <repository>
       line_diff.py --corrections <repository>
       line_diff.py --correction <stock Main_1.5.0.2.bin> <base manifest> <base.bin> <version manifest> <version.bin>
                    <fix recipe>...

The word diff (first form). Refused, naming the manifest:
  - a malformed version number, or a version that is not of a later line than its base;
  - <base.bin> whose SHA-256 is not the base manifest's sha256_image (the frozen image, built by build_version.py);
  - a recipe of the base missing from the version (its version digits recipe, patch/version_*.json, apart): the app
    gives an unlisted 2.x every feature of 1.6.9.0 (tempest-proto versions::line_base), so a 2.x keeps every recipe of
    its base and a reworked feature comes as a new recipe on top;
  - a word of <version.bin> that differs from <base.bin> outside the words of the new recipes (the version's recipes
    that the base does not list, read from the recipes applied to the stock image, tools/recipe.py) and the version
    digits (tools/patch_version.py DIGITS, the System and Debug screen words n°39 also reads).
On success it prints one summary line, then `new recipes: <path> ...` (sorted), the list verify.sh compares with the
recipes the version's own simulations declare they prove (sims_line2 in tools/verify_simulations.sh).
--new-recipes prints that list only, from the two manifests.
--list checks every Main manifest (versions/*.json, versions/archive/*.json) and prints `<version>\\t<path>` for each
one of the 2.x line, from its `version` field. Refused: a version that is not four numbers (a test build may add
`-<letters>`), a major number other than 1 or 2, a file not named after its version (every kind, `dev` included), two
manifests with one version number (verify.sh builds them side by side into Main_<version>.bin).
The images are the ones tools/build_version.py built and checked against their recorded hashes (verify.sh step 2), so
nothing of the 1.x line is proved again.
The corrections of the frozen line (refs/adr/004-1691-correction.md, amends ADR 003): a 1.x version later than
1.6.9.0, admitted by its own row of versions/frozen.tsv, is 1.6.9.0 with a fix. --corrections prints
`<version>\\t<path>` for each Main manifest of line 1 later than 1.6.9.0 (verify.sh step 2c proves each one).
--correction is their word diff: the version is of the base's line and later than it, <base.bin> is the base's image,
the fix recipes are in the version and not in the base, and the words that differ from <base.bin> are exactly the
words the fix recipes write (each of them changed) plus version digits (patch_version.py DIGITS); anything else, a fix
recipe word left as the base's or a fix recipe the base already has, is refused."""
import hashlib
import importlib.util
import json
import re
import sys
from pathlib import Path

BASE = 0x9D000000
TOOLS = Path(__file__).resolve().parent
LINES = {1, 2}
OPEN_LINE = 2
VERSION = re.compile(r'(\d+)\.\d+\.\d+\.\d+(-[a-z]+)?')
DIGITS_RECIPE = re.compile(r'patch/version_[0-9.]+\.json')
MAIN_FOLDERS = ('versions', 'versions/archive')
LAST_FROZEN = (1, 6, 9, 0)  # the last release frozen by ADR 003: a later 1.x is a correction of it (ADR 004)


def load(name: str):
    spec = importlib.util.spec_from_file_location(name, TOOLS / f'{name}.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


recipe = load('recipe')
patch_version = load('patch_version')
build_version = load('build_version')


def major(spec: dict, where: str) -> int:
    match = VERSION.fullmatch(str(spec.get('version', '')))
    if not match:
        sys.exit(f'refused: {where}: version {spec.get("version")!r} is not four numbers separated by dots')
    return int(match.group(1))


def changed_words(before: bytes, after: bytes) -> set[int]:
    return {BASE + i for i in range(0, len(before), 4) if before[i:i + 4] != after[i:i + 4]}


def new_recipes(base: dict, version: dict) -> list[str]:
    return sorted(p for p in version['patches'] if p not in base['patches'])


def dropped_recipes(base: dict, version: dict) -> list[str]:
    """The base's recipes the version does not keep, its version digits recipe apart."""
    return sorted(p for p in base['patches'] if p not in version['patches'] and not DIGITS_RECIPE.fullmatch(p))


def new_recipe_words(root: Path, stock: bytes, new: list[str], version: dict) -> set[int]:
    try:
        _, declares = recipe.apply([(p, recipe.load(root / p)) for p in version['patches']], stock)
    except recipe.RecipeError as e:
        sys.exit(f'refused: {e}')
    return {address for address, owner in declares.items() if owner in new}


def word_diff(stock_path: str, base_path: Path, base_image_path: str, version_path: Path, image_path: str) -> int:
    base, version = (json.loads(p.read_text()) for p in (base_path, version_path))
    if major(version, version_path.name) <= major(base, base_path.name):
        sys.exit(f'refused: {version_path.name}: version {version["version"]} is not of a later line than its base '
                 f'{base["version"]}')
    stock, base_image, image = (Path(a).read_bytes() for a in (stock_path, base_image_path, image_path))
    if hashlib.sha256(base_image).hexdigest() != base.get('sha256_image'):
        sys.exit(f'refused: {base_image_path} is not the image of {base_path.name} (sha256_image)')
    dropped = dropped_recipes(base, version)
    if dropped:
        sys.exit(f'refused: {version_path.name} drops {len(dropped)} recipe(s) of its base {base["version"]}: '
                 f'{", ".join(dropped)} (a 2.x keeps every recipe of 1.6.9.0; a reworked feature is a new recipe)')
    new = new_recipes(base, version)
    allowed = new_recipe_words(build_version.repo_of_manifest(version_path), stock, new, version)
    digits = {a for addresses in patch_version.DIGITS.values() for a in addresses}
    changed = changed_words(base_image, image)
    outside = sorted(changed - allowed - digits)
    if outside:
        sys.exit(f'refused: {version["version"]} differs from {base["version"]} at {len(outside)} word(s) outside its '
                 f'new recipes and the version digits: {", ".join(hex(a) for a in outside[:8])}')
    print(f'{version["version"]} = {base["version"]} + {len(changed)} words, all in its {len(new)} new recipe(s) or the '
          f'version digits')
    print('new recipes: ' + ' '.join(new))
    return 0


def numbers(spec: dict, where: str) -> tuple[int, ...]:
    """The four numbers of a version (a test build's `-<letters>` left out), refused when malformed."""
    major(spec, where)
    return tuple(int(n) for n in str(spec['version']).split('-')[0].split('.'))


def correction_diff(stock_path: str, base_path: Path, base_image_path: str, version_path: Path, image_path: str,
                    fixes: list[str]) -> int:
    base, version = (json.loads(p.read_text()) for p in (base_path, version_path))
    ours, theirs = numbers(version, version_path.name), numbers(base, base_path.name)
    if ours[0] != theirs[0] or ours <= theirs:
        sys.exit(f'refused: {version_path.name}: version {version["version"]} is not a later version of its base '
                 f'{base["version"]}\'s line')
    stock, base_image, image = (Path(a).read_bytes() for a in (stock_path, base_image_path, image_path))
    if hashlib.sha256(base_image).hexdigest() != base.get('sha256_image'):
        sys.exit(f'refused: {base_image_path} is not the image of {base_path.name} (sha256_image)')
    misplaced = [f for f in fixes if f not in version['patches'] or f in base['patches']]
    if not fixes or misplaced:
        sys.exit(f'refused: {version_path.name}: fix recipes {", ".join(misplaced) or "missing"} (each in the version, '
                 f'none in its base)')
    fix_words = new_recipe_words(build_version.repo_of_manifest(version_path), stock, fixes, version)
    digits = {a for addresses in patch_version.DIGITS.values() for a in addresses}
    changed = changed_words(base_image, image)
    outside = sorted(changed - fix_words - digits)
    if outside:
        sys.exit(f'refused: {version["version"]} differs from {base["version"]} at {len(outside)} word(s) outside its '
                 f'fix recipes and the version digits: {", ".join(hex(a) for a in outside[:8])}')
    unchanged = sorted(fix_words - changed)
    if unchanged:
        sys.exit(f'refused: {version["version"]}: {len(unchanged)} word(s) of its fix recipes equal to '
                 f'{base["version"]}\'s: {", ".join(hex(a) for a in unchanged[:8])}')
    print(f'{version["version"]} = {base["version"]} + the {len(fix_words)} words of its fix recipe(s) and '
          f'{len(changed & digits)} version digit words, nothing else')
    print('fix recipes: ' + ' '.join(sorted(fixes)))
    return 0


def list_corrections(root: Path) -> int:
    rows = []
    for folder in MAIN_FOLDERS:
        for path in sorted((root / folder).glob('*.json')):
            where = path.relative_to(root).as_posix()
            spec = json.loads(path.read_text())
            version = numbers(spec, where)
            if version[0] == LAST_FROZEN[0] and version > LAST_FROZEN:
                rows.append(f'{spec["version"]}\t{where}')
    print('\n'.join(rows))
    return 0


def list_open_line(root: Path) -> int:
    seen: dict[str, str] = {}
    rows = []
    for folder in MAIN_FOLDERS:
        for path in sorted((root / folder).glob('*.json')):
            where = path.relative_to(root).as_posix()
            spec = json.loads(path.read_text())
            line = major(spec, where)
            if line not in LINES:
                sys.exit(f'refused: {where}: version {spec["version"]} is of no line (1 frozen, 2 open)')
            if path.stem != spec['version']:
                sys.exit(f'refused: {where}: the file is not named after its version {spec["version"]}')
            if spec['version'] in seen:
                sys.exit(f'refused: {where}: version {spec["version"]} already in {seen[spec["version"]]}')
            seen[spec['version']] = where
            if line == OPEN_LINE:
                rows.append(f'{spec["version"]}\t{where}')
    print('\n'.join(rows))
    return 0


def main() -> int:
    args = sys.argv[1:]
    if len(args) == 2 and args[0] == '--list':
        return list_open_line(Path(args[1]).resolve())
    if len(args) == 3 and args[0] == '--new-recipes':
        base, version = (json.loads(Path(a).read_text()) for a in args[1:])
        print(' '.join(new_recipes(base, version)))
        return 0
    if len(args) == 2 and args[0] == '--corrections':
        return list_corrections(Path(args[1]).resolve())
    if len(args) >= 6 and args[0] == '--correction':
        return correction_diff(args[1], Path(args[2]), args[3], Path(args[4]), args[5], args[6:])
    if len(args) != 5:
        sys.exit(__doc__)
    return word_diff(args[0], Path(args[1]), args[2], Path(args[3]), args[4])


if __name__ == '__main__':
    sys.exit(main())

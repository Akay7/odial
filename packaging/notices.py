#!/usr/bin/env python3
"""Prints the notices and licence texts of everything that is built into the programs.

Run it in the workspace: packaging/notices.py > THIRD-PARTY.txt
Fails if a library comes without a licence text. One that is missing can be added to
missing-licences, with the address that it is from.
"""

import html
import json
import os
import re
import subprocess
import sys
import textwrap
from pathlib import Path

CARGO = os.environ.get("CARGO", "cargo")
# A text for each library that has none, with the name of the library
ADDED = Path(__file__).with_name("missing-licences")
# A text by itself: LICENSE, LICENSE-MIT.txt, MIT-LICENSE.md, COPYING, NOTICE and the like
FILE = re.compile(
    r"(.*[-_.])?(licen[cs]es?|copying|copyright|notice|unlicense|attributions?)([-_.].*)?", re.I
)
CODE = {".rs", ".toml", ".py", ".sh", ".html", ".json", ".yml", ".yaml", ".tmpl", ".hbs", ".xml"}
# Not part of the library
OTHER_FOLDERS = {"tests", "examples", "benches", "scripts"}
# A text in a source file: a comment, or the element that Wayland protocols have for it
COMMENT = re.compile(
    r"(?:^[ \t]*//[^\n]*(?:\n|\Z))+|/\*.*?\*/|<!--.*?-->|<copyright>.*?</copyright>", re.M | re.S
)
MARKS = re.compile(
    r"^[ \t]*(?://[/!]?|/\*+|\*+/|\*(?=\s|$)|<!--|<copyright>|<!\[CDATA\[)"
    r"|\s*(?:\*/|-->|\]\]>|\]\]>\s*</copyright>|</copyright>)[ \t]*$", re.M
)
PERMISSION = re.compile(
    r"Permission\s+is\s+hereby\s+granted|Permission\s+to\s+use,\s+copy|Permission\s+is\s+granted"
    r"|Redistribution\s+and\s+use|TERMS\s+AND\s+CONDITIONS|UNICODE\s+LICENSE"
    r"|provided\s+'as-is'|free\s+and\s+unencumbered|Consortium\s+Licen[cs]e"
)
NAMES = re.compile(r"SPDX-FileCopyrightText:|<copyright>")


def run(*command):
    # Windows would take it for another encoding.
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout


def read(file):
    return file.read_text(encoding="utf-8", errors="replace").strip()


def plain(comment):
    """The text of a comment without its marks and indentation."""
    previous = None
    while comment != previous:
        previous, comment = comment, MARKS.sub("", comment)
    return textwrap.dedent(html.unescape(comment).expandtabs()).strip()


def own_texts(package):
    """The texts for the whole library."""
    folder = Path(package["manifest_path"]).parent
    files = [file for file in folder.iterdir() if is_text(file)]
    if package["license_file"]:
        files.append(folder / package["license_file"])
    if (folder / "LICENSES").is_dir():
        files.extend(file for file in (folder / "LICENSES").iterdir() if file.is_file())
    return [read(file) for file in sorted(set(files))]


def is_text(file):
    return (
        (FILE.fullmatch(file.name) or file.parent.name.upper() == "LICENSES")
        and file.suffix.lower() not in CODE
        and file.is_file()
    )


def texts_of_parts(package):
    """The texts for code from elsewhere, deeper in the folders or at the top of a file."""
    folder = Path(package["manifest_path"]).parent
    for file in sorted(folder.rglob("*")):
        if OTHER_FOLDERS.intersection(file.relative_to(folder).parts[:-1]) or not file.is_file():
            continue
        if is_text(file):
            yield read(file)
        elif file.suffix in {".rs", ".xml"}:
            for comment in COMMENT.findall(read(file)):
                if PERMISSION.search(comment) or NAMES.search(comment):
                    yield plain(comment)


def main():
    host = re.search(r"^host: (.+)$", run("rustc", "-vV"), re.M).group(1)
    metadata = json.loads(
        run(CARGO, "metadata", "--format-version=1", "--locked", "--filter-platform", host)
    )
    packages = {(p["name"], p["version"]): p for p in metadata["packages"]}
    own = {(p["name"], p["version"]) for p in metadata["packages"] if p["id"] in metadata["workspace_members"]}

    # Program by program, as they are built: together, cargo would add features.
    used = set()
    for name, _ in own:
        tree = run(CARGO, "tree", "--locked", "--package", name, "--edges", "normal", "--prefix", "none", "--format", "{p}")
        for line in tree.splitlines():
            if line:
                library, version = line.split()[:2]
                used.add((library, version.removeprefix("v")))
    used -= own

    by_text = {read(Path(__file__).with_name("rust-standard-library.txt")): ["Rust standard library"]}
    missing = []
    not_needed = []
    for key in sorted(used):
        found = own_texts(packages[key])
        if not any(map(PERMISSION.search, found)) and packages[key]["repository"]:
            # Some projects put the text into only one of their crates.
            for other in sorted(used):
                if packages[other]["repository"] == packages[key]["repository"]:
                    theirs = own_texts(packages[other])
                    if any(map(PERMISSION.search, theirs)):
                        found += theirs
                        break
        added = ADDED / f"{key[0]}.txt"
        if added.is_file():
            if any(map(PERMISSION.search, found)):
                not_needed.append(" ".join(key))
            found.append(read(added))
        if not any(map(PERMISSION.search, found)):
            missing.append(" ".join(key))
        for text in filter(None, dict.fromkeys([*found, *texts_of_parts(packages[key])])):
            by_text.setdefault(text, []).append(" ".join(key))
    if missing:
        sys.exit("no licence text found for: " + ", ".join(missing))
    if not_needed:
        sys.exit("not needed any more in missing-licences: " + ", ".join(not_needed))

    print("The programs contain the libraries below. Their notices and licence texts follow.")
    print("Where a library offers a choice of licences, any of them may be used.\n")
    print("Rust standard library (MIT OR Apache-2.0)")
    for key in sorted(used):
        print(f"{' '.join(key)} ({packages[key]['license'] or 'see its text'})")
    for text, names in by_text.items():
        print(f"\n{'=' * 80}\n{', '.join(names)}\n{'-' * 80}\n{text}")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    main()

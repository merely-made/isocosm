"""Index reviewed Ars Magica books and sections by source revision and line range.

Use --source with a local corpus checkout, or omit it to read the pinned GitHub
revision. Only direct reviewed book files participate, excluding duplicate
chapter editions. The index is bibliographic. Executable records are authored
in edition packs and keep their own sources and credits.

Use --packs to generate the reference packs matched to the publisher's release
list. Add --check to compare them without writing.
"""
import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import sys
import tarfile
import unicodedata
from urllib.error import HTTPError
from urllib.parse import quote
from urllib.request import Request, urlopen

REPOSITORY = "OriginalMadman/Ars-Magica-Open-License"
COMMIT = "5384ec89ff2c9c201157b1df346f5d84b9452272"
REVIEWED_TREE = "d2ee34813b015322ebb87c183df9fd799ec2269f"
SPLIT_NAME = "Ars Magica - Definitive Edition - Split Chapters"
SPLIT_TREE = "751c52e927bd9bde3b607ee3dc519f6a5a1cb6ea"
DEFINITIVE = "Ars Magica - Definitive Edition (Core Rules).md"
EDITION_FILE = re.compile(r"Ars Magica ([345]e) - (.+)\.md")
HEADING = re.compile(r" {0,3}(#{1,6})[ \t]+(.+?)\s*$")
ART_CODE = r"(?:(?:Cr|In|Mu|Pe|Re)[ \t]*(?:An|Aq|Au|Co|He|Ig|Im|Me|Te|Vi))"
COMPACT_START = re.compile(rf"^{ART_CODE}(?=[ \t(0-9]|Gen)", re.IGNORECASE)
COMPACT_ARTS = re.compile(
    rf"{ART_CODE}(?:[ \t]*\([A-Za-z, /]+\))?[ \t]*(?:[0-9]+|Gen(?:eral)?)",
    re.IGNORECASE,
)
CORE_ARTS = re.compile(
    r"(?:Creo|Intellego|Muto|Perdo|Rego) "
    r"(?:Animal|Aquam|Auram|Corpus|Herbam|Ignem|Imaginem|Mentem|Terram|Vim) Spells",
    re.IGNORECASE,
)
CORE_LEVEL = re.compile(r"Level (?:[0-9]+|General)|General(?: Level)?", re.IGNORECASE)
RANGE_START = re.compile(r"^R(?:ange)?[ \t]*:", re.IGNORECASE)
PARAMETER_TERM = r"[^\W\d_]+(?:['’-][^\W\d_]+)*(?:[ \t]+[^\W\d_]+(?:['’-][^\W\d_]+)*){0,4}"
RANGE_DURATION_TARGET = re.compile(
    rf"R(?:ange)?[ \t]*:[ \t]*{PARAMETER_TERM}[ \t]*[,;][ \t]*"
    rf"D(?:uration)?[ \t]*:[ \t]*{PARAMETER_TERM}[ \t]*[,;][ \t]*"
    rf"T(?:arget)?[ \t]*:[ \t]*{PARAMETER_TERM}(?:[ \t]*[,;][ \t]*Ritual)?",
    re.IGNORECASE,
)
RELEASE_LIST = "https://www.atlas-games.com/arsmagica/openars"
LICENSE = "https://creativecommons.org/licenses/by-sa/4.0/"
CREDIT = (
    f"Based on the material for Ars Magica, ©1993–2024, licensed by Trident, Inc. d/b/a Atlas Games®, "
    f"under Creative Commons Attribution-ShareAlike 4.0 International ({LICENSE}). "
    f"Open License Markdown edition by OriginalMadman and contributors "
    f"(https://github.com/{REPOSITORY}). Section headings and technical fields are transcribed with source links. "
    "Ars Magica Open License Logo ©2024 Trident, Inc. The Ars Magica Open License Logo, "
    "Ars Magica, and Mythic Europe are trademarks of Trident, Inc., and are used with permission. "
    "Order of Hermes, Tremere, Doissetep, and Grimgroth are trademarks of Paradox Interactive AB "
    "and are used with permission."
)

# Exact reviewed titles matched to the publisher's fifth-edition release list.
# The publisher lists additional products for which this revision has no reviewed text.
RELEASED_REFERENCES = frozenset(f"5e-{key}" for key in """
    against-the-dark-the-transylvanian-tribunal
    ancient-magic
    antagonists
    apprentices
    art-academe
    between-sand-sea-mythic-africa
    broken-covenant-of-calebais
    city-guild
    core-rules
    covenants
    definitive-core
    dies-irae-a-book-of-wrathful-days
    faith-flame-the-provencal-tribunal
    forgotten-magic-of-hermes
    grogs
    guardians-of-the-forests-the-rhine-tribunal
    hedge-magic-revised
    hermetic-projects
    hooks
    houses-of-hermes-mystery-cults
    houses-of-hermes-societates
    houses-of-hermes-true-lineages
    lands-of-the-nile-egypt-ethiopia-nubia
    legends-of-hermes
    lords-of-men
    magi-of-hermes
    mythic-locations
    realms-of-power-faerie
    realms-of-power-magic
    realms-of-power-the-divine-revised
    realms-of-power-the-infernal
    rival-magic
    tales-of-mythic-europe
    tales-of-power
    the-church
    the-contested-isle-the-hibernian-tribunal
    the-cradle-the-crescent
    the-lion-and-the-lily-the-normandy-tribunal
    the-mysteries-revised
    the-sundered-eagle-the-theban-tribunal
    thrice-told-tales
    through-the-aegis-developed-covenants
    transforming-mythic-europe
""".split())

# Atlas lists six fourth-edition sourcebooks, three third-edition sourcebooks,
# and Nigrasaxa on the release page. Its 2026-11-13 notice confirms the two
# fourth-edition web supplements. Index their headings and source links only.
LEGACY_REFERENCES = frozenset("""
    3e-lion-of-the-north-the-loch-leglean-tribunal
    3e-tribunals-of-hermes-iberia
    3e-tribunals-of-hermes-rome
    4e-blood-and-sand-the-levant-tribunal
    4e-heirs-to-merlin-stonehenge-tribunal
    4e-icelandic-wars-land-of-fire-and-ice
    4e-land-of-fire-ice-mythic-iceland
    4e-nigrasaxa
    4e-sanctuary-of-ice-the-greater-alps-tribunal
    4e-secrets-in-sand
    4e-the-dragon-and-the-bear-the-novgorod-tribunal
    4e-ultima-thule-mythic-scandinavia
""".split())
TECHNICAL_EDITIONS = {"5e", "5e-definitive"}
EXISTING_REFERENCE = "5e-covenants"
CORE_REFERENCE_TITLES = {
    "5e-core-rules": "Ars Magica Fifth Edition Standard Core Rules",
    "5e-definitive-core": "Ars Magica Definitive Edition Core Rules",
}


def git_hash(kind, raw):
    header = f"{kind} {len(raw)}\0".encode("ascii")
    return hashlib.sha1(header + raw).hexdigest()


def fetch(url):
    with urlopen(Request(url, headers={"User-Agent": "Isocosm-Ars-catalog"}), timeout=60) as response:
        return response.read()


def check_tree(book_blobs):
    entries = [(name, "100644", digest) for name, digest in book_blobs.items()]
    entries.append((SPLIT_NAME, "40000", SPLIT_TREE))
    entries.sort(key=lambda entry: (entry[0] + ("/" if entry[1] == "40000" else "")).encode())
    raw = b"".join(f"{mode} {name}\0".encode() + bytes.fromhex(digest)
                   for name, mode, digest in entries)
    if git_hash("tree", raw) != REVIEWED_TREE:
        raise ValueError("book inventory differs from the pinned reviewed tree")


def read_archive():
    url = f"https://codeload.github.com/{REPOSITORY}/tar.gz/{COMMIT}"
    request = Request(url, headers={"User-Agent": "Isocosm-Ars-catalog"})
    books = {}
    with urlopen(request, timeout=60) as response, tarfile.open(fileobj=response, mode="r|gz") as archive:
        for member in archive:
            path = PurePosixPath(member.name)
            if len(path.parts) == 3 and path.parent.name == "reviewed" and member.isfile():
                with archive.extractfile(member) as source:
                    books[path.name] = source.read()
    check_tree({name: git_hash("blob", raw) for name, raw in books.items()})
    return books


def read_books(local):
    if local is not None:
        books = {path.name: path.read_bytes() for path in (local / "reviewed").iterdir() if path.is_file()}
        check_tree({name: git_hash("blob", raw) for name, raw in books.items()})
        return books

    try:
        tree = json.loads(fetch(f"https://api.github.com/repos/{REPOSITORY}/git/trees/{REVIEWED_TREE}"))
    except HTTPError as error:
        if error.code not in {403, 429}:
            raise
        return read_archive()
    if tree["sha"] != REVIEWED_TREE or tree.get("truncated"):
        raise ValueError("wrong or incomplete reviewed tree")
    files = [entry for entry in tree["tree"] if entry["mode"] == "100644"]
    directories = [(e["path"], e["sha"]) for e in tree["tree"] if e["type"] == "tree"]
    if directories != [(SPLIT_NAME, SPLIT_TREE)] or len(files) + 1 != len(tree["tree"]):
        raise ValueError("unexpected reviewed entry")
    check_tree({entry["path"]: entry["sha"] for entry in files})

    def download(entry):
        name = entry["path"]
        raw = fetch(f"https://raw.githubusercontent.com/{REPOSITORY}/{COMMIT}/reviewed/{quote(name, safe='')}")
        if len(raw) != entry["size"] or git_hash("blob", raw) != entry["sha"]:
            raise ValueError(f"source bytes differ for {name}")
        return name, raw

    with ThreadPoolExecutor(max_workers=3) as pool:
        return dict(pool.map(download, files))


def slug(title):
    folded = unicodedata.normalize("NFKD", title).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", folded.lower()).strip("-") or "section"


def identity(name):
    if name == DEFINITIVE:
        return "5e-definitive-core", "5e-definitive", "Ars Magica Definitive Edition Core Rules"
    match = EDITION_FILE.fullmatch(name)
    if not match:
        raise ValueError(f"unrecognized book name: {name}")
    edition, title = match.groups()
    title = re.sub(r"^(Adventure|Magic|Social) - ", "", title)
    return f"{edition}-{slug(title)}", edition, title


def field_text(line):
    """Ignore formatting while recognizing a field. Store the original source line."""
    return re.sub(r"<br[ \t]*/?>", "", line, flags=re.IGNORECASE).replace("*", "").replace("_", "").strip()


def technical_parameters(body, parents, lines, definitive):
    fields = [(number, text) for number, line in body if (text := field_text(line))]
    range_fields = [(number, text) for number, text in fields if RANGE_START.match(text)]
    if len(range_fields) != 1:
        return None
    range_line, range_text = range_fields[0]
    if not RANGE_DURATION_TARGET.fullmatch(range_text):
        return None

    compact = [(number, text) for number, text in fields if COMPACT_START.match(text)]
    if compact:
        # Require a single opening block and refuse qualifiers outside the Arts and level.
        if len(compact) != 1 or fields[:2] != [compact[0], range_fields[0]]:
            return None
        arts_line, arts_text = compact[0]
        if not COMPACT_ARTS.fullmatch(arts_text):
            return None
        arts_and_level = [arts_line]
    elif definitive and len(parents) >= 2 and fields[0] == range_fields[0]:
        arts, level = parents[-2:]
        if not CORE_ARTS.fullmatch(arts["title"]) or not CORE_LEVEL.fullmatch(level["title"]):
            return None
        arts_and_level = [arts["start_line"], level["start_line"]]
    else:
        return None
    return {
        "arts_and_level": [[number, lines[number - 1]] for number in arts_and_level],
        "range_duration_target": [range_line, lines[range_line - 1]],
    }


def sections(raw, definitive=False, include_parameters=True):
    lines = raw.decode("utf-8-sig").split("\n")
    if lines[-1] == "":
        lines.pop()
    lines = [line.removesuffix("\r") for line in lines]
    rows, parents = [], []
    siblings = Counter()
    headings = [(n, match) for n, line in enumerate(lines, 1) if (match := HEADING.fullmatch(line))]
    for index, (number, match) in enumerate(headings):
        depth = len(match[1])
        title = re.sub(r"[ \t]+#+$", "", match[2]).strip()
        while parents and parents[-1]["depth"] >= depth:
            parents.pop()["end_line"] = number - 1
        parent = parents[-1]["id"] if parents else None
        token = slug(title)
        siblings[parent, token] += 1
        occurrence = siblings[parent, token]
        if occurrence > 1:
            token = f"{token}~{occurrence}"
        row = dict(id=f"{parent}/{token}" if parent else token, parent=parent, depth=depth,
                   title=title, start_line=number, end_line=len(lines))
        if include_parameters:
            next_heading = headings[index + 1][0] if index + 1 < len(headings) else len(lines) + 1
            body = enumerate(lines[number:next_heading - 1], number + 1)
            if parameters := technical_parameters(body, parents, lines, definitive):
                row["parameters"] = parameters
        parents.append(row)
        rows.append(row)
    return rows


def index_books(local):
    books = {}
    for name, raw in read_books(local).items():
        key, edition, title = identity(name)
        if key in books:
            raise ValueError(f"duplicate book ID: {key}")
        rows = sections(raw, definitive=name == DEFINITIVE, include_parameters=edition in TECHNICAL_EDITIONS)
        books[key] = dict(id=key, edition=edition, title=title, path=f"reviewed/{name}",
                          blob=git_hash("blob", raw), bytes=len(raw), sections=rows)
    return books


def toml_string(value):
    return json.dumps(value, ensure_ascii=False).replace("\x7f", "\\u007f")


def as_reference(book, rows_per_line=1):
    url = f"https://github.com/{REPOSITORY}/blob/{COMMIT}/{quote(book['path'])}"
    lines = ["# Generated by scripts/index_ars_corpus.py from reviewed Markdown.",
             "version = 1", f"title = {toml_string(book['title'])}", f"url = {toml_string(url)}",
             f"blob = {toml_string(book['blob'])}", "sections = ["]
    def source_line(pair):
        number, source = pair
        return f"[{number}, {toml_string(source)}]"

    rows = []
    for row in book["sections"]:
        field = ""
        if parameters := row.get("parameters"):
            arts = ", ".join(source_line(line) for line in parameters["arts_and_level"])
            rdt = source_line(parameters["range_duration_target"])
            field = f", [[{arts}], {rdt}]"
        rows.append(
            f"[{toml_string(row['id'])}, {toml_string(row['title'])}, {row['start_line']}, {row['end_line']}{field}],"
        )
    for start in range(0, len(rows), rows_per_line):
        lines.append("  " + " ".join(rows[start:start + rows_per_line]))
    return ("\n".join([*lines, "]", ""])).encode()


def manifest(pack_id, title, credit=CREDIT):
    return ("\n".join([
        "# SPDX-License-Identifier: CC-BY-SA-4.0",
        "# Generated by scripts/index_ars_corpus.py from the publisher's release list.",
        "format = 1",
        f"id = {toml_string(pack_id)}",
        f"name = {toml_string(title)}",
        'version = "1"',
        'license = "CC-BY-SA-4.0"',
        f"credit = {toml_string(credit)}",
        "",
        "[edition]",
        'extends = "ars5"',
        "",
        "[edition.records]",
        'references = ["references.toml"]',
        "",
    ])).encode()


def write_packs(books, path, check):
    packaged = RELEASED_REFERENCES | LEGACY_REFERENCES
    missing = packaged - books.keys()
    if missing:
        raise ValueError("missing reviewed reference books: " + ", ".join(sorted(missing)))
    covenants = path / "ars5-covenants" / "references.toml"
    data = as_reference(books[EXISTING_REFERENCE])
    if check:
        if covenants.read_bytes() != data:
            raise ValueError(f"generated pack is out of date: {covenants}")
    elif covenants.read_bytes() != data:
        covenants.write_bytes(data)
    for book_id in sorted(packaged - {EXISTING_REFERENCE}):
        book = books[book_id]
        edition = book["edition"]
        credit = CREDIT
        if book_id in LEGACY_REFERENCES:
            if edition not in {"3e", "4e"} or not book_id.startswith(f"{edition}-"):
                raise ValueError(f"unexpected edition for {book_id}")
            if any("parameters" in row for row in book["sections"]):
                raise ValueError(f"historical reference {book_id} carries technical parameters")
            title = f"{book['title']} ({edition} reference)"
            pack_id = f"ars-{book_id}-reference"
            credit = CREDIT.replace("Section headings and technical fields are transcribed with source links.",
                                    "Section headings are transcribed with source links for historical reference.")
        elif edition in TECHNICAL_EDITIONS:
            title = CORE_REFERENCE_TITLES.get(book_id, book["title"])
            pack_id = "ars5-" + book_id.removeprefix("5e-")
        else:
            raise ValueError(f"unexpected edition for {book_id}")
        folder = path / pack_id
        files = {
            "isocosm-pack.toml": manifest(pack_id, title, credit),
            # Keep a book in one reference record and its source file below the line ceiling.
            "references.toml": as_reference(dict(book, title=title), rows_per_line=5),
        }
        if not check:
            folder.mkdir(exist_ok=True)
        unexpected = {entry.name for entry in folder.iterdir()} - files.keys()
        if unexpected:
            raise ValueError(f"unexpected files in {folder}: {', '.join(sorted(unexpected))}")
        for name, data in files.items():
            target = folder / name
            if check:
                if target.read_bytes() != data:
                    raise ValueError(f"generated pack is out of date: {target}")
            elif not target.exists() or target.read_bytes() != data:
                target.write_bytes(data)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, help="local source root containing reviewed/")
    parser.add_argument("--output", type=Path, help="write UTF-8 output here, otherwise use stdout")
    parser.add_argument("--book", help="emit the edition-pack TOML references for this book ID")
    parser.add_argument("--packs", type=Path, help="generate the released reference packs here")
    parser.add_argument("--check", action="store_true", help="verify existing --packs output without writing")
    options = parser.parse_args()
    if options.packs and (options.output or options.book):
        parser.error("--packs cannot be combined with --book or --output")
    if options.check and not options.packs:
        parser.error("--check requires --packs")
    books = index_books(options.source)
    if options.packs:
        write_packs(books, options.packs, options.check)
        return
    if options.book:
        if options.book not in books:
            parser.error(f"unknown book ID: {options.book}")
        encoded = as_reference(books[options.book])
    else:
        source = dict(repository=REPOSITORY, commit=COMMIT, reviewed_tree=REVIEWED_TREE,
                      release_list=RELEASE_LIST, license=LICENSE,
                      changes="Bibliographic index and section locators derived from the reviewed Markdown.")
        index = dict(version=1, source=source, books=[books[key] for key in sorted(books)])
        encoded = (json.dumps(index, ensure_ascii=False, separators=(",", ":")) + "\n").encode()
    if options.output:
        options.output.write_bytes(encoded)
    else:
        sys.stdout.buffer.write(encoded)


if __name__ == "__main__":
    main()

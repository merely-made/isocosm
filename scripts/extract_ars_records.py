import argparse
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))

from ars_records_book import Book, ROOT, tables, value
from ars_records_people import ABILITY_SET, creatures, templates
from ars_records_rules import abilities, armor, base_ids, houses, spells, traits, weapons
from index_ars_corpus import COMMIT, CREDIT, DEFINITIVE, read_books, slug, toml_string


PACK_ID = "ars5-open-catalog"
PACK_NAME = "Core Rules Catalog"


def manifest(files):
    credit = f"{CREDIT.replace('Section headings and technical fields are transcribed with source links.', 'Rules data is transcribed and shortened for Isocosm.')} Source revision {COMMIT}, file reviewed/{DEFINITIVE}."
    records = {}
    for name, (kind, _) in files.items():
        records.setdefault(kind, []).append(name)
    lines = ["format = 1", f"id = {toml_string(PACK_ID)}", f"name = {toml_string(PACK_NAME)}", 'version = "1"',
             'license = "CC-BY-SA-4.0"', f"credit = {toml_string(credit)}", "", "[edition]", 'extends = "ars5"',
             "", "[edition.records]"]
    lines += [f"{kind} = {value(sorted(names))}" for kind, names in records.items()]
    return "\n".join(lines) + "\n"


def build(local):
    book = Book(read_books(local)[DEFINITIVE])
    base = base_ids()
    ability_records = abilities(book)
    ability_ids = {a["id"] for a in ability_records}
    ABILITY_SET.update(ability_ids)
    virtues, flaws = traits(book, base)
    spell_records = spells(book, base)
    weapon_records, armor_records = weapons(book), armor(book)
    every_virtue = {v["id"] for v in virtues + flaws} | base.get("virtue", set()) | base.get("flaw", set())
    spell_names = {slug(s["name"]): s["id"] for records in spells(book, {}).values() for s in records}
    weapon_names = {}
    for weapon in weapon_records:
        words = weapon["name"].split(", ")
        names = {slug(weapon["name"]), slug(" ".join(reversed(words)))}
        if weapon["shield"]:
            names.add(slug(f"{words[-1]} shield"))
        if not weapon["missile"] or weapon["name"].startswith("Bow"):
            if weapon["name"] == "Bow, Long":
                names.add("longbow")
            if weapon["name"] == "Bow, Short":
                names.add("shortbow")
        weapon_names[weapon["id"]] = names
    template_records = templates(book, every_virtue, ability_ids, spell_names, weapon_names,
                                 [(a["id"], a["name"]) for a in armor_records])
    creature_records = creatures(book)
    files = {
        "abilities.toml": ("creation", tables("ability", [a for a in ability_records
                                                           if a["id"] not in base.get("ability", set())])),
        "houses.toml": ("creation", tables("house", houses(book))),
        "virtues.toml": ("creation", tables("virtue", virtues)),
        "flaws.toml": ("creation", tables("flaw", flaws)),
        "equipment.toml": ("equipment", tables("weapon", weapon_records)
                           + tables("armor", armor_records).replace("version = 1\n", "", 1)),
        "templates.toml": ("templates", tables("template", template_records)),
        "creatures.toml": ("creatures", tables("creature", creature_records)),
    }
    for form, records in spell_records.items():
        files[f"spells-{form}.toml"] = ("spells", tables("spell", records))
    counts = {"abilities": len(ability_records), "virtues": len(virtues), "flaws": len(flaws),
              "spells": sum(len(r) for r in spell_records.values()), "weapons and shields": len(weapon_records),
              "armour": len(armor_records), "templates": len(template_records), "creatures": len(creature_records)}
    out = {name: text for name, (_, text) in files.items()}
    out["isocosm-pack.toml"] = manifest(files)
    return out, counts


def main():
    parser = argparse.ArgumentParser(description="Extract Ars Magica core records into a supplement pack.")
    parser.add_argument("--source", type=Path, required=True, help="local source root containing reviewed/")
    parser.add_argument("--packs", type=Path, default=ROOT / "packs", help="pack folder to write")
    parser.add_argument("--check", action="store_true", help="compare without writing")
    options = parser.parse_args()
    files, counts = build(options.source)
    folder = options.packs / PACK_ID
    if not options.check:
        folder.mkdir(parents=True, exist_ok=True)
    unexpected = {entry.name for entry in folder.iterdir()} - files.keys()
    if unexpected:
        raise ValueError(f"unexpected files in {folder}: {', '.join(sorted(unexpected))}")
    for name, text in files.items():
        target = folder / name
        data = text.encode()
        if options.check:
            if target.read_bytes() != data:
                raise ValueError(f"generated pack is out of date: {target}")
        else:
            target.write_bytes(data)
    print(", ".join(f"{count} {kind}" for kind, count in counts.items()))


if __name__ == "__main__":
    main()

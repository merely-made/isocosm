import re

from ars_records_book import (
    ABILITY_IDS,
    FORMS,
    GRANTED_ABILITY,
    HOUSES,
    MECHANICS,
    ONE_OFF_MAXIMUM,
    OPENS,
    PROPER_ABILITY_NAMES,
    REPEATABLE,
    ROOT,
    SPELL_LIMIT,
    TARGETS,
    TECHNIQUES,
    TEXT_LIMIT,
    clean,
    first_sentence,
    number,
    source,
    trimmed,
)
from index_ars_corpus import slug


def base_ids():
    text = (ROOT / "packs" / "ars5" / "creation.toml").read_text(encoding="utf-8")
    spells = (ROOT / "packs" / "ars5" / "spells.toml").read_text(encoding="utf-8")
    ids = {}
    current = None
    for line in (text + "\n" + spells).split("\n"):
        if match := re.match(r"\[\[(\w+)\]\]", line):
            current = match[1]
        elif current and (match := re.match(r'id = "([^"]+)"', line)):
            ids.setdefault(current, set()).add(match[1])
    return ids


def ability_id(name):
    key = slug(re.sub(r"\(kie.*?\)", "", name))
    return ABILITY_IDS.get(key, key)


def abilities(book):
    first = book.line_of("Ability List", 2)
    last = book.line_of("Chapter 6: Covenants", 1) - 1
    out = []
    for title, start, end in book.sections(first, last, 4):
        title = re.sub(r"\(kie.*?\)", "", title).replace("*", "").strip()
        lines = book.prose(start, end)
        whole = "\n".join(lines)
        kind_match = re.search(r"\((General|Academic|Arcane|Martial|Supernatural)\)", whole)
        specialties = ""
        kept = []
        for line in lines:
            if match := re.match(r"Special(?:ties|ities):\s*(.*)", line):
                specialties = re.sub(r"\(\w+\)\s*$", "", match[1]).strip().rstrip(".")
            else:
                kept.append(line)
        identity = ability_id(title)
        out.append({
            "id": identity,
            "name": PROPER_ABILITY_NAMES.get(identity, title),
            "kind": kind_match[1].lower() if kind_match else "supernatural",
            "childhood": identity in CHILDHOOD,
            "gift": identity == "parma-magica",
            "specialties": [s.strip() for s in specialties.split(",") if s.strip()],
            "text": trimmed(kept, 700),
            "source": source(start, end),
        })
    return out


CHILDHOOD = {"area-lore", "athletics", "awareness", "brawl", "charm", "folk-ken", "guile", "living-language",
             "stealth", "survival", "swim"}


def trait_entries(book, first, last):
    for title, start, end in book.sections(first, last, 4):
        body = [line for _, line in book.body(start, end) if line.strip()]
        if not body or not (match := re.match(r"\*([^*]+)\*", body[0])):
            raise ValueError(f"no type line for {title}")
        parts = [p.strip() for p in match[1].split(",")]
        yield title, start, end, parts


def trait(book, title, start, end, parts, flaw, ability_ids):
    weight_word = parts[0]
    weight = {"Minor": "minor", "Major": "major", "Free": "free", "Major or Minor": "either"}[weight_word]
    kinds = ", ".join(parts[1:]).lower()
    if "hermetic" in kinds:
        kind = "story" if "story" in kinds else "hermetic"
    elif "story" in kinds:
        kind = "story"
    else:
        kind = slug(parts[1].split(" or ")[0]) if len(parts) > 1 else "general"
    identity = slug(title)
    lines = [l for l in book.prose(start, end)]
    lines = lines[1:] if lines and lines[0].startswith(weight_word) else lines
    text = trimmed(lines, TEXT_LIMIT)
    types = ["magus", "companion", "grog"]
    refused = None
    if kind == "hermetic":
        types = ["magus"]
    if kind == "social-status":
        types = ["companion", "grog"]
    if "animals only" in kinds:
        refused = "only animals take this"
    if kind == "mythic-companion":
        refused = "this belongs to a Mythic Companion, which this table does not build"
    record = {
        "id": identity, "name": title, "weight": weight, "kind": kind, "summary": first_sentence(text) or title,
        "for": types, "text": text, "source": source(start, end), "refused": refused,
        "repeatable": identity in REPEATABLE, "max": ONE_OFF_MAXIMUM.get(identity),
        "target": TARGETS.get(identity), "opens": OPENS.get(identity),
    }
    record.update(MECHANICS.get(identity, {}))
    granted = GRANTED_ABILITY.get(identity, identity if identity in ability_ids else None)
    if granted and granted in ability_ids and not flaw:
        record["grants"] = [granted]
    return record


def traits(book, base):
    ability_ids = {a["id"] for a in abilities(book)}
    virtue_first = book.line_of("Virtues", 2)
    flaw_list = book.line_of("List of Flaws", 2)
    flaw_first = book.line_of("Flaws", 2)
    flaw_last = book.line_of("Chapter 5: Abilities", 1) - 1
    virtues = [trait(book, *entry, False, ability_ids) for entry in trait_entries(book, virtue_first, flaw_list - 1)]
    flaws = [trait(book, *entry, True, ability_ids) for entry in trait_entries(book, flaw_first, flaw_last)]
    virtues = [v for v in virtues if v["id"] not in base.get("virtue", set())]
    taken = {v["id"] for v in virtues} | base.get("virtue", set())
    for flaw in flaws:
        if flaw["id"] in taken:
            flaw["id"] += "-flaw"
    flaws = [f for f in flaws if f["id"] not in base.get("flaw", set())]
    return virtues, flaws


def houses(book):
    out = []
    for identity, name, benefit, targets, picks in HOUSES:
        start = book.line_of(f"House {name}", 3, book.line_of("The Houses of Hermes", 2))
        end = next(n - 1 for n, level, _ in book.headings(start + 1) if level <= 3)
        lines = book.prose(start, end)
        out.append({
            "id": identity, "name": name, "summary": first_sentence(lines[0], 220), "benefit": benefit,
            "targets": targets, "text": trimmed(lines, TEXT_LIMIT), "source": source(start, end),
            "picks": [{"title": t, "weight": w, "kind": k, "flaw": f} for t, w, k, f in picks],
        })
    return out


def magnitude_parameter(text):
    return clean(text).strip().rstrip(".")


def spells(book, base):
    first = book.line_of("Animal Spells", 2)
    last = book.line_of("Chapter 10: Long-Term Events", 1) - 1
    marks = list(book.headings(first, last))
    out = {form: [] for form in FORMS}
    technique = form = level = None
    seen = set()
    for index, (start, depth, title) in enumerate(marks):
        if depth == 3:
            words = title.lower().split()
            if len(words) == 3 and words[2] == "spells":
                technique, form = words[0], words[1]
            else:
                technique = None
        elif depth == 4:
            level = 0 if title.upper().startswith("GENERAL") else (
                int(title.split()[1]) if title.upper().startswith("LEVEL") else None)
        elif depth == 5 and technique and level is not None:
            end = next((n - 1 for n, other, _ in marks[index + 1:] if other <= 5), last)
            out[form].append(spell(book, title, start, end, technique, form, level, seen))
    return {f: [s for s in records if s["id"] not in base.get("spell", set())] for f, records in out.items()}


def spell(book, title, start, end, technique, form, level, seen):
    requisites, parameters, base, text, ritual = [], None, None, [], False
    for _, line in book.body(start, end):
        shown = clean(line)
        if not shown or line.startswith((">", "|", "<!--")):
            continue
        if parameters is None and (match := re.match(r"R(?:ange)?:\s*(.+?)[,;]?\s+D(?:uration)?:\s*(.+?)[,;]?\s+"
                                                      r"T(?:arget)?:\s*([^,;]+)(.*)", shown)):
            parameters = [magnitude_parameter(match[i]) for i in (1, 2, 3)]
            ritual = ritual or "ritual" in match[4].lower()
        elif re.match(r"Req(?:uisites?)?:", shown):
            words = re.findall(r"[A-Za-z]+", shown.split(":", 1)[1])
            requisites += [w.lower() for w in words if w.lower() in TECHNIQUES + FORMS]
        elif shown.startswith("(Base") or shown.startswith("(General") or shown.startswith("(Mercurian"):
            base = shown.strip("()")
        elif shown == "Ritual":
            ritual = True
        else:
            text.append(shown)
    if parameters is None:
        raise ValueError(f"spell {title} at line {start} has no range, duration and target")
    identity = slug(title)
    if identity in seen:
        identity = f"{identity}-{technique}-{form}"
    seen.add(identity)
    description = trimmed(text, SPELL_LIMIT)
    return {
        "id": identity, "name": title, "technique": technique, "form": form,
        "requisites": [r for r in dict.fromkeys(requisites) if r not in (technique, form)],
        "level": level, "general": level == 0, "range": parameters[0], "duration": parameters[1],
        "target": parameters[2], "ritual": ritual, "base": base, "summary": first_sentence(description) or title,
        "text": description, "source": source(start, end),
    }


def table_rows(book, heading):
    start = book.line_of(heading)
    rows = []
    for index in range(start, len(book.lines)):
        line = book.lines[index]
        if line.startswith("|"):
            cells = [clean(c) for c in line.strip("|").split("|")]
            if not set(cells[0]) <= set("-: "):
                rows.append((index + 1, cells))
        elif rows:
            break
    return rows[1:]


def cell(text):
    return 0 if text.strip() in ("", "n/a") else number(text)


def weapons(book):
    descriptions = {}
    for n in range(book.line_of("Weapon Descriptions", 3), book.line_of("Encumbrance", 2)):
        if match := re.match(r"\*\*([^*]+):\*\*\s*(.*)", book.lines[n - 1]):
            descriptions[slug(match[1])] = clean(match[2])
    out = []
    for heading, ranged in [("Melee Weapon Statistics", False), ("Missile Weapon Statistics", True)]:
        for line, cells in table_rows(book, heading):
            name = cells[0].rstrip("*").strip()
            shield = name.startswith("Shield")
            rest = cells[2:]
            reach = cell(rest[4]) if ranged else 0
            if ranged:
                rest = rest[:4] + rest[5:]
            identity = slug(f"thrown {name}" if ranged and cells[1] == "Thrown" and name == "Knife" else name)
            out.append({
                "id": identity, "name": name,
                "ability": {"Brawl": "brawl", "Single": "single-weapon", "Great": "great-weapon",
                            "Thrown": "thrown-weapon", "Bow": "bows"}[cells[1]],
                "init": cell(rest[0]), "attack": cell(rest[1]), "defense": cell(rest[2]), "damage": cell(rest[3]),
                "strength": cell(rest[4]), "load": cell(rest[5]), "cost": rest[6], "range": reach,
                "missile": ranged, "shield": shield, "text": descriptions.get(slug(name), ""),
                "source": source(line, line),
            })
    return out


def armor(book):
    out = []
    for line, cells in table_rows(book, "Armor Table"):
        if cells[0] == "Material":
            continue
        out.append({
            "id": slug(cells[0]), "name": cells[0], "partial_protection": cell(cells[1]),
            "partial_load": cell(cells[2]), "full_protection": cell(cells[3]), "full_load": cell(cells[4]),
            "cost": cells[5], "source": source(line, line),
        })
    return out

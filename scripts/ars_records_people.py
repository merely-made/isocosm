import re

from ars_records_book import ART_SHORT, CHARACTERISTICS, FORMS, TECHNIQUES, clean, number, source, trimmed
from index_ars_corpus import slug


def split_outside(text, separators):
    parts, depth, current = [], 0, ""
    for char in text:
        depth += char == "("
        depth -= char == ")"
        if char in separators and depth == 0:
            parts.append(current)
            current = ""
        else:
            current += char
    parts.append(current)
    return [p.strip().rstrip(".") for p in parts if p.strip().rstrip(".")]


def fields(book, start, end):
    found, lists, key = {}, {}, None
    for _, line in book.body(start, end):
        shown = clean(line.lstrip("- ")) if line.startswith("- ") else clean(line)
        if line.startswith((">", "<!--")) or not shown:
            continue
        match = re.match(r"([A-Z][A-Za-z ]+?):\s*(.*)", shown)
        if match and not line.startswith("- "):
            key = match[1]
            found[key] = match[2]
            lists[key] = []
        elif line.startswith("- ") and key:
            lists[key].append(shown)
        elif key and line.startswith("*"):
            lists[key].append(shown)
        elif key and lists[key]:
            lists[key][-1] += " " + shown
    return found, lists


def characteristics(text):
    out = {}
    for name, score in re.findall(r"(Int|Per|Pre|Prs|Com|Str|Sta|Dex|Qik|Cun)\s*([+–−-]?\s*\d+)", text):
        out[CHARACTERISTICS[name.lower()]] = number(score.replace(" ", ""))
    return out


ABILITY_ALIASES = {
    "latin": "dead-language", "greek": "dead-language", "arabic": "living-language", "native-language":
    "living-language", "living-language": "living-language", "order-of-hermes-lore": "organization-lore",
    "german": "living-language", "french": "living-language", "italian": "living-language",
    "church-lore": "organization-lore",
}


def known_ability(name, ids):
    key = slug(name)
    if key in ids:
        return key
    if key in ABILITY_ALIASES:
        return ABILITY_ALIASES[key]
    if key.endswith("-lore") and key.startswith(("area", "second-area")):
        return "area-lore"
    if key.startswith("profession"):
        return "profession"
    if key.startswith("craft"):
        return "craft"
    if key.endswith("-lore"):
        return "area-lore"
    return None


def ability_list(text, ids):
    out = []
    for part in split_outside(text, ",;"):
        match = re.match(r"(.*?)\s+(\d+)(?:\s*\+\s*\d+)?(?:\s*\(\d+\))?\s*(?:\((.*)\))?$", part)
        if not match:
            continue
        name = match[1].strip()
        identity = known_ability(name, ids)
        out.append({"id": identity or "", "name": name, "score": int(match[2]), "specialty": match[3] or ""})
    return out


def trait_list(text, ids, ability_ids):
    out = []
    for part in split_outside(text, ",;"):
        times = 1
        if match := re.search(r"\s*\(x\s*(\d+)\)", part):
            times = int(match[1])
            part = part[:match.start()] + part[match.end():]
        free = part.endswith("*") or "(free Virtue)" in part
        part = part.replace("*", "").replace("(free Virtue)", "").strip()
        name = re.sub(r"\s*\(.*\)", "", part).strip()
        note = m[1] if (m := re.search(r"\((.*)\)", part)) else ""
        identity, target = slug(name), ""
        if identity not in ids:
            for prefix, base in [("puissant-", "puissant"), ("affinity-with-", "affinity"),
                                 ("deficient-", "deficient"), ("great-", "great-characteristic"),
                                 ("poor-", "poor-characteristic")]:
                if not identity.startswith(prefix):
                    continue
                rest = identity[len(prefix):]
                if rest in TECHNIQUES + FORMS:
                    identity = {"puissant": "puissant-art", "affinity": "affinity-with-art",
                                "deficient": "deficient-form" if rest in FORMS else "deficient-technique"}.get(base, base)
                    target = rest
                elif base.endswith("characteristic"):
                    target = {"intelligence": "int", "perception": "per", "presence": "pre", "communication": "com",
                              "strength": "str", "stamina": "sta", "dexterity": "dex", "quickness": "qik"}.get(rest, "")
                    identity = base if target else identity
                elif rest in ability_ids:
                    identity = {"puissant": "puissant-ability", "affinity": "affinity-with-ability"}.get(base, identity)
                    target = rest
                break
        if identity == "deficient-form" and slug(note) in FORMS:
            target = slug(note)
        for _ in range(times):
            out.append({"id": identity if identity in ids else "", "name": part, "target": target, "free": free})
    return out


def scored(text):
    out = []
    for part in split_outside(text, ",;"):
        if match := re.match(r"(.*?)\s*([+–−-]\s*\d+|\d+)\b\s*(.*)$", part):
            out.append({"name": match[1].strip(), "score": number(match[2].replace(" ", ""))})
    return out


def combat(entries):
    out = []
    for entry in entries:
        match = re.match(r"(.+?):\s*(.*)", entry)
        if not match or "Init" not in match[2]:
            continue
        numbers = {}
        for key, names in [("init", "Init"), ("attack", "Attack|Atk"), ("defense", "Defense|Def"),
                           ("damage", "Damage|Dam")]:
            found = re.search(rf"(?:{names})\s*([+–−-]?\s*\d+)", match[2])
            if found:
                numbers[key] = number(found[1].replace(" ", ""))
        out.append({"name": match[1].strip(), **numbers})
    return out


def templates(book, ids, ability_ids, spell_names, weapon_ids, armor_ids):
    out = []
    groups = [("Grog Templates", "grog"), ("Companion Templates", "companion"), ("Magus Templates", "magus")]
    first = book.line_of("Character Templates", 2)
    last = book.line_of("Detailed Character Creation", 2) - 1
    for heading, kind in groups:
        start = book.line_of(heading, 3, first)
        end = next((n - 1 for n, level, _ in book.headings(start + 1, last) if level <= 3), last)
        for title, a, b in book.sections(start, end, 4):
            found, lists = fields(book, a, b)
            if "Characteristics" not in found:
                continue
            name = title if kind != "magus" else f"{title} magus"
            age = re.match(r"(\d+)", found.get("Age", "25"))
            spell_list = []
            for entry in lists.get("Spells Known", []):
                match = re.match(r"(.+?)\s*\((?:\w{4}(?:\(\w+\))?)\s*(\d+)", entry)
                if not match:
                    continue
                key = spell_names.get(slug(match[1]))
                spell_list.append({"id": key or "", "name": match[1].strip(), "level": int(match[2])})
            arts = {}
            for code, score in re.findall(r"\b(Cr|In|Mu|Pe|Re|An|Aq|Au|Co|He|Ig|Im|Me|Te|Vi)\s+(\d+)",
                                          found.get("Arts", "")):
                arts[ART_SHORT[code.lower()]] = int(score)
            attacks = combat(lists.get("Combat", []))
            equipment = split_outside(found.get("Equipment", ""), ",;")
            carried = []
            for item in equipment + [a["name"] for a in attacks]:
                for piece in re.split(r"&|\band\b", item):
                    words = slug(piece)
                    for identity, names in weapon_ids.items():
                        if words in names and identity not in carried:
                            carried.append(identity)
            worn, full = "", False
            soak_line = (found.get("Soak", "") + " " + found.get("Equipment", "")).lower()
            for identity, armor_name in armor_ids:
                if armor_name.lower().replace("metal reinf leather", "metal reinforced leather") in soak_line:
                    worn, full = identity, "full" in soak_line
                    break
            confidence = re.match(r"(\d+)\s*\((\d+)", found.get("Confidence Score", ""))
            out.append({
                "id": slug(f"{kind} {title}"), "name": name, "kind": kind,
                "house": slug(title) if kind == "magus" else None,
                "age": int(age[1]) if age else 25,
                "size": number(found.get("Size", "0").split()[0]),
                "confidence": int(confidence[1]) if confidence else 0,
                "confidence_points": int(confidence[2]) if confidence else 0,
                "characteristics": characteristics(found["Characteristics"]),
                "virtues": trait_list(found.get("Virtues and Flaws", ""), ids, ability_ids),
                "personality": scored(found.get("Personality Traits", "")),
                "abilities": ability_list(found.get("Abilities", ""), ability_ids),
                "arts": arts, "spells": spell_list, "equipment": equipment, "weapons": carried,
                "armor": worn, "full_armor": full, "source": source(a, b),
            })
    return out


def creatures(book):
    first = book.line_of("Mundane Beasts", 2)
    last = book.line_of("Chapter 14: Mythic Europe", 1) - 1
    marks = list(book.headings(first, last))
    out, realm, seen = [], "mundane", set()
    for index, (start, depth, title) in enumerate(marks):
        if depth == 2:
            realm = next((r for r in ["magic", "faerie", "infernal", "divine"] if r in title.lower()
                          or (r == "infernal" and "Infernal" in title)), "mundane")
            continue
        if depth not in (3, 4, 5):
            continue
        end = marks[index + 1][0] - 1 if index + 1 < len(marks) else last
        found, lists = fields(book, start, end)
        if "Characteristics" not in found:
            continue
        stop = next((n - 1 for n, level, _ in marks[index + 1:] if level <= depth), last)
        found, lists = fields(book, start, stop)
        might = next((found[k] for k in found if k.endswith("Might")), "")
        match = re.match(r"(\d+)\s*(?:\(([^)]*)\))?", might)
        powers = []
        for entry in lists.get("Powers", []):
            head, _, text = entry.partition(":")
            powers.append({"name": head.strip(), "text": trimmed([text.strip()], 500)})
        identity = slug(title)
        if identity in seen:
            identity = f"{identity}-{start}"
        seen.add(identity)
        size = re.match(r"([+–−-]?\d+)", found.get("Size", "0"))
        confidence = re.match(r"(\d+)\s*(?:\((\d+))?", found.get("Confidence Score", ""))
        soak = re.match(r"([+–−-]?\d+)", found.get("Soak", "0"))
        fatigue = found.get("Fatigue Levels", found.get("Fatigue levels", ""))
        abilities_ = [{"name": a["name"], "score": a["score"], "specialty": a["specialty"], "id": a["id"]}
                      for a in ability_list(found.get("Abilities", ""), ABILITY_SET)]
        out.append({
            "id": identity, "name": title, "realm": realm, "might": int(match[1]) if match else 0,
            "might_form": (match[2] or "") if match else "",
            "characteristics": characteristics(found["Characteristics"]),
            "size": number(size[1]) if size else 0,
            "confidence": int(confidence[1]) if confidence else 0,
            "confidence_points": int(confidence[2] or 0) if confidence else 0,
            "virtues": found.get("Virtues and Flaws", ""), "qualities": found.get("Qualities", ""),
            "personality": scored(found.get("Personality Traits", "")),
            "reputations": found.get("Reputations", ""),
            "attacks": combat(lists.get("Combat", [])),
            "soak": number(soak[1]) if soak else 0,
            "fatigue": fatigue, "wounds": found.get("Wound Penalties", ""),
            "abilities": abilities_, "powers": powers,
            "vis": trimmed([found.get("Vis", "")], 300),
            "appearance": trimmed([found.get("Appearance", "")], 500),
            "source": source(start, stop),
        })
    return out


ABILITY_SET = set()

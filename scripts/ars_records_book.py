from pathlib import Path
import re

from index_ars_corpus import HEADING, toml_string


TEXT_LIMIT = 1400
SPELL_LIMIT = 900
ROOT = Path(__file__).resolve().parent.parent
CHARACTERISTICS = {"int": "int", "per": "per", "pre": "pre", "prs": "pre", "com": "com", "str": "str",
                   "sta": "sta", "dex": "dex", "qik": "qik", "cun": "int"}
TECHNIQUES = ["creo", "intellego", "muto", "perdo", "rego"]
FORMS = ["animal", "aquam", "auram", "corpus", "herbam", "ignem", "imaginem", "mentem", "terram", "vim"]
ART_SHORT = {"cr": "creo", "in": "intellego", "mu": "muto", "pe": "perdo", "re": "rego", "an": "animal",
             "aq": "aquam", "au": "auram", "co": "corpus", "he": "herbam", "ig": "ignem", "im": "imaginem",
             "me": "mentem", "te": "terram", "vi": "vim"}
ABILITY_IDS = {"area-lore": "area-lore", "dead-language": "dead-language", "living-language": "living-language",
               "craft-type": "craft", "profession-type": "profession", "enchanting-ability": "enchanting",
               "mystery-cult-lore": "mystery-cult-lore", "organization-lore": "organization-lore"}
PROPER_ABILITY_NAMES = {"area-lore": "Area Lore", "craft": "Craft", "profession": "Profession",
                        "dead-language": "Dead Language", "living-language": "Living Language",
                        "mystery-cult-lore": "Mystery Cult Lore", "organization-lore": "Organization Lore",
                        "enchanting": "Enchanting"}
MECHANICS = {
    "large": {"size": 1},
    "giant-blood": {"size": 2, "characteristic_bonus": {"str": 1, "sta": 1}},
    "small-frame": {"size": -1},
    "dwarf": {"size": -2, "characteristic_bonus": {"str": -1, "sta": -1}},
    "tough": {"soak": 3},
    "self-confident": {"confidence": 2, "confidence_points": 5},
    "low-self-esteem": {"confidence": 0, "confidence_points": 0},
    "enduring-constitution": {"penalty_relief": 1},
    "wealthy": {"later_life": 20, "for": ["companion"]},
    "poor": {"later_life": 10, "for": ["companion"]},
    "improved-characteristics": {"characteristic_points": 3},
    "weak-characteristics": {"characteristic_points": -3},
    "skilled-parens": {"apprenticeship_xp": 60, "spell_levels": 30},
    "weak-parens": {"apprenticeship_xp": -60, "spell_levels": -30},
    "book-learner": {"book_bonus": 3},
    "apt-student": {"teaching_bonus": 5},
    "privileged-upbringing": {"pool": {"xp": 50, "kinds": ["general", "academic", "martial"]}},
}
REPEATABLE = {"improved-characteristics", "weak-characteristics", "great-characteristic", "poor-characteristic",
              "deficient-technique", "ways-of-the-land", "craft-guild-training", "quiet-magic"}
TARGETS = {"great-characteristic": "characteristic", "poor-characteristic": "characteristic",
           "deficient-technique": "technique"}
ONE_OFF_MAXIMUM = {"improved-characteristics": 3, "weak-characteristics": 2, "quiet-magic": 2}
GRANTED_ABILITY = {"heartbeast": "heartbeast", "the-enigma": "enigmatic-wisdom", "faerie-magic": "faerie-magic"}
OPENS = {"warrior": "martial", "educated": "academic", "arcane-lore": "arcane"}
HOUSES = [
    ("bjornaer", "Bjornaer", "heartbeast", [], []),
    ("criamon", "Criamon", "the-enigma", [], []),
    ("ex-miscellanea", "Ex Miscellanea", "", [], [
        ("Free Minor Hermetic Virtue", "minor", "hermetic", False),
        ("Free Major non-Hermetic Virtue", "major", "other", False),
        ("Compulsory Major Hermetic Flaw", "major", "hermetic", True)]),
    ("guernicus", "Guernicus", "hermetic-prestige", [], []),
    ("jerbiton", "Jerbiton", "", [], [("Free Minor Virtue of scholarship, art or company", "minor", "general", False)]),
    ("mercere", "Mercere", "puissant-art", ["creo", "muto"], []),
    ("merinita", "Merinita", "faerie-magic", [], []),
    ("tremere", "Tremere", "minor-magical-focus", ["certamen"], []),
    ("tytalus", "Tytalus", "self-confident", [], []),
    ("verditius", "Verditius", "verditius-magic", [], []),
]


def clean(text):
    text = re.sub(r"<!--.*?-->|<a [^>]*></a>|<br\s*/?>", " ", text)
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)
    text = re.sub(r"\*\*|\*|(?<!\w)_(?!\s)|(?<!\s)_(?!\w)|\\", "", text)
    return re.sub(r"[ \t]+", " ", text).strip()


def number(text):
    return int(text.replace("–", "-").replace("−", "-").replace("+", "").strip())


def trimmed(paragraphs, limit):
    text = "\n".join(p for p in paragraphs if p)
    if len(text) <= limit:
        return text
    cut = text[:limit]
    end = max(cut.rfind(". "), cut.rfind(".\n"))
    return cut[:end + 1] if end > limit // 3 else cut.rsplit(" ", 1)[0] + " …"


def first_sentence(text, limit=180):
    head = text.split("\n")[0]
    match = re.search(r"(?<=[.!?])\s+(?=[A-Z])", head)
    if match:
        head = head[:match.start()]
    return head if len(head) <= limit else head[:limit].rsplit(" ", 1)[0] + " …"


class Book:
    def __init__(self, raw):
        self.lines = [line.removesuffix("\r") for line in raw.decode("utf-8-sig").split("\n")]

    def headings(self, first=1, last=None):
        for index in range(first - 1, last or len(self.lines)):
            if match := HEADING.fullmatch(self.lines[index]):
                yield index + 1, len(match[1]), clean(match[2])

    def line_of(self, title, depth=None, after=1):
        for number_, level, heading in self.headings(after):
            if heading == title and (depth is None or level == depth):
                return number_
        raise ValueError(f"no heading {title!r}")

    def sections(self, first, last, depth):
        marks = list(self.headings(first, last))
        for index, (start, level, title) in enumerate(marks):
            if level != depth:
                continue
            end = next((n - 1 for n, other, _ in marks[index + 1:] if other <= depth), last)
            yield title, start, end

    def body(self, start, end):
        return [(n, self.lines[n - 1]) for n in range(start + 1, end + 1)]

    def prose(self, start, end):
        out = []
        for _, line in self.body(start, end):
            if line.startswith((">", "|", "#", "<!--")) or not line.strip():
                continue
            out.append(clean(line))
        return out


def source(start, end):
    return f"Definitive Edition, lines {start}-{end}"


def value(item):
    if isinstance(item, bool):
        return "true" if item else "false"
    if isinstance(item, int):
        return str(item)
    if isinstance(item, str):
        return toml_string(item)
    if isinstance(item, list):
        return "[" + ", ".join(value(v) for v in item) + "]"
    return "{ " + ", ".join(f"{toml_string(k)} = {value(v)}" for k, v in item.items()) + " }"


def tables(kind, records):
    out = ["version = 1", ""]
    for record in records:
        out.append(f"[[{kind}]]")
        for key, item in record.items():
            if item in (None, "", [], {}) or item is False:
                continue
            out.append(f"{key} = {value(item)}")
        out.append("")
    return "\n".join(out)

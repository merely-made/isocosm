import glob
import hashlib
import json
import os
import shutil
import subprocess
import sys
import time
import tomllib
from collections import namedtuple

STORES = ["maps", "paged", "shipyard", "hecs", "bevy", "bevy-sparse", "edict", "flecs", "flecs-sparse", "flecs-no-sweep"]
PACKS = {"many-sets": "workload/ambient.toml", "few-sets": "workload/ambient_few_sets.toml"}
SIZES = [
    {"individuals": 10_000, "native": (400, 10), "scripted": (30, 2), "checked": 20, "budget": 150, "short_budget": 120},
    {"individuals": 100_000, "native": (400, 10), "scripted": (20, 2), "checked": 10, "budget": 300, "short_budget": 200},
    {"individuals": 1_000_000, "native": (400, 10), "scripted": (6, 1), "checked": 3, "budget": 600, "short_budget": 400},
]
TRACKED = {"rare": "rare_18", "quiet": "rare_00"}
TRACKED_RUN = {"individuals": 100_000, "ticks": 200, "warm": 5, "budget": 300}
TRACKED_CHECKED = {10_000: 20, 100_000: 10}
HEAP_GIBIBYTES = 8
QUIET_LOAD = 3.0
REPEAT_UNDER_SECONDS = 60
REPEATS = 3
WHOLE_KEYS = [
    "outcome_digest", "notes_matched", "notes_returned", "tracked_a_tick", "store_milliseconds_mean",
    "store_milliseconds_a_tick", "parts", "steps", "shares", "sites_turned", "kind_sets_at_start", "kind_sets_at_end",
    "kinds_mean_at_start", "kinds_mean_at_end", "kinds_least_at_end", "kinds_most_at_end", "carried_at_start",
    "carried_at_end", "scripted", "mass_conserved", "members_conserved", "site_comes_back",
]
PART_KEYS = ["track", "tidy", "scripted_gather", "scripted_scatter"]

Ask = namedtuple("Ask", "series pack store count ticks words timed repeat")


def asked_of(size, pack, store):
    file = PACKS[pack]
    count = size["individuals"]
    limits = [f"budget={size['budget']}", f"heap={HEAP_GIBIBYTES}"]
    short = [f"budget={size['short_budget']}", f"heap={HEAP_GIBIBYTES}"]
    start = [store, str(count)]
    ticks, warm = size["native"]
    yield Ask("native", pack, store, count, ticks, [*start, str(ticks), file, "native", f"warm={warm}", *limits], True, True)
    ticks, warm = size["scripted"]
    yield Ask("scripted", pack, store, count, ticks, [*start, str(ticks), file, f"warm={warm}", *short], True, True)
    ticks = size["checked"]
    yield Ask("checked", pack, store, count, ticks, [*start, str(ticks), file, "checked", *short], False, False)
    for label, kind in TRACKED.items():
        if count in TRACKED_CHECKED:
            ticks = TRACKED_CHECKED[count]
            words = [*start, str(ticks), file, "checked", f"track={kind}", *short]
            yield Ask(f"checked-{label}", pack, store, count, ticks, words, False, False)
    for label, kind in TRACKED.items():
        if count == TRACKED_RUN["individuals"]:
            run = TRACKED_RUN
            words = [*start, str(run["ticks"]), file, "native", f"warm={run['warm']}", f"track={kind}"]
            words += [f"budget={run['budget']}", f"heap={HEAP_GIBIBYTES}"]
            yield Ask(f"{label}-tracked", pack, store, count, run["ticks"], words, True, False)


def asked():
    for size in SIZES:
        for pack in PACKS:
            for store in STORES:
                yield from asked_of(size, pack, store)


def asks_beside(ask):
    size = next(size for size in SIZES if size["individuals"] == ask.count)
    return list(asked_of(size, ask.pack, ask.store))


def ask_for(series_name, pack, store, count):
    like = Ask(series_name, pack, store, count, 0, [], False, False)
    return next(ask for ask in asks_beside(like) if ask.series == series_name)


def digest_of(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def write(path, text):
    with open(path + ".part", "w") as file:
        file.write(text)
    os.replace(path + ".part", path)


def stem_of(out, ask, number):
    return f"{out}/{ask.series}/{ask.pack}/{ask.store}-{ask.count}-{number}"


def made_for(made, ask):
    return {"binary": made["binary"], "pack": made["packs"][ask.pack]}


def shaped(report, ask):
    if not report:
        return True
    if not isinstance(report.get("stopped"), str) or not isinstance(report.get("ticks"), int):
        return False
    if "populating" in report["stopped"]:
        return True
    if not all(key in report for key in WHOLE_KEYS) or not all(key in report["parts"] for key in PART_KEYS):
        return False
    return ask.series != "scripted" or report["scripted"] is True


def read(stem, ask, made):
    if not os.path.exists(stem + ".json"):
        return None, None, "has a report and no note" if os.path.exists(stem + ".toml") else "is missing"
    try:
        note = json.load(open(stem + ".json"))
        text = open(stem + ".toml").read()
        numbers = [note["seconds"], note["load_before"], note["load_after"]]
        sound = all(isinstance(number, (int, float)) for number in numbers)
        sound = sound and isinstance(note["exit"], int) and isinstance(note["errors"], str)
    except (OSError, ValueError, KeyError, TypeError):
        sound = False
    if not sound:
        return None, None, "has an unreadable note or no report"
    if note.get("made_of") != made_for(made, ask):
        return None, note, "was made by another binary or pack"
    if note.get("words") != ask.words:
        return None, note, "was played with other settings"
    if note.get("report") != hashlib.sha256(text.encode()).hexdigest():
        return None, note, "has a report that is not the one its note describes"
    try:
        report = tomllib.loads(text) if text.strip() else {}
    except tomllib.TOMLDecodeError:
        return None, note, "has an unreadable report"
    if not shaped(report, ask):
        return None, note, "has a report without the fields a run prints, or one not run with Lua where Lua was asked"
    return report, note, None


def earlier(stem):
    found = glob.glob(glob.escape(stem) + ".was*.json") + glob.glob(glob.escape(stem) + ".was*.toml")
    tails = {path[len(stem) + 4 :].rsplit(".", 1)[0] for path in found}
    return [(number, f"{stem}.was{number}") for number in sorted(int(tail) for tail in tails if tail.isdigit())]


def load_of(note):
    return max(note["load_before"], note["load_after"])


def busy(note):
    return load_of(note) > QUIET_LOAD


def why(report, note):
    told = [report["stopped"]] if report.get("stopped") else []
    if note["exit"] != 0:
        lines = note["errors"].strip().splitlines()
        panic = [line for at, line in enumerate(lines) if "panicked" in line or (at and "panicked" in lines[at - 1])]
        told.append(f"crashed, exit {note['exit']}: {' '.join(panic or lines[-1:])}".replace("|", "/"))
    return " and ".join(told) or ("" if report else "printed no report")


def rank(play):
    report, note, _ = play
    cut = bool(why(report, note))
    return (cut, -report.get("ticks", 0) if cut else 0, busy(note), load_of(note))


def plays_of(out, ask, number, made):
    stem = stem_of(out, ask, number)
    paths = [(f"run {number}", stem)] + [(f"run {number}, earlier play {at}", path) for at, path in earlier(stem)]
    good, faults = [], []
    for label, path in paths:
        report, note, fault = read(path, ask, made)
        if fault is None:
            good.append((report, note, label))
        else:
            faults.append(f"{label} {fault}")
    if os.path.exists(stem + ".new.toml") or os.path.exists(stem + ".new.json"):
        faults.append(f"run {number} has a play that was stopped while its report was being written")
    return sorted(good, key=rank), faults


def numbers_of(out, ask, made):
    if not ask.repeat:
        return [1]
    best = plays_of(out, ask, 1, made)[0][:1]
    quick = any(note["seconds"] < REPEAT_UNDER_SECONDS for _, note, _ in best)
    return [number for number in range(1, REPEATS + 1) if number == 1 or quick or plays_of(out, ask, number, made)[0]]


def gate(out, ask, made):
    if ask.series == "native":
        return ""
    native = ask_for("native", ask.pack, ask.store, ask.count)
    best = [plays_of(out, native, number, made)[0][:1] for number in numbers_of(out, native, made)]
    reports = [report for plays in best for report, _, _ in plays if report]
    if reports and all("populating" in report["stopped"] for report in reports):
        return "the native run stopped while populating"
    return ""


class Patience:
    def __init__(self, seconds):
        self.left = seconds

    def wait_for_quiet(self):
        while os.getloadavg()[0] > QUIET_LOAD and self.left > 0:
            nap = min(20, self.left)
            time.sleep(nap)
            self.left -= nap
        return os.getloadavg()[0]


def play(binary, out, ask, number, patience, made, again):
    stem = stem_of(out, ask, number)
    if read(stem, ask, made)[2] is None:
        _, note, _ = plays_of(out, ask, number, made)[0][0]
        if not again or not (ask.timed and busy(note)) or patience.wait_for_quiet() > QUIET_LOAD:
            return
    os.makedirs(os.path.dirname(stem), exist_ok=True)
    load = patience.wait_for_quiet() if ask.timed else os.getloadavg()[0]
    if digest_of(binary) != made["binary"] or digest_of(PACKS[ask.pack]) != made["packs"][ask.pack]:
        raise SystemExit(f"the binary or the {ask.pack} pack changed while the series was playing; play again")
    limit = 3 * next(int(word[7:]) for word in ask.words if word.startswith("budget=")) + 900
    start = time.time()
    try:
        done = subprocess.run([binary, "run", *ask.words], capture_output=True, text=True, timeout=limit)
        code, printed, errors = done.returncode, done.stdout, done.stderr[-4000:]
    except subprocess.TimeoutExpired:
        code, printed, errors = -1, "", f"killed after {limit} s without a report"
    note = {
        "words": ask.words,
        "made_of": made_for(made, ask),
        "report": hashlib.sha256(printed.encode()).hexdigest(),
        "seconds": time.time() - start,
        "load_before": load,
        "load_after": os.getloadavg()[0],
        "exit": code,
        "errors": errors,
    }
    write(stem + ".new.toml", printed)
    write(stem + ".new.json", json.dumps(note, indent=1))
    aside = f"{stem}.was{max((at for at, _ in earlier(stem)), default=0) + 1}"
    for end in (".toml", ".json"):
        if os.path.exists(stem + end):
            shutil.copy2(stem + end, aside + end)
    os.replace(stem + ".new.toml", stem + ".toml")
    os.replace(stem + ".new.json", stem + ".json")
    print(f"{stem}: {note['seconds']:.1f} s, load {load:.1f}, exit {code}", flush=True)


def series(source, out, patience_seconds):
    patience = Patience(patience_seconds)
    os.makedirs(out, exist_ok=True)
    binary = os.path.join(out, "entity-store-bench")
    made = {"binary": digest_of(source), "packs": {pack: digest_of(file) for pack, file in PACKS.items()}}
    record = os.path.join(out, "made_of.json")
    if os.path.exists(record) and open(record).read() != json.dumps(made, indent=1):
        raise SystemExit("the folder holds the reports of another binary or pack; play into a new folder")
    if not os.path.exists(binary) or digest_of(binary) != made["binary"]:
        shutil.copy2(source, binary)
    write(record, json.dumps(made, indent=1))
    for again in (False, True):
        for ask in asked():
            if gate(out, ask, made):
                continue
            play(binary, out, ask, 1, patience, made, again)
            for number in numbers_of(out, ask, made)[1:]:
                play(binary, out, ask, number, patience, made, again)


if __name__ == "__main__":
    if sys.argv[1] == "play":
        series(sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 3600)
    else:
        import tables

        tables.summary(sys.argv[2])

import json
import os
import statistics

import runs

MARKS = [25, 50, 100, 200, 400, 800, 1600, 3200, 6400]
SOUND = ["mass_conserved", "members_conserved", "site_comes_back"]
CHECKED_SOUND = ["members_agree", "tracking_complete"]


def missed(report, series_name):
    wanted = SOUND + (CHECKED_SOUND if series_name.startswith("checked") else [])
    found = [key for key in wanted if report.get(key) is not True]
    return found + (["notes_matched"] if report.get("notes_matched") != report.get("notes_returned") else [])


class Runs:
    def __init__(self, folder, ask):
        self.ask, self.folder = ask, folder
        self.whole, self.cut, self.notes, self.finished, self.examined, self.failing = [], [], [], [], [], []
        out, made = folder.out, folder.made
        gated = runs.gate(out, ask, made)
        if gated:
            self.notes.append(f"not asked for, {gated}")
        wanted = runs.numbers_of(out, ask, made)
        for number in range(1, (runs.REPEATS if ask.repeat else 1) + 1):
            plays, faults = runs.plays_of(out, ask, number, made)
            absent = f"run {number} is missing"
            self.notes += [fault for fault in faults if fault != absent or (number in wanted and not gated)]
            for report, note, label in plays:
                if any(key in report for key in SOUND):
                    self.examined.append(report)
                    wrong = missed(report, ask.series)
                    self.failing += [f"{label}: {', '.join(wrong)}"] if wrong else []
                if not runs.why(report, note):
                    self.finished.append(report)
            used = [] if gated else plays[:1]
            for report, note, label in plays[len(used) :]:
                self.notes.append(f"{label} not used: {runs.why(report, note) or 'finished'}, load {runs.load_of(note):.1f}")
            for play in used:
                (self.cut if runs.why(play[0], play[1]) else self.whole).append(play)
        self.cut.sort(key=runs.rank)
        for at, (report, note, label) in enumerate(self.cut):
            left = f" not used: {runs.why(report, note)}, load {runs.load_of(note):.1f}"
            self.notes.append(label + (left if at or self.whole else f": {runs.why(report, note)}"))
        quiet = [play for play in self.whole if not runs.busy(play[1])]
        if ask.timed and quiet and len(quiet) < len(self.whole):
            left = [label for _, note, label in self.whole if runs.busy(note)]
            self.notes.append(f"{', '.join(left)} busy, not used")
            self.whole = quiet

    def used(self):
        return self.whole or [play for play in self.cut[:1] if play[0].get("ticks")]

    def reports(self):
        return [report for report, _, _ in self.used()]

    def short(self):
        return not self.whole and bool(self.used())

    def marks(self):
        text = ""
        for report, note, _ in [] if self.whole else self.cut[:1]:
            text += " (stopped)" if report and note["exit"] == 0 else " (crashed)"
        text += " (failed check)" if self.folder.failed(self.ask) else ""
        if self.ask.timed and any(runs.busy(note) for _, note, _ in self.used()):
            text += " (busy)"
        return text

    def name(self):
        return self.ask.store + self.marks()

    def load(self):
        return f"{max(runs.load_of(note) for _, note, _ in self.used()):.1f}" if self.used() else ""

    def state(self):
        return "; ".join(self.notes)

    def values(self, key):
        return [report.get(key) for report in self.reports()]

    def middle(self, key, digits=1):
        return show(middle(self.values(key)), digits)

    def part_of(self, key, digits=3):
        return show(middle([report["parts"].get(key) for report in self.reports()]), digits)

    def a_site(self, key):
        return show(middle([report.get(key) for report in self.reports() if report["sites_turned"]]), 3)


def middle(values):
    values = [value for value in values if value is not None]
    return statistics.median(values) if values else None


def show(value, digits=1):
    if value is None:
        return ""
    if abs(value) >= 1000:
        return f"{value:,.0f}"
    return f"{value:.{digits}f}"


def spread(values, digits):
    values = [value for value in values if value is not None]
    if not values:
        return ""
    if len(values) == 1:
        return show(values[0], digits)
    return f"{show(statistics.median(values), digits)} ({show(min(values), digits)} to {show(max(values), digits)})"


def table(headings, rows):
    print("| " + " | ".join(headings) + " |")
    print("| " + " | ".join("---" for _ in headings) + " |")
    for row in rows:
        print("| " + " | ".join(row) + " |")


def by_mark(played, columns, key, digits):
    marks = [{mark["tick"]: mark.get(key) for mark in report.get("marks", [])} for report in played.reports()]
    cells = [show(middle([found.get(tick) for found in marks]), digits) for tick in columns]
    last = played.reports()[0].get("marks", [])[-1:] if played.short() else []
    at_stop = [f"{show(mark.get(key), digits)} at tick {mark['tick']}" for mark in last if mark["tick"] not in columns]
    return cells + ["".join(at_stop)]


def native_rows(folder, pack, count, columns):
    times, churn, heap_marks, time_marks = [], [], [], []
    for store in runs.STORES:
        played = folder.runs(runs.ask_for("native", pack, store, count))
        got = played.reports()
        if not got:
            times.append([played.name(), "", "", "", "", "", "", "0", "", played.state()])
            churn.append([played.name()] + [""] * 8)
            heap_marks.append([played.name()] + [""] * (len(columns) + 2))
            time_marks.append([played.name()] + [""] * (len(columns) + 1))
            continue
        slowest = [value for value in played.values("store_milliseconds_slowest_tick") if value is not None]
        times.append(
            [
                played.name(),
                played.middle("ticks", 0),
                spread(played.values("store_milliseconds_mean"), 2),
                played.middle("store_milliseconds_a_tick", 2),
                played.middle("store_milliseconds_first_quarter", 2),
                played.middle("store_milliseconds_last_quarter", 2),
                show(max(slowest, default=None), 2),
                str(len(got)),
                played.load(),
                played.state(),
            ]
        )
        churn.append(
            [
                played.name(),
                played.middle("spawns_a_second", 0),
                played.middle("folds_a_second", 0),
                played.middle("kind_changes_a_second", 0),
                played.middle("relation_changes_a_second", 0),
                played.a_site("collect_site_milliseconds"),
                played.a_site("realize_site_milliseconds"),
                played.part_of("track"),
                played.part_of("tidy"),
            ]
        )
        start = show(middle(played.values("heap_bytes_an_individual_at_start")), 0)
        heap_marks.append([played.name(), start] + by_mark(played, columns, "heap_bytes_an_individual", 0))
        time_marks.append([played.name()] + by_mark(played, columns, "store_milliseconds", 2))
    return times, churn, heap_marks, time_marks


def script_rows(folder, pack, count):
    rows = []
    for store in runs.STORES:
        played = folder.runs(runs.ask_for("scripted", pack, store, count))
        got = played.reports()
        if not got:
            rows.append([played.name(), "", "", "", "", "0", "", played.state()])
            continue
        fills = [report["parts"]["scripted_gather"] + report["parts"]["scripted_scatter"] for report in got]
        rows.append(
            [
                played.name(),
                played.middle("ticks", 0),
                spread(played.values("store_milliseconds_mean"), 2),
                spread(fills, 2),
                played.middle("script_milliseconds_a_tick", 2),
                str(len(got)),
                played.load(),
                played.state(),
            ]
        )
    return rows


def time_tables(folder, pack, size):
    count = size["individuals"]
    ticks, warm = size["native"]
    columns = [mark for mark in MARKS if mark < ticks] + [ticks]
    times, churn, heap_marks, time_marks = native_rows(folder, pack, count, columns)
    print(f"\n### {pack}, {count:,} individuals\n")
    print(
        f"Native rules, {ticks} measured ticks asked after {warm} of warm-up. A cell is the median of the runs used; the mean also gives the "
        "least and most; the slowest tick is the slowest in any run used; the quarters are of the ticks played; Load is the highest read "
        "before or after any run used:\n"
    )
    table(
        ["Store", "Ticks", "Mean store ms a tick", "Median", "First quarter", "Last quarter", "Slowest tick", "Runs used", "Load", "Notes"],
        times,
    )
    print("\nChurn and upkeep in those runs, medians of the runs used; a site's cells are blank where no site turned:\n")
    table(
        ["Store", "Spawns a second", "Folds a second", "Kind changes a second", "Relation changes a second", "Collect a site, ms", "Realize a site, ms", "Read changes, ms a tick", "Tidy, ms a tick"],
        churn,
    )
    print("\nHeap bytes an individual in those runs, by measured ticks played (warm-up not counted), medians of the runs used:\n")
    table(["Store", "0"] + [str(tick) for tick in columns] + ["At the stop"], heap_marks)
    print("\nMedian store ms a tick in those runs, over the measured ticks since the store's mark before, medians of the runs used:\n")
    table(["Store"] + [str(tick) for tick in columns] + ["At the stop"], time_marks)
    asked_ticks, warm = size["scripted"]
    print(f"\nTen of the thirty processes in Lua, {asked_ticks} measured ticks asked after {warm} of warm-up, medians of the runs used with least and most:\n")
    table(
        ["Store", "Ticks", "Mean store ms a tick", "Of which filling and taking back batches", "Lua machine, ms a tick", "Runs used", "Load", "Notes"],
        script_rows(folder, pack, count),
    )


def groups():
    seen = []
    for ask in runs.asked():
        group = (ask.series, ask.pack, ask.count, ask.ticks)
        if group not in seen:
            seen.append(group)
    return seen


def agreement(folder):
    print("\n### Whether the stores did the same work\n")
    print(
        "Digests are compared between every finished report of this binary, pack and settings, for every store: busy runs, earlier "
        "plays of a replayed run, and runs the times do not use. Checks are read from every such report and from stopped ones that got "
        "past populating.\n"
    )
    for series_name, pack, count, ticks in groups():
        checked = series_name.startswith("checked")
        digests, failing, other, pairs = {}, [], [], {}
        compared, examined = 0, 0
        for store in runs.STORES:
            played = folder.runs(runs.ask_for(series_name, pack, store, count))
            if played.state():
                other.append(f"{store}: {played.state()}")
            for report in played.finished:
                digests.setdefault((report["ticks"], report["outcome_digest"], report.get("state_digest", "")), set()).add(store)
            compared += bool(played.finished)
            examined += bool(played.examined)
            failing += [f"{store} {entry}" for entry in played.failing]
            for report in played.finished[:1] if checked else []:
                pair = (round(report["tracked_a_tick"], 1), round(report.get("differing_a_tick", -1.0), 1))
                pairs.setdefault(pair, []).append(store)
        line = f"- {series_name}, {pack}, {count:,}, {ticks} ticks asked: {compared} of {len(runs.STORES)} stores finished, "
        line += "nothing to compare" if compared < 2 and len(digests) < 2 else f"{len(digests)} distinct digest(s) among them"
        if len(digests) > 1:
            line += " (" + "; ".join(f"{digest[1]} {digest[2]} after {digest[0]} ticks from {', '.join(sorted(stores))}" for digest, stores in digests.items()) + ")"
        if examined:
            line += f"; checks read from {examined} stores, failing: {'; '.join(failing) or 'none'}"
        else:
            line += "; no checks read"
        line += f"; notes: {'; '.join(other) or 'none'}"
        print(line)
        for (tracked_keys, differing), stores in sorted(pairs.items()):
            print(f"  - tracked {tracked_keys:,.1f} a tick against {differing:,.1f} differing: {', '.join(stores)}")


def tracked(folder):
    count = runs.TRACKED_RUN["individuals"]
    if not any(size["individuals"] == count for size in runs.SIZES):
        return
    for label, kind in runs.TRACKED.items():
        print(f"\n### Tracking {kind}, {count:,} individuals, native rules, {runs.TRACKED_RUN['ticks']} measured ticks asked, one run each\n")
        rows = []
        for pack in runs.PACKS:
            for store in runs.STORES:
                played = folder.runs(runs.ask_for(f"{label}-tracked", pack, store, count))
                if not played.reports():
                    rows.append([pack, played.name(), "", "", "", "", "", "", played.state()])
                    continue
                rows.append(
                    [
                        pack,
                        played.name(),
                        played.middle("ticks", 0),
                        played.middle("store_milliseconds_mean", 2),
                        played.part_of("track"),
                        played.part_of("tidy"),
                        played.middle("tracked_a_tick", 1),
                        played.load(),
                        played.state(),
                    ]
                )
        table(["Pack", "Store", "Ticks", "Mean store ms a tick", "Read changes, ms a tick", "Tidy, ms a tick", "Tracked a tick", "Load", "Notes"], rows)


def shape(folder):
    print("\n### The run's shape, from paged's native run\n")
    for pack in runs.PACKS:
        for size in runs.SIZES:
            count = size["individuals"]
            played = folder.runs(runs.ask_for("native", pack, "paged", count))
            if not played.reports():
                print(f"- {pack}, {count:,}{played.marks()}: {played.state()}")
                continue
            report = played.reports()[0]
            shares = ", ".join(f"{share['declared']:.2f}: {share['held_at_start']:.3f} then {share['held_at_end']:.3f}" for share in report["shares"])
            idle = [step["name"] for step in report["steps"] if step["rows_a_tick"] == 0]
            print(
                f"- {pack}, {count:,}, {report['ticks']} ticks{played.marks()}: "
                f"distinct kind sets {report['kind_sets_at_start']:,} then {report['kind_sets_at_end']:,}; "
                f"kinds an individual {report['kinds_mean_at_start']:.2f} then {report['kinds_mean_at_end']:.2f} "
                f"(least {report['kinds_least_at_end']}, most {report['kinds_most_at_end']}); carried {report['carried_at_start']:,} then {report['carried_at_end']:,}; "
                f"sites turned {report['sites_turned']:,}; notes returned {report['notes_returned']:,}; "
                f"share held by declared share: {shares}; processes with no rows: {', '.join(idle) or 'none'}"
            )


class Folder:
    def __init__(self, out, made):
        self.out, self.made, self.kept = out, made, {}

    def runs(self, ask):
        key = (ask.series, ask.pack, ask.store, ask.count)
        if key not in self.kept:
            self.kept[key] = Runs(self, ask)
        return self.kept[key]

    def failed(self, ask):
        return any(self.runs(other).failing for other in runs.asks_beside(ask))


def summary(out):
    path = os.path.join(out, "made_of.json")
    try:
        made = json.load(open(path))
        sound = isinstance(made["binary"], str) and isinstance(made["packs"], dict) and all(pack in made["packs"] for pack in runs.PACKS)
    except (OSError, ValueError, KeyError, TypeError):
        sound = False
    if not sound:
        print("No readable made_of.json in the folder: nothing says which binary and packs its reports must come from.")
        return
    folder = Folder(out, made)
    print(
        f"Binary {made['binary'][:16]}. A store marked (busy) was timed with the one-minute load above {runs.QUIET_LOAD:.0f} before or after the run. "
        "A store marked (stopped) shows the measured ticks played before a limit, if any; the limit's note counts warm-up ticks too. "
        "(crashed) is a run that exited with an error or printed nothing. (failed check) is a store with a failing check in any report "
        "for that pack and size. Notes name every report of the runs the series asks about that the row does not use, and every run "
        "asked for that is missing."
    )
    for pack in runs.PACKS:
        for size in runs.SIZES:
            time_tables(folder, pack, size)
    tracked(folder)
    agreement(folder)
    shape(folder)

"""Command line for questkit."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path


def _triage(args) -> int:
    from .bundle import Bundle
    from .triage import triage

    bundle = Bundle.resolve(args.bundle)
    text = triage(bundle, timeline_items=args.timeline)
    if args.write:
        out = bundle.path / "TRIAGE.md"
        out.write_text(text)
        print(f"Wrote {out}")
    else:
        sys.stdout.write(text)
    return 0


def _fixture(args) -> int:
    from . import fixtures
    from .recording import Recordings

    if args.chronofoil:
        return _fixture_chronofoil(args)
    if not args.recording:
        print("Give a Recorder export (--recording) or Chronofoil captures (--chronofoil)")
        return 1
    if not args.dumps:
        print("Give kawari-questdump's output folder (--dumps)")
        return 1
    recordings = Recordings.open(args.recording)
    quests = recordings.quest_ids if args.quests == ["all"] else [int(q) for q in args.quests]
    status = 0
    for quest in quests:
        dump = fixtures.load_dump(Path(args.dumps), quest)
        if dump is None:
            print(f"{quest}: no dump in {args.dumps} (kawari-questdump dump {quest})")
            status = 1
            continue
        fixture = fixtures.build(quest, recordings, dump, source=args.source or "")
        path = fixtures.fixture_path(quest)
        if path.exists() and not args.force:
            print(f"{quest}: {path} exists, --force to replace it")
            continue
        fixtures.save(fixture, path)
        todo = sum(1 for step in fixture["steps"] if "todo" in step)
        print(f"{quest}: wrote {path} ({len(fixture['steps'])} steps{f', {todo} to fill in' if todo else ''})")
    return status


def _fixture_chronofoil(args) -> int:
    """Fixtures from Chronofoil captures: every talk with its scenes and effects (see fixtures.build_from_chronofoil.)"""
    from . import chronofoil, chronofoil_quest, fixtures
    from .recording import Recordings

    captures = chronofoil.find_captures(args.chronofoil)
    if args.capture != "all":
        captures = [captures[int(n)] for n in args.capture.split(",")]
    if not captures:
        print("No Chronofoil captures found")
        return 1
    if args.quests == ["all"]:
        print("Name the quests: a Chronofoil capture holds every quest the session touched")
        return 1
    quests = [int(q) for q in args.quests]
    tables = chronofoil.load_opcodes()
    flows = chronofoil_quest.quest_events(captures, tables, quests)
    bases = chronofoil_quest.object_bases(captures, tables)
    if args.recording:
        for layout, base in Recordings.open(args.recording).layout_bases().items():
            bases.setdefault(layout, base)
    for layout, base in fixtures.fixture_layout_bases().items():
        bases.setdefault(layout, base)
    if args.dumps:
        for layout, base in fixtures.dump_layout_bases(Path(args.dumps)).items():
            bases.setdefault(layout, base)
    dates = sorted({c.start.date().isoformat() for c in captures if c.start})
    status = 0
    for quest in quests:
        path = fixtures.fixture_path(quest)
        previous = fixtures.load(path) if path.exists() else None
        dump = fixtures.load_dump(Path(args.dumps), quest) if args.dumps else None
        if dump is None and previous is not None:
            # No dump: the existing fixture has the parameters.
            dump = {"script": previous.get("script", ""),
                    "params": [{"name": k, "value": v} for k, v in previous.get("params", {}).items()]}
        if dump is None:
            print(f"{quest}: no dump in {args.dumps} (kawari-questdump dump {quest}) and no fixture yet")
            status = 1
            continue
        if not flows.get(quest):
            print(f"{quest}: not in these captures")
            status = 1
            continue
        source = args.source or (previous or {}).get("source", "")
        note = f"scenes and effects from Bob's Chronofoil capture of {', '.join(dates)}"
        # --source names the capture itself (someone else's, say): don't credit Bob's.
        if not args.source and note not in source:
            source = f"{source}; {note}" if source else note
        fixture = fixtures.build_from_chronofoil(quest, flows[quest], dump, bases, source, previous)
        if path.exists() and not args.force:
            print(f"{quest}: {path} exists, --force to replace it")
            continue
        fixtures.save(fixture, path)
        todo = [step["todo"] for step in fixture["steps"] if "todo" in step]
        print(f"{quest}: wrote {path} ({len(fixture['steps'])} steps{f', {len(todo)} to fill in' if todo else ''})")
        for text in todo:
            print(f"    todo: {text}")
    return status


def _replay(args) -> int:
    from .replay import format_results, run_all

    quests = [int(q) for q in args.quests] if args.quests else None
    results = run_all(quests)
    print(format_results(results, verbose=args.verbose))
    return 0 if results and all(r.ok for r in results) else 1


def _compare(args) -> int:
    from . import capture
    from .bundle import Bundle
    from .compare import compare
    from .recording import Recordings

    files = []
    for source in args.capture:
        path = Path(source)
        if path.is_dir():
            bundle = Bundle.resolve(path)
            files.extend(bundle.capture_files())
        else:
            files.append(path)
    if not files:
        print("No packet captures found.")
        return 1
    packets = capture.load_many(files)
    recordings = Recordings.open(args.recording)
    quests = [int(q) for q in args.quests] if args.quests else None
    same, text = compare(packets, recordings, quests, args.actor)
    sys.stdout.write(text)
    return 0 if same else 1


def _scaffold(args) -> int:
    from . import fixtures, scaffold
    from .recording import Recordings
    from .replay import format_results, run

    dumps = Path(args.dumps)
    dump = fixtures.load_dump(dumps, args.quest)
    if dump is None:
        print(f"No dump of quest {args.quest} in {dumps}: kawari-questdump dump {args.quest}")
        return 1
    if args.fixture:
        fixture = fixtures.load(Path(args.fixture))
    elif args.recording:
        fixture = fixtures.build(args.quest, Recordings.open(args.recording), dump, source=args.source or "")
    elif fixtures.fixture_path(args.quest).exists():
        fixture = fixtures.load(fixtures.fixture_path(args.quest))
    else:
        print("Give a --recording (or a --fixture) to scaffold from.")
        return 1
    todo = [s for s in fixture["steps"] if "todo" in s]
    if todo:
        path = fixtures.save(fixture, Path(args.out_fixture) if args.out_fixture else None)
        print(f"The recording doesn't say what {len(todo)} step(s) were; fill them in in {path} and run again "
              f"with --fixture {path}.")
        return 1
    text, draft = scaffold.scaffold(args.quest, dumps, fixture)
    out = Path(args.out) if args.out else scaffold.default_path(dump)
    if out.exists() and not args.force:
        print(f"{out} exists; --force to replace it, or --out somewhere else.")
        return 1
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text)
    print(f"Wrote {out}")
    fixture_out = Path(args.out_fixture) if args.out_fixture else fixtures.fixture_path(args.quest)
    if not fixture_out.exists() or args.force:
        fixtures.save(fixture, fixture_out)
        print(f"Wrote {fixture_out}")
    guessed = [s for s in draft.steps if s.scene_guessed]
    if guessed:
        print(f"{len(guessed)} scene(s) guessed (TODO in the script): steps "
              + ", ".join(str(s.index + 1) for s in guessed))
    result = run(fixture, out)
    print(format_results([result], verbose=args.verbose))
    return 0 if result.ok else 1


def _transcribe(args) -> int:
    from . import fixtures, scaffold, transcribe
    from .replay import format_results, run

    dumps = Path(args.dumps)
    dump = fixtures.load_dump(dumps, args.quest)
    if dump is None:
        print(f"No dump of quest {args.quest} in {dumps}: kawari-questdump dump {args.quest}")
        return 1
    paths = [Path(p) for p in args.fixture] if args.fixture else \
        [p for p in fixtures.all_fixtures() if p.stem.split("-")[0] == str(args.quest)]
    if not paths:
        print(f"No fixtures of quest {args.quest}: questkit fixture {args.quest} --chronofoil <capture>")
        return 1
    source = args.source or " and ".join(
        f"{fixtures.load(p).get('source') or 'a capture'} (fixture tools/questkit/fixtures/{p.name})" for p in paths)
    text, draft = transcribe.transcribe(args.quest, dumps, paths, source)
    out = Path(args.out) if args.out else scaffold.default_path(dump)
    if out.exists() and not args.force:
        print(f"{out} exists; --force to replace it, or --out somewhere else.")
        return 1
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text)
    print(f"Wrote {out} ({len(draft.handlers)} steps{f', {len(draft.todo)} TODO' if draft.todo else ''})")
    results = [run(fixtures.load(p), out) for p in paths]
    print(format_results(results, verbose=args.verbose))
    return 0 if all(r.ok for r in results) else 1


def _questionable(args) -> int:
    from . import questionable
    if args.hints:
        print("\n".join(questionable.retail_hints(args.checkout, args.hints)))
        return 0
    result = questionable.check(args.checkout, args.quest or None, Path(args.dumps) if args.dumps else None)
    text = questionable.report(result, args.all)
    if args.out:
        Path(args.out).write_text(text, encoding="utf-8")
        print(f"{len(result['findings'])} findings in {len({f.quest for f in result['findings']})} quests; "
              f"{len(result['checked'])} checked by target, {len(result['unchecked'])} by sequence only, "
              f"{len(result['no_path'])} without a path: {args.out}")
    else:
        print(text)
    return 0


def _autoduty(args) -> int:
    from . import autoduty
    if args.draft:
        text = autoduty.draft(args.checkout, args.draft)
    else:
        text = autoduty.report(autoduty.check(args.checkout, args.territory or None))
    if args.out:
        Path(args.out).write_text(text, encoding="utf-8")
        print(f"written: {args.out}")
    else:
        print(text)
    return 0


def _fishing(args) -> int:
    from . import fishing_data
    made = fishing_data.build(args.autohook)
    print(f"{made['spots']} fishing spots, {made['fish']} fish: {fishing_data.OUT}")
    return 0


def _sources(args) -> int:
    """Boss Mod's and cactbot's duties: the extracts, the audit of the fork's duties, a draft of a new one."""
    from . import repo
    from . import duty_sources, public_sources

    if args.build:
        made = public_sources.build(args.bossmod, args.cactbot)
        print(f"Wrote {public_sources.DATA}: {made}")
        return 0
    public = public_sources.Public()
    if not public.modules:
        print("No extracts: questkit sources --build --bossmod <checkout> --cactbot <checkout>")
        return 1
    if args.server_data:
        path = repo.ROOT / "resources" / "data" / "public_action_areas.json"
        data = duty_sources.server_data(public)
        path.write_text(json.dumps(data, indent=1) + "\n", encoding="utf-8")
        print(f"Wrote {path}: {len(data['cone_angles'])} cones, {len(data['donut_holes'])} rings")
        return 0
    if args.audit:
        text = duty_sources.audit(repo.ROOT, public)
        if args.out:
            Path(args.out).write_text(text, encoding="utf-8")
            print(f"Wrote {args.out}")
        else:
            print(text)
        return 0
    if args.duty is not None:
        captured = None
        if args.captures:
            from . import chronofoil, ledger

            tables = chronofoil.load_opcodes()
            captures = chronofoil.find_captures(args.captures)
            captured = duty_sources.capture_facts(((c, ledger.cached(c, tables)) for c in captures), args.duty)
        files = duty_sources.draft(args.duty, args.territory, public, captured)
        if args.out:
            out = Path(args.out)
            out.mkdir(parents=True, exist_ok=True)
            for name, text in files.items():
                (out / name).write_text(text, encoding="utf-8")
            print(f"Wrote {len(files)} files to {out}")
        else:
            print(files["README.md"])
        return 0
    if args.action is not None:
        for module, action in public.by_action.get(args.action, []):
            print(module["path"], json.dumps(action, sort_keys=True))
        return 0
    duties = sorted({m["group_id"] for m in public.modules if m.get("group_type") == "CFC" and "group_id" in m})
    print(f"Boss Mod: {len(public.modules)} modules, {len(duties)} duties (ContentFinderCondition), "
          f"{len(public.by_action)} actions, {len(public.cone_angles())} cones with a checked angle.")
    print(f"cactbot: {len(public.timelines)} timelines, {len({t['territory'] for t in public.timelines})} territories.")
    return 0


def _rotation(args) -> int:
    """A party bot's rotation against a dummy, by running its real scripts."""
    from . import rotation_sim

    if rotation_sim.lua54 is None:
        print("Needs lupa: pip install lupa")
        return 1
    if args.check:
        problems = rotation_sim.check()
        for problem in problems:
            print(problem)
        print(f"rotations: {'ok' if not problems else f'{len(problems)} problems'}")
        return 1 if problems else 0
    if args.classjob is None or args.level is None:
        print("questkit rotation <classjob> <level> [targets], or --check")
        return 1
    print(rotation_sim.report(args.classjob, args.level, args.targets, args.seconds))
    if args.against:
        # Retail's uses a minute for the job and band (`questkit chronofoil <captures> --uses --out uses.json`).
        from . import ledger_facts

        retail = json.loads(Path(args.against).read_text(encoding="utf-8"))
        job = ledger_facts.JOBS.get(args.classjob, str(args.classjob))
        entry = retail.get(f"{job}:{ledger_facts.band(args.level)}")
        if not entry or not entry["per_minute"]:
            print(f"  retail: nothing for {job} at {ledger_facts.band(args.level)}")
            return 0
        run = rotation_sim.simulate(args.classjob, args.level, args.seconds, args.targets)
        minutes = args.seconds / 60
        print(f"  against retail ({entry['actors']} players, {entry['combat_seconds']} s in combat"
              + (", thin" if entry["thin"] else "") + "): action, the bot's uses a minute, retail's")
        for action in sorted(set(map(int, entry["per_minute"])) | set(run["uses"]),
                             key=lambda a: -entry["per_minute"].get(str(a), 0)):
            print(f"    {action}: {run['uses'].get(action, 0) / minutes:.1f}, {entry['per_minute'].get(str(action), 0):g}")
    return 0


def _lua_syntax(args) -> int:
    """Compiles every Lua script (without running it) with Lua 5.4, the version the server embeds."""
    from . import repo
    from .harness import LuaRuntime

    if LuaRuntime is None:
        print("Needs lupa: pip install lupa")
        return 1
    lua = LuaRuntime()
    compile_source = lua.eval("function(source, name) local f, err = load(source, name, 't'); return err end")
    root = Path(args.path) if args.path else repo.SCRIPTS
    failures = 0
    count = 0
    for path in sorted(root.rglob("*.lua")):
        count += 1
        error = compile_source(path.read_text(errors="replace"), "@" + str(path.relative_to(repo.ROOT)))
        if error:
            failures += 1
            print(error)
    print(f"{count - failures} of {count} Lua scripts compile")
    return 1 if failures else 0


def _battle(args) -> int:
    from . import battle

    runs = battle.load_runs(args.recording)
    if args.where:
        needle = args.where.lower()
        runs = [r for r in runs if needle in f"{r.get('Zone', '')} {r.get('Content', '')} {r.get('TerritoryId', '')}".lower()]
    if not runs:
        print("No battles found (Recorder 2.4 or later records them, inside duties and quest battles)")
        return 1
    if args.list:
        for n, run in enumerate(runs):
            label = f" [{run['_label']}]" if run.get("_label") else ""
            print(f"{n}: {run.get('Start', '')} {run.get('Zone', '')} {run.get('Content', '')}{label} "
                  f"({len(run.get('Actors') or {})} actors, {len(run.get('Actions') or [])} actions) {run.get('_source', '')}")
        return 0
    if args.which == "all":
        chosen = runs
    else:
        chosen = [runs[int(n)] for n in args.which.split(",")]
    parts = []
    if len(chosen) > 1:
        summary = battle.across(chosen)
        if summary:
            parts.append(summary)
    if not args.summary_only or not parts:
        parts += [battle.report(run, npc_filter=args.npc) for run in chosen]
    text = "\n\n".join(parts)
    if args.out:
        Path(args.out).write_text(text + "\n")
        print(f"Wrote {args.out}")
    else:
        print(text)
    return 0


def _fields(args) -> int:
    from . import fields

    retail, used = fields.retail_stats(args.retail, all_versions=args.all_versions)
    if not used:
        print("No Chronofoil captures of Kawari's game version found (--all-versions takes any)")
        return 1
    kawari, files = fields.kawari_stats(args.kawari)
    if not files:
        print("No Kawari captures found")
        return 1
    text = (f"# What retail sends that Kawari doesn't\n\nRetail: {len(used)} captures ({', '.join(used)}). "
            f"Kawari: {files} captures.\n\n"
            + fields.report(retail, kawari, args.share, args.min_count,
                            set(args.packets.split(",")) if args.packets else None))
    if args.out:
        Path(args.out).write_text(text)
        print(f"Wrote {args.out}")
    else:
        print(text)
    return 0


def _chronofoil(args) -> int:
    from . import chronofoil

    if args.save_opcodes:
        version = chronofoil.save_current_opcodes()
        print(f"Saved Kawari's opcodes for {version} to {chronofoil.OPCODES_FILE}")
        if not args.captures:
            return 0
    if not args.captures:
        print("Give a Chronofoil folder, captures (.cfcap/.ccfcap) or unfinished capture folders")
        return 1
    captures = chronofoil.find_captures(args.captures)
    if not captures:
        print("No Chronofoil captures found")
        return 1
    tables = chronofoil.load_opcodes()
    if args.spawns:
        from . import chronofoil_spawns

        registry = chronofoil_spawns.collect(captures, tables)
        out = chronofoil_spawns.save(registry)
        print(f"{sum(len(v) for v in registry.values())} battle NPCs in {len(registry)} territories merged into {out}")
        return 0
    if args.spots:
        from . import chronofoil_spots

        seen = []
        for capture in captures:
            seen += chronofoil_spots.observe(capture, tables)
        text, problems = chronofoil_spots.report(seen)
        print(text or "No casting enemies in these captures' duties")
        for problem in problems:
            print("MISSING " + problem)
        print(f"{len(seen)} casting enemies, {len(problems)} whose timeline doesn't fight from where retail's did")
        return 1 if problems else 0
    if args.layers:
        from . import chronofoil_layers

        seen = []
        for capture in captures:
            seen += chronofoil_layers.observe(capture, tables)
        print(chronofoil_layers.report(seen) or "No layer filter keys in these captures")
        if args.save:
            kept = chronofoil_layers.merge(chronofoil_layers.load(), seen)
            chronofoil_layers.save(kept)
            print(f"{len(kept)} observations in {chronofoil_layers.OBSERVATIONS}")
        problems = chronofoil_layers.check(seen)
        for problem in problems:
            print("MISSING " + problem)
        print(f"{len(seen)} keys named, {len(problems)} the table (resources/data/layer_filters.json) doesn't give")
        # The quests retail finished together, which the keys' quests often are (chronofoil_layers.finished_together.)
        together = []
        for capture in captures:
            together += chronofoil_layers.finished_together(capture, tables)
        if args.save:
            kept = chronofoil_layers.merge_together(chronofoil_layers.load_together(), together)
            chronofoil_layers.save_together(kept)
            print(f"{len(kept)} sets of quests finished together in {chronofoil_layers.TOGETHER}")
        unfinished = chronofoil_layers.check_together(together)
        for problem in unfinished:
            print("MISSING " + problem)
        print(f"{len(together)} sets of quests finished together, {len(unfinished)} the server wouldn't finish so")
        problems = problems + unfinished
        # And the duties' entrances: the circle the server has to know and the facing (chronofoil_entrances.py.)
        from . import chronofoil_entrances

        entries = []
        for capture in captures:
            entries += chronofoil_entrances.observe(capture, tables)
        print(chronofoil_entrances.report(entries) or "No duty entries in these captures")
        if args.save:
            kept = chronofoil_entrances.merge(chronofoil_entrances.load(), entries)
            chronofoil_entrances.save(kept)
            chronofoil_entrances.save_spots(kept)
            print(f"{len(kept)} duty entries in {chronofoil_entrances.OBSERVATIONS}")
        missing = chronofoil_entrances.check(entries)
        for problem in missing:
            print("MISSING " + problem)
        print(f"{len(entries)} duty entries, {len(missing)} the server doesn't come in as retail did")
        return 1 if problems or missing else 0
    fact = next((name for name in ("coverage", "uses", "statuses", "gauges", "actions", "controls", "registry", "areas")
                 if getattr(args, name)), None)
    if fact or args.ledger:
        import json

        from . import ledger, ledger_facts, repo

        numbers = range(len(captures)) if args.which == "all" else [int(n) for n in args.which.split(",")]
        folder = Path(args.ledgers) if args.ledgers else None
        if args.ledger:
            # One capture's ledger as a file (its cached one is made on the way.)
            import gzip

            count = 0
            with gzip.open(args.ledger, "wt") as f:
                for n in numbers:
                    for event in ledger.cached(captures[n], tables, folder):
                        f.write(json.dumps(event, separators=(",", ":")) + "\n")
                        count += 1
            print(f"Wrote {count} events to {args.ledger}")
            return 0
        ledgers = ((captures[n], ledger.cached(captures[n], tables, folder)) for n in numbers)
        make, text = ledger_facts.TABLES[fact]
        table = make(ledgers, repo.ROOT, args.sapphire) if fact == "controls" else make(ledgers)
        if args.out:
            Path(args.out).write_text(json.dumps(table, indent=1) + "\n", encoding="utf-8")
            print(f"Wrote {args.out}")
        elif fact == "uses":
            print(text(table, args.job))
        elif fact == "statuses":
            print(text(table, "npc" if args.npcs else "player"))
        elif fact == "controls":
            print(text(table, not args.all))
        elif fact == "actions":
            print(text(table, not args.all))
        else:
            print(text(table))
        return 0
    if args.hits:
        from . import chronofoil_hits

        numbers = range(len(captures)) if args.which == "all" else [int(n) for n in args.which.split(",")]
        count = chronofoil_hits.write([captures[n] for n in numbers], tables, args.hits)
        print(f"Wrote {count} of the players' own hits and heals to {args.hits}")
        return 0
    if args.stationary:
        from . import chronofoil_dropin

        dropins = chronofoil_dropin.field_dropins(repo.ROOT / "resources" / "dropins")
        by_zone = chronofoil_dropin.sightings_by_zone(captures, tables, set().union(*dropins.values()))
        for path, territories in dropins.items():
            seen = {layout: s for territory in territories for layout, s in by_zone.get(territory, {}).items()}
            text, gained, lost = chronofoil_dropin.restate(path.read_text(), seen)
            path.write_text(text)
            print(f"{path.name}: {gained} spots stand still that wandered, {lost} wander that stood still")
        return 0
    if args.fates:
        from . import chronofoil_fates

        made = chronofoil_fates.read(captures, tables)
        chronofoil_fates.write(made)
        for territory, zone in made["zones"].items():
            print(f"{territory}: {len(zone['groups'])} groups, {sum(len(g['fates']) for g in zone['groups'])} FATEs, "
                  f"watched {zone['watched_minutes']} minutes")
        print(f"Wrote {chronofoil_fates.TABLE}")
        return 0
    if args.dropin is not None:
        from . import chronofoil_dropin

        if not args.appends:
            print("--dropin needs --appends: the LGB the drop-in adds to (TerritoryType's Bg folder + planmap.lgb)")
            return 1
        numbers = range(len(captures)) if args.which == "all" else [int(n) for n in args.which.split(",")]
        if args.fate is not None:
            seen = chronofoil_dropin.sightings([captures[n] for n in numbers], tables, args.dropin)
            layer, spread = chronofoil_dropin.fate_layer(seen, args.fate, args.dropin)
            out = args.out or f"dropin-fate-{args.fate}.json"
            chronofoil_dropin.write({"appends": args.appends, "layers": [layer]}, out)
            for (layout, base), (times, far) in spread.items():
                print(f"layout {layout} BNpcBase {base}: seen to come {times} times, {far:.1f} yalms from the middle at most")
            print(f"Wrote {out}")
            return 0
        if args.gathering:
            points = chronofoil_dropin.gathering_points([captures[n] for n in numbers], tables, args.dropin)
            dropin, skipped = chronofoil_dropin.build_gathering(points, args.appends, territory=args.dropin)
            out = args.out or f"dropin-gathering-{args.dropin}.json"
            chronofoil_dropin.write(dropin, out)
            objects = dropin["layers"][0]["objects"]
            print(f"Wrote {len(objects)} gathering point positions "
                  f"({len({o['data']['base_id'] for o in objects})} points) to {out}; left out: {skipped or 'nothing'}")
            return 0
        seen = chronofoil_dropin.sightings([captures[n] for n in numbers], tables, args.dropin)
        dropin, skipped = chronofoil_dropin.build(seen, args.appends, exclude_bases=set(args.exclude_base),
                                                  one_spot=set(args.one_spot), territory=args.dropin)
        out = args.out or f"dropin-{args.dropin}.json"
        chronofoil_dropin.write(dropin, out)
        objects = dropin["layers"][0]["objects"]
        print(f"Wrote {len(objects)} battle NPCs ({sum(o['data']['hostile'] for o in objects)} hostile, "
              f"{sum(bool(o['data'].get('stationary')) for o in objects)} stationary, "
              f"{sum('character_data_flags' in o['data'] for o in objects)} guards) to {out}; "
              f"left out: {skipped or 'nothing'}")
        # Hunt marks are level 50 in zones far below that; their spawns are conditional (S ranks: --exclude-base) or
        # move between spots (A and B ranks: --one-spot).
        high = {}
        for o in objects:
            if o["data"]["level"] >= 50 and "character_data_flags" not in o["data"]:
                high.setdefault(o["data"]["base_id"], []).append(o["data"]["hp"])
        for base, hps in sorted(high.items()):
            print(f"  level 50+: base {base}, {len(hps)} spot(s), HP {max(hps)}: a hunt mark?")
        return 0
    if args.quest:
        from . import chronofoil_quest

        numbers = range(len(captures)) if args.which == "all" else [int(n) for n in args.which.split(",")]
        quests = [int(q) for q in args.quest.split(",")]
        flows = chronofoil_quest.quest_events([captures[n] for n in numbers], tables, quests)
        for quest in quests:
            events = flows.get(quest, [])
            print(f"## Quest {quest}: {len(events)} events")
            if events:
                print(chronofoil_quest.describe(events))
        return 0 if flows else 1
    if args.battle:
        import gzip
        import json

        from . import battle, chronofoil_battle

        number, _, visit = args.battle.partition(".")
        capture = captures[int(number)]
        chosen = chronofoil.summarize(capture, tables).visits[int(visit)]
        run = chronofoil_battle.run_from_visit(capture, tables, chosen)
        out = args.out or f"chronofoil-{capture.id[:8]}-{visit}.json.gz"
        if out.endswith(".md"):
            Path(out).write_text(battle.report(run) + "\n")
        else:
            Path(out).write_bytes(gzip.compress(json.dumps(run).encode()))
        print(f"Wrote {out} ({len(run['Actors'])} actors, {len(run['Actions'])} actions); "
              f"read it with: questkit battle {out}" if not out.endswith(".md") else f"Wrote {out}")
        return 0
    if args.export:
        number, _, visit = args.export.partition(".")
        capture = captures[int(number)]
        summary = chronofoil.summarize(capture, tables)
        chosen = summary.visits[int(visit)]
        out = args.out or f"chronofoil-{capture.id[:8]}-{visit}.jsonl.gz"
        written = chronofoil.export(capture, tables, chosen, out)
        print(f"Wrote {written} packets to {out}")
        return 0
    numbers = list(range(len(captures))) if args.which == "all" else [int(n) for n in args.which.split(",")]
    summaries = [chronofoil.summarize(captures[n], tables) for n in numbers]
    text = chronofoil.index_report(summaries, chronofoil.load_names(args.names), duties_only=args.duties,
                                   min_minutes=args.min_minutes, numbers=numbers)
    if args.out:
        Path(args.out).write_text(text)
        print(f"Wrote {args.out}")
    else:
        print(text)
    return 0


def _battle_sim(args) -> int:
    from . import battle_sim

    if args.make is not None:
        import gzip
        import json

        if not args.run_file:
            print("--make needs --run: a battle run (questkit chronofoil --battle N.V --out run.json.gz)")
            return 1
        raw = Path(args.run_file).read_bytes()
        run = json.loads(gzip.decompress(raw) if raw[:2] == b"\x1f\x8b" else raw)
        fixture = battle_sim.fixture_from_run(run, args.make, args.source or run.get("Source", ""),
                                              args.positions)
        path = battle_sim.BATTLES / f"{args.make}{'-' + args.name if args.name else ''}.json"
        if path.exists() and not args.force:
            print(f"{path} exists, --force to replace it")
            return 1
        battle_sim.save(fixture, path)
        print(f"Wrote {path}: {len(fixture['npcs'])} NPCs, {len(fixture['events'])} events")
        return 0
    numbers = [int(n) for n in args.battles] if args.battles else None
    results = battle_sim.run_all(numbers)
    print(battle_sim.format_results(results, verbose=args.verbose))
    return 0 if results and all(r.ok for r in results) else 1


def _idle_walks(args) -> int:
    from . import idle_walks, repo
    from .chronofoil import find_captures, load_opcodes

    tables = load_opcodes()
    seen: dict[int, list[dict]] = {}
    for capture in find_captures(args.captures):
        for layout, sightings in idle_walks.read(capture, tables, args.territory).items():
            seen.setdefault(layout, []).extend(sightings)
    wander, paths = idle_walks.settle(seen)
    print(f"{args.territory}: of {len(seen)} spots, {len(wander)} wander ({sum(home is not None for _, home in wander.values())} "
          f"with their home known) and {len(paths)} go round a path")
    for layout, path in sorted(paths.items()):
        around = sum(idle_walks._flat(a, b) for a, b in zip(path, path[1:] + path[:1]))
        print(f"  {layout}: {around:.1f} yalms round, {len(path)} points")
    for dropin in idle_walks.dropins(repo.ROOT / "resources" / "dropins", args.territory) if args.write else []:
        text = dropin.read_text(encoding="utf-8")
        new, done = idle_walks.write(text, args.territory, wander, paths, open_world=args.open_world)
        if new != text:
            dropin.write_text(new, encoding="utf-8")
        print(f"  {dropin.name}: {done['wanders']} wander, {done['homes']} homes moved, {done['patrols']} patrols")
    return 0


def _npc_audit(args) -> int:
    from . import npc_audit, repo
    from .chronofoil import find_captures, load_opcodes

    tables = load_opcodes()
    territory = args.territory
    if args.captures:
        facts: dict = {}
        sources, scenes = [], []
        for capture in find_captures(args.captures):
            npc_audit.merge(facts, npc_audit.read_visits(capture, tables, territory))
            scenes += [s for s in npc_audit.read_scenes(capture, tables, territory) if s not in scenes]
            sources.append(capture.id[:8])
        if not facts:
            print(f"No visits of territory {territory} in those captures")
            return 1
        print(f"Wrote {npc_audit.save_facts(territory, facts, sources, scenes)}: {len(facts)} BNpcBases from "
              f"{', '.join(sources)}")
    stored = npc_audit.load_facts(territory)
    if stored is None:
        print(f"No facts for territory {territory}: give its retail captures first")
        return 1
    if args.aims:
        print(f"cast_aims.json: {npc_audit.write_aims(stored)} changed")
    if args.write:
        changed = npc_audit.write_timelines(territory, stored)
        print(f"Timelines written from retail's facts: {', '.join(changed) or 'none'}")
    script = repo.SCRIPTS / "content" / args.script if args.script else None
    findings = npc_audit.audit_timelines(territory, stored, str(script) if script else None)
    findings += [f"aim {f}" for f in npc_audit.audit_aims(stored)]
    for run in args.runs or []:
        ours = npc_audit.merge({}, npc_audit.read_visits(npc_audit.open_any(run), tables, territory))
        findings += [f"run {Path(run).name}: {f}" for f in npc_audit.audit_run(territory, ours, stored)]
    new, gone = npc_audit.report(findings, territory)
    for finding in findings:
        print(("  known  " if finding not in new else "  ") + finding)
    for finding in gone:
        print(f"  no longer found (take it out of npc_audit_known.json): {finding}")
    print(f"{len(new)} new, {len(findings) - len(new)} known")
    return 1 if new else 0


def _duty_sim(args) -> int:
    from . import duty_sim

    if args.make:
        import gzip

        if not args.run_file:
            print("--make needs --run: a battle run of the duty's visit (questkit chronofoil --battle N.V --out "
                  "run.json.gz)")
            return 1
        raw = Path(args.run_file).read_bytes()
        run = json.loads(gzip.decompress(raw) if raw[:2] == b"\x1f\x8b" else raw)
        fixture = duty_sim.fixture_from_run(run, args.make, args.source or run.get("Source", ""))
        capture = (run.get("Source", "").split() + ["", ""])[1][:8]
        path = duty_sim.DUTIES / f"{fixture['duty']}-{args.name or capture or 'run'}.json"
        if path.exists() and not args.force:
            print(f"{path} exists, --force to replace it")
            return 1
        duty_sim.save(fixture, path)
        print(f"Wrote {path}: {len(fixture['npcs'])} NPCs, {len(fixture['events'])} events, "
              f"{len(fixture['wipes'])} wipes")
        return 0
    results = duty_sim.run_all([int(n) for n in args.duties] if args.duties else None)
    if args.update_known:
        if args.duties:
            print("--update-known writes the whole list: run it without picking duties")
            return 1
        print(f"Wrote {duty_sim.KNOWN}: {duty_sim.save_known(results)} problems")
        return 0
    known = duty_sim.load_known()
    print(duty_sim.format_results(results, verbose=args.verbose, known=known))
    changes, _ = duty_sim.against_known(results, known)
    for change in changes:
        print(change)
    return 0 if results and not changes else 1


def _clientcheck(args) -> int:
    from . import clientcheck

    checks, missing = clientcheck.collect(Path(args.dumps))
    if not checks and not missing:
        print(f"No client scripts in {args.dumps} for the server's scripts: run kawari-questdump scripts custom "
              f"--server resources/scripts --out {args.dumps} (and opening, or dump for quests)")
        return 1
    text = clientcheck.report(checks, missing, show_all=args.all)
    if args.out:
        Path(args.out).write_text(text)
        print(f"Wrote {args.out}: {len(checks)} scripts, {sum(c.issues for c in checks)} need a look")
    else:
        print(text, end="")
    return 0


def _travel(args) -> int:
    from . import travel

    roots = [Path(d) for d in args.dumps] or [travel.DUMPS]
    result = travel.build(roots)
    for kind in ("inferred", "unknown", "questions") + (("silent",) if args.silent else ()):
        for line in result[kind]:
            print(f"{kind}: {line}")
    print(f"{len(result['silent'])} talks the client offers go unanswered by their scripts (--silent lists them; "
          "questkit sidetalk gives them their lines)")
    rides = sum(len(e["scenes"]) for entries in result["quests"].values() for e in entries)
    if args.check:
        import json
        current = json.loads(travel.OUT.read_text()) if travel.OUT.exists() else {}
        if current != result["quests"]:
            print("quest_travel.json isn't what the dumps give: run questkit travel")
            return 1
        print(f"quest_travel.json: ok ({rides} rides)")
        return 0
    out = travel.save(result)
    print(f"{rides} rides for {len(result['quests'])} quests written to {out}")
    return 0


def _sidetalk(args) -> int:
    import json

    from . import sidetalk, travel

    roots = [Path(d) for d in args.dumps] or [travel.DUMPS]
    result = sidetalk.build(roots)
    quests = sidetalk.merged(result)
    known = set(json.loads(sidetalk.KNOWN.read_text())) if sidetalk.KNOWN.exists() else set()
    new = [line for line in result["left"] if line not in known]
    for line in (result["left"] if args.left else new):
        print(f"by hand: {line}")
    print(f"{result['given']} lines given to talks the scripts leave unanswered, {result['nothing']} NPCs with "
          f"nothing to say ({result['by_hand']} of both read by hand, {sidetalk.HAND.name}), "
          f"{len(result['left'])} talks left ({len(new)} not in {sidetalk.KNOWN.name}; --left lists them all)")
    if result["undumped"]:
        print(f"no quest.json in the dumps of quests {result['undumped']}")
    if args.check:
        current = json.loads(sidetalk.OUT.read_text()) if sidetalk.OUT.exists() else {}
        problems = sidetalk.played_problems()
        for line in problems:
            print(f"not played: {line}")
        if current != quests:
            print("quest_side_talks.json isn't what the dumps give: run questkit sidetalk")
        if new:
            print("talks the client offers have no answer: write them in the quest's script (or, for what really "
                  "can't be told yet, questkit sidetalk --update-known)")
        return 1 if problems or current != quests or new else 0
    out = sidetalk.save(quests)
    if args.update_known:
        kept = {line for line in known if int(line.split()[1].rstrip(":")) not in
                {quest for quest, *_ in result["talks"]}}
        sidetalk.KNOWN.write_text(json.dumps(sorted(kept | set(result["left"]), key=sidetalk.left_order),
                                             indent=1) + "\n")
    lines = sum(len(e["scenes"]) for entries in quests.values() for e in entries)
    print(f"{lines} lines for {len(quests)} quests written to {out}")
    problems = sidetalk.played_problems()
    for line in problems:
        print(f"not played: {line}")
    return 1 if problems else 0


def _contract(args) -> int:
    from . import contract
    contract.write(args.kind, lambda line: sys.stdout.write(line + "\n"), args.only or None, args.one_each)
    return 0


def _lint(args) -> int:
    from . import lint

    if args.fix_spawns:
        for file, count in lint.fix_spawns().items():
            print(f"resources/dropins/{file}: {count} battle NPCs set to retail's spawn")
    report = lint.run()
    print(lint.format_report(report))
    return 0 if report.ok else 1


def _triggers(args) -> int:
    from . import triggers

    print(triggers.report(triggers.compare(args.runs, args.boss)))
    return 0


def _rates(args) -> int:
    from . import rotation_rates

    rates = rotation_rates.compare()
    if args.fix:
        for change in rotation_rates.fix(rates, when=args.when):
            print(change)
        rates = rotation_rates.compare()
    print(rotation_rates.report(rates, everything=args.all))
    return 0 if not any(rate.problems for rate in rates) else 1


def _landings(args) -> int:
    from . import landings

    found = landings.read([Path(path) for path in args.captures])
    print(f"{len(found)} actions; usually {landings.usual(found)} s (on oneself, on others)")
    if args.save:
        print(landings.write(found))
    return 0


def _potencies(args) -> int:
    from . import potencies

    lines = potencies.compare(Path(args.tooltips), Path(args.actions), Path(args.traits), set(args.job))
    print("\n".join(lines) or "Every script has its tooltip's potencies at every level")
    return 0


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(prog="questkit", description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)

    p = commands.add_parser("triage", help="summarize a diagnostics bundle")
    p.add_argument("bundle", help="a bundle folder, or a kawari-diagnostics checkout (uses latest.txt)")
    p.add_argument("--timeline", type=int, default=60, help="how many quest/event packets to list per player")
    p.add_argument("--write", action="store_true", help="write TRIAGE.md into the bundle instead of printing")
    p.set_defaults(run=_triage)

    p = commands.add_parser("fixture", help="make replay fixtures from Chronofoil captures or a Kawari Recorder "
                                            "export, and quest dumps")
    p.add_argument("quests", nargs="+", help="quest numbers, or all (Recorder exports only)")
    p.add_argument("--chronofoil", action="append",
                   help="Chronofoil captures (a folder, captures or capture folders): fixtures with every talk, "
                        "scene and effect; repeatable")
    p.add_argument("--capture", default="all", help="with --chronofoil: which captures, by number (e.g. 3,4,5)")
    p.add_argument("--recording", action="append",
                   help="a Recorder export (zip or unpacked folder); repeat for several. With --chronofoil, only "
                        "for the base IDs of the NPCs talked to")
    p.add_argument("--dumps", help="kawari-questdump's output folder (quest-dumps); with --chronofoil, an existing "
                                   "fixture's parameters do without")
    p.add_argument("--source", help="where the recording came from, kept in the fixture")
    p.add_argument("--force", action="store_true", help="replace existing fixtures")
    p.set_defaults(run=_fixture)

    p = commands.add_parser("replay", help="run the quest scripts against their fixtures (what retail did)")
    p.add_argument("quests", nargs="*", help="only these quests")
    p.add_argument("-v", "--verbose", action="store_true", help="show every step")
    p.set_defaults(run=_replay)

    p = commands.add_parser("compare", help="compare a quest in a Kawari capture with the same quest on retail")
    p.add_argument("--capture", action="append", required=True,
                   help="a capture (.jsonl or .jsonl.gz), a bundle folder or a kawari-diagnostics checkout; repeatable")
    p.add_argument("--recording", action="append", required=True, help="a Recorder export (zip or folder); repeatable")
    p.add_argument("--actor", type=int, help="only this player (actor ID) in the capture")
    p.add_argument("quests", nargs="*", help="only these quests (default: every quest in both)")
    p.set_defaults(run=_compare)

    p = commands.add_parser("scaffold", help="draft a quest script from its dump and what retail did")
    p.add_argument("quest", type=int)
    p.add_argument("--dumps", required=True, help="kawari-questdump's output folder (quest-dumps)")
    p.add_argument("--recording", action="append", help="a Recorder export (zip or folder); repeatable")
    p.add_argument("--fixture", help="scaffold from this fixture instead of a recording")
    p.add_argument("--source", help="where the recording came from, kept in the fixture")
    p.add_argument("--out", help="where to write the script (default: its place in resources/scripts)")
    p.add_argument("--out-fixture", help="where to write the fixture (default: tools/questkit/fixtures)")
    p.add_argument("--force", action="store_true", help="replace an existing script/fixture")
    p.add_argument("-v", "--verbose", action="store_true", help="show every step of the check")
    p.set_defaults(run=_scaffold)

    p = commands.add_parser("transcribe", help="a quest script that does what retail did, from Chronofoil fixtures")
    p.add_argument("quest", type=int)
    p.add_argument("--dumps", required=True, help="kawari-questdump's output folder (quest-dumps)")
    p.add_argument("--fixture", action="append",
                   help="a fixture to follow; repeatable (default: every fixture of the quest)")
    p.add_argument("--source", help="what the header says it was checked against (default: the fixtures)")
    p.add_argument("--out", help="where to write the script (default: its place in resources/scripts)")
    p.add_argument("--force", action="store_true", help="replace an existing script")
    p.add_argument("-v", "--verbose", action="store_true", help="show every step of the check")
    p.set_defaults(run=_transcribe)

    p = commands.add_parser("battle", help="what recorded duties or quest battles show: waves, targeting, heals")
    p.add_argument("recording", nargs="+",
                   help="Recorder exports (zip), the Recorder's battles folder, battle files (.json.gz) or a battles.json")
    p.add_argument("--list", action="store_true", help="list the battles found")
    p.add_argument("--where", help="only battles whose zone, content or territory contains this")
    p.add_argument("--run", dest="which", default="-1",
                   help="which battles: indexes from --list (e.g. 3 or 2,5,7), default the last; 'all' for every one")
    p.add_argument("--summary-only", action="store_true",
                   help="with several runs of the same battle, only the totals across them")
    p.add_argument("--npc", help="only NPCs whose name or layout ID contains this")
    p.add_argument("--out", help="write the report to this file")
    p.set_defaults(run=_battle)

    p = commands.add_parser("triggers", help="is each of a boss's events set off by its clock or its health? (across "
                                             "retail runs' exports)")
    p.add_argument("runs", nargs="+", help="run exports (questkit chronofoil <capture> --battle <visit> --out …)")
    p.add_argument("--boss", type=int, required=True, help="the boss's BNpcBase")
    p.set_defaults(run=_triggers)

    p = commands.add_parser("rates", help="how often enemies' rotations would cast each action against how often "
                                          "retail's did, in every duty fixture")
    p.add_argument("--all", action="store_true", help="every entry, not only those that differ")
    p.add_argument("--fix", action="store_true", help="give each that differs retail's `every`, `not_before` and "
                                                     "`chance` in its timeline")
    p.add_argument("--when", default="", help="the date to note in the comments --fix writes")
    p.set_defaults(run=_rates)

    p = commands.add_parser("potencies", help="the action scripts' potencies against the game's tooltips, at every "
                                              "level")
    p.add_argument("--tooltips", required=True, help="the ActionTransient sheet as CSV, its text with the level "
                                                     "conditions (the Chinese or Korean client's); game text, kept out "
                                                     "of the repository")
    p.add_argument("--actions", required=True, help="the Action sheet as CSV")
    p.add_argument("--traits", required=True, help="the Trait sheet as CSV")
    p.add_argument("--job", type=int, action="append", default=[], help="only this ClassJob (again for more)")
    p.set_defaults(run=_potencies)

    p = commands.add_parser("landings", help="how long after its effect each action's results land, in Chronofoil "
                                             "captures")
    p.add_argument("captures", nargs="+", help="captures (.cfcap) or folders of them: every one there is, as --save "
                                               "writes the table anew")
    p.add_argument("--save", action="store_true", help="write resources/data/action_landings.json")
    p.set_defaults(run=_landings)

    p = commands.add_parser("chronofoil", help="what's in Chronofoil captures (retail sessions): zones, duties, fights")
    p.add_argument("captures", nargs="*",
                   help="a Chronofoil folder, captures (.cfcap, .ccfcap) or unfinished capture folders")
    p.add_argument("--duties", action="store_true", help="only duties (content finder conditions)")
    p.add_argument("--min-minutes", type=float, default=0, help="leave out visits shorter than this")
    p.add_argument("--capture", dest="which", default="all",
                   help="which captures, by their number in the index (e.g. 3 or 2,5); default all")
    p.add_argument("--names", help="a JSON file of territory and duty names from the game data (never committed)")
    p.add_argument("--export", metavar="N.V",
                   help="write visit V of capture N (numbers from the index) as a Kawari packet capture")
    p.add_argument("--battle", metavar="N.V",
                   help="turn visit V of capture N into a battle run for `questkit battle` (or a report, with --out x.md)")
    p.add_argument("--quest", metavar="Q[,Q]",
                   help="what these quests did: talks, scenes (flags, yield or return, results), updates, notices, "
                        "zone changes and unlocks")
    p.add_argument("--dropin", metavar="TERRITORY", type=int,
                   help="write the territory's battle NPCs (every spawn seen) as a drop-in; needs --appends")
    p.add_argument("--stationary", action="store_true",
                   help="write which spots of the open world's drop-ins stand still anew; give it every capture")
    p.add_argument("--fates", action="store_true",
                   help="write which of each zone's FATEs take turns, and the FATEs that don't run the usual 900 s, anew "
                        "(resources/data/fate_groups.json); give it every capture")
    p.add_argument("--fate", type=int,
                   help="with --dropin: this FATE's NPCs instead of the zone's own, as the layer its script brings out")
    p.add_argument("--gathering", action="store_true",
                   help="with --dropin: the territory's gathering points instead of its battle NPCs")
    p.add_argument("--appends", help="the drop-in's LGB, e.g. bg/ffxiv/wil_w1/fld/w1f2/level/planmap.lgb")
    p.add_argument("--hits", metavar="OUT.jsonl.gz",
                   help="every hit and heal the capturing player dealt, with their class, level, stats, weapon and "
                        "statuses and the target's level (numbers only), for fitting the damage formula")
    p.add_argument("--exclude-base", type=int, action="append", default=[],
                   help="leave out this BNpcBase (repeatable)")
    p.add_argument("--one-spot", type=int, action="append", default=[],
                   help="keep only one spawn point of this BNpcBase, e.g. a hunt mark (repeatable)")
    p.add_argument("--layers", action="store_true",
                   help="every layer filter key the server named (ZoneInit, ActorSetPos) with the quests then, "
                        "checked against resources/data/layer_filters.json, the quests finished together (against "
                        "quests_finished_with.json), and every duty entry (where, which way, "
                        "the entrance circle), checked against ENTRANCE_CIRCLE_IDS and entrance_facing.json; fails "
                        "where the server would do otherwise")
    p.add_argument("--spots", action="store_true",
                   help="which duty enemies walked to a spot and fought from it on retail (the Magitek Vanguard F-1 "
                        "its arena's middle), checked against their timelines' fights_from; fails where one is missing")
    p.add_argument("--save", action="store_true",
                   help="with --layers: keep the observations (numbers only, layer_keys.json, finished_together.json and "
                        "entrances.json) for the test suite's check")
    p.add_argument("--coverage", action="store_true",
                   help="how much of the captures the opcode tables name, by game version")
    p.add_argument("--uses", action="store_true",
                   help="per job and level band, each action's uses a minute in combat (--job GLA for one)")
    p.add_argument("--statuses", action="store_true",
                   help="the statuses each action gives, with the durations seen (--npcs for enemies' actions)")
    p.add_argument("--gauges", action="store_true",
                   help="the capturing player's job gauge bytes by job: which move, and after which actions")
    p.add_argument("--actions", action="store_true",
                   help="per action the capturing player used: cast, animation lock, shortest gap, MP (--all: "
                        "everyone's)")
    p.add_argument("--controls", action="store_true",
                   help="the ActorControl and ClientTrigger categories Kawari has no name for (--all: every one)")
    p.add_argument("--areas", action="store_true",
                   help="enemies' cones as Boss Mod has them against who they hit in the captures")
    p.add_argument("--spawns", action="store_true",
                   help="each instanced territory's battle NPCs as retail spawned them, merged into "
                        "tools/questkit/retail_spawns.json (what `questkit lint` holds the quest battle drop-ins to)")
    p.add_argument("--registry", action="store_true",
                   help="each capture's version, date and visits, with the capturing player's job and level")
    p.add_argument("--sapphire", metavar="CommonActorControl.h",
                   help="with --controls: Sapphire's header, for what it calls each category")
    p.add_argument("--job", help="with --uses: only this job (its three letters)")
    p.add_argument("--npcs", action="store_true", help="with --statuses: enemies' actions instead of players'")
    p.add_argument("--all", action="store_true", help="with --actions or --controls: leave nothing out")
    p.add_argument("--ledger", metavar="OUT.jsonl.gz", help="write the captures' ledgers (typed events, numbers only)")
    p.add_argument("--ledgers", metavar="FOLDER",
                   help="where cached ledgers are kept (default: $QUESTKIT_LEDGERS or ~/.cache/questkit/ledgers)")
    p.add_argument("--out", help="where to write the index, the export, the battle, the drop-in or a fact table (JSON)")
    p.add_argument("--save-opcodes", action="store_true",
                   help="save Kawari's current opcodes for its game version (before merging a new patch)")
    p.set_defaults(run=_chronofoil)

    p = commands.add_parser("fields", help="what retail sends that Kawari doesn't: packets it never sends, and bytes "
                                           "retail fills in that Kawari always sends as zero")
    p.add_argument("--retail", nargs="+", required=True, help="Chronofoil captures or folders")
    p.add_argument("--kawari", nargs="+", required=True,
                   help="Kawari packet captures (.jsonl, .jsonl.gz) or folders of them, e.g. bundles")
    p.add_argument("--share", type=float, default=0.1,
                   help="report bytes retail set in at least this share of its packets (default 0.1)")
    p.add_argument("--min-count", type=int, default=3, help="leave out packets retail sent fewer times than this")
    p.add_argument("--packets", help="only these packets (comma-separated names)")
    p.add_argument("--all-versions", action="store_true",
                   help="use captures of every game version (older layouts can differ)")
    p.add_argument("--out", help="write the report to this file")
    p.set_defaults(run=_fields)

    p = commands.add_parser("battle-sim", help="run quest battle scripts against what the same battles did on retail")
    p.add_argument("battles", nargs="*", help="only these quest battles")
    p.add_argument("-v", "--verbose", action="store_true", help="every matched event and its timing")
    p.add_argument("--make", type=int, metavar="QUEST_BATTLE", help="make this quest battle's fixture from --run")
    p.add_argument("--run", dest="run_file", help="a battle run (questkit chronofoil --battle N.V --out x.json.gz)")
    p.add_argument("--source", help="where the run came from, kept in the fixture")
    p.add_argument("--force", action="store_true", help="replace an existing fixture")
    p.add_argument("--positions", action="store_true",
                   help="with --make: keep where the player and the NPCs stood, for a script that waits for you to come")
    p.add_argument("--name", help="with --make: another run of a battle that has a fixture (<battle>-<name>.json)")
    p.set_defaults(run=_battle_sim)

    p = commands.add_parser("idle-walks", help="who of a territory's enemies wanders and who goes round a path while "
                                               "nobody bothers them, from retail captures")
    p.add_argument("territory", type=int, help="the TerritoryType (Sastasha: 1036)")
    p.add_argument("captures", nargs="+", help="retail Chronofoil captures")
    p.add_argument("--write", action="store_true", help="put it into the territory's drop-in (`wanders`, `patrol` and "
                                                        "its `server_path`, a wanderer's home); review the diff")
    p.add_argument("--open-world", action="store_true", help="with --write: the homes and paths alone (the open "
                                                             "world's wander without being told)")
    p.set_defaults(run=_idle_walks)

    p = commands.add_parser("npc-audit", help="every NPC of a territory as retail's did it, packet by packet: its "
                                              "timelines, the actions' aims, and Kawari's own runs, held up to it")
    p.add_argument("territory", type=int, help="the TerritoryType (The Whorleater (Hard): 281)")
    p.add_argument("captures", nargs="*", help="retail Chronofoil captures: read them into data/npc_facts/<territory>"
                                               ".json first (all of them; numbers only)")
    p.add_argument("--run", dest="runs", action="append",
                   help="a Kawari server capture of a run there (the harness's zone-*.jsonl) to hold up to retail's "
                        "(repeatable)")
    p.add_argument("--script", help="the duty's script under resources/scripts/content/ (actions it uses)")
    p.add_argument("--aims", action="store_true", help="write retail's aims of the territory's actions into "
                                                       "resources/data/cast_aims.json")
    p.add_argument("--write", action="store_true", help="write what retail's facts settle into the timelines "
                                                        "(locks, fixed, the auto-attack clock); review the diff")
    p.set_defaults(run=_npc_audit)

    p = commands.add_parser("duty-sim", help="run dungeons' and trials' director scripts against what the same duties "
                                             "did on retail, and rehearse a wipe in every boss fight")
    p.add_argument("duties", nargs="*", help="only these duties (ContentFinderCondition)")
    p.add_argument("-v", "--verbose", action="store_true", help="every matched event and its timing")
    p.add_argument("--make", metavar="SCRIPT.lua", help="make a fixture from --run for this script of "
                                                        "resources/scripts/content/")
    p.add_argument("--run", dest="run_file", help="a battle run (questkit chronofoil --battle N.V --out x.json.gz)")
    p.add_argument("--name", help="the fixture's name after the duty's number (default: the capture's ID)")
    p.add_argument("--source", help="where the run came from, kept in the fixture")
    p.add_argument("--force", action="store_true", help="replace an existing fixture")
    p.add_argument("--update-known", action="store_true",
                   help="write what fails now to duties/known.json (after fixing something, or adding a fixture)")
    p.set_defaults(run=_duty_sim)

    p = commands.add_parser("clientcheck", help="check the server's event scripts against the client's (scenes, "
                                                "constants, parameters): kawari-questdump scripts' output")
    p.add_argument("dumps", help="kawari-questdump's output folder (scripts custom/opening, dump for quests)")
    p.add_argument("--out", help="write the report to this file (keep it out of the repository)")
    p.add_argument("--all", action="store_true", help="list every script checked, not just the ones with findings")
    p.set_defaults(run=_clientcheck)

    p = commands.add_parser("travel", help="the NPCs quests offer rides with, in every sequence the client offers "
                                           "them: writes resources/data/quest_travel.json and reports the questions "
                                           "with no known ride")
    p.add_argument("dumps", nargs="*", help="folders of kawari-questdump output (default: quest-dumps/)")
    p.add_argument("--check", action="store_true", help="fail if quest_travel.json isn't what the dumps give")
    p.add_argument("--silent", action="store_true",
                   help="also list every talk the client offers that the quest's script doesn't answer (probed with "
                        "the variables at zero: mostly NPCs' lines for each sequence)")
    p.set_defaults(run=_travel)

    p = commands.add_parser("sidetalk", help="what quests' NPCs say when talked to outside the quests' steps: writes "
                                             "resources/data/quest_side_talks.json for the talks the scripts leave "
                                             "unanswered, and reports the ones to write by hand")
    p.add_argument("dumps", nargs="*", help="folders of kawari-questdump output (default: quest-dumps/)")
    p.add_argument("--check", action="store_true",
                   help="fail if quest_side_talks.json isn't what the dumps give, a line doesn't play, or a talk is "
                        "left unanswered that the known list doesn't have")
    p.add_argument("--left", action="store_true", help="list every talk left to write by hand")
    p.add_argument("--update-known", action="store_true",
                   help="write the talks left by hand to the known list (for what can't be told yet)")
    p.set_defaults(run=_sidetalk)

    p = commands.add_parser("contract", help="every hook the simulators call on the scripts, as JSON lines: what the "
                                             "server's own tests call through its real objects (contract_tests.rs)")
    p.add_argument("kind", choices=("duties", "battles", "quests"))
    p.add_argument("only", nargs="*", type=int, help="only these duties, quest battles or quests")
    p.add_argument("--one-each", action="store_true", help="of the duties, one run of each script, the smallest")
    p.set_defaults(run=_contract)

    p = commands.add_parser("lint", help="find what fails silently in game: unscripted NPC actions, quest battle "
                                         "NPCs without timelines, checked scripts without fixtures, quest "
                                         "battle NPCs unlike retail's spawns")
    p.add_argument("--fix-spawns", action="store_true",
                   help="first write retail's spawns (tools/questkit/retail_spawns.json) into the quest battle "
                        "drop-in layers: BNpcBase, BNpcName, level, HP, character data and display flags, Mount")
    p.set_defaults(run=_lint)

    p = commands.add_parser("sources", help="what Boss Mod and cactbot know about duties: audit the fork's, draft a "
                                            "new one")
    p.add_argument("--build", action="store_true", help="make the extracts (questkit/data/public) from checkouts")
    p.add_argument("--bossmod", help="a checkout of github.com/awgil/ffxiv_bossmod (with --build)")
    p.add_argument("--cactbot", help="a checkout of github.com/OverlayPlugin/cactbot (with --build)")
    p.add_argument("--audit", action="store_true", help="the fork's timelines against Boss Mod's modules")
    p.add_argument("--server-data", action="store_true", help="write resources/data/public_action_areas.json (cone "
                                                              "angles and rings' holes the server falls back on)")
    p.add_argument("--duty", type=int, metavar="CFC", help="draft this duty's bosses (ContentFinderCondition row)")
    p.add_argument("--territory", type=int, help="with --duty: its territory, for cactbot's timing")
    p.add_argument("--captures", nargs="+", metavar="CAPTURES",
                   help="with --duty: Chronofoil captures or folders; what retail did in the duty fills the draft")
    p.add_argument("--action", type=int, help="what Boss Mod says about one action")
    p.add_argument("--out", help="where to write the audit (a file) or the draft (a folder)")
    p.set_defaults(run=_sources)

    p = commands.add_parser("questionable", help="the quest scripts against Questionable's quest paths (targets, "
                                                 "key items, sequences), or a quest's steps as hints")
    p.add_argument("checkout", help="a checkout of github.com/PunishXIV/Questionable (or its QuestPaths)")
    p.add_argument("--quest", type=int, nargs="+", help="only these quests")
    p.add_argument("--dumps", help="kawari-questdump's quest-dumps folder (default: the repository's, ignored by git)")
    p.add_argument("--hints", type=int, metavar="QUEST", help="a quest's steps from Questionable, numbers only")
    p.add_argument("--all", action="store_true", help="also list the scripts with no path")
    p.add_argument("--out", help="write the report to this file (keep it out of the repository)")
    p.set_defaults(run=_questionable)

    p = commands.add_parser("autoduty", help="the duty scripts against AutoDuty's duty paths (objects, keys), or a "
                                             "draft route for a duty not yet scripted")
    p.add_argument("checkout", help="a checkout of github.com/ffxivcode/AutoDuty (unlicensed: keep it and what this "
                                    "writes out of git)")
    p.add_argument("--territory", type=int, nargs="+", help="only these duties (TerritoryType)")
    p.add_argument("--draft", type=int, metavar="TERRITORY", help="a duty's route: objects, keys, bosses, coffers")
    p.add_argument("--out", help="write it to this file (outside the repository)")
    p.set_defaults(run=_autoduty)

    p = commands.add_parser("fishing", help="remake resources/data/fishing/fishing.json from AutoHook's fish data "
                                            "(BSD-3: spots' catches and bite times, each fish's tug, hookset, bait, "
                                            "hours and weather)")
    p.add_argument("autohook", help="a checkout of github.com/PunishXIV/AutoHook (its AutoHook/Data/FishData)")
    p.set_defaults(run=_fishing)

    p = commands.add_parser("rotation", help="run a party bot's rotation against a dummy with its real action scripts")
    p.add_argument("classjob", nargs="?", type=int, help="the ClassJob row (27 Summoner)")
    p.add_argument("level", nargs="?", type=int)
    p.add_argument("targets", nargs="?", type=int, default=1, help="how many enemies stand together (default 1)")
    p.add_argument("--seconds", type=float, default=180)
    p.add_argument("--check", action="store_true",
                   help="every rotation at every level band: script errors, and bots that stand idle")
    p.add_argument("--against", metavar="uses.json",
                   help="retail's uses a minute beside the bot's (from `chronofoil --uses --out`)")
    p.set_defaults(run=_rotation)

    p = commands.add_parser("lua-syntax", help="check that every Lua script compiles (Lua 5.4, like the server)")
    p.add_argument("path", nargs="?", help="a folder of scripts (default: resources/scripts)")
    p.set_defaults(run=_lua_syntax)

    args = parser.parse_args(argv)
    return args.run(args)

# herdr-lil-office

Rust TUI plugin for [herdr](https://herdr.dev) that shows an orchestrator agent and its spawned subagents as a lil pixel office.

## Build & Run

```bash
cargo build
cargo run                          # TUI, live (falls back to mock without ~/.claude/projects)
cargo run -- --mock                # scripted demo events
cargo run -- --headless --secs 10  # text event feed + roster dump; use this to verify data changes
```

No test suite yet. Verify data-layer changes with `--headless` against a live Claude session, UI changes with `--mock` in a real terminal.

## Architecture

```
src/
  main.rs     — arg parsing, Feed enum (Live/Mock), headless runner, TUI loop
  events.rs   — OfficeEvent enum + format_event (single source for ticker/headless text)
  watcher.rs  — the data spine: tails ~/.claude/projects transcripts into OfficeEvents
  herdr.rs    — second source: polls herdr's socket agent.list; non-claude agent panes → contractor events
  office.rs   — Office state: Worker roster, Job/ModelClass/WorkerState, staleness ticks
  mock.rs     — scripted demo feed for UI work without live data
  ui.rs       — office/roster screen dispatch and status bar
  scene/
    mod.rs    — tower composition, floor layout, focus/scroll, snapshots
    pixels.rs — half-block pixel buffer and PPM output
    map.rs    — floor strips, room sections, lobby + Juniper, palette, pixel font
    sprites.rs — worker and boss pixel sprites
    actors.rs — actor spawn/leave via the elevator, movement
```

## Key concepts

**Event spine**: everything flows `watcher/mock → Vec<OfficeEvent> → Office::apply`. New data sources emit events; the office never reads the filesystem itself. Keep it that way.

**Half-block scene — THE TOWER**: a 140×104 logical-pixel buffer rendered with `▀`, so each terminal cell carries a top pixel in its foreground and a bottom pixel in its background. The scene is a Tiny Tower cross-section: a decorative lobby at the bottom (doormat, plant, and Juniper the black dog on a deterministic walk/sleep cycle), then one 26px floor strip per live orchestrator session in first-seen order building upward, an elevator shaft on the left with the car at the focused floor, and night sky above the roof. Floors are procedural: the manager office is always present; LIBRARY / DEV / WEB / DOCS / BULLPEN sections materialize in job-first-seen order as that session's subagents take jobs, and vanish/re-pack when their last worker leaves (`Scene::sync_rooms` + `map::floor`). Workers enter and exit through the elevator; up to three floors render, ↑↓/kj scroll, `o` cycles focus, `--boss <prefix>` sets initial focus.

**Spawn signal**: a new `<proj>/<session>/subagents/agent-<id>.meta.json` is the spawn event (fields: `agentType`, `description`, `model`, `spawnDepth`). The parent transcript's `toolUseResult.agentId` is the completion signal. Metas whose `.jsonl` is older than `ACTIVE_WINDOW` (15 min) are marked known but never spawned — dead subagents from past runs stay out of the office.

**Tailing**: `Tail` tracks a byte offset per file, keeps partial-line remainders in `pending`, and on first sight starts at `len - 256KB` (skipping the first partial line via `fresh`). If a file shrinks, offset resets. Missing files return no lines — a Tail may be created before its file exists.

**Model detection**: last `message.model` seen in the session transcript wins (skip values starting with `<`). Subagent metas may omit `model` — the office inherits the parent's ModelClass at spawn time. Scale mapping (fable/mythos 1.7, opus 1.3, sonnet 1.0, haiku 0.8) mirrors the herdr-flock fork and feeds chunk-2 sprites.

**Job classification**: initial from agent type (`Explore`/`Plan` → Research), upgraded by observed tools in `Job::observe` — WebSearch/WebFetch → WebResearch (sticky), Edit/Write on `.md` → MdUpkeep, Grep/Glob/Read only lift Generic → Research.

**Staleness** (office.rs consts): Working → Idle after 60s quiet; subagent Idle → Done after 5 min (covers background agents whose completion we never see); Done workers leave the roster after 3 min; a session file untouched 15 min → SessionStale → orchestrator and its subagents removed.

**Ordering**: `Watcher::poll` runs session-file drains *before* `scan_subagents` so an orchestrator's `OrchestratorSeen` lands before its subagents' spawns — subagents inherit the parent model and group correctly.

## Roadmap notes

- Next: herdr socket (`agent.list` poll or `subscribe` — schema has `subscription_event` with `pane_*` EventKinds) to show codex/opencode/hermes panes as hard-hat contractors on the spawning session's floor (cwd + spawn-time heuristic).
- Later (accelerator basement returns): inner ring = local vllm liveness (Andrew's Qwen3-Coder inner loop); outer ring = cron cadence — his real outer loop is `*/30 * * * * … trading/forex/scripts/outer_loop_cron.sh` firing bounded `claude -p` check-ins, which appear as fresh session jsonls. Collision flash = new check-in session detected. Honor `OUTER_LOOP_PAUSED` sentinel + `cron.log` mtime as liveness signals; make paths configurable.
- Later: SQLite history like flock's graveyard ("alumni wall").
- Known gap: background subagents (`run_in_background: true`) have no `toolUseResult` completion in some flows — staleness handles them; a task-notification parse could tighten this.

## Conventions

- No comments unless the why is non-obvious
- Commits only when explicitly requested
- `format_event` is the single formatting path for both ticker and headless output — extend it when adding OfficeEvent variants

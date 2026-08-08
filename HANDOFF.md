# lil office — handoff

Context for a fresh session picking up this project. Read `CLAUDE.md`
(architecture + conventions) and `README.md` (status table + quickstart)
first; this file carries everything that lives outside the repo docs.
Last updated 2026-07-31.

## What this is

A herdr plugin that renders a Claude Code orchestrator session as a boss in a
pixel-art office ("The Atrium"): every subagent it spawns walks in the door,
takes the desk matching its job, works, and leaves. Loops render as a particle
accelerator sunk in the floor (chunk 4). Style: NimbleBit (Tiny Tower/Pocket
Planes) × Pokémon DS interiors. Approved visual mockup:
- artifact: https://claude.ai/code/artifact/a1e6ffa8-8a2f-47a3-9678-5d984c96c357 (draft C = the Atrium, enlarged 140×104 version)
- local copy: `design/layout-mockup.html` (open in a browser; draft C's drawC
  function is the tile-map source of truth — chunk 2 ported it to `src/scene/map.rs`)

## State (2026-07-31)

- **V2 pivot (2026-08-03 → prototype 2026-08-07):** the single-room Atrium is
  gone. The scene is now THE TOWER — a Tiny Tower cross-section, one floor per
  live orchestrator session (first-seen order, building upward), each floor
  procedural: manager office always present, then LIBRARY / DEV / WEB / DOCS /
  BULLPEN sections materialize and re-pack as that session's subagents take
  jobs. Ground floor is a decorative lobby with Juniper, a small black dog
  (walks ~20s, sleeps ~8s, deterministic). Elevator car marks the focused
  floor (`o` cycles, ↑↓/kj scroll, `--boss <prefix>` initial focus). Night
  sky above the roof. `Job::Coding` (Edit/Write on non-.md) is new; approved
  design deltas from draft A of `design/tower-drafts.html`: no accelerator
  basement (later), no freelancer floor.
- **Herdr-pane contractors (2026-08-08):** codex/opencode/etc. panes (NOT
  claude — transcripts cover those) appear as hard-hat `ext` workers with
  `Job::Coding` on a session's floor. Source: `src/herdr.rs` polls the
  socket's `agent.list` every 3s (env `HERDR_SOCKET_PATH`; absent → silent
  transcript-only). Association lives in `Office::match_pending_panes`:
  exact cwd match > ancestor/descendant path > most-recent-activity
  tiebreak; unmatched panes wait in `pending_panes` and retry; sticky once
  matched. Contractors idle at their desk between tasks (pane-gone = the
  only walk-out) and are exempt from transcript staleness. Room semantics
  settled with Andrew: LIBRARY = local reading (Explore/Grep/Read), globe
  desk = online research, DEV = code writing.
- Chunk 1 (data spine) 2026-07-23; chunk 2 (Atrium) 2026-07-26; chunk 3
  (animations/perf/fixes) 2026-07-31 — Atrium scene since replaced by the
  tower, but watcher, sprites, activity anims, and CLI flags all carried over.
- Plugin is installed (`herdr plugin link`, id `lil.office`) and `prefix+u` →
  `lil.office.open` is bound in `~/.config/herdr/config.toml`. Demo-crew smoke
  test passed 2026-07-31: spawns, desk assignment, and walkouts all correct in
  the live pane.
- Chunk 3 also landed two fixes found by the smoke test: tool detail is no
  longer truncated at the watcher (46-char cut lives in `format_event` now —
  long `.md` paths classify as MdUpkeep again), and `--boss <id-prefix>`
  selects the orchestrator for `--snapshot`/`--headless`/TUI startup (default
  is most-recently-active, which flaps when several sessions are live).
- The git repo has NO commits — everything is untracked by design. Andrew
  commits only when he explicitly asks. For diff review of agent work,
  `cp -r src Cargo.toml *.md <scratch>/before/` first, `diff -ru` after.
- Release binary builds clean; debug build costs ~7.5% of one core in the TUI,
  release ~0%. Plugin manifest (`herdr-plugin.toml`, id `lil.office`) builds
  release automatically on `herdr plugin link .`.
- Andrew's flock fork (sprite/style reference, same author conventions):
  `~/.config/herdr/plugins/github/flock.farm-2b3ae134c314`

## How Andrew works — REQUIRED workflow

1. **Claude does not write code.** Standing rule via the `codex` skill
   (`~/.claude/skills/codex/SKILL.md`): spec the change in a self-contained
   prompt file, have `codex exec -m gpt-5.6-sol --sandbox workspace-write`
   implement it, then review every hunk and verify yourself. Prose/markdown
   may be edited directly. Codex's sandbox works on this machine (a 2026-07-25
   bwrap failure was fixed 2026-07-26 — no bypass flags needed or wanted).
2. **Andrew likes watching codex run in a herdr tab**:
   `herdr tab create --workspace $HERDR_WORKSPACE_ID --cwd <repo> --label codex-<task> --no-focus`,
   launch `codex --sandbox workspace-write -m gpt-5.6-sol` interactively via
   `herdr pane run`, submit the task with another `pane run` — but wait until
   the TUI's input box has actually rendered (`herdr pane read` to check);
   text sent during startup is silently swallowed. Poll
   `herdr pane get <pane>` for `idle|done|blocked` (background bash loop).
3. **Verify visually, not by trust**: `cargo run -- --mock --snapshot out.ppm --at <secs>`
   renders the scene headlessly; upscale with PIL (`Image.NEAREST`, 5×) and
   look at it. Tower mock probes: `--at 5` one floor + library + Juniper
   walking; `--at 14` two floors, dev room + whiteboard, one worker
   mid-commute; `--at 20` library has despawned (procedural shrink) and
   Juniper sleeps; `--at 14` vs `--at 15` diffs activity frames. `--boss`
   now sets the FOCUSED floor (elevator car), not which graph renders —
   all live sessions render as floors.
   Data-spine changes: `cargo run -- --headless --secs 6` against live data.
   Review has caught real bugs every round (straight-line vs L-path ring
   crossing, z-order sort keys, slot coordinates vs furniture overlap) — read
   the diff like a stranger's PR.

## Next steps, in order

1. **Papercuts:** status bar prints the full focused-session UUID (short()
   it to 8 chars); a worker whose floor scrolls off-screen walks out through
   another floor's pixels (only visible with 4+ sessions); Edit-heavy workers
   flip MdUpkeep↔Coding rooms if they alternate .md and code edits (sticky
   tiebreak would fix).
   Hover tooltips (added 2026-08-07, flock-style): MouseEventKind::Moved →
   cell_to_scene_pixels mirrors PixelBuf::to_lines centering exactly — if
   to_lines' layout ever changes, change both. Tooltips: worker
   description|job|model, boss label|id8|model, "Juniper" for the dog.
   Hover can't be tested headlessly — verify by mousing over the pane.
2. **Chunk 4 — wire the accelerator** (the basement returns) to Andrew's real karpathy loop:
   - inner particle = local vllm (Qwen3-Coder) liveness/work,
   - outer particle = cron cadence: `*/30 * * * * … /home/andrew/Documents/trading/forex/scripts/outer_loop_cron.sh`
     (heartbeat; active runs fire bounded `claude -p` check-ins),
   - collision flash + check-in worker when a cron-spawned session's jsonl
     appears under `~/.claude/projects/-home-andrew-Documents-trading-forex/`,
   - respect `OUTER_LOOP_PAUSED` sentinel and `outer_loop/cron.log` mtime;
     make all paths configurable, detection stays in `watcher.rs` (event
     spine: emit new OfficeEvent variants, scene reads Office only).
3. **History + polish**: SQLite history ("alumni wall", mirror flock's
   `storage.rs`), evaluator/inspection-lab room type, multi-floor extras.

## Gotchas

- Ground truth for subagent detection: spawn a trivial Agent-tool subagent
  from a Claude session and inspect `~/.claude/projects/<proj>/<session>/subagents/`
  (`agent-<id>.meta.json` = spawn, parent `toolUseResult.agentId` = done).
- Background subagents may lack a `toolUseResult` — staleness in `office.rs`
  covers them.
- `herdr-lil-office --headless` piped into `head` panics with broken pipe on
  exit — harmless pipe artifact, not a bug.
- The scene shows ONE selected orchestrator's subagents; others are bosses in
  the status-bar count only until chunk 5.

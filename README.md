# lil office

A [herdr](https://herdr.dev) plugin that visualizes an orchestrator agent and the subagents it spawns as a lil pixel office. The orchestrator (a Fable or Opus session) is the boss in the corner office; every subagent it spawns walks in, takes the desk that matches its job, works, and leaves when its task completes. Recurring loops render as a mini particle accelerator.

Sibling of [herdr-flock](https://github.com/andrewromewo/herdr-flock) — same terminal, different metaphor: flock shows *panes as sheep*, lil office shows *one session's delegation tree as an office*.

## Status

| Chunk | | |
|---|---|---|
| 1 | Data spine — transcript watcher, event model, debug roster/ticker UI | ✅ |
| 2 | The office — top-down room render, boss + desk sprites, walk in/out | ✅ |
| 3 | Job animations — research / web / md-upkeep / generic desk activities | ⬜ |
| 4 | Particle accelerator — inner/outer loop rings, check-in collision flash | ⬜ |
| 5 | Multi-orchestrator, other agent CLIs via herdr, history, polish | ⬜ |

## Quickstart

```bash
cargo run                          # TUI, live data (falls back to mock without ~/.claude)
cargo run -- --mock                # TUI, scripted demo office
cargo run -- --headless --secs 10  # print the event feed as text, then a roster dump
cargo run -- --mock --snapshot office-snapshot.ppm --at 12  # render a PPM snapshot
```

As a herdr plugin (dev link):

```bash
cargo build --release
herdr plugin link .
herdr plugin pane open --plugin lil.office --entrypoint office --placement split --direction right --focus
```

## How it sees agents

No hooks, no config — it tails Claude Code's own records under `~/.claude/projects/`:

- **Orchestrators** — any session `.jsonl` modified in the last 15 minutes. Model and cwd read from the transcript lines; every `tool_use` block updates the boss's activity.
- **Subagent spawns** — a new `<session>/subagents/agent-<id>.meta.json` appearing *is* the spawn event; it carries the task description, agent type, model, and spawn depth.
- **Subagent activity** — the sibling `agent-<id>.jsonl` is tailed for `tool_use` blocks; observed tools classify the job (WebSearch/WebFetch → web desk, Edit/Write on `*.md` → whiteboard, Grep/Read → research, else generic desk).
- **Completion** — the parent transcript's `toolUseResult` with a matching `agentId`, with a staleness fallback.

## Job mapping

| Signal | Desk |
|---|---|
| orchestrator session | corner office (boss) |
| `Explore`/`Plan` agent type, or Grep/Glob/Read tools | research (filing cabinets) |
| WebSearch / WebFetch | web desk (globe) |
| Edit / Write on `.md` files | whiteboard / clipboard |
| anything else | generic desk |
| inner+outer loop | particle accelerator room (chunk 4) |

## The accelerator (chunk 4 design)

Two nested rings for the karpathy-loop setup:

- **Inner ring** — the small local model (vllm) grinding on inner-loop tasks; its particle circulates while the endpoint/process is alive.
- **Outer ring** — the cron schedule that checks in on the inner loop; one particle orbiting at the cron cadence (e.g. `*/30`).
- **Collision** — when the outer loop fires and a check-in Claude session spawns (a fresh session `.jsonl` from `claude -p`), the particles collide and flash, and a check-in worker appears in the office.

## Tech

Rust · ratatui 0.29 · crossterm 0.28 · serde_json · Linux/macOS

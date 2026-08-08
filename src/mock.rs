use std::time::Instant;

use crate::events::OfficeEvent;

pub struct MockFeed {
    start: Instant,
    sent: usize,
    script: Vec<(u64, OfficeEvent)>,
}

impl MockFeed {
    pub fn new() -> MockFeed {
        let s = |x: &str| x.to_string();
        let spawn =
            |at, id: &str, boss: &str, description: &str, agent_type: &str, model: &str| {
                (
                    at,
                    OfficeEvent::SubagentSpawned {
                        agent_id: s(id),
                        session_id: s(boss),
                        description: s(description),
                        agent_type: s(agent_type),
                        model: Some(s(model)),
                        depth: 1,
                    },
                )
            };
        let script = vec![
            (
                200,
                OfficeEvent::OrchestratorSeen {
                    session_id: s("mock-tower"),
                    cwd: s("/home/andrew/Documents/demos"),
                    model: Some(s("claude-fable-5")),
                },
            ),
            spawn(
                1200,
                "m-research",
                "mock-tower",
                "Survey the tower architecture",
                "Explore",
                "claude-sonnet-5",
            ),
            (
                2000,
                OfficeEvent::SubagentTool {
                    agent_id: s("m-research"),
                    tool: s("Grep"),
                    detail: s("floorStripA"),
                },
            ),
            spawn(
                3000,
                "m-web",
                "mock-tower",
                "Research current terminal drawing APIs",
                "general-purpose",
                "claude-opus-4-8",
            ),
            (
                4000,
                OfficeEvent::SubagentTool {
                    agent_id: s("m-web"),
                    tool: s("WebSearch"),
                    detail: s(
                        "ratatui half block rendering with deterministic animation frames",
                    ),
                },
            ),
            (
                6000,
                OfficeEvent::PaneAgentSeen {
                    pane_id: s("m-pane-codex"),
                    agent: s("codex"),
                    title: s("fix the renderer"),
                    cwd: s("/home/andrew/Documents/demos"),
                    status: s("working"),
                },
            ),
            (
                6000,
                OfficeEvent::OrchestratorTool {
                    session_id: s("mock-tower"),
                    tool: s("Read"),
                    detail: s("src/scene/mod.rs"),
                },
            ),
            (
                8000,
                OfficeEvent::OrchestratorSeen {
                    session_id: s("mock-loft"),
                    cwd: s("/home/andrew/Documents/loft"),
                    model: Some(s("claude-opus-4-8")),
                },
            ),
            spawn(
                9000,
                "m-coder",
                "mock-loft",
                "Build the procedural floor renderer",
                "general-purpose",
                "claude-sonnet-5",
            ),
            (
                10000,
                OfficeEvent::SubagentTool {
                    agent_id: s("m-coder"),
                    tool: s("Edit"),
                    detail: s("/home/andrew/Documents/demos/src/main.rs"),
                },
            ),
            spawn(
                12000,
                "m-docs",
                "mock-loft",
                "Document the new cross-section tower",
                "general-purpose",
                "claude-haiku-4-5",
            ),
            (
                13000,
                OfficeEvent::SubagentTool {
                    agent_id: s("m-docs"),
                    tool: s("Edit"),
                    detail: s(
                        "/home/andrew/Documents/demos/design/architecture/tower-notes-and-decisions.md",
                    ),
                },
            ),
            (
                16000,
                OfficeEvent::PaneAgentSeen {
                    pane_id: s("m-pane-codex"),
                    agent: s("codex"),
                    title: s("fix the renderer"),
                    cwd: s("/home/andrew/Documents/demos"),
                    status: s("idle"),
                },
            ),
            (
                18000,
                OfficeEvent::SubagentDone {
                    agent_id: s("m-research"),
                    status: s("completed"),
                },
            ),
            (
                20000,
                OfficeEvent::PaneAgentGone {
                    pane_id: s("m-pane-codex"),
                },
            ),
            (
                22000,
                OfficeEvent::SubagentDone {
                    agent_id: s("m-coder"),
                    status: s("completed"),
                },
            ),
            (
                24000,
                OfficeEvent::SessionStale {
                    session_id: s("mock-never-seen"),
                },
            ),
        ];
        MockFeed {
            start: Instant::now(),
            sent: 0,
            script,
        }
    }

    pub fn poll(&mut self) -> Vec<OfficeEvent> {
        let t = self.start.elapsed().as_millis() as u64;
        let mut out = Vec::new();
        while self.sent < self.script.len() && self.script[self.sent].0 <= t {
            out.push(self.script[self.sent].1.clone());
            self.sent += 1;
        }
        out
    }
}

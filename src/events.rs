#[derive(Debug, Clone)]
pub enum OfficeEvent {
    OrchestratorSeen {
        session_id: String,
        cwd: String,
        model: Option<String>,
    },
    OrchestratorTool {
        session_id: String,
        tool: String,
        detail: String,
    },
    SubagentSpawned {
        agent_id: String,
        session_id: String,
        description: String,
        agent_type: String,
        model: Option<String>,
        depth: u32,
    },
    SubagentTool {
        agent_id: String,
        tool: String,
        detail: String,
    },
    SubagentDone {
        agent_id: String,
        status: String,
    },
    SessionStale {
        session_id: String,
    },
    PaneAgentSeen {
        pane_id: String,
        agent: String,
        title: String,
        cwd: String,
        status: String,
    },
    PaneAgentGone {
        pane_id: String,
    },
}

pub fn format_event(ev: &OfficeEvent) -> String {
    match ev {
        OfficeEvent::OrchestratorSeen { session_id, cwd, model } => format!(
            "boss   {} in {} ({})",
            short(session_id),
            cwd.rsplit('/').next().unwrap_or(cwd),
            model.as_deref().unwrap_or("?")
        ),
        OfficeEvent::OrchestratorTool { session_id, tool, detail } => {
            format!("boss   {} {} {}", short(session_id), tool, display_detail(detail))
        }
        OfficeEvent::SubagentSpawned { agent_id, description, agent_type, model, .. } => format!(
            "spawn  {} [{}{}] \"{}\"",
            short(agent_id),
            agent_type,
            model.as_ref().map(|m| format!(" · {m}")).unwrap_or_default(),
            description
        ),
        OfficeEvent::SubagentTool { agent_id, tool, detail } => {
            format!("tool   {} {} {}", short(agent_id), tool, display_detail(detail))
        }
        OfficeEvent::SubagentDone { agent_id, status } => {
            format!("done   {} {}", short(agent_id), status)
        }
        OfficeEvent::SessionStale { session_id } => format!("gone   {}", short(session_id)),
        OfficeEvent::PaneAgentSeen { pane_id, agent, title, status, .. } => format!(
            "pane   {} {} {} \"{}\"",
            pane_id,
            agent,
            status,
            display_detail(title)
        ),
        OfficeEvent::PaneAgentGone { pane_id } => format!("gone   {pane_id}"),
    }
}

fn short(id: &str) -> String {
    id.chars().take(8).collect()
}

fn display_detail(detail: &str) -> String {
    let mut out: String = detail.chars().take(46).collect();
    if detail.chars().count() > 46 {
        out.push('…');
    }
    out
}

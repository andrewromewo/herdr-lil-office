use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::Value;

use crate::events::OfficeEvent;

#[derive(Clone, PartialEq)]
struct PaneAgent {
    agent: String,
    title: String,
    cwd: String,
    status: String,
}

pub fn connect() -> Option<mpsc::Receiver<OfficeEvent>> {
    let path = std::env::var("HERDR_SOCKET_PATH").ok()?;
    UnixStream::connect(&path).ok()?;
    let self_pane = std::env::var("HERDR_PANE_ID").ok();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut previous: HashMap<String, PaneAgent> = HashMap::new();
        loop {
            if let Some(current) = poll_agent_list(&path, self_pane.as_deref()) {
                for (pane_id, pane) in &current {
                    if previous.get(pane_id) != Some(pane) {
                        let event = OfficeEvent::PaneAgentSeen {
                            pane_id: pane_id.clone(),
                            agent: pane.agent.clone(),
                            title: pane.title.clone(),
                            cwd: pane.cwd.clone(),
                            status: pane.status.clone(),
                        };
                        if tx.send(event).is_err() {
                            return;
                        }
                    }
                }
                for pane_id in previous.keys().filter(|id| !current.contains_key(*id)) {
                    if tx.send(OfficeEvent::PaneAgentGone { pane_id: pane_id.clone() }).is_err() {
                        return;
                    }
                }
                previous = current;
            }
            thread::sleep(Duration::from_secs(3));
        }
    });
    Some(rx)
}

fn poll_agent_list(path: &str, self_pane: Option<&str>) -> Option<HashMap<String, PaneAgent>> {
    let mut stream = UnixStream::connect(path).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    writeln!(
        stream,
        "{}",
        serde_json::json!({ "id": "poll", "method": "agent.list", "params": {} })
    )
    .ok()?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).ok()?;
    let response: Value = serde_json::from_str(line.trim()).ok()?;
    let agents = response.get("result")?.get("agents")?.as_array()?;
    Some(
        agents
            .iter()
            .filter_map(|value| {
                let pane_id = value.get("pane_id")?.as_str()?;
                let agent = value.get("agent")?.as_str()?;
                if agent == "claude" || self_pane == Some(pane_id) {
                    return None;
                }
                Some((
                    pane_id.to_string(),
                    PaneAgent {
                        agent: agent.to_string(),
                        title: value
                            .get("terminal_title_stripped")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        cwd: value
                            .get("cwd")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        status: value
                            .get("agent_status")
                            .and_then(Value::as_str)
                            .unwrap_or("unknown")
                            .to_string(),
                    },
                ))
            })
            .collect(),
    )
}

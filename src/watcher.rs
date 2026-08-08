use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use serde_json::Value;

use crate::events::OfficeEvent;

/// A session (or subagent) file untouched for this long is considered over.
const ACTIVE_WINDOW: Duration = Duration::from_secs(15 * 60);
/// On first sight of a file, only the tail is replayed to bootstrap state.
const BOOTSTRAP_BYTES: u64 = 256 * 1024;
const SCAN_EVERY: Duration = Duration::from_secs(1);
const PENDING_CAP: usize = 4 * 1024 * 1024;

pub struct Watcher {
    projects_dir: PathBuf,
    last_scan: Option<Instant>,
    sessions: HashMap<String, Session>,
    subagent_tails: HashMap<String, Tail>,
    spawned: HashSet<String>,
}

struct Session {
    tail: Tail,
    session_dir: PathBuf,
    cwd: Option<String>,
    model: Option<String>,
}

struct Tail {
    path: PathBuf,
    offset: u64,
    pending: Vec<u8>,
    fresh: bool,
}

impl Tail {
    fn bootstrap(path: PathBuf) -> Tail {
        let len = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let offset = len.saturating_sub(BOOTSTRAP_BYTES);
        Tail { path, offset, pending: Vec::new(), fresh: offset > 0 }
    }

    fn read_lines(&mut self) -> Vec<String> {
        let Ok(mut file) = fs::File::open(&self.path) else {
            return Vec::new();
        };
        let len = file.metadata().map(|m| m.len()).unwrap_or(0);
        if len < self.offset {
            self.offset = 0;
            self.pending.clear();
            self.fresh = false;
        }
        if len == self.offset || file.seek(SeekFrom::Start(self.offset)).is_err() {
            return Vec::new();
        }
        let mut buf = Vec::new();
        if file.read_to_end(&mut buf).is_err() {
            return Vec::new();
        }
        self.offset += buf.len() as u64;
        self.pending.extend_from_slice(&buf);

        if self.fresh {
            match self.pending.iter().position(|&b| b == b'\n') {
                Some(pos) => {
                    self.pending.drain(..=pos);
                    self.fresh = false;
                }
                None => return Vec::new(),
            }
        }

        let cut = match self.pending.iter().rposition(|&b| b == b'\n') {
            Some(p) => p + 1,
            None => {
                if self.pending.len() > PENDING_CAP {
                    self.pending.clear();
                }
                return Vec::new();
            }
        };
        let block: Vec<u8> = self.pending.drain(..cut).collect();
        block
            .split(|&b| b == b'\n')
            .filter_map(|raw| std::str::from_utf8(raw).ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect()
    }
}

impl Watcher {
    pub fn new() -> Option<Watcher> {
        let projects_dir = dirs::home_dir()?.join(".claude").join("projects");
        if !projects_dir.is_dir() {
            return None;
        }
        Some(Watcher {
            projects_dir,
            last_scan: None,
            sessions: HashMap::new(),
            subagent_tails: HashMap::new(),
            spawned: HashSet::new(),
        })
    }

    pub fn poll(&mut self) -> Vec<OfficeEvent> {
        let mut evs = Vec::new();
        let scan_due = self.last_scan.map(|t| t.elapsed() >= SCAN_EVERY).unwrap_or(true);
        if scan_due {
            self.last_scan = Some(Instant::now());
            self.scan_sessions(&mut evs);
        }

        let sids: Vec<String> = self.sessions.keys().cloned().collect();
        for sid in sids {
            let lines = self
                .sessions
                .get_mut(&sid)
                .map(|s| s.tail.read_lines())
                .unwrap_or_default();
            for line in lines {
                self.parse_session_line(&sid, &line, &mut evs);
            }
        }

        if scan_due {
            self.scan_subagents(&mut evs);
        }

        let aids: Vec<String> = self.subagent_tails.keys().cloned().collect();
        for aid in aids {
            let lines = self
                .subagent_tails
                .get_mut(&aid)
                .map(|t| t.read_lines())
                .unwrap_or_default();
            for line in lines {
                parse_subagent_line(&aid, &line, &mut evs);
            }
        }
        evs
    }

    fn scan_sessions(&mut self, evs: &mut Vec<OfficeEvent>) {
        let now = SystemTime::now();
        let mut active: HashSet<String> = HashSet::new();
        let Ok(projects) = fs::read_dir(&self.projects_dir) else {
            return;
        };
        for proj in projects.flatten() {
            let ppath = proj.path();
            if !ppath.is_dir() {
                continue;
            }
            let Ok(entries) = fs::read_dir(&ppath) else {
                continue;
            };
            for e in entries.flatten() {
                let path = e.path();
                if path.extension().and_then(|x| x.to_str()) != Some("jsonl") {
                    continue;
                }
                let Some(mtime) = e.metadata().ok().and_then(|m| m.modified().ok()) else {
                    continue;
                };
                if now.duration_since(mtime).map(|d| d > ACTIVE_WINDOW).unwrap_or(true) {
                    continue;
                }
                let Some(sid) = path.file_stem().and_then(|s| s.to_str()).map(String::from) else {
                    continue;
                };
                active.insert(sid.clone());
                let session_dir = ppath.join(&sid);
                self.sessions.entry(sid).or_insert_with(|| Session {
                    tail: Tail::bootstrap(path.clone()),
                    session_dir,
                    cwd: None,
                    model: None,
                });
            }
        }

        let stale: Vec<String> = self
            .sessions
            .keys()
            .filter(|k| !active.contains(*k))
            .cloned()
            .collect();
        for sid in stale {
            self.sessions.remove(&sid);
            evs.push(OfficeEvent::SessionStale { session_id: sid });
        }
        let active_dirs: Vec<PathBuf> =
            self.sessions.values().map(|s| s.session_dir.clone()).collect();
        self.subagent_tails
            .retain(|_, t| active_dirs.iter().any(|d| t.path.starts_with(d)));
    }

    fn scan_subagents(&mut self, evs: &mut Vec<OfficeEvent>) {
        let now = SystemTime::now();
        let dirs: Vec<(String, PathBuf)> = self
            .sessions
            .iter()
            .map(|(sid, s)| (sid.clone(), s.session_dir.join("subagents")))
            .collect();
        for (sid, dir) in dirs {
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for e in entries.flatten() {
                let path = e.path();
                let Some(fname) = path.file_name().and_then(|f| f.to_str()) else {
                    continue;
                };
                let Some(aid) = fname
                    .strip_prefix("agent-")
                    .and_then(|r| r.strip_suffix(".meta.json"))
                    .map(String::from)
                else {
                    continue;
                };
                if self.spawned.contains(&aid) {
                    continue;
                }
                self.spawned.insert(aid.clone());

                let jsonl = dir.join(format!("agent-{aid}.jsonl"));
                let mtime = fs::metadata(&jsonl)
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .or_else(|| e.metadata().ok().and_then(|m| m.modified().ok()));
                let recent = mtime
                    .map(|t| now.duration_since(t).map(|d| d <= ACTIVE_WINDOW).unwrap_or(false))
                    .unwrap_or(false);
                if !recent {
                    continue;
                }

                let meta: Value = fs::read_to_string(&path)
                    .ok()
                    .and_then(|s| serde_json::from_str(&s).ok())
                    .unwrap_or(Value::Null);
                evs.push(OfficeEvent::SubagentSpawned {
                    agent_id: aid.clone(),
                    session_id: sid.clone(),
                    description: meta
                        .get("description")
                        .and_then(|d| d.as_str())
                        .unwrap_or("(unnamed task)")
                        .to_string(),
                    agent_type: meta
                        .get("agentType")
                        .and_then(|d| d.as_str())
                        .unwrap_or("agent")
                        .to_string(),
                    model: meta.get("model").and_then(|d| d.as_str()).map(String::from),
                    depth: meta.get("spawnDepth").and_then(|d| d.as_u64()).unwrap_or(1) as u32,
                });
                self.subagent_tails.insert(aid, Tail::bootstrap(jsonl));
            }
        }
    }

    fn parse_session_line(&mut self, sid: &str, line: &str, evs: &mut Vec<OfficeEvent>) {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            return;
        };
        let Some(sess) = self.sessions.get_mut(sid) else {
            return;
        };
        let mut announce = false;
        if sess.cwd.is_none() {
            if let Some(cwd) = v.get("cwd").and_then(|c| c.as_str()) {
                sess.cwd = Some(cwd.to_string());
                announce = true;
            }
        }
        if v.get("type").and_then(|t| t.as_str()) == Some("assistant") {
            if let Some(m) = v.get("message") {
                if let Some(model) = m.get("model").and_then(|x| x.as_str()) {
                    if !model.is_empty()
                        && !model.starts_with('<')
                        && sess.model.as_deref() != Some(model)
                    {
                        sess.model = Some(model.to_string());
                        announce = true;
                    }
                }
                if let Some(blocks) = m.get("content").and_then(|c| c.as_array()) {
                    for b in blocks {
                        if b.get("type").and_then(|t| t.as_str()) != Some("tool_use") {
                            continue;
                        }
                        if let Some(name) = b.get("name").and_then(|n| n.as_str()) {
                            evs.push(OfficeEvent::OrchestratorTool {
                                session_id: sid.to_string(),
                                tool: name.to_string(),
                                detail: detail_of(b.get("input")),
                            });
                        }
                    }
                }
            }
        }
        if let Some(r) = v.get("toolUseResult") {
            if let Some(aid) = r.get("agentId").and_then(|a| a.as_str()) {
                let status = r.get("status").and_then(|s| s.as_str()).unwrap_or("completed");
                evs.push(OfficeEvent::SubagentDone {
                    agent_id: aid.to_string(),
                    status: status.to_string(),
                });
            }
        }
        if announce && sess.cwd.is_some() {
            evs.push(OfficeEvent::OrchestratorSeen {
                session_id: sid.to_string(),
                cwd: sess.cwd.clone().unwrap_or_default(),
                model: sess.model.clone(),
            });
        }
    }
}

fn parse_subagent_line(aid: &str, line: &str, evs: &mut Vec<OfficeEvent>) {
    let Ok(v) = serde_json::from_str::<Value>(line) else {
        return;
    };
    if v.get("type").and_then(|t| t.as_str()) != Some("assistant") {
        return;
    }
    let Some(blocks) = v
        .get("message")
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_array())
    else {
        return;
    };
    for b in blocks {
        if b.get("type").and_then(|t| t.as_str()) != Some("tool_use") {
            continue;
        }
        if let Some(name) = b.get("name").and_then(|n| n.as_str()) {
            evs.push(OfficeEvent::SubagentTool {
                agent_id: aid.to_string(),
                tool: name.to_string(),
                detail: detail_of(b.get("input")),
            });
        }
    }
}

fn detail_of(input: Option<&Value>) -> String {
    let Some(input) = input else {
        return String::new();
    };
    for key in ["file_path", "path", "pattern", "query", "url", "command", "description", "prompt"] {
        if let Some(s) = input.get(key).and_then(|v| v.as_str()) {
            return s.replace('\n', " ");
        }
    }
    String::new()
}

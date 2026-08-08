use std::collections::VecDeque;
use std::time::{Duration, Instant};

use chrono::{DateTime, Local};

use crate::events::{format_event, OfficeEvent};

const IDLE_AFTER: Duration = Duration::from_secs(60);
const SUB_DONE_AFTER: Duration = Duration::from_secs(5 * 60);
const REMOVE_DONE_AFTER: Duration = Duration::from_secs(3 * 60);
const TICKER_CAP: usize = 250;

#[derive(Debug, Clone, PartialEq)]
pub enum ModelClass {
    Fable,
    Opus,
    Sonnet,
    Haiku,
    External,
    Other(String),
    Unknown,
}

impl ModelClass {
    pub fn from_id(id: &str) -> ModelClass {
        let m = id.to_ascii_lowercase();
        if m.contains("fable") || m.contains("mythos") {
            ModelClass::Fable
        } else if m.contains("opus") {
            ModelClass::Opus
        } else if m.contains("haiku") {
            ModelClass::Haiku
        } else if m.contains("sonnet") {
            ModelClass::Sonnet
        } else {
            ModelClass::Other(id.chars().take(10).collect())
        }
    }

    pub fn label(&self) -> String {
        match self {
            ModelClass::Fable => "fable".into(),
            ModelClass::Opus => "opus".into(),
            ModelClass::Sonnet => "sonnet".into(),
            ModelClass::Haiku => "haiku".into(),
            ModelClass::External => "ext".into(),
            ModelClass::Other(s) => s.clone(),
            ModelClass::Unknown => "?".into(),
        }
    }

    /// Character size relative to Sonnet, for the chunk-2 office render.
    #[allow(dead_code)]
    pub fn scale(&self) -> f32 {
        match self {
            ModelClass::Fable => 1.7,
            ModelClass::Opus => 1.3,
            ModelClass::Haiku => 0.8,
            _ => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Job {
    Boss,
    Research,
    Coding,
    WebResearch,
    MdUpkeep,
    Generic,
}

impl Job {
    fn initial(agent_type: &str) -> Job {
        match agent_type {
            "Explore" | "Plan" => Job::Research,
            _ => Job::Generic,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Job::Boss => "boss",
            Job::Research => "research",
            Job::Coding => "coding",
            Job::WebResearch => "web",
            Job::MdUpkeep => "md upkeep",
            Job::Generic => "task",
        }
    }

    fn observe(&mut self, tool: &str, detail: &str) {
        if matches!(tool, "WebSearch" | "WebFetch") {
            *self = Job::WebResearch;
        } else if matches!(tool, "Edit" | "Write" | "NotebookEdit") {
            *self = if detail.contains(".md") {
                Job::MdUpkeep
            } else {
                Job::Coding
            };
        } else if *self == Job::Generic && matches!(tool, "Grep" | "Glob" | "Read") {
            *self = Job::Research;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WorkerState {
    Working,
    Idle,
    Done,
}

impl WorkerState {
    pub fn label(&self) -> &'static str {
        match self {
            WorkerState::Working => "working",
            WorkerState::Idle => "idle",
            WorkerState::Done => "done",
        }
    }
}

pub struct Worker {
    pub id: String,
    pub parent: Option<String>,
    #[allow(dead_code)]
    pub depth: u32,
    pub label: String,
    pub model: ModelClass,
    pub job: Job,
    pub state: WorkerState,
    pub current_tool: Option<String>,
    pub last_activity: Instant,
    pub done_at: Option<Instant>,
    pub cwd: Option<String>,
    pub external: bool,
}

#[derive(Clone)]
struct PendingPane {
    pane_id: String,
    agent: String,
    title: String,
    cwd: String,
    status: String,
}

impl Worker {
    fn touch(&mut self) {
        self.last_activity = Instant::now();
    }
}

pub struct Office {
    pub workers: Vec<Worker>,
    pub ticker: VecDeque<(DateTime<Local>, String)>,
    pending_panes: Vec<PendingPane>,
}

impl Office {
    pub fn new() -> Office {
        Office { workers: Vec::new(), ticker: VecDeque::new(), pending_panes: Vec::new() }
    }

    fn find_mut(&mut self, id: &str) -> Option<&mut Worker> {
        self.workers.iter_mut().find(|w| w.id == id)
    }

    pub fn apply(&mut self, ev: OfficeEvent) {
        self.push_ticker(format_event(&ev));
        match ev {
            OfficeEvent::OrchestratorSeen { session_id, cwd, model } => {
                let label = cwd.rsplit('/').next().unwrap_or(&cwd).to_string();
                let mc = model
                    .map(|m| ModelClass::from_id(&m))
                    .unwrap_or(ModelClass::Unknown);
                match self.find_mut(&session_id) {
                    Some(w) => {
                        w.label = label;
                        w.cwd = Some(cwd);
                        if mc != ModelClass::Unknown {
                            w.model = mc;
                        }
                        w.touch();
                    }
                    None => self.workers.push(Worker {
                        id: session_id,
                        parent: None,
                        depth: 0,
                        label,
                        model: mc,
                        job: Job::Boss,
                        state: WorkerState::Working,
                        current_tool: None,
                        last_activity: Instant::now(),
                        done_at: None,
                        cwd: Some(cwd),
                        external: false,
                    }),
                }
            }
            OfficeEvent::OrchestratorTool { session_id, tool, detail } => {
                if let Some(w) = self.find_mut(&session_id) {
                    w.current_tool = Some(compact_tool(&tool, &detail));
                    w.state = WorkerState::Working;
                    w.touch();
                }
            }
            OfficeEvent::SubagentSpawned {
                agent_id,
                session_id,
                description,
                agent_type,
                model,
                depth,
            } => {
                let parent_model = self
                    .workers
                    .iter()
                    .find(|w| w.id == session_id)
                    .map(|w| w.model.clone());
                let mc = model
                    .map(|m| ModelClass::from_id(&m))
                    .or(parent_model)
                    .unwrap_or(ModelClass::Unknown);
                if let Some(w) = self.find_mut(&agent_id) {
                    w.touch();
                } else {
                    self.workers.push(Worker {
                        id: agent_id,
                        parent: Some(session_id),
                        depth,
                        label: description,
                        model: mc,
                        job: Job::initial(&agent_type),
                        state: WorkerState::Working,
                        current_tool: None,
                        last_activity: Instant::now(),
                        done_at: None,
                        cwd: None,
                        external: false,
                    });
                }
            }
            OfficeEvent::SubagentTool { agent_id, tool, detail } => {
                if let Some(w) = self.find_mut(&agent_id) {
                    w.job.observe(&tool, &detail);
                    w.current_tool = Some(compact_tool(&tool, &detail));
                    w.state = WorkerState::Working;
                    w.touch();
                }
            }
            OfficeEvent::SubagentDone { agent_id, .. } => {
                if let Some(w) = self.find_mut(&agent_id) {
                    if w.state != WorkerState::Done {
                        w.state = WorkerState::Done;
                        w.done_at = Some(Instant::now());
                        w.current_tool = None;
                    }
                }
            }
            OfficeEvent::SessionStale { session_id } => {
                self.workers.retain(|w| {
                    w.id != session_id && w.parent.as_deref() != Some(session_id.as_str())
                });
            }
            OfficeEvent::PaneAgentSeen { pane_id, agent, title, cwd, status } => {
                if let Some(w) = self.find_mut(&pane_id) {
                    w.label = pane_label(&title, &agent);
                    w.cwd = Some(cwd);
                    w.state = pane_state(&status);
                    w.done_at = None;
                    w.touch();
                } else if let Some(pending) =
                    self.pending_panes.iter_mut().find(|pending| pending.pane_id == pane_id)
                {
                    *pending = PendingPane { pane_id, agent, title, cwd, status };
                } else {
                    self.pending_panes.push(PendingPane { pane_id, agent, title, cwd, status });
                }
            }
            OfficeEvent::PaneAgentGone { pane_id } => {
                self.pending_panes.retain(|pending| pending.pane_id != pane_id);
                if let Some(w) = self.find_mut(&pane_id) {
                    w.state = WorkerState::Done;
                    w.done_at = Some(Instant::now());
                    w.current_tool = None;
                }
            }
        }
        self.match_pending_panes();
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        for w in &mut self.workers {
            if w.external {
                continue;
            }
            match w.state {
                WorkerState::Working if now.duration_since(w.last_activity) > IDLE_AFTER => {
                    w.state = WorkerState::Idle;
                }
                WorkerState::Idle
                    if w.parent.is_some()
                        && now.duration_since(w.last_activity) > SUB_DONE_AFTER =>
                {
                    w.state = WorkerState::Done;
                    w.done_at = Some(now);
                }
                _ => {}
            }
        }
        self.workers.retain(|w| match (w.state, w.done_at) {
            (WorkerState::Done, Some(t)) => now.duration_since(t) < REMOVE_DONE_AFTER,
            _ => true,
        });
    }

    fn match_pending_panes(&mut self) {
        let pending = std::mem::take(&mut self.pending_panes);
        for pane in pending {
            let parent = self
                .workers
                .iter()
                .filter(|worker| worker.parent.is_none())
                .filter_map(|worker| {
                    let boss_cwd = worker.cwd.as_deref()?;
                    let rank = if pane.cwd == boss_cwd {
                        2
                    } else if paths_related(&pane.cwd, boss_cwd) {
                        1
                    } else {
                        return None;
                    };
                    Some((rank, worker.last_activity, worker.id.clone()))
                })
                .max_by_key(|(rank, activity, _)| (*rank, *activity))
                .map(|(_, _, id)| id);
            if let Some(parent) = parent {
                self.workers.push(Worker {
                    id: pane.pane_id,
                    parent: Some(parent),
                    depth: 1,
                    label: pane_label(&pane.title, &pane.agent),
                    model: ModelClass::External,
                    job: Job::Coding,
                    state: pane_state(&pane.status),
                    current_tool: None,
                    last_activity: Instant::now(),
                    done_at: None,
                    cwd: Some(pane.cwd),
                    external: true,
                });
            } else {
                self.pending_panes.push(pane);
            }
        }
    }

    fn push_ticker(&mut self, s: String) {
        self.ticker.push_back((Local::now(), s));
        if self.ticker.len() > TICKER_CAP {
            self.ticker.pop_front();
        }
    }

    pub fn roster_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        for boss in self.workers.iter().filter(|w| w.parent.is_none()) {
            out.push(format!(
                "◆ {:7} {:9} {:8} {}",
                boss.model.label(),
                boss.job.label(),
                boss.state.label(),
                boss.label
            ));
            for sub in self
                .workers
                .iter()
                .filter(|w| w.parent.as_deref() == Some(boss.id.as_str()))
            {
                out.push(format!(
                    "  └ {:7} {:9} {:8} {}  {}",
                    sub.model.label(),
                    sub.job.label(),
                    sub.state.label(),
                    sub.label,
                    sub.current_tool.clone().unwrap_or_default()
                ));
            }
        }
        let orphans: Vec<&Worker> = self
            .workers
            .iter()
            .filter(|w| {
                w.parent.is_some()
                    && !self
                        .workers
                        .iter()
                        .any(|b| Some(b.id.as_str()) == w.parent.as_deref())
            })
            .collect();
        for sub in orphans {
            out.push(format!(
                "? └ {:7} {:9} {:8} {}",
                sub.model.label(),
                sub.job.label(),
                sub.state.label(),
                sub.label
            ));
        }
        out
    }
}

fn pane_label(title: &str, agent: &str) -> String {
    if title.is_empty() { format!("{agent} pane") } else { title.to_string() }
}

fn pane_state(status: &str) -> WorkerState {
    if status == "working" { WorkerState::Working } else { WorkerState::Idle }
}

fn paths_related(left: &str, right: &str) -> bool {
    !left.is_empty()
        && !right.is_empty()
        && (path_descends(left, right) || path_descends(right, left))
}

fn path_descends(path: &str, ancestor: &str) -> bool {
    path.strip_prefix(ancestor).is_some_and(|rest| rest.starts_with('/'))
}

fn compact_tool(tool: &str, detail: &str) -> String {
    let s = if detail.is_empty() {
        tool.to_string()
    } else {
        format!("{tool}·{detail}")
    };
    let mut out: String = s.chars().take(22).collect();
    if s.chars().count() > 22 {
        out.push('…');
    }
    out
}

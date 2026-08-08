use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table};
use ratatui::Frame;

use crate::office::{ModelClass, Office, WorkerState};
use crate::scene::{HoverTarget, Scene};

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Office,
    Roster,
}

impl Screen {
    pub fn toggle(&mut self) {
        *self = match self { Screen::Office => Screen::Roster, Screen::Roster => Screen::Office };
    }
}

pub fn render(frame: &mut Frame, office: &Office, scene: &Scene, screen: Screen, live: bool) {
    match screen {
        Screen::Office => render_office(frame, office, scene),
        Screen::Roster => render_roster_screen(frame, office, live),
    }
}

fn render_office(frame: &mut Frame, office: &Office, scene: &Scene) {
    let chunks = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).split(frame.area());
    scene.render(frame, chunks[0]);
    render_tooltip(frame, office, scene, chunks[0]);
    let working = office
        .workers
        .iter()
        .filter(|w| w.state == WorkerState::Working)
        .count();
    let ticker = office.ticker.back().map(|(_, s)| s.as_str()).unwrap_or("waiting for activity");
    let sessions = office.workers.iter().filter(|w| w.parent.is_none()).count();
    let workers = office.workers.iter().filter(|w| w.parent.is_some()).count();
    let focused = scene.selected_id().unwrap_or("?");
    let left = format!(" TOWER · {sessions} FLOORS · {workers} WORKERS · {working} WORKING · boss {focused} · {ticker}");
    let right = "O focus · ↑↓ floors · TAB roster · Q quit ";
    let width = chunks[1].width as usize;
    let gap = width.saturating_sub(left.chars().count() + right.chars().count());
    let text = if gap > 0 { format!("{left}{}{right}", " ".repeat(gap)) } else { left.chars().take(width).collect() };
    frame.render_widget(
        Paragraph::new(text).style(
            Style::new()
                .fg(Color::Rgb(242, 244, 247))
                .bg(Color::Rgb(34, 38, 46)),
        ),
        chunks[1],
    );
}

pub fn office_scene_area(area: Rect) -> Rect {
    Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).split(area)[0]
}

fn render_tooltip(frame: &mut Frame, office: &Office, scene: &Scene, area: Rect) {
    let Some(target) = scene.hover_target() else {
        return;
    };
    let Some((anchor_x, anchor_y)) = scene.hover_anchor_cell(area) else {
        return;
    };
    let max_inner = area.width.saturating_sub(2) as usize;
    let text = match target {
        HoverTarget::Worker(id) => {
            let Some(worker) = office.workers.iter().find(|w| &w.id == id) else {
                return;
            };
            tooltip_fields(
                &worker.label,
                &[worker.job.label(), &worker.model.label()],
                max_inner,
            )
        }
        HoverTarget::Boss(id) => {
            let Some(boss) = office.workers.iter().find(|w| &w.id == id) else {
                return;
            };
            let short_id: String = boss.id.chars().take(8).collect();
            tooltip_fields(&boss.label, &[&short_id, &boss.model.label()], max_inner)
        }
        HoverTarget::Juniper => " Juniper ".to_string(),
    };
    let width = (text.chars().count() as u16 + 2).min(area.width);
    let x = anchor_x
        .saturating_sub(width / 2)
        .clamp(area.x, area.right().saturating_sub(width));
    let y = anchor_y
        .saturating_sub(3)
        .clamp(area.y, area.bottom().saturating_sub(3));
    let tooltip = Paragraph::new(Line::from(Span::styled(
        text,
        Style::default().fg(Color::White),
    )))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(
                Style::default()
                    .fg(Color::DarkGray)
                    .bg(Color::Rgb(40, 40, 40)),
            )
            .style(Style::default().bg(Color::Rgb(40, 40, 40))),
    );
    frame.render_widget(tooltip, Rect::new(x, y, width, 3));
}

fn tooltip_fields(primary: &str, fields: &[&str], max_inner: usize) -> String {
    let suffix = format!(" | {} ", fields.join(" | "));
    let primary_width = max_inner.saturating_sub(suffix.chars().count() + 1);
    let primary: String = primary.chars().take(primary_width).collect();
    format!(" {primary}{suffix}")
        .chars()
        .take(max_inner)
        .collect()
}

fn render_roster_screen(frame: &mut Frame, office: &Office, live: bool) {
    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
    ])
    .split(frame.area());

    let working = office
        .workers
        .iter()
        .filter(|w| w.state == WorkerState::Working)
        .count();
    let title = Line::from(vec![
        Span::styled(
            " lil office ",
            Style::new().fg(Color::Black).bg(Color::Magenta).add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            "  data spine · {} workers · {} working · {}",
            office.workers.len(),
            working,
            if live { "live" } else { "mock" }
        )),
    ]);
    frame.render_widget(Paragraph::new(title), chunks[0]);

    let body =
        Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).split(chunks[1]);
    render_roster(frame, office, body[0]);
    render_ticker(frame, office, body[1]);

    frame.render_widget(
        Paragraph::new(Line::from(" q quit · tab office").style(Style::new().fg(Color::DarkGray))),
        chunks[2],
    );
}

fn render_roster(frame: &mut Frame, office: &Office, area: Rect) {
    let mut rows: Vec<Row> = Vec::new();
    for boss in office.workers.iter().filter(|w| w.parent.is_none()) {
        rows.push(worker_row(boss, "◆", true));
        for sub in office
            .workers
            .iter()
            .filter(|w| w.parent.as_deref() == Some(boss.id.as_str()))
        {
            rows.push(worker_row(sub, " └", false));
        }
    }
    for orphan in office.workers.iter().filter(|w| {
        w.parent.is_some()
            && !office
                .workers
                .iter()
                .any(|b| Some(b.id.as_str()) == w.parent.as_deref())
    }) {
        rows.push(worker_row(orphan, "?└", false));
    }

    let table = Table::new(
        rows,
        [
            Constraint::Length(2),
            Constraint::Length(7),
            Constraint::Length(9),
            Constraint::Length(8),
            Constraint::Length(23),
            Constraint::Min(8),
        ],
    )
    .header(
        Row::new(["", "model", "job", "state", "tool", "task"])
            .style(Style::new().fg(Color::DarkGray)),
    )
    .block(Block::bordered().title(" roster "));
    frame.render_widget(table, area);
}

fn worker_row<'a>(w: &'a crate::office::Worker, marker: &'a str, boss: bool) -> Row<'a> {
    let name_style = if boss {
        Style::new().add_modifier(Modifier::BOLD)
    } else {
        Style::new()
    };
    Row::new(vec![
        Cell::from(marker),
        Cell::from(w.model.label()).style(Style::new().fg(model_color(&w.model))),
        Cell::from(w.job.label()),
        Cell::from(w.state.label()).style(state_style(w.state)),
        Cell::from(w.current_tool.clone().unwrap_or_default())
            .style(Style::new().fg(Color::DarkGray)),
        Cell::from(w.label.clone()).style(name_style),
    ])
}

fn model_color(m: &ModelClass) -> Color {
    match m {
        ModelClass::Fable => Color::Magenta,
        ModelClass::Opus => Color::Cyan,
        ModelClass::Sonnet => Color::Green,
        ModelClass::Haiku => Color::LightBlue,
        ModelClass::External => Color::Gray,
        ModelClass::Other(_) => Color::White,
        ModelClass::Unknown => Color::DarkGray,
    }
}

fn state_style(s: WorkerState) -> Style {
    match s {
        WorkerState::Working => Style::new().fg(Color::Yellow),
        WorkerState::Idle => Style::new().fg(Color::DarkGray),
        WorkerState::Done => Style::new().fg(Color::Blue),
    }
}

fn render_ticker(frame: &mut Frame, office: &Office, area: Rect) {
    let inner_h = area.height.saturating_sub(2) as usize;
    let lines: Vec<Line> = office
        .ticker
        .iter()
        .rev()
        .take(inner_h)
        .rev()
        .map(|(t, s)| {
            Line::from(vec![
                Span::styled(
                    t.format("%H:%M:%S ").to_string(),
                    Style::new().fg(Color::DarkGray),
                ),
                Span::raw(s.clone()),
            ])
        })
        .collect();
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(" events ")),
        area,
    );
}

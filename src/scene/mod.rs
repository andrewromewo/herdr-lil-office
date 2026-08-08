pub mod actors;
pub mod map;
pub mod pixels;
pub mod sprites;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use ratatui::layout::Rect;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::office::{Job, Office, Worker, WorkerState};
use actors::Actor;
use pixels::PixelBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HoverTarget {
    Worker(String),
    Boss(String),
    Juniper,
}

pub struct Scene {
    buffer: PixelBuf,
    pub actors: Vec<Actor>,
    selected: Option<String>,
    preferred_prefix: Option<String>,
    preferred_resolved: bool,
    elapsed: Duration,
    viewport: usize,
    room_order: HashMap<String, Vec<Job>>,
    visible_floors: HashMap<String, i32>,
    hover_pixel: Option<(i32, i32)>,
    hover_target: Option<HoverTarget>,
}

impl Scene {
    pub fn new(preferred_prefix: Option<String>) -> Scene {
        Scene {
            buffer: map::blank(),
            actors: Vec::new(),
            selected: None,
            preferred_prefix,
            preferred_resolved: false,
            elapsed: Duration::ZERO,
            viewport: 0,
            room_order: HashMap::new(),
            visible_floors: HashMap::new(),
            hover_pixel: None,
            hover_target: None,
        }
    }

    pub fn tick(&mut self, office: &Office, dt: Duration) {
        self.elapsed += dt;
        self.ensure_selection(office);
        self.sync_rooms(office);
        let (floors, homes) = self.layout(office);
        actors::tick(&mut self.actors, office, &homes, &floors, dt);
        self.visible_floors = floors.clone();
        self.resolve_hover(office);
        self.compose(office, &floors);
    }

    pub fn cycle_orchestrator(&mut self, office: &Office) {
        let bosses = bosses(office);
        if bosses.is_empty() {
            self.selected = None;
            return;
        }
        let next = self
            .selected
            .as_ref()
            .and_then(|id| bosses.iter().position(|w| &w.id == id))
            .map(|i| (i + 1) % bosses.len())
            .unwrap_or(0);
        self.selected = Some(bosses[next].id.clone());
        self.preferred_resolved = true;
        self.keep_focused_visible(office);
    }

    pub fn scroll(&mut self, office: &Office, delta: i32) {
        let bosses = bosses(office);
        let max = bosses.len().saturating_sub(3);
        self.viewport = (self.viewport as i32 + delta).clamp(0, max as i32) as usize;
        if let Some(index) = self
            .selected
            .as_ref()
            .and_then(|id| bosses.iter().position(|w| &w.id == id))
        {
            if index < self.viewport {
                self.selected = Some(bosses[self.viewport].id.clone());
            } else if index >= self.viewport + 3 {
                self.selected = Some(bosses[self.viewport + 2].id.clone());
            }
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        frame.render_widget(
            Paragraph::new(
                self.buffer
                    .to_lines(area.width as usize, area.height as usize),
            ),
            area,
        );
    }

    pub fn is_in_motion(&self) -> bool {
        self.actors
            .iter()
            .any(|actor| actor.target.is_some() || actor.leaving)
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    pub fn snapshot(&self, path: impl AsRef<Path>) -> io::Result<()> {
        fs::write(path, self.buffer.ppm_bytes())
    }

    pub fn set_hover_cell(
        &mut self,
        column: u16,
        row: u16,
        area: Rect,
        office: &Office,
    ) -> bool {
        let previous = self.hover_target.clone();
        self.hover_pixel = cell_to_scene_pixels(column, row, area)
            .and_then(|(x, top, bottom)| {
                if self.hit_test(x, top, office).is_some() {
                    Some((x, top))
                } else {
                    Some((x, bottom))
                }
            });
        self.resolve_hover(office);
        previous != self.hover_target
    }

    pub fn clear_hover(&mut self) -> bool {
        let changed = self.hover_target.is_some();
        self.hover_pixel = None;
        self.hover_target = None;
        changed
    }

    pub fn hover_target(&self) -> Option<&HoverTarget> {
        self.hover_target.as_ref()
    }

    pub fn hover_anchor_cell(&self, area: Rect) -> Option<(u16, u16)> {
        let (x, y, width, _) = self.hover_rect()?;
        scene_pixel_to_cell(x + width / 2, y, area)
    }

    fn ensure_selection(&mut self, office: &Office) {
        if !self.preferred_resolved {
            if let Some(worker) = self.preferred_prefix.as_deref().and_then(|prefix| {
                bosses(office)
                    .into_iter()
                    .find(|w| w.id.starts_with(prefix))
            }) {
                self.selected = Some(worker.id.clone());
                self.preferred_resolved = true;
                self.keep_focused_visible(office);
                return;
            }
        }
        if self.selected.as_ref().is_some_and(|id| {
            office
                .workers
                .iter()
                .any(|w| w.parent.is_none() && &w.id == id)
        }) {
            return;
        }
        self.selected = office
            .workers
            .iter()
            .filter(|w| w.parent.is_none())
            .max_by_key(|w| w.last_activity)
            .map(|w| w.id.clone());
        self.keep_focused_visible(office);
    }

    fn keep_focused_visible(&mut self, office: &Office) {
        let bosses = bosses(office);
        if let Some(index) = self
            .selected
            .as_ref()
            .and_then(|id| bosses.iter().position(|w| &w.id == id))
        {
            if index < self.viewport {
                self.viewport = index;
            } else if index >= self.viewport + 3 {
                self.viewport = index - 2;
            }
        }
    }

    fn sync_rooms(&mut self, office: &Office) {
        let live: HashSet<_> = bosses(office).iter().map(|w| w.id.clone()).collect();
        self.room_order.retain(|id, _| live.contains(id));
        for boss in bosses(office) {
            let order = self.room_order.entry(boss.id.clone()).or_default();
            let jobs: Vec<Job> = office
                .workers
                .iter()
                .filter(|w| {
                    w.parent.as_deref() == Some(&boss.id) && w.state != WorkerState::Done
                })
                .map(|w| w.job)
                .collect();
            order.retain(|job| jobs.contains(job));
            for job in jobs {
                if !order.contains(&job) {
                    order.push(job);
                }
            }
        }
    }

    fn layout(
        &self,
        office: &Office,
    ) -> (
        HashMap<String, i32>,
        HashMap<String, ((f32, f32), String)>,
    ) {
        let bosses = bosses(office);
        let mut floors = HashMap::new();
        let mut homes = HashMap::new();
        for (visible, boss) in bosses.iter().skip(self.viewport).take(3).enumerate() {
            let y = map::LOBBY_Y - map::FLOOR_H * (visible as i32 + 1);
            floors.insert(boss.id.clone(), y);
            let order = &self.room_order[&boss.id];
            let mut counts: HashMap<Job, usize> = HashMap::new();
            for worker in office.workers.iter().filter(|w| {
                w.parent.as_deref() == Some(&boss.id) && w.state != WorkerState::Done
            }) {
                let count = counts.entry(worker.job).or_default();
                let section = order.iter().take(3).position(|job| *job == worker.job);
                let home = map::worker_slot(y, section, *count);
                *count += 1;
                homes.insert(worker.id.clone(), (home, boss.id.clone()));
            }
        }
        (floors, homes)
    }

    fn compose(&mut self, office: &Office, floors: &HashMap<String, i32>) {
        self.buffer = map::blank();
        let top = floors
            .values()
            .min()
            .copied()
            .unwrap_or(map::LOBBY_Y);
        map::shaft(&mut self.buffer, top);
        map::lobby(&mut self.buffer, self.elapsed.as_millis());

        for (index, boss) in bosses(office).iter().enumerate() {
            let Some(y) = floors.get(&boss.id).copied() else {
                continue;
            };
            let jobs: Vec<Job> = office
                .workers
                .iter()
                .filter(|w| {
                    w.parent.as_deref() == Some(&boss.id) && w.state != WorkerState::Done
                })
                .map(|w| w.job)
                .collect();
            map::floor(
                &mut self.buffer,
                y,
                index,
                &boss.label,
                jobs.len(),
                &self.room_order[&boss.id],
                &jobs,
            );
            sprites::draw_sprite(
                &mut self.buffer,
                16,
                y + 8,
                &boss.model,
                &boss.id,
                true,
                false,
                false,
                boss.state == WorkerState::Working
                    && (self.elapsed.as_millis() / 600) % 2 == 1,
            );
            sprites::draw_typing(
                &mut self.buffer,
                29,
                y + 17,
                activity_frame(self.elapsed),
            );
        }

        self.buffer.rect(12, top - 2, 127, 2, (0x24, 0x1f, 0x1f));
        if let Some(y) = self.selected.as_ref().and_then(|id| floors.get(id)) {
            map::car(&mut self.buffer, *y + 7);
        }

        let mut ids: Vec<usize> = (0..self.actors.len()).collect();
        ids.sort_by_key(|i| self.actors[*i].pos.1 as i32);
        for index in ids {
            let actor = &self.actors[index];
            let Some(worker) = office.workers.iter().find(|w| w.id == actor.worker_id) else {
                continue;
            };
            let moving = actor.target.is_some();
            sprites::draw_sprite(
                &mut self.buffer,
                actor.pos.0.round() as i32,
                actor.pos.1.round() as i32,
                &worker.model,
                &worker.id,
                false,
                worker.external,
                moving && (actor.anim / 250) % 2 == 1,
                !moving
                    && worker.state == WorkerState::Working
                    && (actor.anim / 600) % 2 == 1,
            );
            if !moving && worker.state == WorkerState::Working && !actor.leaving {
                draw_activity(
                    &mut self.buffer,
                    worker.job,
                    actor,
                    activity_frame(self.elapsed),
                );
            }
        }
    }

    fn resolve_hover(&mut self, office: &Office) {
        self.hover_target = self
            .hover_pixel
            .and_then(|(x, y)| self.hit_test(x, y, office));
    }

    fn hit_test(&self, x: i32, y: i32, office: &Office) -> Option<HoverTarget> {
        for actor in self.actors.iter().rev() {
            let actor_x = actor.pos.0.round() as i32;
            let actor_y = actor.pos.1.round() as i32;
            if contains((actor_x, actor_y, 6, 10), x, y)
                && office.workers.iter().any(|w| w.id == actor.worker_id)
            {
                return Some(HoverTarget::Worker(actor.worker_id.clone()));
            }
        }
        for (session_id, floor_y) in &self.visible_floors {
            if contains((16, floor_y + 8, 8, 13), x, y) {
                return Some(HoverTarget::Boss(session_id.clone()));
            }
        }
        if contains(map::juniper_bounds(self.elapsed.as_millis()), x, y) {
            return Some(HoverTarget::Juniper);
        }
        None
    }

    fn hover_rect(&self) -> Option<(i32, i32, i32, i32)> {
        match self.hover_target.as_ref()? {
            HoverTarget::Worker(id) => self
                .actors
                .iter()
                .find(|actor| &actor.worker_id == id)
                .map(|actor| {
                    (
                        actor.pos.0.round() as i32,
                        actor.pos.1.round() as i32,
                        6,
                        10,
                    )
                }),
            HoverTarget::Boss(id) => self
                .visible_floors
                .get(id)
                .map(|y| (16, *y + 8, 8, 13)),
            HoverTarget::Juniper => Some(map::juniper_bounds(self.elapsed.as_millis())),
        }
    }
}

fn contains(rect: (i32, i32, i32, i32), x: i32, y: i32) -> bool {
    let (rect_x, rect_y, width, height) = rect;
    x >= rect_x && x < rect_x + width && y >= rect_y && y < rect_y + height
}

fn cell_to_scene_pixels(column: u16, row: u16, area: Rect) -> Option<(i32, i32, i32)> {
    if column < area.x || column >= area.right() || row < area.y || row >= area.bottom() {
        return None;
    }
    let cols = area.width as usize;
    let pixel_rows = area.height as usize * 2;
    let visible_w = 140usize.min(cols);
    let visible_h = 104usize.min(pixel_rows);
    let src_x = 140usize.saturating_sub(cols) / 2;
    let src_y = 104usize.saturating_sub(pixel_rows) / 2;
    let pad_x = cols.saturating_sub(140) / 2;
    let pad_y = pixel_rows.saturating_sub(104) / 2;
    let local_x = column as usize - area.x as usize;
    let local_y = (row as usize - area.y as usize) * 2;
    if local_x < pad_x
        || local_x >= pad_x + visible_w
        || local_y < pad_y
        || local_y >= pad_y + visible_h
    {
        return None;
    }
    let x = src_x + local_x - pad_x;
    let top = src_y + local_y - pad_y;
    Some((x as i32, top as i32, (top + 1) as i32))
}

fn scene_pixel_to_cell(x: i32, y: i32, area: Rect) -> Option<(u16, u16)> {
    if x < 0 || y < 0 {
        return None;
    }
    let cols = area.width as usize;
    let pixel_rows = area.height as usize * 2;
    let src_x = 140usize.saturating_sub(cols) / 2;
    let src_y = 104usize.saturating_sub(pixel_rows) / 2;
    let pad_x = cols.saturating_sub(140) / 2;
    let pad_y = pixel_rows.saturating_sub(104) / 2;
    let local_x = x as usize + pad_x;
    let local_y = y as usize + pad_y;
    if local_x < src_x || local_y < src_y {
        return None;
    }
    let column = local_x - src_x;
    let row = (local_y - src_y) / 2;
    if column >= cols || row >= area.height as usize {
        return None;
    }
    Some((area.x + column as u16, area.y + row as u16))
}

fn bosses(office: &Office) -> Vec<&Worker> {
    office
        .workers
        .iter()
        .filter(|w| w.parent.is_none())
        .collect()
}

fn activity_frame(elapsed: Duration) -> bool {
    (elapsed.as_millis() / 800) % 2 == 1
}

fn draw_activity(buffer: &mut PixelBuf, job: Job, actor: &Actor, frame: bool) {
    let x = actor.pos.0.round() as i32 + 2;
    let y = actor.pos.1.round() as i32 + 8;
    match job {
        Job::Research => sprites::draw_page_flip(buffer, x, y, frame),
        Job::MdUpkeep => sprites::draw_marker_stroke(buffer, x, y, frame),
        Job::Coding | Job::WebResearch | Job::Generic => {
            sprites::draw_typing(buffer, x, y, frame)
        }
        Job::Boss => {}
    }
}

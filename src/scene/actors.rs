use std::collections::{HashMap, VecDeque};
use std::time::Duration;

use crate::office::{Office, WorkerState};

pub struct Actor {
    pub worker_id: String,
    pub parent_id: String,
    pub pos: (f32, f32),
    pub target: Option<(f32, f32)>,
    pub leaving: bool,
    pub anim: u32,
    pub home: Option<(f32, f32)>,
    route: VecDeque<(f32, f32)>,
}

impl Actor {
    fn new(id: String, parent: String, y: f32) -> Actor {
        Actor {
            worker_id: id,
            parent_id: parent,
            pos: (13.0, y),
            target: None,
            leaving: false,
            anim: 0,
            home: None,
            route: VecDeque::new(),
        }
    }
}

pub fn tick(
    actors: &mut Vec<Actor>,
    office: &Office,
    homes: &HashMap<String, ((f32, f32), String)>,
    floors: &HashMap<String, i32>,
    dt: Duration,
) {
    let workers: HashMap<&str, _> = office
        .workers
        .iter()
        .map(|w| (w.id.as_str(), w))
        .collect();

    for (id, (home, parent)) in homes {
        if !actors.iter().any(|a| &a.worker_id == id) {
            if let Some(y) = floors.get(parent) {
                let mut actor = Actor::new(id.clone(), parent.clone(), (*y + 8) as f32);
                route(&mut actor, *home);
                actors.push(actor);
            }
        }
    }

    for actor in actors.iter_mut() {
        let visible_y = floors.get(&actor.parent_id).copied();
        let gone = workers
            .get(actor.worker_id.as_str())
            .is_none_or(|w| w.state == WorkerState::Done)
            || visible_y.is_none();
        if gone && !actor.leaving {
            actor.leaving = true;
            let y = visible_y
                .map(|value| value + 8)
                .unwrap_or(actor.pos.1 as i32) as f32;
            route(actor, (13.0, y));
        } else if !gone {
            if let Some((home, _)) = homes.get(&actor.worker_id) {
                actor.home = Some(*home);
                if distance(actor.pos, *home) > 0.5 && actor.target != Some(*home) {
                    route(actor, *home);
                }
            }
        }
    }

    for actor in actors.iter_mut() {
        actor.anim = actor.anim.wrapping_add(dt.as_millis().max(1) as u32);
        let step = 26.0 * dt.as_secs_f32().min(0.25);
        move_actor(actor, step);
    }
    actors.retain(|a| !(a.leaving && a.target.is_none() && a.pos.0 <= 13.6));
}

fn route(actor: &mut Actor, to: (f32, f32)) {
    actor.route.clear();
    actor.route.push_back((to.0, actor.pos.1));
    actor.route.push_back(to);
    actor.target = actor.route.pop_front();
}

fn move_actor(actor: &mut Actor, mut step: f32) {
    while step > 0.0 {
        let Some(target) = actor.target else { break };
        let (dx, dy) = (target.0 - actor.pos.0, target.1 - actor.pos.1);
        if dx.abs() > 0.05 {
            let amount = dx.abs().min(step);
            actor.pos.0 += amount * dx.signum();
            step -= amount;
        } else if dy.abs() > 0.05 {
            let amount = dy.abs().min(step);
            actor.pos.1 += amount * dy.signum();
            step -= amount;
        } else {
            actor.pos = target;
            actor.target = actor.route.pop_front();
        }
    }
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

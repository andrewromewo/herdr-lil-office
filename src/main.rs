mod events;
mod herdr;
mod mock;
mod office;
mod scene;
mod ui;
mod watcher;

use std::io;
use std::time::{Duration, Instant};

use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers,
        MouseEventKind,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, layout::Rect, Terminal};

use events::format_event;
use office::Office;

enum Feed {
    Live {
        watcher: watcher::Watcher,
        herdr: Option<std::sync::mpsc::Receiver<events::OfficeEvent>>,
    },
    Mock(mock::MockFeed),
}

impl Feed {
    fn poll(&mut self) -> Vec<events::OfficeEvent> {
        match self {
            Feed::Live { watcher, herdr } => {
                let mut events = watcher.poll();
                if let Some(rx) = herdr {
                    events.extend(rx.try_iter());
                }
                events
            }
            Feed::Mock(m) => m.poll(),
        }
    }

    fn is_live(&self) -> bool {
        matches!(self, Feed::Live { .. })
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let want_mock = args.iter().any(|a| a == "--mock");
    let headless = args.iter().any(|a| a == "--headless");
    let secs: u64 = args
        .iter()
        .position(|a| a == "--secs")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(4);
    let snapshot = args
        .iter()
        .position(|a| a == "--snapshot")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let at: u64 = args
        .iter()
        .position(|a| a == "--at")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(12);
    let boss = args
        .iter()
        .position(|a| a == "--boss")
        .and_then(|i| args.get(i + 1))
        .cloned();

    let mut feed = if want_mock {
        Feed::Mock(mock::MockFeed::new())
    } else {
        match watcher::Watcher::new() {
            Some(watcher) => Feed::Live { watcher, herdr: herdr::connect() },
            None => {
                eprintln!("no ~/.claude/projects found — falling back to mock data");
                Feed::Mock(mock::MockFeed::new())
            }
        }
    };
    let mut office = Office::new();

    if headless {
        return run_headless(&mut feed, &mut office, secs, boss);
    }
    if let Some(path) = snapshot {
        return run_snapshot(&mut feed, &mut office, &path, at, boss);
    }
    run_tui(&mut feed, &mut office, boss)
}

fn run_snapshot(feed: &mut Feed, office: &mut Office, path: &str, at: u64, boss: Option<String>) -> io::Result<()> {
    let mut scene = scene::Scene::new(boss);
    let step = Duration::from_millis(100);
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(at) {
        for ev in feed.poll() { office.apply(ev); }
        office.tick();
        scene.tick(office, step);
        std::thread::sleep(step);
    }
    for ev in feed.poll() { office.apply(ev); }
    scene.tick(office, step);
    scene.snapshot(path)?;
    println!("{path}");
    Ok(())
}

fn run_headless(feed: &mut Feed, office: &mut Office, secs: u64, boss: Option<String>) -> io::Result<()> {
    let mut scene = scene::Scene::new(boss);
    println!(
        "lil office · headless · {} · {}s",
        if feed.is_live() { "live" } else { "mock" },
        secs
    );
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(secs) {
        for ev in feed.poll() {
            println!("{}", format_event(&ev));
            office.apply(ev);
        }
        office.tick();
        scene.tick(office, Duration::from_millis(200));
        std::thread::sleep(Duration::from_millis(200));
    }
    println!("--- roster · boss {} ---", scene.selected_id().unwrap_or("?"));
    for line in office.roster_lines() {
        println!("{line}");
    }
    Ok(())
}

fn run_tui(feed: &mut Feed, office: &mut Office, boss: Option<String>) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_loop(&mut terminal, feed, office, boss);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    result
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    feed: &mut Feed,
    office: &mut Office,
    boss: Option<String>,
) -> io::Result<()> {
    let tick_interval = Duration::from_millis(500);
    let mut last_tick = Instant::now();
    let mut last_scene_tick = Instant::now();
    let mut scene = scene::Scene::new(boss);
    let mut screen = ui::Screen::Office;
    let mut last_draw = Instant::now() - Duration::from_millis(500);

    loop {
        for ev in feed.poll() {
            office.apply(ev);
        }
        if last_tick.elapsed() >= tick_interval {
            office.tick();
            last_tick = Instant::now();
        }
        let redraw_interval = if scene.is_in_motion() {
            Duration::from_millis(150)
        } else {
            Duration::from_millis(450)
        };
        if last_draw.elapsed() >= redraw_interval {
            let scene_dt = last_scene_tick.elapsed();
            last_scene_tick = Instant::now();
            scene.tick(office, scene_dt);
            let live = feed.is_live();
            terminal.draw(|frame| ui::render(frame, office, &scene, screen, live))?;
            last_draw = Instant::now();
        }

        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(key) => match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            return Ok(())
                        }
                        KeyCode::Tab => {
                            screen.toggle();
                            if screen != ui::Screen::Office {
                                scene.clear_hover();
                            }
                            last_draw = Instant::now() - Duration::from_millis(500);
                        }
                        KeyCode::Char('o') => {
                            scene.cycle_orchestrator(office);
                            last_draw = Instant::now() - Duration::from_millis(500);
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            scene.scroll(office, 1);
                            last_draw = Instant::now() - Duration::from_millis(500);
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            scene.scroll(office, -1);
                            last_draw = Instant::now() - Duration::from_millis(500);
                        }
                        _ => {}
                    },
                Event::Mouse(mouse) if mouse.kind == MouseEventKind::Moved => {
                    let changed = if screen == ui::Screen::Office {
                        let size = terminal.size()?;
                        let frame_area = Rect::new(0, 0, size.width, size.height);
                        let scene_area = ui::office_scene_area(frame_area);
                        scene.set_hover_cell(
                            mouse.column,
                            mouse.row,
                            scene_area,
                            office,
                        )
                    } else {
                        scene.clear_hover()
                    };
                    if changed {
                        last_draw = Instant::now() - Duration::from_millis(500);
                    }
                }
                _ => {}
            }
        }
    }
}

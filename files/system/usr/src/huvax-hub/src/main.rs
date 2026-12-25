#![forbid(unsafe_code)]

mod data;
mod sysinfo;

use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, Gauge, List, ListItem, ListState, Paragraph, Tabs, Wrap,
};
use ratatui::{DefaultTerminal, Frame};

use data::{Couplet, GuideSection, LaunchItem, ToolStatus};
use sysinfo::{CpuSample, HealthReport, SystemSnapshot};

// ── Matrix / Cyber-Phosphor TrueColor Palette ────────────────────────────────
const VOID: Color = Color::Rgb(2, 6, 8);
const PANEL: Color = Color::Rgb(4, 12, 10);
const PANEL_HI: Color = Color::Rgb(8, 28, 18);
const M_HEAD: Color = Color::Rgb(212, 255, 224);
const M_BRIGHT: Color = Color::Rgb(0, 255, 65);
const M_MID: Color = Color::Rgb(0, 178, 52);
const M_DIM: Color = Color::Rgb(0, 74, 24);
const M_FAINT: Color = Color::Rgb(0, 38, 14);
const CYAN: Color = Color::Rgb(0, 232, 255);
const AMBER: Color = Color::Rgb(255, 190, 64);
const ALERT: Color = Color::Rgb(255, 42, 109);
const TEXT: Color = Color::Rgb(210, 255, 220);
const MUTED: Color = Color::Rgb(86, 138, 104);
const BORDER: Color = Color::Rgb(0, 122, 46);

const RAIN_GLYPHS: &[char] = &[
    '0', '1', 'A', 'B', 'C', 'D', 'E', 'F', '7', '9', '#', '$', '%', '+', '*', ':',
    'ｱ', 'ｲ', 'ｳ', 'ｴ', 'ｵ', 'ｶ', 'ｷ', 'ｸ', 'ｹ', 'ｺ', 'ｻ', 'ｼ', 'ｽ', 'ｾ', 'ｿ',
    'ﾀ', 'ﾁ', 'ﾂ', 'ﾃ', 'ﾄ', 'ﾅ', 'ﾆ', 'ﾇ', 'ﾈ', 'ﾉ', 'ﾊ', 'ﾋ', 'ﾌ', 'ﾍ', 'ﾎ',
    'λ', 'Ω', 'Δ', '❖',
];

const TAB_TITLES: &[&str] = &[
    " [1]SYS ",
    " [2]EXEC ",
    " [3]ARSENAL ",
    " [4]CODEX ",
    " [5]DIAG ",
    " [6]MANUAL ",
];

struct RainDrop {
    y: i32,
    speed: i32,
    trail: i32,
    tick_acc: i32,
}

struct MatrixRain {
    drops: Vec<RainDrop>,
    seed: u64,
    frame: u64,
}

impl MatrixRain {
    fn new(seed: u64) -> Self {
        let mut s = Self {
            drops: Vec::new(),
            seed: seed.max(1337),
            frame: 0,
        };
        s.ensure_cols(160, 48);
        s
    }

    fn next_rand(&mut self) -> u64 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed = x;
        x
    }

    fn ensure_cols(&mut self, cols: usize, height: i32) {
        let h = height.max(8);
        while self.drops.len() < cols {
            let r = self.next_rand();
            self.drops.push(RainDrop {
                y: -((r % (h as u64 + 12)) as i32),
                speed: 1 + ((r >> 11) % 3) as i32,
                trail: 5 + ((r >> 19) % 10) as i32,
                tick_acc: 0,
            });
        }
    }

    fn step(&mut self, width: u16, height: u16) {
        let cols = width as usize;
        let h = height as i32;
        self.ensure_cols(cols, h);
        self.frame = self.frame.wrapping_add(1);
        for i in 0..cols {
            let needs_reset = {
                let d = &mut self.drops[i];
                d.tick_acc += 1;
                if d.tick_acc >= d.speed {
                    d.tick_acc = 0;
                    d.y += 1;
                    d.y - d.trail > h + 2
                } else {
                    false
                }
            };
            if needs_reset {
                let r = self.next_rand();
                let d = &mut self.drops[i];
                d.y = -((r % 12) as i32);
                d.speed = 1 + ((r >> 9) % 3) as i32;
                d.trail = 4 + ((r >> 17) % 11) as i32;
            }
        }
    }

    fn render_lines(&self, width: u16, height: u16) -> Vec<Line<'static>> {
        let cols = width as usize;
        let rows = height as usize;
        let mut lines = Vec::with_capacity(rows);
        let glen = RAIN_GLYPHS.len();
        for row in 0..rows {
            let mut spans = Vec::with_capacity(cols);
            let ri = row as i32;
            for col in 0..cols {
                let d = match self.drops.get(col) {
                    Some(v) => v,
                    None => {
                        spans.push(Span::raw(" "));
                        continue;
                    }
                };
                let dist = d.y - ri;
                if dist < 0 || dist > d.trail {
                    spans.push(Span::raw(" "));
                } else {
                    let hash = (col as u64)
                        .wrapping_mul(31)
                        .wrapping_add((row as u64).wrapping_mul(17))
                        .wrapping_add(self.frame / if dist == 0 { 1 } else { 3 });
                    let ch = RAIN_GLYPHS[(hash as usize) % glen];
                    let color = if dist == 0 {
                        M_HEAD
                    } else if dist <= 2 {
                        M_BRIGHT
                    } else if dist <= d.trail / 2 {
                        M_MID
                    } else if dist <= (d.trail * 3) / 4 {
                        M_DIM
                    } else {
                        M_FAINT
                    };
                    let style = if dist == 0 {
                        Style::default().fg(color).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(color)
                    };
                    spans.push(Span::styled(ch.to_string(), style));
                }
            }
            lines.push(Line::from(spans));
        }
        lines
    }
}

struct App {
    should_quit: bool,
    active_tab: usize,
    prev_cpu: CpuSample,
    snapshot: SystemSnapshot,
    last_tick: Instant,
    last_rain: Instant,
    rain: MatrixRain,
    matrix_enabled: bool,
    matrix_fullscreen: bool,
    launcher: Vec<LaunchItem>,
    launch_state: ListState,
    tools: Vec<ToolStatus>,
    tools_state: ListState,
    featured: Vec<Couplet>,
    beyt_results: Vec<Couplet>,
    beyt_idx: usize,
    beyt_list_state: ListState,
    corpus_count: usize,
    search_mode: bool,
    search_query: String,
    use_full_corpus: bool,
    health: HealthReport,
    guide: Vec<GuideSection>,
    guide_state: ListState,
    status_msg: String,
    rng_seed: u64,
}

impl App {
    fn new() -> Self {
        let prev_cpu = sysinfo::read_cpu_sample();
        let snapshot = sysinfo::collect_snapshot(0.0);
        let launcher = data::launcher_items();
        let mut launch_state = ListState::default();
        launch_state.select(Some(0));

        let tools = data::scan_tools();
        let mut tools_state = ListState::default();
        tools_state.select(Some(0));

        let featured = data::load_featured_couplets();
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xCAFE_BABE);
        let beyt_idx = if featured.is_empty() {
            0
        } else {
            (seed as usize) % featured.len()
        };
        let beyt_results = featured.clone();
        let mut beyt_list_state = ListState::default();
        beyt_list_state.select(Some(beyt_idx));

        let corpus_count = data::count_corpus_lines();
        let health = sysinfo::collect_health();
        let guide = data::load_guide_sections();
        let mut guide_state = ListState::default();
        if !guide.is_empty() {
            guide_state.select(Some(0));
        }

        Self {
            should_quit: false,
            active_tab: 0,
            prev_cpu,
            snapshot,
            last_tick: Instant::now(),
            last_rain: Instant::now(),
            rain: MatrixRain::new(seed ^ 0x5A5A_1337),
            matrix_enabled: true,
            matrix_fullscreen: false,
            launcher,
            launch_state,
            tools,
            tools_state,
            featured,
            beyt_results,
            beyt_idx,
            beyt_list_state,
            corpus_count,
            search_mode: false,
            search_query: String::new(),
            use_full_corpus: false,
            health,
            guide,
            guide_state,
            status_msg: "LINK::ESTABLISHED // [1-6] tabs · [m] matrix rain · [g] guide · [q] exit".to_string(),
            rng_seed: seed,
        }
    }

    fn next_rand(&mut self) -> usize {
        let mut x = self.rng_seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_seed = x;
        x as usize
    }

    fn tick(&mut self) {
        let curr = sysinfo::read_cpu_sample();
        let cpu = sysinfo::cpu_percent(&self.prev_cpu, &curr);
        self.prev_cpu = curr;
        self.snapshot = sysinfo::collect_snapshot(cpu);
        self.last_tick = Instant::now();
    }

    fn refresh_tab(&mut self) {
        self.tick();
        match self.active_tab {
            2 => {
                self.tools = data::scan_tools();
                self.status_msg = "ARSENAL::RESCAN_COMPLETE".to_string();
            }
            4 => {
                self.health = sysinfo::collect_health();
                self.status_msg = "DIAG::TELEMETRY_UPDATED".to_string();
            }
            _ => {
                self.status_msg = "SYS::SYNC_OK".to_string();
            }
        }
    }

    fn next_beyt(&mut self) {
        if self.featured.is_empty() {
            return;
        }
        let n = self.next_rand() % self.featured.len();
        self.beyt_idx = n;
        if !self.use_full_corpus && self.search_query.is_empty() && n < self.beyt_results.len() {
            self.beyt_list_state.select(Some(n));
        }
        self.status_msg = "CODEX::LOADED_RANDOM_VERSE".to_string();
    }

    fn update_beyt_filter(&mut self) {
        let q = self.search_query.trim();
        if self.use_full_corpus {
            self.beyt_results = data::load_full_corpus_limited(q, 80);
        } else if q.is_empty() {
            self.beyt_results = self.featured.clone();
        } else {
            self.beyt_results = self
                .featured
                .iter()
                .filter(|c| c.m1.contains(q) || c.m2.contains(q))
                .cloned()
                .collect();
            if self.beyt_results.is_empty() {
                self.beyt_results = data::load_full_corpus_limited(q, 80);
            }
        }
        self.beyt_list_state
            .select(if self.beyt_results.is_empty() {
                None
            } else {
                Some(0)
            });
    }

    fn step_list(state: &mut ListState, len: usize, delta: isize) {
        if len == 0 {
            state.select(None);
            return;
        }
        let cur = state.selected().unwrap_or(0) as isize;
        let next = (cur + delta).rem_euclid(len as isize) as usize;
        state.select(Some(next));
    }

    fn current_beyt(&self) -> Option<&Couplet> {
        if self.active_tab == 3 {
            self.beyt_list_state
                .selected()
                .and_then(|i| self.beyt_results.get(i))
                .or_else(|| self.featured.get(self.beyt_idx))
        } else {
            self.featured.get(self.beyt_idx)
        }
    }

    fn launch_selected(&mut self, terminal: &mut DefaultTerminal) {
        let Some(idx) = self.launch_state.selected() else {
            return;
        };
        let Some(item) = self.launcher.get(idx).cloned() else {
            return;
        };
        if item.gui {
            match Command::new(item.program)
                .args(item.args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(_) => self.status_msg = format!("EXEC::SPAWNED_GUI -> {}", item.label),
                Err(e) => self.status_msg = format!("ERR::{} -> {e}", item.program),
            }
        } else {
            run_interactive_command(terminal, item.program, item.args);
            self.tick();
            self.status_msg = format!("EXEC::EXITED -> {}", item.label);
        }
    }
}

fn run_interactive_command(terminal: &mut DefaultTerminal, program: &str, args: &[&str]) {
    ratatui::restore();
    println!(
        "\x1b[38;2;0;255;65m[HUVAX::EXEC] >> {} {}\x1b[0m\n",
        program,
        args.join(" ")
    );
    match Command::new(program).args(args).status() {
        Ok(status) => println!("\n\x1b[38;2;86;138;104m[EXIT::{status}]\x1b[0m"),
        Err(e) => println!("\n\x1b[38;2;255;42;109m[ERR] {program}: {e}\x1b[0m"),
    }
    print!("\x1b[38;2;0;232;255m>> Press [ENTER] to reconnect to HUVAX::HUB...\x1b[0m");
    let _ = io::stdout().flush();
    let mut buf = String::new();
    let _ = io::stdin().read_line(&mut buf);
    *terminal = ratatui::init();
}

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let mut app = App::new();
    let res = run_loop(&mut terminal, &mut app);
    ratatui::restore();
    res
}

fn run_loop(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    while !app.should_quit {
        if app.last_tick.elapsed() >= Duration::from_secs(1) {
            app.tick();
        }
        let area = terminal.size()?;
        if (app.matrix_enabled || app.matrix_fullscreen)
            && app.last_rain.elapsed() >= Duration::from_millis(110)
        {
            app.rain.step(area.width, area.height);
            app.last_rain = Instant::now();
        }

        terminal.draw(|frame| ui(frame, app))?;

        let poll_ms = if app.matrix_fullscreen || (app.matrix_enabled && app.active_tab == 0) {
            95
        } else {
            240
        };

        if event::poll(Duration::from_millis(poll_ms))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if app.matrix_fullscreen {
                    if matches!(key.code, KeyCode::Char('q')) {
                        app.should_quit = true;
                    } else {
                        app.matrix_fullscreen = false;
                        app.status_msg = "MATRIX::MINIMIZED".to_string();
                    }
                    continue;
                }
                if app.search_mode {
                    handle_search_key(app, key.code);
                    continue;
                }
                match key.code {
                    KeyCode::Char('q') => app.should_quit = true,
                    KeyCode::Char('1') => app.active_tab = 0,
                    KeyCode::Char('2') => app.active_tab = 1,
                    KeyCode::Char('3') => app.active_tab = 2,
                    KeyCode::Char('4') => app.active_tab = 3,
                    KeyCode::Char('5') => app.active_tab = 4,
                    KeyCode::Char('6') => app.active_tab = 5,
                    KeyCode::Char('m') => {
                        app.matrix_fullscreen = true;
                        app.matrix_enabled = true;
                    }
                    KeyCode::Char('M') => {
                        app.matrix_enabled = !app.matrix_enabled;
                        app.status_msg = if app.matrix_enabled {
                            "MATRIX::RAIN_ON".to_string()
                        } else {
                            "MATRIX::RAIN_OFF".to_string()
                        };
                    }
                    KeyCode::Char('g') => {
                        match Command::new("huvax-guide")
                            .stdin(Stdio::null())
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .spawn()
                        {
                            Ok(_) => app.status_msg = "EXEC::HUVAX_GUIDE".to_string(),
                            Err(e) => app.status_msg = format!("ERR::huvax-guide -> {e}"),
                        }
                    }
                    KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                        app.active_tab = (app.active_tab + 1) % TAB_TITLES.len();
                    }
                    KeyCode::BackTab | KeyCode::Left | KeyCode::Char('h') => {
                        app.active_tab = (app.active_tab + TAB_TITLES.len() - 1) % TAB_TITLES.len();
                    }
                    KeyCode::Char('b') | KeyCode::Char('n') => app.next_beyt(),
                    KeyCode::Char('r') => app.refresh_tab(),
                    KeyCode::Char('/') if app.active_tab == 3 => {
                        app.search_mode = true;
                        app.status_msg = "SEARCH::TYPE_QUERY (ENTER=LOCK, ESC=CLEAR)".to_string();
                    }
                    KeyCode::Char('f') if app.active_tab == 3 => {
                        app.use_full_corpus = !app.use_full_corpus;
                        app.update_beyt_filter();
                        app.status_msg = if app.use_full_corpus {
                            "CODEX::MODE=FULL_49K".to_string()
                        } else {
                            "CODEX::MODE=CURATED".to_string()
                        };
                    }
                    KeyCode::Down | KeyCode::Char('j') => match app.active_tab {
                        1 => App::step_list(&mut app.launch_state, app.launcher.len(), 1),
                        2 => App::step_list(&mut app.tools_state, app.tools.len(), 1),
                        3 => App::step_list(&mut app.beyt_list_state, app.beyt_results.len(), 1),
                        5 => App::step_list(&mut app.guide_state, app.guide.len(), 1),
                        _ => {}
                    },
                    KeyCode::Up | KeyCode::Char('k') => match app.active_tab {
                        1 => App::step_list(&mut app.launch_state, app.launcher.len(), -1),
                        2 => App::step_list(&mut app.tools_state, app.tools.len(), -1),
                        3 => App::step_list(&mut app.beyt_list_state, app.beyt_results.len(), -1),
                        5 => App::step_list(&mut app.guide_state, app.guide.len(), -1),
                        _ => {}
                    },
                    KeyCode::Enter => match app.active_tab {
                        0 => {
                            app.active_tab = 1;
                            app.status_msg = "EXEC::SELECT_PAYLOAD".to_string();
                        }
                        1 => app.launch_selected(terminal),
                        4 => {
                            run_interactive_command(terminal, "huvax-doctor", &["--agent"]);
                            app.health = sysinfo::collect_health();
                            app.status_msg = "DIAG::AI_COMPLETE".to_string();
                        }
                        5 => {
                            let _ = Command::new("huvax-guide")
                                .stdin(Stdio::null())
                                .stdout(Stdio::null())
                                .stderr(Stdio::null())
                                .spawn();
                            app.status_msg = "EXEC::HUVAX_GUIDE".to_string();
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn handle_search_key(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Esc => {
            app.search_mode = false;
            app.search_query.clear();
            app.update_beyt_filter();
            app.status_msg = "SEARCH::CLEARED".to_string();
        }
        KeyCode::Enter => {
            app.search_mode = false;
            app.update_beyt_filter();
            app.status_msg = format!("SEARCH::HITS={}", app.beyt_results.len());
        }
        KeyCode::Backspace => {
            app.search_query.pop();
            app.update_beyt_filter();
        }
        KeyCode::Char(ch) => {
            app.search_query.push(ch);
            app.update_beyt_filter();
        }
        _ => {}
    }
}

fn cyber_block<'a>(title: &'a str, accent: Color) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(Style::default().fg(BORDER))
        .style(Style::default().bg(PANEL))
        .title(Span::styled(
            format!("┤ {title} ├"),
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        ))
}

fn load_color(pct: f64) -> Color {
    if pct >= 85.0 {
        ALERT
    } else if pct >= 65.0 {
        AMBER
    } else {
        M_BRIGHT
    }
}

fn ui(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    frame.render_widget(Block::default().style(Style::default().bg(VOID)), area);

    if app.matrix_fullscreen {
        let lines = app.rain.render_lines(area.width, area.height);
        frame.render_widget(Paragraph::new(lines).style(Style::default().bg(VOID)), area);
        // Centered cyber watermark badge
        let badge_w = 46u16.min(area.width.saturating_sub(2));
        let badge_h = 5u16.min(area.height.saturating_sub(2));
        let bx = area.x + (area.width.saturating_sub(badge_w)) / 2;
        let by = area.y + (area.height.saturating_sub(badge_h)) / 2;
        let box_rect = Rect::new(bx, by, badge_w, badge_h);
        let msg = Paragraph::new(vec![
            Line::from(Span::styled(
                "❖ HUVAX::OS // WAKE UP, ENGINEER ❖",
                Style::default().fg(M_HEAD).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                format!("CPU {:>4.1}%  |  RAM {:>4} MiB  |  {}", app.snapshot.cpu_pct, app.snapshot.mem_used_mb, app.snapshot.clock),
                Style::default().fg(M_BRIGHT),
            )),
            Line::from(Span::styled(
                "[press any key to exit matrix]",
                Style::default().fg(MUTED),
            )),
        ])
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Double)
                .border_style(Style::default().fg(M_BRIGHT))
                .style(Style::default().bg(VOID)),
        );
        frame.render_widget(Clear, box_rect);
        frame.render_widget(msg, box_rect);
        return;
    }

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(2),
        ])
        .split(area);

    // Top Phosphor Command Bar
    let pulse = if (app.rain.frame / 4) % 2 == 0 {
        "◉"
    } else {
        "○"
    };
    let tabs = Tabs::new(TAB_TITLES.iter().copied().collect::<Vec<&str>>())
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Double)
                .border_style(Style::default().fg(M_BRIGHT))
                .style(Style::default().bg(PANEL))
                .title(Span::styled(
                    format!(" {pulse} HUVAX::HUB // هووخشتره [v1.5] "),
                    Style::default().fg(M_BRIGHT).add_modifier(Modifier::BOLD),
                ))
                .title_bottom(
                    Line::from(Span::styled(
                        format!(" SYS::{} ", app.snapshot.clock),
                        Style::default().fg(CYAN),
                    ))
                    .right_aligned(),
                ),
        )
        .select(app.active_tab)
        .style(Style::default().fg(MUTED))
        .highlight_style(
            Style::default()
                .fg(VOID)
                .bg(M_BRIGHT)
                .add_modifier(Modifier::BOLD),
        );
    frame.render_widget(tabs, root[0]);

    match app.active_tab {
        0 => render_home(frame, root[1], app),
        1 => render_launch(frame, root[1], app),
        2 => render_tools(frame, root[1], app),
        3 => render_beyt(frame, root[1], app),
        4 => render_doctor(frame, root[1], app),
        _ => render_guide(frame, root[1], app),
    }

    // Bottom Status + Hotkey Bar
    let footer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(root[2]);

    let cursor = if (app.rain.frame / 3) % 2 == 0 {
        "█"
    } else {
        " "
    };
    let status = Paragraph::new(Line::from(vec![
        Span::styled(" root@huvax:~# ", Style::default().fg(M_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled(app.status_msg.as_str(), Style::default().fg(TEXT)),
        Span::styled(format!(" {cursor}"), Style::default().fg(M_BRIGHT)),
    ]))
    .style(Style::default().bg(PANEL));
    frame.render_widget(status, footer[0]);

    let keys = Line::from(vec![
        Span::styled("[1-6/TAB]", Style::default().fg(M_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled(":NAV ", Style::default().fg(MUTED)),
        Span::styled("[j/k]", Style::default().fg(CYAN).add_modifier(Modifier::BOLD)),
        Span::styled(":MOVE ", Style::default().fg(MUTED)),
        Span::styled("[ENTER]", Style::default().fg(M_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled(":EXEC ", Style::default().fg(MUTED)),
        Span::styled("[m]", Style::default().fg(M_HEAD).add_modifier(Modifier::BOLD)),
        Span::styled(":MATRIX ", Style::default().fg(MUTED)),
        Span::styled("[g]", Style::default().fg(AMBER).add_modifier(Modifier::BOLD)),
        Span::styled(":GUIDE ", Style::default().fg(MUTED)),
        Span::styled("[b]", Style::default().fg(AMBER).add_modifier(Modifier::BOLD)),
        Span::styled(":VERSE ", Style::default().fg(MUTED)),
        Span::styled("[/]", Style::default().fg(CYAN).add_modifier(Modifier::BOLD)),
        Span::styled(":GREP ", Style::default().fg(MUTED)),
        Span::styled("[q]", Style::default().fg(ALERT).add_modifier(Modifier::BOLD)),
        Span::styled(":EXIT", Style::default().fg(MUTED)),
    ]);
    frame.render_widget(Paragraph::new(keys).alignment(Alignment::Center), footer[1]);
}

fn render_home(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(9),
            Constraint::Length(5),
            Constraint::Min(6),
        ])
        .split(area);

    // Top row: ASCII Banner + HUVI-BOT + Live Matrix Digital Rain panel!
    let top_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(52),
            Constraint::Percentage(23),
            Constraint::Percentage(25),
        ])
        .split(rows[0]);

    let banner_lines = vec![
        Line::from(Span::styled(
            " ██╗  ██╗██╗   ██╗██╗   ██╗ █████╗ ██╗  ██╗",
            Style::default().fg(M_HEAD).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            " ██║  ██║██║   ██║██║   ██║██╔══██╗╚██╗██╔╝",
            Style::default().fg(M_BRIGHT).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            " ███████║██║   ██║██║   ██║███████║ ╚███╔╝ ",
            Style::default().fg(M_BRIGHT),
        )),
        Line::from(Span::styled(
            " ██╔══██║╚██████╔╝╚██████╔╝██║  ██║ ██╔██╗ ",
            Style::default().fg(M_MID),
        )),
        Line::from(Span::styled(
            " ╚═╝  ╚═╝ ╚═════╝  ╚═════╝ ╚═╝  ╚═╝╚═╝  ╚═╝",
            Style::default().fg(M_DIM),
        )),
        Line::from(vec![
            Span::styled(" HOST::", Style::default().fg(CYAN)),
            Span::styled(&app.snapshot.hostname, Style::default().fg(M_BRIGHT).add_modifier(Modifier::BOLD)),
            Span::styled("  KERNEL::", Style::default().fg(CYAN)),
            Span::styled(&app.snapshot.kernel, Style::default().fg(TEXT)),
        ]),
        Line::from(vec![
            Span::styled(" OS::", Style::default().fg(CYAN)),
            Span::styled(&app.snapshot.os_name, Style::default().fg(AMBER)),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(banner_lines).block(cyber_block("NODE::IDENTITY", M_BRIGHT)),
        top_cols[0],
    );

    let bot_lines = vec![
        Line::from(Span::styled("   ╔═══╗", Style::default().fg(AMBER))),
        Line::from(Span::styled(" ╔═╩═══╩═╗", Style::default().fg(M_BRIGHT))),
        Line::from(vec![
            Span::styled(" ║ ", Style::default().fg(M_BRIGHT)),
            Span::styled("▪   ▪", Style::default().fg(CYAN).add_modifier(Modifier::BOLD)),
            Span::styled(" ║", Style::default().fg(M_BRIGHT)),
        ]),
        Line::from(vec![
            Span::styled(" ║ ", Style::default().fg(M_BRIGHT)),
            Span::styled("█████", Style::default().fg(M_MID)),
            Span::styled(" ║", Style::default().fg(M_BRIGHT)),
        ]),
        Line::from(Span::styled(" ╚═╦═══╦═╝", Style::default().fg(M_BRIGHT))),
        Line::from(Span::styled(
            "HUVI-BOT::ONLINE",
            Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "[m] FULL MATRIX",
            Style::default().fg(MUTED),
        )),
    ];
    frame.render_widget(
        Paragraph::new(bot_lines)
            .alignment(Alignment::Center)
            .block(cyber_block("AGENT", CYAN)),
        top_cols[1],
    );

    // Live Matrix Digital Rain panel
    let rain_inner_w = top_cols[2].width.saturating_sub(2);
    let rain_inner_h = top_cols[2].height.saturating_sub(2);
    let rain_content = if app.matrix_enabled {
        app.rain.render_lines(rain_inner_w, rain_inner_h)
    } else {
        vec![
            Line::from(""),
            Line::from(Span::styled("STREAM PAUSED", Style::default().fg(MUTED))),
            Line::from(Span::styled("[M] TO RESUME", Style::default().fg(M_MID))),
        ]
    };
    frame.render_widget(
        Paragraph::new(rain_content)
            .alignment(Alignment::Left)
            .block(cyber_block("MATRIX::STREAM", M_BRIGHT)),
        top_cols[2],
    );

    // Live Phosphor Gauges
    let gauges_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(34),
            Constraint::Percentage(33),
        ])
        .split(rows[1]);

    let cpu_c = load_color(app.snapshot.cpu_pct);
    let cpu_g = Gauge::default()
        .block(cyber_block("CPU::CORE", cpu_c))
        .gauge_style(Style::default().fg(cpu_c).bg(VOID))
        .ratio((app.snapshot.cpu_pct / 100.0).clamp(0.0, 1.0))
        .label(format!(
            "{:.1}% // LOAD {}",
            app.snapshot.cpu_pct, app.snapshot.load_avg
        ));
    frame.render_widget(cpu_g, gauges_cols[0]);

    let mem_pct = if app.snapshot.mem_total_mb > 0 {
        app.snapshot.mem_used_mb as f64 / app.snapshot.mem_total_mb as f64 * 100.0
    } else {
        0.0
    };
    let mem_c = load_color(mem_pct);
    let mem_g = Gauge::default()
        .block(cyber_block("MEM::HEAP", mem_c))
        .gauge_style(Style::default().fg(mem_c).bg(VOID))
        .ratio((mem_pct / 100.0).clamp(0.0, 1.0))
        .label(format!(
            "{} / {} MiB",
            app.snapshot.mem_used_mb, app.snapshot.mem_total_mb
        ));
    frame.render_widget(mem_g, gauges_cols[1]);

    let dsk_c = load_color(app.snapshot.disk_pct);
    let disk_g = Gauge::default()
        .block(cyber_block("FS::/VAR", dsk_c))
        .gauge_style(Style::default().fg(dsk_c).bg(VOID))
        .ratio((app.snapshot.disk_pct / 100.0).clamp(0.0, 1.0))
        .label(format!(
            "{:.1}/{:.1} GiB ({:.0}%)",
            app.snapshot.disk_used_gb, app.snapshot.disk_total_gb, app.snapshot.disk_pct
        ));
    frame.render_widget(disk_g, gauges_cols[2]);

    // Bottom split: Shahnameh Cipher Card + Telemetry Pulse
    let bot_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(rows[2]);

    let (m1, m2) = app
        .current_beyt()
        .map(|c| (c.m1.as_str(), c.m2.as_str()))
        .unwrap_or(("توانا بود هر که دانا بود", "ز دانش دل پیر برنا بود"));

    let beyt_text = vec![
        Line::from(""),
        Line::from(Span::styled(
            m1,
            Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(m2, Style::default().fg(M_HEAD))),
        Line::from(""),
        Line::from(Span::styled(
            "— حکیم ابوالقاسم فردوسی · شاهنامه  [b: next]",
            Style::default().fg(MUTED),
        )),
    ];
    frame.render_widget(
        Paragraph::new(beyt_text)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true })
            .block(cyber_block("CODEX::FERDOWSI", AMBER)),
        bot_cols[0],
    );

    let ok_tools = app.tools.iter().filter(|t| t.path.is_some()).count();
    let summary_lines = vec![
        Line::from(vec![
            Span::styled(" > UPTIME:    ", Style::default().fg(MUTED)),
            Span::styled(&app.snapshot.uptime, Style::default().fg(M_BRIGHT)),
        ]),
        Line::from(vec![
            Span::styled(" > ARSENAL:   ", Style::default().fg(MUTED)),
            Span::styled(
                format!("{ok_tools}/{} BINARY_OK", app.tools.len()),
                Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled(" > CODEX:     ", Style::default().fg(MUTED)),
            Span::styled(format!("{} VERSES", app.corpus_count), Style::default().fg(AMBER)),
        ]),
        Line::from(vec![
            Span::styled(" > PODMAN:    ", Style::default().fg(MUTED)),
            Span::styled(
                &app.health.podman_socket,
                Style::default().fg(if app.health.podman_socket == "active" {
                    M_BRIGHT
                } else {
                    ALERT
                }),
            ),
        ]),
        Line::from(vec![
            Span::styled(" > BOOT_ERR:  ", Style::default().fg(MUTED)),
            Span::styled(
                app.health.boot_errors.len().to_string(),
                Style::default().fg(if app.health.boot_errors.is_empty() {
                    M_BRIGHT
                } else {
                    ALERT
                }),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            " >> [ENTER] EXEC  |  [m] RAIN  |  [M] TOGGLE",
            Style::default().fg(M_MID),
        )),
    ];
    frame.render_widget(
        Paragraph::new(summary_lines).block(cyber_block("TELEMETRY::PULSE", CYAN)),
        bot_cols[1],
    );
}

fn render_launch(frame: &mut Frame, area: Rect, app: &mut App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
        .split(area);

    let items: Vec<ListItem> = app
        .launcher
        .iter()
        .map(|it| {
            let tag_color = match it.category {
                "AI" => CYAN,
                "SEC" => ALERT,
                "GUI" | "LIT" => AMBER,
                "DEV" => M_BRIGHT,
                _ => MUTED,
            };
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" [{:^3}] ", it.category),
                    Style::default().fg(tag_color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(it.label, Style::default().fg(TEXT)),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(cyber_block("EXEC::LAUNCHPAD [ENTER]", M_BRIGHT))
        .highlight_style(
            Style::default()
                .bg(PANEL_HI)
                .fg(M_HEAD)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");
    frame.render_stateful_widget(list, cols[0], &mut app.launch_state);

    let detail = if let Some(it) = app
        .launch_state
        .selected()
        .and_then(|i| app.launcher.get(i))
    {
        vec![
            Line::from(""),
            Line::from(Span::styled(
                it.label,
                Style::default().fg(M_BRIGHT).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(it.desc, Style::default().fg(TEXT))),
            Line::from(""),
            Line::from(vec![
                Span::styled("MODE:: ", Style::default().fg(MUTED)),
                Span::styled(
                    if it.gui { "DETACHED_GUI" } else { "INTERACTIVE_TTY" },
                    Style::default().fg(if it.gui { AMBER } else { CYAN }),
                ),
            ]),
            Line::from(vec![
                Span::styled("CMD::  ", Style::default().fg(MUTED)),
                Span::styled(
                    format!("{} {}", it.program, it.args.join(" ")),
                    Style::default().fg(M_BRIGHT),
                ),
            ]),
            Line::from(""),
            Line::from(Span::styled(
                ">> HIT [ENTER] TO INVOKE",
                Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
            )),
        ]
    } else {
        vec![Line::from("NULL")]
    };
    frame.render_widget(
        Paragraph::new(detail)
            .wrap(Wrap { trim: true })
            .block(cyber_block("PAYLOAD::INFO", CYAN)),
        cols[1],
    );
}

fn render_tools(frame: &mut Frame, area: Rect, app: &mut App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(6)])
        .split(area);

    let ok_count = app.tools.iter().filter(|t| t.path.is_some()).count();
    let total = app.tools.len().max(1);
    let gauge = Gauge::default()
        .block(cyber_block("ARSENAL::SCAN [r]", M_BRIGHT))
        .gauge_style(Style::default().fg(M_BRIGHT).bg(VOID))
        .ratio((ok_count as f64 / total as f64).clamp(0.0, 1.0))
        .label(format!("{ok_count}/{} ONLINE", app.tools.len()));
    frame.render_widget(gauge, rows[0]);

    let items: Vec<ListItem> = app
        .tools
        .iter()
        .map(|t| {
            let (badge, color, loc) = match &t.path {
                Some(p) => ("[ OK ]", M_BRIGHT, p.as_str()),
                None => ("[MISS]", ALERT, "UNRESOLVED"),
            };
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" {badge} "),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("{:<9}", t.category), Style::default().fg(AMBER)),
                Span::styled(format!("{:<17}", t.name), Style::default().fg(TEXT)),
                Span::styled(loc, Style::default().fg(MUTED)),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(cyber_block("BINARY::MATRIX", CYAN))
        .highlight_style(
            Style::default()
                .bg(PANEL_HI)
                .fg(M_HEAD)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");
    frame.render_stateful_widget(list, rows[1], &mut app.tools_state);
}

fn render_beyt(frame: &mut Frame, area: Rect, app: &mut App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(6),
            Constraint::Min(6),
        ])
        .split(area);

    let mode_lbl = if app.use_full_corpus {
        format!("FULL_49K::{}", app.corpus_count)
    } else {
        format!("CURATED::{}", app.featured.len())
    };
    let search_bar = Paragraph::new(Line::from(vec![
        Span::styled(format!(" [{mode_lbl}]  "), Style::default().fg(CYAN)),
        Span::styled("GREP> ", Style::default().fg(M_BRIGHT)),
        Span::styled(
            if app.search_query.is_empty() {
                "*"
            } else {
                app.search_query.as_str()
            },
            Style::default().fg(TEXT),
        ),
        if app.search_mode {
            Span::styled("█", Style::default().fg(M_BRIGHT))
        } else {
            Span::raw("")
        },
    ]))
    .block(cyber_block(
        if app.search_mode {
            "CODEX::QUERY_ACTIVE"
        } else {
            "CODEX::SEARCH [/ grep, f corpus, b random]"
        },
        if app.search_mode { M_BRIGHT } else { CYAN },
    ));
    frame.render_widget(search_bar, rows[0]);

    let (m1, m2) = app
        .current_beyt()
        .map(|c| (c.m1.as_str(), c.m2.as_str()))
        .unwrap_or(("—", "—"));
    let spotlight = Paragraph::new(vec![
        Line::from(Span::styled(
            m1,
            Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(m2, Style::default().fg(M_HEAD))),
        Line::from(Span::styled(
            "— حکیم ابوالقاسم فردوسی · شاهنامه",
            Style::default().fg(MUTED),
        )),
    ])
    .alignment(Alignment::Center)
    .wrap(Wrap { trim: true })
    .block(cyber_block("CODEX::DECODED", AMBER));
    frame.render_widget(spotlight, rows[1]);

    let items: Vec<ListItem> = app
        .beyt_results
        .iter()
        .map(|c| {
            ListItem::new(Line::from(vec![
                Span::styled(format!(" {} ", c.m1), Style::default().fg(TEXT)),
                Span::styled(" // ", Style::default().fg(M_MID)),
                Span::styled(format!("{} ", c.m2), Style::default().fg(CYAN)),
            ]))
        })
        .collect();
    let list = List::new(items)
        .block(cyber_block("INDEX", BORDER))
        .highlight_style(
            Style::default()
                .bg(PANEL_HI)
                .fg(M_HEAD)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("❖ ");
    frame.render_stateful_widget(list, rows[2], &mut app.beyt_list_state);
}

fn render_doctor(frame: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(46), Constraint::Percentage(54)])
        .split(area);

    let mut info = vec![
        Line::from(vec![
            Span::styled(" OS::     ", Style::default().fg(MUTED)),
            Span::styled(&app.health.os_pretty, Style::default().fg(AMBER)),
        ]),
        Line::from(vec![
            Span::styled(" VER::    ", Style::default().fg(MUTED)),
            Span::styled(&app.health.os_version, Style::default().fg(TEXT)),
        ]),
        Line::from(vec![
            Span::styled(" PODMAN:: ", Style::default().fg(MUTED)),
            Span::styled(
                &app.health.podman_socket,
                Style::default().fg(if app.health.podman_socket == "active" {
                    M_BRIGHT
                } else {
                    ALERT
                }),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            " NET::IPV4_INTERFACES",
            Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
        )),
    ];
    if app.health.ip_addrs.is_empty() {
        info.push(Line::from(Span::styled("  [OFFLINE]", Style::default().fg(ALERT))));
    } else {
        for ip in &app.health.ip_addrs {
            info.push(Line::from(Span::styled(
                format!("  > {ip}"),
                Style::default().fg(M_BRIGHT),
            )));
        }
    }
    info.push(Line::from(""));
    info.push(Line::from(Span::styled(
        " PODMAN::CONTAINERS",
        Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
    )));
    if app.health.containers.is_empty() {
        info.push(Line::from(Span::styled("  (none)", Style::default().fg(MUTED))));
    } else {
        for c in &app.health.containers {
            info.push(Line::from(Span::styled(
                format!("  > {c}"),
                Style::default().fg(M_MID),
            )));
        }
    }
    info.push(Line::from(""));
    info.push(Line::from(Span::styled(
        " >> [ENTER] AI_DIAG  |  [r] RESCAN",
        Style::default().fg(AMBER),
    )));
    frame.render_widget(
        Paragraph::new(info)
            .wrap(Wrap { trim: true })
            .block(cyber_block("DIAG::OVERVIEW", M_BRIGHT)),
        cols[0],
    );

    let err_lines: Vec<Line> = if app.health.boot_errors.is_empty() {
        vec![
            Line::from(""),
            Line::from(Span::styled(
                " [OK] 0 boot-level errors in journalctl -p err -b",
                Style::default().fg(M_BRIGHT).add_modifier(Modifier::BOLD),
            )),
        ]
    } else {
        app.health
            .boot_errors
            .iter()
            .map(|e| {
                let clipped: String = e.chars().take(110).collect();
                Line::from(Span::styled(
                    format!("! {clipped}"),
                    Style::default().fg(ALERT),
                ))
            })
            .collect()
    };
    frame.render_widget(
        Paragraph::new(err_lines)
            .wrap(Wrap { trim: true })
            .block(cyber_block("JOURNAL::ERRORS", ALERT)),
        cols[1],
    );
}

fn render_guide(frame: &mut Frame, area: Rect, app: &mut App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(34), Constraint::Percentage(66)])
        .split(area);

    let items: Vec<ListItem> = app
        .guide
        .iter()
        .map(|s| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" [{:<5}] ", s.badge),
                    Style::default().fg(M_BRIGHT).add_modifier(Modifier::BOLD),
                ),
                Span::styled(s.title_en.as_str(), Style::default().fg(TEXT)),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(cyber_block("MANUAL::CHAPTERS", M_BRIGHT))
        .highlight_style(
            Style::default()
                .bg(PANEL_HI)
                .fg(M_HEAD)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");
    frame.render_stateful_widget(list, cols[0], &mut app.guide_state);

    let mut lines: Vec<Line> = Vec::new();
    if let Some(sec) = app.guide_state.selected().and_then(|i| app.guide.get(i)) {
        lines.push(Line::from(vec![
            Span::styled(
                sec.title_en.as_str(),
                Style::default().fg(M_BRIGHT).add_modifier(Modifier::BOLD),
            ),
            Span::styled("  //  ", Style::default().fg(MUTED)),
            Span::styled(sec.title_fa.as_str(), Style::default().fg(CYAN)),
        ]));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            sec.intro.as_str(),
            Style::default().fg(TEXT),
        )));
        lines.push(Line::from(""));
        for (ct, cb) in &sec.cards {
            lines.push(Line::from(Span::styled(
                format!("> {ct}"),
                Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
            )));
            lines.push(Line::from(Span::styled(
                format!("  {cb}"),
                Style::default().fg(MUTED),
            )));
            lines.push(Line::from(""));
        }
        if !sec.commands.is_empty() {
            lines.push(Line::from(Span::styled(
                "COMMANDS::",
                Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
            )));
            for (cmd, desc) in &sec.commands {
                lines.push(Line::from(vec![
                    Span::styled("  $ ", Style::default().fg(M_BRIGHT)),
                    Span::styled(
                        cmd.as_str(),
                        Style::default().fg(M_HEAD).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(format!("  — {desc}"), Style::default().fg(TEXT)),
                ]));
            }
        }
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            ">> [ENTER]/[g] LAUNCH GRAPHICAL HUVAX GUIDE",
            Style::default().fg(AMBER),
        )));
    } else {
        lines.push(Line::from("NO_DATA"));
    }

    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(cyber_block("MANUAL::BUFFER", CYAN)),
        cols[1],
    );
}

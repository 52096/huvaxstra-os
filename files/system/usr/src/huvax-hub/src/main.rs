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
    Block, BorderType, Borders, Gauge, List, ListItem, ListState, Paragraph, Tabs, Wrap,
};
use ratatui::{DefaultTerminal, Frame};

use data::{Couplet, GuideSection, LaunchItem, ToolStatus};
use sysinfo::{CpuSample, HealthReport, SystemSnapshot};

// HuvaxDark TrueColor Palette
const BG: Color = Color::Rgb(8, 13, 26);
const PANEL: Color = Color::Rgb(15, 23, 42);
const GOLD: Color = Color::Rgb(236, 199, 126);
const CYAN: Color = Color::Rgb(111, 214, 232);
const MINT: Color = Color::Rgb(120, 232, 184);
const ROSE: Color = Color::Rgb(229, 152, 181);
const IVORY: Color = Color::Rgb(243, 239, 230);
const MUTED: Color = Color::Rgb(132, 148, 173);
const BORDER: Color = Color::Rgb(42, 62, 102);

const TAB_TITLES: &[&str] = &[
    " [1] Home ",
    " [2] Launch ",
    " [3] Tools ",
    " [4] Beyt ",
    " [5] Doctor ",
    " [6] Guide ",
];

struct App {
    should_quit: bool,
    active_tab: usize,
    prev_cpu: CpuSample,
    snapshot: SystemSnapshot,
    last_tick: Instant,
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
            .unwrap_or(1337);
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
            status_msg: "Ready — Press Tab/1-6 to navigate, g for GUI Guide, Enter to launch, q to quit".to_string(),
            rng_seed: seed,
        }
    }

    fn next_rand(&mut self) -> usize {
        // Simple deterministic xorshift64 (zero extra crate)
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
                self.status_msg = "Toolchain scan refreshed".to_string();
            }
            4 => {
                self.health = sysinfo::collect_health();
                self.status_msg = "System health report refreshed".to_string();
            }
            _ => {
                self.status_msg = "Telemetry refreshed".to_string();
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
        self.status_msg = "Loaded another Ferdowsi couplet".to_string();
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
                Ok(_) => {
                    self.status_msg = format!("Launched {} (GUI)", item.label);
                }
                Err(e) => {
                    self.status_msg = format!("Failed to launch {}: {e}", item.program);
                }
            }
        } else {
            run_interactive_command(terminal, item.program, item.args);
            self.tick();
            self.status_msg = format!("Returned from {}", item.label);
        }
    }
}

fn run_interactive_command(terminal: &mut DefaultTerminal, program: &str, args: &[&str]) {
    ratatui::restore();
    println!(
        "\x1b[38;5;221m── Huvax Hub: running `{}` {} ──\x1b[0m\n",
        program,
        args.join(" ")
    );
    match Command::new(program).args(args).status() {
        Ok(status) => {
            println!("\n\x1b[2m[exit status: {status}]\x1b[0m");
        }
        Err(e) => {
            println!("\n\x1b[31mFailed to execute `{program}`: {e}\x1b[0m");
        }
    }
    print!("\x1b[38;5;117mPress Enter to return to Huvax Hub...\x1b[0m");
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
        terminal.draw(|frame| ui(frame, app))?;

        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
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
                    KeyCode::Char('g') => {
                        match Command::new("huvax-guide")
                            .stdin(Stdio::null())
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .spawn()
                        {
                            Ok(_) => app.status_msg = "Launched Huvax Guide (desktop app)".to_string(),
                            Err(e) => app.status_msg = format!("Failed to launch huvax-guide: {e}"),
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
                        app.status_msg = "Search mode: type text, Enter to confirm, Esc to clear".to_string();
                    }
                    KeyCode::Char('f') if app.active_tab == 3 => {
                        app.use_full_corpus = !app.use_full_corpus;
                        app.update_beyt_filter();
                        app.status_msg = if app.use_full_corpus {
                            "Showing full Shahnameh corpus (filtered, up to 80)".to_string()
                        } else {
                            "Showing curated Shahnameh couplets".to_string()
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
                            app.status_msg = "Select an app or agent and press Enter".to_string();
                        }
                        1 => app.launch_selected(terminal),
                        4 => {
                            run_interactive_command(terminal, "huvax-doctor", &["--agent"]);
                            app.health = sysinfo::collect_health();
                            app.status_msg = "Finished HUVI-BOT AI diagnostics".to_string();
                        }
                        5 => {
                            let _ = Command::new("huvax-guide")
                                .stdin(Stdio::null())
                                .stdout(Stdio::null())
                                .stderr(Stdio::null())
                                .spawn();
                            app.status_msg = "Opened Huvax Guide (desktop app)".to_string();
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
            app.status_msg = "Search cleared".to_string();
        }
        KeyCode::Enter => {
            app.search_mode = false;
            app.update_beyt_filter();
            app.status_msg = format!("{} matching couplet(s)", app.beyt_results.len());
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

fn card_block<'a>(title: &'a str, accent: Color) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER))
        .style(Style::default().bg(PANEL))
        .title(Span::styled(
            format!(" {title} "),
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        ))
}

fn ui(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    frame.render_widget(Block::default().style(Style::default().bg(BG)), area);

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(2),
        ])
        .split(area);

    // Top Navigation Bar
    let tabs = Tabs::new(TAB_TITLES.iter().copied().collect::<Vec<&str>>())
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(GOLD))
                .style(Style::default().bg(PANEL))
                .title(Span::styled(
                    " ❖ HUVAX HUB · هووخشتره ",
                    Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
                ))
                .title_bottom(Line::from(Span::styled(
                    format!(" {} ", app.snapshot.clock),
                    Style::default().fg(MUTED),
                )).right_aligned()),
        )
        .select(app.active_tab)
        .style(Style::default().fg(MUTED))
        .highlight_style(
            Style::default()
                .fg(Color::Rgb(16, 12, 4))
                .bg(GOLD)
                .add_modifier(Modifier::BOLD),
        );
    frame.render_widget(tabs, root[0]);

    // Active Page Body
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

    let status = Paragraph::new(Line::from(vec![
        Span::styled(" ● ", Style::default().fg(MINT)),
        Span::styled(app.status_msg.as_str(), Style::default().fg(IVORY)),
    ]))
    .style(Style::default().bg(PANEL));
    frame.render_widget(status, footer[0]);

    let keys = Line::from(vec![
        Span::styled(" [1-6/Tab] ", Style::default().fg(GOLD).add_modifier(Modifier::BOLD)),
        Span::styled("Pages  ", Style::default().fg(MUTED)),
        Span::styled("[j/k] ", Style::default().fg(CYAN).add_modifier(Modifier::BOLD)),
        Span::styled("Move  ", Style::default().fg(MUTED)),
        Span::styled("[Enter] ", Style::default().fg(MINT).add_modifier(Modifier::BOLD)),
        Span::styled("Run  ", Style::default().fg(MUTED)),
        Span::styled("[g] ", Style::default().fg(GOLD).add_modifier(Modifier::BOLD)),
        Span::styled("GUI Guide  ", Style::default().fg(MUTED)),
        Span::styled("[b] ", Style::default().fg(GOLD).add_modifier(Modifier::BOLD)),
        Span::styled("Beyt  ", Style::default().fg(MUTED)),
        Span::styled("[/] ", Style::default().fg(CYAN).add_modifier(Modifier::BOLD)),
        Span::styled("Search  ", Style::default().fg(MUTED)),
        Span::styled("[q] ", Style::default().fg(ROSE).add_modifier(Modifier::BOLD)),
        Span::styled("Quit", Style::default().fg(MUTED)),
    ]);
    frame.render_widget(Paragraph::new(keys).alignment(Alignment::Center), footer[1]);
}

fn render_home(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),
            Constraint::Length(5),
            Constraint::Min(6),
        ])
        .split(area);

    // Banner + HUVI-BOT ASCII Mascot
    let top_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(68), Constraint::Percentage(32)])
        .split(rows[0]);

    let banner_lines = vec![
        Line::from(Span::styled(
            "  ╦ ╦╦ ╦╦  ╦╔═╗═╗ ╦  ╔═╗╔═╗",
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "  ╠═╣║ ║╚╗╔╝╠═╣╔╩╦╝  ║ ║╚═╗",
            Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "  ╩ ╩╚═╝ ╚╝ ╩ ╩╩ ╚═  ╚═╝╚═╝",
            Style::default().fg(MINT).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  OS: ", Style::default().fg(GOLD)),
            Span::styled(&app.snapshot.os_name, Style::default().fg(IVORY)),
        ]),
        Line::from(vec![
            Span::styled("  Host: ", Style::default().fg(GOLD)),
            Span::styled(&app.snapshot.hostname, Style::default().fg(CYAN)),
            Span::styled("   Kernel: ", Style::default().fg(GOLD)),
            Span::styled(&app.snapshot.kernel, Style::default().fg(MUTED)),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(banner_lines).block(card_block("Command Center", GOLD)),
        top_cols[0],
    );

    let bot_lines = vec![
        Line::from(Span::styled("      ╭───╮", Style::default().fg(GOLD))),
        Line::from(Span::styled("   ╭──┴───┴──╮", Style::default().fg(CYAN))),
        Line::from(vec![
            Span::styled("   │ ", Style::default().fg(CYAN)),
            Span::styled("◉   ◉", Style::default().fg(MINT).add_modifier(Modifier::BOLD)),
            Span::styled(" │", Style::default().fg(CYAN)),
        ]),
        Line::from(vec![
            Span::styled("   │  ", Style::default().fg(CYAN)),
            Span::styled("◡◡◡", Style::default().fg(ROSE)),
            Span::styled("  │", Style::default().fg(CYAN)),
        ]),
        Line::from(Span::styled("   ╰──┬───┬──╯", Style::default().fg(CYAN))),
        Line::from(Span::styled(
            "   HUVI-BOT Ready",
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
        )),
    ];
    frame.render_widget(
        Paragraph::new(bot_lines)
            .alignment(Alignment::Center)
            .block(card_block("Companion", CYAN)),
        top_cols[1],
    );

    // Live Telemetry Gauges
    let gauges_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(34),
            Constraint::Percentage(33),
        ])
        .split(rows[1]);

    let cpu_ratio = (app.snapshot.cpu_pct / 100.0).clamp(0.0, 1.0);
    let cpu_g = Gauge::default()
        .block(card_block("CPU Load", CYAN))
        .gauge_style(Style::default().fg(CYAN).bg(BG))
        .ratio(cpu_ratio)
        .label(format!(
            "{:.1}%  (load {})",
            app.snapshot.cpu_pct, app.snapshot.load_avg
        ));
    frame.render_widget(cpu_g, gauges_cols[0]);

    let mem_ratio = if app.snapshot.mem_total_mb > 0 {
        (app.snapshot.mem_used_mb as f64 / app.snapshot.mem_total_mb as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mem_g = Gauge::default()
        .block(card_block("Memory (RAM)", MINT))
        .gauge_style(Style::default().fg(MINT).bg(BG))
        .ratio(mem_ratio)
        .label(format!(
            "{} / {} MiB",
            app.snapshot.mem_used_mb, app.snapshot.mem_total_mb
        ));
    frame.render_widget(mem_g, gauges_cols[1]);

    let disk_ratio = (app.snapshot.disk_pct / 100.0).clamp(0.0, 1.0);
    let disk_g = Gauge::default()
        .block(card_block("Storage (/var)", GOLD))
        .gauge_style(Style::default().fg(GOLD).bg(BG))
        .ratio(disk_ratio)
        .label(format!(
            "{:.1} / {:.1} GiB ({:.0}%)",
            app.snapshot.disk_used_gb, app.snapshot.disk_total_gb, app.snapshot.disk_pct
        ));
    frame.render_widget(disk_g, gauges_cols[2]);

    // Bottom split: Ferdowsi Couplet + Quick Summary
    let bot_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
        .split(rows[2]);

    let (m1, m2) = app
        .current_beyt()
        .map(|c| (c.m1.as_str(), c.m2.as_str()))
        .unwrap_or(("توانا بود هر که دانا بود", "ز دانش دل پیر برنا بود"));

    let beyt_text = vec![
        Line::from(""),
        Line::from(Span::styled(
            m1,
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(m2, Style::default().fg(CYAN))),
        Line::from(""),
        Line::from(Span::styled(
            "— حکیم ابوالقاسم فردوسی · شاهنامه  (press [b] for next)",
            Style::default().fg(MUTED),
        )),
    ];
    frame.render_widget(
        Paragraph::new(beyt_text)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true })
            .block(card_block("Shahnameh · بیت", GOLD)),
        bot_cols[0],
    );

    let ok_tools = app.tools.iter().filter(|t| t.path.is_some()).count();
    let summary_lines = vec![
        Line::from(vec![
            Span::styled("  Uptime:      ", Style::default().fg(MUTED)),
            Span::styled(&app.snapshot.uptime, Style::default().fg(IVORY)),
        ]),
        Line::from(vec![
            Span::styled("  Toolchain:   ", Style::default().fg(MUTED)),
            Span::styled(
                format!("{ok_tools} / {} ready", app.tools.len()),
                Style::default().fg(MINT).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Shahnameh:   ", Style::default().fg(MUTED)),
            Span::styled(
                format!("{} offline couplets", app.corpus_count),
                Style::default().fg(GOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Podman:      ", Style::default().fg(MUTED)),
            Span::styled(
                &app.health.podman_socket,
                Style::default().fg(if app.health.podman_socket == "active" {
                    MINT
                } else {
                    ROSE
                }),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Boot Errors: ", Style::default().fg(MUTED)),
            Span::styled(
                app.health.boot_errors.len().to_string(),
                Style::default().fg(if app.health.boot_errors.is_empty() {
                    MINT
                } else {
                    ROSE
                }),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "  Tip: Press [Enter] to open Launchpad",
            Style::default().fg(CYAN),
        )),
    ];
    frame.render_widget(
        Paragraph::new(summary_lines).block(card_block("System Pulse", MINT)),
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
                "SEC" => ROSE,
                "GUI" => GOLD,
                "LIT" => GOLD,
                "DEV" => MINT,
                _ => MUTED,
            };
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" [{:^3}] ", it.category),
                    Style::default().fg(tag_color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(it.label, Style::default().fg(IVORY)),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(card_block("Quick Launchpad (Enter to run)", GOLD))
        .highlight_style(
            Style::default()
                .bg(Color::Rgb(26, 46, 78))
                .fg(GOLD)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");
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
                Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(it.desc, Style::default().fg(IVORY))),
            Line::from(""),
            Line::from(vec![
                Span::styled("Mode:    ", Style::default().fg(MUTED)),
                Span::styled(
                    if it.gui {
                        "GUI (detached)"
                    } else {
                        "Terminal (interactive)"
                    },
                    Style::default().fg(if it.gui { GOLD } else { CYAN }),
                ),
            ]),
            Line::from(vec![
                Span::styled("Command: ", Style::default().fg(MUTED)),
                Span::styled(
                    format!("{} {}", it.program, it.args.join(" ")),
                    Style::default().fg(MINT),
                ),
            ]),
            Line::from(""),
            Line::from(Span::styled(
                "Press [Enter] to launch now",
                Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
            )),
        ]
    } else {
        vec![Line::from("No item selected")]
    };
    frame.render_widget(
        Paragraph::new(detail)
            .wrap(Wrap { trim: true })
            .block(card_block("Selected Action", CYAN)),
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
        .block(card_block("CS / Security / Agentic Toolchain", MINT))
        .gauge_style(Style::default().fg(MINT).bg(BG))
        .ratio((ok_count as f64 / total as f64).clamp(0.0, 1.0))
        .label(format!(
            "{ok_count} / {} installed  (press [r] to rescan)",
            app.tools.len()
        ));
    frame.render_widget(gauge, rows[0]);

    let items: Vec<ListItem> = app
        .tools
        .iter()
        .map(|t| {
            let (badge, color, loc) = match &t.path {
                Some(p) => ("[ OK ]", MINT, p.as_str()),
                None => ("[MISS]", ROSE, "not found in PATH"),
            };
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" {badge} "),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("{:<9}", t.category), Style::default().fg(GOLD)),
                Span::styled(format!("{:<17}", t.name), Style::default().fg(IVORY)),
                Span::styled(loc, Style::default().fg(MUTED)),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(card_block("Installed Binaries", CYAN))
        .highlight_style(
            Style::default()
                .bg(Color::Rgb(22, 38, 66))
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");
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
        format!("Full Corpus ({})", app.corpus_count)
    } else {
        format!("Curated ({})", app.featured.len())
    };
    let search_title = if app.search_mode {
        "Search Shahnameh (typing...)"
    } else {
        "Search Shahnameh ([/] search, [f] toggle full corpus, [b] random)"
    };
    let search_bar = Paragraph::new(Line::from(vec![
        Span::styled(format!(" [{mode_lbl}]  "), Style::default().fg(CYAN)),
        Span::styled("Query: ", Style::default().fg(GOLD)),
        Span::styled(
            if app.search_query.is_empty() {
                "(all)"
            } else {
                app.search_query.as_str()
            },
            Style::default().fg(IVORY),
        ),
        if app.search_mode {
            Span::styled("▌", Style::default().fg(GOLD))
        } else {
            Span::raw("")
        },
    ]))
    .block(
        card_block(search_title, if app.search_mode { GOLD } else { CYAN }),
    );
    frame.render_widget(search_bar, rows[0]);

    let (m1, m2) = app
        .current_beyt()
        .map(|c| (c.m1.as_str(), c.m2.as_str()))
        .unwrap_or(("—", "—"));
    let spotlight = Paragraph::new(vec![
        Line::from(Span::styled(
            m1,
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(m2, Style::default().fg(CYAN))),
        Line::from(Span::styled(
            "— حکیم ابوالقاسم فردوسی · شاهنامه",
            Style::default().fg(MUTED),
        )),
    ])
    .alignment(Alignment::Center)
    .wrap(Wrap { trim: true })
    .block(card_block("Spotlight", GOLD));
    frame.render_widget(spotlight, rows[1]);

    let items: Vec<ListItem> = app
        .beyt_results
        .iter()
        .map(|c| {
            ListItem::new(Line::from(vec![
                Span::styled(format!(" {} ", c.m1), Style::default().fg(IVORY)),
                Span::styled(" / ", Style::default().fg(GOLD)),
                Span::styled(format!("{} ", c.m2), Style::default().fg(CYAN)),
            ]))
        })
        .collect();
    let list = List::new(items)
        .block(card_block("Couplets", BORDER))
        .highlight_style(
            Style::default()
                .bg(Color::Rgb(28, 36, 62))
                .fg(GOLD)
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
            Span::styled("  OS Release:    ", Style::default().fg(MUTED)),
            Span::styled(&app.health.os_pretty, Style::default().fg(GOLD)),
        ]),
        Line::from(vec![
            Span::styled("  Version ID:    ", Style::default().fg(MUTED)),
            Span::styled(&app.health.os_version, Style::default().fg(IVORY)),
        ]),
        Line::from(vec![
            Span::styled("  Podman Socket: ", Style::default().fg(MUTED)),
            Span::styled(
                &app.health.podman_socket,
                Style::default().fg(if app.health.podman_socket == "active" {
                    MINT
                } else {
                    ROSE
                }),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "  Active IPv4 Interfaces:",
            Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
        )),
    ];
    if app.health.ip_addrs.is_empty() {
        info.push(Line::from(Span::styled(
            "    (none detected)",
            Style::default().fg(ROSE),
        )));
    } else {
        for ip in &app.health.ip_addrs {
            info.push(Line::from(Span::styled(
                format!("    • {ip}"),
                Style::default().fg(IVORY),
            )));
        }
    }
    info.push(Line::from(""));
    info.push(Line::from(Span::styled(
        "  Podman Containers:",
        Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
    )));
    if app.health.containers.is_empty() {
        info.push(Line::from(Span::styled(
            "    (none running/created)",
            Style::default().fg(MUTED),
        )));
    } else {
        for c in &app.health.containers {
            info.push(Line::from(Span::styled(
                format!("    • {c}"),
                Style::default().fg(MINT),
            )));
        }
    }
    info.push(Line::from(""));
    info.push(Line::from(Span::styled(
        "  Press [Enter] for HUVI-BOT AI Diagnosis  |  [r] Refresh",
        Style::default().fg(GOLD),
    )));
    frame.render_widget(
        Paragraph::new(info)
            .wrap(Wrap { trim: true })
            .block(card_block("Health Overview", MINT)),
        cols[0],
    );

    let err_lines: Vec<Line> = if app.health.boot_errors.is_empty() {
        vec![
            Line::from(""),
            Line::from(Span::styled(
                "  ✓ No boot-level errors reported by journalctl -p err -b",
                Style::default().fg(MINT).add_modifier(Modifier::BOLD),
            )),
        ]
    } else {
        app.health
            .boot_errors
            .iter()
            .map(|e| {
                let clipped: String = e.chars().take(110).collect();
                Line::from(Span::styled(
                    format!("• {clipped}"),
                    Style::default().fg(ROSE),
                ))
            })
            .collect()
    };
    frame.render_widget(
        Paragraph::new(err_lines)
            .wrap(Wrap { trim: true })
            .block(card_block("Recent Boot Errors (journalctl)", ROSE)),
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
                    Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
                ),
                Span::styled(s.title_en.as_str(), Style::default().fg(IVORY)),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(card_block("Handbook Chapters (j/k)", GOLD))
        .highlight_style(
            Style::default()
                .bg(Color::Rgb(28, 38, 66))
                .fg(GOLD)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");
    frame.render_stateful_widget(list, cols[0], &mut app.guide_state);

    let mut lines: Vec<Line> = Vec::new();
    if let Some(sec) = app.guide_state.selected().and_then(|i| app.guide.get(i)) {
        lines.push(Line::from(vec![
            Span::styled(
                sec.title_en.as_str(),
                Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
            ),
            Span::styled("  ·  ", Style::default().fg(MUTED)),
            Span::styled(sec.title_fa.as_str(), Style::default().fg(CYAN)),
        ]));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            sec.intro.as_str(),
            Style::default().fg(IVORY),
        )));
        lines.push(Line::from(""));

        for (ct, cb) in &sec.cards {
            lines.push(Line::from(Span::styled(
                format!("▸ {ct}"),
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
                "Commands:",
                Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
            )));
            for (cmd, desc) in &sec.commands {
                lines.push(Line::from(vec![
                    Span::styled("  $ ", Style::default().fg(GOLD)),
                    Span::styled(
                        cmd.as_str(),
                        Style::default().fg(MINT).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(format!("  — {desc}"), Style::default().fg(IVORY)),
                ]));
            }
        }

        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Press [Enter] or [g] to open the full graphical Huvax Guide app",
            Style::default().fg(GOLD),
        )));
    } else {
        lines.push(Line::from("No handbook sections loaded."));
    }

    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(card_block("Chapter Details", CYAN)),
        cols[1],
    );
}

use std::env;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct LaunchItem {
    pub category: &'static str,
    pub label: &'static str,
    pub desc: &'static str,
    pub program: &'static str,
    pub args: &'static [&'static str],
    pub gui: bool,
}

#[derive(Clone, Debug)]
pub struct ToolStatus {
    pub category: &'static str,
    pub name: &'static str,
    pub path: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Couplet {
    pub m1: String,
    pub m2: String,
}

#[derive(Clone, Debug)]
pub struct GuideSection {
    pub title_en: String,
    pub title_fa: String,
    pub badge: String,
    pub intro: String,
    pub cards: Vec<(String, String)>,
    pub commands: Vec<(String, String)>,
}

pub fn launcher_items() -> Vec<LaunchItem> {
    vec![
        LaunchItem {
            category: "AI",
            label: "OpenCode AI Agent",
            desc: "Interactive agentic coding CLI in current terminal",
            program: "opencode",
            args: &[],
            gui: false,
        },
        LaunchItem {
            category: "AI",
            label: "HUVI-BOT AI Diagnostics",
            desc: "Collect boot/system errors and ask OpenCode to diagnose",
            program: "huvax-doctor",
            args: &["--agent"],
            gui: false,
        },
        LaunchItem {
            category: "AI",
            label: "System Diagnostics (doctor)",
            desc: "Print Huvax OS health, services, and tooling summary",
            program: "huvax-doctor",
            args: &[],
            gui: false,
        },
        LaunchItem {
            category: "AI",
            label: "AI Agents Manager",
            desc: "List pre-installed and lazy-loadable coding agents",
            program: "huvax-agent",
            args: &["list"],
            gui: false,
        },
        LaunchItem {
            category: "AI",
            label: "Start Local AI (Ollama)",
            desc: "Run isolated Ollama container via Podman on :11434",
            program: "ujust",
            args: &["setup-local-ai"],
            gui: false,
        },
        LaunchItem {
            category: "SEC",
            label: "Kali Linux Lab (Distrobox)",
            desc: "Enter isolated security container workspace",
            program: "huvax-kali",
            args: &[],
            gui: false,
        },
        LaunchItem {
            category: "LAB",
            label: "Verify Lab Toolchain",
            desc: "Run ujust verify-lab across CS & Security tools",
            program: "ujust",
            args: &["verify-lab"],
            gui: false,
        },
        LaunchItem {
            category: "GUI",
            label: "Huvax Link (P2P Comms)",
            desc: "Serverless E2EE chat, file drop, voice calls & mesh rooms",
            program: "huvax-link-ui",
            args: &[],
            gui: true,
        },
        LaunchItem {
            category: "GUI",
            label: "Huvax Store",
            desc: "Open graphical catalog & Flathub/ujust installer",
            program: "huvax-store",
            args: &[],
            gui: true,
        },
        LaunchItem {
            category: "GUI",
            label: "Huvax Arcade",
            desc: "Open offline/online Sega Genesis retro game center",
            program: "huvax-arcade",
            args: &[],
            gui: true,
        },
        LaunchItem {
            category: "GUI",
            label: "Huvax Shahnameh Reader",
            desc: "Open modern literary reader for 49,608 couplets",
            program: "huvax-shahnameh",
            args: &[],
            gui: true,
        },
        LaunchItem {
            category: "LIT",
            label: "Random Couplet (Full Corpus)",
            desc: "Print a random verse from the full Shahnameh",
            program: "huvax-beyt",
            args: &["--all"],
            gui: false,
        },
        LaunchItem {
            category: "DEV",
            label: "Neovim Editor",
            desc: "Launch Neovim in the terminal",
            program: "nvim",
            args: &[],
            gui: false,
        },
        LaunchItem {
            category: "DEV",
            label: "TMUX Multiplexer",
            desc: "Start or attach to a terminal workspace",
            program: "tmux",
            args: &[],
            gui: false,
        },
        LaunchItem {
            category: "SYS",
            label: "Resource Monitor (btop)",
            desc: "Interactive CPU, RAM, disk, and process monitor",
            program: "btop",
            args: &[],
            gui: false,
        },
        LaunchItem {
            category: "SYS",
            label: "OS Atomic Status",
            desc: "Inspect deployed immutable OS image & updates",
            program: "rpm-ostree",
            args: &["status"],
            gui: false,
        },
    ]
}

fn find_in_path(cmd: &str) -> Option<String> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(cmd);
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().into_owned());
        }
    }
    None
}

pub fn scan_tools() -> Vec<ToolStatus> {
    const SPECS: &[(&str, &str)] = &[
        ("Agentic", "opencode"),
        ("Agentic", "huvax-hub"),
        ("Network", "huvax-link"),
        ("Network", "huvax-link-ui"),
        ("Agentic", "huvax-doctor"),
        ("Agentic", "huvax-agent"),
        ("Agentic", "huvax-store"),
        ("Agentic", "huvax-arcade"),
        ("Agentic", "huvax-shahnameh"),
        ("Agentic", "huvax-beyt"),
        ("Agentic", "huvax-tray"),
        ("Dev", "gcc"),
        ("Dev", "g++"),
        ("Dev", "clang"),
        ("Dev", "gdb"),
        ("Dev", "python3"),
        ("Dev", "go"),
        ("Dev", "rustc"),
        ("Dev", "cargo"),
        ("Dev", "node"),
        ("Dev", "npm"),
        ("Dev", "tsc"),
        ("Dev", "bun"),
        ("Dev", "javac"),
        ("Dev", "nvim"),
        ("Dev", "tmux"),
        ("Dev", "zsh"),
        ("Dev", "podman"),
        ("Dev", "distrobox"),
        ("Network", "wireshark"),
        ("Network", "nmap"),
        ("Network", "tcpdump"),
        ("Security", "radare2"),
        ("Security", "binwalk"),
        ("Security", "sqlmap"),
        ("Security", "john"),
        ("Security", "hashcat"),
        ("Security", "hydra"),
        ("Security", "aircrack-ng"),
        ("Research", "xelatex"),
        ("Research", "octave"),
        ("Research", "R"),
        ("Research", "pandoc"),
    ];
    SPECS
        .iter()
        .map(|(cat, name)| ToolStatus {
            category: cat,
            name,
            path: find_in_path(name),
        })
        .collect()
}

fn fallback_couplets() -> Vec<Couplet> {
    vec![
        Couplet {
            m1: "توانا بود هر که دانا بود".to_string(),
            m2: "ز دانش دل پیر برنا بود".to_string(),
        },
        Couplet {
            m1: "پی افکندم از نظم کاخی بلند".to_string(),
            m2: "که از باد و باران نیابد گزند".to_string(),
        },
        Couplet {
            m1: "بناهای آباد گردد خراب".to_string(),
            m2: "ز باران و از تابش آفتاب".to_string(),
        },
        Couplet {
            m1: "به نام خداوند جان و خرد".to_string(),
            m2: "کزین برتر اندیشه برنگذرد".to_string(),
        },
        Couplet {
            m1: "جهان یادگار است و ما رفتنی".to_string(),
            m2: "به گیتی نماند به جز مردمی".to_string(),
        },
        Couplet {
            m1: "خرد رهنمای و خرد دلگشای".to_string(),
            m2: "خرد دست گیرد به هر دو سرای".to_string(),
        },
    ]
}

/// Zero-dependency parser tailored for featured.json's `"couplets": [["m1","m2"], ...]` array.
pub fn load_featured_couplets() -> Vec<Couplet> {
    let path = Path::new("/usr/share/huvax/shahnameh/featured.json");
    let Ok(text) = fs::read_to_string(path) else {
        return fallback_couplets();
    };
    let Some(start_idx) = text.find("\"couplets\"") else {
        return fallback_couplets();
    };
    let slice = &text[start_idx..];
    let Some(arr_open) = slice.find('[') else {
        return fallback_couplets();
    };
    let inner = &slice[arr_open + 1..];

    let mut strings: Vec<String> = Vec::new();
    let mut chars = inner.chars().peekable();
    let mut depth: i32 = 1;
    while let Some(c) = chars.next() {
        match c {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            '"' if depth == 2 => {
                let mut s = String::new();
                while let Some(sc) = chars.next() {
                    if sc == '\\' {
                        if let Some(esc) = chars.next() {
                            match esc {
                                'n' => s.push('\n'),
                                't' => s.push('\t'),
                                other => s.push(other),
                            }
                        }
                    } else if sc == '"' {
                        break;
                    } else {
                        s.push(sc);
                    }
                }
                strings.push(s);
            }
            _ => {}
        }
    }

    let mut out = Vec::new();
    for pair in strings.chunks_exact(2) {
        out.push(Couplet {
            m1: pair[0].clone(),
            m2: pair[1].clone(),
        });
    }
    if out.is_empty() {
        fallback_couplets()
    } else {
        out
    }
}

pub fn load_full_corpus_limited(query: &str, limit: usize) -> Vec<Couplet> {
    let path = Path::new("/usr/share/huvax/shahnameh/shahnameh.txt");
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let q = query.trim();
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some((m1, m2)) = line.split_once('\t') {
            if q.is_empty() || m1.contains(q) || m2.contains(q) {
                out.push(Couplet {
                    m1: m1.trim().to_string(),
                    m2: m2.trim().to_string(),
                });
                if out.len() >= limit {
                    break;
                }
            }
        }
    }
    out
}

pub fn count_corpus_lines() -> usize {
    let path = Path::new("/usr/share/huvax/shahnameh/shahnameh.txt");
    fs::read_to_string(path)
        .ok()
        .map(|s| s.lines().filter(|l| l.contains('\t')).count())
        .unwrap_or(0)
}

pub fn load_guide_sections() -> Vec<GuideSection> {
    let path = Path::new("/usr/share/huvax/guide/guide-cli.tsv");
    let Ok(text) = fs::read_to_string(path) else {
        return vec![GuideSection {
            title_en: "Quick Start".to_string(),
            title_fa: "شروع سریع".to_string(),
            badge: "Ref".to_string(),
            intro: "Run `huvax-guide` for the desktop handbook or `ujust --list` for commands.".to_string(),
            cards: vec![(
                "Huvax OS Commands".to_string(),
                "hub, opencode, ujust verify-lab, ujust diagnose-ai, ujust kali-lab, huvax-store, huvax-arcade, huvax-shahnameh".to_string(),
            )],
            commands: vec![
                ("huvax-guide".to_string(), "Open desktop handbook".to_string()),
                ("ujust verify-lab".to_string(), "Verify installed CS/security tools".to_string()),
            ],
        }];
    };

    let mut sections: Vec<GuideSection> = Vec::new();
    let mut index_map: Vec<String> = Vec::new();

    for line in text.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 4 {
            continue;
        }
        match cols[0] {
            "S" if cols.len() >= 6 => {
                index_map.push(cols[1].to_string());
                sections.push(GuideSection {
                    title_en: cols[2].to_string(),
                    title_fa: cols[3].to_string(),
                    badge: cols[4].to_string(),
                    intro: cols[5].to_string(),
                    cards: Vec::new(),
                    commands: Vec::new(),
                });
            }
            "C" => {
                if let Some(pos) = index_map.iter().position(|id| id == cols[1]) {
                    sections[pos]
                        .cards
                        .push((cols[2].to_string(), cols[3].to_string()));
                }
            }
            "X" => {
                if let Some(pos) = index_map.iter().position(|id| id == cols[1]) {
                    sections[pos]
                        .commands
                        .push((cols[2].to_string(), cols[3].to_string()));
                }
            }
            _ => {}
        }
    }
    sections
}

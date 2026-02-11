// tube-cli v0.1.1 - UI Bug Fixed & Search Limit Expanded
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};
use serde_json::Value;
use std::io;
use std::process::{Command, Stdio}; // Stdio 추가
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

struct App {
    query: String,
    results: Vec<(String, String, String)>,
    searching: bool,
    selected_index: usize,
    search_limit: u32,
}

impl App {
    fn new() -> Self {
        Self {
            query: String::new(),
            results: Vec::new(),
            searching: false,
            selected_index: 0,
            search_limit: 100, // 100개로 화끈하게 증량! 🚀
        }
    }
}

fn main() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let app = Arc::new(Mutex::new(App::new()));

    loop {
        let app_ui = Arc::clone(&app);
        
        terminal.draw(move |f| {
            let app_guard = app_ui.lock().unwrap();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(1), Constraint::Length(3)])
                .split(f.area());

            let main_block = Block::default()
                .title(" Tube CLI v0.1.1 - 100 Search Results ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan));

            if app_guard.searching {
                let loading = Paragraph::new("\n\n📡 100개의 검색 결과를 가져오는 중... 조금 걸릴 수 있어요!")
                    .block(main_block)
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(Color::Yellow));
                f.render_widget(loading, chunks[0]);
            } else if app_guard.results.is_empty() {
                let welcome = Paragraph::new(format!(
                    "검색어를 입력하세요 (최대 100개 검색) 🚀\n\n현재 입력: {}\n\nq: 종료 / Enter: 검색 / ↑↓: 선택",
                    app_guard.query
                ))
                .block(main_block)
                .alignment(Alignment::Center);
                f.render_widget(welcome, chunks[0]);
            } else {
                let items: Vec<ListItem> = app_guard.results
                    .iter()
                    .enumerate()
                    .map(|(i, (title, uploader, _))| {
                        ListItem::new(format!("{:03}. {}  •  {}", i + 1, title, uploader))
                    })
                    .collect();

                let list = List::new(items)
                    .block(main_block)
                    .highlight_style(Style::default().fg(Color::Yellow).bg(Color::Rgb(50, 50, 50)).add_modifier(Modifier::BOLD))
                    .highlight_symbol("▶ ");

                let mut state = ListState::default();
                state.select(Some(app_guard.selected_index));
                f.render_stateful_widget(list, chunks[0], &mut state);
            }

            let input_block = Block::default()
                .title(" 검색어 입력 ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow));
            let input_text = Paragraph::new(format!("> {}", app_guard.query));
            f.render_widget(input_text.block(input_block), chunks[1]);
        })?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    let app_thread = Arc::clone(&app);
                    let mut app_guard = app.lock().unwrap();

                    match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                        KeyCode::Char(c) if !app_guard.searching => app_guard.query.push(c),
                        KeyCode::Backspace if !app_guard.searching => { app_guard.query.pop(); },

                        KeyCode::Enter => {
                            if !app_guard.searching && !app_guard.query.is_empty() {
                                app_guard.searching = true;
                                let q = app_guard.query.clone();
                                let limit = app_guard.search_limit;
                                
                                thread::spawn(move || {
                                    let output = Command::new("yt-dlp")
                                        .arg(format!("ytsearch{}:{}", limit, q))
                                        .arg("--dump-json")
                                        .arg("--no-warnings")
                                        .arg("--flat-playlist")
                                        .output();

                                    let mut new_results = Vec::new();
                                    if let Ok(out) = output {
                                        let stdout = String::from_utf8_lossy(&out.stdout);
                                        for line in stdout.lines() {
                                            if let Ok(json) = serde_json::from_str::<Value>(line) {
                                                let title = json["title"].as_str().unwrap_or("Unknown").to_string();
                                                let uploader = json["uploader"].as_str().unwrap_or("Unknown").to_string();
                                                let url = json["webpage_url"].as_str().unwrap_or("").to_string();
                                                if !url.is_empty() {
                                                    new_results.push((title, uploader, url));
                                                }
                                            }
                                        }
                                    }
                                    
                                    let mut app_back = app_thread.lock().unwrap();
                                    app_back.results = new_results;
                                    app_back.searching = false;
                                    app_back.query.clear();
                                    app_back.selected_index = 0;
                                });
                            } else if !app_guard.searching && !app_guard.results.is_empty() {
                                let idx = app_guard.selected_index;
                                if let Some((_, _, url)) = app_guard.results.get(idx) {
                                    // [핵심 수정] mpv의 출력을 널(null)로 보내서 UI 깨짐 방지
                                    let _ = Command::new("mpv")
                                        .arg(url)
                                        .stdout(Stdio::null())
                                        .stderr(Stdio::null())
                                        .spawn();
                                }
                            }
                        }

                        KeyCode::Up if !app_guard.searching && !app_guard.results.is_empty() => {
                            if app_guard.selected_index == 0 {
                                app_guard.selected_index = app_guard.results.len() - 1;
                            } else {
                                app_guard.selected_index -= 1;
                            }
                        }
                        KeyCode::Down if !app_guard.searching && !app_guard.results.is_empty() => {
                            app_guard.selected_index = (app_guard.selected_index + 1) % app_guard.results.len();
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;
    Ok(())
}

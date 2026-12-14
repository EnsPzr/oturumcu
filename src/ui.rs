//! Terminal arayüzü: solda oturum listesi, sağda kaydırılabilir yazışma.

use crate::convo::{self, Block};
use crate::scan::{short_path, Session};
use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind,
    KeyModifiers, MouseButton, MouseEventKind,
};
use ratatui::crossterm::execute;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block as UiBlock, BorderType, Borders, List, ListItem, ListState, Paragraph, Scrollbar,
    ScrollbarOrientation, ScrollbarState,
};
use ratatui::{DefaultTerminal, Frame};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

const DIM: Color = Color::Rgb(120, 120, 130);
const SEL_BG: Color = Color::Rgb(45, 45, 60);

#[derive(PartialEq, Clone, Copy)]
enum Focus {
    List,
    Chat,
}

type Loaded = (String, Result<Vec<Block>, String>);

struct App {
    sessions: Vec<Session>,
    visible: Vec<usize>,
    list: ListState,
    focus: Focus,
    query: String,
    searching: bool,
    show_tools: bool,
    scroll: usize,
    cache: HashMap<String, Arc<Vec<Block>>>,
    errors: HashMap<String, String>,
    pending: HashSet<String>,
    tx: Sender<Loaded>,
    rx: Receiver<Loaded>,
    // son çizimden kalanlar
    rendered: Option<(String, u16, bool, Vec<Line<'static>>)>,
    chat_area: Rect,
    list_area: Rect,
    chat_height: usize,
}

pub fn run(sessions: Vec<Session>) -> std::io::Result<Option<Session>> {
    let mut term = ratatui::init();
    execute!(std::io::stdout(), EnableMouseCapture)?;
    let res = main_loop(&mut term, sessions);
    let _ = execute!(std::io::stdout(), DisableMouseCapture);
    ratatui::restore();
    res
}

fn main_loop(term: &mut DefaultTerminal, sessions: Vec<Session>) -> std::io::Result<Option<Session>> {
    let (tx, rx) = channel();
    let mut app = App {
        visible: (0..sessions.len()).collect(),
        sessions,
        list: ListState::default().with_selected(Some(0)),
        focus: Focus::List,
        query: String::new(),
        searching: false,
        show_tools: false,
        scroll: 0,
        cache: HashMap::new(),
        errors: HashMap::new(),
        pending: HashSet::new(),
        tx,
        rx,
        rendered: None,
        chat_area: Rect::default(),
        list_area: Rect::default(),
        chat_height: 0,
    };
    app.request_load();

    loop {
        while let Ok((id, res)) = app.rx.try_recv() {
            app.pending.remove(&id);
            match res {
                Ok(b) => {
                    app.cache.insert(id, Arc::new(b));
                }
                Err(e) => {
                    app.errors.insert(id, e);
                }
            }
        }
        term.draw(|f| draw(f, &mut app))?;

        if !event::poll(Duration::from_millis(80))? {
            continue;
        }
        match event::read()? {
            // Windows tuş bırakmayı da olay olarak gönderir; sadece basışları al.
            Event::Key(k) if k.kind != KeyEventKind::Release => {
                if let Some(action) = app.on_key(k) {
                    return Ok(action);
                }
            }
            Event::Mouse(m) => {
                let in_chat = m.column >= app.chat_area.x;
                match m.kind {
                    MouseEventKind::ScrollDown if in_chat => app.scroll_by(3),
                    MouseEventKind::ScrollUp if in_chat => app.scroll_by(-3),
                    MouseEventKind::ScrollDown => app.move_sel(1),
                    MouseEventKind::ScrollUp => app.move_sel(-1),
                    MouseEventKind::Down(MouseButton::Left) => {
                        if in_chat {
                            app.focus = Focus::Chat;
                        } else {
                            app.focus = Focus::List;
                            let top = app.list_area.y + 1;
                            if m.row >= top {
                                let idx = app.list.offset() + ((m.row - top) / 2) as usize;
                                if idx < app.visible.len() {
                                    app.select(idx);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

impl App {
    fn current(&self) -> Option<&Session> {
        let i = *self.visible.get(self.list.selected()?)?;
        self.sessions.get(i)
    }

    fn select(&mut self, idx: usize) {
        if self.list.selected() != Some(idx) {
            self.list.select(Some(idx));
            self.scroll = 0;
            self.request_load();
        }
    }

    fn move_sel(&mut self, d: isize) {
        if self.visible.is_empty() {
            return;
        }
        let cur = self.list.selected().unwrap_or(0) as isize;
        let n = (cur + d).clamp(0, self.visible.len() as isize - 1) as usize;
        self.select(n);
    }

    fn scroll_by(&mut self, d: isize) {
        let max = self.max_scroll();
        self.scroll = (self.scroll as isize + d).clamp(0, max as isize) as usize;
    }

    fn max_scroll(&self) -> usize {
        let total = self.rendered.as_ref().map(|r| r.3.len()).unwrap_or(0);
        total.saturating_sub(self.chat_height)
    }

    fn request_load(&mut self) {
        let Some(s) = self.current() else { return };
        let (id, path) = (s.id.clone(), s.path.clone());
        if self.cache.contains_key(&id) || self.pending.contains(&id) || self.errors.contains_key(&id) {
            return;
        }
        self.pending.insert(id.clone());
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let res = convo::load(&path).map_err(|e| e.to_string());
            let _ = tx.send((id, res));
        });
    }

    fn apply_filter(&mut self) {
        let keep = self.current().map(|s| s.id.clone());
        let terms: Vec<String> = self.query.to_lowercase().split_whitespace().map(String::from).collect();
        self.visible = (0..self.sessions.len())
            .filter(|&i| terms.iter().all(|t| self.sessions[i].haystack.contains(t.as_str())))
            .collect();
        let pos = keep
            .and_then(|id| self.visible.iter().position(|&i| self.sessions[i].id == id))
            .unwrap_or(0);
        self.list.select(if self.visible.is_empty() { None } else { Some(pos) });
        self.scroll = 0;
        self.request_load();
    }

    /// Some(Some(s)) = oturumu aç, Some(None) = çık, None = devam.
    fn on_key(&mut self, k: KeyEvent) -> Option<Option<Session>> {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && k.code == KeyCode::Char('c') {
            return Some(None);
        }
        let page = self.chat_height.max(2) as isize - 2;

        if self.searching {
            match k.code {
                KeyCode::Esc => {
                    self.searching = false;
                    self.query.clear();
                    self.apply_filter();
                }
                KeyCode::Enter => self.searching = false,
                KeyCode::Backspace => {
                    self.query.pop();
                    self.apply_filter();
                }
                KeyCode::Up => self.move_sel(-1),
                KeyCode::Down => self.move_sel(1),
                KeyCode::Char(c) if !ctrl => {
                    self.query.push(c);
                    self.apply_filter();
                }
                _ => {}
            }
            return None;
        }

        match k.code {
            KeyCode::Char('q') => return Some(None),
            KeyCode::Esc => {
                if !self.query.is_empty() {
                    self.query.clear();
                    self.apply_filter();
                } else if self.focus == Focus::Chat {
                    self.focus = Focus::List;
                } else {
                    return Some(None);
                }
            }
            KeyCode::Enter => return self.current().cloned().map(Some),
            KeyCode::Char('/') => {
                self.searching = true;
                self.focus = Focus::List;
            }
            KeyCode::Char('t') => {
                self.show_tools = !self.show_tools;
                self.scroll = 0;
            }
            KeyCode::Tab | KeyCode::BackTab => {
                self.focus = if self.focus == Focus::List { Focus::Chat } else { Focus::List }
            }
            KeyCode::Right | KeyCode::Char('l') => self.focus = Focus::Chat,
            KeyCode::Left | KeyCode::Char('h') => self.focus = Focus::List,
            KeyCode::PageDown | KeyCode::Char(' ') => self.scroll_by(page),
            KeyCode::PageUp | KeyCode::Char('b') => self.scroll_by(-page),
            KeyCode::Char('d') if ctrl => self.scroll_by(page / 2),
            KeyCode::Char('u') if ctrl => self.scroll_by(-page / 2),
            KeyCode::Char('J') => self.scroll_by(1),
            KeyCode::Char('K') => self.scroll_by(-1),
            KeyCode::Char('g') | KeyCode::Home => {
                if self.focus == Focus::Chat {
                    self.scroll = 0
                } else {
                    self.select(0)
                }
            }
            KeyCode::Char('G') | KeyCode::End => {
                if self.focus == Focus::Chat {
                    self.scroll = self.max_scroll()
                } else if !self.visible.is_empty() {
                    self.select(self.visible.len() - 1)
                }
            }
            KeyCode::Down | KeyCode::Char('j') => match self.focus {
                Focus::List => self.move_sel(1),
                Focus::Chat => self.scroll_by(1),
            },
            KeyCode::Up | KeyCode::Char('k') => match self.focus {
                Focus::List => self.move_sel(-1),
                Focus::Chat => self.scroll_by(-1),
            },
            _ => {}
        }
        None
    }
}

fn ago(t: SystemTime) -> String {
    let secs = SystemTime::now().duration_since(t).map(|d| d.as_secs()).unwrap_or(0);
    match secs {
        0..60 => "az önce".into(),
        60..3600 => format!("{} dk önce", secs / 60),
        3600..86400 => format!("{} saat önce", secs / 3600),
        86400..172800 => "dün".into(),
        172800..2592000 => format!("{} gün önce", secs / 86400),
        _ => {
            let dt: chrono::DateTime<chrono::Local> = t.into();
            convo::fmt_time(&dt).rsplit_once(' ').map(|(d, _)| d.to_string()).unwrap_or_default()
        }
    }
}

fn human_size(b: u64) -> String {
    match b {
        0..1024 => format!("{b} B"),
        1024..1048576 => format!("{} KB", b / 1024),
        _ => format!("{:.1} MB", b as f64 / 1048576.0),
    }
}

fn clip(s: &str, max: usize) -> String {
    use unicode_width::UnicodeWidthChar;
    let mut out = String::new();
    let mut w = 0;
    for c in s.chars() {
        let c = if c == '\n' || c == '\t' { ' ' } else { c };
        let cw = c.width().unwrap_or(0);
        if w + cw > max.saturating_sub(1) {
            out.push('…');
            return out;
        }
        out.push(c);
        w += cw;
    }
    out
}

fn panel(title: Line<'static>, focused: bool) -> UiBlock<'static> {
    UiBlock::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if focused { convo::CLAUDE } else { Color::Rgb(70, 70, 80) }))
        .title(title)
}

fn draw(f: &mut Frame, app: &mut App) {
    let [main, footer] = Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(f.area());
    let left_w = (main.width * 38 / 100).clamp(30, 70).min(main.width.saturating_sub(20));
    let [left, right] =
        Layout::horizontal([Constraint::Length(left_w), Constraint::Min(10)]).areas(main);
    app.list_area = left;
    app.chat_area = right;

    // ---- sol: liste
    let title = if app.searching || !app.query.is_empty() {
        Line::from(vec![
            Span::styled(" / ", Style::default().fg(convo::CLAUDE).add_modifier(Modifier::BOLD)),
            Span::raw(app.query.clone()),
            Span::styled(if app.searching { "▏" } else { "" }, Style::default().fg(convo::CLAUDE)),
            Span::styled(format!("  {} sonuç ", app.visible.len()), Style::default().fg(DIM)),
        ])
    } else {
        Line::from(vec![
            Span::styled(" oturumcu ", Style::default().fg(convo::CLAUDE).add_modifier(Modifier::BOLD)),
            Span::styled(format!("{} oturum ", app.sessions.len()), Style::default().fg(DIM)),
        ])
    };
    let inner_w = left.width.saturating_sub(4) as usize;
    let items: Vec<ListItem> = app
        .visible
        .iter()
        .map(|&i| {
            let s = &app.sessions[i];
            let meta = format!("{} · {}", short_path(&s.cwd), ago(s.mtime));
            ListItem::new(Text::from(vec![
                Line::from(Span::styled(clip(&s.title, inner_w), Style::default().fg(Color::White))),
                Line::from(Span::styled(clip(&meta, inner_w), Style::default().fg(DIM))),
            ]))
        })
        .collect();
    let list = List::new(items)
        .block(panel(title, app.focus == Focus::List))
        .highlight_style(Style::default().bg(SEL_BG).add_modifier(Modifier::BOLD))
        .highlight_symbol("▌ ");
    f.render_stateful_widget(list, left, &mut app.list);

    // ---- sağ: yazışma
    let (chat_title, body): (Line<'static>, Vec<Line<'static>>) = match app.current().cloned() {
        None => (Line::from(" — "), vec![Line::from(Span::styled("  Eşleşen oturum yok.", Style::default().fg(DIM)))]),
        Some(s) => {
            let title = Line::from(vec![
                Span::styled(format!(" {} ", clip(&s.title, right.width.saturating_sub(30) as usize)), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
                Span::styled(format!("{} ", human_size(s.size)), Style::default().fg(DIM)),
            ]);
            let text_w = right.width.saturating_sub(3);
            let body = if let Some(blocks) = app.cache.get(&s.id).cloned() {
                let fresh = matches!(&app.rendered, Some((id, w, t, _)) if *id == s.id && *w == text_w && *t == app.show_tools);
                if !fresh {
                    let mut lines = vec![
                        Line::from(Span::styled(format!("  klasör  {}", short_path(&s.cwd)), Style::default().fg(DIM))),
                        Line::from(Span::styled(format!("  oturum  {}", s.id), Style::default().fg(DIM))),
                        Line::default(),
                    ];
                    lines.extend(convo::render(&blocks, text_w, app.show_tools));
                    if blocks.is_empty() {
                        lines.push(Line::from(Span::styled("  (mesaj yok)", Style::default().fg(DIM))));
                    }
                    app.rendered = Some((s.id.clone(), text_w, app.show_tools, lines));
                }
                Vec::new() // aşağıda rendered'dan okunacak
            } else if let Some(e) = app.errors.get(&s.id) {
                app.rendered = None;
                vec![Line::from(Span::styled(format!("  Okunamadı: {e}"), Style::default().fg(Color::Red)))]
            } else {
                app.rendered = None;
                vec![Line::from(Span::styled(format!("  Yükleniyor… ({})", human_size(s.size)), Style::default().fg(DIM)))]
            };
            (title, body)
        }
    };

    let block = panel(chat_title, app.focus == Focus::Chat);
    let inner = block.inner(right);
    f.render_widget(block, right);
    app.chat_height = inner.height as usize;

    if let Some((_, _, _, lines)) = &app.rendered {
        let max = lines.len().saturating_sub(app.chat_height);
        app.scroll = app.scroll.min(max);
        let end = (app.scroll + app.chat_height).min(lines.len());
        let view: Vec<Line> = lines[app.scroll..end].to_vec();
        f.render_widget(Paragraph::new(view), inner);
        if lines.len() > app.chat_height {
            let mut st = ScrollbarState::new(max).position(app.scroll);
            f.render_stateful_widget(
                Scrollbar::new(ScrollbarOrientation::VerticalRight)
                    .begin_symbol(None)
                    .end_symbol(None)
                    .thumb_style(Style::default().fg(convo::CLAUDE))
                    .track_style(Style::default().fg(Color::Rgb(50, 50, 60))),
                right.inner(ratatui::layout::Margin { vertical: 1, horizontal: 0 }),
                &mut st,
            );
        }
    } else {
        f.render_widget(Paragraph::new(body), inner);
    }

    // ---- alt satır
    let key = |k: &str| Span::styled(k.to_string(), Style::default().fg(convo::CLAUDE).add_modifier(Modifier::BOLD));
    let txt = |t: &str| Span::styled(t.to_string(), Style::default().fg(DIM));
    let help = if app.searching {
        vec![key(" yaz"), txt(" filtrele  "), key("↑↓"), txt(" seç  "), key("Enter"), txt(" tamam  "), key("Esc"), txt(" temizle")]
    } else {
        vec![
            key(" ↑↓"), txt(" seç  "), key("Tab"), txt(" panel  "), key("PgUp/PgDn"), txt(" kaydır  "),
            key("g/G"), txt(" baş/son  "), key("/"), txt(" ara  "),
            key("t"), txt(if app.show_tools { " araçları gizle  " } else { " araçları göster  " }),
            key("Enter"), txt(" oturumu aç  "), key("q"), txt(" çık"),
        ]
    };
    f.render_widget(Paragraph::new(Line::from(help)), footer);
}

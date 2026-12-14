//! Bir oturum dosyasındaki yazışmayı okur ve terminal satırlarına çevirir.

use chrono::{DateTime, Local};
use memchr::memmem;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    User,
    Command,
    Text,
    ToolUse,
    ToolResult,
    ToolError,
}

pub struct Block {
    pub kind: Kind,
    pub text: String,
    pub time: Option<DateTime<Local>>,
}

pub const USER: Color = Color::Rgb(110, 190, 255);
pub const CLAUDE: Color = Color::Rgb(217, 119, 87);
const DIM: Color = Color::Rgb(120, 120, 130);
const CODE: Color = Color::Rgb(200, 180, 120);

pub fn load(path: &Path) -> std::io::Result<Vec<Block>> {
    let f = File::open(path)?;
    let r = BufReader::with_capacity(1 << 20, f);
    let user = memmem::Finder::new(b"\"type\":\"user\"");
    let asst = memmem::Finder::new(b"\"type\":\"assistant\"");
    let mut out = Vec::new();

    for line in r.split(b'\n') {
        let line = line?;
        let is_user = user.find(&line).is_some();
        if !is_user && asst.find(&line).is_none() {
            continue;
        }
        let Ok(v) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        let ty = v.get("type").and_then(Value::as_str).unwrap_or("");
        if ty != "user" && ty != "assistant" {
            continue;
        }
        if flag(&v, "isSidechain") || flag(&v, "isMeta") {
            continue;
        }
        let time = v
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
            .map(|t| t.with_timezone(&Local));
        let Some(content) = v.get("message").and_then(|m| m.get("content")) else {
            continue;
        };
        let assistant = ty == "assistant";

        match content {
            Value::String(s) => push_text(&mut out, s, assistant, time),
            Value::Array(items) => {
                for it in items {
                    match it.get("type").and_then(Value::as_str).unwrap_or("") {
                        "text" => {
                            if let Some(s) = it.get("text").and_then(Value::as_str) {
                                push_text(&mut out, s, assistant, time);
                            }
                        }
                        "tool_use" => out.push(Block {
                            kind: Kind::ToolUse,
                            text: tool_summary(it),
                            time,
                        }),
                        "tool_result" => out.push(Block {
                            kind: if flag(it, "is_error") {
                                Kind::ToolError
                            } else {
                                Kind::ToolResult
                            },
                            text: result_text(it.get("content")),
                            time,
                        }),
                        "image" => out.push(Block {
                            kind: if assistant { Kind::Text } else { Kind::User },
                            text: crate::i18n::t().image.into(),
                            time,
                        }),
                        _ => {} // thinking, redacted_thinking vb.
                    }
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

fn flag(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool) == Some(true)
}

fn push_text(out: &mut Vec<Block>, s: &str, assistant: bool, time: Option<DateTime<Local>>) {
    let s = strip_tag(s, "system-reminder");
    let t = s.trim();
    if t.is_empty() {
        return;
    }
    if assistant {
        out.push(Block { kind: Kind::Text, text: t.to_string(), time });
        return;
    }
    if let Some(name) = between(t, "<command-name>", "</command-name>") {
        let args = between(t, "<command-args>", "</command-args>").unwrap_or("");
        let name = if name.starts_with('/') { name.to_string() } else { format!("/{name}") };
        out.push(Block {
            kind: Kind::Command,
            text: format!("{name} {args}").trim().to_string(),
            time,
        });
        return;
    }
    if let Some(o) = between(t, "<local-command-stdout>", "</local-command-stdout>") {
        if !o.trim().is_empty() {
            out.push(Block { kind: Kind::ToolResult, text: o.trim().to_string(), time });
        }
        return;
    }
    if t.starts_with("<local-command-caveat>") || t.starts_with("<task-notification>") {
        return;
    }
    out.push(Block { kind: Kind::User, text: t.to_string(), time });
}

fn between<'a>(s: &'a str, a: &str, b: &str) -> Option<&'a str> {
    let i = s.find(a)? + a.len();
    let j = s[i..].find(b)? + i;
    Some(&s[i..j])
}

/// `<tag>…</tag>` bloklarını siler.
pub fn strip_tag(s: &str, tag: &str) -> String {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find(&open) {
        out.push_str(&rest[..i]);
        match rest[i..].find(&close) {
            Some(j) => rest = &rest[i + j + close.len()..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

fn tool_summary(it: &Value) -> String {
    let name = it.get("name").and_then(Value::as_str).unwrap_or("?");
    let input = it.get("input");
    let pick = |k: &str| input.and_then(|i| i.get(k)).and_then(Value::as_str);
    let detail = ["command", "file_path", "pattern", "url", "query", "skill", "description", "prompt", "path"]
        .iter()
        .find_map(|k| pick(k))
        .map(str::to_string)
        .unwrap_or_else(|| input.map(|i| i.to_string()).unwrap_or_default());
    format!("{name}  {detail}")
}

fn result_text(c: Option<&Value>) -> String {
    match c {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a
            .iter()
            .map(|b| match b.get("type").and_then(Value::as_str) {
                Some("text") => b.get("text").and_then(Value::as_str).unwrap_or("").to_string(),
                Some("image") => crate::i18n::t().image.into(),
                _ => String::new(),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

fn speaker(k: Kind) -> bool {
    // true = kullanıcı
    matches!(k, Kind::User | Kind::Command)
}

/// Dilden bağımsız tarih: 2026-12-13 21:33
pub fn fmt_time(t: &DateTime<Local>) -> String {
    t.format("%Y-%m-%d %H:%M").to_string()
}

/// Blokları verilen genişlikte satırlara çevirir.
pub fn render(blocks: &[Block], width: u16, show_tools: bool) -> Vec<Line<'static>> {
    let w = (width as usize).max(20);
    let body_w = w.saturating_sub(2).max(10);
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut last_user: Option<bool> = None;

    for b in blocks {
        if !show_tools && matches!(b.kind, Kind::ToolResult | Kind::ToolError) {
            continue;
        }
        let is_user = speaker(b.kind);
        if last_user != Some(is_user) {
            if !lines.is_empty() {
                lines.push(Line::default());
            }
            let (name, color) = if is_user { (crate::i18n::t().you, USER) } else { ("Claude", CLAUDE) };
            let mut spans = vec![Span::styled(
                format!("▍{name}"),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            )];
            if let Some(t) = &b.time {
                spans.push(Span::styled(format!("  {}", fmt_time(t)), Style::default().fg(DIM)));
            }
            lines.push(Line::from(spans));
            last_user = Some(is_user);
        } else if matches!(b.kind, Kind::Text | Kind::User) {
            lines.push(Line::default());
        }

        match b.kind {
            Kind::User => wrap_into(&mut lines, &b.text, body_w, Style::default(), false),
            Kind::Command => wrap_into(
                &mut lines,
                &b.text,
                body_w,
                Style::default().fg(USER).add_modifier(Modifier::ITALIC),
                false,
            ),
            Kind::Text => wrap_into(&mut lines, &b.text, body_w, Style::default(), true),
            Kind::ToolUse => {
                let style = Style::default().fg(DIM);
                if show_tools {
                    let t: String = b.text.lines().take(8).collect::<Vec<_>>().join("\n");
                    wrap_prefixed(&mut lines, &t, body_w, "⚙ ", style);
                } else {
                    let one = b.text.lines().next().unwrap_or("");
                    lines.push(Line::from(Span::styled(
                        format!("  ⚙ {}", truncate(one, body_w.saturating_sub(2))),
                        style,
                    )));
                }
            }
            Kind::ToolResult | Kind::ToolError => {
                let style = Style::default().fg(if b.kind == Kind::ToolError {
                    Color::Rgb(220, 100, 100)
                } else {
                    DIM
                });
                let total = b.text.lines().count();
                let head: String = b.text.lines().take(40).collect::<Vec<_>>().join("\n");
                let start = lines.len();
                wrap_prefixed(&mut lines, &head, body_w, "│ ", style);
                if lines.len() > start + 12 || total > 40 {
                    lines.truncate(start + 12);
                    lines.push(Line::from(Span::styled(
                        format!("  │ {}", crate::i18n::fill(crate::i18n::t().truncated, &[("n", &total.to_string())])),
                        style,
                    )));
                }
            }
        }
    }
    lines
}

fn truncate(s: &str, max: usize) -> String {
    use unicode_width::UnicodeWidthChar;
    let mut out = String::new();
    let mut w = 0;
    for c in s.chars() {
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

fn wrap_prefixed(lines: &mut Vec<Line<'static>>, text: &str, w: usize, prefix: &str, style: Style) {
    let inner = w.saturating_sub(2).max(8);
    for src in text.replace('\t', "    ").lines() {
        for (i, part) in textwrap::wrap(src, inner).into_iter().enumerate() {
            let p = if i == 0 { prefix } else { "  " };
            lines.push(Line::from(Span::styled(format!("  {p}{part}"), style)));
        }
        if src.is_empty() {
            lines.push(Line::from(Span::styled(format!("  {prefix}"), style)));
        }
    }
}

/// Basit markdown: kod blokları renkli, başlıklar kalın.
fn wrap_into(lines: &mut Vec<Line<'static>>, text: &str, w: usize, base: Style, markdown: bool) {
    let mut in_code = false;
    for src in text.replace('\t', "    ").lines() {
        let trimmed = src.trim_start();
        if markdown && trimmed.starts_with("```") {
            in_code = !in_code;
            lines.push(Line::from(Span::styled(
                format!("  {}", truncate(src, w)),
                Style::default().fg(DIM),
            )));
            continue;
        }
        if src.is_empty() {
            lines.push(Line::default());
            continue;
        }
        if in_code {
            let opts = textwrap::Options::new(w).break_words(true);
            for part in textwrap::wrap(src, opts) {
                lines.push(Line::from(Span::styled(format!("  {part}"), Style::default().fg(CODE))));
            }
            continue;
        }
        let (text, style) = if markdown && trimmed.starts_with('#') {
            (
                trimmed.trim_start_matches('#').trim_start().to_string(),
                base.add_modifier(Modifier::BOLD).fg(Color::White),
            )
        } else {
            (src.to_string(), base)
        };
        let opts = textwrap::Options::new(w).break_words(true);
        let (mut bold, mut code) = (false, false);
        for part in textwrap::wrap(&text, opts) {
            let mut spans = vec![Span::raw("  ")];
            if markdown {
                spans.extend(inline_spans(&part, style, &mut bold, &mut code));
            } else {
                spans.push(Span::styled(part.to_string(), style));
            }
            lines.push(Line::from(spans));
        }
    }
}

/// Satır içi markdown: **kalın** ve `kod`. İşaretler gizlenir; durum,
/// aynı kaynak satırın kaydırılmış parçaları arasında taşınır.
fn inline_spans(part: &str, base: Style, bold: &mut bool, code: &mut bool) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    let mut buf = String::new();
    let style_of = |b: bool, c: bool| {
        if c {
            Style::default().fg(CODE)
        } else if b {
            base.add_modifier(Modifier::BOLD).fg(Color::White)
        } else {
            base
        }
    };
    let flush = |buf: &mut String, b: bool, c: bool, spans: &mut Vec<Span<'static>>| {
        if !buf.is_empty() {
            spans.push(Span::styled(std::mem::take(buf), style_of(b, c)));
        }
    };
    let mut rest = part;
    while let Some(ch) = rest.chars().next() {
        if ch == '`' {
            flush(&mut buf, *bold, *code, &mut spans);
            *code = !*code;
            rest = &rest[1..];
        } else if !*code && rest.starts_with("**") {
            flush(&mut buf, *bold, *code, &mut spans);
            *bold = !*bold;
            rest = &rest[2..];
        } else {
            buf.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    flush(&mut buf, *bold, *code, &mut spans);
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(spans: &[Span]) -> String {
        spans.iter().map(|s| s.content.as_ref()).collect()
    }

    #[test]
    fn inline_markdown_hides_markers() {
        let (mut b, mut c) = (false, false);
        let s = inline_spans("use **bold** and `code` here", Style::default(), &mut b, &mut c);
        assert_eq!(plain(&s), "use bold and code here");
        assert!(!b && !c);
        assert!(s.iter().any(|x| x.content == "bold" && x.style.add_modifier.contains(Modifier::BOLD)));
        assert!(s.iter().any(|x| x.content == "code" && x.style.fg == Some(CODE)));
    }

    #[test]
    fn strips_system_reminders() {
        assert_eq!(strip_tag("a<system-reminder>x</system-reminder>b", "system-reminder"), "ab");
    }
}

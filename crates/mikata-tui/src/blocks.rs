//! How each entry of the transcript reads, in Isekai's visual language: every message and call
//! a raised panel ([`crate::kit::slab`]) with a coloured spine — the prompt colour, the answer's
//! accent with `✦`, a tool's by its class — the reasoning a quiet block that hides to its turning head and folds to its duration,
//! consecutive looks one compact card, the end gate a compact verdict with its counts. A pure function
//! of the entry, the one before it, whether the next continues its panel, the theme, the width
//! and the clock.

use std::fmt::Write as _;
use std::time::Duration;

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use serde_json::Value;

use crate::diff::{self, Change, DiffLine};
use crate::kit::markdown;
use crate::kit::slab::{Slab, Surface};
use crate::kit::text::{Align, Lines, clip, fit, prefixed, wrap_text};
use crate::safe::{clean, one_line};
use crate::theme::{Rgb, Scheme, Theme};
use crate::transcript::{Call, Came, EXPLORE, Entry, Group, Tag, Thought};

/// What a block is drawn with.
#[derive(Debug, Clone, Copy)]
pub struct Ctx<'a> {
    /// The theme.
    pub theme: Theme,
    /// The transcript column's width.
    pub width: usize,
    /// The spinner's frame number.
    pub frame: usize,
    /// The spinner's glyph.
    pub spinner: &'static str,
    /// The session body's name.
    pub me: &'a str,
    /// The clock, for what is live.
    pub now: Duration,
    /// Every thought shown whole and plain (ctrl+o): its text in the page's own ink, not folded.
    pub thinking: bool,
}

/// Output lines a done call shows before it folds.
pub const OUTPUT_LINES: usize = 3;
/// Diff lines a card shows before it folds.
pub const DIFF_LINES: usize = 12;
/// How far a panel's face leans toward its hue.
pub(crate) const TINT: f32 = 0.07;

/// An entry's lines; `prev` is the entry before it, which sets the space above; `joins` says the
/// next entry continues its panel.
#[must_use]
pub fn render(entry: &Entry, prev: Option<&Entry>, joins: bool, ctx: &Ctx<'_>) -> Lines {
    let t = &ctx.theme;
    let w = ctx.width.max(16);
    let continues = matches!(entry, Entry::Assistant { head: false, .. })
        && matches!(prev, Some(Entry::Assistant { .. }));
    let mut out: Lines = Vec::new();
    // Cards stack butted together, parted by their lips; a line of plain text keeps a blank row
    // above it.
    let solid = matches!(
        entry,
        Entry::User(_)
            | Entry::Assistant { .. }
            | Entry::Tool(_)
            | Entry::Group(_)
            | Entry::Verdict { .. }
    );
    if prev.is_some() && !continues && !solid {
        out.push(Line::from(""));
    }
    match entry {
        Entry::User(text) => {
            let hue = t.races.player;
            let body = wrap_text(&clean(text), Slab::inner(w), t.text());
            out.extend(Slab::new(Surface::card(t, Some(hue), TINT * 1.5)).render(body, w));
        }
        Entry::Assistant { text, .. } => {
            let inner = Slab::inner(w);
            // The renderer makes each parsed text safe: entities decode before they are escaped.
            let md = markdown::render(&spoken(text), inner.saturating_sub(2), t);
            let mut rows = if continues {
                vec![Line::from("")]
            } else {
                Vec::new()
            };
            let mark = if continues {
                Span::raw("  ")
            } else {
                Span::styled("✦ ", t.holo().add_modifier(Modifier::BOLD))
            };
            rows.extend(prefixed(md, &[mark], &[Span::raw("  ")]));
            let slab = Slab::new(Surface::card(t, Some(t.p.holo), TINT)).edges(!continues, !joins);
            out.extend(slab.render(rows, w));
        }
        Entry::Tool(call) => out.extend(card(call, w, ctx)),
        Entry::Group(group) => out.extend(group_card(group, w, ctx)),
        // A finished thought folds away, as a card's spent lines do: picked (alt+↑↓) or opened
        // (ctrl+t) it shows again — and every one does while ctrl+o holds them open.
        Entry::Thought(th) if th.took.is_some() && !th.focused && !th.expanded && !ctx.thinking => {
            return out_none();
        }
        Entry::Thought(thought) => out.extend(thought_lines(thought, w, ctx)),
        Entry::Verdict { .. } => out.extend(verdict_banner(entry, w, t)),
        Entry::Note(text) => out.extend(note(
            "· ",
            text,
            w,
            t.muted().add_modifier(Modifier::ITALIC),
        )),
        Entry::Warning(text) => match kept(text) {
            Some(said) => out.extend(note("· ", &said, w, t.muted())),
            None => out.extend(note("! ", &counted(text), w, t.gold())),
        },
        Entry::Changes(text) => out.extend(changes(text, w, t)),
        Entry::Ending(ending) => {
            let style = if ending == "interrupted" {
                t.muted()
            } else {
                t.alarm()
            };
            out.extend(note("■ ", ending, w, style));
        }
        Entry::Info(text) => out.extend(wrap_text(&clean(text), w, t.muted())),
        Entry::Fact {
            tag,
            head,
            rest,
            alarm,
        } => out.extend(fact_lines(*tag, head, rest, *alarm, w, t)),
        Entry::Below { body, text, alarm } => {
            let style = if *alarm { t.alarm() } else { t.muted() };
            let first = [
                Span::styled("  ↳ ", t.muted()),
                Span::styled(one_line(body), t.frame().add_modifier(Modifier::BOLD)),
                Span::raw("  "),
            ];
            let pad = 6 + crate::kit::text::cells(&one_line(body));
            let lines = wrap_text(&one_line(text), w.saturating_sub(pad), style);
            out.extend(prefixed(lines, &first, &[Span::raw(" ".repeat(pad))]));
        }
    }
    out
}

/// The changed lines [`changes`] shows before it counts the rest.
pub const CHANGE_LINES: usize = 8;

/// What changed, by the body's own checks: its first line under the gate's mark, then the first
/// [`CHANGE_LINES`] of a check's lines as they were printed, a `- ` line (before) in the alarm
/// colour and a `+ ` line (now) in the interface's, each kept whole and wrapped; the rest counted,
/// with where the whole list is kept.
fn changes(text: &str, w: usize, t: &Theme) -> Lines {
    let mut out = Lines::new();
    let mut lines = text.lines();
    if let Some(head) = lines.next() {
        out.extend(note("◆ ", head, w, t.holo()));
    }
    let rest: Vec<&str> = lines.filter(|l| !l.trim().is_empty()).collect();
    // The loop's own last line points at the file that keeps every check whole.
    let kept_in = rest
        .last()
        .filter(|l| l.contains("what-changed.md"))
        .and_then(|l| l.split_whitespace().last())
        .map(str::to_owned);
    let body = if kept_in.is_some() {
        &rest[..rest.len() - 1]
    } else {
        &rest[..]
    };
    let more = body.len().saturating_sub(CHANGE_LINES);
    for line in body.iter().take(CHANGE_LINES) {
        let style = if line.starts_with("- ") {
            t.alarm()
        } else if line.starts_with("+ ") {
            t.holo()
        } else if line.starts_with("  ") {
            t.text()
        } else {
            t.muted()
        };
        let lines = wrap_text(&clean(line), w.saturating_sub(6), style);
        out.extend(prefixed(
            lines,
            &[Span::raw("    ")],
            &[Span::raw("      ")],
        ));
    }
    if more > 0 || kept_in.is_some() {
        let mut said = Vec::new();
        if more > 0 {
            said.push(format!("… +{more} lines"));
        }
        if let Some(path) = kept_in {
            said.push(format!("all of it in {path}"));
        }
        out.push(Line::from(vec![
            Span::raw("    "),
            Span::styled(clean(&said.join(" · ")), t.muted()),
        ]));
    }
    out
}

/// No lines at all: an entry that folds away leaves no blank row behind it either.
fn out_none() -> Lines {
    Lines::new()
}

/// The body's answer as the human reads it: the `@U` lines it writes for the harness's memory
/// are the harness's, not the human's.
fn spoken(text: &str) -> String {
    if !text.contains("@U ") {
        return text.to_owned();
    }
    let mut kept: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("@U "))
        .collect();
    // The rule the body set above its `@U` lines goes with them.
    while kept
        .last()
        .is_some_and(|l| l.trim().is_empty() || l.trim() == "---")
    {
        kept.pop();
    }
    kept.join("\n")
}

/// A memory note's id: `n` then hex and digits in dashed parts, long — never a word.
fn is_note_id(word: &str) -> bool {
    let w = word.trim_end_matches([',', '.', ';']);
    w.len() > 24
        && w.starts_with('n')
        && w.contains('-')
        && w[1..].chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// A warning that ends in a list of memory notes' ids, with the list counted: `… changed: 8
/// notes`. The ids name nothing a human reads; `mikatad memory` lists them.
fn counted(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let Some(first) = words.iter().position(|w| is_note_id(w)) else {
        return text.to_owned();
    };
    let n = words[first..].iter().filter(|w| is_note_id(w)).count();
    if n < 2 || words[first..].iter().any(|w| !is_note_id(w)) {
        return text.to_owned();
    }
    let head = words[..first].join(" ");
    format!("{} {n} notes", head.trim_end_matches(':').to_owned() + ":")
}

/// The memory's account of a finished turn, `[memory: 1 claim(s) of summoner's kept, 1 grounded
/// by checked, 0 by corroborated…]`, said plainly: `memory kept 1 note · 1 checked`.
fn kept(text: &str) -> Option<String> {
    use std::fmt::Write as _;
    let rest = text.strip_prefix("[memory: ")?.strip_suffix(']')?;
    let (kept, rest) = rest.split_once(" claim(s) of ")?;
    let kept: usize = kept.parse().ok()?;
    let (_, rest) = rest.split_once("'s kept, ")?;
    let (checked, rest) = rest.split_once(" grounded by checked, ")?;
    let (seconded, why) = rest.split_once(" by corroborated")?;
    let mut said = format!(
        "memory kept {kept} note{}",
        if kept == 1 { "" } else { "s" }
    );
    if checked != "0" {
        let _ = write!(said, " · {checked} checked");
    }
    if seconded != "0" {
        let _ = write!(said, " · {seconded} seconded");
    }
    // Each `; N not checked: why`, counted: the why is the harness's own rule.
    let unchecked: usize = why
        .split("; ")
        .filter_map(|part| {
            part.split_once(" not checked")?
                .0
                .trim()
                .parse::<usize>()
                .ok()
        })
        .sum();
    if unchecked > 0 {
        let _ = write!(said, " · {unchecked} not checked");
    }
    // Held for a later check, and grounded later: a claim on a test its own session wrote.
    for (part, word) in [
        (" held for a later check", "held"),
        (" earlier grounded", "grounded later"),
    ] {
        let n: usize = why
            .split("; ")
            .filter_map(|p| p.split_once(part)?.0.trim().parse::<usize>().ok())
            .sum();
        if n > 0 {
            let _ = write!(said, " · {n} {word}");
        }
    }
    Some(said)
}

fn note(mark: &str, text: &str, w: usize, style: Style) -> Lines {
    let lines = wrap_text(&clean(text), w.saturating_sub(4), style);
    let first = [Span::raw("  "), Span::styled(mark.to_owned(), style)];
    prefixed(lines, &first, &[Span::raw("    ")])
}

/// A duration as Isekai writes a call's: `12ms` under a second, `1.2s` under a minute, `1m3s`.
#[must_use]
pub fn took(d: Duration) -> String {
    let ms = d.as_millis();
    if ms < 1000 {
        format!("{ms}ms")
    } else if ms < 60_000 {
        // Display only: tenths of a second.
        #[allow(clippy::cast_precision_loss)]
        let s = ms as f64 / 1000.0;
        format!("{s:.1}s")
    } else {
        format!("{}m{}s", ms / 60_000, (ms / 1000) % 60)
    }
}

/// Elapsed time in whole seconds: `0s`, `12s`, `1m3s`.
#[must_use]
pub fn elapsed(d: Duration) -> String {
    let s = d.as_secs();
    if s < 60 {
        format!("{s}s")
    } else {
        format!("{}m{}s", s / 60, s % 60)
    }
}

/// The gate's word, the turn's result: a banner in its colour, as wide as the answer above it.
fn verdict_banner(entry: &Entry, w: usize, t: &Theme) -> Lines {
    let Entry::Verdict {
        verdict,
        changed,
        failures,
        unverified,
        unchecked,
        verified_by,
        came,
    } = entry
    else {
        return Lines::new();
    };
    let inner = Slab::inner(w);
    let (hue, lines) = if verdict == "PASS" {
        let hue = if *unchecked { t.p.gold } else { t.success };
        let proof = crate::transcript::proof(*changed, *unchecked, verified_by);
        (
            hue,
            landed_lines(*changed, came, *unchecked, &proof, inner, t),
        )
    } else {
        let hue = if verdict == "NOT_VERIFIED" {
            t.p.gold
        } else {
            t.p.alarm
        };
        let lines = verdict_lines(verdict, *changed, failures, unverified, inner, t);
        (hue, lines)
    };
    Slab::new(Surface::card(t, Some(hue), TINT * 2.5)).render(lines, w)
}

/// A landing's receipt: what it came to, and under it what the end gate proved — or that no check
/// ran, in the colour of attention, never as a landing that was verified.
fn landed_lines(
    changed: usize,
    came: &Came,
    unchecked: bool,
    proof: &str,
    w: usize,
    t: &Theme,
) -> Lines {
    let (mark, word, hue) = if unchecked {
        ("◌", "Landed, unchecked", t.p.gold)
    } else if changed == 0 {
        ("✓", "Answered", t.success)
    } else {
        ("✓", "Landed", t.success)
    };
    let chip = Style::new()
        .fg(t.p.bg.color())
        .bg(hue.color())
        .add_modifier(Modifier::BOLD);
    let bold = t.text().add_modifier(Modifier::BOLD);
    let mut row = vec![Span::styled(format!(" {mark} {word} "), chip)];
    let mut fact = |spans: Vec<Span<'static>>| {
        row.push(Span::raw("   "));
        row.extend(spans);
    };
    if changed > 0 {
        let files = if changed == 1 { "file" } else { "files" };
        fact(vec![Span::styled(format!("{changed} {files}"), bold)]);
    }
    if came.added > 0 {
        let plus = format!("+{}", came.added);
        fact(vec![Span::styled(
            plus,
            t.ok().add_modifier(Modifier::BOLD),
        )]);
    }
    if came.removed > 0 {
        let minus = format!("−{}", came.removed);
        fact(vec![Span::styled(
            minus,
            t.alarm().add_modifier(Modifier::BOLD),
        )]);
    }
    let s = came.took.as_secs();
    fact(vec![Span::styled(
        format!("{}:{:02}", s / 60, s % 60),
        bold,
    )]);
    if came.calls > 0 {
        let calls = if came.calls == 1 { "call" } else { "calls" };
        fact(vec![Span::styled(format!("{} {calls}", came.calls), bold)]);
    }
    let mut lines = crate::kit::text::wrap(&row, w);
    lines.extend(crate::kit::text::wrap_text(proof, w, t.muted()));
    lines
}

/// Keep the first reason on the banner when it fits, otherwise give it a row of its own.
fn verdict_lines(
    verdict: &str,
    changed: usize,
    failures: &[String],
    unverified: &[String],
    w: usize,
    t: &Theme,
) -> Lines {
    use crate::kit::text::{cells, line_cells, wrap};

    let (mark, word, hue) = match verdict {
        "NOT_VERIFIED" => ("◌", "not verified", t.p.gold),
        _ => ("✗", "fail", t.p.alarm),
    };
    let chip = Style::new()
        .fg(hue.color())
        .bg(t.p.bg.mix(hue, 0.18).color())
        .add_modifier(Modifier::BOLD);
    let mut counts = String::new();
    if changed > 0 {
        let _ = write!(counts, " · {changed} changed");
    }
    if !failures.is_empty() {
        let _ = write!(counts, " · {} failed", failures.len());
    }
    if !unverified.is_empty() {
        let _ = write!(counts, " · {} unverified", unverified.len());
    }
    let mut banner = Line::from(vec![
        Span::styled(format!(" {mark} end gate · {word} "), chip),
        Span::styled(counts, t.muted()),
    ]);
    let reason = failures.first().or(unverified.first()).map(|s| one_line(s));
    if let Some(first) = &reason
        && line_cells(&banner) + 2 + cells(first) <= w
    {
        banner.push_span(Span::styled(format!(": {first}"), t.muted()));
        return vec![banner];
    }
    let mut lines = wrap(&banner.spans, w);
    if let Some(first) = reason {
        lines.push(Line::styled(clip(&first, w), t.text()));
    }
    lines
}

/// The one-line summary of a call's input: its command, path (with the range read), pattern,
/// query or URL; else its JSON, cut.
#[must_use]
pub fn summary(name: &str, input: &Value) -> String {
    if input.is_null() {
        return String::new();
    }
    let get = |k: &str| input.get(k).and_then(Value::as_str);
    if let Some(cmd) = get("command") {
        let cmd = one_line(cmd.lines().next().unwrap_or(""));
        // A check is for a line of the `Done when` list: the line's name leads.
        return match get("line").filter(|_| name == "check") {
            Some(line) => format!("{}  {cmd}", one_line(line)),
            None => cmd,
        };
    }
    if let Some(path) = get("path") {
        let path = one_line(path);
        let off = input.get("offset").and_then(Value::as_u64);
        let end = input.get("end").and_then(Value::as_u64);
        if name == "read" && (off.is_some() || end.is_some()) {
            let off = off.unwrap_or(1);
            let lim = input.get("limit").and_then(Value::as_u64).unwrap_or(0);
            return match end {
                Some(end) => format!("{path}:{off}-{end}"),
                None if lim > 0 => format!("{path}:{off}-{}", off + lim - 1),
                None => format!("{path}:{off}"),
            };
        }
        return path;
    }
    for k in ["pattern", "query", "url", "body"] {
        if let Some(v) = get(k) {
            return one_line(v);
        }
    }
    clip(&one_line(&input.to_string()), 80)
}

/// The summary of a call's input still streaming, from the JSON text so far: the first of the
/// keys [`summary`] reads whose string has begun, as far as it came.
#[must_use]
pub fn partial_summary(json: &str) -> String {
    for key in ["command", "path", "pattern", "query", "url"] {
        let needle = format!("\"{key}\"");
        let Some(at) = json.find(&needle) else {
            continue;
        };
        let rest = json[at + needle.len()..].trim_start();
        let Some(rest) = rest.strip_prefix(':') else {
            continue;
        };
        let Some(rest) = rest.trim_start().strip_prefix('"') else {
            continue;
        };
        let mut out = String::new();
        let mut chars = rest.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => break,
                '\\' => match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some(c) => out.push(c),
                    None => break,
                },
                c => out.push(c),
            }
        }
        return one_line(out.lines().next().unwrap_or(""));
    }
    String::new()
}

/// A call's class: the tool's own, or what the classifier read of a command.
#[must_use]
pub fn class_of(call: &Call) -> Option<&str> {
    match call.name.as_str() {
        n if EXPLORE.contains(&n) => Some("read"),
        "write" | "edit" | "multiedit" | "patch" | "move" => Some("write"),
        "delete" => Some("destructive"),
        _ => call.class.as_deref(),
    }
}

/// Slate distinguishes writes and outward actions from routine reads. Other schemes use race hues.
#[must_use]
pub fn class_hue(t: &Theme, class: Option<&str>) -> Rgb {
    if t.scheme == Scheme::Slate {
        return match class {
            Some("write") => t.races.player,
            Some("outward") => t.p.gold,
            Some("destructive") => t.p.alarm,
            _ => t.p.text_muted,
        };
    }
    match class {
        Some("read") => t.readable(t.races.summoner),
        Some("write") => t.readable(t.races.dark_elf),
        Some("outward") => t.readable(t.races.orc),
        Some("destructive") => t.p.alarm,
        _ => t.p.line.mix(t.p.text_muted, 0.45),
    }
}

/// Whether a call has something folded that expanding it would show: output past
/// [`OUTPUT_LINES`], a diff past [`DIFF_LINES`], a written file past its head, a read's text.
#[must_use]
pub fn foldable(call: &Call) -> bool {
    let Some(o) = &call.outcome else {
        return false;
    };
    diff::of(&call.name, &call.input).is_some() || !o.content.trim().is_empty()
}

/// The last line a call's output says, on one line: what a folded card shows of it.
fn last_said(content: &str) -> Option<String> {
    content
        .lines()
        .rev()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(one_line)
}

/// A call's head row: its dot (the spinner while it runs), its name in its class's hue, its
/// summary — as far as its arguments came — and its class tag.
fn head_row(call: &Call, hue: Rgb, ctx: &Ctx<'_>) -> Line<'static> {
    let t = &ctx.theme;
    let failed = call.outcome.as_ref().is_some_and(|o| o.is_error);
    let dot = if call.running() {
        Span::styled(format!("{} ", ctx.spinner), Style::new().fg(hue.color()))
    } else if failed {
        Span::styled("● ", t.alarm())
    } else if call.stopped {
        Span::styled("● ", t.muted())
    } else {
        Span::styled("● ", t.ok())
    };
    let summary = if call.input.is_null() {
        partial_summary(&call.json)
    } else {
        summary(&call.name, &call.input)
    };
    let mut spans = vec![
        dot,
        Span::styled(
            one_line(&call.name),
            Style::new().fg(hue.color()).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(summary, t.text()),
    ];
    if let Some(class) = class_of(call) {
        spans.push(Span::raw("  "));
        spans.push(Span::styled(class.to_owned(), Style::new().fg(hue.color())));
    }
    Line::from(spans)
}

/// A call's status row: `└ running…`, then `└ ok · 1.2s · …`, `└ failed · 800ms`.
fn status_row(call: &Call, change: Option<&Change>, ctx: &Ctx<'_>) -> Line<'static> {
    let t = &ctx.theme;
    let elbow = Span::styled("  └ ", t.muted());
    let Some(o) = &call.outcome else {
        let word = if call.stopped {
            "stopped"
        } else {
            "running…"
        };
        return Line::from(vec![elbow, Span::styled(word, t.muted())]);
    };
    let mut parts: Vec<String> = Vec::new();
    if let Some(d) = call.took {
        parts.push(took(d));
    }
    // Folded, the card is its two rows: the output's last word stands for the rest.
    let said = (!call.expanded && change.is_none() && call.name != "read")
        .then(|| last_said(&o.content))
        .flatten();
    if let Some(c) = change {
        parts.push(c.stat());
    } else if !o.is_error && said.is_none() {
        let n = o.content.trim_end_matches('\n').lines().count();
        if n > 0 {
            parts.push(format!("{n} line{}", if n == 1 { "" } else { "s" }));
        }
    }
    if o.cut > 0 {
        parts.push(format!("{} bytes cut", o.cut));
    }
    // The key that folds an open card again; on every folded card it would crowd the result out
    // (the footer names the key).
    if foldable(call) && call.expanded {
        parts.push(
            if call.expanded {
                "ctrl+t folds"
            } else {
                "ctrl+t"
            }
            .to_owned(),
        );
    }
    let (word, style) = if o.is_error {
        ("failed", t.alarm())
    } else {
        ("ok", t.ok())
    };
    let mut spans = vec![elbow, Span::styled(word, style)];
    for p in parts {
        spans.push(Span::styled(" · ", t.frame()));
        spans.push(Span::styled(p, t.muted()));
    }
    if let Some(said) = said {
        spans.push(Span::styled(" · ", t.frame()));
        spans.push(Span::styled(
            said,
            if o.is_error { t.alarm() } else { t.text() },
        ));
        // What the last line stands for: the lines folded above it.
        let n = o.content.trim_end_matches('\n').lines().count();
        if n > 1 {
            spans.push(Span::styled(format!(" · +{} lines", n - 1), t.muted()));
        }
    }
    Line::from(spans)
}

/// Slate leaves tool faces neutral. The spine and label still identify the tool class.
fn tool_surface(t: &Theme, hue: Rgb) -> Surface {
    let tint = if t.scheme == Scheme::Slate { 0.0 } else { TINT };
    Surface::card(t, Some(hue), tint)
}

/// A call as a raised card: its head on the band, its status under it, then its diff or folded
/// output; expanded, all of it. The card holding the focus wears the accent on its spine.
fn card(call: &Call, w: usize, ctx: &Ctx<'_>) -> Lines {
    let t = &ctx.theme;
    let ok = call.outcome.as_ref().is_some_and(|o| !o.is_error);
    let change = if ok {
        diff::of(&call.name, &call.input)
    } else {
        None
    };
    let hue = class_hue(t, class_of(call));
    let inner = Slab::inner(w);
    let mut rows = vec![
        head_row(call, hue, ctx),
        status_row(call, change.as_ref(), ctx),
    ];
    // Folded, a card is its head and its status, two rows between its side borders; expanded,
    // its output or its diff whole, boxed.
    let open = call.expanded;
    if open {
        match (&call.outcome, &change) {
            (Some(o), _) if o.is_error => {
                rows.extend(folded(&o.content, inner, t.alarm(), t, true));
            }
            (Some(_), Some(c)) => rows.extend(change_lines(c, &call.input, inner, t, true)),
            (Some(o), None) => rows.extend(folded(&o.content, inner, t.muted(), t, true)),
            _ => {}
        }
    }
    let mut surface = tool_surface(t, hue);
    if call.focused {
        surface.spine = Some(t.p.holo);
    }
    Slab::new(surface).band(1).edges(open, open).render(rows, w)
}

/// What a group's calls looked at, counted: `read 4 files · grep 3 patterns`.
#[must_use]
pub fn group_counts(g: &Group) -> String {
    let mut parts = Vec::new();
    for (tool, one, many) in [
        ("read", "file", "files"),
        ("index", "file", "files"),
        ("grep", "pattern", "patterns"),
        ("glob", "pattern", "patterns"),
    ] {
        let calls: Vec<&Call> = g.calls.iter().filter(|c| c.name == tool).collect();
        if calls.is_empty() {
            continue;
        }
        // The same file read in three ranges is one file; a call whose input has not come is one.
        let mut seen: Vec<String> = calls
            .iter()
            .map(|c| {
                let s = summary(&c.name, &c.input);
                if tool == "read" {
                    // A range or a symbol of one file is that file.
                    let file = s.split(':').next().unwrap_or("");
                    file.split('#').next().unwrap_or(file).to_owned()
                } else {
                    s
                }
            })
            .collect();
        seen.sort();
        seen.dedup();
        let n = seen.len();
        parts.push(format!("{tool} {n} {}", if n == 1 { one } else { many }));
    }
    parts.join(" · ")
}

/// Consecutive looks as one card: what they looked at, counted; the one running now, or how
/// long they took; expanded, each call on its row.
fn group_card(g: &Group, w: usize, ctx: &Ctx<'_>) -> Lines {
    let t = &ctx.theme;
    let hue = class_hue(t, Some("read"));
    let failed = g
        .calls
        .iter()
        .filter(|c| c.outcome.as_ref().is_some_and(|o| o.is_error))
        .count();
    // A call the turn ended before it answered is neither ok nor failed: it is counted apart.
    let stopped = g
        .calls
        .iter()
        .filter(|c| c.outcome.is_none() && c.stopped)
        .count();
    let dot = if g.running() {
        Span::styled(format!("{} ", ctx.spinner), Style::new().fg(hue.color()))
    } else if failed > 0 {
        Span::styled("● ", t.alarm())
    } else if stopped > 0 {
        Span::styled("● ", t.muted())
    } else {
        Span::styled("● ", t.ok())
    };
    let mut rows = vec![Line::from(vec![
        dot,
        Span::styled(
            group_counts(g),
            Style::new().fg(hue.color()).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled("read", Style::new().fg(hue.color())),
    ])];
    let elbow = Span::styled("  └ ", t.muted());
    if let Some(now) = g.calls.iter().rev().find(|c| c.running()) {
        let what = if now.input.is_null() {
            partial_summary(&now.json)
        } else {
            summary(&now.name, &now.input)
        };
        rows.push(Line::from(vec![
            elbow,
            Span::styled(format!("{} ", now.name), t.muted()),
            Span::styled(what, t.text()),
        ]));
    } else {
        let total: Duration = g.calls.iter().filter_map(|c| c.took).sum();
        let mut spans = vec![elbow];
        if failed > 0 {
            spans.push(Span::styled(format!("{failed} failed"), t.alarm()));
        }
        if stopped > 0 {
            if failed > 0 {
                spans.push(Span::styled(" · ", t.frame()));
            }
            spans.push(Span::styled(format!("{stopped} stopped"), t.muted()));
        }
        if failed == 0 && stopped == 0 {
            spans.push(Span::styled("ok", t.ok()));
        }
        rows.push(Line::from(
            [
                spans,
                vec![
                    Span::styled(" · ", t.frame()),
                    Span::styled(took(total), t.muted()),
                    Span::styled(" · ", t.frame()),
                    Span::styled(
                        if g.expanded {
                            "ctrl+t folds"
                        } else {
                            "ctrl+t lists them"
                        },
                        t.muted(),
                    ),
                ],
            ]
            .concat(),
        ));
    }
    if g.expanded {
        rows.extend(group_rows(g, Slab::inner(w), hue, ctx));
    }
    let mut surface = tool_surface(t, hue);
    if g.focused {
        surface.spine = Some(t.p.holo);
    }
    Slab::new(surface)
        .band(1)
        .edges(g.expanded, g.expanded)
        .render(rows, w)
}

/// A group's calls, each on its row: its mark, its tool and summary, its size and time.
fn group_rows(g: &Group, inner: usize, hue: Rgb, ctx: &Ctx<'_>) -> Lines {
    let t = &ctx.theme;
    let mut out = Vec::new();
    for c in &g.calls {
        let (mark, style) = match &c.outcome {
            None if c.stopped => ("◌", t.muted()),
            None => (ctx.spinner, Style::new().fg(hue.color())),
            Some(o) if o.is_error => ("✗", t.alarm()),
            Some(_) => ("✓", t.ok()),
        };
        let mut spans = vec![
            Span::raw("    "),
            Span::styled(format!("{mark} "), style),
            Span::styled(format!("{} ", c.name), t.muted()),
            Span::styled(summary(&c.name, &c.input), t.text()),
        ];
        if let Some(o) = c.outcome.as_ref().filter(|o| !o.is_error) {
            let n = o.content.trim_end_matches('\n').lines().count();
            spans.push(Span::styled(format!(" · {n} lines"), t.muted()));
        }
        if let Some(d) = c.took {
            spans.push(Span::styled(format!(" · {}", took(d)), t.muted()));
        }
        out.push(crate::kit::text::truncate(Line::from(spans), inner));
    }
    out
}

/// The columns a fact's tag takes, its gap included.
const TAG_COLS: usize = 9;

/// A fact of the session: its tag in its hue, what matters sharp, the rest quiet after a dot —
/// on one row when it fits, else the rest wrapped under the head.
fn fact_lines(tag: Tag, head: &str, rest: &str, alarm: bool, w: usize, t: &Theme) -> Lines {
    let hue = if alarm {
        t.gold()
    } else {
        match tag {
            // No sandbox is no comfort: a command then runs as the human.
            Tag::Sandbox if head.starts_with("none") => t.alarm(),
            Tag::Sandbox => t.ok(),
            Tag::Resume | Tag::Warn | Tag::Config => t.gold(),
            Tag::Images => t.muted(),
            Tag::Model | Tag::Mode | Tag::Board => t.holo(),
        }
    };
    let head_style = if alarm {
        t.gold()
    } else if tag == Tag::Board {
        t.holo().add_modifier(Modifier::UNDERLINED)
    } else {
        t.text().add_modifier(Modifier::BOLD)
    };
    let (head, rest) = (one_line(head), one_line(rest));
    let lead = [
        Span::raw("  "),
        Span::styled(
            format!("{:<width$}", tag.word(), width = TAG_COLS - 1),
            hue.add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
    ];
    let room = w.saturating_sub(2 + TAG_COLS);
    let whole = crate::kit::text::cells(&head)
        + if rest.is_empty() {
            0
        } else {
            3 + crate::kit::text::cells(&rest)
        };
    let mut first: Vec<Span<'static>> = lead.to_vec();
    first.push(Span::styled(head, head_style));
    if whole <= room {
        if !rest.is_empty() {
            first.push(Span::styled(" · ", t.frame()));
            first.push(Span::styled(rest, t.muted()));
        }
        return vec![crate::kit::text::truncate(Line::from(first), w)];
    }
    let mut out = vec![crate::kit::text::truncate(Line::from(first), w)];
    if !rest.is_empty() {
        let pad = [Span::raw(" ".repeat(2 + TAG_COLS))];
        out.extend(prefixed(wrap_text(&rest, room, t.muted()), &pad, &pad));
    }
    out
}

/// Reasoning some hosts stream with a line break after every token (`Both\n tests\n pass\n`), or
/// two, joined back into its prose for reading. Within such text a break is kept only where prose
/// has one: before a list item (`- `, `* `, `1. ` after anything but a letter or a digit), and
/// where a longer gap than the usual one follows the end of a sentence. Text whose lines are not
/// mostly single tokens reads already, and is left as it is. For the eye only: the journal keeps
/// what the provider sent, and that is what goes back to the model.
#[must_use]
pub fn unstutter(text: &str) -> std::borrow::Cow<'_, str> {
    let lines: Vec<&str> = text.split('\n').filter(|l| !l.trim().is_empty()).collect();
    let single = lines
        .iter()
        .filter(|l| l.split_whitespace().count() <= 1)
        .count();
    if single < 6 || single * 10 < lines.len() * 6 {
        return std::borrow::Cow::Borrowed(text);
    }
    // The usual gap between two tokens is the stutter; only a longer one may be a break.
    let mut gaps: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    let (mut empty, mut seen) = (0usize, false);
    for part in text.split('\n') {
        if part.is_empty() {
            empty += 1;
            continue;
        }
        if seen {
            *gaps.entry(empty).or_default() += 1;
        }
        (seen, empty) = (true, 0);
    }
    let usual = gaps
        .iter()
        .max_by_key(|(gap, n)| (**n, std::cmp::Reverse(**gap)))
        .map_or(0, |(gap, _)| *gap);
    let item = |p: &str| {
        let t = p.as_bytes();
        let marker = matches!(t.first(), Some(b'-' | b'*'))
            || (t.first().is_some_and(u8::is_ascii_digit)
                && p.trim_start_matches(|c: char| c.is_ascii_digit())
                    .starts_with('.'));
        let rest =
            p.trim_start_matches(|c: char| c == '-' || c == '*' || c.is_ascii_digit() || c == '.');
        marker && (rest.is_empty() || rest.starts_with(char::is_whitespace))
    };
    let mut out = String::with_capacity(text.len());
    empty = 0;
    for part in text.split('\n') {
        if part.is_empty() {
            empty += 1;
            continue;
        }
        let last = out.trim_end().chars().last();
        let after_word = last.is_some_and(char::is_alphanumeric);
        let ended = last.is_some_and(|c| matches!(c, '.' | ':' | '!' | '?' | '\u{2713}'));
        if !out.is_empty() && ((item(part) && !after_word) || (empty > usual && ended)) {
            out.push('\n');
        }
        empty = 0;
        out.push_str(part);
    }
    std::borrow::Cow::Owned(out)
}

/// Wrapped lines a live thought shows, its newest; the earlier ones are counted.
pub const THINKING_LINES: usize = 8;

/// The reasoning: live, a head turning with the spinner over its newest lines under a quiet
/// rail, or the head alone once hidden; done, `✓ thought for 12s`; expanded, its text under the
/// rail.
fn thought_lines(th: &Thought, w: usize, ctx: &Ctx<'_>) -> Lines {
    let t = &ctx.theme;
    // Opened by ctrl+o, a thought reads as text: the page's ink on a rail in the brand's colour.
    let quiet = if ctx.thinking {
        t.text()
    } else {
        t.muted().add_modifier(Modifier::ITALIC)
    };
    let rail = [Span::styled(
        "    │ ",
        if ctx.thinking { t.holo() } else { t.line() },
    )];
    let th = &Thought {
        hidden: th.hidden && !ctx.thinking,
        expanded: th.expanded || ctx.thinking,
        ..th.clone()
    };
    let Some(d) = th.took else {
        let has_text = !th.text.trim().is_empty();
        let mut head = vec![
            Span::raw("  "),
            Span::styled(format!("{} ", ctx.spinner), t.holo()),
            Span::styled(
                format!("thinking · {}", elapsed(ctx.now.saturating_sub(th.began))),
                t.holo(),
            ),
        ];
        if has_text && !ctx.thinking {
            head.push(Span::styled(
                if th.hidden {
                    " · click to show"
                } else {
                    " · click to hide"
                },
                t.frame(),
            ));
        }
        let mut out = vec![Line::from(head)];
        if has_text && !th.hidden {
            let mut body = wrap_text(
                &clean(&unstutter(th.text.trim())),
                w.saturating_sub(6),
                quiet,
            );
            let keep = if ctx.thinking {
                THINKING_LINES * 4
            } else {
                THINKING_LINES
            };
            let earlier = body.len().saturating_sub(keep);
            if earlier > 0 {
                body.drain(..earlier);
                out.push(Line::from(vec![
                    rail[0].clone(),
                    Span::styled(format!("… +{earlier} lines"), t.muted()),
                ]));
            }
            out.extend(prefixed(body, &rail, &rail));
        }
        return out;
    };
    let has_text = !th.text.trim().is_empty();
    let mark = if th.focused { t.holo() } else { t.muted() };
    let mut head = vec![
        Span::raw("  "),
        Span::styled("✓ ", mark),
        Span::styled(format!("thought for {}", elapsed(d)), quiet),
    ];
    if has_text {
        head.push(Span::styled(
            if ctx.thinking {
                " · ctrl+o folds every thought"
            } else if th.expanded {
                " · ctrl+t folds"
            } else {
                " · ctrl+t · ctrl+o shows every thought"
            },
            t.frame(),
        ));
    }
    let mut out = vec![Line::from(head)];
    if th.expanded && has_text {
        let body = wrap_text(
            &clean(&unstutter(th.text.trim())),
            w.saturating_sub(6),
            quiet,
        );
        out.extend(prefixed(body, &rail, &rail));
    }
    out
}

/// The line under folded lines: how many more, and how to see them.
fn more_line(more: usize, t: &Theme) -> Option<Line<'static>> {
    (more > 0).then(|| {
        Line::from(vec![
            Span::styled(format!("    … +{more} lines"), t.muted()),
            Span::styled(" · click or ctrl+t to expand", t.frame()),
        ])
    })
}

/// Output cut to [`OUTPUT_LINES`], the rest counted; `open`, all of it.
fn folded(content: &str, inner: usize, style: Style, t: &Theme, open: bool) -> Lines {
    let text = clean(content.trim_end_matches('\n'));
    if text.trim().is_empty() {
        return Vec::new();
    }
    let all: Vec<&str> = text.lines().collect();
    let shown = if open { all.len() } else { OUTPUT_LINES };
    let mut out: Lines = all
        .iter()
        .take(shown)
        .map(|l| {
            Line::from(Span::styled(
                format!("    {}", clip(l, inner.saturating_sub(4))),
                style,
            ))
        })
        .collect();
    out.extend(more_line(all.len().saturating_sub(shown), t));
    out
}

/// The first new-side line number of a unified hunk header, `@@ -a,b +c,d @@`.
fn hunk_start(h: &str) -> Option<usize> {
    let plus = h.split_whitespace().find(|p| p.starts_with('+'))?;
    plus[1..].split(',').next()?.parse().ok()
}

/// A change's lines with their numbers, each tinted to the card's inner width; long diffs fold,
/// and `open` shows them whole — a written file's every line, from the call's `input`.
fn change_lines(c: &Change, input: &Value, inner: usize, t: &Theme, open: bool) -> Lines {
    type Colours = Option<(Rgb, ratatui::style::Color)>;
    let tint = |fg: Rgb| fg.mix(t.p.bg, 0.82).color();
    let add = (t.success, tint(t.success));
    let del = (t.p.alarm, tint(t.p.alarm));
    let number = |n: Option<usize>| {
        Span::styled(
            format!("{:>4} ", n.map(|n| n.to_string()).unwrap_or_default()),
            t.line(),
        )
    };
    let row = |n: Option<usize>, sign: &str, text: &str, colours: Colours| {
        let text = one_line(text);
        let body = match colours {
            Some((fg, bg)) => {
                let style = Style::new().fg(fg.color()).bg(bg);
                fit(
                    Line::from(Span::styled(format!("{sign}{text}"), style)),
                    inner.saturating_sub(5),
                    Align::Left,
                    Style::new().bg(bg),
                )
            }
            None => Line::from(Span::styled(format!("{sign}{text}"), t.muted())),
        };
        let mut spans = vec![number(n)];
        spans.extend(body.spans);
        Line::from(spans)
    };
    match c {
        Change::Diff { lines, .. } => {
            let shown = if open { lines.len() } else { DIFF_LINES };
            let mut at = 1usize;
            let mut out: Lines = Vec::new();
            for l in lines.iter().take(shown) {
                out.push(match l {
                    DiffLine::Add(s) => {
                        at += 1;
                        row(Some(at - 1), "+ ", s, Some(add))
                    }
                    DiffLine::Del(s) => row(None, "- ", s, Some(del)),
                    DiffLine::Same(s) => {
                        at += 1;
                        row(Some(at - 1), "  ", s, None)
                    }
                    DiffLine::Hunk(s) => {
                        if let Some(n) = hunk_start(s) {
                            at = n;
                        }
                        Line::from(vec![
                            Span::raw("     "),
                            Span::styled(one_line(s), t.frame()),
                        ])
                    }
                });
            }
            out.extend(more_line(lines.len().saturating_sub(shown), t));
            out
        }
        Change::NewFile { path, lines, head } => {
            let mut out = vec![Line::from(Span::styled(
                format!("    new file, {lines} lines"),
                t.muted(),
            ))];
            let ext = path.rsplit('.').next().unwrap_or("");
            let whole = input
                .get("content")
                .and_then(Value::as_str)
                .filter(|_| open);
            let shown = whole.map_or(head.len(), |w| w.lines().count());
            let code = clean(&whole.map_or_else(|| head.join("\n"), str::to_owned));
            for (i, spans) in crate::kit::highlight::highlight(&code, ext, t, t.text())
                .into_iter()
                .enumerate()
            {
                let mut row = vec![number(Some(i + 1))];
                row.extend(spans);
                out.push(crate::kit::text::truncate(Line::from(row), inner));
            }
            out.extend(more_line(lines.saturating_sub(shown), t));
            out
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn verdict_keeps_the_reason_visible_in_a_narrow_column() {
        let ctx = super::Ctx {
            theme: super::Theme::new(crate::theme::Variant::Dark),
            width: 48,
            frame: 0,
            spinner: "",
            me: "",
            now: super::Duration::ZERO,
            thinking: false,
        };
        let entry = super::Entry::Verdict {
            verdict: "NOT_VERIFIED".into(),
            changed: 1,
            failures: vec![],
            unverified: vec!["missing verifier for 味方".into()],
            unchecked: false,
            verified_by: Vec::new(),
            came: Came::default(),
        };
        let lines = super::render(&entry, None, false, &ctx);
        assert!(lines.iter().all(|l| l.width() <= ctx.width));
        assert!(
            lines
                .iter()
                .any(|l| l.to_string().contains("missing verifier for 味方"))
        );
    }

    /// A host's reasoning with a break after every token, as a real journal kept it, reads as
    /// prose again; a list item keeps its line; prose that reads is untouched.
    #[test]
    fn reasoning_streamed_a_token_a_line_reads_as_prose() {
        let sent = "Both\n tests\n pass\n:\n\n\n-\n `\nparse\n('\nfour\n days\n and\n a\n half\n')\n`\n returns\n \n6\n4\n8\n0\n \u{2713}\n\n\n-\n `\nparse\n('\nthree\n days\n and\n a\n half\n')\n`\n still\n returns\n \n5\n0\n4\n0\n \u{2713}\n\n\nNow\n let\n me\n run\n the\n end\n gate\n tests\n.\n";
        assert_eq!(
            super::unstutter(sent),
            "Both tests pass:\n- `parse('four days and a half')` returns 6480 \u{2713}\n- `parse('three days and a half')` still returns 5040 \u{2713}\nNow let me run the end gate tests."
        );
        let prose = "I need to read the parser first.\n\nThen the tests.";
        assert_eq!(super::unstutter(prose), prose);
        // Two breaks a token, as another turn came: prose again, its sentences kept apart.
        let doubled = "All\n tests\n pass\n.\n I\n\n\n have\n\n\n added\n\n\n it\n\n\n for\n 'six\n\n\n days'\n.\n\n\n All\n existing\n tests\n still\n pass\n.\n";
        assert_eq!(
            super::unstutter(doubled),
            "All tests pass. I have added it for 'six days'.\n All existing tests still pass."
        );
        // A dash inside a number is no list.
        let range = "on\n lines\n \n3\n2\n-\n3\n9\n.\n Currently\n we\n have\n:\n- '\ntwo\n'\n";
        assert_eq!(
            super::unstutter(range),
            "on lines 32-39. Currently we have:\n- 'two'"
        );
    }

    use super::*;

    #[test]
    fn harness_lines_are_said_plainly() {
        let ids = "n1a214cdac8e-06f936766279155f-0000000000000000, \
                   n1a214d03e53-79c33cabc826b875-0000000000000001";
        assert_eq!(
            counted(&format!(
                "memory: needs review, a file it rests on changed: {ids}"
            )),
            "memory: needs review, a file it rests on changed: 2 notes"
        );
        assert_eq!(
            counted("tests failed: see above"),
            "tests failed: see above"
        );
        assert_eq!(
            kept(
                "[memory: 1 claim(s) of summoner's kept, 1 grounded by checked, 0 by corroborated]"
            )
            .as_deref(),
            Some("memory kept 1 note · 1 checked")
        );
        assert_eq!(
            kept(
                "[memory: 2 claim(s) of summoner's kept, 0 grounded by checked, 0 by corroborated; \
                 1 not checked: it names no check (`check=<verify line or test>`); 1 not checked: \
                 it names no path the diff changed]"
            )
            .as_deref(),
            Some("memory kept 2 notes · 2 not checked")
        );
        assert_eq!(
            kept(
                "[memory: 1 claim(s) of summoner's kept, 0 grounded by checked, 0 by corroborated; \
                 1 held for a later check: each cites a test this session wrote; 2 earlier \
                 grounded: their tests stood unchanged through this gate]"
            )
            .as_deref(),
            Some("memory kept 1 note · 1 held · 2 grounded later")
        );
        assert_eq!(kept("[other]"), None);
        assert_eq!(
            spoken("Done.\n\n---\n\n@U law durations.py check=python3 -m unittest\n"),
            "Done."
        );
        assert_eq!(spoken("Say @U only mid-line"), "Say @U only mid-line");
    }

    /// A check's card says which line of the `Done when` list it is for, then its command.
    #[test]
    fn a_check_leads_with_the_line_it_is_for() {
        let input = serde_json::json!({"line": "D5", "command": "python3 -c 'print(1)'\nmore"});
        assert_eq!(summary("check", &input), "D5  python3 -c 'print(1)'");
        assert_eq!(summary("bash", &input), "python3 -c 'print(1)'");
    }

    #[test]
    fn a_streaming_input_shows_its_summary_as_far_as_it_came() {
        assert_eq!(partial_summary(r#"{"comm"#), "");
        assert_eq!(partial_summary(r#"{"command": "pyte"#), "pyte");
        assert_eq!(
            partial_summary(r#"{"command":"pytest -q \"a b\"","#),
            r#"pytest -q "a b""#
        );
        assert_eq!(partial_summary(r#"{"path":"src/a.rs"}"#), "src/a.rs");
    }

    #[test]
    fn durations_read_as_isekai_writes_them() {
        assert_eq!(took(Duration::from_millis(12)), "12ms");
        assert_eq!(took(Duration::from_millis(1234)), "1.2s");
        assert_eq!(took(Duration::from_secs(63)), "1m3s");
        assert_eq!(elapsed(Duration::from_millis(12_400)), "12s");
        assert_eq!(elapsed(Duration::from_secs(63)), "1m3s");
    }

    #[test]
    fn a_hunk_header_gives_its_first_line() {
        assert_eq!(hunk_start("@@ -10,3 +12,4 @@"), Some(12));
        assert_eq!(hunk_start("@@ -1 +1 @@"), Some(1));
        assert_eq!(hunk_start("⋯"), None);
    }
}

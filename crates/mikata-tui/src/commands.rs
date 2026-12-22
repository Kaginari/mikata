//! The commands typed with a slash, as a list over the input: it opens on `/`, narrows as the
//! name is typed, and goes once the name is whole. ↑↓ choose, tab completes, enter runs a command
//! that needs nothing more and completes one that does, esc puts the line away. A name typed whole
//! runs as it always did.

use ratatui::style::Modifier;
use ratatui::text::{Line, Span};

use crate::app::Model;
use crate::kit::slab::{Slab, Surface};
use crate::kit::text::{Lines, truncate};

/// The rows the list shows at once.
const ROWS: usize = 8;

/// One command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    /// Its name, without the slash.
    pub name: &'static str,
    /// What follows the name: `<…>` must, `[…]` may; empty for nothing.
    pub args: &'static str,
    /// What it does.
    pub what: &'static str,
}

const fn c(name: &'static str, args: &'static str, what: &'static str) -> Command {
    Command { name, args, what }
}

/// Every command, the ones reached for most first.
pub const ALL: [Command; 15] = [
    c("wrong", "<what is wrong>", "say the last answer was wrong"),
    c("send", "<text>", "steer the running turn"),
    c(
        "context",
        "[tokens]",
        "the context line: where it stands, or move it",
    ),
    c("unit", "<on|off> <id>", "switch a unit"),
    c("units", "", "list the harness's units"),
    c(
        "plugin",
        "<load|unload|swap> <id>",
        "load, unload or swap a plugin",
    ),
    c(
        "view",
        "<light|advanced|focus>",
        "change the view (F2 steps through them)",
    ),
    c("theme", "<name> [dark|light|studio]", "change the colours"),
    c("keep", "", "keep the correction just shown"),
    c("drop", "", "drop the correction just shown"),
    c("withdraw", "[note]", "take a kept correction back"),
    c("waive", "<landing> <reason>", "waive a Dark Elf challenge"),
    c("clear", "", "clear the conversation on screen"),
    c("help", "", "every command and key"),
    c("quit", "", "leave"),
];

/// The keys worth knowing, for `/help`.
const KEYS: [(&str, &str); 8] = [
    ("esc", "stop the turn"),
    ("F2", "next view"),
    ("ctrl+l", "chat only"),
    ("ctrl+b", "sidebar (a click on a title folds its panel)"),
    ("ctrl+o", "every thought"),
    ("alt+↑↓", "pick a card"),
    ("ctrl+t", "expand it"),
    ("ctrl+c", "stop the turn, or leave"),
];

/// `/help`: every command and key, one a line.
#[must_use]
pub fn help() -> String {
    let commands = ALL
        .iter()
        .map(|c| (format!("/{} {}", c.name, c.args), c.what));
    let keys = KEYS.iter().map(|(k, what)| ((*k).to_owned(), *what));
    commands
        .chain(keys)
        .map(|(left, what)| format!("{left:<34}{what}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The commands `text` may still become: those whose name it begins, while it is a slash and the
/// start of one word; none once the name is whole and followed by anything.
#[must_use]
pub fn matching(text: &str) -> Vec<Command> {
    let Some(typed) = text.strip_prefix('/') else {
        return Vec::new();
    };
    if typed.contains(char::is_whitespace) {
        return Vec::new();
    }
    ALL.into_iter()
        .filter(|c| c.name.starts_with(typed))
        .collect()
}

/// What enter does with `text` while the list is open on `at`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enter {
    /// Run this line.
    Run(String),
    /// Put this in the input: the command wants more.
    Complete(String),
}

/// The line completed to the command at `at`, ready for its arguments when it takes any.
#[must_use]
pub fn complete(c: Command) -> String {
    let gap = if c.args.is_empty() { "" } else { " " };
    format!("/{}{gap}", c.name)
}

/// Enter over the list: a name typed whole runs as typed; else the chosen command runs when it
/// needs nothing more, and is completed when it does.
#[must_use]
pub fn enter(text: &str, at: usize) -> Option<Enter> {
    let list = matching(text);
    let chosen = *list.get(at)?;
    let whole = text.strip_prefix('/').is_some_and(|t| t == chosen.name);
    Some(if whole || !chosen.args.starts_with('<') {
        Enter::Run(format!("/{}", chosen.name))
    } else {
        Enter::Complete(complete(chosen))
    })
}

/// The list over the input, `w` cells wide; no rows while it is closed.
#[must_use]
pub fn view(m: &Model, w: usize) -> Lines {
    let list = if m.gate.is_some() {
        Vec::new()
    } else {
        matching(m.input.text())
    };
    if list.is_empty() {
        return Vec::new();
    }
    let t = &m.theme;
    let inner = Slab::inner(w);
    let at = m.command.min(list.len() - 1);
    // A short terminal keeps the conversation: the list takes a third of it at most.
    let rows = ROWS.min(usize::from(m.size.1 / 3).max(1));
    let from = at.saturating_sub(rows - 1);
    let name_w = ALL.iter().map(|c| c.name.len()).max().unwrap_or(0) + 3;
    let args_w = ALL.iter().map(|c| c.args.len()).max().unwrap_or(0) + 2;
    let roomy = inner >= name_w + args_w + 24;
    let mut lines: Lines = list
        .iter()
        .enumerate()
        .skip(from)
        .take(rows)
        .map(|(i, c)| {
            let on = i == at;
            let name = if on { t.holo() } else { t.text() }.add_modifier(Modifier::BOLD);
            let mut spans = vec![
                Span::styled(if on { "› " } else { "  " }, t.holo()),
                Span::styled(format!("{:<name_w$}", format!("/{}", c.name)), name),
            ];
            if roomy {
                spans.push(Span::styled(format!("{:<args_w$}", c.args), t.muted()));
            }
            spans.push(Span::styled(c.what, if on { t.text() } else { t.muted() }));
            truncate(Line::from(spans), inner)
        })
        .collect();
    let more = if list.len() > rows {
        format!("{} of {} · ", at + 1, list.len())
    } else {
        String::new()
    };
    lines.push(truncate(
        Line::from(Span::styled(
            format!("  {more}↑↓ choose · tab complete · enter run · esc close"),
            t.muted(),
        )),
        inner,
    ));
    Slab::new(Surface::card(t, Some(t.p.holo), crate::blocks::TINT * 1.5)).render(lines, w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_narrows_as_the_name_is_typed_and_goes_once_it_is_whole() {
        assert_eq!(matching("/").len(), ALL.len());
        let names = |s: &str| matching(s).iter().map(|c| c.name).collect::<Vec<_>>();
        assert_eq!(names("/un"), ["unit", "units"]);
        assert_eq!(names("/theme"), ["theme"]);
        assert!(names("/theme ").is_empty() && names("/nothing").is_empty());
        assert!(names("fix a/b").is_empty() && names("").is_empty());
    }

    #[test]
    fn every_command_listed_is_one_the_app_knows() {
        use crate::app::{Header, Msg, update};
        use ratatui::crossterm::event::{KeyCode, KeyEvent};
        for c in ALL {
            let mut m = Model::new(Header::default(), crate::theme::Variant::Dark, (120, 40));
            m.input.set(&format!("/{} ", c.name));
            let _ = update(&mut m, Msg::Key(KeyEvent::from(KeyCode::Enter)));
            let said = format!("{:?}", m.transcript.entries());
            assert!(!said.contains("no command"), "/{}: {said}", c.name);
            assert!(help().contains(c.what), "/{}", c.name);
        }
    }

    #[test]
    fn enter_runs_what_needs_nothing_and_completes_the_rest() {
        let run = |s: &str| Some(Enter::Run(s.into()));
        assert_eq!(enter("/cl", 0), run("/clear"));
        assert_eq!(enter("/w", 0), Some(Enter::Complete("/wrong ".into())));
        // An argument that may be left out does not hold the command back.
        assert_eq!(enter("/cont", 0), run("/context"));
        // Typed whole, it runs as typed: it then says how it is written.
        assert_eq!(enter("/wrong", 0), run("/wrong"));
        // `/unit` is whole and also the start of `/units`: the chosen one decides.
        assert_eq!(enter("/unit", 0), run("/unit"));
        assert_eq!(enter("/unit", 1), run("/units"));
        assert_eq!(enter("/zzz", 0), None);
    }
}

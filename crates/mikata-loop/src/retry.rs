//! The retry brief: the lab's first change to collective-coding since it was frozen, behind the
//! `retry_brief` unit (off by default, `--units +retry_brief`; in collective-coding only).
//!
//! In the collective the Summoner sends a part back when it failed, most often to the same member:
//! in five saved sessions, 54 of 75 assignments went to a member already used in the session, and
//! those members made 2,507 of the 3,221 member calls. What reaches the member again is the board,
//! where its findings (`@F`) and what it wrote (`@W`) were posted. Its failure and its open
//! question went to the Summoner alone: on a3244779 a member sent the same order four times was
//! told its first finding on the second attempt, and neither its failure nor its question.
//!
//! With the unit on, the harness keeps each member's last attempt at an order, in memory, for the
//! rest of the ask, and the next attempt at the same order opens with a short brief, at most
//! [`BYTES`]: what the harness measured (each line's mark, the first line of each check that
//! failed, whether the landing stood) and, apart, what the member said (its status and its
//! questions), each cut short and made one line. The same order is the same member, the same
//! lines by name and text, and the same checks on its card: never a line's name alone. When the
//! tree moved since, what was measured is said to be of the tree then, and the member's checks run
//! again now, the brief saying what they give. An order that names no line cannot be matched: no
//! brief, and the leaving out is journaled. No model is asked anything, nothing outlives the ask,
//! and the retry limit, the law and what is put back are as they were.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use mikata_world::Roster;

use crate::lines::Line;

/// The most a brief may hold, in bytes.
pub const BYTES: usize = 700;

/// The most of one thing said or measured a brief carries, in bytes.
const EACH: usize = 160;

/// How a brief begins, after the order it opens.
pub const HEAD: &str = "\n\nYour last attempt at this order, in this ask";

/// What the journal says when an order to a member that tried before in this ask names no line.
pub const LEFT_OUT: &str = "retry brief: left out — the order names no line, so it cannot be \
matched with an earlier attempt";

/// What makes two orders the same order: the member, its lines by name and text, and the checks
/// on its card.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    to: String,
    lines: Vec<Line>,
    checks: Vec<String>,
}

impl Key {
    /// The key of an order to `to` carrying `lines`; `None` when it carries none, so that its
    /// scope cannot be told.
    #[must_use]
    pub fn of(to: &str, lines: &[Line], roster: &Roster) -> Option<Self> {
        if lines.is_empty() {
            return None;
        }
        let mut lines = lines.to_vec();
        lines.sort();
        lines.dedup();
        let checks = roster
            .creatures
            .get(to)
            .map(|c| c.verify.clone())
            .unwrap_or_default();
        Some(Key {
            to: to.to_owned(),
            lines,
            checks,
        })
    }
}

/// One attempt, as the harness saw it end.
#[derive(Debug, Clone)]
struct Attempt {
    /// Which attempt at the order it was, from 1.
    n: u32,
    /// What the harness measured: the lines' marks, the checks that failed, the landing.
    measured: Vec<String>,
    /// What the member said its status was.
    status: String,
    /// The questions it left open.
    holes: Vec<String>,
    /// DONE, no line FAIL, no question and its gate passed: nothing to brief.
    clean: bool,
    /// The tree when it ended.
    at: crate::gate::Tree,
}

/// The members' last attempts in the ask in flight, by order: one session's, kept in memory.
#[derive(Debug, Default)]
pub struct Briefs(Mutex<BTreeMap<Key, Attempt>>);

impl Briefs {
    /// A new ask: every attempt of the last one forgotten.
    pub fn forget(&self) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    /// Whether `to` attempted an order in this ask.
    #[must_use]
    pub fn tried(&self, to: &str) -> bool {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .keys()
            .any(|k| k.to == to)
    }

    /// The brief for the next attempt at `key`'s order in `world`, with the journal's note of it;
    /// `None` when there was no attempt, or the last one was clean. When the tree moved since, the
    /// member's checks are run again by `now`: `None` for a member with no checks, else what
    /// failed or gave no result (nothing when every one held).
    pub fn brief(
        &self,
        key: &Key,
        world: &Path,
        now: impl FnOnce() -> Option<Vec<String>>,
    ) -> Option<(String, String)> {
        let last = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(key)
            .cloned()?;
        if last.clean {
            return None;
        }
        let moved = crate::gate::moved_since(&last.at, world);
        let names: Vec<&str> = key.lines.iter().map(|(n, _)| n.as_str()).collect();
        let mut out = format!("{HEAD} (attempt {}, {}).", last.n, names.join(", "));
        let _ = write!(
            out,
            "\nMeasured by the harness{}:",
            if moved.is_empty() {
                String::new()
            } else {
                format!(
                    " on the tree as it was then (it changed since: {})",
                    shown(&moved.join(", "))
                )
            }
        );
        let mut lines: Vec<String> = last.measured.iter().map(|m| format!("- {m}")).collect();
        if !moved.is_empty() {
            match now() {
                Some(failed) if failed.is_empty() => {
                    lines.push("- Your checks, run again now: every one holds.".into());
                }
                Some(failed) => lines.extend(
                    failed
                        .iter()
                        .map(|f| format!("- Run again now: {}", shown(&first_line(f)))),
                ),
                None => {}
            }
        }
        lines.push("Said by you then, not checked:".into());
        lines.push(format!("- status: {}", last.status));
        lines.extend(last.holes.iter().map(|h| format!("- open question: {h}")));
        for line in lines {
            if out.len() + 1 + line.len() > BYTES {
                out.push_str("\n…");
                break;
            }
            out.push('\n');
            out.push_str(&line);
        }
        let note = format!(
            "retry brief: attempt {} of {} at {}, {} bytes{}",
            last.n + 1,
            key.to,
            names.join(", "),
            out.len(),
            if moved.is_empty() {
                ""
            } else {
                ", the tree moved since: checks run again"
            }
        );
        Some((out, note))
    }

    /// Keep how an attempt at `key`'s order ended: its report as its dispatcher reads it, whether
    /// its landing stood (`landed`, `put_back`), and the verdicts of the gates below it, the
    /// latest last; the tree of `world` as it stands is what it is measured on.
    pub fn keep(
        &self,
        key: Key,
        report: &str,
        (landed, put_back): (bool, bool),
        gates: &[crate::gate::GateVerdict],
        world: &Path,
    ) {
        let mut status = String::new();
        let mut holes = Vec::new();
        let mut measured = Vec::new();
        for line in report.lines().map(str::trim) {
            if let Some(s) = line.strip_prefix("@S ") {
                status = shown(s);
            } else if let Some(h) = line.strip_prefix("@? ") {
                holes.push(shown(h));
            } else if line
                .split_once(' ')
                .is_some_and(|(name, _)| crate::lines::is_name(name))
            {
                measured.push(shown(line));
            }
        }
        let gate = gates.last();
        if let Some(v) = gate {
            measured.extend(
                v.failures
                    .iter()
                    .chain(&v.unverified)
                    .map(|f| shown(&first_line(f))),
            );
        }
        measured.push(
            match (landed, put_back) {
                (_, true) => "its landing was put back",
                (true, false) => "its landing stands",
                (false, false) => "it landed nothing",
            }
            .into(),
        );
        let clean = status.split_whitespace().next() == Some("DONE")
            && holes.is_empty()
            && gate.is_none_or(crate::gate::GateVerdict::passed)
            && measured
                .iter()
                .filter(|m| {
                    m.split_once(' ')
                        .is_some_and(|(n, _)| crate::lines::is_name(n))
                })
                .all(|m| !m.contains(" FAIL "));
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let n = held.get(&key).map_or(1, |a| a.n + 1);
        held.insert(
            key,
            Attempt {
                n,
                measured,
                status,
                holes,
                clean,
                at: crate::gate::snapshot(world),
            },
        );
    }
}

/// A failure's first line with the first line of what it printed: ``traits hold: `x` failed:
/// [exit 1]``.
fn first_line(failure: &str) -> String {
    let mut lines = failure.lines().map(str::trim).filter(|l| !l.is_empty());
    let head = lines.next().unwrap_or_default();
    match lines.next() {
        Some(next) if head.ends_with(':') => format!("{head} {next}"),
        _ => head.to_owned(),
    }
}

/// `text` as a brief carries it: one line, no control character, no tag of the wire at its start,
/// at most [`EACH`] bytes, cut on a character.
fn shown(text: &str) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    let flat = flat.trim_start_matches('@').trim_start();
    if flat.len() <= EACH {
        return flat.to_owned();
    }
    let mut end = EACH - '…'.len_utf8();
    while !flat.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &flat[..end])
}

#[cfg(test)]
mod tests {
    use super::{BYTES, Briefs, EACH, HEAD, Key, shown};

    fn key(to: &str, line: (&str, &str)) -> Key {
        Key {
            to: to.into(),
            lines: vec![(line.0.into(), line.1.into())],
            checks: vec!["test -f lib/done.txt".into()],
        }
    }

    const FAILED: &str = "@S FAIL tried converting the ID to a number\nD2 FAIL  the human's pin: \
node client/read.ts # D2: printed 7\n@? can the legacy numeric path stay separate?\n@E 99";

    #[test]
    fn the_next_attempt_at_the_same_order_hears_the_last_one_measured_and_said_apart() {
        let world = tempfile::tempdir().unwrap();
        let briefs = Briefs::default();
        let k = key("slime-c", ("D2", "the client reads 007"));
        assert!(
            briefs.brief(&k, world.path(), || None).is_none(),
            "no attempt yet"
        );
        briefs.keep(k.clone(), FAILED, (true, false), &[], world.path());
        let (brief, note) = briefs
            .brief(&k, world.path(), || panic!("nothing moved"))
            .unwrap();
        assert!(
            brief.starts_with(&format!("{HEAD} (attempt 1, D2).")),
            "{brief}"
        );
        let measured = brief.find("Measured by the harness:").unwrap();
        let said = brief.find("Said by you then, not checked:").unwrap();
        assert!(measured < said, "{brief}");
        assert!(
            brief[measured..said].contains("- D2 FAIL the human's pin"),
            "{brief}"
        );
        assert!(
            brief[measured..said].contains("- its landing stands"),
            "{brief}"
        );
        assert!(
            brief[said..].contains("- status: FAIL tried converting the ID to a number")
                && brief[said..].contains("- open question: can the legacy numeric path stay"),
            "{brief}"
        );
        assert_eq!(
            brief.matches("can the legacy").count(),
            1,
            "said once: {brief}"
        );
        assert!(
            note.starts_with("retry brief: attempt 2 of slime-c at D2"),
            "{note}"
        );
    }

    /// Another member, the same name over other text, other checks: another order.
    #[test]
    fn only_the_same_member_lines_and_checks_match() {
        let world = tempfile::tempdir().unwrap();
        let briefs = Briefs::default();
        let k = key("slime-c", ("D2", "the client reads 007"));
        briefs.keep(k.clone(), FAILED, (true, false), &[], world.path());
        let mut other_checks = k.clone();
        other_checks.checks = vec!["node --test client/".into()];
        for other in [
            key("slime-s", ("D2", "the client reads 007")),
            key("slime-c", ("D2", "the service sends 007")),
            other_checks,
        ] {
            assert!(
                briefs.brief(&other, world.path(), || None).is_none(),
                "{other:?}"
            );
        }
        assert!(briefs.tried("slime-c") && !briefs.tried("slime-s"));
        briefs.forget();
        assert!(
            briefs.brief(&k, world.path(), || None).is_none(),
            "a new ask"
        );
    }

    /// The tree moved since the attempt: what was measured is said to be of the tree then, and
    /// the member's checks are run again.
    #[test]
    fn a_moved_tree_makes_the_measure_history_and_runs_the_checks_again() {
        let world = tempfile::tempdir().unwrap();
        std::fs::write(world.path().join("a.txt"), "1\n").unwrap();
        let briefs = Briefs::default();
        let k = key("slime-c", ("D2", "the client reads 007"));
        briefs.keep(k.clone(), FAILED, (false, true), &[], world.path());
        // Another length: two writes inside one tick of the clock keep the same stamps.
        std::fs::write(world.path().join("a.txt"), "22\n").unwrap();
        let (brief, note) = briefs
            .brief(&k, world.path(), || {
                Some(vec![
                    "traits hold: `test -f lib/done.txt` failed:\n\n[exit 1]".into(),
                ])
            })
            .unwrap();
        assert!(
            brief.contains("on the tree as it was then (it changed since: `a.txt`)"),
            "{brief}"
        );
        assert!(brief.contains("- its landing was put back"), "{brief}");
        assert!(
            brief.contains("- Run again now: traits hold: `test -f lib/done.txt` failed: [exit 1]"),
            "{brief}"
        );
        assert!(
            note.ends_with("the tree moved since: checks run again"),
            "{note}"
        );
    }

    /// A clean attempt leaves nothing to brief.
    #[test]
    fn a_clean_attempt_is_not_briefed() {
        let world = tempfile::tempdir().unwrap();
        let briefs = Briefs::default();
        let k = key("slime-c", ("D2", "the client reads 007"));
        briefs.keep(
            k.clone(),
            "@S DONE\nD2 PASS  the human's pin: node client/read.ts # D2\n@E 9",
            (true, false),
            &[],
            world.path(),
        );
        assert!(briefs.brief(&k, world.path(), || None).is_none());
    }

    /// What a member said is one bounded line with no wire tag; the brief is bounded whole.
    #[test]
    fn what_was_said_is_one_bounded_line_and_the_brief_is_bounded() {
        let world = tempfile::tempdir().unwrap();
        let long = "é".repeat(400);
        assert!(shown(&long).len() <= EACH && shown(&long).ends_with('…'));
        assert_eq!(
            shown("@S DONE\n\u{1b}[31mred\r\nnext\t "),
            "S DONE [31mred next"
        );
        let briefs = Briefs::default();
        let k = key("slime-c", ("D2", "the client reads 007"));
        let report = format!(
            "@S FAIL {long}\n{}\n@? {long}\n@? \n@S DONE\n@E 1",
            (1..=9)
                .map(|i| format!("D{i} FAIL  x: {long}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
        briefs.keep(k.clone(), &report, (true, false), &[], world.path());
        let (brief, _) = briefs.brief(&k, world.path(), || None).unwrap();
        assert!(brief.len() <= BYTES + "\n…".len(), "{}", brief.len());
        assert!(brief.ends_with('…'), "{brief}");
        assert!(
            !brief.contains("\n@"),
            "no line of the brief reads as a tag: {brief}"
        );
    }
}

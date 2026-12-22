//! The retry brief, the lab's: behind the `retry_brief` unit (off by default, `--units
//! +retry_brief`), in structured-coding and collective-coding.
//!
//! A part that failed goes back, most often to the same body: in five saved collective sessions, 54
//! of 75 assignments went to a member already used. What reaches the body again is the board, where
//! its findings (`@F`) and what it wrote (`@W`) were posted. Its failure and its open question went
//! to its dispatcher alone: on a3244779 a member sent the same order four times was told its first
//! finding on the second attempt, and neither its failure nor its question.
//!
//! With the unit on, the harness keeps how each body's orders ended, in memory, for the rest of the
//! ask. A body sent back opens with a short brief, at most [`BYTES`]: what the harness measured (the
//! lines that fail, the first line of each check that failed, whether the landing stood) and,
//! apart, what the body said (its status and its questions). What it said is given its room first,
//! so a long list of lines never pushes the failure's own words out.
//!
//! **Which earlier order.** The latest one to the same body that shares a `Done when` line, by name
//! *and* text: never by a line's name alone. Two orders that both carry lines and share none are two
//! jobs, and nothing is said. When either carries none, the harness cannot tell: the body hears of
//! its last order, quoted, and is told it may have been another job. The first build asked for the
//! same lines and the same checks, and in the second lab pilot it could not fire: no order of the
//! collective's carried a line, though 11 of its 17 went to a member sent back.
//!
//! When the tree or the body's checks changed since, what was measured is said to be of then, and the
//! checks run again now. Every order to a body that had one before is journaled, with the brief it
//! was given or why it was given none. No model is asked anything, nothing outlives the ask, and the
//! retry limit, the law and what is put back are as they were.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use mikata_world::Roster;

use crate::lines::Line;

/// The most a brief may hold, in bytes.
pub const BYTES: usize = 700;

/// The most of one thing said or measured a brief carries, in bytes.
const EACH: usize = 160;

/// The most of the earlier order, or of what changed since, that a brief's own words quote: short
/// enough that they, and the body's half, leave room for what was measured.
const QUOTED: usize = 80;

/// How a brief begins when the earlier order was for the same job.
pub const HEAD: &str = "\n\nYour last attempt at this job, in this ask";

/// How a brief begins when the harness cannot tell whether it was.
pub const LAST: &str = "\n\nYour last order in this ask";

/// How the journal begins each word on a body sent back.
pub const NOTE: &str = "retry brief: ";

/// One order, as the brief matches it: the body, the lines it carries, what it asks, and the checks
/// on the body's card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    to: String,
    lines: Vec<Line>,
    ask: String,
    checks: Vec<String>,
}

impl Job {
    /// The job of an order to `to` that asks `ask` and carries `lines`.
    #[must_use]
    pub fn of(to: &str, lines: &[Line], ask: &str, roster: &Roster) -> Self {
        let first = ask.lines().map(str::trim).find(|l| !l.is_empty());
        Job {
            to: to.to_owned(),
            lines: lines.to_vec(),
            ask: shown(first.unwrap_or_default()),
            checks: roster
                .creatures
                .get(to)
                .map(|c| c.verify.clone())
                .unwrap_or_default(),
        }
    }

    fn shares(&self, other: &Job) -> bool {
        self.lines.iter().any(|l| other.lines.contains(l))
    }

    fn names(&self) -> String {
        let names: Vec<&str> = self.lines.iter().map(|(n, _)| n.as_str()).collect();
        names.join(", ")
    }
}

/// One attempt, as the harness saw it end.
#[derive(Debug, Clone)]
struct Attempt {
    job: Job,
    /// Which attempt at the job it was, from 1.
    n: u32,
    /// What the harness measured: the lines that fail, the checks that failed, the landing.
    measured: Vec<String>,
    /// What the body said its status was.
    status: String,
    /// The questions it left open.
    holes: Vec<String>,
    /// DONE, no line FAIL, no question and its gate passed: nothing to brief.
    clean: bool,
    /// The tree when it ended.
    at: crate::gate::Tree,
}

/// The latest attempt `job` is measured against, and whether it was surely the same job; `None`
/// when the body had no order, or only other jobs.
fn last<'a>(kept: &'a [Attempt], job: &Job) -> Option<(&'a Attempt, bool)> {
    let mine = || kept.iter().rev().filter(|a| a.job.to == job.to);
    if let Some(a) = mine().find(|a| a.job.shares(job)) {
        return Some((a, true));
    }
    mine()
        .next()
        .filter(|a| a.job.lines.is_empty() || job.lines.is_empty())
        .map(|a| (a, false))
}

/// The attempts of the ask in flight, in the order they ended: one session's, kept in memory.
#[derive(Debug, Default)]
pub struct Briefs(Mutex<Vec<Attempt>>);

impl Briefs {
    /// A new ask: every attempt of the last one forgotten.
    pub fn forget(&self) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    /// What the body `job` goes to hears of its last attempt, and the journal's note: no note for a
    /// body's first order of the ask, a note alone when there is nothing to say. When the tree or
    /// the body's checks changed since, the checks are run again by `now`: `None` for a body with
    /// none, else what failed or gave no result.
    pub fn brief(
        &self,
        job: &Job,
        world: &Path,
        now: impl FnOnce() -> Option<Vec<String>>,
    ) -> (Option<String>, Option<String>) {
        // Read under the lock, run without it: a check may take its whole limit.
        let (last, sure) = {
            let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            if !kept.iter().any(|a| a.job.to == job.to) {
                return (None, None);
            }
            let Some((a, sure)) = last(&kept, job) else {
                let why = format!(
                    "{NOTE}none for {}: its earlier orders were other jobs",
                    job.to
                );
                return (None, Some(why));
            };
            (a.clone(), sure)
        };
        if last.clean {
            let why = format!("{NOTE}none for {}: its last attempt ended clean", job.to);
            return (None, Some(why));
        }
        let moved = crate::gate::moved_since(&last.at, world);
        let recoded = last.job.checks != job.checks;
        let mut out = if sure {
            format!("{HEAD} (attempt {}, {}).", last.n, last.job.names())
        } else {
            format!(
                "{LAST}, which may have been another job: \"{}\".",
                cut(&last.job.ask, QUOTED)
            )
        };
        let mut said = format!(
            "\nSaid by you then, not checked:\n- status: {}",
            last.status
        );
        for h in &last.holes {
            let _ = write!(said, "\n- open question: {h}");
        }
        let mut measured = last.measured.clone();
        if !moved.is_empty() || recoded {
            let changed = match (moved.is_empty(), recoded) {
                (true, _) => "your checks were changed since".to_owned(),
                (false, false) => format!("the tree changed since: {}", moved.join(", ")),
                (false, true) => format!(
                    "the tree and your checks changed since: {}",
                    moved.join(", ")
                ),
            };
            let _ = write!(
                out,
                "\nMeasured by the harness then ({}):",
                cut(&shown(&changed), QUOTED)
            );
            // What holds now comes first: it is the reading that still counts.
            let again = match now() {
                Some(f) if f.is_empty() => vec!["now, run again, your checks all hold".to_owned()],
                Some(f) => f
                    .iter()
                    .map(|f| format!("now, run again: {}", shown(&first_line(f))))
                    .collect(),
                None => Vec::new(),
            };
            measured.splice(0..0, again);
        } else {
            out.push_str("\nMeasured by the harness:");
        }
        // The body's own words are held to half the brief, and what was measured takes the rest.
        let said = cut(&said, BYTES / 2);
        let room = BYTES - said.len();
        for m in measured {
            let left = room.saturating_sub(out.len() + "\n- \n…".len());
            if m.len() > left {
                // The first of what does not fit is shortened, while enough is left to read.
                if left >= QUOTED / 2 {
                    let _ = write!(out, "\n- {}", cut(&m, left));
                }
                out.push_str("\n…");
                break;
            }
            let _ = write!(out, "\n- {m}");
        }
        out.push_str(&said);
        let note = format!(
            "{NOTE}given to {} ({}), {} bytes{}",
            job.to,
            if sure {
                format!("attempt {} at {}", last.n + 1, last.job.names())
            } else {
                "its last order, the job not known the same".to_owned()
            },
            out.len(),
            if moved.is_empty() && !recoded {
                ""
            } else {
                ", checks run again"
            }
        );
        (Some(out), Some(note))
    }

    /// Keep how an attempt at `job` ended: its report as its dispatcher reads it, whether its
    /// landing stood (`landed`, `put_back`), and the verdicts of the gates below it, the latest
    /// last; the tree of `world` as it stands is what it is measured on.
    pub fn keep(
        &self,
        job: Job,
        report: &str,
        (landed, put_back): (bool, bool),
        gates: &[crate::gate::GateVerdict],
        world: &Path,
    ) {
        let mut status = String::new();
        let mut holes = Vec::new();
        let (mut failed, mut passed, mut unchecked) = (Vec::new(), Vec::new(), Vec::new());
        for line in report.lines().map(str::trim) {
            if let Some(s) = line.strip_prefix("@S ") {
                status = shown(s);
            } else if let Some(h) = line.strip_prefix("@? ") {
                holes.push(shown(h));
            } else if let Some((name, mark)) = line
                .split_once(' ')
                .filter(|(name, _)| crate::lines::is_name(name))
            {
                if mark.starts_with("FAIL") {
                    failed.push(shown(line));
                } else if mark.starts_with("PASS") {
                    passed.push(name.to_owned());
                } else {
                    unchecked.push(name.to_owned());
                }
            }
        }
        let gate = gates.last();
        let clean = status.split_whitespace().next() == Some("DONE")
            && holes.is_empty()
            && failed.is_empty()
            && gate.is_none_or(crate::gate::GateVerdict::passed);
        // What failed first; the lines that pass, or that nothing checked, by name alone.
        let mut measured = failed;
        if let Some(v) = gate {
            let ended = v.failures.iter().chain(&v.unverified);
            measured.extend(ended.map(|f| shown(&first_line(f))));
        }
        measured.push(
            match (landed, put_back) {
                (_, true) => "its landing was put back",
                (true, false) => "its landing stands",
                (false, false) => "it landed nothing",
            }
            .into(),
        );
        for (names, what) in [(passed, "PASS"), (unchecked, "unchecked")] {
            if !names.is_empty() {
                measured.push(shown(&format!("{what}: {}", names.join(", "))));
            }
        }
        let at = crate::gate::snapshot(world);
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let n = last(&kept, &job)
            .filter(|(_, sure)| *sure)
            .map_or(1, |(a, _)| a.n + 1);
        kept.push(Attempt {
            job,
            n,
            measured,
            status,
            holes,
            clean,
            at,
        });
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
    cut(flat, EACH)
}

/// `text` at most `most` bytes, cut on a character.
fn cut(text: &str, most: usize) -> String {
    if text.len() <= most {
        return text.to_owned();
    }
    let mut end = most - '…'.len_utf8();
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &text[..end])
}

#[cfg(test)]
mod tests {
    use super::{BYTES, Briefs, EACH, HEAD, Job, LAST, shown};

    fn job(to: &str, lines: &[(&str, &str)]) -> Job {
        Job {
            to: to.into(),
            lines: lines
                .iter()
                .map(|(n, t)| ((*n).into(), (*t).into()))
                .collect(),
            ask: format!("make {to}'s part"),
            checks: vec!["test -f lib/done.txt".into()],
        }
    }

    const D2: (&str, &str) = ("D2", "the client reads 007");
    const FAILED: &str = "@S FAIL tried converting the ID to a number\nD1 PASS  x\nD2 FAIL  the human's \
pin: node client/read.ts # D2: printed 7\nD3 unchecked: no verify line names it\n@? can the legacy \
numeric path stay separate?\n@E 99";

    #[test]
    fn a_body_sent_back_hears_its_last_attempt_measured_and_said_apart() {
        let world = tempfile::tempdir().unwrap();
        let briefs = Briefs::default();
        let k = job("slime-c", &[D2]);
        let fresh = briefs.brief(&k, world.path(), || None);
        assert_eq!(
            fresh,
            (None, None),
            "its first order: nothing said, nothing journaled"
        );
        briefs.keep(k.clone(), FAILED, (true, false), &[], world.path());
        // Sent back for part of the job, or for more of it: a line in common is the same job.
        for again in [k.clone(), job("slime-c", &[("D4", "both sides"), D2])] {
            let (brief, note) = briefs.brief(&again, world.path(), || panic!("nothing moved"));
            let (brief, note) = (brief.unwrap(), note.unwrap());
            assert!(
                brief.starts_with(&format!("{HEAD} (attempt 1, D2).")),
                "{brief}"
            );
            let (measured, said) = brief.split_once("Said by you then, not checked:").unwrap();
            assert!(measured.contains("- D2 FAIL the human's pin"), "{brief}");
            assert!(measured.contains("- its landing stands"), "{brief}");
            assert!(measured.contains("- PASS: D1\n- unchecked: D3"), "{brief}");
            assert!(
                said.contains("- status: FAIL tried converting the ID"),
                "{brief}"
            );
            assert_eq!(
                said.matches("can the legacy numeric path").count(),
                1,
                "{brief}"
            );
            assert!(
                note.starts_with("retry brief: given to slime-c (attempt 2 at D2)"),
                "{note}"
            );
        }
    }

    /// Orders with no line, as the collective's were in the second lab pilot: the last order is
    /// quoted, and said to be perhaps another job.
    #[test]
    fn an_order_with_no_line_hears_of_the_last_one_and_that_it_may_be_another_job() {
        let world = tempfile::tempdir().unwrap();
        for (first, second) in [(vec![], vec![]), (vec![D2], vec![]), (vec![], vec![D2])] {
            let briefs = Briefs::default();
            briefs.keep(
                job("slime-c", &first),
                FAILED,
                (false, true),
                &[],
                world.path(),
            );
            let (brief, note) = briefs.brief(&job("slime-c", &second), world.path(), || None);
            let brief = brief.unwrap();
            assert!(
                brief.starts_with(&format!(
                    "{LAST}, which may have been another job: \"make slime-c's part\"."
                )),
                "{brief}"
            );
            assert!(brief.contains("its landing was put back"), "{brief}");
            assert!(note.unwrap().contains("the job not known the same"));
        }
    }

    /// Another body hears nothing; the same name over other text is another job, and the journal
    /// says why there is no brief; a clean attempt leaves nothing to say; a new ask starts empty.
    #[test]
    fn no_brief_for_another_body_another_job_a_clean_end_or_a_new_ask() {
        let world = tempfile::tempdir().unwrap();
        let briefs = Briefs::default();
        briefs.keep(
            job("slime-c", &[D2]),
            FAILED,
            (true, false),
            &[],
            world.path(),
        );
        let ask = |j: &Job| briefs.brief(j, world.path(), || None);
        assert_eq!(ask(&job("slime-s", &[D2])), (None, None));
        let (brief, note) = ask(&job("slime-c", &[("D2", "the service sends 007")]));
        assert!(
            brief.is_none()
                && note
                    .unwrap()
                    .ends_with("its earlier orders were other jobs")
        );
        briefs.keep(
            job("slime-c", &[D2]),
            "@S DONE\nD2 PASS  the human's pin\n@E 9",
            (true, false),
            &[],
            world.path(),
        );
        let (brief, note) = ask(&job("slime-c", &[D2]));
        assert!(brief.is_none() && note.unwrap().ends_with("its last attempt ended clean"));
        briefs.forget();
        assert_eq!(ask(&job("slime-c", &[D2])), (None, None));
    }

    /// The tree or the checks changed since: what was measured is said to be of then, and the
    /// checks run again now, first.
    #[test]
    fn a_change_since_makes_the_measure_history_and_runs_the_checks_again() {
        let world = tempfile::tempdir().unwrap();
        std::fs::write(world.path().join("a.txt"), "1\n").unwrap();
        let briefs = Briefs::default();
        briefs.keep(
            job("slime-c", &[D2]),
            FAILED,
            (false, true),
            &[],
            world.path(),
        );
        let again = || Some(vec!["traits hold: `x` failed:\n\n[exit 1]".to_owned()]);
        let mut recoded = job("slime-c", &[D2]);
        recoded.checks = vec!["node --test client/".into()];
        let brief = briefs.brief(&recoded, world.path(), again).0.unwrap();
        assert!(
            brief.contains("harness then (your checks were changed since):"),
            "{brief}"
        );
        // Another length: two writes inside one tick of the clock keep the same stamps.
        std::fs::write(world.path().join("a.txt"), "22\n").unwrap();
        let (brief, note) = briefs.brief(&job("slime-c", &[D2]), world.path(), again);
        let brief = brief.unwrap();
        assert!(
            brief.contains(
                "then (the tree changed since: `a.txt`):\n- now, run again: traits hold: `x` failed: \
[exit 1]\n- D2 FAIL"
            ),
            "{brief}"
        );
        assert!(note.unwrap().ends_with("checks run again"));
    }

    /// However long the list and the words, the brief is bounded, no line of it reads as a tag of
    /// the wire, and the body's own status and question still fit.
    #[test]
    fn a_long_list_never_pushes_out_the_failure_or_the_question() {
        let world = tempfile::tempdir().unwrap();
        let long = "é".repeat(400);
        assert!(shown(&long).len() <= EACH && shown(&long).ends_with('…'));
        assert_eq!(
            shown("@S DONE\n\u{1b}[31mred\r\nnext\t "),
            "S DONE [31mred next"
        );
        let briefs = Briefs::default();
        let marks: Vec<String> = (1..=9).map(|i| format!("D{i} FAIL  x: {long}")).collect();
        let report = format!("@S FAIL {long}\n{}\n@? {long}\n@E 1", marks.join("\n"));
        briefs.keep(
            job("slime-c", &[D2]),
            &report,
            (true, false),
            &[],
            world.path(),
        );
        let brief = briefs
            .brief(&job("slime-c", &[D2]), world.path(), || None)
            .0
            .unwrap();
        assert!(brief.len() <= BYTES, "{}", brief.len());
        assert!(
            brief.contains("- D1 FAIL") && brief.contains("- status: FAIL"),
            "{brief}"
        );
        assert!(
            brief.contains("- open question: é") && !brief.contains("\n@"),
            "{brief}"
        );
    }

    /// The longest a brief's own words can be (another job's order quoted, a long list of files
    /// moved) with the longest of the body's: 763 bytes in the first live run.
    #[test]
    fn the_briefs_own_words_are_bounded_with_the_rest() {
        let world = tempfile::tempdir().unwrap();
        let briefs = Briefs::default();
        let long = "a word ".repeat(60);
        let mut first = job("slime-c", &[]);
        first.ask = shown(&long);
        let report = format!("@S FAIL {long}\n@? {long}\n@? {long}\n@E 1");
        briefs.keep(first, &report, (true, false), &[], world.path());
        for i in 0..30 {
            std::fs::write(world.path().join(format!("a-long-file-name-{i}.txt")), "x").unwrap();
        }
        let failed = || Some(vec![format!("traits hold: `{long}` failed:\n{long}"); 3]);
        let (brief, _) = briefs.brief(&job("slime-c", &[]), world.path(), failed);
        let brief = brief.unwrap();
        assert!(brief.len() <= BYTES, "{}: {brief}", brief.len());
        assert!(brief.contains("- now, run again: "), "{brief}");
        assert!(brief.contains("- open question: a word"), "{brief}");
    }
}

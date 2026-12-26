//! Requirements held by their own cases: the lab's first change to structured-coding since it was
//! frozen, behind the `requirements` unit (off by default, `--units +requirements`; in
//! structured-coding only).
//!
//! The chain carries the ask's `## Done when` lines down, and each part's report comes back with
//! one mark a line. Today that mark is the exit code of the verify line an Orc coded for it. A
//! command that only reads a file (`cat src/done.txt`) passes whatever the file holds, one that
//! tests another case passes for the wrong reason, and one that passed before any work shows
//! nothing of the work: on the five-repository screen two parts came back PASS that were not
//! done. And a part's plan item closes when its landing stands, whatever its lines say, so a
//! landing that left its line red reads, one rank up, as finished.
//!
//! With the unit on, a line that names its own case — `` `<command>` must give `<output>` ``, or
//! `` `<command>` must stay as it is today `` — is held by the harness. Its command is the
//! human's, from the ask: no Orc writes it and none can replace it. The harness runs it once on
//! the tree as the ask found it ([`Ledger::open`]), and again wherever a mark is read; what it
//! prints is compared with what the line states, exactly but for the blanks at its end. Light-coding
//! sets letter case and blanks aside ([`crate::done`]), since a reader who never saw the code may
//! have written its list; here the human wrote the command and its output, and `requestid` for
//! `requestId` is a broken message.
//! A line is then one of four ([`State`]):
//!
//! - **proven**: its case gives what the line states, and did not before the work;
//! - **preserved**: it gave it before the work too, and still does: held, not shown;
//! - **failed**: its case ran and gave something else;
//! - **unverified**: nothing could be said — the line names no case, its case could not run (a
//!   program not found) or was killed at its limit, the tree moved while the cases ran, or the
//!   line is not the ask's own.
//!
//! A part's landing is never refused for a line: a line may need another part, and a part that
//! did its half keeps it. Its plan item still closes as before; the line's mark says where the
//! line stands. Only the coordinator — the session's own run — holds the list: whenever it
//! answers, every case runs again on the work as it stands, whatever body changed it, and a line
//! failed, or a case with no result, sends the answer back, as light-coding's list does. A line
//! that names no case refuses nothing: it is said unverified, for the human.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use mikata_tools::{Context, Tool, call};
use serde_json::json;

use crate::changes::Said;
use crate::lines::Line;

/// Why a line is no case the harness can hold: it names no command and output of its own.
pub const NO_CASE: &str = "it names no case of its own (`<command>` must give `<output>`), so \
nothing holds it but a body's word";

/// Why a line whose command only prints words is no case: it runs nothing of the code.
pub const ONLY_WORDS: &str = "its command only prints words it holds: it runs nothing of the code";

/// What a case's command must do on the work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expect {
    /// Print the output its line states, exactly.
    Give(String),
    /// Do exactly what it did on the tree as the ask found it.
    Stay,
}

/// A trusted case: the command a line names and what it must do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    /// The command, as the line writes it.
    pub command: String,
    /// What it must do on the work.
    pub expect: Expect,
}

/// The case a line's text names: one command in backticks, then `must give` and the output in
/// backticks, or `must stay`. Nothing else is read: arbitrary prose stays a body's to check.
///
/// # Errors
///
/// Why the line is no case ([`NO_CASE`], [`ONLY_WORDS`]).
pub fn case_of(text: &str) -> Result<Case, &'static str> {
    let rest = text.trim().strip_prefix('`').ok_or(NO_CASE)?;
    let (command, after) = rest.split_once('`').ok_or(NO_CASE)?;
    let command = command.trim();
    if command.is_empty() {
        return Err(NO_CASE);
    }
    let after = after.trim_start();
    let expect = if let Some(tail) = phrase(after, "must give") {
        let out = tail
            .trim_start()
            .strip_prefix('`')
            .and_then(|o| o.split_once('`'))
            .map(|(o, _)| crate::done::stated(o))
            .filter(|o| !o.is_empty())
            .ok_or(NO_CASE)?;
        Expect::Give(out)
    } else if phrase(after, "must stay").is_some() {
        Expect::Stay
    } else {
        return Err(NO_CASE);
    };
    if crate::done::prints_only_words(command) {
        return Err(ONLY_WORDS);
    }
    Ok(Case {
        command: command.to_owned(),
        expect,
    })
}

/// `text` after `words` when it begins with them, letter case set aside.
fn phrase<'a>(text: &'a str, words: &str) -> Option<&'a str> {
    let head = text.get(..words.len())?;
    head.eq_ignore_ascii_case(words)
        .then(|| &text[words.len()..])
}

/// Where a requirement stands on one tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Its case gives what the line states, and did not before the work.
    Proven,
    /// Its case did so before the work too, and still does: held, not shown.
    Preserved,
    /// Its case ran and gave something else.
    Failed,
    /// Nothing could be said of it.
    Unverified,
}

impl State {
    /// The word as notes write it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            State::Proven => "proven",
            State::Preserved => "preserved",
            State::Failed => "failed",
            State::Unverified => "unverified",
        }
    }

    /// Whether the line holds: proven or preserved.
    #[must_use]
    pub fn holds(self) -> bool {
        matches!(self, State::Proven | State::Preserved)
    }
}

/// One line as the harness found it on one tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The line, by name.
    pub line: String,
    /// Where it stands.
    pub state: State,
    /// What ran and what it gave, or why nothing could be said.
    pub said: String,
    /// Whether the line names a case: one that names none refuses nothing.
    pub case: bool,
}

impl Found {
    /// The line's mark under a report's status line: `PASS` and `FAIL` as the chain writes them,
    /// with what the harness saw; `unchecked` for a line it could say nothing of.
    #[must_use]
    pub fn mark(&self) -> String {
        let (line, said) = (&self.line, &self.said);
        match self.state {
            State::Proven => format!("{line} PASS  proven by the harness: {said}"),
            State::Preserved => format!("{line} PASS  held, not shown: {said}"),
            State::Failed => format!("{line} FAIL  the harness ran its case: {said}"),
            State::Unverified => format!("{line} unchecked: {said}"),
        }
    }

    /// Whether the coordinator's answer is refused for this line: a case failed, or gave no
    /// result. A line that names no case refuses nothing.
    #[must_use]
    pub fn refuses(&self) -> bool {
        self.case && !self.state.holds()
    }
}

/// What a case's command did on the tree as the ask found it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Before {
    /// It ran, and said this.
    Said(Said),
    /// It gave no result, for this reason.
    Unread(String),
}

/// The ask's list as the harness holds it for one session: every body of the session reads the
/// same ledger, and the coordinator's run opens it at each ask.
#[derive(Debug, Default)]
pub struct Ledger(Mutex<Held>);

#[derive(Debug, Default, Clone)]
struct Held {
    /// The ask's list, in order.
    lines: Vec<Line>,
    /// Each line's case, or why it names none, and what that case did before the work.
    cases: BTreeMap<String, (Result<Case, &'static str>, Option<Before>)>,
}

impl Ledger {
    /// Open the ask `ask`: its `## Done when` list read ([`crate::lines::of_ask`]) and each line's
    /// case run once on the tree as it stands, which is the tree as the ask found it; each run
    /// may take `secs`. What the journal is told; `None` for an ask with no list.
    pub fn open(
        &self,
        ask: &str,
        secs: u64,
        tools: &[Box<dyn Tool>],
        cx: &mut Context,
    ) -> Option<String> {
        let lines = crate::lines::of_ask(ask);
        let mut held = Held {
            lines: lines.clone(),
            cases: BTreeMap::new(),
        };
        let mut said = Vec::new();
        for (name, text) in &lines {
            let case = case_of(text);
            let before = case
                .as_ref()
                .ok()
                .map(|c| match run(&c.command, secs, tools, cx) {
                    Ok(s) => Before::Said(s),
                    Err(why) => Before::Unread(why),
                });
            said.push(match (&case, &before) {
                (Ok(c), Some(Before::Said(s))) => {
                    format!("{name} {} before the work", did(&c.command, s))
                }
                (Ok(c), Some(Before::Unread(why))) => {
                    format!("{name}: `{}` gave no result: {why}", shown(&c.command))
                }
                _ => format!("{name} names no case"),
            });
            held.cases.insert(name.clone(), (case, before));
        }
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = held;
        (!lines.is_empty()).then(|| {
            format!(
                "requirements, as the ask found the tree: {}",
                said.join("; ")
            )
        })
    }

    /// The ask's list, in order: empty before an ask with a list opens it.
    #[must_use]
    pub fn lines(&self) -> Vec<Line> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .lines
            .clone()
    }

    /// The lines `wanted` judged on the work as it stands, each named once, in order. A line is
    /// the ask's only when its name and its text are both the ask's own. Each case is run once,
    /// within `secs`; when the tree moves while they run, nothing they said is of one tree, and
    /// every case is unverified.
    pub fn judge(
        &self,
        wanted: &[Line],
        secs: u64,
        tools: &[Box<dyn Tool>],
        cx: &mut Context,
    ) -> Vec<Found> {
        // Read under the lock, run without it: a case may take its whole limit.
        let held = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let world = cx.world().to_path_buf();
        let at = crate::gate::snapshot(&world);
        let mut found: Vec<Found> = Vec::new();
        for (name, text) in wanted {
            if found.iter().any(|f| f.line == *name) {
                continue;
            }
            let ours = held.lines.iter().any(|(n, t)| n == name && t == text);
            let unverified = |said: &str| Found {
                line: name.clone(),
                state: State::Unverified,
                said: said.to_owned(),
                case: false,
            };
            found.push(match held.cases.get(name) {
                _ if !ours => unverified(
                    "it is not a line of the ask's own list, so there is no reading of it before \
                     the work",
                ),
                Some((Ok(case), Some(before))) => {
                    let (state, said) = judged(case, before, run(&case.command, secs, tools, cx));
                    Found {
                        line: name.clone(),
                        state,
                        said,
                        case: true,
                    }
                }
                Some((Err(why), _)) => unverified(why),
                _ => unverified(NO_CASE),
            });
        }
        let moved = crate::gate::moved_since(&at, &world);
        if !moved.is_empty() {
            for f in found.iter_mut().filter(|f| f.case) {
                f.state = State::Unverified;
                f.said = format!(
                    "the tree moved while the cases ran ({}), so no case speaks of one tree",
                    moved.join(", ")
                );
            }
        }
        found
    }
}

/// What the journal is told of lines judged: one clause a line, `at` saying where.
#[must_use]
pub fn note(at: &str, found: &[Found]) -> String {
    let lines: Vec<String> = found
        .iter()
        .map(|f| format!("{} {}: {}", f.line, f.state.word(), f.said))
        .collect();
    format!("requirements, {at}: {}", lines.join("; "))
}

/// A line's state from what its case did before the work and does now.
fn judged(case: &Case, before: &Before, now: Result<Said, String>) -> (State, String) {
    let command = &case.command;
    let now = match now {
        Ok(now) => now,
        Err(why) => {
            return (
                State::Unverified,
                format!("`{}` gave no result: {why}", shown(command)),
            );
        }
    };
    match &case.expect {
        Expect::Give(out) if gives(&now, out) => match before {
            Before::Said(was) if gives(was, out) => (
                State::Preserved,
                format!(
                    "`{}` gives `{}`, as it did before the work",
                    shown(command),
                    shown(out)
                ),
            ),
            Before::Said(was) => (
                State::Proven,
                format!(
                    "`{}` gives `{}`; before the work it {}",
                    shown(command),
                    shown(out),
                    did_alone(was)
                ),
            ),
            Before::Unread(why) => (
                State::Preserved,
                format!(
                    "`{}` gives `{}`; what it gave before the work is not known ({why})",
                    shown(command),
                    shown(out)
                ),
            ),
        },
        Expect::Give(out) => (
            State::Failed,
            format!(
                "{}; the line must give `{}`{}",
                did(command, &now),
                shown(out),
                near(&now, out)
            ),
        ),
        Expect::Stay => match before {
            Before::Said(was) if *was == now => (
                State::Preserved,
                format!("{}, as it did before the work", did(command, &now)),
            ),
            Before::Said(was) => (
                State::Failed,
                format!(
                    "{} before the work and {} now; the line must stay",
                    did(command, was),
                    did_alone(&now)
                ),
            ),
            Before::Unread(why) => (
                State::Unverified,
                format!(
                    "what `{}` did before the work is not known: {why}",
                    shown(command)
                ),
            ),
        },
    }
}

/// Whether what a command said gives `out`: it ran to its end and printed `out`, letter for
/// letter.
fn gives(said: &Said, out: &str) -> bool {
    said.ok && said.out == out
}

/// What is added to a failed line whose output is right but for its letter case or blanks: the
/// two read alike, and a body told only that they differ may not see where.
fn near(said: &Said, out: &str) -> &'static str {
    if said.ok && crate::done::loose(&said.out) == crate::done::loose(out) {
        " (they differ only in letter case or blanks)"
    } else {
        ""
    }
}

/// `` `command` prints `…` `` or `` `command` fails (…) ``.
fn did(command: &str, said: &Said) -> String {
    format!("`{}` {}", shown(command), did_alone(said))
}

fn did_alone(said: &Said) -> String {
    if said.ok {
        format!("printed `{}`", shown(&said.out))
    } else {
        format!("failed ({})", crate::done::failure(&said.err))
    }
}

fn shown(text: &str) -> String {
    crate::done::clipped(text)
}

/// What `command` says on the world as it stands, the world's own path written `<world>`; or
/// why it gave no result: killed at its limit, refused before it ran, or a program the shell
/// could not find or start (126, 127). Any other failure is what the command said.
fn run(
    command: &str,
    secs: u64,
    tools: &[Box<dyn Tool>],
    cx: &mut Context,
) -> Result<Said, String> {
    let args = json!({"command": command, "timeout_ms": secs.saturating_mul(1000)});
    let o = call(tools, "bash", &args.to_string(), cx);
    let last = || {
        o.content
            .lines()
            .map(str::trim)
            .rfind(|l| !l.is_empty())
            .unwrap_or("it said nothing")
            .to_owned()
    };
    if o.meta.timed_out {
        return Err(format!("killed at its limit of {secs}s"));
    }
    if o.meta.class.is_none() {
        return Err(format!("it did not run: {}", last()));
    }
    if matches!(o.meta.exit, Some(126 | 127)) {
        return Err(format!("it cannot run here: {}", last()));
    }
    let mut names = vec![cx.world().display().to_string()];
    if let Ok(real) = cx.world().canonicalize() {
        let real = real.display().to_string();
        if !names.contains(&real) {
            names.push(real);
        }
    }
    Ok(crate::changes::said_of(&o, &names))
}

#[cfg(test)]
mod tests {
    use super::{Case, Expect, Ledger, NO_CASE, ONLY_WORDS, State, case_of};
    use mikata_races::Race;
    use mikata_tools::{Context, Sandbox, Tool, registry};

    fn world() -> (tempfile::TempDir, Context) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        let cx = Context::new(Race::Summoner, dir.path().canonicalize().unwrap(), &["."])
            .with_sandbox(Sandbox::None("these tests run unguarded".into()))
            .with_unguarded(true);
        (dir, cx)
    }

    fn ask(lines: &str) -> String {
        format!("Leave a marker.\n\n## Done when\n{lines}")
    }

    #[test]
    fn a_case_is_a_command_and_what_it_must_give_or_that_it_must_stay() {
        assert_eq!(
            case_of("`cargo run -q --bin service -- 007` must give `{\"requestId\":\"007\"}`"),
            Ok(Case {
                command: "cargo run -q --bin service -- 007".into(),
                expect: Expect::Give("{\"requestId\":\"007\"}".into()),
            })
        );
        assert_eq!(
            case_of("`node client/read.ts '{\"id\":7}'` Must Give `7`").map(|c| c.expect),
            Ok(Expect::Give("7".into()))
        );
        assert_eq!(
            case_of("`sh legacy.sh` must stay as it is today").map(|c| c.expect),
            Ok(Expect::Stay)
        );
    }

    #[test]
    fn prose_a_bare_answer_or_an_empty_output_is_no_case() {
        for prose in [
            "src/done.txt holds `done`",
            "the help text is clear",
            "`cat src/done.txt` holds done",
            "`cat src/done.txt` must give ``",
            "`` must give `done`",
        ] {
            assert_eq!(case_of(prose), Err(NO_CASE), "{prose}");
        }
        assert_eq!(case_of("`echo done` must give `done`"), Err(ONLY_WORDS));
    }

    /// The four file cases of the diagnostic on a3244779, now held by the line's own case: a
    /// command that reads the file shows what it holds, so wrong content never passes.
    #[test]
    fn a_case_shows_what_the_file_holds_and_when_the_work_made_it_so() {
        let tools: Vec<Box<dyn Tool>> = registry();
        let line = "- D1: `cat src/done.txt` must give `done`\n";
        for (start, end, state) in [
            (Some("old\n"), "wrong\n", State::Failed),
            (None, "wrong\n", State::Failed),
            (None, "done\n", State::Proven),
            (Some("old\n"), "done \n", State::Proven),
            (Some("old\n"), "DONE\n", State::Failed),
            (Some("old\n"), "do ne\n", State::Failed),
            (Some("done\n"), "done\n", State::Preserved),
        ] {
            let (dir, mut cx) = world();
            let file = dir.path().join("src/done.txt");
            if let Some(text) = start {
                std::fs::write(&file, text).unwrap();
            }
            let ledger = Ledger::default();
            let said = ledger.open(&ask(line), 10, &tools, &mut cx).unwrap();
            assert!(
                said.starts_with("requirements, as the ask found the tree: D1"),
                "{said}"
            );
            std::fs::write(&file, end).unwrap();
            let found = ledger.judge(&ledger.lines(), 10, &tools, &mut cx);
            assert_eq!(found.len(), 1);
            assert_eq!(
                found[0].state, state,
                "{start:?} -> {end:?}: {}",
                found[0].said
            );
            assert!(found[0].case);
            assert_eq!(found[0].refuses(), !state.holds());
        }
    }

    #[test]
    fn a_line_that_must_stay_holds_while_it_does_what_it_did() {
        let tools: Vec<Box<dyn Tool>> = registry();
        let (dir, mut cx) = world();
        std::fs::write(dir.path().join("src/old.txt"), "7\n").unwrap();
        let ledger = Ledger::default();
        ledger.open(
            &ask("- D3: `cat src/old.txt` must stay as it is today\n"),
            10,
            &tools,
            &mut cx,
        );
        let found = ledger.judge(&ledger.lines(), 10, &tools, &mut cx);
        assert_eq!(found[0].state, State::Preserved, "{}", found[0].said);
        std::fs::write(dir.path().join("src/old.txt"), "007\n").unwrap();
        let found = ledger.judge(&ledger.lines(), 10, &tools, &mut cx);
        assert_eq!(found[0].state, State::Failed, "{}", found[0].said);
        assert!(
            found[0]
                .mark()
                .starts_with("D3 FAIL  the harness ran its case: ")
        );
    }

    /// No result is no pass: a case killed at its limit, or a program the shell cannot find.
    #[test]
    fn a_case_with_no_result_is_unverified_and_refuses() {
        let tools: Vec<Box<dyn Tool>> = registry();
        let (dir, mut cx) = world();
        std::fs::write(dir.path().join("src/done.txt"), "done\n").unwrap();
        let ledger = Ledger::default();
        ledger.open(
            &ask(
                "- D1: `sleep 5; cat src/done.txt` must give `done`\n- D2: `no-such-program-here src/done.txt` must give `done`\n",
            ),
            1,
            &tools,
            &mut cx,
        );
        let found = ledger.judge(&ledger.lines(), 1, &tools, &mut cx);
        assert_eq!(found.len(), 2);
        for f in &found {
            assert_eq!(f.state, State::Unverified, "{}", f.said);
            assert!(f.refuses());
            assert!(f.mark().starts_with(&format!("{} unchecked: ", f.line)));
        }
        assert!(
            found[0].said.contains("killed at its limit"),
            "{}",
            found[0].said
        );
        assert!(
            found[1].said.contains("cannot run here"),
            "{}",
            found[1].said
        );
    }

    /// A line of another list, or the same name over other text, has no reading before the work;
    /// a line with no case is said and refuses nothing.
    #[test]
    fn only_the_asks_own_lines_are_judged_and_prose_refuses_nothing() {
        let tools: Vec<Box<dyn Tool>> = registry();
        let (dir, mut cx) = world();
        std::fs::write(dir.path().join("src/done.txt"), "done\n").unwrap();
        let ledger = Ledger::default();
        ledger.open(
            &ask("- D1: `cat src/done.txt` must give `done`\n- D2: the marker reads well\n"),
            10,
            &tools,
            &mut cx,
        );
        let wanted = vec![
            (
                "D1".to_owned(),
                "`cat src/other.txt` must give `done`".to_owned(),
            ),
            ("D2".to_owned(), "the marker reads well".to_owned()),
            (
                "D9".to_owned(),
                "`cat src/done.txt` must give `done`".to_owned(),
            ),
        ];
        let found = ledger.judge(&wanted, 10, &tools, &mut cx);
        assert_eq!(found.len(), 3);
        assert!(found.iter().all(|f| f.state == State::Unverified));
        assert!(found.iter().all(|f| !f.refuses()));
        assert_eq!(found[1].said, NO_CASE);
    }

    /// A case that writes a file the tree keeps moves the tree under the cases: none stands.
    #[test]
    fn a_tree_that_moves_while_the_cases_run_leaves_every_case_unverified() {
        let tools: Vec<Box<dyn Tool>> = registry();
        let (dir, mut cx) = world();
        std::fs::write(dir.path().join("src/done.txt"), "done\n").unwrap();
        let ledger = Ledger::default();
        ledger.open(
            &ask(
                "- D1: `cat src/done.txt` must give `done`\n- D2: `date >> src/log.txt; cat src/done.txt` must give `done`\n",
            ),
            10,
            &tools,
            &mut cx,
        );
        let found = ledger.judge(&ledger.lines(), 10, &tools, &mut cx);
        assert!(
            found
                .iter()
                .all(|f| f.state == State::Unverified && f.refuses()),
            "{found:?}"
        );
        assert!(found[0].said.contains("src/log.txt"), "{}", found[0].said);
    }
}

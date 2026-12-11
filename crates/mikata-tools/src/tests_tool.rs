//! `run_tests`, the tests toolbox's one tool (bench step 93, a prototype behind
//! `MIKATA_EXP_TESTS_TOOL=1`; not for main yet).
//!
//! It knows how a project runs its tests, never which tests exist: the runner is found from the
//! project's own files, the body names only a target, and the command goes through `bash`, so it
//! is classified, guarded and sandboxed as any command of the body. What comes back is the
//! command it ran, the counts, and the first failures, not the whole log. A project whose files do
//! not say how its tests run is told so, and the body uses `bash` as before.

use std::fmt::Write as _;
use std::path::Path;

use serde_json::{Value, json};

use mikata_races::ToolClass;

use crate::tool::{Context, Outcome, Tool};

/// The tool.
pub struct RunTests;

/// How long a test run may take before it is stopped, in milliseconds.
const DEADLINE_MS: u64 = 600_000;

/// The failures shown whole; the rest are counted.
const FAILURES_SHOWN: usize = 2;

/// The lines of one failure shown.
const FAILURE_LINES: usize = 40;

/// A project's test runner, as its files say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Runner {
    /// Python, configured for pytest and with pytest installed.
    Pytest,
    /// Python's own unittest.
    Unittest,
}

/// The runner a Python project's files name, or `None` for a project that is not one.
/// `pytest_installed` is asked only of a project configured for pytest.
#[must_use]
pub fn runner(world: &Path, pytest_installed: impl FnOnce() -> bool) -> Option<Runner> {
    let has = |name: &str| world.join(name).is_file();
    let says = |name: &str, needle: &str| {
        std::fs::read_to_string(world.join(name)).is_ok_and(|t| t.contains(needle))
    };
    let python = has("pyproject.toml") || has("setup.py") || has("setup.cfg");
    if !python {
        return None;
    }
    let pytest = has("pytest.ini")
        || has("conftest.py")
        || says("pyproject.toml", "[tool.pytest")
        || says("setup.cfg", "[tool:pytest]")
        || says("tox.ini", "[pytest]");
    Some(if pytest && pytest_installed() {
        Runner::Pytest
    } else {
        Runner::Unittest
    })
}

/// The target as the runner names it: unittest takes dotted names, pytest takes paths and
/// `::` ids. A path `tests/a/test_b.py` becomes `tests.a.test_b` for unittest, and a pytest id
/// `tests/a/test_b.py::C::t` becomes `tests.a.test_b.C.t`; a dotted name passes as it is.
#[must_use]
pub fn target_for(runner: Runner, target: &str) -> String {
    let target = target.trim();
    match runner {
        Runner::Pytest => target.replace(".py.", ".py::"),
        Runner::Unittest => {
            let (path, rest) = target.split_once("::").unwrap_or((target, ""));
            let module = path
                .trim_start_matches("./")
                .strip_suffix(".py")
                .map_or_else(|| path.to_owned(), |m| m.replace('/', "."));
            if rest.is_empty() {
                module
            } else {
                format!("{module}.{}", rest.replace("::", "."))
            }
        }
    }
}

/// The command that runs `target` (all tests when empty) with `runner`.
#[must_use]
pub fn command(runner: Runner, target: &str) -> String {
    let target = target.trim();
    let quoted = |t: &str| format!("'{}'", t.replace('\'', r"'\''"));
    match runner {
        Runner::Pytest if target.is_empty() => {
            "python3 -m pytest -q -x --no-header -p no:cacheprovider".into()
        }
        Runner::Pytest => format!(
            "python3 -m pytest -q --no-header -p no:cacheprovider {}",
            quoted(&target_for(runner, target))
        ),
        Runner::Unittest if target.is_empty() => "PYTHONPATH=. python3 -m unittest".into(),
        Runner::Unittest => format!(
            "PYTHONPATH=. python3 -m unittest {}",
            quoted(&target_for(runner, target))
        ),
    }
}

/// A test log made short: the summary lines, and the first failures whole up to a point.
#[must_use]
pub fn compact(log: &str) -> String {
    let lines: Vec<&str> = log.lines().collect();
    // A failure starts at unittest's `FAIL:` / `ERROR:` header or pytest's `___ name ___` rule.
    let starts: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            l.starts_with("FAIL: ")
                || l.starts_with("ERROR: ")
                || (l.starts_with("____") && l.ends_with("____"))
        })
        .map(|(i, _)| i)
        .collect();
    let summary: Vec<&str> = lines
        .iter()
        .filter(|l| {
            l.starts_with("Ran ")
                || l.starts_with("OK")
                || l.starts_with("FAILED")
                || (l.contains(" passed") || l.contains(" failed") || l.contains(" error"))
                    && l.starts_with('=')
                || l.starts_with("ModuleNotFoundError")
                || l.starts_with("ImportError")
        })
        .copied()
        .collect();
    let mut out = String::new();
    for (k, &start) in starts.iter().take(FAILURES_SHOWN).enumerate() {
        let end = starts
            .get(k + 1)
            .copied()
            .unwrap_or(lines.len())
            .min(start + FAILURE_LINES);
        out.push_str(&lines[start..end].join("\n"));
        out.push('\n');
    }
    if starts.len() > FAILURES_SHOWN {
        let _ = writeln!(
            out,
            "… and {} more failure(s) not shown: run that test alone to see it.",
            starts.len() - FAILURES_SHOWN
        );
    }
    if summary.is_empty() && starts.is_empty() {
        // Nothing a runner says: the log's last lines, which say why it did not run.
        let tail = lines.len().saturating_sub(15);
        out.push_str(&lines[tail..].join("\n"));
    } else {
        out.push_str(&summary.join("\n"));
    }
    out
}

impl Tool for RunTests {
    fn name(&self) -> &'static str {
        "run_tests"
    }

    fn description(&self) -> &'static str {
        "Run the project's tests the way the project runs them, and get back the command run, \
         the counts and the first failures. `target`: a test file (tests/test_x.py), one test \
         (tests/test_x.py::TestX::test_y, or tests.test_x.TestX.test_y), or empty for every test. \
         For anything else, use bash."
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "target": {"type": "string", "description": "A test file, one test, or empty for every test."}
            }
        })
    }

    fn class(&self) -> ToolClass {
        ToolClass::Read
    }

    fn example(&self) -> Value {
        json!({"target": "tests/test_parser.py"})
    }

    fn run(&self, args: Value, cx: &mut Context) -> Outcome {
        let target = args["target"].as_str().unwrap_or_default().to_owned();
        let world = cx.world().to_path_buf();
        let shell = crate::shell::Bash;
        let installed = |cx: &mut Context| {
            !shell
                .run(
                    json!({"command": "python3 -c 'import pytest'", "timeout_ms": 30_000}),
                    cx,
                )
                .is_error
        };
        let mut asked = false;
        let found = runner(&world, || {
            asked = true;
            true
        });
        let found = match found {
            Some(Runner::Pytest) if asked && !installed(cx) => Some(Runner::Unittest),
            other => other,
        };
        let Some(found) = found else {
            return Outcome::error(
                "this project's files do not say how its tests run (no pyproject.toml, setup.py \
                 or setup.cfg): run them with bash.",
            );
        };
        let cmd = command(found, &target);
        let ran = shell.run(
            json!({"command": format!("{cmd} 2>&1"), "timeout_ms": DEADLINE_MS}),
            cx,
        );
        let mut o = ran.clone();
        o.content = format!("$ {cmd}\n{}", compact(&ran.content));
        o
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::{Runner, command, compact, runner, target_for};

    #[test]
    fn the_runner_is_read_from_the_projects_files() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(runner(d.path(), || true), None, "not a Python project");
        std::fs::write(d.path().join("setup.py"), "").unwrap();
        assert_eq!(runner(d.path(), || true), Some(Runner::Unittest));
        std::fs::write(
            d.path().join("pyproject.toml"),
            "[tool.pytest.ini_options]\n",
        )
        .unwrap();
        assert_eq!(runner(d.path(), || true), Some(Runner::Pytest));
        assert_eq!(
            runner(d.path(), || false),
            Some(Runner::Unittest),
            "pytest not installed"
        );
    }

    #[test]
    fn a_target_is_named_the_way_the_runner_takes_it() {
        assert_eq!(
            target_for(Runner::Unittest, "tests/dialects/test_duckdb.py"),
            "tests.dialects.test_duckdb"
        );
        assert_eq!(
            target_for(Runner::Unittest, "tests/test_x.py::TestX::test_y"),
            "tests.test_x.TestX.test_y"
        );
        assert_eq!(
            target_for(Runner::Unittest, "tests.test_x.TestX"),
            "tests.test_x.TestX"
        );
        assert_eq!(
            command(Runner::Unittest, ""),
            "PYTHONPATH=. python3 -m unittest"
        );
        assert_eq!(
            command(Runner::Pytest, "tests/test_x.py"),
            "python3 -m pytest -q --no-header -p no:cacheprovider 'tests/test_x.py'"
        );
    }

    #[test]
    fn a_log_is_cut_to_its_counts_and_first_failures() {
        let mut log = String::from("..F.E\n");
        for name in ["a", "b", "c"] {
            let _ = write!(
                log,
                "======\nFAIL: test_{name} (t.T.test_{name})\n------\nTraceback\nAssertionError: {name}\n"
            );
        }
        log.push_str("------\nRan 5 tests in 0.1s\n\nFAILED (failures=3)\n");
        let out = compact(&log);
        assert!(
            out.contains("FAIL: test_a")
                && out.contains("FAIL: test_b")
                && !out.contains("FAIL: test_c"),
            "{out}"
        );
        assert!(
            out.contains("1 more failure(s) not shown")
                && out.contains("Ran 5 tests")
                && out.contains("FAILED (failures=3)"),
            "{out}"
        );
        let ok = compact("....\n------\nRan 4 tests in 0.0s\n\nOK\n");
        assert_eq!(ok, "Ran 4 tests in 0.0s\nOK");
        let broke = compact(
            "Traceback (most recent call last):\n  File x\nModuleNotFoundError: No module named 'y'\n",
        );
        assert!(broke.contains("No module named"), "{broke}");
    }
}

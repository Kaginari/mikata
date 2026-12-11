//! `run_tests`, the `tests` toolbox's one tool: the project's tests run the way the project runs
//! them, the counts and the first failures given back.
//!
//! It knows how a project runs its tests, never which tests exist: tests added with a new feature
//! are found by the same command. How is the project's **recipe**, kept in `.mikata/tests.json`
//! where the human can read and change it: written there the first time from the project's own
//! files (`go.mod`, the runner in `package.json`, pytest's or unittest's Python files), or, when
//! the files do not say, learned from the first command the body runs through `bash` that runs the
//! tests ([`learn`]). A recipe the human wrote is never overwritten. The command goes through
//! `bash`, so it is classified, guarded and sandboxed as any command of the body.

use std::fmt::Write as _;
use std::path::Path;

use serde_json::{Value, json};

use mikata_races::ToolClass;

use crate::tool::{Context, Outcome, Tool};

/// The tool.
pub struct RunTests;

/// Where a project's test recipe is kept, from the world's root.
pub const RECIPE: &str = ".mikata/tests.json";

/// A project's test recipe: the command for every test, the command for one target
/// (`{target}` stands for it), and how the recipe came to be.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Recipe {
    /// Every test.
    pub all: String,
    /// One target; `{target}` is replaced by it. None: the target is added after `all`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub one: Option<String>,
    /// How it was made: discovered from which files, learned from which command, or the human's.
    #[serde(default)]
    pub how: String,
}

impl Recipe {
    /// The command for `target`, every test when it is empty.
    #[must_use]
    pub fn command(&self, target: &str) -> String {
        let target = target.trim();
        if target.is_empty() {
            return self.all.clone();
        }
        let quoted = format!("'{}'", target.replace('\'', r"'\''"));
        match &self.one {
            Some(one) => one.replace("{target}", &quoted),
            None => format!("{} {quoted}", self.all),
        }
    }
}

/// The recipe kept for the world at `world`, if there is one and it reads.
#[must_use]
pub fn recipe(world: &Path) -> Option<Recipe> {
    let text = std::fs::read_to_string(world.join(RECIPE)).ok()?;
    serde_json::from_str(&text)
        .ok()
        .filter(|r: &Recipe| !r.all.trim().is_empty())
}

/// Keeps `recipe` for the world, unless one is kept already: a recipe is the human's to change.
fn keep(world: &Path, recipe: &Recipe) -> bool {
    let path = world.join(RECIPE);
    if path.exists() {
        return false;
    }
    let Ok(text) = serde_json::to_string_pretty(recipe) else {
        return false;
    };
    path.parent()
        .is_some_and(|d| std::fs::create_dir_all(d).is_ok())
        && std::fs::write(&path, format!("{text}\n")).is_ok()
}

/// The recipe the project's own files give, discovered as [`runner`] reads them.
#[must_use]
pub fn discovered(world: &Path, found: Runner) -> Recipe {
    let all = node_all(world, found);
    let how = match found {
        Runner::GoTest => "discovered from go.mod",
        Runner::Mocha | Runner::Jest | Runner::Vitest => "discovered from package.json",
        Runner::Pytest => "discovered from the Python project's pytest configuration",
        Runner::Unittest => "discovered from the Python project's files (unittest)",
    };
    Recipe {
        all: command_in(found, "", all.as_deref()),
        one: Some(command_in(found, "{target}", None).replace("'{target}'", "{target}")),
        how: how.to_owned(),
    }
}

/// The words a command must hold to be a test runner's, and those its output must hold to say
/// tests ran.
const RUNNERS: [&str; 12] = [
    "pytest",
    "unittest",
    "mocha",
    "jest",
    "vitest",
    "go test",
    "cargo test",
    "npm test",
    "npm run test",
    "yarn test",
    "pnpm test",
    "make test",
];
const RAN: [&str; 6] = [
    "Ran ",
    " passed",
    " passing",
    "ok  \t",
    "test result:",
    "Tests:",
];

/// A recipe learned from a `bash` command of the body that ran the project's tests, kept when the
/// project has none: the command as it was run, but its `cd` to the root and any pipe after it.
/// What it returns is what was kept.
#[must_use]
pub fn learn(world: &Path, command: &str, output: &str, failed_to_run: bool) -> Option<Recipe> {
    if failed_to_run || world.join(RECIPE).exists() {
        return None;
    }
    let mut cmd = command.trim();
    if let Some((first, rest)) = cmd.split_once("&&")
        && first.trim_start().starts_with("cd ")
    {
        cmd = rest.trim();
    }
    let cmd = cmd.split(" | ").next().unwrap_or(cmd).trim();
    let cmd = cmd.trim_end_matches("2>&1").trim();
    let is_runner = RUNNERS.iter().any(|r| cmd.contains(r));
    let ran = RAN.iter().any(|r| output.contains(r));
    let broke = ["No module named", "Cannot find module", "command not found"]
        .iter()
        .any(|b| output.contains(b));
    if !is_runner || !ran || broke || cmd.is_empty() {
        return None;
    }
    let recipe = Recipe {
        all: cmd.to_owned(),
        one: None,
        how: format!("learned from a command that ran the tests: {cmd}"),
    };
    keep(world, &recipe).then_some(recipe)
}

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
    /// JavaScript with mocha in its `package.json` (its `.mocharc` is read by mocha itself).
    Mocha,
    /// JavaScript with jest.
    Jest,
    /// JavaScript with vitest.
    Vitest,
    /// Go: `go test`.
    GoTest,
}

/// The runner a JavaScript project's `package.json` names among its dependencies, if any.
fn node_runner(world: &Path) -> Option<Runner> {
    let text = std::fs::read_to_string(world.join("package.json")).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let has = |name: &str| {
        ["devDependencies", "dependencies"]
            .iter()
            .any(|k| v[*k].get(name).is_some())
    };
    if has("mocha") {
        Some(Runner::Mocha)
    } else if has("vitest") {
        Some(Runner::Vitest)
    } else if has("jest") {
        Some(Runner::Jest)
    } else {
        None
    }
}

/// The command a JavaScript project's own scripts run its unit tests with, when one of them is
/// the runner alone (`"test:src": "mocha test/unit-tests"`): what every test means there. A
/// script that chains others (`npm run … && npm run lint`) is not taken: it runs more than tests.
fn node_all(world: &Path, runner: Runner) -> Option<String> {
    let text = std::fs::read_to_string(world.join("package.json")).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let bin = match runner {
        Runner::Mocha => "mocha",
        Runner::Jest => "jest",
        Runner::Vitest => "vitest",
        _ => return None,
    };
    let scripts = v["scripts"].as_object()?;
    ["test:src", "test:unit", "unit", "test"]
        .iter()
        .filter_map(|k| scripts.get(*k).and_then(Value::as_str))
        .find(|s| s.starts_with(bin) && !s.contains("&&") && !s.contains(';'))
        .map(|s| format!("npx {s}"))
}

/// The runner a Python project's files name, or `None` for a project that is not one.
/// `pytest_installed` is asked only of a project configured for pytest.
#[must_use]
pub fn runner(world: &Path, pytest_installed: impl FnOnce() -> bool) -> Option<Runner> {
    let has = |name: &str| world.join(name).is_file();
    if has("go.mod") {
        return Some(Runner::GoTest);
    }
    if let Some(node) = node_runner(world) {
        return Some(node);
    }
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
        Runner::Mocha | Runner::Jest | Runner::Vitest | Runner::GoTest => target.to_owned(),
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
    command_in(runner, target, None)
}

/// [`command`], with what the project's own scripts call every test (`all`), if they say.
#[must_use]
pub fn command_in(runner: Runner, target: &str, all: Option<&str>) -> String {
    let target = target.trim();
    let quoted = |t: &str| format!("'{}'", t.replace('\'', r"'\''"));
    match runner {
        Runner::Mocha | Runner::Jest | Runner::Vitest if target.is_empty() => all.map_or_else(
            || match runner {
                Runner::Mocha => "npx mocha".to_owned(),
                Runner::Jest => "npx jest".to_owned(),
                _ => "npx vitest run".to_owned(),
            },
            str::to_owned,
        ),
        Runner::Mocha => format!("npx mocha {}", quoted(target)),
        Runner::Jest => format!("npx jest {}", quoted(target)),
        Runner::Vitest => format!("npx vitest run {}", quoted(target)),
        // A Go target is a package (./parser) or a package and a test name (./parser TestX).
        Runner::GoTest if target.is_empty() => "go test ./...".to_owned(),
        Runner::GoTest => match target.split_once(char::is_whitespace) {
            Some((pkg, name)) => format!("go test {} -run {}", quoted(pkg), quoted(name.trim())),
            None => format!("go test {}", quoted(target)),
        },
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

/// Whether a line opens one of mocha's numbered failures: `  1) suite`.
fn is_mocha_failure(line: &str) -> bool {
    let l = line.trim_start();
    let digits = l.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && line.starts_with("  ") && l[digits..].starts_with(") ")
}

/// Whether a line is a count mocha prints: `  12 passing (3s)`.
fn is_count(line: &str, words: &[&str]) -> bool {
    let l = line.trim();
    let mut it = l.split_whitespace();
    matches!((it.next(), it.next()), (Some(n), Some(w)) if n.chars().all(|c| c.is_ascii_digit()) && words.contains(&w))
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
                || l.starts_with("--- FAIL: ")
                || is_mocha_failure(l)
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
                || is_count(l, &["passing", "failing", "pending"])
                || l.starts_with("ok  \t")
                || l.starts_with("FAIL\t")
                || l.starts_with("Tests:")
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
        "Run the project's tests the way the project runs them (pytest or unittest, mocha, jest, \
         vitest, go test), and get back the command run, the counts and the first failures. \
         `target`: a test file (tests/test_x.py, test/unit-tests/x.test.js), one test \
         (tests/test_x.py::TestX::test_y), a Go package and test (./parser TestX), or empty for \
         every test. For anything else, use bash."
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
        let kept =
            recipe(&world).or_else(|| {
                let mut asked = false;
                let found = runner(&world, || {
                    asked = true;
                    true
                })?;
                let found =
                    if found == Runner::Pytest && asked {
                        let installed = !shell
                    .run(json!({"command": "python3 -c 'import pytest'", "timeout_ms": 30_000}), cx)
                    .is_error;
                        if installed {
                            Runner::Pytest
                        } else {
                            Runner::Unittest
                        }
                    } else {
                        found
                    };
                let r = discovered(&world, found);
                keep(&world, &r);
                Some(r)
            });
        let Some(kept) = kept else {
            return Outcome::error(
                "this project's files do not say how its tests run, and no recipe is kept \
                 (.mikata/tests.json): run them with bash. The first command that runs them is \
                 kept as this project's recipe.",
            );
        };
        let cmd = kept.command(&target);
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
    fn javascript_and_go_projects_are_read_from_their_files() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(
            d.path().join("package.json"),
            r#"{"scripts": {"test": "npm run test:src && npm run lint", "test:src": "mocha test/unit-tests"}, "devDependencies": {"mocha": "1"}}"#,
        )
        .unwrap();
        assert_eq!(runner(d.path(), || true), Some(Runner::Mocha));
        // Every test is the project's own unit-test script, never the one that also lints.
        assert_eq!(
            super::node_all(d.path(), Runner::Mocha).as_deref(),
            Some("npx mocha test/unit-tests")
        );
        assert_eq!(
            super::command_in(Runner::Mocha, "test/unit-tests/x.test.js", None),
            "npx mocha 'test/unit-tests/x.test.js'"
        );
        let g = tempfile::tempdir().unwrap();
        std::fs::write(g.path().join("go.mod"), "module x\n").unwrap();
        assert_eq!(runner(g.path(), || true), Some(Runner::GoTest));
        assert_eq!(
            command(Runner::GoTest, "./parser TestTable"),
            "go test './parser' -run 'TestTable'"
        );
        assert_eq!(command(Runner::GoTest, ""), "go test ./...");
    }

    #[test]
    fn mocha_and_go_logs_are_cut_too() {
        let mocha = "  ....\n\n  3 passing (2s)\n  1 failing\n\n  1) rightLogShift\n       shifts:\n     AssertionError: 4 == 5\n";
        let out = compact(mocha);
        assert!(
            out.contains("1) rightLogShift")
                && out.contains("3 passing")
                && out.contains("1 failing"),
            "{out}"
        );
        let go = "--- FAIL: TestTable (0.00s)\n    table_test.go:12: got 1\nFAIL\nFAIL\tgithub.com/x/y\t0.01s\n";
        let out = compact(go);
        assert!(
            out.contains("--- FAIL: TestTable") && out.contains("FAIL\tgithub.com/x/y"),
            "{out}"
        );
    }

    #[test]
    fn a_discovered_recipe_is_kept_once_and_a_kept_one_wins() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("setup.py"), "").unwrap();
        let found = super::runner(d.path(), || true).unwrap();
        let r = super::discovered(d.path(), found);
        assert_eq!(r.command(""), "PYTHONPATH=. python3 -m unittest");
        assert_eq!(
            r.command("tests/test_x.py"),
            "PYTHONPATH=. python3 -m unittest 'tests/test_x.py'"
        );
        assert!(super::keep(d.path(), &r));
        assert_eq!(super::recipe(d.path()), Some(r.clone()));
        // The human's change stands: a recipe is never written over.
        let mine = super::Recipe {
            all: "make check".into(),
            one: None,
            how: "mine".into(),
        };
        std::fs::write(
            d.path().join(super::RECIPE),
            serde_json::to_string(&mine).unwrap(),
        )
        .unwrap();
        assert!(!super::keep(d.path(), &r));
        assert_eq!(super::recipe(d.path()), Some(mine.clone()));
        assert_eq!(mine.command("unit"), "make check 'unit'");
    }

    #[test]
    fn a_recipe_is_learned_only_from_a_command_that_ran_the_tests() {
        let d = tempfile::tempdir().unwrap();
        let w = d.path();
        assert_eq!(
            super::learn(w, "ls tests", "a\nb", false),
            None,
            "not a runner"
        );
        assert_eq!(
            super::learn(w, "npm test", "Error: Cannot find module 'x'", false),
            None,
            "did not run"
        );
        assert_eq!(
            super::learn(w, "npm test", "3 passing", true),
            None,
            "failed to run"
        );
        let r = super::learn(
            w,
            "cd /w && npm run test:unit 2>&1 | tail -20",
            "  3 passing (1s)",
            false,
        )
        .unwrap();
        assert_eq!(r.all, "npm run test:unit");
        assert!(r.how.starts_with("learned from"));
        assert_eq!(super::recipe(w), Some(r));
        assert_eq!(
            super::learn(w, "go test ./...", "ok  \tx", false),
            None,
            "one is kept already"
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

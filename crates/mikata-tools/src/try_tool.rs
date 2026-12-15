//! `try_it`, the `try` toolbox's one tool: a piece of code run against the project the way the
//! project's own tests reach it, and, when an import fails, what the module does give.
//!
//! A body checks an idea by running a few lines against the code: a scratch script, `python3 -c`,
//! `node -e`. Run from `.mikata/tmp/` a Python script does not find the project (`No module named
//! ...`); a JavaScript one imports names the module does not export, or a built entry (`lib/`)
//! that is not built here. `try_it` hands the code to the interpreter on its standard input at the
//! world's root, where the project is on the path and relative imports resolve from the root, and
//! reads the import the project's tests use ([`tests_import`]) so the prompt can say it. The code
//! goes through `bash` as a here-document, so it is classified, guarded and sandboxed as the same
//! command typed by the body, and the harness reads it as the body's check.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};

use serde_json::{Value, json};

use mikata_races::ToolClass;

use crate::tool::{Context, Outcome, Tool};

/// The tool.
pub struct TryIt;

const DEADLINE_MS: u64 = 120_000;
/// Test files read for the project's import, at most.
const FILES_READ: usize = 400;

/// The language a piece of code is run in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// `python3`, the world's root on the path.
    Python,
    /// `node`, an ES module unless the code only `require`s.
    JavaScript,
}

/// The language of `code`: the one asked for, else the one the code reads as, else the project's.
#[must_use]
pub fn lang(world: &Path, code: &str, asked: &str) -> Option<Lang> {
    match asked.trim().to_ascii_lowercase().as_str() {
        "python" | "python3" | "py" => return Some(Lang::Python),
        "javascript" | "js" | "node" | "mjs" => return Some(Lang::JavaScript),
        _ => {}
    }
    let js = [
        "console.log",
        "require(",
        "=>",
        "const ",
        "let ",
        "await import(",
        "from '",
        "from \"",
    ]
    .iter()
    .filter(|m| code.contains(*m))
    .count();
    let py = [
        "print(", "def ", "import ", "None", "True", "False", "elif ", "lambda ",
    ]
    .iter()
    .filter(|m| code.contains(*m))
    .count();
    if js > py {
        return Some(Lang::JavaScript);
    }
    if py > js {
        return Some(Lang::Python);
    }
    if world.join("package.json").is_file() {
        Some(Lang::JavaScript)
    } else if ["pyproject.toml", "setup.py", "setup.cfg"]
        .iter()
        .any(|f| world.join(f).is_file())
    {
        Some(Lang::Python)
    } else {
        None
    }
}

/// The command that runs `code` in `lang` at the world's root, the code as a here-document.
#[must_use]
pub fn command(world: &Path, lang: Lang, code: &str) -> String {
    let mut end = String::from("MIKATA_TRY");
    while code.lines().any(|l| l.trim() == end) {
        end.push('_');
    }
    let run = match lang {
        Lang::Python if world.join("src").is_dir() => {
            "PYTHONPATH=src${PYTHONPATH:+:$PYTHONPATH} python3 -".to_owned()
        }
        Lang::Python => "python3 -".to_owned(),
        Lang::JavaScript => {
            let commonjs = code.contains("require(")
                && !code.lines().any(|l| l.trim_start().starts_with("import "))
                && !code.contains("await import(");
            format!(
                "node --input-type={} -",
                if commonjs { "commonjs" } else { "module" }
            )
        }
    };
    format!("{run} 2>&1 <<'{end}'\n{}\n{end}", code.trim_end())
}

/// The import line the project's tests use most for the project's own code, written from the
/// world's root (`import math from './src/defaultInstance.js'`, `from sqlglot import exp`), when
/// at least two test files use it.
#[must_use]
pub fn tests_import(world: &Path, lang: Lang) -> Option<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let packages = python_packages(world);
    let mut read = 0;
    for dir in ["test", "tests", "__tests__", "spec"] {
        let walk = ignore::WalkBuilder::new(world.join(dir))
            .max_depth(Some(6))
            .build();
        for entry in walk.flatten() {
            if read >= FILES_READ {
                break;
            }
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            let fits = match lang {
                Lang::Python => ext == "py",
                Lang::JavaScript => matches!(ext, "js" | "mjs" | "cjs" | "ts"),
            };
            if !fits || !path.is_file() {
                continue;
            }
            read += 1;
            let Ok(text) = std::fs::read_to_string(path) else {
                continue;
            };
            let mut seen = Vec::new();
            for line in text.lines() {
                let found = match lang {
                    Lang::Python => python_import(line, &packages),
                    Lang::JavaScript => js_import(world, path, line),
                };
                if let Some(found) = found
                    && !seen.contains(&found)
                {
                    seen.push(found);
                }
            }
            for found in seen {
                *counts.entry(found).or_default() += 1;
            }
        }
    }
    counts
        .into_iter()
        .filter(|(_, n)| *n >= 2)
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
        .map(|(line, _)| line)
}

/// The project's own Python packages: directories with an `__init__.py` at the root or in `src/`.
fn python_packages(world: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for base in [world.to_path_buf(), world.join("src")] {
        let Ok(dir) = std::fs::read_dir(&base) else {
            continue;
        };
        for entry in dir.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.path().join("__init__.py").is_file() && !name.starts_with("test") {
                found.push(name);
            }
        }
    }
    found
}

fn python_import(line: &str, packages: &[String]) -> Option<String> {
    let line = line.trim_end();
    let module = line
        .strip_prefix("from ")
        .and_then(|r| r.split_once(" import "))
        .map(|(m, _)| m)
        .or_else(|| line.strip_prefix("import "))?;
    let top = module.split(['.', ' ', ',']).next()?;
    packages.iter().any(|p| p == top).then(|| line.to_owned())
}

/// A JavaScript import of a file of the project, its path rewritten from the world's root.
fn js_import(world: &Path, file: &Path, line: &str) -> Option<String> {
    let line = line.trim_end().trim_end_matches(';');
    if !line.starts_with("import ") {
        return None;
    }
    let (head, rest) = line.rsplit_once(" from ")?;
    let quote = rest.chars().next().filter(|c| *c == '\'' || *c == '"')?;
    let spec = rest.trim_matches(quote);
    if !spec.starts_with('.') {
        return None;
    }
    let mut at = file.parent()?.to_path_buf();
    for part in Path::new(spec).components() {
        match part {
            Component::ParentDir => {
                at.pop();
            }
            Component::Normal(p) => at.push(p),
            _ => {}
        }
    }
    let rel = at.strip_prefix(world).ok()?;
    let top = rel.components().next()?.as_os_str().to_str()?;
    if matches!(top, "test" | "tests" | "__tests__" | "spec") {
        return None;
    }
    Some(format!("{head} from './{}'", rel.to_string_lossy()))
}

/// What a failed run asks about: a module that does not export names the code imported from it.
#[derive(Debug, PartialEq, Eq)]
pub struct Missing {
    /// The module as the code named it.
    pub module: String,
    /// The names the code imported from it, the one node reported first.
    pub names: Vec<String>,
}

/// The names `code` imports from a module the output says does not export one of them.
#[must_use]
pub fn missing(code: &str, output: &str) -> Option<Missing> {
    let at = output.find("The requested module '")? + "The requested module '".len();
    let module = output[at..].split('\'').next()?.to_owned();
    let first = output
        .split("does not provide an export named '")
        .nth(1)?
        .split('\'')
        .next()?
        .to_owned();
    let mut names = vec![first];
    let flat = code.replace('\n', " ");
    for part in flat.split("import ").skip(1) {
        let Some((head, rest)) = part.split_once(" from ") else {
            continue;
        };
        if !rest
            .trim_start()
            .trim_start_matches(['\'', '"'])
            .starts_with(module.as_str())
        {
            continue;
        }
        let Some(inner) = head.split_once('{').and_then(|(_, r)| r.split_once('}')) else {
            continue;
        };
        for name in inner.0.split(',') {
            let name = name.split(" as ").next().unwrap_or("").trim().to_owned();
            if !name.is_empty() && !names.contains(&name) {
                names.push(name);
            }
        }
    }
    Some(Missing { module, names })
}

/// The command that prints what `module` exports, as JSON: its named exports and, when its
/// default export is an object or a function, that export's keys.
#[must_use]
pub fn exports_command(module: &str) -> String {
    let spec = module.replace('\\', "\\\\").replace('\'', "\\'");
    format!(
        "node --input-type=module 2>&1 <<'MIKATA_TRY'\nconst m = await import('{spec}');\n\
         const d = m.default;\n\
         console.log(JSON.stringify({{named: Object.keys(m).filter(k => k !== 'default'), \
         default: d !== null && (typeof d === 'object' || typeof d === 'function') ? \
         Object.keys(d) : (d === undefined ? null : [])}}));\nMIKATA_TRY"
    )
}

/// What to tell the body about `missing`, from the module's exports as [`exports_command`] printed
/// them.
#[must_use]
pub fn exports_said(missing: &Missing, printed: &str) -> Option<String> {
    let line = printed.lines().find(|l| l.starts_with('{'))?;
    let v: Value = serde_json::from_str(line).ok()?;
    let named: Vec<&str> = v["named"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let default: Option<Vec<&str>> = v["default"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect());
    let mut s = format!("'{}' exports", missing.module);
    if named.is_empty() {
        s.push_str(" no names");
    } else {
        let shown: Vec<&str> = named.iter().take(40).copied().collect();
        let _ = write!(s, " {} name(s): {}", named.len(), shown.join(", "));
        if named.len() > 40 {
            s.push_str(", …");
        }
    }
    if let Some(keys) = &default {
        let _ = write!(s, "; and a default export with {} key(s)", keys.len());
    }
    s.push('.');
    for name in &missing.names {
        if named.contains(&name.as_str()) {
            let _ = write!(s, " `{name}`: a named export.");
        } else if default.as_ref().is_some_and(|k| k.contains(&name.as_str())) {
            let _ = write!(s, " `{name}`: on the default export, not a named one.");
        } else {
            let _ = write!(s, " `{name}`: not exported.");
        }
    }
    Some(s)
}

/// Whether `output` failed at the import, before the code ran.
fn import_failed(output: &str) -> bool {
    [
        "ModuleNotFoundError",
        "No module named",
        "ImportError",
        "Cannot find module",
        "ERR_MODULE_NOT_FOUND",
        "does not provide an export named",
    ]
    .iter()
    .any(|m| output.contains(m))
}

impl Tool for TryIt {
    fn name(&self) -> &'static str {
        "try_it"
    }

    fn description(&self) -> &'static str {
        "Run a piece of code against the project and see what it prints: Python or JavaScript, \
         run at the project's root, so the project imports the way its tests import it (Python \
         finds the project's packages; JavaScript imports resolve from the root: './src/x.js'). \
         When an import fails, it says what the module does export. Write the code whole; it \
         gets nothing from earlier calls."
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "code": {"type": "string", "description": "The code to run."},
                "lang": {"type": "string", "enum": ["python", "javascript"], "description": "Its language, when the project has more than one."}
            },
            "required": ["code"]
        })
    }

    fn class(&self) -> ToolClass {
        ToolClass::Write
    }

    fn example(&self) -> Value {
        json!({"code": "from sqlglot import parse_one\nprint(repr(parse_one('SELECT 1')))"})
    }

    fn run(&self, args: Value, cx: &mut Context) -> Outcome {
        let code = args["code"].as_str().unwrap_or_default().to_owned();
        if code.trim().is_empty() {
            return Outcome::error("no code: give `code`, the lines to run.");
        }
        let world: PathBuf = cx.world().to_path_buf();
        let Some(lang) = lang(&world, &code, args["lang"].as_str().unwrap_or_default()) else {
            return Outcome::error(
                "the language is not clear from the code or the project: give `lang`, python or \
                 javascript; for anything else, use bash.",
            );
        };
        let shell = crate::shell::Bash;
        let cmd = command(&world, lang, &code);
        let mut o = shell.run(json!({"command": cmd, "timeout_ms": DEADLINE_MS}), cx);
        if !import_failed(&o.content) {
            return o;
        }
        let mut help = String::new();
        if lang == Lang::JavaScript
            && let Some(m) = missing(&code, &o.content)
        {
            let printed = shell.run(
                json!({"command": exports_command(&m.module), "timeout_ms": 30_000}),
                cx,
            );
            if let Some(said) = exports_said(&m, &printed.content) {
                help.push_str(&said);
            }
        }
        if let Some(line) = tests_import(&world, lang) {
            if !help.is_empty() {
                help.push(' ');
            }
            let _ = write!(help, "This project's tests import it as: {line}");
        }
        if !help.is_empty() {
            let _ = write!(o.content, "\n\n[try_it] {help}");
        }
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        for (path, text) in files {
            let p = dir.path().join(path);
            std::fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
            std::fs::write(p, text).expect("write");
        }
        dir
    }

    #[test]
    fn the_language_is_the_one_asked_else_the_codes_else_the_projects() {
        let w = world(&[("package.json", "{}")]);
        assert_eq!(lang(w.path(), "x = 1", "python"), Some(Lang::Python));
        assert_eq!(lang(w.path(), "print(f(1))", ""), Some(Lang::Python));
        assert_eq!(
            lang(w.path(), "console.log(f(1))", ""),
            Some(Lang::JavaScript)
        );
        assert_eq!(lang(w.path(), "x", ""), Some(Lang::JavaScript));
        let empty = world(&[]);
        assert_eq!(lang(empty.path(), "x", ""), None);
    }

    #[test]
    fn the_code_runs_on_the_interpreters_input_at_the_root() {
        let w = world(&[]);
        assert_eq!(
            command(w.path(), Lang::Python, "print(1)\n"),
            "python3 - 2>&1 <<'MIKATA_TRY'\nprint(1)\nMIKATA_TRY"
        );
        assert_eq!(
            command(
                w.path(),
                Lang::JavaScript,
                "import m from './a.js'\nconsole.log(m)"
            ),
            "node --input-type=module - 2>&1 <<'MIKATA_TRY'\nimport m from './a.js'\nconsole.log(m)\nMIKATA_TRY"
        );
        assert!(
            command(w.path(), Lang::JavaScript, "const m = require('./a')")
                .starts_with("node --input-type=commonjs -")
        );
        // A line that would end the here-document early makes the end word longer.
        assert!(
            command(w.path(), Lang::Python, "s = '''\nMIKATA_TRY\n'''").ends_with("\nMIKATA_TRY_")
        );
        let src = world(&[("src/pkg/__init__.py", "")]);
        assert!(command(src.path(), Lang::Python, "1").starts_with("PYTHONPATH=src"));
    }

    #[test]
    fn the_projects_import_is_read_from_its_tests() {
        let js = world(&[
            ("src/defaultInstance.js", ""),
            (
                "test/unit-tests/a/x.test.js",
                "import assert from 'assert'\nimport math from '../../../src/defaultInstance.js'\n",
            ),
            (
                "test/unit-tests/b/y.test.js",
                "import math from '../../../src/defaultInstance.js'\nimport { h } from '../helpers.js'\n",
            ),
            (
                "test/unit-tests/c.test.js",
                "import { f } from '../../src/utils/f.js'\n",
            ),
        ]);
        assert_eq!(
            tests_import(js.path(), Lang::JavaScript).as_deref(),
            Some("import math from './src/defaultInstance.js'")
        );
        let py = world(&[
            ("sqlglot/__init__.py", ""),
            (
                "tests/test_a.py",
                "import unittest\nfrom sqlglot import exp, parse_one\n",
            ),
            (
                "tests/test_b.py",
                "from sqlglot import exp, parse_one\nfrom tests.helpers import x\n",
            ),
        ]);
        assert_eq!(
            tests_import(py.path(), Lang::Python).as_deref(),
            Some("from sqlglot import exp, parse_one")
        );
        assert_eq!(tests_import(py.path(), Lang::JavaScript), None);
    }

    #[test]
    fn a_missing_export_names_every_name_imported_from_that_module() {
        let out = "SyntaxError: The requested module './src/defaultInstance.js' does not provide an export named 'all'";
        let code = "import { create, all as everything } from './src/defaultInstance.js'\nimport { x } from './other.js'";
        assert_eq!(
            missing(code, out),
            Some(Missing {
                module: "./src/defaultInstance.js".into(),
                names: vec!["all".into(), "create".into()]
            })
        );
        assert_eq!(missing(code, "ReferenceError: y is not defined"), None);
    }

    #[test]
    fn the_exports_are_said_with_where_each_name_is() {
        let m = Missing {
            module: "./src/defaultInstance.js".into(),
            names: vec!["all".into(), "create".into()],
        };
        let said =
            exports_said(&m, "{\"named\":[],\"default\":[\"abs\",\"create\"]}\n").expect("said");
        assert_eq!(
            said,
            "'./src/defaultInstance.js' exports no names; and a default export with 2 key(s). \
             `all`: not exported. `create`: on the default export, not a named one."
        );
        let said = exports_said(&m, "{\"named\":[\"all\"],\"default\":null}").expect("said");
        assert!(
            said.contains("1 name(s): all") && said.contains("`all`: a named export."),
            "{said}"
        );
        assert_eq!(exports_said(&m, "Error: Cannot find module"), None);
    }
}

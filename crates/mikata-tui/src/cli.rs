//! The `mikata` command line, read before anything else: help and the version never look for
//! a world. No subcommand opens the terminal app; `run` asks once without it.

use std::path::PathBuf;

/// The help, for `-h`, `--help` and `help`.
pub const HELP: &str = "mikata — a Mikata session in your terminal

Usage:
  mikata [options]                 a session in this world, in the terminal app
  mikata chat [options]            the same
  mikata resume <run|last>         a session on a run that stopped, picked up from its journal
  mikata run \"<ask>\" [options]     ask once without the app: the answer on stdout, exit
  mikata run [-]                   ask once, the ask read from stdin
  mikata status [--world <dir>]    the build, the world, the model, the key's origin, the
                                     sandbox, the budget, the configuration's holes and
                                     each creature's meters with their count and 95% interval
  mikata version | help

The world's admin commands are the core's: `mikatad runs`, `mikatad memory status`,
`mikatad onto check`, `mikatad q list`, `mikatad incident list`, `mikatad housekeep`,
`mikatad relief` (see mikatad --help).

Options:
  --world <dir>     the world to work in (default: the current directory)
  --mode <mode>     how the session's bodies work: auto (the default), light-coding,
                    structured-coding or collective-coding; see Modes below
  --resume <run>    the same as `resume <run>`
  --theme <name>    a scheme — slate (the default), neon, ember, lagoon, harbor, dune, spice, or hud
                    (the board's cyan) — and/or dark, light, studio (dark, softer for long
                    hours) or auto: lagoon-light. Unnamed, MIKATA_THEME, else the terminal's
                    background; /theme changes it live
  --web             the web board instead of the terminal app: start it, or reuse the one
                    running, add this world to it, open it in the browser, and leave it
                    serving; without it no board starts
  --context <n>     the context line in tokens, 200k say: past it old output folds, then the
                    session compacts; 8000 up to 90% of the model's window. /context changes
                    it in the app. Unset, stress.context_tokens, else 150k
  --steps <n>       the steps each ask may take (10 to 5000); unset, steps.solo, else 200
  --minutes <n>     each ask's clock (5 to 1440); unset, limits.session_minutes, else 60
  --probe           print what the terminal can draw (the logo's image protocol), and exit
  --json            with run: every event as a JSON line on stdout, then a `result` line
  --gate-tty        with run: put each gated act to you on the terminal (/dev/tty); without it
                    run denies every gated act, since no one is there to approve it
  --no-law          with run: the prompts carry none of the world's own words — its law
                    (.mikata/law.md), the creature cards, the Minds' manifests, the journal's
                    opening — for a bench's law-off arm; the tools, the gates and the sandbox stay.
                    A command-line flag only: no configuration sets it. The run's journal and
                    --json's result line (`law`) say which it was
  --profile <name>  with run: a named composition of units. The build's: `planned` (the full
                    plan), `prose` (the outputs a prose ask states, copied and checked), `tests`
                    (the run_tests tool), `try` (the try_it tool), `small-fix` (the plan off, the
                    default). Or one your global file names in [profiles.<name>]; --units goes
                    over it
  --units <list>    with run: the composition, as changes over the configured one,
                    split by commas: -<unit> switches a native unit off, +<unit> on, and
                    +plugin:<id> loads a plugin your global file names, as
                    \"-memory,-what_changed,+plugin:no-force-push\". A command-line flag only:
                    no configuration sets it
  -h, --help        this help
  -V, --version     the version

Modes: how a session's bodies work together. `mikata status` says which one a session here
opens in, and why; the app says it on its first lines.
  light-coding        the Summoner works alone: it reads, plans, writes and checks, under its
                      own end gate. The default in a world with no Elf, and the mode the
                      measurements favour.
  structured-coding   the Summoner may hand a lane's work to its Elf, which plans it; the Orcs
                      judge and the Slimes write, each under its own gate. It still does a known
                      fix itself. Needs an adopted Elf that reports to the Summoner
                      (`mikatad roster list`).
  collective-coding   the Summoner writes the board, splits the work by zone and summons its
                      members, which are equals; it writes no code itself. Needs an adopted
                      creature that reports to the Summoner. Experimental.
  auto                the world decides: collective-coding when `collective.on` is set in your
                      global file and the Summoner has members, structured-coding when an Elf
                      reports to it, else light-coding.
In structured-coding and collective-coding the bodies share the work board,
.mikata/tmp/board.md: what each one found is posted there, and every brief carries it.

`run` goes through the same session as the app, its end gate included. Progress goes to stderr,
the answer to stdout; any ending but an answer is said on stderr's last line as
`mikata: <ending>`. Exit codes: 0 answered and the gate passed; 1 failed, escalated or
interrupted (a failed end gate included); 2 the session could not start or the command line
did not read; 3 stopped at a checkpoint (`mikata resume <run>` goes on).

A run that stopped — at a checkpoint, an interrupt, or a turn the process died in — is resumed
through the same opening as a fresh session, the end gate included, on the model it rode unless
the configuration names another. Its mode is decided again, as a fresh session's is; when that
is not the mode it stopped in, the app's first lines say so, and --mode goes on in the old one.
`mikatad runs` lists them.

The sidebar shows Mikata's logo where the terminal draws images — Kitty, iTerm2's inline images
(iTerm2, WezTerm, VS Code with terminal.integrated.enableImages), Sixel — and no logo elsewhere.
MIKATA_TUI_IMAGES=auto|kitty|iterm|sixel|blocks|off overrides the choice.

Keys: enter sends (queued while a turn runs) · alt+enter breaks the line · ↑↓ history ·
pgup/pgdn or the wheel scroll · esc stops the turn · ctrl+c stops, then quits ·
ctrl+l the conversation alone, and back · ctrl+o every thought shown whole · ctrl+b the
sidebar · alt+↑↓ pick a card, ctrl+t or a click expands it · at an approval, 1 (y)
yes, 2 (n) no or 3 no with a reason, then enter. A drag over the conversation selects its text
alone and copies it on release (OSC 52, and wl-copy, xclip or xsel where found); esc lets it go.
Shift and a drag is the terminal's own selection, the whole width.
";

/// The version: `mikata 0.0.0`.
pub const VERSION: &str = concat!("mikata ", env!("CARGO_PKG_VERSION"));

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// The help.
    Help,
    /// The version.
    Version,
    /// What the terminal can draw.
    Probe,
    /// The terminal app.
    Chat {
        /// The world, when not the current directory.
        world: Option<PathBuf>,
        /// The stopped run to pick up — its id, or `last`.
        resume: Option<String>,
        /// `dark`, `light` or `auto`.
        theme: Option<String>,
        /// The mode asked for; `None` leaves it to the world.
        mode: Option<mikata_loop::Mode>,
        /// Start the web board with the app (or reuse the one running) and open it.
        web: bool,
    },
    /// One ask without the app.
    Run {
        /// The ask; `None` reads it from stdin.
        ask: Option<String>,
        /// The world, when not the current directory.
        world: Option<PathBuf>,
        /// Every event as a JSON line, then a result line.
        json: bool,
        /// Gated acts are put to the human on `/dev/tty`, not denied.
        gate_tty: bool,
        /// The prompts carry none of the world's law, cards, manifests or opening.
        no_law: bool,
        /// The mode asked for; `None` leaves it to the world.
        mode: Option<mikata_loop::Mode>,
    },
    /// What the session would open with.
    Status {
        /// The world, when not the current directory.
        world: Option<PathBuf>,
        /// The mode asked for; `None` leaves it to the world.
        mode: Option<mikata_loop::Mode>,
    },
}

/// The options, wherever they stand, and the words between them.
#[derive(Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is read on its own, as the command line gave it"
)]
struct Flags {
    world: Option<PathBuf>,
    resume: Option<String>,
    theme: Option<String>,
    mode: Option<mikata_loop::Mode>,
    probe: bool,
    json: bool,
    gate_tty: bool,
    no_law: bool,
    web: bool,
    units: Option<mikata_loop::config::Composition>,
    profile: Option<String>,
    /// What each ask may take, as the variables the session reads: `MIKATA_STEPS`, …
    limits: Vec<(&'static str, String)>,
    words: Vec<String>,
}

/// A count as the human writes one: `600`, `200k`, `1.5m`.
pub(crate) fn count(word: &str) -> Option<u64> {
    let w = word.trim().to_ascii_lowercase();
    let (digits, by) = match w.strip_suffix('k') {
        Some(d) => (d, 1_000.0),
        None => match w.strip_suffix('m') {
            Some(d) => (d, 1_000_000.0),
            None => (w.as_str(), 1.0),
        },
    };
    let n: f64 = digits.parse().ok()?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    (n.is_finite() && n > 0.0).then(|| (n * by).round() as u64)
}

fn flags(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--world" => match it.next() {
                Some(dir) if !dir.starts_with("--") => f.world = Some(PathBuf::from(dir)),
                _ => return Err("--world needs a directory".into()),
            },
            "--resume" => match it.next() {
                Some(run) if !run.starts_with('-') => f.resume = Some(run.clone()),
                _ => return Err("--resume needs a run's id, or last".into()),
            },
            "--theme" => match it.next() {
                Some(t) if crate::theme::names_a_theme(t) => f.theme = Some(t.clone()),
                _ => {
                    return Err(
                        "--theme is a scheme (slate, neon, ember, lagoon, harbor, dune, spice, hud), \
                         dark, light or auto, or a scheme and a variant: lagoon-light"
                            .into(),
                    );
                }
            },
            "--mode" => {
                match it.next().map(String::as_str) {
                    Some("auto") => f.mode = None,
                    Some(word) => match mikata_loop::Mode::parse(word) {
                        Some(mode) => f.mode = Some(mode),
                        None => return Err(
                            "--mode is auto, light-coding, structured-coding or collective-coding"
                                .into(),
                        ),
                    },
                    None => {
                        return Err(
                            "--mode is auto, light-coding, structured-coding or collective-coding"
                                .into(),
                        );
                    }
                }
            }
            // The session runs in this process: a core's path is read and has no use.
            "--core" => {
                if it.next().is_none() {
                    return Err("--core needs a path".into());
                }
            }
            "--units" => match it.next() {
                Some(list) if f.units.is_none() => {
                    f.units = Some(mikata_loop::config::Composition::parse(list)?);
                }
                Some(_) => return Err("--units is given once, every change in one list".into()),
                None => return Err("--units needs a list, as \"-memory,+plugin:<id>\"".into()),
            },
            "--profile" => match it.next() {
                Some(name) if f.profile.is_none() && !name.starts_with('-') => {
                    f.profile = Some(name.clone());
                }
                Some(_) if f.profile.is_some() => return Err("--profile is given once".into()),
                _ => return Err("--profile needs a name, as `small-fix`".into()),
            },
            // What each ask may take: the session holds the bounds and says when one is out.
            flag @ ("--steps" | "--minutes" | "--context") => {
                let var = match flag {
                    "--steps" => "MIKATA_STEPS",
                    "--minutes" => "MIKATA_MINUTES",
                    _ => "MIKATA_CONTEXT",
                };
                match it.next().map(String::as_str).and_then(count) {
                    Some(n) => {
                        f.limits.retain(|(v, _)| *v != var);
                        f.limits.push((var, n.to_string()));
                    }
                    None => {
                        return Err(format!("{flag} needs a number, as 600 or 200k"));
                    }
                }
            }
            "--probe" => f.probe = true,
            "--web" => f.web = true,
            "--json" => f.json = true,
            "--gate-tty" => f.gate_tty = true,
            "--no-law" => f.no_law = true,
            other if other.starts_with("--") => {
                return Err(format!("unknown option `{other}`; see mikata --help"));
            }
            _ => f.words.push(a.clone()),
        }
    }
    Ok(f)
}

/// The composition `run --units` asks for, read from the same arguments as [`parse`]; `None` when
/// none was given. It is kept apart from [`Command::Run`] so the command's shape stays as it was;
/// call it after [`parse`] succeeded, which refuses `--units` anywhere but on `run`.
///
/// # Errors
///
/// What [`parse`] refuses on.
pub fn units(args: &[String]) -> Result<Option<mikata_loop::config::Composition>, String> {
    if args
        .iter()
        .any(|a| matches!(a.as_str(), "-h" | "--help" | "-V" | "--version"))
    {
        return Ok(None);
    }
    Ok(flags(args)?.units)
}

/// What each ask may take, as `--steps`, `--minutes` and `--context` asked it: the variables the
/// session reads (`MIKATA_STEPS`, `MIKATA_MINUTES`, `MIKATA_CONTEXT`) with their values, for the
/// app and for `run` alike.
///
/// # Errors
///
/// What [`parse`] refuses on.
pub fn limits(args: &[String]) -> Result<Vec<(&'static str, String)>, String> {
    if args
        .iter()
        .any(|a| matches!(a.as_str(), "-h" | "--help" | "-V" | "--version"))
    {
        return Ok(Vec::new());
    }
    Ok(flags(args)?.limits)
}

/// The profile `run --profile` asks for, read as [`units`] reads `--units`; `None` when none.
///
/// # Errors
///
/// What [`parse`] refuses on.
pub fn profile(args: &[String]) -> Result<Option<String>, String> {
    if args
        .iter()
        .any(|a| matches!(a.as_str(), "-h" | "--help" | "-V" | "--version"))
    {
        return Ok(None);
    }
    Ok(flags(args)?.profile)
}

/// Read the arguments (without the program's name).
///
/// # Errors
///
/// What did not read, for the human.
pub fn parse(args: &[String]) -> Result<Command, String> {
    // Help and the version win wherever they appear: nothing else is read.
    if args.iter().any(|a| a == "-h" || a == "--help") {
        return Ok(Command::Help);
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        return Ok(Command::Version);
    }
    let Flags {
        world,
        resume,
        theme,
        mode,
        probe,
        json,
        gate_tty,
        no_law,
        web,
        units,
        profile,
        limits: _,
        words,
    } = flags(args)?;
    let first = words.first().map(String::as_str);
    if first != Some("run") {
        if units.is_some() {
            return Err("--units goes with run".into());
        }
        if profile.is_some() {
            return Err("--profile goes with run".into());
        }
        if json {
            return Err("--json goes with run".into());
        }
        if gate_tty {
            return Err("--gate-tty goes with run".into());
        }
        if no_law {
            return Err("--no-law goes with run".into());
        }
    }
    if probe {
        return if words.is_empty() && mode.is_none() {
            Ok(Command::Probe)
        } else {
            Err("--probe takes no command".into())
        };
    }
    if web && !matches!(first, None | Some("chat" | "resume")) {
        return Err("--web stands alone: mikata --web".into());
    }
    let chat = |resume| Command::Chat {
        world: world.clone(),
        resume,
        theme: theme.clone(),
        mode,
        web,
    };
    match first {
        None => Ok(chat(resume)),
        Some("chat") if words.len() == 1 => Ok(chat(resume)),
        Some("chat") => Err("chat takes no words; see mikata --help".into()),
        Some("resume") => match (&words[1..], &resume) {
            ([run], None) => Ok(chat(Some(run.clone()))),
            _ => Err("resume takes one run: its id, or last; see mikatad runs".into()),
        },
        Some("version") if words.len() == 1 => Ok(Command::Version),
        Some("help") if words.len() == 1 => Ok(Command::Help),
        Some("status") if words.len() == 1 && resume.is_none() => Ok(Command::Status {
            world: world.clone(),
            mode,
        }),
        Some("status") => Err("status takes no words; see mikata --help".into()),
        Some("run") if resume.is_some() => {
            Err("--resume opens the app: use mikata resume <run>".into())
        }
        Some("run") => Ok(Command::Run {
            // Arguments win: stdin is read only for `run` with no ask, or `run -`.
            ask: match &words[1..] {
                [] => None,
                [dash] if dash == "-" => None,
                rest => Some(rest.join(" ")),
            },
            world: world.clone(),
            json,
            gate_tty,
            no_law,
            mode,
        }),
        Some(other) => Err(format!(
            "unknown command `{other}`; see mikata --help (the world's admin commands are \
mikatad's)"
        )),
    }
}

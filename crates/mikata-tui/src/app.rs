//! The application in the Elm architecture, as Bubble Tea has it: one [`Model`], the [`Msg`]s
//! that reach it, a pure [`update`] that changes it and returns [`Cmd`]s — work the runtime does
//! off the UI thread, whose results come back as messages — and a [`view`] that draws it.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use mikata_loop::GateAnswer;
use mikata_server::protocol::Event;
use mikata_tools::gate::Pending;
use ratatui::Frame;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use std::sync::Arc;

use crate::activity::Activity;
use crate::approval::{Approval, Decision};
use crate::gate::Card;
use crate::kit::spinner::{FRAME_MS, Spinner};
use crate::kit::textarea::{Outcome, TextArea};
use crate::kit::toast::Toast;
use crate::kit::viewport::{Viewport, ViewportMsg};
use crate::sidebar::{Sidebar, Survey};
use crate::theme::{Scheme, Theme, Variant};
use crate::transcript::{Entry, Tag, Transcript};

/// What reaches the model.
#[derive(Debug, Clone)]
pub enum Msg {
    /// A key, pressed now.
    Key(KeyEvent),
    /// A key, stamped when the terminal read it: the input thread's keys.
    KeyAt(KeyEvent, Instant),
    /// Text pasted whole.
    Paste(String),
    /// The mouse: the wheel scrolls, a click expands or folds a card.
    Mouse(MouseEvent),
    /// The terminal's new size.
    Resize(u16, u16),
    /// The terminal's window gained (`true`) or lost the focus.
    Focus(bool),
    /// Time passed: spinners turn, springs move.
    Tick(Duration),
    /// Something the session did; `below` names the commissioned body it came from.
    Event {
        /// The event.
        event: Event,
        /// The body below the session that did it, if any.
        below: Option<String>,
    },
    /// Something a commissioned body did; `chain` names the bodies it came through, the session's
    /// own commission first.
    Below {
        /// The event.
        event: Event,
        /// The bodies, outermost first.
        chain: Vec<String>,
    },
    /// Recall gave the session's ask this many notes.
    Recalled(usize),

    /// A piece of the session's reasoning, as it streams; empty when its text is hidden.
    Thinking(String),
    /// A piece of a started call's input, as raw JSON.
    ToolInput {
        /// The call.
        id: String,
        /// The piece.
        json: String,
    },
    /// The session's model turn, whole, carried this reasoning in its blocks.
    Reasoned(String),
    /// The classifier read a command's class, off the UI thread.
    Classed {
        /// The call.
        id: String,
        /// Its class.
        class: String,
    },
    /// A `write` call names its path: the UI looks whether it exists, off the session's task.
    Writes {
        /// The call.
        id: String,
        /// Its path, as the model wrote it.
        path: String,
    },
    /// Whether a `write` call's path existed when the UI looked.
    Prior {
        /// The call.
        id: String,
        /// Whether its path existed.
        existed: bool,
    },
    /// The world's survey: its memory's standing, its creatures' races; `seq` is the
    /// [`Cmd::Survey`] it answers, so a reading that comes back late never overwrites a newer one.
    Surveyed {
        /// The survey asked for.
        seq: u64,
        /// What it read.
        survey: Survey,
    },
    /// An act waits for the human.
    Gate(Card),
    /// The session finished a line the human sent; `held` orders wait on the shared queue.
    Done {
        /// The orders held.
        held: u32,
    },
    /// The session's task ended without finishing its line: it panicked or is gone.
    Crashed(String),
    /// The process was told to end (SIGTERM, SIGHUP): leave, the terminal restored.
    Terminate,
    /// A line for the human from off the UI thread: what a command came to.
    Said(String),
    /// What `/wrong` would keep, read off the UI thread; or why there is nothing to keep.
    Previewed(Result<mikata_loop::word::Preview, String>),
    /// What `/keep` kept; or why it could not.
    Kept(Result<mikata_loop::word::Kept, String>),
}

/// Work for the runtime.
#[derive(Debug, Clone)]
pub enum Cmd {
    /// Ask the session a line: it runs now, or after the lines before it.
    Ask(String),
    /// Send a line to the running turn's next tool step.
    Steer(String),
    /// Stop the turn in progress.
    Interrupt,
    /// Answer an act waiting at the gate.
    Answer(Arc<Pending>, GateAnswer),
    /// Look whether a `write` call's path exists, off the UI thread and the session's task.
    Look {
        /// The call.
        id: String,
        /// Its path, as the model wrote it: joined to the world unless absolute.
        path: String,
    },
    /// Read the world's memory standing and roster, off the UI thread; its answer carries `seq`.
    Survey(u64),
    /// Read a `bash` call's class, off the UI thread: the classifier looks at paths on disk.
    Classify {
        /// The call.
        id: String,
        /// Its command.
        command: String,
    },
    /// Waive a landing's Dark Elf challenge on the human's word, with the reason.
    Waive {
        /// The landing.
        landing: String,
        /// Why.
        reason: String,
    },
    /// Read what saying the last answer was wrong would keep, in these words: nothing written.
    Wrong(String),
    /// Keep the correction the human saw and confirmed.
    Keep(mikata_loop::word::Preview),
    /// Take a correction of the human's back, by its id.
    Withdraw(String),
    /// The session's units: listed (`None`), or one switched on or off at its next safe point.
    Units(Option<(String, bool)>),
    /// The context line: said as it stands (`None`), or moved to so many tokens at the next safe
    /// point, for this session.
    Context(Option<u64>),
    /// Put text on the clipboard: the terminal's (OSC 52) and the desktop's, where a tool is.
    Copy(String),
    /// Leave.
    Quit,
}

/// Text the human drags over in the conversation: where the press was and where the pointer is,
/// as screen cells `(column, row)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    /// Where the drag began.
    pub anchor: (u16, u16),
    /// Where it is now.
    pub head: (u16, u16),
}

impl Selection {
    /// Its first and last cells, in reading order.
    #[must_use]
    pub fn span(self) -> ((u16, u16), (u16, u16)) {
        let key = |(c, r): (u16, u16)| (r, c);
        if key(self.anchor) <= key(self.head) {
            (self.anchor, self.head)
        } else {
            (self.head, self.anchor)
        }
    }
}

/// What the header names.
#[derive(Debug, Clone, Default)]
pub struct Header {
    /// The session's own body.
    pub body: String,
    /// The model.
    pub model: String,
    /// The world, `~` for the home directory.
    pub world: String,
    /// The mode the session works in, as the command line says it; empty when unsaid.
    pub mode: String,
}

/// The model.
#[derive(Debug)]
pub struct Model {
    /// The theme worn.
    pub theme: Theme,
    /// What the header names.
    pub header: Header,
    /// The conversation.
    pub transcript: Transcript,
    /// The input.
    pub input: TextArea,
    /// The transcript's scroll.
    pub viewport: Viewport,
    /// The spinner of calls in flight.
    pub spinner: Spinner,
    /// The act on the card.
    pub gate: Option<Approval>,
    /// Acts asking after it, first come first shown.
    pub waiting: VecDeque<Card>,
    /// Lines sent and not yet finished.
    pub outstanding: usize,
    /// The terminal's size.
    pub size: (u16, u16),
    /// Time toward the spinner's next frame.
    spin: Duration,
    /// How far up the transcript goes, as the last frame measured it.
    pub(crate) measured: Cell<usize>,
    /// The sidebar.
    pub sidebar: Sidebar,
    /// Where the last frame drew the transcript, for the mouse.
    pub(crate) hits: RefCell<Hits>,
    /// Where the left button went down in the conversation, until it comes up.
    press: Option<(u16, u16)>,
    /// The text dragged over, drawn until the next press or esc.
    pub selection: Option<Selection>,
    /// The world's surveys asked for and applied.
    surveys: Surveys,
    /// The turn as the status keeps it.
    pub activity: Activity,
    /// The spinner's frames since the session began: the shimmer's crest.
    pub frames: usize,
    /// The toast floating at the top right, while it shows.
    pub toast: Option<Toast>,
    /// The session's id, as the header names it.
    pub session_id: String,
    /// The logo as real pixels, where the terminal draws them.
    pub pictures: crate::pictures::Pictures,
    /// The terminal's window lost the focus.
    pub unfocused: bool,
    /// The window after a probe that timed out, in which its replies may still arrive as keys.
    pub late: crate::probe::Late,
    /// A correction shown and not yet kept or dropped: `/keep` keeps it, `/drop` drops it.
    pub wrong: Option<mikata_loop::word::Preview>,
    /// The id of the last correction kept in this session: what `/withdraw` takes back.
    pub kept: Option<String>,
    /// The session's units, as its run lists them ([`mikata_loop::units::Desk`]): the Units panel.
    pub units: Option<mikata_loop::units::UnitDesk>,
    /// What contains the session's commands, as `mikata status` says it.
    pub sandbox: String,
    /// The end gate's last word on an answer, and whether it passed.
    pub last: Option<(String, bool)>,
    /// How much of the frame is drawn round the conversation.
    pub view: View,
    /// The view ctrl+l left for the conversation alone, to go back to.
    pub before_chat: Option<View>,
    /// Every thought shown whole and plain (ctrl+o).
    pub thinking: bool,
    /// The command chosen in the list a `/` opens ([`crate::commands`]).
    pub command: usize,
}

/// How much of the frame is drawn round the conversation, switched while the session runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    /// The conversation with its bars and one slim column beside it: Done when, Checks,
    /// Budgets, Guardrails.
    #[default]
    Light,
    /// Every panel, a column each side of the conversation: the cockpit.
    Advanced,
    /// The conversation alone, a readable width, under a one-row header and over a one-row
    /// footer.
    Focus,
}

impl View {
    /// Every view, in the order F2 steps through them.
    pub const ALL: [Self; 3] = [Self::Light, Self::Advanced, Self::Focus];

    /// Its name, as `/view` takes it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Advanced => "advanced",
            Self::Focus => "focus",
        }
    }

    /// The view a word names: its own, or an older name (`center`, `zen`).
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        match word {
            "center" | "cockpit" => Some(Self::Advanced),
            "zen" => Some(Self::Focus),
            _ => Self::ALL.into_iter().find(|v| v.word() == word),
        }
    }

    /// The view after this one.
    #[must_use]
    pub fn next(self) -> Self {
        let at = Self::ALL.iter().position(|v| *v == self).unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }
}

/// The surveys: the next one's number, and the newest whose reading was applied.
#[derive(Debug, Clone, Copy, Default)]
struct Surveys {
    next: u64,
    applied: Option<u64>,
}

/// Where the last frame drew the transcript: its column span, its first row and each row's
/// entry — what a click lands on.
#[derive(Debug, Clone, Default)]
pub(crate) struct Hits {
    /// The transcript's first column.
    pub x: u16,
    /// Its width.
    pub width: u16,
    /// Its first row.
    pub y: u16,
    /// The entry on each row from `y`, `None` where none is.
    pub owners: Vec<Option<usize>>,
    /// The rows the transcript's window had.
    pub rows: usize,
    /// The sidebar's first column, its width (none while closed) and its first row.
    pub side_x: u16,
    /// The sidebar's width.
    pub side_w: u16,
    /// The sidebar's first row.
    pub side_y: u16,
    /// Each transcript row's cells as drawn, from `y`: what a selection copies.
    pub cells: Vec<Vec<String>>,
}

impl Model {
    /// A model for a session of `header`, in `variant`, at `size`.
    #[must_use]
    pub fn new(header: Header, variant: Variant, size: (u16, u16)) -> Self {
        Self {
            theme: Theme::of(Scheme::default(), variant),
            header,
            transcript: Transcript::default(),
            input: TextArea::default(),
            viewport: Viewport::default(),
            spinner: Spinner::default(),
            gate: None,
            waiting: VecDeque::new(),
            outstanding: 0,
            size,
            spin: Duration::ZERO,
            measured: Cell::new(usize::MAX),
            sidebar: Sidebar::default(),
            hits: RefCell::new(Hits::default()),
            press: None,
            selection: None,
            surveys: Surveys::default(),
            activity: Activity::default(),
            frames: 0,
            toast: None,
            session_id: String::new(),
            pictures: crate::pictures::Pictures::default(),
            unfocused: false,
            late: crate::probe::Late::default(),
            wrong: None,
            kept: None,
            units: None,
            sandbox: String::new(),
            last: None,
            view: View::default(),
            before_chat: None,
            thinking: false,
            command: 0,
        }
    }

    /// Whether the sidebar shows its logo: open, wide enough, tall enough.
    #[must_use]
    pub fn portrait_shown(&self) -> bool {
        let inner = self.size.0.saturating_sub(4);
        self.sidebar.width(inner) > 0
            && usize::from(self.size.1.saturating_sub(3)) >= crate::sidebar::HEAD_FROM
    }

    /// Whether a turn runs.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.outstanding > 0
    }

    /// When the model next wants a tick: soon while the scroll moves, at the spinner's pace
    /// while work runs, never while idle — an idle UI wakes for nothing.
    #[must_use]
    pub fn next_tick(&self) -> Option<Duration> {
        if self.viewport.animating() || self.toast.is_some() {
            Some(Duration::from_millis(16))
        } else if self.busy() || self.transcript.running() {
            Some(Duration::from_millis(FRAME_MS))
        } else if self.gate.is_some() {
            // The card's countdown, and its deadline.
            Some(Duration::from_secs(1))
        } else {
            None
        }
    }

    /// The transcript column's width and height at the terminal's size.
    #[must_use]
    pub fn main_area(&self) -> (usize, usize) {
        let c = crate::view::plan(self, Rect::new(0, 0, self.size.0, self.size.1)).convo;
        (usize::from(c.width), usize::from(c.height))
    }

    /// The approval card's size: a modal over the conversation, as the frame draws it.
    #[must_use]
    pub fn card_area(&self) -> (usize, usize) {
        let (w, h) = self.main_area();
        crate::approval::modal(w, h)
    }

    /// A new survey of the world, numbered after every one before it.
    pub fn survey(&mut self) -> Cmd {
        let seq = self.surveys.next;
        self.surveys.next += 1;
        Cmd::Survey(seq)
    }

    /// Write a line of its own into the transcript.
    pub fn info(&mut self, text: impl Into<String>) {
        self.transcript.push(Entry::Info(text.into()));
    }

    /// Say a fact of the session as a tagged row: `head` sharp, `rest` quiet after it.
    pub fn fact(&mut self, tag: Tag, head: impl Into<String>, rest: impl Into<String>) {
        self.transcript.push(Entry::Fact {
            tag,
            head: head.into(),
            rest: rest.into(),
            alarm: matches!(tag, Tag::Warn | Tag::Config),
        });
    }

    /// Say `text`: the board's status line as its tagged row — its address sharp, or why it is
    /// not there as a warning — and anything else as a plain line.
    fn said(&mut self, text: String) {
        let Some(status) = text.strip_prefix("board: ") else {
            self.info(text);
            return;
        };
        let (head, rest, alarm) = if status.starts_with("http://") || status.starts_with("https://")
        {
            let (url, rest) = status.split_once(' ').unwrap_or((status, ""));
            let rest = rest.trim();
            let rest = rest
                .strip_prefix('(')
                .and_then(|r| r.strip_suffix(')'))
                .unwrap_or(rest);
            (url.to_owned(), rest.to_owned(), false)
        } else {
            (status.to_owned(), String::new(), true)
        };
        self.transcript.push(Entry::Fact {
            tag: Tag::Board,
            head,
            rest,
            alarm,
        });
    }
}

/// Apply `msg` to `m`; the commands it returns are the runtime's to run.
pub fn update(m: &mut Model, msg: Msg) -> Vec<Cmd> {
    let cmds = apply(m, msg);
    settle_actor(m);
    cmds
}

/// The activity follows the body working now, and its race.
fn settle_actor(m: &mut Model) {
    let (now, race) = crate::activity::actor(m);
    if m.activity.actor.as_deref() != Some(now.as_str()) {
        m.activity.actor = Some(now);
    }
    m.activity.race = Some(race);
}

/// A key, unless it is part of a probe's late reply, or comes while one may still arrive and a
/// card is open: never an answer the human did not give.
fn late_or(m: &mut Model, key: KeyEvent, at: Instant) -> Vec<Cmd> {
    if m.late.drops(&key, at, m.gate.is_some()) {
        return Vec::new();
    }
    keys(m, key, at)
}

fn apply(m: &mut Model, msg: Msg) -> Vec<Cmd> {
    match msg {
        Msg::Key(key) => late_or(m, key, Instant::now()),
        Msg::KeyAt(key, at) => late_or(m, key, at),
        Msg::Paste(text) => {
            match &mut m.gate {
                // A paste into the card is never an answer: it arms the card again.
                Some(a) => a.pasted(Instant::now()),
                None => m.input.insert(&text),
            }
            Vec::new()
        }
        Msg::Mouse(e) => mouse(m, e),
        Msg::Resize(w, h) => {
            m.size = (w, h);
            refit(m);
            Vec::new()
        }
        Msg::Focus(on) => {
            m.unfocused = !on;
            Vec::new()
        }
        Msg::Tick(dt) => tick(m, dt),
        Msg::Event { event, below } => session_event(m, event, below),
        Msg::Below { event, chain } => {
            fold(m, &event, &chain);
            Vec::new()
        }
        Msg::Thinking(piece) => {
            m.transcript.thinking(&piece);
            Vec::new()
        }
        Msg::ToolInput { id, json } => {
            m.transcript.tool_input(&id, &json);
            Vec::new()
        }
        Msg::Reasoned(text) => {
            m.transcript.reasoned(&text);
            Vec::new()
        }
        Msg::Classed { id, class } => {
            m.transcript.classed(&id, &class);
            Vec::new()
        }
        Msg::Recalled(n) => {
            m.sidebar.recalled = Some(n);
            Vec::new()
        }
        Msg::Writes { id, path } => vec![Cmd::Look { id, path }],
        Msg::Prior { id, existed } => {
            m.sidebar.files.prior(&id, existed);
            Vec::new()
        }
        Msg::Surveyed { seq, survey } => {
            // Readings run unordered on the runtime: only one newer than the last applied lands.
            if m.surveys.applied.is_none_or(|a| seq > a) {
                m.surveys.applied = Some(seq);
                m.sidebar.surveyed(survey);
            }
            Vec::new()
        }
        Msg::Gate(card) => {
            // Every approval starts unchosen and unarmed: a key typed as it appears approves
            // nothing.
            m.waiting.push_back(card);
            next_gate(m);
            m.viewport.update(ViewportMsg::Bottom);
            Vec::new()
        }
        Msg::Done { held } => {
            m.outstanding = m.outstanding.saturating_sub(1);
            if !m.busy()
                && let Some(s) = m.activity.since.take()
            {
                m.activity.last = Some(m.transcript.clock.saturating_sub(s));
            }
            m.transcript.held = held;
            // A finished line may have grounded notes or born creatures: read the world again.
            vec![m.survey()]
        }
        Msg::Crashed(why) => {
            m.outstanding = 0;
            m.activity.since = None;
            m.transcript.push(Entry::Ending(format!("failed: {why}")));
            deny_all(m, "the session stopped")
        }
        Msg::Terminate => {
            let mut cmds = deny_all(m, "the terminal UI was told to end");
            cmds.push(Cmd::Quit);
            cmds
        }
        Msg::Said(text) => {
            m.said(text);
            Vec::new()
        }
        Msg::Previewed(said) => {
            previewed(m, said);
            Vec::new()
        }
        Msg::Kept(kept) => {
            was_kept(m, kept);
            Vec::new()
        }
    }
}

/// Time passed: the clock, the spinner and its shimmer, the springs, the toast, the card's
/// deadline.
fn tick(m: &mut Model, dt: Duration) -> Vec<Cmd> {
    m.viewport.set_max(m.measured.get());
    m.viewport.update(ViewportMsg::Tick(dt.as_secs_f64()));
    m.transcript.clock += dt;
    m.spin += dt;
    while m.spin >= Duration::from_millis(FRAME_MS) {
        m.spin -= Duration::from_millis(FRAME_MS);
        m.spinner.update();
        m.frames = m.frames.wrapping_add(1);
    }
    if let Some(toast) = &mut m.toast {
        toast.tick(dt.as_secs_f64());
        if !toast.alive() {
            m.toast = None;
        }
    }
    expire(m, Instant::now())
}

/// An event of the session's, or of a body `below` it.
fn session_event(m: &mut Model, event: Event, below: Option<String>) -> Vec<Cmd> {
    let mine = below.is_none();
    let ended = mine && matches!(event, Event::TurnEnded { .. });
    if mine {
        status(m, &event);
    }
    let chain: Vec<String> = below.into_iter().collect();
    fold(m, &event, &chain);
    // An approval still open when its turn ends is a question no one asks any more.
    if ended {
        return deny_all(m, "the turn ended before the human answered");
    }
    match event {
        Event::ToolCall { id, name, input } if mine && name == "bash" => input
            .get("command")
            .and_then(serde_json::Value::as_str)
            .map(|c| Cmd::Classify {
                id,
                command: c.to_owned(),
            })
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

/// The session's own event, for the status: a turn that starts restarts the count, one that
/// ends lets the next restart it; the end gate's verdict floats a toast.
fn status(m: &mut Model, event: &Event) {
    match event {
        Event::TurnStarted { .. } => {
            if m.activity.since.is_none() || m.activity.ended {
                m.activity.since = Some(m.transcript.clock);
                m.activity.base_tokens = m.transcript.usage.tokens;
            }
            m.activity.ended = false;
        }
        Event::TurnEnded { .. } => {
            m.activity.ended = true;
        }
        Event::GateVerdict {
            verdict,
            unchecked,
            changed,
            ..
        } => {
            let t = &m.theme;
            let (word, hue) = match verdict.as_str() {
                // A pass no check ran on is the baseline, never shown as verified.
                "PASS" if *unchecked => ("pass, unchecked", t.p.gold),
                "PASS" => ("pass", t.success),
                "NOT_VERIFIED" => ("not verified", t.p.gold),
                _ => ("fail", t.p.alarm),
            };
            m.last = Some((
                match verdict.as_str() {
                    "PASS" if changed.is_empty() => "answered",
                    "PASS" => "landed",
                    _ => word,
                }
                .to_owned(),
                verdict == "PASS" && !*unchecked,
            ));
            m.toast = Some(Toast::new(format!("◆ end gate {word}"), hue));
        }
        _ => {}
    }
}

/// An event into the transcript and the sidebar; `chain` names the bodies it came through.
fn fold(m: &mut Model, event: &Event, chain: &[String]) {
    m.transcript.fold(event, chain.last().map(String::as_str));
    m.sidebar.fold(event, chain);
}

/// The card fitted again to the main area: the terminal's size or the sidebar changed.
fn refit(m: &mut Model) {
    let (mw, mh) = m.card_area();
    if let Some(a) = &mut m.gate {
        a.fit(mw, mh);
    }
}

/// The human leaves: the act on the card and every act waiting after it are denied — on any way
/// out of the loop, an error included.
pub fn leave(m: &mut Model) -> Vec<Cmd> {
    deny_all(m, "the human left")
}

/// The mouse: the wheel scrolls the transcript on its spring (a selection lets go, its rows
/// moved); a drag over the conversation selects its text, copied when the button comes up; a
/// click — a press and a release in one place — on a card gives it the focus and expands or
/// folds it. While an approval waits, neither answers.
fn mouse(m: &mut Model, e: MouseEvent) -> Vec<Cmd> {
    m.viewport.set_max(m.measured.get());
    let at = (e.column, e.row);
    match e.kind {
        MouseEventKind::ScrollUp => {
            m.selection = None;
            m.viewport.update(ViewportMsg::Up(WHEEL));
        }
        MouseEventKind::ScrollDown => {
            m.selection = None;
            m.viewport.update(ViewportMsg::Down(WHEEL));
        }
        MouseEventKind::Down(MouseButton::Left) if m.gate.is_none() => {
            m.selection = None;
            if let Some(section) = crate::view::sidebar_title_at(m, e.column, e.row) {
                m.sidebar.fold_section(section);
                return Vec::new();
            }
            m.press = in_conversation(m, at).then_some(at);
        }
        MouseEventKind::Drag(MouseButton::Left) if m.gate.is_none() => {
            if let Some(anchor) = m.press {
                m.selection = Some(Selection {
                    anchor,
                    head: clamp_to_conversation(m, at),
                });
            }
        }
        MouseEventKind::Up(MouseButton::Left) => {
            let Some(press) = m.press.take() else {
                return Vec::new();
            };
            if let Some(sel) = m
                .selection
                .as_mut()
                .filter(|s| s.anchor != s.head || press != at)
            {
                sel.head = clamp_to_conversation_of(&m.hits.borrow(), at);
                let text = selected_text(&m.hits.borrow(), *sel);
                if text.trim().is_empty() {
                    return Vec::new();
                }
                let lines = text.lines().count();
                m.toast = Some(Toast::new(
                    format!(
                        "copied {lines} {}",
                        if lines == 1 { "line" } else { "lines" }
                    ),
                    m.theme.p.holo,
                ));
                return vec![Cmd::Copy(text)];
            }
            m.selection = None;
            click(m, at);
        }
        _ => {}
    }
    Vec::new()
}

/// Whether `at` is on a row the conversation drew.
fn in_conversation(m: &Model, (x, y): (u16, u16)) -> bool {
    let h = m.hits.borrow();
    x >= h.x && x < h.x + h.width && y >= h.y && usize::from(y - h.y) < h.cells.len()
}

fn clamp_to_conversation(m: &Model, at: (u16, u16)) -> (u16, u16) {
    clamp_to_conversation_of(&m.hits.borrow(), at)
}

/// `at` held to the conversation's cells: a drag past its edge, into the sidebar or below the
/// last row, selects to the edge.
fn clamp_to_conversation_of(h: &Hits, (x, y): (u16, u16)) -> (u16, u16) {
    let last_row = h.y + u16::try_from(h.cells.len().max(1) - 1).unwrap_or(0);
    let last_col = h.x + h.width.max(1) - 1;
    (x.clamp(h.x, last_col), y.clamp(h.y, last_row))
}

/// A click on the conversation: a card gives it the focus and expands or folds.
fn click(m: &mut Model, (x, y): (u16, u16)) {
    let hit = {
        let h = m.hits.borrow();
        let inside = x >= h.x && x < h.x + h.width && y >= h.y;
        inside
            .then(|| h.owners.get(usize::from(y - h.y)).copied().flatten())
            .flatten()
    };
    if let Some(i) = hit
        && m.transcript.cards().any(|c| c == i)
    {
        m.transcript.focus(Some(i));
        m.transcript.toggle(i);
    }
}

/// The glyphs a panel draws round its words, never copied: a card's rounded border, and the
/// spine, the rail and the bevel the older slabs drew.
const EDGES: [char; 17] = [
    '▌', '▐', '▕', '▏', '▄', '▀', '▖', '▗', '▘', '▝', '█', '│', '╭', '╮', '╰', '╯', '─',
];

/// The text `sel` covers in the cells the frame drew, as the human reads it: each row's words
/// without the panel round them, a row of edges alone left out, the blank rows round it trimmed.
#[must_use]
pub(crate) fn selected_text(h: &Hits, sel: Selection) -> String {
    let ((c0, r0), (c1, r1)) = sel.span();
    let mut out: Vec<String> = Vec::new();
    for row in r0..=r1 {
        let Some(cells) = row
            .checked_sub(h.y)
            .and_then(|i| h.cells.get(usize::from(i)))
        else {
            continue;
        };
        let from = if row == r0 { c0.saturating_sub(h.x) } else { 0 };
        let to = if row == r1 {
            c1.saturating_sub(h.x)
        } else {
            h.width.saturating_sub(1)
        };
        let raw: String = cells
            .iter()
            .skip(usize::from(from))
            .take(usize::from(to.saturating_sub(from)) + 1)
            .map(String::as_str)
            .collect();
        if raw.trim().chars().all(|c| EDGES.contains(&c) || c == ' ') && !raw.trim().is_empty() {
            continue;
        }
        out.push(bare(&raw));
    }
    while out.first().is_some_and(String::is_empty) {
        out.remove(0);
    }
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out.join("\n")
}

/// A row's words without the card: its left border and the space after it, and its right border
/// at its end; the words' own indent kept.
fn bare(raw: &str) -> String {
    let mut s = raw.trim_end();
    // The card's right border, and the space before it.
    while let Some(c) = s.chars().last().filter(|c| EDGES.contains(c) || *c == ' ') {
        s = &s[..s.len() - c.len_utf8()];
    }
    let lead = s.len() - s.trim_start().len();
    let rest = &s[lead..];
    let rest = match rest.chars().next() {
        Some(c) if EDGES.contains(&c) => {
            let after = &rest[c.len_utf8()..];
            after.strip_prefix(' ').unwrap_or(after)
        }
        _ => rest,
    };
    rest.trim_end().to_owned()
}

/// Lines one notch of the wheel scrolls.
pub const WHEEL: usize = 3;

/// The focus moves to the card before (`up`) or after the focused one — from none, the newest
/// — and the transcript scrolls to show it; past the newest, the focus leaves the cards.
fn step_focus(m: &mut Model, up: bool) {
    let now = m.transcript.focused();
    let next = if up {
        match now {
            Some(i) => m.transcript.cards().rev().find(|&c| c < i).or(Some(i)),
            None => m.transcript.cards().next_back(),
        }
    } else {
        now.and_then(|i| m.transcript.cards().find(|&c| c > i))
    };
    m.transcript.focus(next);
    match next {
        Some(i) => show(m, i),
        None => m.viewport.update(ViewportMsg::Bottom),
    }
}

/// Scroll so entry `i` is in view: its bottom at the window's foot when it was below, its top at
/// the window's head when it was above or is taller than the window.
fn show(m: &mut Model, i: usize) {
    let (w, _) = m.main_area();
    let rows = m.hits.borrow().rows.max(1);
    let ctx = crate::view::ctx(m, w);
    let (h, below) = m.transcript.place(i, &ctx);
    let at = m.viewport.target();
    let to = if h > rows || below + h > at + rows {
        (below + h).saturating_sub(rows)
    } else if below < at {
        below
    } else {
        at
    };
    m.viewport.set_max(m.measured.get());
    m.viewport.update(ViewportMsg::To(to));
}

/// Expand or fold the focused card; with none focused, the newest that has something folded,
/// which takes the focus.
fn toggle_focused(m: &mut Model) {
    let target = m.transcript.focused().or_else(|| {
        let cards: Vec<usize> = m.transcript.cards().collect();
        cards
            .into_iter()
            .rev()
            .find(|&i| m.transcript.entries().get(i).is_some_and(Entry::foldable))
    });
    if let Some(i) = target {
        m.transcript.focus(Some(i));
        m.transcript.toggle(i);
        show(m, i);
    }
}

/// The card leaves at its deadline: the core has denied the act by then.
fn expire(m: &mut Model, now: Instant) -> Vec<Cmd> {
    let mut cmds = Vec::new();
    while m.gate.as_ref().is_some_and(|a| now >= a.card.deadline)
        && let Some(a) = m.gate.take()
    {
        m.transcript
            .push(Entry::Warning("denied: no answer in time".into()));
        cmds.push(deny(&a.card, "no answer in time"));
        next_gate(m);
    }
    cmds
}

/// The next act waiting, onto the card, when the card is free.
fn next_gate(m: &mut Model) {
    if m.gate.is_none()
        && let Some(card) = m.waiting.pop_front()
    {
        // Every approval starts unchosen and unarmed: a key typed as it appears approves
        // nothing.
        let (w, h) = m.card_area();
        m.gate = Some(Approval::new(card, w, h));
    }
}

/// Deny the act on the card and every act waiting after it.
fn deny_all(m: &mut Model, why: &str) -> Vec<Cmd> {
    m.gate
        .take()
        .map(|a| a.card)
        .into_iter()
        .chain(m.waiting.drain(..))
        .map(|c| deny(&c, why))
        .collect()
}

fn deny(card: &Card, why: &str) -> Cmd {
    Cmd::Answer(Arc::clone(&card.pending), GateAnswer::Deny(why.into()))
}

fn keys(m: &mut Model, key: KeyEvent, at: Instant) -> Vec<Cmd> {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    if ctrl && key.code == KeyCode::Char('c') {
        // Ctrl+C always does something: it denies an open approval and stops the turn, or quits.
        if m.gate.is_some() {
            let mut cmds = deny_all(m, "the human stopped the turn");
            cmds.push(Cmd::Interrupt);
            return cmds;
        }
        return vec![if m.busy() { Cmd::Interrupt } else { Cmd::Quit }];
    }
    if m.gate.is_some() {
        return gate_keys(m, key, at);
    }
    m.viewport.set_max(m.measured.get());
    let page = usize::from(m.size.1 / 2).max(1);
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    if let Some(cmds) = command_keys(m, key) {
        return cmds;
    }
    match key.code {
        KeyCode::Char('b') if ctrl => {
            m.sidebar.open = !m.sidebar.open;
            refit(m);
        }
        // The conversation alone, and back to the view it left.
        KeyCode::Char('l') if ctrl => {
            m.view = match m.before_chat.take() {
                Some(was) if m.view == View::Focus => was,
                _ => {
                    m.before_chat = Some(m.view);
                    View::Focus
                }
            };
            refit(m);
        }
        KeyCode::Char('o') if ctrl => m.thinking = !m.thinking,
        KeyCode::Char('t') if ctrl => toggle_focused(m),
        KeyCode::F(2) => {
            m.view = m.view.next();
            refit(m);
        }
        KeyCode::Up if alt => step_focus(m, true),
        KeyCode::Down if alt => step_focus(m, false),
        // A selection lets go first: esc never stops a turn while text is held.
        KeyCode::Esc if m.selection.is_some() => m.selection = None,
        KeyCode::Esc => {
            m.transcript.focus(None);
            m.viewport.update(ViewportMsg::Bottom);
            return if m.busy() {
                vec![Cmd::Interrupt]
            } else {
                Vec::new()
            };
        }
        KeyCode::PageUp => m.viewport.update(ViewportMsg::Up(page)),
        KeyCode::PageDown => m.viewport.update(ViewportMsg::Down(page)),
        KeyCode::Up if shift => m.viewport.update(ViewportMsg::Up(3)),
        KeyCode::Down if shift => m.viewport.update(ViewportMsg::Down(3)),
        KeyCode::Home if ctrl => m.viewport.update(ViewportMsg::Top),
        KeyCode::End if ctrl => m.viewport.update(ViewportMsg::Bottom),
        KeyCode::Char('d') if ctrl && m.input.text().is_empty() => return vec![Cmd::Quit],
        _ => {
            // The line changed: the list of commands starts again from its first.
            m.command = 0;
            if let Outcome::Submit(line) = m.input.update(key) {
                return submit(m, line);
            }
        }
    }
    Vec::new()
}

/// A key while the list of commands is open: it moves in the list, completes, runs or puts the
/// line away; `None` for a key that is the input's.
fn command_keys(m: &mut Model, key: KeyEvent) -> Option<Vec<Cmd>> {
    use crate::commands::{Enter, complete, enter, matching};
    if !(key.modifiers - KeyModifiers::SHIFT).is_empty() || m.selection.is_some() {
        return None;
    }
    let list = matching(m.input.text());
    if list.is_empty() {
        return None;
    }
    // A whole name leaves the arrows to the input: a line called back from the history, say.
    let whole = list
        .iter()
        .any(|c| m.input.text() == format!("/{}", c.name));
    let at = m.command.min(list.len() - 1);
    let put = |m: &mut Model, line: &str| {
        m.input.set(line);
        m.command = 0;
    };
    match key.code {
        KeyCode::Up if !whole => m.command = at.checked_sub(1).unwrap_or(list.len() - 1),
        KeyCode::Down if !whole => m.command = (at + 1) % list.len(),
        KeyCode::Tab => put(m, &complete(list[at])),
        KeyCode::Esc => put(m, ""),
        KeyCode::Enter if key.modifiers.is_empty() => match enter(m.input.text(), at)? {
            Enter::Complete(line) => put(m, &line),
            Enter::Run(line) => {
                put(m, &line);
                if let Outcome::Submit(line) = m.input.submit() {
                    return Some(submit(m, line));
                }
            }
        },
        _ => return None,
    }
    Some(Vec::new())
}

/// A key while an approval waits: the card decides, or not yet.
fn gate_keys(m: &mut Model, key: KeyEvent, at: Instant) -> Vec<Cmd> {
    let (w, h) = m.card_area();
    let Some(a) = &mut m.gate else {
        return Vec::new();
    };
    match a.key(key, at, w, h) {
        Decision::Open => Vec::new(),
        Decision::Answered(answer) => {
            let cmd = Cmd::Answer(Arc::clone(&a.card.pending), answer);
            m.gate = None;
            next_gate(m);
            vec![cmd]
        }
    }
}

/// `/theme <words>`: a scheme, a look (dark, light or studio) or both, each kept as it was when
/// unnamed; a word that names neither changes nothing and lists them.
fn theme(m: &mut Model, arg: &str) {
    let words: Vec<&str> = arg.split_whitespace().collect();
    let scheme = words.iter().find_map(|w| Scheme::parse(w));
    // A look: dark, light, or studio (the dark one, softer).
    let look = words
        .iter()
        .find_map(|w| match w.to_ascii_lowercase().as_str() {
            "dark" => Some((Variant::Dark, false)),
            "light" => Some((Variant::Light, false)),
            "studio" => Some((Variant::Dark, true)),
            _ => None,
        });
    let known = words.iter().all(|w| {
        Scheme::parse(w).is_some()
            || matches!(w.to_ascii_lowercase().as_str(), "dark" | "light" | "studio")
    });
    if words.is_empty() || !known {
        let all: Vec<&str> = Scheme::ALL.iter().map(|s| s.word()).collect();
        m.info(format!(
            "/theme <name> [dark|light|studio] — {} · wearing {} {}",
            all.join(" "),
            m.theme.scheme.word(),
            match (m.theme.studio, m.theme.variant) {
                (true, _) => "studio",
                (false, Variant::Dark) => "dark",
                (false, Variant::Light) => "light",
            }
        ));
        return;
    }
    let (variant, studio) = look.unwrap_or((m.theme.variant, m.theme.studio));
    m.theme = Theme::look(scheme.unwrap_or(m.theme.scheme), variant, studio);
}

/// What `/wrong` would keep, shown before anything is kept.
fn previewed(m: &mut Model, said: Result<mikata_loop::word::Preview, String>) {
    match said {
        Ok(p) => {
            m.info(format!(
                "{}\n/keep keeps it · /drop drops it",
                mikata_loop::word::shown(&p)
            ));
            m.wrong = Some(p);
        }
        Err(why) => m.info(format!("nothing to keep: {why}")),
    }
}

/// What `/keep` kept: its id, which `/withdraw` takes back.
fn was_kept(m: &mut Model, kept: Result<mikata_loop::word::Kept, String>) {
    match kept {
        Ok(k) => {
            m.info(format!(
                "kept as {}: {}. /withdraw takes it back",
                k.id,
                if k.held.is_some() {
                    "held from now on when that ask comes again"
                } else {
                    "advice, told when that ask comes again"
                }
            ));
            m.kept = Some(k.id);
        }
        Err(why) => m.info(format!("not kept: {why}")),
    }
}

/// The changes `/unit on|off <id>` and `/plugin load|unload <id>` or `/plugin swap <old> <new>`
/// ask for, or how the command is written.
fn unit_change(name: &str, arg: &str) -> Result<Vec<(String, bool)>, String> {
    let words: Vec<&str> = arg.split_whitespace().collect();
    let plugin = |id: &str| format!("plugin:{}", id.trim_start_matches("plugin:"));
    match (name, words.as_slice()) {
        ("unit", ["on", id]) => Ok(vec![((*id).to_owned(), true)]),
        ("unit", ["off", id]) => Ok(vec![((*id).to_owned(), false)]),
        ("plugin", ["load", id]) => Ok(vec![(plugin(id), true)]),
        ("plugin", ["unload", id]) => Ok(vec![(plugin(id), false)]),
        ("plugin", ["swap", old, new]) => Ok(vec![(plugin(old), false), (plugin(new), true)]),
        ("unit", _) => Err("/unit on|off <id>: switch a unit at its next safe point; /units lists them".into()),
        _ => Err("/plugin load|unload <id> or /plugin swap <old> <new>: a plugin your global file declares".into()),
    }
}

/// A line the human sent: a command, or an ask that runs now or waits its turn.
fn submit(m: &mut Model, line: String) -> Vec<Cmd> {
    m.viewport.update(ViewportMsg::Bottom);
    if let Some(rest) = line.strip_prefix('/') {
        let (name, arg) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        let arg = arg.trim();
        match name {
            "quit" | "exit" => return vec![Cmd::Quit],
            "help" => m.info(crate::commands::help()),
            "theme" => theme(m, arg),
            "view" => match View::named(arg) {
                Some(v) => {
                    m.view = v;
                    refit(m);
                }
                None => m.info(format!(
                    "/view light|advanced|focus — the conversation with one slim column, every \
                     panel, or the conversation alone · F2 steps through them · now {}",
                    m.view.word()
                )),
            },
            "clear" => m.transcript = m.transcript.cleared(),
            "send" if arg.is_empty() => m.info("/send <text>: steer the running turn"),
            "send" if !m.busy() => {
                m.info("nothing runs: a line sent steers a running turn — send it as a message");
            }
            "send" => {
                m.info(format!("sent: {arg}"));
                return vec![Cmd::Steer(arg.to_owned())];
            }
            // The human's word on the last answer: shown first, kept only on `/keep`.
            "wrong" if arg.is_empty() => m.info(
                "/wrong <what is wrong> [--check <command>]: say the last answer was wrong. Say \
                 what must come out (`<input>` must give `<output>`) and the harness holds it when \
                 the ask comes again; with --check, to what your own command prints",
            ),
            "wrong" => return vec![Cmd::Wrong(arg.to_owned())],
            "keep" => match m.wrong.take() {
                Some(p) => return vec![Cmd::Keep(p)],
                None => m.info("nothing to keep: say /wrong <what is wrong> first"),
            },
            "drop" => match m.wrong.take() {
                Some(_) => m.info("dropped: nothing was kept"),
                None => m.info("nothing to drop"),
            },
            "withdraw" => match (arg, m.kept.clone()) {
                ("", Some(id)) => return vec![Cmd::Withdraw(id)],
                ("", None) => m.info("/withdraw <note>: no correction was kept in this session"),
                (id, _) => return vec![Cmd::Withdraw(id.to_owned())],
            },
            "waive" => match arg.split_once(char::is_whitespace) {
                Some((landing, reason)) if !reason.trim().is_empty() => {
                    return vec![Cmd::Waive {
                        landing: landing.to_owned(),
                        reason: reason.trim().to_owned(),
                    }];
                }
                _ => {
                    m.info("/waive <landing> <reason>: the reason says why, 20 characters or more");
                }
            },
            "units" => return vec![Cmd::Units(None)],
            // The context line: said as it stands, or moved for this session.
            "context" => match arg.trim() {
                "" => return vec![Cmd::Context(None)],
                word => match crate::cli::count(word) {
                    Some(tokens) => return vec![Cmd::Context(Some(tokens))],
                    None => m.info(
                        "/context [tokens]: the context line, 200k say; alone, where it stands",
                    ),
                },
            },
            "unit" | "plugin" => match unit_change(name, arg) {
                Ok(changes) => return changes.into_iter().map(|c| Cmd::Units(Some(c))).collect(),
                Err(usage) => m.info(usage),
            },
            _ => m.info(format!("no command /{name} · type / to see them all")),
        }
        return Vec::new();
    }
    if m.busy() {
        m.transcript
            .fold(&Event::Queued { text: line.clone() }, None);
    } else {
        // The status shows from this frame on, before the first token.
        m.activity.since = Some(m.transcript.clock);
        m.activity.base_tokens = m.transcript.usage.tokens;
        m.activity.ended = false;
    }
    m.outstanding += 1;
    vec![Cmd::Ask(line)]
}

/// Draw the model.
pub fn view(m: &Model, f: &mut Frame<'_>) {
    crate::view::draw(m, f);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_commands_ask_for_changes_or_say_how_they_are_written() {
        assert_eq!(
            unit_change("unit", "off returns"),
            Ok(vec![("returns".into(), false)])
        );
        assert_eq!(
            unit_change("plugin", "load no-force-push"),
            Ok(vec![("plugin:no-force-push".into(), true)])
        );
        assert_eq!(
            unit_change("plugin", "swap a plugin:b"),
            Ok(vec![("plugin:a".into(), false), ("plugin:b".into(), true)])
        );
        assert!(
            unit_change("unit", "returns")
                .unwrap_err()
                .starts_with("/unit on|off")
        );
        assert!(
            unit_change("plugin", "")
                .unwrap_err()
                .starts_with("/plugin load")
        );
    }

    /// Every info line the session showed, joined.
    fn said(m: &Model) -> String {
        m.transcript
            .entries()
            .iter()
            .filter_map(|e| match e {
                crate::transcript::Entry::Info(text) => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn preview(held: Option<&str>) -> mikata_loop::word::Preview {
        mikata_loop::word::Preview {
            words: "`total 1 2` must give `6`; it gives `3`".to_owned(),
            asked: "total skips blanks".to_owned(),
            held: held.map(str::to_owned),
            check: None,
        }
    }

    /// Saying an answer was wrong is shown before anything is kept: what would be held, or that
    /// it is advice, and under which ask. Only `/keep` keeps it; `/drop` keeps nothing.
    #[test]
    fn wrong_in_the_session_is_shown_before_it_is_kept() {
        let mut m = Model::new(Header::default(), Variant::Dark, (100, 30));
        assert!(matches!(
            submit(&mut m, "/wrong `total 1 2` must give `6`".into()).as_slice(),
            [Cmd::Wrong(w)] if w == "`total 1 2` must give `6`"
        ));
        let held = preview(Some("`total 1 2` must give `6`"));
        update(&mut m, Msg::Previewed(Ok(held.clone())));
        let shown = said(&m);
        assert!(
            shown.contains("held: when \"total skips blanks\" is asked again")
                && shown.contains("/keep keeps it · /drop drops it"),
            "{shown}"
        );
        assert!(matches!(submit(&mut m, "/keep".into()).as_slice(), [Cmd::Keep(p)] if *p == held));
        assert!(submit(&mut m, "/keep".into()).is_empty(), "kept once");
        // Advice says so, and how to have it held; dropped, nothing is asked of the runtime.
        update(&mut m, Msg::Previewed(Ok(preview(None))));
        assert!(said(&m).contains("your words state no output"));
        assert!(submit(&mut m, "/drop".into()).is_empty());
        assert!(m.wrong.is_none());
        assert!(said(&m).contains("dropped: nothing was kept"));
    }

    /// What was kept says its id, and `/withdraw` with no id takes back the last one kept here.
    #[test]
    fn the_last_correction_kept_in_the_session_is_taken_back_by_withdraw() {
        let mut m = Model::new(Header::default(), Variant::Dark, (100, 30));
        assert!(submit(&mut m, "/withdraw".into()).is_empty());
        update(
            &mut m,
            Msg::Kept(Ok(mikata_loop::word::Kept {
                id: "r1".into(),
                asked: "total skips blanks".into(),
                linked: Vec::new(),
                held: Some("`total 1 2` must give `6`".into()),
            })),
        );
        assert!(said(&m).contains("kept as r1: held from now on"));
        assert!(
            matches!(submit(&mut m, "/withdraw".into()).as_slice(), [Cmd::Withdraw(id)] if id == "r1")
        );
        assert!(
            matches!(submit(&mut m, "/withdraw r9".into()).as_slice(), [Cmd::Withdraw(id)] if id == "r9")
        );
    }

    #[test]
    fn a_row_is_copied_without_its_panel_and_with_its_own_indent() {
        assert_eq!(bare("  ▌ fn main() {          ▕▄▖"), "fn main() {");
        assert_eq!(bare("  ▌     let x = 1;       ▕ ▌"), "    let x = 1;");
        assert_eq!(bare("      │ a thought"), "a thought");
        assert_eq!(bare("  plain words   "), "plain words");
        let h = Hits {
            x: 0,
            width: 12,
            y: 5,
            cells: [
                "▄▄▄▄▄▄▄▄▄▄  ",
                "▌ one     ▕▄",
                "▌   two   ▕ ",
                "▝▀▀▀▀▀▀▀▀▀ ▘",
            ]
            .iter()
            .map(|r| r.chars().map(String::from).collect())
            .collect(),
            ..Hits::default()
        };
        let all = Selection {
            anchor: (11, 8),
            head: (0, 5),
        };
        assert_eq!(selected_text(&h, all), "one\n  two");
    }
}

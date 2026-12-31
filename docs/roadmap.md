# Roadmap

What comes next for Mikata, in order. Each step is measured on [the bench](bench.md) before the
book says anything of it: a bar written first, then the runs, then the verdict, whatever it says.
How everything so far was built, milestone by milestone, is [M0 to M14](experimental/roadmap-m0-m14.md).

## In one picture

```mermaid
---
config:
  theme: base
  themeVariables:
    darkMode: true
    background: "#07050a"
    fontFamily: "Inter, Segoe UI, system-ui, -apple-system, Helvetica, Arial, sans-serif"
    fontSize: "15px"
    primaryColor: "#3d2b40"
    primaryTextColor: "#f5eff7"
    primaryBorderColor: "#3d2b40"
    secondaryColor: "#59405d"
    secondaryTextColor: "#f5eff7"
    secondaryBorderColor: "#59405d"
    tertiaryColor: "#110c14"
    tertiaryTextColor: "#f5eff7"
    tertiaryBorderColor: "#3d2b40"
    lineColor: "#ff168a"
    textColor: "#f5eff7"
    titleColor: "#f5eff7"
    edgeLabelBackground: "#07050a"
    clusterBkg: "#110c14"
    clusterBorder: "#3d2b40"
    noteBkgColor: "#ffb020"
    noteTextColor: "#1a1205"
    noteBorderColor: "#ffb020"
    actorBkg: "#3d2b40"
    actorBorder: "#3d2b40"
    actorTextColor: "#f5eff7"
    actorLineColor: "#59405d"
    signalColor: "#ff655c"
    signalTextColor: "#f5eff7"
    labelBoxBkgColor: "#3d2b40"
    labelBoxBorderColor: "#3d2b40"
    labelTextColor: "#f5eff7"
    loopTextColor: "#f5eff7"
    activationBkgColor: "#ff168a"
    activationBorderColor: "#ff168a"
    sequenceNumberColor: "#07050a"
    transitionColor: "#ff168a"
    transitionLabelColor: "#f5eff7"
    stateLabelColor: "#f5eff7"
    stateBkg: "#3d2b40"
    labelBackgroundColor: "#07050a"
    compositeBackground: "#110c14"
    compositeTitleBackground: "#3d2b40"
    altBackground: "#110c14"
    specialStateColor: "#b6f542"
    innerEndBackground: "#b6f542"
  flowchart:
    wrappingWidth: 220
---
flowchart TD
    subgraph MIKATA_BG[" "]
      direction TB
      R("1.1.0<br/>what done means, held") --> R2("1.2.0<br/>a harness you compose")
      R2 --> R3("1.3.0<br/>secret files · the platform")
      R3 --> R4("1.4.0<br/>long sessions · checks that run")
      R4 --> N(["Now · 1.5.1<br/>runs that say what they proved"])
      N --> M("Next<br/>a memory that pays")
      M --> F("Then<br/>a fold for long runs")
      F --> S("Later<br/>the split, wider")
      L[("The lab<br/>kept, not developed")]
      N -.-> L
    end
    classDef shipped fill:#b6f542,stroke:#b6f542,stroke-width:2px,color:#203008
    class R,R2,R3,R4 shipped
    classDef now fill:#ff168a,stroke:#ff168a,stroke-width:2px,color:#07050a
    class N now
    classDef next fill:#3d2b40,stroke:#3d2b40,stroke-width:1.5px,color:#f5eff7
    class M next
    classDef later fill:#59405d,stroke:#59405d,stroke-width:2px,color:#f5eff7
    class F,S later
    classDef lab fill:#59405d,stroke:#59405d,stroke-width:1.5px,color:#f5eff7
    class L lab
    style MIKATA_BG fill:#07050a,stroke:#3d2b40,color:#07050a
```

## Now: 1.5, runs that say what they proved

1.5.0 (22 December) holds:

- **A landing shows its receipt**, on the board and in the terminal: the files and lines changed,
  the time, the work it took, and what was proved. A pass names what checked it, one that nothing
  checked is amber, and an ask that changed no file is *Answered*, not *Landed*.
- **Review and Changes beside the conversation**, and a Runs page that shows how each run ended.
- **Slate**, a calm look, is the default on the board and in the terminal; the pink and amber one is
  a setting away.
- **Type `/` in the terminal** and the commands appear, narrowed as you type.
- **Two toolboxes, off by default**: `--profile try` runs a snippet where the project's tests run,
  `--profile tests` runs the tests the project's way. Both helped Claude Haiku 5.5; neither earned
  its price with DeepSeek V4 Flash ([the bench](bench.md)).
- **A memory note can be proven by a test its own session wrote**, once a later session's checks
  pass with that test unchanged.

1.5.1 (26 December) keeps a failed plugin in the list after a refused swap, and carries one lab
unit, `requirements`, off by default ([experimental modes](experimental/modes.md)).

## Before: 1.4.0, the board for long sessions

1.4.0 (28 November) holds:

- **A task runs to its end when you leave its page.** Reading the metrics or a past run no longer
  stops it; each ask has its own clock, and a run's times survive a reload.
- **You choose the model and the limits** when you start a session: the model, and each ask's
  steps, clock and context line, on the board and in the terminal app (`--context 200k`).
- **The Live run follows the ask now running** and shows the model at work. Every state has its
  colour, its icon and its word, failure has its own red, and Done when and Guardrails fold.
- **Studio, a third look** beside Light and Dark, calmer for long hours, on the board and in the
  terminal app.
- **A new Metrics page**, read from what every ask did: how asks end and why they stop, dollars a
  landing, and the models and harnesses side by side.
- **A `Done when` check has to run its line's case**: one that only prints its answer, or runs
  another input, is refused.

## Before: 1.3.0, your secrets kept and the board as a platform

1.3.0 (27 November) holds:

- **Your secret files stay yours.** The `secrets` unit, on by default: `.env`, keys, kubeconfigs and
  Terraform's state and variables are found as a session opens; the model sees their keys and
  never a value, no tool writes or searches them, a command finds them empty unless you approved
  it, and any value that reaches a result is struck out.
- **Your approval is a unit too.** The `approval` unit, on by default, puts every act that leaves
  your machine to you on a card. Only you can switch it off, and Mikata then says so wherever it
  shows its guardrails.
- **A session keeps its changes for its project,** in the project's local file and your own file
  for that project, never in your global config.
- **The board is the platform.** One frame for every page: each workspace with its sessions, the
  Harness Builder that starts them, each session's conversation beside its live run, seven colour
  palettes beside Mikata's own.
- **The terminal app, redrawn:** three views (Light, Advanced, Focus), solid cards, the run's steps
  as it goes, the files it changed, and the harness's own notes said plainly.
- **A commit in the sandbox no longer reads as a failure** (git's background upkeep is off in a
  body's commands).

## Before: 1.2.0, a harness you compose

1.0.0 was the first release as Mikata. 1.1.0 (21 November) holds what came of the largest gap we
had measured, asks without examples: a `## Done when` list in the ask, held by the harness; a
reader that writes it; and the list of what changed when an answer lands
([releasing](releasing.md)). 1.2.0 (26 November) holds what came after:

- **Every part of the loop is a unit, and plugins load while a session runs** (experimental):
  units switched by configuration, by `--units` or live, profiles for a kind of work, plugins
  that speak MCP plus `mikata/hook` ([plugins](experimental/plugins.md)).
- **A leaner loop:** `multiedit` retired, a command's own `/tmp`, a refusal that says why.
- **A session that learns from a mistake:** a first failure remembered under its ask, your
  correction held as a line of that ask's list, `/wrong` in the terminal ([memory](07-memory.md)).
- **The faces:** the terminal UI as a dashboard, and the board's Harness Builder, both in
  Mikata's design system; the site is live at mikata.kaginari.org.
- **The plan off by default** (#466). Writing a `Done when` list and running each line before
  answering earned no pass on two codebases and two bodies, and cost about a fifth more a pass;
  it stays a switch away ([plugins: where it stands](experimental/plugins.md#where-it-stands)).

## Next: toolboxes, and a recipe for each project

The owner's idea, 11 December 2026: a small core of tools always loaded, and toolboxes loaded
for the task at hand. Read first from 119 bench runs (11,645 tool calls): the body does 66% to 75%
of everything through `bash`; index, move, patch and glob together take under 2% of calls; running
the tests is bash's largest job (14 to 21 times a run), and 9% to 14% of those calls fail before
testing anything (a module not found, the wrong runner, a wrong flag).

- **Built: the tests toolbox, off by default** (`--profile tests`, or `+tests`). A unit of the
  frame: as the session opens it adds the `run_tests` tool and one line to the prompt. The body
  names a target (a file, a test, or nothing for every test) and gets back the command run, the
  counts and the first two failures. Python (pytest when the project is configured for it and it
  is installed, else unittest), JavaScript (mocha, jest, vitest: the project's own unit-test
  script for every test, never one that also runs the linter) and Go.
- **Built: a recipe for each project, discovered or learned, never coded.** How a project runs
  its tests is kept in `.mikata/tests.json`, where you can read and change it: written the first
  time from the project's own files, or, when they say nothing, learned from the first `bash`
  command the body ran that ran the tests. The toolbox knows how tests run, not which exist:
  tests added with a new feature are found by the same command. A recipe you wrote is never
  overwritten. A case the tests do not hold is the `Done when` list's and your `--check`.
- **Measured, with Claude Haiku 5.5 on the bare loop** (bench steps 93 and 94, bars written first):
  on sqlglot's hard suite 13 of 16 passed with the toolbox against 10, used in every run, test
  runs failing before they tested anything halved (0.62 a run against 1.31), $0.057 a run against
  $0.062. On mathjs 19 of 20 against 18, used in every run, cheaper; there the failed test runs
  rose (0.35 a run against 0.15), and none was the tool's: they were the body's own scratch
  scripts importing names the library does not export. The body used `run_tests` for about one
  test run in six and `bash` for the rest: the toolbox adds a way, it does not take one away.
- **Not shown: a smaller core.** Taking the four least-used tools out passed 20 of 24 against 16,
  at the same dollars a pass (bench step 92): within chance, so they stay.
- **Stays opt-in: with DeepSeek it held passes, not price** (bench step 95, bar written first):
  4 of 8 passed each way, test runs failing before testing level (1.00 a run each), $0.448 a run
  against $0.399, 112% against a 110% line. DeepSeek ran the tests more with the tool at hand, not
  less. So `tests` is a profile you turn on, not a default.
- **Built: the try toolbox, off by default** (`--profile try`, or `+try`). A `try_it` tool runs
  a piece of Python or JavaScript at the project's root, on the interpreter's input, so imports
  resolve as in its tests; when an import fails it says what the module does export. The prompt's
  line names the import the project's tests use. The code goes through `bash`, so it is guarded
  and sandboxed as the same command typed.
- **Measured, with Claude Haiku 5.5 on mathjs** (bench step 96, bar written first): scratch
  snippets failing on their import fell from 0.40 a run to 0.10, `try_it` was used in 18 of 20
  runs, passes held (18 of 20 each), $0.010 a run against $0.013. Both failures left were
  `try_it` calls answered with what the module exports.
- **On Python too, with Claude Haiku 5.5** (bench step 97, sqlglot's hard fixes, bar written first):
  import failures halved (0.56 a run against 1.12), passes held (11 of 16 against 12), 92% of the
  dollars. No `try_it` call failed on its import; the failures left are scratch scripts the body
  ran through `bash` instead: on Python it used the tool in 9 runs of 16, on mathjs in 18 of 20.
- **Stays opt-in: DeepSeek has no use for it** (bench step 98, bar written first): passes held
  (5 of 8 each) but it took the tool up in 2 runs of 8 and cost 111% against a 110% line.
  DeepSeek already runs its snippets from the project's root, where the import works; the
  mistake the tool fixes, a script run from a scratch folder, is Haiku's. So `try` is a profile
  you turn on for a body that makes it.
- **Next:** toolboxes are picked by rules from the project's files; a
  decision model (TypeSafe's Jev) breaks only ties: read from the ask alone it told a hard task
  from an easy one at 0.67 (bench step 91), not enough to drive. Other stacks come as plugins.

## Next: asks without examples

The largest gap we have measured. An ask with examples of its expected output passed 4 times in
4; the same ask as one paragraph of prose, 4 times in 8. The failure is a misreading: the body
turns its own reading of the ask into its checks, they pass, and it answers done. Prompt lines and a second head did not close it
([what did not help](archive/bench-2026-11.md#what-did-not-help)).

- **Built: what done means, held.** A `## Done when` list in the ask, yours or one a reader you
  name writes from the ask alone, held by the harness
  ([the loop](02-loop.md#a-done-when-list-in-the-ask)). On the four prose asks a reader's list
  took Mikata 1.1.0 from 6 of 12 to 10 of 12. Any harness gains it as a note (Mikata 11 of 12,
  OpenCode 8, Maki 8); holding it is not shown to add passes
  ([measured](archive/bench-2026-11.md#the-list-held)).
- **Built: what changed.** A landed answer is followed by what the body's own checks print
  before and after its work ([the loop](02-loop.md#what-changed-by-its-own-checks)): a wrong value
  is in its twenty lines in 18 of 26 failed runs. A loop built on it missed its bar, so it stays a
  thing to read ([measured](archive/bench-2026-11.md#what-changed-measured)).
- **Built: a check runs its line's case** (1.4.0). A command that only prints its answer, or
  never names its line's values, is refused: 169 of 3,483 checks on the bench were of these kinds.
- **Open:**
  - **A reader's spelling of what the code prints.** It never saw the code: a unit in small
    letters where the code prints capitals, a struct without the code's colon, and the body
    builds to the letter. Three ways tried, none shipped.
  - **What the hold earns over a note.** To decide, bar first: a reader's list as a note by
    default, held when you ask for it, on fresh lists, with enough runs to see two in twelve.
    Your own list stays held: you have seen the code.
  - **When a reader pays.** Shown only for a weak body on asks without examples, in one codebase.
    To try: let it answer that the ask already fixes its outputs, and write only what must stay.
  - **A copy that cannot run the project.** A late `must stay` line and what changed are read
    from copies of the world; a copy is lent `node_modules`, but not build output (`target`) or a
    package installed in place. Run both features on such a project once before trusting them.
  - **A line that states no exact output,** and **the same model as its own reader**, which
    wrote a list wrong by a letter: a reader has to read better than the body.

## Next: a memory that pays

Memory is kept, grounded, recalled and used, and on work that already passes it has not been
shown to pay.

- **Carried from task to task** with no verify line, it moved no pass in sixty runs, and with
  Claude Haiku 5.5 the rounds cost 20% to 51% more dollars than the same tasks cold
  ([measured](archive/bench-2026-11.md#memory-carried-from-task-to-task)).
- **Built: deferred grounding.** A claim citing a test its own session wrote is held, and the next
  session's passing gate grounds it while that test stands unchanged ([memory](07-memory.md)).
  Before it, no claim could be grounded under a verify line that runs the whole suite.
- **Asked the same task three times with the tests kept**, memory took 94% of the calls of the
  same sessions without it, inside the 8% this setup moves by chance, and lost no pass; the second
  session, its notes held but not yet grounded, took 11% more
  ([measured](archive/bench-2026-11.md#memory-with-a-verify-line-and-a-kept-checkout)).
- **Told what was wrong, it learns when the harness holds the word.** Your correction held as a
  line of the ask's list: the named case right in 8 of 8, and 7 asks of 8 passed by the fourth
  attempt with the code starting over; with the code kept, memory and a fresh session pass alike
  ([measured](archive/bench-2026-11.md#memory-told-it-was-wrong)).

What comes next, in order:

- **A body that fails.** Haiku passes nearly every task here, so passes cannot move. The same
  kept-checkout screen with the small model, passes as the measure, three runs a task.
- **What a held note costs before it is grounded.** The second session pays for notes shown as
  unproven; to try: show a held note as held, not as one under review.
- **The same lesson, written by every session.** Thirty runs left 28 copies of one fact. To try:
  say at the hand-in which lessons are already kept, and count a repeat as the lesson seen again.
- **Your word on the board.** `/wrong` and `/keep` in the terminal app hold a correction; the
  board has no door for it yet.

## Then: a fold for long runs

When a run's context fills, Mikata today summarises the whole history, at most twice, and then
stops at a checkpoint. On one model that wall was the only cause of failure (3 of 13 runs). The plan
borrows the mechanism of *Model-Driven Incremental Hierarchical Compression* (Ran, 2026): fold only
the new stretch of the run, append it after the ask, keep every folded stretch restorable to a file.
First the harness folds; only then, if a screen says it pays, the body gets its own `fold` tool.

## Later: the split, wider

Today an ask is split only across folders at the root of the repository that each hold a project of
their own. Whether the same split pays inside one repository, across the packages of a workspace,
is not measured yet.

## Kept, not developed: the lab

Structured-coding and collective-coding stay usable and documented in [the lab](experimental/),
and frozen: no work and no bench runs on them until there is work where structure should clearly
win.

# The bench

What we measured, how, and what holds. Every number comes from runs on our bench, the bar written
down before the money was spent and the failures counted. Each screen is kept, with its setting,
in the [record of screens](#the-record-of-screens); the page as it told them one by one, until 28
November 2026, is [kept whole](archive/bench-2026-11.md).

## The base benches

Ten real fixes in [sqlglot](https://github.com/tobymao/sqlglot), a large Python SQL library. The
same small open model in every harness, `qwen3.5-35b-a3b`, through the same provider host. Each
task once per harness, twice a week apart, each harness at its version of the day, November 2026:

| Harness | 13 November | 20 November | Both | Per pass |
|---|---|---|---|---|
| **Mikata, light-coding** | 9 of 10 (main 19fa71d) | 7 of 10 (main b43cbdd) | **16 of 20** | **$0.50** |
| Maki | 8 of 10 (0.7.1) | 7 of 10 (0.7.3) | 15 of 20 | $0.91 |
| OpenCode | 7 of 10 (1.19.5) | 7 of 10 (1.19.6) | 14 of 20 | $0.87 |

Before the "done" list, on 12 November, Mikata passed 5 of 10 at $0.79 a pass.

The same three harnesses, each as released, on two more screens, each task once
([measured](archive/bench-2026-11.md#a-second-codebase)):

| Harness | Ten fixes in mathjs (JavaScript), the same small model | Per pass | The ten sqlglot fixes, a stronger model (Claude Haiku 5.5) | Per pass |
|---|---|---|---|---|
| **Mikata 1.1.0** | **8 of 10** | $0.26 | **10 of 10** | $0.031 |
| Maki 0.7.3 | 7 of 10 | $0.08 | 10 of 10 | $0.015 |
| OpenCode 1.19.6 | 6 of 10 | $0.55 | 10 of 10 | $0.030 |

The same twenty runs, charted (the table above is their table view):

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
    xyChart:
      backgroundColor: "#07050a"
      titleColor: "#f5eff7"
      xAxisLabelColor: "#b7a9bc"
      xAxisTitleColor: "#b7a9bc"
      xAxisTickColor: "#59405d"
      xAxisLineColor: "#59405d"
      yAxisLabelColor: "#b7a9bc"
      yAxisTitleColor: "#b7a9bc"
      yAxisTickColor: "#59405d"
      yAxisLineColor: "#59405d"
      plotColorPalette: "#ff168a, #cd7d00, #3986e4"
---
xychart-beta
    title "Ten single fixes, two days: passes of 20"
    x-axis ["Mikata", "Maki", "OpenCode"]
    y-axis "passes" 0 --> 20
    %% one series a harness, in its own colour; -1 leaves the others' bars undrawn
    bar [16, -1, -1]
    bar [-1, 15, -1]
    bar [-1, -1, 14]
```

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
    xyChart:
      backgroundColor: "#07050a"
      titleColor: "#f5eff7"
      xAxisLabelColor: "#b7a9bc"
      xAxisTitleColor: "#b7a9bc"
      xAxisTickColor: "#59405d"
      xAxisLineColor: "#59405d"
      yAxisLabelColor: "#b7a9bc"
      yAxisTitleColor: "#b7a9bc"
      yAxisTickColor: "#59405d"
      yAxisLineColor: "#59405d"
      plotColorPalette: "#ff168a, #cd7d00, #3986e4"
---
xychart-beta
    title "The same runs: dollars a pass"
    x-axis ["Mikata", "Maki", "OpenCode"]
    y-axis "dollars a pass" 0 --> 1
    %% one series a harness, in its own colour; -1 leaves the others' bars undrawn
    bar [0.5, -1, -1]
    bar [-1, 0.91, -1]
    bar [-1, -1, 0.87]
```

## In plain words

- **On passes the three harnesses are level,** on two codebases and with two models. By the bar
  written before each screen (ahead by three tasks of ten), no difference is shown, any of the
  four times.
- **On price there is no one answer.** With the small model on sqlglot a Mikata pass cost about
  half the others' ($0.50 against $0.91 and $0.87). On mathjs it cost half of OpenCode's and,
  with the plan on, three times Maki's; with the plan off, now the default, 1.18 times Maki's.
  With Claude Haiku 5.5 every harness passes every task, and Mikata costs what OpenCode does.
- **A count moves by one or two between runs** of one harness: Mikata passed 9, then 7. The
  ceiling on those ten tasks is the model's: what all three fail with the small model, all three
  pass with the stronger one.
- **Asks with examples pass twice as often** as the same asks in prose (4 of 4 against 4 of 8),
  in any harness. On the prose asks, three runs each, Mikata passed 6 of 12, OpenCode 5, Maki 3.
- **A list of what done means closed much of that gap on sqlglot, and cost passes on mathjs.**
  Written by a reader model from the ask alone, the sqlglot prose asks passed 10 of 12 on Mikata
  1.1.0 as released, against 6 without. The list is the gain, and any harness gets it: handed as
  a note, Mikata 11 of 12, OpenCode 8, Maki 8. Holding the list was not shown to add passes. On
  ten fresh mathjs prose asks, three runs each, 1.4.0 with a reader passed 17 of 30 against 22
  plain, at 2.7 times the dollars: the reader writes what must stay unchanged without seeing the
  code, and a line the change cannot keep (a conversion through a unit the fix redefines) failed
  runs whose code was right. With Haiku there is no gap to close (12 of 12 plain).
- **The releases since 1.0.0 cost less on new work, and pass as much.** On ten mathjs fixes laid
  for the test, which no harness change was made on, three runs each with the small model: 1.0.0
  passed 27 of 30, 1.4.0 25, main 27. Main cost 80% of 1.0.0's dollars a run and took 84% of its
  calls; 1.4.0, nearly the same harness, cost 92%, so a fifth off is the edge of what thirty runs
  can show. Nothing could be gained on passes: 1.0.0 already passed 27.
- **1.5.0 loses nothing we can see against 1.4.0.** Checked before it shipped, 112 runs, each version
  with its defaults: mathjs 28 of 30 each and sqlglot 11 of 16 against 12 with Claude Haiku 5.5,
  goldmark 10 of 10 each with DeepSeek V4 Flash. Dollars a run came out 118%, 101% and 115% of
  1.4.0's, which is chance: against one scripted model both builds send the same requests, run ids
  and durations aside. This many runs show only a loss of about 15 points or more.
- **Tests that start a process pool now run in the sandbox, and passes did not move.** Linux's
  shared memory was shut to every command, so sqlglot's optimizer tests could not start in 27 of 32
  runs. With it open to each command alone, on eight sqlglot fixes four times each with Claude Haiku
  5.5: 22 of 32 against 24, at 94% of the dollars. No gain shown, and no harm by the line set first.
- **The note of a filling context no longer ends the work.** At 75% of the context line the body was
  told to write down what is not durable, and took it for the end. On 19 saved moments where that
  note came (sqlglot, Claude Haiku 5.5), played again twice with each wording: with the old words 37
  of 38 runs ended within two calls, 28 answers calling the work unfinished or handing it over; with
  words that say first that the ask goes on, 6 ended so soon and none said so. 36 of 38 passed
  against 28, all eight on one task. The line set first was not met as written (it counted only
  answers given with no call at all), so this is a fix of what the note says, not a claim that
  Mikata passes more: the note came in 24 of 176 runs. Working on costs more: $0.022 after the note
  against $0.011.
- **Folding old output earlier has not paid yet.** Per call Mikata and Maki send the same
  (about 44,000 prompt tokens on mathjs with qwen, 91% of them cached); Maki takes fewer calls.
  A 40,000-token context line cut qwen's dollars to 69% on prose, but mostly through the note it
  brings at 75% of it ("the context is filling, write down what is not durable"), which made
  bodies stop early: Haiku answered within a call or two, unfinished (11 of 20 sqlglot fixes
  against 20 of 20). The same fold without the note saved qwen 9% (91%, within noise), its
  shorter prompts paid back in re-reads; keeping the newest reads whole saved nothing (98% and
  102%) and cost Haiku 25% more, its short runs paying to rewrite the cache.
- **With a mainstream body the harnesses are level.** On DeepSeek V4 Flash, three prose suites
  (sqlglot, mathjs, goldmark) twice a task: Mikata 43 of 48 at $0.073 a pass, OpenCode 44 at
  $0.077, Maki 39 at $0.092. Mikata's runs took twice Maki's time, the model's reasoning at the
  host's default; switched off (a host ignores an effort level), runs took 60% of the time and
  passed as many, but cost 31% more: the body wrote its thinking as text and took more calls.
- **Answering the body's questions first did not help the small model.** A stronger model asked
  up to two questions of each prose ask, and a stand-in for the asker answered them in words. qwen
  then passed 20 of 30 mathjs asks against 21 plain, and 7 of 10 goldmark asks against 8, at
  twice the dollars there. Its failures are clauses the ask states plainly (an empty sparse matrix
  returned "strictly deep-equal", "dense and sparse"), not ambiguities a question settles. So Mikata
  does not ask questions before the work.
- **The bare loop holds up with both bodies.** On a suite of eight recent sqlglot fixes, Mikata
  stripped to its four guards passed as many as its defaults with DeepSeek V4 Flash (9 of 16
  against 11 of 23), and with Claude Haiku 5.5 15 of 24 against 17, within the line set first,
  once the units it opens without are no longer said to the body as seven unexplained lines. The
  whole gap with Haiku is one task, which the defaults pass every time. It is the reference every
  unit is now measured against. With DeepSeek, Mikata takes 2.6 times Maki's time, bare or not:
  the calls are as many, but DeepSeek writes about three times more a call. Sending it its own
  earlier reasoning is not why (without it, it wrote more in three tasks of four).
- **A decision model cannot yet tell a run going nowhere.** TypeSafe's Jev, shown kept runs at 30,
  60 and 120 calls, ranked those that passed and those that failed no better than chance (0.52,
  0.53): no stop rule is built. Runs still going at 120 calls mostly passed (21 of 24).
- **The tests toolbox pays with Haiku, not yet with DeepSeek.** A `run_tests` tool reading the
  project's own way of running its tests passed 13 of 16 against 10 with Claude Haiku 5.5 on
  sqlglot and halved the test runs that fail before testing; on mathjs it held (19 of 20 against
  18). With DeepSeek V4 Flash it held passes (4 of 8 each) but cost 12% more a run, over the line
  set first, so it stays opt-in (`--profile tests`). Taking the four least-used tools out of the
  frame was not shown to help (20 of 24 against 16, the same dollars a pass).
- **The try toolbox cuts the scratch scripts that fail on their import.** With Claude Haiku 5.5
  on mathjs, a `try_it` tool running a snippet at the project's root, told the tests' import,
  took such failures from 0.40 a run to 0.10, used in 18 of 20 runs, passes level (18 of 20
  each) at 77% of the dollars. On sqlglot (Python) it halved them (0.56 a run against 1.12),
  passes held (11 of 16 against 12) at 92% of the dollars; the body used it in half its runs
  there. With DeepSeek it held passes (5 of 8 each) but was used in 2 runs of 8 at 111% of the
  dollars: DeepSeek already runs its snippets from the project's root. It stays opt-in
  (`--profile try`).
- **A check has to run its line's case.** Over 3,483 checks the bench's bodies handed in, 169
  printed their own answer or ran another case; the `check` tool now refuses both.
- **The list of what changed is worth reading.** In 18 of 26 failed prose runs a wrong value is
  in its twenty lines; pointing at one wrong line and asking again rescues 6 of 18, asking again
  without pointing none.
- **Memory is kept and grounded, and has not been shown to pay on work that passes.** Carried
  from task to task with no verify line, no pass moved and Haiku paid 20 to 51% more. With a
  verify line nothing could be grounded either: every claim cited a test its own session had
  just written. Deferred grounding now grounds such a claim at the next session's gate. Asked
  the same task three times with the tests kept, memory took 94% of the calls of the same
  sessions without it, inside the 8% this setup moves by chance, and lost no pass
  ([measured](archive/bench-2026-11.md#memory-with-a-verify-line-and-a-kept-checkout)).
- **Told what was wrong, memory learns when the harness holds the word.** Told as words, a body
  overrules the correction where the fix is hard (0 passes of 8). Held as a line it cannot
  rewrite, the named case is right in 8 of 8, and with memory keeping each word 7 of 8 asks
  passed by the fourth attempt, the code starting over each time. With the code kept, memory and
  a fresh session pass alike ([measured](archive/bench-2026-11.md#memory-told-it-was-wrong)).
- **Separate projects in one ask: one body a project.** Five whole repositories asked as one:
  one body fixed 2.5 of 5 on average; one body a project, at once, fixes 4.5 (5 and 4).
- **The other two modes have not paid.** The collective cost several times more for fewer
  passes; the chain did less than light-coding on work that fits one context, and at three
  times the price on five repositories at once. They are [experimental](experimental/modes.md).

## How a screen is run

- **The bar comes first.** Before a paid run, a note says what result would count as "the change
  pays", what would not, and when the run stops. The verdict is read against it, never adjusted
  after.
- **So does the prediction.** With the bar, the screen names the tasks the change should fix,
  read from the failures it is for; the verdict says of each whether it was fixed. A count that
  moves while the predicted tasks stay failed is a change that worked for another reason than the
  one given, and a change that fixes them only by luck is not leaned on. A change that should move
  no task, one for cost alone, says why instead.
- **The bar and its verdict are kept in one record.** `bench/screens.jsonl` holds every screen
  under the problem it was for: the change, why, the model, suite and build it ran with, the bar
  as a line of its own before the runs, the verdict as a line after
  ([the record of screens](#the-record-of-screens)).
- **One host.** Every call goes to the same provider host, so a slower or different deployment
  never passes for a harness difference.
- **Every row is kept:** the tree it left, its journal, its calls, and dollars as the provider
  billed them. A run that stops or crashes is counted, as a failure.
- **Hidden tests decide.** A task passes when the project's own tests for that fix pass and
  nothing that passed before fails. The harness never sees them.
- **Pre-flight.** Each arm's world opens a session with its config before any model call, so no
  run dies at its first call to a setting we got wrong.

## The record of screens

This page tells each screen where it was run, so a change's history is spread over it. Whoever
proposes the next change needs it by problem: what was already tried for this fault, with which
model, on which codebase, and what came of it. So every screen is also a row of
`bench/screens.jsonl`, under the problem it was for. A change's way through the record:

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
    wrappingWidth: 240
---
flowchart TD
    subgraph MIKATA_BG[" "]
      direction TB
      REC[("the record<br/>bench/screens.jsonl")] -->|"show: what was tried,<br/>with which model,<br/>and what came of it"| P("whoever proposes<br/>the next change")
      P -->|"cites its problem,<br/>or names a new one"| BAR("the bar<br/>a line of its own")
      BAR -->|"committed before<br/>any paid run"| RUN("the runs<br/>model · suite · build")
      RUN --> V(["the verdict<br/>met, missed or in part"])
      V -->|"a line after the bar,<br/>a miss recorded<br/>as a pass is"| REC
    end
    classDef store fill:#ff655c,stroke:#ff655c,stroke-width:1.5px,color:#1a0a0a
    class REC store
    classDef you fill:#ffb020,stroke:#ffb020,stroke-width:2px,color:#1a1205
    class P you
    classDef core fill:#ff168a,stroke:#ff168a,stroke-width:2px,color:#07050a
    class BAR core
    classDef step fill:#3d2b40,stroke:#3d2b40,stroke-width:1.5px,color:#f5eff7
    class RUN step
    classDef gate fill:#b6f542,stroke:#b6f542,stroke-width:2px,color:#203008
    class V gate
    style MIKATA_BG fill:#07050a,stroke:#3d2b40,color:#07050a
```

```sh
python3 bench/screens.py show                             # the whole record, as text
python3 bench/screens.py show --problem prose-misreading  # one problem
python3 bench/screens.py show --model haiku               # what was measured with one body
python3 bench/screens.py problem <id> "<what goes wrong, said as a cause>"
python3 bench/screens.py bar <id> --problem <id> --what … --why … --bar … --model … --suite … --build …
python3 bench/screens.py verdict <id> --observed … --met yes|no|partly --decision …
python3 bench/screens.py check                            # part of `just bench`
```

- **A problem is a cause, not a remedy:** "an ask without examples is misread", never "add a
  reader". A change is filed under the problem it is for, or under a new one when none explains
  the failure.
- **The bar is a line of its own, written and committed before a paid run;** the verdict is
  another line, after it. Neither is edited: a row found wrong is withdrawn by a new line, two
  problems found to be one are merged by one, and `check --since <commit>` holds the file to
  having only grown. Two branches that both add rows keep both when they meet (`merge=union`,
  in `.gitattributes`).
- **A miss is recorded as a pass is,** with what became of the change: shipped, a switch away,
  not shipped, removed, kept as it was, or still open.
- **A verdict holds for its setting.** The plan passed 8 of 10 against 5 on the build of 13
  November and earned no pass on any later screen, with either body, on either codebase; a reader
  took the small model from 6 of 12 to 10 and had nothing to add to a stronger body. Each row
  says its model, suite and build, and a change is screened again before it is leaned on with
  another.
- **Before proposing a change, read the problem it is for.** Start from what was tried, and try
  again what missed only when something new says why it would work now.

One problem as the record tells it, each screen with its setting
(`python3 bench/screens.py show --problem done-one-check-short`): the plan was earned with one
model on one codebase, and screened again with another body and on a second codebase before it
was leaned on there.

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
    wrappingWidth: 420
---
flowchart TD
    subgraph MIKATA_BG[" "]
      direction TB
      PR(["done-one-check-short<br/>a body answers done one check short"]) --> S1("the plan: a Done when list, run before answering<br/>the small model · sqlglot · 13 November")
      S1 -->|"8 of 10, against 5 without"| D1("shipped, on by default")
      D1 --> S2("the plan switched off<br/>Claude Haiku 5.5 · sqlglot · 24 November")
      S2 -->|"10 of 10 each,<br/>208 calls against 370"| S3("the plan as the default<br/>both bodies · sqlglot · 25 November")
      S3 -->|"qwen 3 of 12, 5 with none;<br/>Haiku 18 of 18 each"| S4("the plan on a second codebase<br/>qwen · mathjs · 845e493")
      S4 -->|"17 of 20 each,<br/>22% more dollars a pass"| D2("off by default,<br/>a profile away")
    end
    classDef bad fill:#ff5575,stroke:#ff5575,stroke-width:1.5px,color:#1a0509
    class PR bad
    classDef step fill:#3d2b40,stroke:#3d2b40,stroke-width:1.5px,color:#f5eff7
    class S1,S2,S3,S4 step
    classDef good fill:#b6f542,stroke:#b6f542,stroke-width:2px,color:#203008
    class D1 good
    classDef outside fill:#59405d,stroke:#59405d,stroke-width:1.5px,color:#f5eff7
    class D2 outside
    style MIKATA_BG fill:#07050a,stroke:#3d2b40,color:#07050a
```

The first rows were read back from this book (`backfilled`): 39 screens under six problems, the
light-coding screens of November, each with the page it was read from and the words it rests on
(`check --quotes` finds every one in its page). The lab's screens and the comparisons between
harnesses are not in it.

The shape is that of Self-Improvement Memory (Yu et al., 2026,
[arXiv 2611.18856](https://arxiv.org/abs/2611.18856)): a memory for whoever improves a harness,
grouped by problem, each attempt with its reason, its prediction made before the evaluation, its
outcome and its setting. There, a harness carried to another model or benchmark was improved
further with that history than with the harness alone (2.36 points of 100 on a coding benchmark,
over ten paired runs), and the problems' names without their attempts helped in some settings and
hurt in others. None of that is measured here: the record is kept because this book's own
history asks for it, not because a screen showed it pays.

Its prediction is kept too. In that work, each attempt names the tasks it should fix before the
evaluation, and the outcome is checked against the names. The 39 rows read back from this book
carry none, because no screen here wrote one; from 28 November `check` refuses a new screen with
neither its predicted tasks nor why it can name none, and a verdict that does not say what came
of each. `show` gives each screen its count of predictions right and the tasks it fixed that
nobody named.

## The modes and the limits

### The modes against each other

Each mode against light-coding, on the same tasks, same model and host. Structured-coding counts
only runs made after the fix its screen called for; a run that hit a since-fixed failure measured
the failure, not the mode:

| Work | Light-coding | Structured-coding | Collective-coding |
|---|---|---|---|
| Multi-part fixes (composite) | 3 of 8, $0.62 | not run since the work board and the gate fix | 1 of 4, $2.02 |
| Two-part fix, after the chain's fixes | pass, 6 min, $0.32 | half done at the 45-minute clock, $1.99 | — |
| Thirty small projects, after the tool fixes | 30 of 30, $0.10 | 28 of 30, 7.5 min, $0.33 | — |
| Five whole repositories, handed out by domain | 2.5 of 5 on average, 12 min, $0.75 (3.5 with 400 steps, about $1) | 3.3 of 5 on average (3, 4, 3), 17 to 40 min, $2.36 a run | — |
| Five whole repositories, light-coding one body a project | 4.5 of 5 on average (5, 4), 19 min, $1.72 a run | — | — |
| One change across two sides (the `pair` suite), qwen on Parasail, 8 runs a mode | 8 of 8, $0.26 | 8 of 8, $0.64; with `requirements` 8 of 8, $0.62 | 6 of 8, $0.65; with `retry_brief` 8 of 8, $0.46 |
| Two sqlglot fixes, their stated cases listed (`composite-cases`), qwen on Parasail | 0 of 2, $1.57 a run | 0 of 3, $5.96 a run; with `requirements` 0 of 3, $6.27; with `retry_brief` 0 of 2, $5.51 | 0 of 2, $4.22 a run; with the first `retry_brief` 0 of 1, $1.97 |

**The lab pilot, 21 December 2026.** The two lab units, each against its own mode with the unit
off and against light-coding, on the bench's `pair` suite: one change across a Rust service and a
TypeScript client (request IDs that keep their zeroes, milliseconds, an absent field told from a
null) and a control of two unrelated fixes, each task twice, 40 sessions for $2.64. Every mode
solved nearly everything, light-coding at two fifths of the chain's price. The chain made no false
completion with the `requirements` unit off, so the unit had none to catch: its bar was missed, no
difference either way. No collective member was sent the same order twice with `retry_brief` on, so
the brief never fired: C1's 8 of 8 against C0's 6 of 8 is the runs', not the unit's, and its bar
is not settled. One miss no unit could catch: an ID longer than 64 bits, which the ask allows in
prose and no `Done when` line tests, refused by a service still parsing a number (once in C0). Both
units stay off. A screen that can show them needs work where the chain and the collective fail and
send members back.

**The second lab pilot, 22 December 2026.** The same units on harder work: 13 sessions, $61, and no
mode passed the hidden tests once. It stopped short of six sessions an arm, so no arm is told from
another; what was counted inside the sessions is. `retry_brief`, rebuilt after its first build could
not fire: of the bodies sent back with a brief, 5 of 17 then ended clean (29%); without one, 18 of
65 (28%). Its bar was 55%. `requirements` refused no answer. The failure it is for was seen twice
where it was off (an answer over a listed case that failed: once in the chain, once in the
collective) and not in its three sessions. Most of the trouble was past its reach: of ten false
completions, eight held every listed case and failed a hidden one. One answer, handed down to the
Elf, skipped its check; that is fixed.

The bench's own reports name the modes `solo`, `hierarchy` and `collective`, the names they had
when they ran. Why they lose, and what we are building next, is on
[experimental modes](experimental/modes.md).

### What the numbers do not say

- **One model, mostly.** Most screens ran on one small open model. A stronger model passes more
  of these tasks from scratch, in any harness; the gaps here are what a harness adds to a model
  that needs help. Where we gave Mikata a stronger body (Claude Haiku 5.5), the prose asks the
  small model passes half the time passed 12 of 12 with no help, for two cents a run, and the
  reader had nothing left to add ([measured](archive/bench-2026-11.md#the-list-held)); and on the ten single fixes all
  three harnesses passed everything ([measured](archive/bench-2026-11.md#a-second-body)).
- **One kind of work.** Fixes in two libraries with tests, one in Python and one in JavaScript.
  We have not measured front-end work, infrastructure, or code with no tests.
- **Small counts.** Ten tasks, run once or twice. We say "ahead" only where the gap is larger than
  what the same harness varies between two runs. A price per pass held between two screens of
  the same tasks and model; it did not hold across codebases or models, and we no longer quote
  one as the harness's own.

## Every screen

Each screen, its bar, its setting and its verdict: `python3 bench/screens.py show`, or
`--problem <id>` for one fault and what was tried for it ([the record](#the-record-of-screens)).
The bench itself, its suites and the base benches' rows are in
[Kaginari/bench](https://github.com/Kaginari/bench). The page as it told each screen, until 28
November 2026: [the bench, as it stood](archive/bench-2026-11.md).

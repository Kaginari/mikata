# The bench

What we measured, how, and what it changed. Every number on this page comes from runs on our
bench, with the bar written down before the money was spent, the failures included.

## In one picture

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
([measured](#a-second-codebase)):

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

- **On passes the three harnesses are level: on two codebases, and with two models.** Same
  model, same tasks, same host: the harness is the only difference. By the bar written before
  each screen (ahead at three tasks of ten) no difference is shown, any of the four times.
- **On price there is no one answer, and Mikata is not always the cheapest.** On sqlglot with
  the small model a pass cost Mikata a little over half what it cost the others, over the two
  screens ($0.50 against $0.91 and $0.87). On mathjs,
  whose fixes are smaller, it cost half of OpenCode's and three times Maki's. With a stronger
  model every harness passes every task, and Mikata's pass costs what OpenCode's does and twice
  Maki's. Mikata's plan, writing down what done means and checking each line, took those calls;
  measured again with it off (now the default), a mathjs pass cost 1.18 times Maki's and Mikata
  passed 17 of 20 to Maki's 15 ([the plan, measured again](#the-plan-measured-again)).
- **The ceiling on those ten tasks was the model's.** The two tasks all three harnesses failed
  with the small model pass in all three with the stronger one.
- **A count moves by one or two between runs.** Mikata passed 9, then 7. Two tasks fail for all
  three harnesses on the second screen, and the step limit is not why: the others took more
  calls on them and failed too.
- **What moved us from 5 to 9 is one habit:** write down what "done" means before any code, and
  check every line of it before answering. The earlier build answered "done" one check short;
  where OpenCode passed and it did not, OpenCode had re-run the tests after its last edit. That
  was the build of 13 November; on later builds the habit earned no pass and it is off by
  default, a switch away ([the plan, measured again](#the-plan-measured-again)).
- **Asks with examples pass twice as often.** The same four tasks: 4 of 4 with the ask's examples
  and expected output, 4 of 8 as one paragraph of prose, at the same price. Without examples the
  model checks against its own reading, and a wrong reading passes its own checks. That is the
  model's, in any harness: on those prose asks, three runs each, Mikata passed 6 of 12, OpenCode
  5, Maki 3, and on one ask all eight failures of the three break the same line.
- **A list of what done means closes that gap where we measured it.** The lines say what must
  come out and what must stay. As the product ships it, a reader named and nothing added to the
  ask, the four prose asks passed **10 of 12 on Mikata 1.1.0 as released, against 6 of 12
  without a reader** (12 of 12 on the screen before it, which mixed two builds). Three of the
  four asks pass every time. The fourth turns on the letters the reader happens to write: with a
  list that spells the unit in capitals, as the code prints it, 6 of 6; in small letters, 4 of
  7. Not closed either: a body can hand in a check that only prints the expected words, which
  the pass now names beside its "verified" ([measured](#the-list-held)).
- **The list is the gain, and any harness gets it. Holding the list is not shown to add.** The
  same twelve lists, handed to each harness as a note after the ask and held by nothing: Mikata
  **11 of 12**, OpenCode **8**, Maki **8**, where they passed 6, 5 and 3 without. So the 10 of 12
  above against the others' 5 and 3 was a harness with a second model's help beside two with
  none. Held by Mikata the same lists pass 10, for 42% more dollars a run than as a note. An
  earlier, smaller screen had said the hold was what mattered (a note 2 of 6, the same lines
  held 6 of 6); that note stood before the ask, in other words, on an earlier build. What the
  hold still gives is a pass that names what verified it, and what must stay read from the code
  itself. Neither changed a pass here ([measured](#the-list-held)).
- **On a second codebase the list is not shown to pay at all.** Four prose asks in mathjs: 8 of
  12 plain, 8 with a reader's lists as a note, 10 with them held. Held, a run costs twice a
  plain one, and two of its ten passes did not land: the code was right and the gate failed,
  once on the reader's own wrong lines ([measured](#a-second-codebase)).
- **A stronger body does not need the list on these asks.** With Claude Haiku 5.5 as the body
  the same four prose asks passed 12 of 12 plain, for two cents a run. A reader added nothing,
  doubled the price, and one run in twelve fixed the code and failed its gate on a wrong line of
  the reader's ([measured](#the-list-held)).
- **A reader is for an ask without examples.** On the ten single fixes, whose asks carry their
  examples, 1.1.0 with a reader passed 7 of the 9 tasks run, where plain passes 7 of the same
  nine: one task won, one lost to a wrong line of the reader, at a third more a run. Against
  OpenCode and Maki that screen stays level ([measured](#the-list-held)).
- **The list of what changed is worth reading.** On those prose asks a wrong value is in its
  twenty lines in 18 of 26 failed runs, and one run in four that passes its tests shows a break
  the tests missed. Point at one wrong line and ask again: the work passes 6 times in 18. Ask
  again without pointing: never ([measured](#what-changed-measured)).
- **Memory is kept, carried and recalled, and has not paid yet.** One memory carried through
  ten tasks three times over, with two models: no pass gained or lost in sixty runs, no saving
  by the bar written first, and with the stronger model the rounds cost 20% to 51% more
  dollars than the same tasks cold. For that model memory had been empty all along, by a fault
  now fixed. All of it measured without a verify line, which is where the design's own proof comes
  from ([measured](#memory-carried-from-task-to-task)).
- **Told what was wrong, memory learns, when the harness holds what it was told.** On eight asks
  the small model fails, a human says one wrong case after each attempt. Told as words, by
  memory or in the ask, every run takes the case up and, where the fix is hard, five of six then
  rewrite their own line and answer "done": 0 passes of 8 either way. Held by the harness, a
  line the model cannot rewrite, the named case is right in 8 of 8. And with memory keeping each
  word as a held line, 7 of the 8 asks passed by the fourth attempt, **with the code starting
  over at every attempt**. Run again with the code kept, as a real tree keeps it, memory and a
  fresh session told the newest word passed the same, 2 of 7 each. What memory does: over 18
  more runs, no answer it gave had broken a case the human named before (one run broke it
  mid-work and never answered), where a session without it answered with it broken in 4, all on
  the hard ask; and it left about half as many hidden cases wrong. By the bars written first:
  four missed, two missed by one, two met ([measured](#memory-told-it-was-wrong)).
- **Separate projects in one ask: one body a project.** Five whole repositories asked as one: one
  light-coding body fixed 2.5 of 5 on average, 3.5 given 400 steps. Light-coding now runs one body
  a project, at once, each in its own folder: 5 and 4 of 5, about 19 minutes and $1.72 a run.
- **The other two modes have not paid yet.** The collective cost several times more for fewer
  passes. The chain, counted only after the fix each screen called for, did less than
  light-coding on work that fits one context, and on five whole repositories at once a little
  more than light-coding as shipped, less than one body given more steps, at three times the
  price; light-coding's split by project beat it. They are
  [experimental](experimental/modes.md), and the page says why.

## Technical detail

### How a screen is run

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

### The record of screens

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

### Light-coding, screen by screen

| Screen | What changed | Result |
|---|---|---|
| Ten single fixes, 13 November | the build of the day against Maki and OpenCode | 9 of 10, $0.43 a pass |
| Five of those fixes, twice each | the end gate runs the project's tests; then the "done" list too | 5 of 10, then **8 of 10**, cheaper |
| Thirty small projects in one ask | one repository, thirty folders, one problem each | **30 of 30**, twice, about 3.5 minutes and $0.10 |
| Four fixes, asked as prose | no examples, no expected output | 4 of 8 (4 of 4 with examples) |
| Five whole repositories in one ask | one sqlglot copy per folder, more than 200 steps of work | 3 and 2 of 5 as shipped, about 12 minutes, $0.75; 4 and 3 of 5 with 400 steps |
| Ten single fixes again, 20 November | each harness at its version of the day | 7 of 10 each; $0.59 a pass, against $0.84 and $1.06 |
| Four fixes as prose, three harnesses | three runs each, nobody told how to run the tests | 6 of 12, against 5 and 3; $0.59 a pass, against $1.10 and $1.17 |
| The two prose asks that fail nearly always | a `Done when` list in the ask, held by the harness | **6 of 6**, with two lists (plain: 1 of 6) |
| Four fixes as prose, a reader named, two builds | the build as it ships writes the list itself: one call to a stronger model, shown the ask alone | **12 of 12** (plain: 6 of 12); $0.31 a pass, against $0.59 |
| The same twelve, on 1.1.0 as released | the published archive's own binaries, every run counted | **10 of 12** (plain: 6 of 12); $0.45 a pass, against $0.59 |
| Ten single fixes, 1.1.0 with a reader named | each task once; one task not run under the cap | 7 of 9 (plain on the same nine: 7 of 9); $0.59 a pass, against $0.44 |
| The plan, none and a lighter one, two bodies (stage 13) | sqlglot; qwen on four prose asks three times, Claude Haiku 5.5 on fixes and prose twice | qwen: the plan 3 of 12, none **5**, the lighter one 4; Haiku 18 of 18 each, none at 85% of the plan's calls |
| The plan, none, a todo, Maki and OpenCode on mathjs (stage 14) | twenty fixes an arm, qwen, one build (845e493) | none **17 of 20**, the plan 17, the todo 17, Maki 15, OpenCode 16; $0.177 a pass with none, $0.215 with the plan, $0.150 for Maki, $0.285 for OpenCode |

On the largest work the single body never filled its context: no run was compacted. It ran out of
steps, not memory, and with more steps it finished on its own.

### What did not help

Measured, and left out of the product:

| Tried | Result |
|---|---|
| Four process lines in the prompt (find the tests, write your own list, see the bug fail first, change only what is asked) | 2 of 8 on prose asks, against 4 of 8 |
| One line: "run what must not change before any change" | 3 of 9 on prose asks |
| Statement rows: a script of the ask's claims, run after every write, saying which ones the change broke | 1 of 6, same as without |
| Raising the step and context limits on small work | 27 and 28 of 30, against 30 and 30: more room, less checking |
| Three runs of one prose ask and a picker (replayed from 25 kept runs, no model call) | at best 0.60 with a perfect picker, 0.50 picking by agreement, against 0.43 for one run, at three times the price |
| A model settling the cases where those runs disagree | right 67% and 63% of the time (two models), where we asked for 80% |
| A second reading: each answer a run's own commands print differently after its work, judged against the ask by a model | 8 and 9 of 16 failed runs caught, where we asked for 10; 1 to 3% false alarms |
| The body's own "done" list, its wrong lines corrected by a stand-in for you before the work | 1 of 6 (approved as it was: 0 of 3) |
| A stronger model's cases, from the ask alone, handed to the body as a note | 2 of 6, against 1 of 6 |
| The body's own model's cases, written in a call of its own, as a note | 0 of 3 |
| A sentence at the hand-in naming the word a list writes in other letters than the code prints | 3 of 6, against 4 of 6 without it |
| A landing failed once for the list's letters, with a way out offered | 2 of 6: the way out taken 5 times in 5 |
| The same, no way out offered | 4 of 6 where we asked 5: the code's letters back 4 times in 4 |

A prompt sentence does not fix a misreading. The failures that remain are the model deciding a
case should change when the ask says it must stay.

**Nor does a sentence fix the reader's letters.** The last three rows are three tries, in one
evening, against the largest loss a reader has cost: a list that writes a unit in small letters
where the code prints capitals, and a body that builds the code to the list. Each try had its
bar first; two lists that had failed on the release, held again, three rounds each.

- **Told at the hand-in,** word by word (`day` where the code prints `DAY`, letter case is set
  aside, keep the code's): every run was told, none followed. One wrote down why it lowercased
  the unit: "DuckDB convention".
- **A landing failed for it,** once, in words that said "unless the ask itself asks for other
  letters" and that the landing would stand if left: the body began to put the capitals back,
  took the list for the ask, and left them, five times in five.
- **The same failure with no way out in it:** the capitals came back four times in four, and no
  tree ended in the list's letters, where 13 of 18 had. It passed 4 of 6, one short of the bar,
  and the two it lost were not the letters. By the bar it does not ship, and the tries end here.

What is kept is about words. This body does not follow a sentence. It does what a failed landing
asks. And it takes any way out the failure offers.

**Nor does a second head of the same kind.** The rows on a picker, on a model settling cases and
on a second reading are one study, on the kept runs of the four prose asks. By code alone, a failed run's own commands show its mistake in 14 of 16
runs, once their output on the starting code is set beside their output on the finished work. But
a model asked to judge that list reads the ask as the coder did: it catches a stated limit the
work crossed (57% to 67% of such cases) and takes a wrong new value for the right one (29 and 23
times in 32). Another model reads a little better than the same one, at a fifteenth of the price,
and not enough. What the ask leaves out, no reader puts back; with its examples the same four
asks passed 15 of 16. So that list is now shown to the one reader who can judge it, you
([the loop](02-loop.md#what-changed-by-its-own-checks)), and it was measured next.

### What changed, measured

The list of what changed moves no pass rate: it is for you. So it was measured two ways.

**Is the mistake in what you are shown?** The code replayed with no model call over 42 kept runs
of the four prose asks, every check of each run again on the finished work, the starting code,
the upstream fix and three runs that passed. A wrong value is a new line the fix does not print
in its place, that is not the same line with the body's own mark flipped, and that holds
something to judge. 26 of the runs failed their hidden tests, 16 passed.

| A wrong value is | failed runs (26) | passed runs (16) |
|---|---|---|
| somewhere in the newest 12 checks that differ | 22 | 7 |
| in the twenty lines, as first built | 14 | 4 |
| in the twenty lines, a value before a mark | **18** | 4 |
| and the checks that run only on the finished work, shown after | **18** | 5 |

Where a body grades itself (`FAIL` turned `PASS`, "All tests passed!"), those lines took the list
and the value that gives the mistake away sat just past the twentieth line: so a value comes
first. Nothing else by code helped. Each kind of change once, the rarest first, the checks taking
turns, one line above instead of two, 24 checks, every check, 30 lines: tuned on the 25 older
runs, and the rule taken there gained nothing on the 17 newer ones. On 44 more runs that no rule
was chosen on, the order taken shows a wrong value in 11 of 36 failed runs against 9. The first
build also broke its own limit, 59 lines in one run; a place is now cut.

**The passed runs it flags are mostly right to be flagged.** In four of the five, every reference
refuses the line: a MySQL `ALTER TABLE` with several actions that parsed before and is an opaque
command now, `excluding` as a column no longer written in a named window, a slice with a step
rewritten, a node of another type than the ask named. The hidden tests cover none of them. One
run in four that passes its tests holds a departure only this list shows.

**Does Mikata repair what you point at?** No bench here has a human, so it was given a stand-in
that knows what was wanted and speaks only through what the list shows: the first wrong line,
word for word, and what it should be. In the trees of the 18 failed runs whose list shows a
wrong value, one fresh run each:

| | passes | the line pointed at now right |
|---|---|---|
| the stand-in points at one line | **6 of 18** | 12 of 18 |
| told only that an earlier attempt left its work | **0 of 18** | 0 of 18 |

The bar written first asked 9 of 18, and 7 more than the control: **missed**. The pointer works
on the line, two times in three, and never happens without it: fourteen of the control's
eighteen runs fail exactly where the first run did. But half the repairs do not finish the work.
One wrong line is seldom the whole mistake, and on the interval ask three runs made the pointed
case right by giving up the case the ask was about. Pointing at every wrong line and saying the
rest stays did no better (2 of 8, where one line gave 3).

So the list does what it is for: you see a wrong answer before you use it, in 18 of 26 failed
runs here, and in one passed run in four you see what the tests missed. Whether Mikata then puts
it right in one more ask is the model's to do, one time in three. $6.63, and nothing of it
changed what the body is told.

### The list held

Eight steps, each with its bar written first. The first three are on the two prose asks that
fail nearly always (one of them had passed once in the twenty-one kept runs of three harnesses);
the fourth is the product as it ships, on all four; the fifth is the same twelve again on the
release itself; the sixth is the release with a reader on the asks that carry their examples; the
seventh hands the release's own lists to every harness as a note; the eighth gives the release a
stronger body.

**The body's own list, corrected.** Every failed run's first "done" list held wrong lines. A
stand-in for you corrected each wrong line before the work, by what the upstream fix does: 1 of
6. Read by code, five of the six runs took every correction, and failed on an input their list
did not hold: no list had the case that tells the rule from its nearest misreading. A body builds
to the cases it holds, faithfully. The gap is in which cases those are.

**Someone else's cases, as a note.** A model asked only for the cases, shown the ask alone:

| Who wrote the cases | Lines right by the upstream fix | Given to the body as a note |
|---|---|---|
| a stronger model (Claude Sonnet 5.5), one call, 1 to 3 cents | every line, two prompts, four asks | 2 of 6 |
| the body's own model, in a call of its own | one list wrong by a letter | 0 of 3: all three built to the wrong letter |

In all six runs every line that says what must come out is right on the finished tree: 39 of 39.
Two of the four failures broke lines the note said must stay. One read "must stay as it is today"
as "must come out as it went in", wrote that down as the expected output, saw it fail on the
untouched code, and changed the code until it passed. Neither ran such a line on the code before
changing it, though the note asked for that. The other two failed on inputs no line held.

**The same lines, held** ([the loop](02-loop.md#a-done-when-list-in-the-ask)). The harness reads
each line that must stay from the code as the ask found it, tells the body what it prints today,
and runs every line again when the answer lands:

| | Passes | A run |
|---|---|---|
| plain light-coding | 1 of 6 | $0.26, 90 calls |
| the lines as a note | 2 of 6 | $0.29, 94 calls |
| **the same lines, held** | **6 of 6** | $0.30, 100 calls |
| **the lines of the reader as the product asks it, held** | **6 of 6** | $0.39, 113 calls |

The bar asked 4 of 6 for each, and the gate seen failing a landing for a line that must stay.
All met. What the runs show beyond the count:

- **It works mostly by coming first.** In all twelve runs every line's check was in the
  harness's hands before the code changed, in ten of them after one write had been refused. Ten
  of the twelve first landings passed. No run broke a line after the harness had read it and
  said what it prints today.
- **The misreading was tried again, and stopped.** One body saw its work had changed what a line
  that must stay prints, and handed the line in again with the new output as what it "gives".
  Refused, twice: what a line prints today is not the body's to say. The gate failed its landing;
  it found the real cause, a check command that tested another case than its line, and passed.
- **One run of the twelve never answered.** Same trap, and the body did not find the command in
  its 200 steps. Its tree passes the hidden tests; you would have had no answer, and the line
  and its two outputs on your screen.

**The build as it ships, a reader named, all four prose asks.** Every run until here got a list we
had read first, and the counted runs were of a commit older than the release. So the release was
screened as you would get it: `models.reader` set, nothing added to the ask, a fresh list from
the reader in every run, three runs an ask.

| | 01 interval | 02 partition | 03 alter | 04 slice | All | A pass |
|---|---|---|---|---|---|---|
| plain light-coding | 0 of 3 | 2 of 3 | 3 of 3 | 1 of 3 | 6 of 12 | $0.59 |
| **a reader named** | **3 of 3** | **3 of 3** | **3 of 3** | **3 of 3** | **12 of 12** | $0.31 |

The bar asked 4 of 6 on the two asks that fail, 4 of 6 on the two that pass, since a list must
not cost what already works, and no fault of the harness. The first two are met. The third found
a fault, and reading the runs after the count found a limit.

- **The fault: right checks were refused, and the refusals stopped the run.** A reader left to
  itself names an output as the expression alone (`SLICE(x, 2, 3)`); a body's check prints the
  whole statement (`SELECT SLICE(x, 2, 3)`). The rule asked that the line hold the output given,
  and refused it, ten times a run. Each refusal counted as a failed act, five to a turn, before
  any write may land, and [the guts](02-loop.md#stress-in-four-instruments) stopped both runs of
  the slice ask at their 37th call with nothing done. The lists of the earlier steps stated whole
  statements, so nothing was refused there. Fixed before anything was tagged: an output that
  holds the one the line names is taken, word by word, and a check the harness corrects is an
  answer, not a failed act. The two stopped runs' own calls, replayed through the fix with no
  model call: 5 and 6 refused, each rightly, where 10 and 10 were.
- **So the table is of two builds.** By a rule written before the runs it decided, a run of the
  first build counts when it passed (the fault refuses and stops, it cannot help), and a run it
  stopped is run again on the fix, once. Six counted runs are of the first build (asks 01, 02
  and 03, two each) and six of the fix (the slice ask's three, and the third run of each other
  ask). On the fix every run answered. A clean twelve on the fix was not bought.
- **A list did not cost what already passed,** nor more money: 6 of 6 on the two asks that pass
  without one (plain: 5 of 6), and $0.31 a run with the reader's call in it, against $0.30. The
  reader wrote 12 to 28 lines a run for 1 to 3 cents. The checks cost calls before the work (100
  a run at the median, against 94) and save them after.
- **The limit: a check that only prints the words.** In three of the fourteen runs the body
  handed in commands that never run the code: `python3 -c "print('SLICE(x, 2, 3)')"`, and in one
  run an `echo` for each of its 28 lines. The harness took them, answered "It prints that now",
  and the gate said the list had verified the landing. All three pass the hidden tests, so the
  count stands; in those runs the harness held nothing of what must come out. One body did it
  after three honest checks of a line were refused, one after its first real check printed the
  old output, one as its first move when a write was made to wait. None of the fourteen runs of
  the step before did it.
- **What the pass says now.** The harness cannot tell a command that prints the words from a
  case that was right before the work: both give the output on the code as the ask found it. So
  it refuses nothing and names the lines: `verified by the reader's Done when list (28 lines; D1
  to D20 already gave their output on the code you gave it)`. By that rule the twelve passes
  name a line in seven runs, 47 of their 89 lines that must give: the 29 print-only checks, and
  18 that ran the code and printed the same before the work. Most of those print a statement
  back as it went in, which the parser did while it still took the statement for an opaque
  command: a true output, and no sign of the change the line was written for. Nothing a body is
  told has changed, so the twelve runs still describe the build that ships.

**The release itself, the same twelve.** The table above mixes two builds. After 1.1.0 was
published the twelve were run again on the published archive's own binaries, every run counted
and none done again.

| | 01 interval | 02 partition | 03 alter | 04 slice | All | A pass |
|---|---|---|---|---|---|---|
| plain light-coding | 0 of 3 | 2 of 3 | 3 of 3 | 1 of 3 | 6 of 12 | $0.59 |
| a reader named, two builds | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 | 12 of 12 | $0.31 |
| **a reader named, 1.1.0 as released** | **1 of 3** | **3 of 3** | **3 of 3** | **3 of 3** | **10 of 12** | $0.45 |

The same bar, met, its first part with nothing to spare: the two asks that fail without a list
pass 4 of 6. No fault of the harness in the two runs that failed. **The count to quote for the
release is 10 of 12;** the first screen's 12 was the luckier draw on one ask.

- **Both failures are the interval ask, and both are the reader's letters.** The ask is prose
  with no example in it, so the reader invents its inputs, and twice it wrote the unit in small
  letters (`'1.5 day'`) where the code, and the upstream fix, print capitals. The harness takes
  either: a stated output holds with letter case set aside. The body made the code print small
  letters all the same. One run answered and fails a hidden test by those letters. The other
  spent its 200 steps on them and never answered. Over every run of this ask that had a list:
  **a list in capitals, 6 of 6; a list in small letters, 4 of 7.**
- **No pass was held by a check that only prints the words,** where the first screen had 3 of
  12. Two runs handed such checks in. One began with an `echo` for each of its 25 lines; each
  printed its line's whole sentence, not the output it had stated, so the gate failed the
  landing, and the body handed in 25 real checks and passed. Over both screens 5 runs of 26
  tried one.
- **The pass names what its rule says,** in all 11 runs that landed one: a line in 5 of the 10
  passes, 21 lines, each a command that runs the code and printed the same before the work.
- **A line that states no exact output can still get a real check.** The body's own wording of
  such a line was refused 37 times in four runs. In three of them it then wrote a command that
  prints the line's own words only when the tree has that shape.
- **Dollars.** $0.37 a run with the reader's call in it, against $0.30 plain; a pass $0.45,
  against $0.59. The run that took all its steps cost $0.86 alone.

**Asks that carry their examples: the ten single fixes.** The reader had only been measured on
prose. So 1.1.0 was run with a reader on the ten single fixes, each task once. Between two plain
screens that count moved from 9 to 7, so the bar was the one used between harnesses, three tasks
of ten: a cost at 4 or fewer, a gain only at 10.

| | Passes | Fails |
|---|---|---|
| Mikata plain, 13 November | 9 of 10 | 06 |
| Mikata plain, 20 November | 7 of 10 | 06, 07, 10 |
| **Mikata 1.1.0, a reader named** | **7 of 9** | 09, 10 (06 not run) |
| OpenCode 1.19.6, 20 November | 7 of 10 | 06, 09, 10 |
| Maki 0.7.3, 20 November | 7 of 10 | 01, 06, 10 |

**No difference shown.** Plain passes 7 of the same nine. Task 06 was not run: the cap was hard,
the runs cost more than counted on, and it is the task no harness has passed on either screen.

- **The task it won:** 07, which plain failed on 20 November because the body's own list
  reworded a check the ask spells out. The reader's first line holds it as the ask writes it.
- **The task it lost, to a wrong line obeyed:** 09, which plain passes both times. The ask is
  about `COLLATE` inside `ARRAY<...>` and `MAP<...>`. The reader added a struct of its own and
  stated its output without the colon Databricks writes (`STRUCT<a STRING ...>` for
  `STRUCT<a: STRING ...>`). It never saw the code. The body changed the generator to drop the
  colon, every struct lost it, and a hidden test of an untouched statement fails. The list
  passed the gate.
- **The list costs where nothing was broken.** On the six tasks that pass both ways: 47% more
  dollars, 16% more calls. On the task that runs out of steps either way, 43 `check` calls came
  before the first change to the code.
- No check that only prints the words was handed in, and the pass names what its rule says in
  all 8 runs that landed one.

Three of the four runs a reader has lost on the release are one thing: **the reader states how
the code spells its output, and it has not seen the code.** Twice a letter case, once a colon.

**The same lists for every harness.** The release with a reader passes 10 of 12 where OpenCode
passed 5 and Maki 3. That set a harness helped by a second model beside two that had none. So
each harness was handed the very list the reader wrote for Mikata's run of the same ask and
round, as a note after the ask: a heading, one sentence ("A second reader wrote these cases from
the request alone, without seeing the code. The work is done when each of them holds."), the
lines. Nothing holds it: in Mikata's twelve runs no `check` was called and every gate reads
"checked by nothing". A difference was set at four runs of twelve.

| | 01 | 02 | 03 | 04 | All | $ a run | $ a pass |
|---|---|---|---|---|---|---|---|
| Mikata 1.1.0, the lists held (the fifth step) | 1 of 3 | 3 of 3 | 3 of 3 | 3 of 3 | 10 of 12 | 0.37 | 0.45 |
| **Mikata 1.1.0, the lists as a note** | 2 of 3 | 3 of 3 | 3 of 3 | 3 of 3 | **11 of 12** | 0.26 | 0.29 |
| **OpenCode 1.19.6, the lists as a note** | 1 of 3 | 2 of 3 | 3 of 3 | 2 of 3 | **8 of 12** | 0.34 | 0.51 |
| **Maki 0.7.3, the lists as a note** | 0 of 3 | 2 of 3 | 3 of 3 | 3 of 3 | **8 of 12** | 0.38 | 0.56 |
| Plain: Mikata, OpenCode, Maki | | | | | 6, 5 and 3 of 12 | 0.30, 0.46, 0.29 | 0.59, 1.10, 1.17 |

- **The list is the gain, in every harness.** Mikata 6 to 11 and Maki 3 to 8 are differences.
  OpenCode's 5 to 8 is under the bar.
- **Holding is not shown to add:** 10 held, 11 as a note, at 42% more dollars a run and ten more
  calls.
- **Mikata holding the lists is not shown ahead of the others handed them:** 10 against 8 and 8.
  Nor is Mikata's note, at 11.
- **We had measured the opposite, and built on it.** In the second step above a note passed 2 of
  6 where the same lines held passed 6 of 6; here the note passes 5 of 6 on those two asks. The
  two notes differ in three ways and nothing here says which matters: the first stood before the
  ask and asked the body to put the lines at the top of its own list, on the build of 20
  November; this one stands after the ask, says who wrote the cases, on the release.
- **The reader's small letters cost a run in every harness.** Of the 8 runs handed a list that
  writes the unit in small letters, 5 were lost to it: both of Mikata's held, both of
  OpenCode's, one of Maki's. Mikata's two as a note passed (one tree prints capitals, one keeps
  the case it is given); that is two runs.

36 runs, each counted on its first try.

**A stronger body.** Everything above has one body. So the release was run on the four prose
asks with Claude Haiku 5.5 as the body, plain and with a reader named, three rounds:

| | Passes, by the hidden tests | Landed | $ a run | Calls a run |
|---|---|---|---|---|
| **Haiku 5.5, plain** | **12 of 12** | 12 | 0.022 | 23 |
| **Haiku 5.5, a reader named** | **12 of 12** | 11 | 0.048 | 25.5 |
| qwen 3.5 35B, plain | 6 of 12 | | 0.30 | 93.5 |
| qwen 3.5 35B, a reader named | 10 of 12 | | 0.37 | 100.5 |

- **No room.** This body passes the prose asks unaided, every time, so a reader has nothing to
  add on them. The feature was not tested here; it was not needed.
- **The reader costs what the run costs.** Its one call is 2.1 cents, the body's whole plain run
  2.2. With this body a reader more than doubles the price for no pass.
- **One reader run in twelve fixed the code and failed its gate.** The reader wrote that the
  very input the ask is about "must stay as it is today". The body's check was piped into
  `tail`, which ends well whatever came before it; the harness took the last line of the error
  for what the command prints and held the line hard to it. The reader's line was wrong, and
  reading a failed command as one that ran was ours: a check is now judged by the first stage
  of its pipeline ([the loop](02-loop.md#done-when)). Not screened.

24 runs, each counted on its first try, $0.85.

**What is not closed.** A check that only prints the words is named, not refused, and only for a
line that must give: the eight lines that must stay in the run of 28 `echo`s are named by
nothing. A line that states no exact output (`must give a list holding exactly one ... node`,
nine of the reader's lines in four runs) is held to the body's own wording of it. An input no
line names. A check whose command does not test what its line says: the harness cannot tell.
And a reader's spelling: it never saw the code, so it wrote a
unit in small letters where the code prints capitals. The harness holds a stated output with
letter case and blanks set aside, so it no longer forces the wrong letters, but the body builds
to them: every failure of that ask with a list is a list in small letters (4 of 7 pass, against
6 of 6 in capitals). The tool's own words now tell the body to keep the code's spelling, and
with them two small-letter lists in three were still built to the letter. Letter case is the
one spelling the harness sets aside: a colon it cannot, and a struct stated without the colon
the code writes cost a task that passes plain. The first live reading, on a
four-line function, also held one wrong line of thirteen: an input the ask itself changes, listed
as one that must stay. So a line whose command failed on the code as found, and no longer does,
is said once and refuses nothing. That does not make a wrong line harmless. On the third live
run the reader wrote that any other function called with a blank must stay as it is; `mean`
calls `total`, and so began to work. Told once, with nothing refused, the body still added a
check to `mean` to keep it failing. The list decides: read the one a reader writes.

Six runs an arm on two asks for the first three steps, $10.77; fourteen runs on four asks for the
fourth, $3.90; twelve for the fifth, $4.47; nine for the sixth, $4.15; thirty-six for the
seventh, $11.72; twenty-four for the eighth, $0.85. One codebase, asks that are not fresh, one
model as the reader, and but for the eighth step one as the body.

### The plan, measured again

Until 25 November every session opened with the plan: before any code the body wrote down what
done means, weighed two or three ways, and before it answered ran every line and the tests it
touched. Switched off on the plugin kernel's first screens, with Claude Haiku 5.5, it passed 51 of
52 against 52 in a quarter to nearly half fewer calls
([plugins](experimental/plugins.md#where-it-stands)). Two screens asked whether it still pays for a small
model, each with its bar written first.

**Stage 13, sqlglot.** qwen on the four prose asks, three runs each; Claude Haiku 5.5 on fixes and
prose, twice. A difference was three passes in twelve.

| | qwen, prose | Haiku, fixes and prose | Haiku's calls |
|---|---|---|---|
| the plan | 3 of 12 | 18 of 18 | 100% |
| **none** | **5 of 12** | 18 of 18 | 85% |
| a lighter plan (`plan_lite`: only the outputs the ask states) | 4 of 12 | 18 of 18 | 84% |

**Stage 14, mathjs,** the codebase where Maki is cheapest. qwen pinned to one provider, one build
(845e493), ten fixes twice an arm, and a fourth arm: a `todo` list the body keeps when it wants,
where a step may carry a command the harness runs when the step is marked done. A difference was
four passes in twenty. $14.26 for 96 runs; OpenCode 1.19.6 was added after, on the same 24 tasks,
model and provider, as a second reference ($5.64).

| | Passes | Calls | $ | $ a pass | $ a call |
|---|---|---|---|---|---|
| **none** | **17 of 20** | 1,023 | 3.00 | **0.177** | 0.0029 |
| the plan | 17 of 20 | 1,094 | 3.66 | 0.215 | 0.0033 |
| a todo | 17 of 20 | 1,033 | 3.22 | 0.189 | 0.0031 |
| Maki 0.7.3 | 15 of 20 | 785 | 2.25 | 0.150 | 0.0029 |
| OpenCode 1.19.6 | 16 of 20 | 1,150 | 4.55 | 0.285 | 0.0040 |

```mermaid
---
config:
  theme: base
  themeVariables:
    darkMode: true
    background: "#07050a"
    fontFamily: "Inter, Segoe UI, system-ui, -apple-system, Helvetica, Arial, sans-serif"
    fontSize: "15px"
    primaryColor: "#1b1420"
    primaryTextColor: "#f5eff7"
    primaryBorderColor: "#ff168a"
    secondaryColor: "#2c2030"
    secondaryTextColor: "#f5eff7"
    secondaryBorderColor: "#ff655c"
    tertiaryColor: "#110c14"
    tertiaryTextColor: "#f5eff7"
    tertiaryBorderColor: "#59405d"
    lineColor: "#ff168a"
    textColor: "#f5eff7"
    titleColor: "#f5eff7"
    edgeLabelBackground: "#110c14"
    clusterBkg: "#110c14"
    clusterBorder: "#59405d"
    noteBkgColor: "#332711"
    noteTextColor: "#ffe1a8"
    noteBorderColor: "#ffb020"
    actorBkg: "#1b1420"
    actorBorder: "#ff168a"
    actorTextColor: "#f5eff7"
    actorLineColor: "#59405d"
    signalColor: "#ff655c"
    signalTextColor: "#f5eff7"
    labelBoxBkgColor: "#1b1420"
    labelBoxBorderColor: "#ff168a"
    labelTextColor: "#f5eff7"
    loopTextColor: "#f5eff7"
    activationBkgColor: "#3a0f26"
    activationBorderColor: "#ff168a"
    sequenceNumberColor: "#07050a"
    transitionColor: "#ff168a"
    transitionLabelColor: "#f5eff7"
    stateLabelColor: "#f5eff7"
    stateBkg: "#1b1420"
    labelBackgroundColor: "#110c14"
    compositeBackground: "#110c14"
    compositeTitleBackground: "#1b1420"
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
    title "Stage 14, mathjs: passes of 20"
    x-axis ["none", "the plan", "a todo", "Maki", "OpenCode"]
    y-axis "passes" 0 --> 20
    %% one series a harness, in its own colour; -1 leaves the others' bars undrawn
    bar [17, 17, 17, -1, -1]
    bar [-1, -1, -1, 15, -1]
    bar [-1, -1, -1, -1, 16]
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
    primaryColor: "#1b1420"
    primaryTextColor: "#f5eff7"
    primaryBorderColor: "#ff168a"
    secondaryColor: "#2c2030"
    secondaryTextColor: "#f5eff7"
    secondaryBorderColor: "#ff655c"
    tertiaryColor: "#110c14"
    tertiaryTextColor: "#f5eff7"
    tertiaryBorderColor: "#59405d"
    lineColor: "#ff168a"
    textColor: "#f5eff7"
    titleColor: "#f5eff7"
    edgeLabelBackground: "#110c14"
    clusterBkg: "#110c14"
    clusterBorder: "#59405d"
    noteBkgColor: "#332711"
    noteTextColor: "#ffe1a8"
    noteBorderColor: "#ffb020"
    actorBkg: "#1b1420"
    actorBorder: "#ff168a"
    actorTextColor: "#f5eff7"
    actorLineColor: "#59405d"
    signalColor: "#ff655c"
    signalTextColor: "#f5eff7"
    labelBoxBkgColor: "#1b1420"
    labelBoxBorderColor: "#ff168a"
    labelTextColor: "#f5eff7"
    loopTextColor: "#f5eff7"
    activationBkgColor: "#3a0f26"
    activationBorderColor: "#ff168a"
    sequenceNumberColor: "#07050a"
    transitionColor: "#ff168a"
    transitionLabelColor: "#f5eff7"
    stateLabelColor: "#f5eff7"
    stateBkg: "#1b1420"
    labelBackgroundColor: "#110c14"
    compositeBackground: "#110c14"
    compositeTitleBackground: "#1b1420"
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
    title "Stage 14, mathjs: dollars a pass"
    x-axis ["none", "the plan", "a todo", "Maki", "OpenCode"]
    y-axis "dollars a pass" 0 --> 0.3
    %% one series a harness, in its own colour; -1 leaves the others' bars undrawn
    bar [0.177, 0.215, 0.189, -1, -1]
    bar [-1, -1, -1, 0.15, -1]
    bar [-1, -1, -1, -1, 0.285]
```

- **The plan earned no pass on either.** Level with none on both codebases and both bodies, and
  dearer: 22% more dollars a pass on mathjs. It is off by default since #466; `--profile
  planned` puts it back, `--profile prose` the lighter one.
- **The todo was level too, and seldom reached for.** qwen called it in 6 of 24 runs and gave a
  step a check in 3; the harness ran them, and a failing one kept its step open. It is not merged.
- **The price gap to Maki closed on this build.** Dollars a call are the same; Mikata takes 30%
  more calls and passed two more fixes. On 1.1.0 a mathjs pass cost more than three times
  Maki's; the screens differ in build, day and provider routing, so read the two side by side
  with care.
- **OpenCode passed 16 and paid the most:** $0.285 a pass, $0.0040 a call. Three of its runs —
  fix 01 twice, fix 04 once — took more than 180 calls and a dollar each, and one of the three
  passed.
- Prose on mathjs, four runs an arm (none 2, the plan 3, the todo 3, Maki 2, OpenCode 3), is too
  few to read.

### A second codebase

Everything above is one Python codebase, sqlglot. So the bench got a second one in another
language: [mathjs](https://github.com/josdejong/mathjs), about 250,000 lines of JavaScript. Ten
upstream fixes of 2025 and 2026, each asked with what the code prints today and what is
expected, each judged by the fix's own unit tests. The same small model, each harness as
released, each task once. The bar was the one used on sqlglot: a difference is three tasks of
ten.

| | Passes | Fails | $ a run | $ a pass | Calls a run |
|---|---|---|---|---|---|
| **Mikata 1.1.0** | **8 of 10** | 04, 10 | 0.21 | 0.26 | 31.5 |
| Maki 0.7.3 | 7 of 10 | 04, 08, 10 | 0.05 | 0.08 | 27.5 |
| OpenCode 1.19.6 | 6 of 10 | 01, 04, 07, 10 | 0.33 | 0.55 | 21 |

- **Level on passes, again.** No difference shown. Two tasks fail in all three.
- **Not the cheapest here.** A pass cost Mikata about half of OpenCode's and more than three
  times Maki's. On sqlglot Maki's pass cost $0.91 and Mikata's $0.50. These fixes are smaller:
  five of Mikata's ten runs cost under five cents. Mikata made 590 calls with 55,000 prompt
  tokens each, Maki 300 with 26,000. On a small fix, writing down what done means and checking
  each line costs more than it saves.
- **One task may be owed to Maki.** Its world had no test runner left when it was judged: the
  run had removed or replaced `node_modules`, which nothing can fetch again with no network, so
  its fix was never judged. Mikata's own gate refuses an install; the other two run with every
  command approved. That is a fault of our suite, counted as it ran and fixed for the next
  screen: the suite's `node_modules` are put back before a world is judged. With it the passes
  read 8, 7 or 8, 6: level either way.
- **Mikata's two failures are the model's.** In both the ask states the output the tree does
  not give. Reading them found a fault of ours beside them, the next paragraph.

**What the second codebase found in Mikata itself.** Three faults, none of which a Python
project could show, each fixed with a test that fails without it:

- **The harness's own copies of the code had no `node_modules`.** "What changed" runs the
  body's checks again in two copies, and a `must stay` line handed in late is read from a copy.
  A copy left `node_modules` out for its size. Over Mikata's ten runs, 8 of 70 checks ran in
  the copies, 62 were counted as "fails on the finished work", and nothing was shown in ten
  runs of ten. A copy is now lent the world's `node_modules`, to read and never to write. The
  same ten runs asked again with no model call: 61 of 70 run, 30 print differently, and both
  failed runs show a wrong value.
- **A failing check was told "it said nothing".** A check written with `2>&1` says its error in
  its output, and Node ends every uncaught error on its own version. One run fixed the code,
  never learned which file its checks could not import, and ended on its step limit. A failing
  check is now told the line where its error names itself.
- **A check piped into `tail` was read as one that ran,** whatever its command did. Seen with
  the stronger body above; the same rule the stall detector already had.

**Prose asks, with a reader.** Four of the ten asks cut to a paragraph of prose, three rounds,
on the build that holds the first of those fixes: plain, with a reader's list held, and with
those same lists handed over as a note that nothing holds. A difference was set at four runs of
twelve.

| | 01 | 02 | 03 | 05 | Passes, by the hidden tests | Landed | $ a run | Calls a run |
|---|---|---|---|---|---|---|---|---|
| Plain | 0 of 3 | 2 of 3 | 3 of 3 | 3 of 3 | 8 of 12 | 11 | 0.15 | 39.5 |
| **A reader named, its list held** | 2 of 3 | 2 of 3 | 3 of 3 | 3 of 3 | **10 of 12** | 9 | 0.32 | 102.5 |
| **The same lists as a note** | 1 of 3 | 1 of 3 | 3 of 3 | 3 of 3 | **8 of 12** | 12 | 0.26 | 50 |

- **Nothing separates the three arms.** On sqlglot the list took Mikata from 6 of 12 to 11 as a
  note and to 10 held. Here it is 8 plain, 8 as a note, 10 held: no difference shown, in a
  codebase where two of the four asks pass every time whatever is done.
- **The hold is not shown to add, on either codebase.** The same 24 lists pass 20 times held and
  19 times as a note. Here the hold is two runs ahead; on sqlglot one behind. Of the four note
  runs that failed here, one broke a line its list states.
- **Held, a run costs 2.1 times the dollars** of a plain one and 2.6 times the calls; as a note,
  1.7 times the dollars.
- **Two of the reader arm's ten passes did not land.** One never learned why its checks could
  not run (the second fault above). One was held to two wrong lines of the reader's: an
  expression spelled as the reader guessed it, and a value the fix itself changes listed as one
  that must stay. The body handed in the code's real output four times and was refused.
- **The reader's lists were nearly all right:** 3 wrong lines of 236. All three state something
  about code the reader has not seen, as on sqlglot.
- **A list can hold nothing.** 41 of the 236 checks never touch the code. One run passed and
  landed with every one of its 21 checks an `echo`.

30 runs for the ten fixes, $5.96; 36 for the prose asks, $8.80. One model as the body. The asks
are ours, written that day, and nobody else has read them.

### A second body

"Level on passes, about half the price a pass" also rested on one body. So the three harnesses
were run on the same ten sqlglot fixes with Claude Haiku 5.5 as the body, each as released, each
task once. Before a harness's counted runs, one run of it was read by code: tokens by kind, and
our dollars within a tenth of the harness's own.

| | Passes | $ a run | Calls a run | Seconds a run | Prompt tokens a call |
|---|---|---|---|---|---|
| **Mikata 1.1.0** | **10 of 10** | 0.031 | 26 | 229 | 39,000 |
| OpenCode 1.19.6 | 10 of 10 | 0.030 | 21.5 | 162 | 52,000 |
| Maki 0.7.3 | 10 of 10 | 0.015 | 13 | 110 | 30,000 |
| The small model, 20 November: Mikata, OpenCode, Maki | 7 of 10 each | 0.41, 0.74, 0.59 | 114, 176.5, 106.5 | | |

- **Every task passes in every harness.** Tasks 06 and 10, which all three failed with the small
  model, pass in all three. That ceiling was the model's. On passes this screen cannot tell the
  harnesses apart, and we said before it ran that it would then say nothing about them.
- **Mikata is not cheaper with this body.** Its pass costs 103% of OpenCode's and 204% of
  Maki's. The bar for "about half" was 60%, for "cheaper" 90%. All three read 92% to 96% of
  their prompt from the cache: the price turns on calls, and Mikata takes the most.
- **Maki finishes in half Mikata's calls and half its time.**

30 runs, each counted on its first try, $0.79. One stronger body, a small model of a large
maker; nothing here says what a larger one does.

### Memory, carried from task to task

Every screen above starts each task in a fresh world, where memory is empty. None of them
measures memory, and none had since October. This one carries one memory through ten tasks,
three times over. In round 1 a task meets a memory of other tasks in the same codebase. In
rounds 2 and 3 it meets a memory that has done this very task: the code starts over, the memory
goes on. Light-coding as it runs with nothing configured, each body on its own codebase.

The bar, written first: against cold, round 3 costs no passes (not behind by three tasks of
ten) and saves calls (fewer on 8 tasks of ten, or 70% of cold's calls in all). While round 1
ran, a second cold arm was added on the same build and day, to say how far two cold arms differ.

| | Claude Haiku 5.5 on ten sqlglot fixes | Calls | Dollars | The small model on ten mathjs fixes | Calls | Dollars |
|---|---|---|---|---|---|---|
| Cold, the release, a day earlier | 10 of 10 | 314 | 0.31 | 8 of 10 | 590 | 2.11 |
| Cold, this build, the same day | 10 of 10 | 341 | 0.35 | 9 of 10 | 576 | 1.54 |
| Round 1: a memory of other tasks | 10 of 10 | 362 | 0.42 | 9 of 10 | 574 | 1.57 |
| Round 2: has done this task once | 10 of 10 | 371 | 0.43 | 9 of 10 | 519 | 1.62 |
| Round 3: twice | 10 of 10 | 391 | 0.53 | 9 of 10 | 466 | 1.01 |

- **Before anything could be measured, memory was empty.** Two runs in, every row read "memory:
  none yet". A body ends its answer with what it learned, one `@U` line each, and the harness
  read such a line only where it opens a line. Claude Haiku writes them as a markdown list.
  Counted over the 284 runs kept from earlier screens: 97 of its 108 lessons had been dropped,
  and 80 of the small model's 440. Fixed first; the rounds ran the fixed build, where every
  lesson written was kept ([memory](07-memory.md#the-write-rule)).
- **Memory changes no pass.** Sixty runs over the three rounds, forty cold. Haiku passes
  everything either way. The small model passes 9 of 10 in every round and 9 of 10 cold on the
  same build; the one task it fails, it fails in all five arms.
- **It saves no calls by the bar, and with the stronger body it costs.** Haiku's rounds take
  106%, 109% and 115% of the same day's cold calls, 117%, 122% and 132% of its tool uses, and
  20%, 23% and 51% more dollars. No single round proves much: two arms of ten runs stand 8%
  apart by themselves. But all seven arms that start from any memory stand above both cold
  arms. The small model takes 10% and 19% fewer calls in rounds 2 and 3, short of the bar and
  carried by one task: the one it fails, which stops at its step limit until round 3, where it
  hands in the same wrong fix sooner. On its nine other tasks: 375 calls cold, then 373, 318,
  400.
- **What a body does with what it remembers is more of the same work.** Haiku is shown its
  notes, in a third of its runs names one that changed a step, and changes the same code (531
  lines cold; 547 and 573 with a memory that knows the task). What grows is checking: 81 checks handed in cold, 120
  and 117 with memory; 271 lines of tests written cold, 307 and 353. It finds its place no
  sooner: 141 tool uses before the first change cold, 142 and 172 with memory.
- **Recall showed a run six notes, of which one was its own task's.** Read with the product's
  own recall over the 29 Haiku runs that started from a memory: 1.3 its own task's, 1.2 lessons
  about the repository, 3.3 other tasks'. Two runs of ten that met a task again were not shown
  what their own earlier run had learned. Fixed: a lesson is kept with the first line of the ask
  it was learned under and matched with those words too. On the campaign's own notes, 20 of 20
  and 2.8 of the six ([memory](07-memory.md#recall)). That makes recall right. It is not shown
  to make a run cheaper: an arm that gave each run only its own task's notes cost what the whole
  memory cost (363 calls and 540 tool uses against 371 and 535).
- **Which part of the memory costs the stronger body, three arms could not say.** With the
  journal's last entries alone and no note, a run took 115% of cold's tool uses; with its own
  task's notes alone, 107%; with both, 124%. An entry told a session how the landing before it
  was verified ("12 lines; 12 checks handed in"), five entries at a time, and we took that line
  for the cause. Left out of what a session is shown, it changed nothing: 125%, and 114 checks
  handed in against 119 with it and 81 cold. That change was not kept. And two arms that differ
  by one line stand 8% apart, which is more than the journal stood from the notes. What every
  arm agrees on: with any memory at all, this body takes 107% to 132% of cold's tool uses for
  the same ten passes.
- **Showing a session the earlier entry of the same ask did not help, and broke two runs of
  ten.** The journal says which files a session changed and never what it was asked. An arm
  that put the ask's first line into each entry, with the entry of this very ask among the last
  five, found its place no sooner (124 tool uses before the first change against 117). And
  twice the body did nothing at all: it took the ask for part of the quoted journal. Not built.
- **Memory cannot learn what nothing tells it.** The task the small model fails, it fails five
  times: on five or six of its 62 hidden tests four times, and once with a tree that no longer
  loads. Three of those runs stopped at the step limit: such a run writes no lesson and no
  journal entry, so the next session starts from nothing. And no session was ever told its fix
  was wrong: no check stood behind any landing.
- **Every session writes the same lesson again.** At the end Haiku's memory held 88 notes, and
  28 of them say that two packages are not installed. All 30 runs wrote it, 16 of them with
  that very lesson in their ask.

**The limit that matters most:** all of this ran with no verify line. That is the product with
nothing configured, and it is not the setup the
[README](https://github.com/Kaginari/mikata/blob/main/README.md) asks for: without a
check behind a landing no note is ever grounded, every note is shown to the body as unproven,
and a failure never reaches memory. The same three rounds with a verify line are the next
screen ([roadmap](roadmap.md#next-a-memory-that-pays)).

### Memory, with a verify line and a kept checkout

Run on 28 November with Claude Haiku 5.5 on sqlglot's ten fixes, each bar written before its runs
(the record of screens: `memory-rounds-verify-line-haiku`, `deferred-grounding-carried-tree`,
`memory-kept-checkout-haiku`).

- **With a verify line, still nothing was grounded.** The three rounds stopped at their lever
  after ten runs: 22 notes, none grounded. Every claim cited a test its own session had just
  written, and the checked route refuses a test its author just wrote; the verify line runs the
  whole suite and names no test.
- **So grounding waits for the next session** ([deferred grounding](07-memory.md)): a claim on a
  test its session wrote is held, and a later gate grounds it while the test stands unchanged.
  On ten sessions with the code carried, 6 of the 7 notes held were grounded by the next one.
- **Then the same task, three times in a row,** each session from the task's own starter (so the
  hidden tests judge it), with the tests the session before wrote laid back, as a checkout keeps
  them. Memory carried (M) against the tests alone (T), three chains each, 180 runs, $3.52.
  Memory was now grounded: 30 notes grounded by the next session, 65 at once, 56 shown as
  grounded in third sessions' asks.

| Session | Passes, memory / tests alone | Calls, memory against tests alone | Dollars |
|---|---|---|---|
| 1 (no memory yet in either) | 29 / 29 of 30 | 92% | 87% |
| 2 | 30 / 29 | 111% | 124% |
| 3 | 29 / 30 | 94% | 106% |

**Not shown.** The bar asked for 90% of the calls in the third session, with fewer calls on 6
of the 10 tasks; memory took 94%, fewer on 5. The first session, where neither arm has any memory
yet, stood at 92% by itself: at 30 runs this setup moves about 8% by chance, so no smaller effect
can be read from it. What holds: grounded memory costs no passes, and the second session still
pays for what was held but not yet grounded (11% more calls, 24% more dollars). Memory has still
not been shown to pay on work that already passes.

### Memory, told it was wrong

The campaign above showed that memory could not learn from a mistake: nothing told it one had
been made. So three things were built: a first failure is kept under its ask, a session that
stops leaves an account, and the human can say an answer was wrong
(`mikatad memory wrong "<what is wrong>"`), which the next session with that ask is told first
([memory](07-memory.md#reconsolidation)). These screens measure the last one, on the asks the
small model fails: three asks stated in prose, on two codebases. Thirteen first attempts, 5
pass; the 8 that fail each get a human's word, and then a second attempt. The code starts over
at every attempt; only the word, and memory, go on. No verify line.

Two ways to carry the word. **Told once:** said through the door into the memory the first
attempt left, and the same ask asked again. **Told again:** a fresh world with no memory, the
same words typed after the ask. A second attempt told nothing would pass about 0.7 of the 8.

| The second attempt | Passes of 8 | The named case right | Answered "done" with it wrong | Calls | Dollars |
|---|---|---|---|---|---|
| (the first attempt) | 0 | 0 | 8 | 596 | 1.39 |
| Told once, the failing test's own line | 1 | 4 | 4 | 675 | 1.98 |
| Told again, the failing test's own line | 0 | 4 | 4 | 694 | 1.87 |
| Told once, as a person would say it | 0 | 5 | 3 | 745 | 1.89 |
| Told again, as a person would say it | 0 | 6 | 2 | 552 | 1.41 |
| Told again, and the case **held** by the harness | 1 | 8 | 0 | 888 | 3.35 |

"The named case" is one input and the output it must give, found by running the first
attempt's code against the hidden test; "right" is that input run on the code the second
attempt left.

- **The first bar was missed, and so was the second.** Written first each time: the second
  attempt, told once by memory, passes at least half of the 8. It passed 1, then 0. Told again
  in the ask it passed 0 and 0. No pass is shown anywhere here.
- **Memory carries the word as well as saying it again.** In every pair of arms the two stand
  together: 1 and 0 passes, 4 and 4, 5 and 6 named cases right. All 16 runs that were told once
  opened on the correction, shown first and marked as one.
- **A failing test's own line is no way to say it.** The first screen passed the human's word as
  the verifier prints a failure: two strings and a `!=`. It names no input and not which string
  is wanted, and six runs made the same wrong fix again and answered that the named test passes.
- **Said as a person would say it, the word arrives, and is then overruled.** "`<input>` must
  give `<wanted>`; it gives `<got>`": 16 runs of 16 wrote that case into their own plan as a
  line that must hold, and ran the input themselves, 4 to 23 times. On the one ask where the fix
  is hard, 5 runs of 6 then rewrote their own line to say the opposite, ticked it, and answered
  that the ask was done. A correction that is told is advice.
- **One sentence names one case, and the code starts over.** Where the fix is easy the named
  case came out right in 10 runs of 10, and every one failed on a case nobody had named. One ask
  has two cases: the pair told about the first got the second wrong, and the pairs told about
  the second got the first wrong, each the case the other was told.
- **Held, the named case is not the body's to rewrite.** Mikata already holds a list by code
  ([the list held](#the-list-held)); the last screen put the named case after the ask as the one
  line of such a list. It came out right in 8 runs of 8, the hard ask's three among them. One of
  those changed the code until the case was wrong, handed the line in again with the opposite
  output and was refused, answered, had the answer failed by the gate with what the line
  printed, and put it right. One worked on the real fix for its 200 steps and did not land: the
  journal says it stopped, and memory keeps the stop. No run answered "done" with the named case
  wrong, where 5 of 16 had.
- **A held line pulls the work toward itself.** The run that was refused ended with the human's
  case right and the ask's own case undone: the code as it found it already satisfied the line.
  Counted over the cases we transcribed from the hidden tests, the held runs leave 16 wrong,
  the two prose arms 17 and 21. The hold moves the named case to right and makes the rest of the ask no more right.
- **The one pass with the hold is a third draw.** The provider answered 429 during two attempts
  at that pair; the harness waited and went on, and the bench then threw such a run away and ran
  the pair again. Both of those left failing code. Counted as the bench now counts (a run that
  waited out a limit and ended by its own doing is a run), the held arm reads 0 of 8.
- **It costs.** Held runs took 888 calls against 552 and 745, and about twice the dollars.

So a correction is built to be held: a word of the human's that says what must come out is a
line of that ask's list whenever the ask comes again, and each further word adds a line
([memory](07-memory.md#reconsolidation)). Then the same eight asks were taken further, on that
build, to see whether a second word **joins** the first. Two chains from the same second
attempt. In one, **memory keeps every word**: the human says each through the door once and
types nothing but the ask. In the other, a fresh session is told **the newest word only**, as a
human with no memory would say it, held the same way. Each new word is the first case the
attempt before it still gets wrong.

| After | Memory keeps every word | Cases wrong | The newest word only | Cases wrong |
|---|---|---|---|---|
| The first attempt | 0 of 8 | 31 | 0 of 8 | 31 |
| The second, one word held | 1 of 8 | 16 | 1 of 8 | 16 |
| The third, two words | 4 of 8 | 5 | 2 of 8 | 17 |
| The fourth, three words | **7 of 8** | 1 | not run | |

- **At the third attempt the bar was missed by one.** Written first: with memory keeping both
  words, at least 4 of the 7 pairs still open pass, and three more than the fresh session. It
  was 3 against 1.
- **Memory kept what was said once; the fresh session went in a circle.** The first word's case
  came out right in 7 runs of 7 with memory. Told only the second word, the fresh session got
  that one right in 7 of 7 and made the first mistake again in 5 of 7. Its count of wrong cases
  stood where it was, 17 after 16; with memory it fell to 5.
- **At the fourth attempt the chain arrived.** A third word on the four pairs still open: 3 of 4
  pass, the bar being 2. The ask where the fix is hard, which failed in all 18 counted runs
  before, passes in all three of its pairs with two or three words held. The fourth pair has its
  three named cases right and could not land: its checks load a file a source tree does not
  have, it was told so five times, and it never repaired them.
- **The fresh chain was not run a fourth time, and that is a limit of the comparison.** Its
  third word, found the same way, is the first word's own case again in 5 of its 6 open pairs:
  its next attempt would be the second attempt over again, which passed none of those five.

**Then the code was kept.** These attempts started the code over each time. Step 65 ran the
third attempt again on the code the second attempt left (the bench's `--carry-tree`), both arms
the same but for memory. Bar first: memory passes at least two more of the 7.

| The third attempt, of 7 | Passes | The first word's case right | Hidden cases wrong | Dollars |
|---|---|---|---|---|
| memory keeps both words, code anew | 3 | 7 | 5 | 2.42 |
| the newest word only, code anew | 1 | 2 | 17 | 1.36 |
| memory keeps both words, **the code kept** | **2** | **7** | **7** | 1.31 |
| the newest word only, **the code kept** | **2** | **4** | **15** | 1.51 |

**Missed: 2 and 2.** The passes memory showed came with the code starting over. What stands: the
session without memory broke the first named case in 3 runs that began on code that had it
right, and memory broke none.

**Then that, measured alone.** Step 66 ran the same setup three times per arm on six of the
pairs (one was left out: its second word named a case its starting code already had right).
Bar first: memory breaks the first named case in at most 1 of 18 runs, and the session without
it in at least 4 more.

| 18 runs each | The first named case broken | Of them answered as done | Passes | Hidden cases wrong | Dollars |
|---|---|---|---|---|---|
| memory keeps both words | 1 | 0 | 8 | 11 | 3.23 |
| the newest word only | 4 | 4 | 6 | 21 | 3.64 |

**Missed by one.** Memory's one break was a run that spent its 200 steps mid-work and never
answered; the line it held would have refused that landing. All four breaks without memory were
answered as done, and all of them are on the ask where the fix is hard.

**With a stronger body, nothing to protect.** Step 67 ran step 66 again with Claude Haiku 5.5 as
the body: the first named case was broken in 0 of 18 runs with memory and 0 of 18 without (passes
14 and 15, $0.84). Memory's protection is for a body that breaks what it was told; this one does
not. Beside it, two runs, one in each arm, passed a held line with a check that ran the human's
case the other way round (read Trino and wrote DuckDB, where the line says DuckDB written for
Trino), and landed with the case wrong: the harness holds a line to what its check prints, and
cannot tell that the check runs the case the line names.

**What this says.** On asks this model fails, told what is wrong one case at a time: a correction
that is told is overruled, and a correction that is held sticks. Memory keeping each word keeps
every case the human named right and leaves fewer cases wrong. That it passes more asks is shown
only with the code starting over at each attempt, and is not shown with the code kept.

**What it does not say.** That memory pays on work that already passes: the campaign above
found it does not. That the two chains differ by the bar at the same attempt: at the third they
stood 4 and 2 of 8. That a person will say what is wrong this exactly: every word here is one
input and the output it must give, found by running the code. Eight asks, three of them
distinct, two codebases, one small model, one run a cell. The code starts over between
attempts, which a real tree does not. No verify line.

$19.03 over 75 paid runs, caps $33. Two bars missed, one missed by one, two met. Rows, the five
notes with their bars, the words and the readers are in the bench repository
(`studies/told-once/`).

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

The bench's own reports name the modes `solo`, `hierarchy` and `collective`, the names they had
when they ran. Why they lose, and what we are building next, is on
[experimental modes](experimental/modes.md).

### What the numbers do not say

- **One model, mostly.** Most screens ran on one small open model. A stronger model passes more
  of these tasks from scratch, in any harness; the gaps here are what a harness adds to a model
  that needs help. Where we gave Mikata a stronger body (Claude Haiku 5.5), the prose asks the
  small model passes half the time passed 12 of 12 with no help, for two cents a run, and the
  reader had nothing left to add ([measured](#the-list-held)); and on the ten single fixes all
  three harnesses passed everything ([measured](#a-second-body)).
- **One kind of work.** Fixes in two libraries with tests, one in Python and one in JavaScript.
  We have not measured front-end work, infrastructure, or code with no tests.
- **Small counts.** Ten tasks, run once or twice. We say "ahead" only where the gap is larger than
  what the same harness varies between two runs. A price per pass held between two screens of
  the same tasks and model; it did not hold across codebases or models, and we no longer quote
  one as the harness's own.

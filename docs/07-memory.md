# Memory

Mikata's memory is built on one rule: **a model's words never become shared memory on their
own; something accountable must stand behind them** — a check that ran, or the human (in the
lab, weaker, a commissioner's verdict or a second body's independent evidence). The design takes its rules
from Yucong Duan's [DIKWP MIKATA-85](https://github.com/YucongDuan/DIKWP-MNEMORPH-85), a
reconstructive memory runtime for LLM agents (a small reference implementation, its weights
untuned), and fits them onto what Mikata already has — an append-only journal, a verify beat
and an end gate — and the BM25 recall it has chosen. The rules are ported; no code is.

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
    wrappingWidth: 360
---
flowchart TD
    subgraph MIKATA_BG[" "]
      direction TB
      subgraph archive["archive — never rewritten"]
        LOG("log.md · ledgers<br/>git objects")
      end
      subgraph traces["traces — the memory"]
        N("notes<br/>polarity · salience<br/>confidence · source")
      end
      LOG -->|"each note points at<br/>its evidence"| N
      N --> RC("recall<br/>BM25 + relation + priors<br/>+ one seat for dissent")
      RC --> PL("plan<br/>the model proposes")
      PL --> ACT("act")
      ACT --> V{"verify ·<br/>end gate"}
      V -->|"pass: grounded"| N
      V -->|"fail: a revise note"| N
      PL -. "@U, claims:<br/>personal, proposed" .-> N
    end
    classDef truth fill:#b6f542,stroke:#b6f542,stroke-width:2px,color:#203008
    class LOG truth
    classDef step fill:#3d2b40,stroke:#3d2b40,stroke-width:1.5px,color:#f5eff7
    class N,RC,PL,ACT step
    classDef gate fill:#b6f542,stroke:#b6f542,stroke-width:2px,color:#203008
    class V gate
    style MIKATA_BG fill:#07050a,stroke:#3d2b40,color:#07050a
```

## In plain words

Most agent memories keep whatever the model said and fetch the closest text back later. That has a
hidden flaw: when the model is wrong and its words are kept, the next recall brings the mistake
back as if it were a fact. Over many sessions, such a memory drifts toward believing its own
errors.

Mikata splits memory in two. The **archive** is the evidence: the journal, the ledgers, the
commits. It is never rewritten. The **traces** are the memory: short notes, each pointing at the
evidence it came from, each marked as agreeing, disagreeing or correcting. Traces may change; the
archive never does, so any belief can be walked back to what stands behind it.

Memory also has two scopes. **Personal** memory belongs to one agent's name: it writes there
freely, and only it recalls from there, so its mistakes cannot spread. **Shared** memory is what
every session in the project reads, and only confirmed notes enter it.

**What it has shown, both halves.** On work that already passes, memory has not yet made a run
better or cheaper: carried from task to task, it gained or lost no pass in sixty runs
([the bench](archive/bench-2026-11.md#memory-carried-from-task-to-task)). On work that fails and is asked again,
it is where Mikata learns from a mistake: told what was wrong once per attempt, with memory keeping
every word, the small model went from 0 of 8 to 7 of 8 by the fourth attempt, while a fresh
session told only the newest word went in circles, fixing one case and breaking the last. That was
with the code starting over at each attempt; with the code kept between attempts, memory and a fresh
session both passed 2 of 7. What memory showed every time is that it does not break a case you
named before ([the bench](archive/bench-2026-11.md#memory-told-it-was-wrong)).

Six rules follow:

1. **Proposals stay personal.** What a model says, including the unsaid it surfaces, lands in
   its body's personal memory as *proposed*. It reaches shared memory only once it is
   *grounded*: a check passed (your verify line, in the end gate), you confirmed it, or, in the
   [lab's](experimental/) modes, a commissioner accepted a finding or a second body found the
   same thing on its own evidence.
2. **Recall always shows the other side.** If any note disagrees with or corrects what is being
   recalled, one seat is reserved for it, however low it ranks.
3. **Corrections outrank habits.** A note born from a failed check starts well ahead of an
   ordinary one. Age barely matters: things stop being believed because the world corrected
   them, not because time passed.
4. **Summaries never swallow exceptions.** When a desk is distilled, agreeing notes merge;
   disagreeing and correcting notes stay as they are.
5. **Loops are seen, not felt.** The same recall coming back again and again with nothing new
   learned is detected by its fingerprint, and broken.
6. **When the ground moves, what stood on it is looked at again.** A note keeps its id through
   every correction, each a new version, and remembers what it rests on: other notes, facts, files.
   When one of those is corrected, struck or changed, everything resting on it is marked for
   review — never deleted — and recalled lower until it is grounded again.

## Technical detail

### The two layers

| Layer | What it is | Where | Changes? |
|---|---|---|---|
| Archive | journal entries, ledger rows, commits, gate verdicts | `.mikata/log.md`, `.mikata/instruments/*.jsonl`, git | never rewritten |
| Traces, personal | one body's notes | `.mikata/memory/creature/<name>.jsonl` (tracked) | by appended events only |
| Traces, shared | the world's notes | `.mikata/memory/shared/notes.jsonl` (tracked) | by appended events only |
| Short | one body's semantic cache | `.mikata/memory/short/` (machine-local) | freely; dies with the task |

A trace is

```math
\tau = (\text{text},\ \text{tags},\ \text{owner},\ \pi,\ s,\ \kappa,\ \text{status},\ \text{source})
```

- **polarity** $\pi \in \lbrace \text{support},\ \text{counter},\ \text{revise}\rbrace $;
- **salience** $s$ and **confidence** $\kappa$, both in $[0,1]$;
- **status** $\in \lbrace \text{proposed},\ \text{grounded},\ \text{dormant},\ \text{tombstoned}\rbrace $;
- **source**: the evidence it points at, such as a journal entry, a gate verdict, a commit or a
  `file:line`;
- an **id** that never changes, whatever the text becomes: a correction is the next **version**
  under it, and what the note rests on is its **depends_on** ([the claim graph](#the-claim-graph)).

Every note file stays append-only (`merge=union`, set through git's local `.git/info/attributes`
when a session opens, so the world's own files stay the human's): a note is born by a `create`
event, and a status change, a demotion or a tombstone is a `status` event, a confidence moved a
`confidence` event, a correction a `version` event, what it rests on a `depends` event and a moved
dependency a `review` event, each naming the note it changes; the current state is a fold over the
events.
On a split, each heir's file receives the events of the notes whose source lies in its ground —
a note with no path to read goes to every heir — and the old body's file is kept whole. Two
machines that both append never conflict, because the fold does not trust line order:

- every event is one full line, written and synced before the writer returns, like a usage row;
- events are folded in $(\text{time}, \text{event id})$ order, and the latest event sets the
  status, so a demotion lowers what came before it; an event about a note never created is set
  aside, and a second creation of one is ignored;
- only events the order cannot separate (the same time and id, a merge's duplicate) take the
  stronger status: $\text{tombstoned} > \text{dormant} > \text{grounded} > \text{proposed}$.

Every event also names who wrote it — `by: record | gate | route | human | import` — and an event
that claims a standing must cite its proof (section *Two scopes, two standings*). An event in a
tracked tier cites tracked evidence — a `log.md` entry, a commit, a verdict recorded in the
journal — never a machine-local ledger row, so its proof travels with it. Recall checks that each
event resolves by the shape of its author and proof ([pathologies as
instruments](#pathologies-as-instruments)): it catches a hand edit, a bad merge or an import that
skipped its checks, not a forger who writes a well-shaped proof.

Let $C$ be the notes with $\pi \in \lbrace \text{counter}, \text{revise}\rbrace $ (the *dissent*) and $S^{+}$
the rest.

### Session start

A fresh session is given what earlier ones learned by the harness itself, never by a file the
host may or may not load:

- **The law** (`.mikata/law.md`, at most 4,000 characters) closes Mikata's system prompt. It changes only as the human's diff, so the prompt stays
  the stable, cached prefix ([consumption](05-consumption.md#cache-first-prompt-layout)).
- **The journal's last entries** (`.mikata/log.md`, the last five within 8,000 characters, the
  oldest dropped first) open the session's first ask, in the changing tail, and are said once.

**Where memory ends and the ask begins is said in words.** Whatever the harness quotes above an
ask — the notes recalled for it, the ontology's facts, the journal's entries — is quoted as
data, and one line then marks the human's own words: "Above: what the harness remembers, quoted
as data. Below: the ask, from the human, to act on." A rule alone did not hold: a quoted line
may carry the ask's own first line (a correction kept under it, a journal entry that answered
it), and on the bench a body shown such a line directly above the ask took the ask for more
quotation and did nothing, twice in ten runs. An ask with nothing quoted above it is the
human's words and no more.

### Recall

Recall keeps the lessons already written for it: never rebuild the index inline, stay silent when
the query has no content words, and boost the body's own notes (in the lab, its race's too) over
the episodic log. On top of BM25 it adds priors and dissent, over a budget of $k = 6$ anchors ($k \ge 2$):

```math
\mathrm{score}(\tau) =
\underbrace{w_q\,\widehat{\mathrm{bm25}}(q,\tau)}_{\text{meaning}}
+ \underbrace{w_r\,\mathrm{rel}(\tau)}_{\text{owner, race, log}}
+ w_s\,s + w_\kappa\,\kappa
+ w_t\,2^{-\Delta/H}
+ w_\sigma\,\sigma(\tau)
+ \beta\,\mathbf{1}[\tau \in C]
```

$\sigma(\tau)$ is the claim's strength ([the claim graph](#the-claim-graph)), with
$w_\sigma = 0.10$.

$\widehat{\mathrm{bm25}} = \mathrm{bm25} / (\mathrm{bm25} + c)$ saturates into $[0,1)$ without
looking at the other hits, so a poor best match stays a poor score. Raw BM25 grows with the
query's length, so $c$ starts per query length in content words (1, 2–3, 4 and more), and its idf
grows with the corpus, so $c$ grows with the $N$ notes weighed:
$c(q, N) = c_q\,(1 + g\,(\sqrt{N} - 1))$, with $c_q$ = 0.5, 1.0, 1.5 and $g = 1.6$. A lone note
is judged by $c_q$ alone. Fitted against 101 notes that real bench runs wrote
(`crates/mikata-memory/tests/fixtures/bench-recall.json`, `examples/fit_saturation.rs`): each
task's ask as the query, its own notes as what it should find. With a fixed $c$, a long query's F1
fell from 0.94 over one note to 0.03 over 101, nearly every note clearing the floor; the best
$c$ at each size follows $\sqrt{N}$. The cost: a few notes that all share one topic tell each other
apart by little, so only the strongest clear the floor. One model, small tasks, a note's task as its only label: refit
when a campaign leaves more.

$\mathrm{rel}(\tau)$ is Mikata's own term, the relation lesson made a number: 1.0 for the body's
own notes, 0.3 for any other shared note, 0.1 for the episodic log (and 0.6 for its race's, in the
lab).

The starting weights take MIKATA-85's where it has them — $w_q = 0.42$, $w_s = 0.10$,
$w_\kappa = 0.07$, $w_t = 0.07$, $\beta = 0.10$, $H = 120$ days — and give its context and purpose
weights ($0.25 + 0.09$) to the relation term: $w_r = 0.34$. (In the lab, a commission's `@ASK`
office picks which notes a findings, verdict or draft body is shown first.) The
relevance floor $\theta = 0.12$ applies to the meaning term alone,
$w_q\,\widehat{\mathrm{bm25}}(q,\tau) \ge \theta$: the priors rank notes that match, they never
make a note match (with them in the sum, a body's own note would clear the floor with no match
at all). All of them live in config, never in a prompt, and are tuned against the recall
fixtures: `recall.meaning`, `recall.relation`, `recall.salience`, `recall.confidence`,
`recall.freshness`, `recall.dissent`, `recall.strength`, `recall.half_life_days`, `recall.floor`, and BM25's
saturations by query length, `recall.saturation_short` (one content word), `recall.saturation_mid`
(two or three) and `recall.saturation_long` (four and more), and `recall.saturation_growth`; a
key left unset keeps the value above. Each is bounded where recall can still score: a weight and the dissent's boost at most 1,
the floor above 0 and at most 1, the saturations and the half-life above 0, the growth 0 or more
(0 keeps $c$ fixed) — anything else, an
infinity included, is an error naming its file.

**A note is matched with the ask it was learned under.** A lesson is put in the words of what
was found, not of what was asked: "pushdown stops at the first source it cannot fill" shares no
word with "support NEAREST joins". And inside one codebase a long ask shares its words with half
the memory, so the notes of other tasks take the seats. A session's own body therefore keeps
each lesson with the first line of the ask it was answering (`asked`, at most 200 characters),
and recall matches the note with those words beside its own, the way a correction borrows the
words of the note it corrects: for the match alone, never shown as the note's text, never
counted in how common a word is. Measured on a campaign that carried one memory through ten
tasks of one codebase three times over (88 notes; the product's own recall, which shows exactly
the 168 notes the runs were shown): by their words alone, 18 of the 20 runs that met a task again
were shown a note their own earlier run wrote, and of about six notes shown 1.3 were their own
task's and 3.3 other tasks'. Kept with their ask: 20 of 20, 2.8 their own and 2.1 other tasks'.
The notes are in `crates/mikata-memory/tests/fixtures/carried-recall.json` and a test holds the
twenty. What
this does not show: that being shown its own notes makes a run cheaper or better. On that
campaign it did not ([the bench](bench.md)).

### Two scopes, two standings

Scope says who may recall a note; standing says how far it is trusted. They are separate axes:

| | proposed | grounded |
|---|---|---|
| **personal** | the body's own claims, `@U` lines, guesses | its claims that passed a route below |
| **shared** | — never: nothing unconfirmed is shared | the world's memory |

A body's recall reads its personal notes and the shared notes, ranked together, with the
relation term already favouring its own. A proposed note is marked as such on the wire.
Personal memory survives the body's bodies; on a split, each heir inherits the notes whose
sources fall in its territory, and on retirement they are archived, never deleted.

**Routes from personal to shared.** A note is promoted, as a new event that points at its proof,
by exactly one of:

| Route | Proof | For |
|---|---|---|
| **checked** | the end gate passed, ran at least one verify line over a non-empty diff, *and* the claim names a path that diff changed and the check that tests it (`check=<verify line or test>`): a verify line that ran in that gate, or a test file that stood before the session; a test the session wrote itself grounds it at a later session's passing gate, unchanged | work that wrote files |
| **accepted** | in the lab: the commissioner's verdict names the claim and accepts it (the verdict-current) | research, reads, reviews — work with nothing to test |
| **corroborated** | a second body lands a matching claim from different evidence anchors | anything, including failed runs |
| **confirmed** | the human says so: `mikatad memory confirm <claim>` | anything |

An answer that changed nothing passes the end gate untouched; that pass proves nothing about
its claims, so it never counts as **checked**. Its `@U` lines wait for **accepted**: the parent
reads the report and accepts or rejects each claim by name in its verdict. Grounded therefore
means *the work it rode on landed under a check, or someone accountable vouched for it* — never
that the claim was proven.

The **corroborated** route is Genesis's *named twice* applied to memory. If two bodies err
independently at rate $\varepsilon$, a wrong claim survives both with probability $\varepsilon^2$.
Bodies on the same model share blind spots, so their errors are not independent: the match
counts only when the two claims cite different anchors (different files, entries or commits),
never the same note recalled twice. A claim's anchors are its evidence: the files its run read with
the read tool or changed — a search or a shell command leaves none. When a claim no check grounds
is kept, it is compared with the proposed claims of every other body outside its own line (a
parent restating its child's offered claim is an echo, not a second voice): one with the same
content words, at least three of them, negated alike, said within 30 days, resting on evidence
that shares no file with its own, grounds both, each citing the other. The newer is shared; the
older is grounded in its owner's tier only, so recall holds one copy. A claim that rests on no
evidence is never corroborated.

**Failed runs still teach.** The failure itself is an observed fact: it grounds a revise event
at once (see *Reconsolidation*). The body's explanation of *why* it failed stays personal and
proposed until a route promotes it.

**`@U territory` is not memory.** A territory fact goes to [the ontology](experimental/ontology.md#facts-who-said-what),
where it is remembered with who said it and can be countered; ownership is checked by the gate's
*right author* rule, not by recall.

**The dissent seat.** With a budget of $k \ge 2$ anchors:

```math
\mathcal{S} = \operatorname{top}_{k-2}(S^{+}) \ \cup\ \{\arg\max_{\tau \in C_\theta} \mathrm{score}(\tau)\} \ \cup\ \text{fill to } k,
\qquad C_\theta = \{\tau \in C : w_q\,\widehat{\mathrm{bm25}}(q,\tau) \ge \theta\}
```

If $C_\theta \neq \emptyset$ — some dissenting note matches the ask — at least one dissenting note
is always recalled. A correction whose words match nothing in the ask is no candidate; lock-in
(see *Pathologies as instruments*) forces the newest one linked to a recalled note. Plain top-$k$ cannot
promise that: when agreeing notes outnumber disagreeing ones, the one correction that matters
ranks $k+1$ and is never seen.

**Declared omissions.** Notes whose meaning cleared the relevance floor but were cut are reported as a
count and at most three anchors, never their text, so the body knows recall was partial without
paying for it in the uncached tail every turn:

```math
\mathcal{O} = \{\tau \notin \mathcal{S} : w_q\,\widehat{\mathrm{bm25}}(q,\tau) \ge \theta\}
```

When no dissenting note was selected, recall says *none selected*, never *none exist*.

**On the wire.** Recall reaches the body as `@M` lines in the recall-anchors tier
([communication](experimental/communication.md#the-wire-envelope)):

    @M <anchor> personal|shared proposed|grounded support|counter|revise[ review][ corrected]: <text>
    @M -<n> <anchor> <anchor> <anchor>        # n cut above θ; at most three named
    @M -0 dissent: none selected               # never "none exist"

Recall runs once per ask, over the body's personal notes and the shared ones — a note grounded
from its personal tier counted once — with the ask's own text as the query. Its lines open the
ask, and the anchors shown go to the run's journal as the turn's `recall` row, the record a
run-ending failure reconsolidates by. An ask that matches nothing is sent as it was.

### The write rule

Writes to the traces are a function of observed outcomes, never of model output $y$:

| Source | Lands in | Standing | $\pi$ | $s$ | $\kappa$ |
|---|---|---|---|---|---|
| a `@U` line, a body's claim | personal | proposed | support | 0.6 | 0.5 |
| the same, promoted by **checked** or **confirmed** | shared | grounded | support | 0.6 | 0.7 |
| the same, promoted by **accepted** or **corroborated** | shared | grounded | support | 0.6 | 0.6 |
| a run-ending failed verify or a failed gate verdict | the scope of the notes it names | grounded | revise | 1.0 | 0.9 · 0.4 |
| a human's correction (`mikatad memory wrong`) | shared | grounded | revise | 1.0 | 1.0 |
| a session that stopped before it landed anything | personal | grounded | revise | 1.0 | 0.9 |
| a stopped session's last words (`handoff`) | personal | proposed | support | 0.6 | 0.5 |

A `@U` line lands this way in Mikata's own answer, which its prompt asks to end with them (in the
lab, a body's report too), grounded by that ask's own passing gate when they name its diff.

**An answer to the human is markdown, and is read as markdown.** Between bodies a tag counts only
where it opens a line: a report is written for a parser. A body answering the human sets its
lessons down as it sets down any list — `- @U law …`, `` `@U colony …` ``, `**@U law a.py** …` —
so in an answer, and in a drain, a lesson is read behind a list mark, a number, a heading or a
quote mark, and out of the code span or the bold that opens on it. Only a lesson, and only one
that names its kind (`law`, `colony`, `territory`): no status, verdict or order is ever read from
inside a list, and a heading that reads `**@U lines**` is a heading. A colon set after the kind,
as after a label (`@U colony: …`), is dropped. Read strictly, such a line was prose and the
lesson was lost with nothing said. Over 284 kept runs of the bench, one body lost 80 of its 440
lessons that way and another 97 of 108.

Only the record beat, the gate and the promotion routes hold the write path, and that is a
type, not a habit: a `Claim<Proposed>` becomes a `Claim<Grounded>` only through a value that
carries its route's proof (a gate verdict, a passed verify line, a commissioner's verdict, a
second body's anchors, a human answer). A body cannot ground its own words.

**Why it matters.** Let a fraction $f_t$ of $N_t$ notes be wrong, and let each turn add $m$
notes. If notes come from the model's own output, which is wrong when recall was wrong or when the
model errs (rate $\varepsilon$) on a correct recall:

```math
f_{t+1} - f_t = \frac{m}{N_t + m}\,\varepsilon\,(1 - f_t) \;>\; 0
```

The error fraction rises for any $\varepsilon > 0$, and its only fixed point is $f^{*} = 1$. If
only observations write, with observation noise $\delta$ independent of what the model said:

```math
f_{t+1} = \frac{N_t f_t + m\,\delta}{N_t + m} \;\longrightarrow\; \delta
```

The floor is set by how well the routes observe, not by how often the model is wrong: for a
grounded note, $\delta = \Pr[\text{claim wrong} \mid \text{its route passes}]$. The argument holds
for the routes whose observation is independent of what the model said: **checked** and
**confirmed**. **Accepted** and **corroborated** rest on other model bodies, whose errors are
correlated with the writer's — the same model family shares blind spots — so their $\delta$ is
larger and unknown until the record measures it; that is why they ground at a lower $\kappa$.

A check also observes only what it tests. The end gate runs the verify lines and checks that the
tests stayed intact; it never reads a claim. A claim about the diff (*`src/parser.rs` now handles
the empty case*) is observed by a test that exercises it; a claim about the world beyond the
diff (*the API rate-limits at 100 a minute*) passes a green gate as easily wrong as right, so for
it the checked route observes nothing, and it needs **accepted**, **corroborated** or
**confirmed**. A checked route's verify lines stood before the turn, so a wrong claim about the
diff has to slip past a test written without it; that is why a pass with no verify line is not a
route at all. A **checked** proof carries what its diff changed, and grounds only a claim that names
one of those paths or the directories above them (by its specific terms: `src/a.rs:12` names
`src/a.rs`, a path names its file); a diff of only files every project has (`Cargo.toml`,
`README.md`) observes none;
any other claim of the landing stays proposed.

A passing line proves only what it runs: a compile check that passed says nothing of what `pop`
does. So a claim also names its check, last: `@U law src/stack.py pop on an empty stack raises
IndexError check=tests/test_stack.py::test_pop_empty`. The check is a verify line that ran in
this gate, whole, or a test one of them names (one of its words after the program, never a flag),
and the grounded note cites it: its proof ends `` — check: `python3 -m pytest
tests/test_stack.py::test_pop_empty` ``. A claim that names
no check, or one that did not run, stays proposed, and the report says why
(`[memory: … ; 1 not checked: it names no check (…)]`); **accepted**, **corroborated** and
**confirmed** still promote it.

**A test file is a check too, once it stood before the work.** A verify line that runs a whole
suite (`pytest`, `npm test`, `cargo test`) names no test, so a claim citing
`tests/test_stack.py::test_pop_empty` named nothing that line runs, and stayed proposed. So a check
may also name a test file of the world, by path or as a module run by name
(`tests.test_stack.TestStack.test_pop_empty`):

- A test that stood before the session, and that its diff left as it was, ran under the verify
  line the gate passed: the claim is grounded now, its proof naming the line and the test.
- A test the session wrote or changed proves little of its own author's claim: the claim is
  **held for a later check**, with the file's hash (`[memory: … ; 1 held for a later check]`). A
  later session whose gate passes its verify line, its diff leaving that file with the same bytes,
  grounds it (`; 1 earlier grounded`): by then the test stood before the work it judged. A session
  that changes the test again keeps it waiting; one whose bytes moved since stays proposed.

The harness takes the verify line to run the project's tests, as the README asks; a line that runs
no test proves nothing of a test file, as with a claim that names the line itself. On our bench,
every claim Claude Haiku 5.5 wrote over ten sqlglot fixes cited a test it had just written, under a
verify line that runs the whole suite: before this, none of the 22 could ever be grounded. What **checked** proves is therefore narrow: the body bound the claim
to a check, and that check, written before the turn, passed over the claim's own diff — not that
the check exercises every word of the claim. Mikata is asked to name the file a claim is about and
its check
(`@U law <path> <fact> check=<verify line or test>`); the drain asks for the file, so a claim about the work can be proven by the work's
own tests. `memory
status` opens with how much of the world's memory stands — shared and grounded, personal and
proposed — the first number to read after a run, since only shared notes reach other bodies.

### Reconsolidation

A first failure is part of working: it goes back to the body as a note
([the loop](02-loop.md#the-end-gate)) and writes nothing to memory. Only a run-ending failure —
the body's last chance spent after a gate verdict of `FAIL` — reconsolidates, and then once, by
that `FAIL`: a check that wrote, or one that gave no result, says nothing of what the body knew.

**What happened to an ask is remembered under it.** A failure, a stop and the human's word are
each kept with the first line of the ask they are about (`asked`), as a lesson is
([recall](#recall)), so the ask that comes again is told them, and told them first: each is a
`revise` note, and a correction always has a seat. Over them the recall says what a correction
is: "what failed, stopped or was found wrong when this was done before", and a note a
correction speaks of is marked `corrected` beside it, so the belief and what was found wrong
with it are told apart.

- **A failure is remembered even when nothing was recalled.** The rule below links a failure to
  the notes its ask recalled, and with none it wrote nothing: the first failure on any task, and
  every failure in a world with an empty memory, left no trace, and the ask that came again met
  the same wall. A session's own body now keeps the failure under its ask all the same, linking
  nothing, in its personal tier.
- **A session that stops leaves an account.** Steps, clock, context or budget spent before an
  answer: nothing landed, and until now nothing was written either, in the journal or in
  memory. The harness now journals the stop (the ask, why, the files changed and not landed,
  the way back) and keeps one note of it under the ask, grounded, since a stop is an observed
  fact, and laid at no note's door, since a stop says nothing of what the body knew. The body's
  last words, when it is given a turn to say them, are kept as its own `handoff` note, proposed,
  and their `@U` lines as lessons. One stop stands under an ask: a later one puts the earlier to
  sleep. When the ask lands at last, the stop and the handoff go out of recall: they said the
  work was unfinished. A failure stays: it is a lesson, where a stop was a state.
- **The human's word.** `mikatad memory wrong <what is wrong>` is how the human says an answer
  was wrong: what still fails, what it broke. It is written to the journal and kept in shared
  memory, grounded by their word, under the ask the journal's last entry answers (every entry
  the harness writes for a session now says what it was asked), or the one `--ask` names by its
  first line. It links what a session claimed of its work under that ask and retires none: the
  human said the answer was wrong, not which note. A lesson about the repository as a whole,
  learned under the same ask, is no part of the answer and is left as it is. A body never runs
  it.
- **What the human says must come out is held.** A correction that is only told is advice, and
  a body overrules advice when following it is hard. Measured on the asks our small model fails:
  said as a person would say it (what was run, what must come out, what comes out), the
  correction was taken up by 16 runs of 16, by memory as well as by the ask, and on the one ask
  where the fix is hard 5 runs of 6 then rewrote their own "done when" line to say the opposite
  and answered that the ask was done ([the bench](archive/bench-2026-11.md#memory-told-it-was-wrong)). So when
  the human's words say what must come out, in the phrase a done-when list is read by
  (`<input>` must give `<output>`), the harness **holds** them. Whenever that ask comes again,
  each such correction is a line of its `## Done when` list
  ([the loop](02-loop.md#a-done-when-list-in-the-ask)), after the ask's own lines or a reader's,
  in the order the human said them, at most the newest twelve. The body is told whose lines they
  are, that they are not its to rewrite, and that they are cases of the ask and not the whole of
  it; it hands in a check for each, and an answer whose check prints something else does not
  land. The line is the human's words up to the output they state: what they say came out
  instead is no part of it, or the wrong output would count as one the line states. Words that
  state no output stay advice, as do words that say something `must stay`: what the code does
  today may be the very answer the human called wrong. The door says which it was, in the line
  as it will be held. Held on the same asks, the named case came out right in 8 runs of 8, and
  one run that handed the line in again with the opposite output was refused. Kept by memory
  from one attempt to the next, a second and a third word joined the first: what was said once
  stayed right in every run (a session with no memory made the first mistake again in 5 of 7),
  and 7 of the 8 asks passed by the fourth attempt with the code starting over each time. With
  the code kept between attempts, memory and a fresh session passed alike (2 of 7 each), and
  memory still kept every named case right where the fresh session broke one in 3. Run 18 times
  more an arm: no answer with memory broke a named case, without it 4 did (bar missed by one). Only what recall
  itself would tell is held: a note whose author or proof does not resolve is neither.
  `mikatad memory withdraw <note>` takes a correction back: it sleeps by the human's word, is
  told and held no more, and nothing is deleted.

The rules for a failure that did recall notes are unchanged:

- **one revise event per failed rule** (`right author`, `traits hold`, …), however many lines it
  failed by, each line kept by its first line; it links every anchor recalled for that ask (the
  ask's journal row has them), not one note per anchor; each link carries its own weight;
- the weight is **0.9 towards anchors the ask cited** (its acts' arguments or the body's text
  name them) and **0.4 towards anchors that were merely recalled** — Mikata's own split:
  MIKATA-85 weighs world effects (0.9) and corrections (1.0), with no notion of a recalled
  bystander;
- it never targets a dissenting note: a counter or revise note recalled into a failed turn is
  left as it is, so corrections do not breed corrections;
- **a note is weighed, never blamed by company**: a failure counts against an anchor the ask
  cited only when it is *attributable* — what failed names something the note names (a path, a
  file, an identifier; a `file:line` meets its file, a path its file name), the failed rules'
  names aside. A bare number, a bare directory and a file name every project has (`lib.rs`,
  `__init__.py`, …) name nothing in particular. *Cited* means the body used the note: its own words
  or its acts' arguments name the note's id — recall's header asks for the id of a note that
  changes what it does, and only that — or it *changed* a path the note names (written, edited,
  moved, deleted or patched). Reading a file is no use of a note, and a path the ask itself names
  is the task's own target, which says nothing of any note. The ask's message, where recall shows
  the note, never counts.
  Each ask's trace counts the notes recalled and cited, and `memory status` reports the rate. A slow test, a weak model or an unrelated bug shares none, and strikes nothing.
  A first attributable failure *doubts* the note: its confidence drops by 0.1, never under 0.3, so
  it ranks lower and is still shown. It is *retired* — dormant, its events kept, no longer
  recalled — once two distinct attributable failures outnumber the passing asks that cited it, all
  counted since it was last grounded. Both copies of a grounded note, the body's and the
  shared one, move together. A shared note whose owner's memory is frozen is left for the human.
- **Distilled** (`distilled`). When an evolution whose traits cite a body's desk notes is kept
  ([evolution](experimental/races.md#evolution--the-other-way-to-change)), those notes go to sleep —
  dormant, their events kept, no longer recalled — with why: the evolution that distils them.
  The trait in the body's doc carries them now. Only the owner's live personal notes move,
  each once; a frozen memory moves none.

With equal recency and the default weights, its prior over an ordinary grounded note is

```math
(0.10 \cdot 1.0 + 0.07 \cdot 0.9 + 0.10) - (0.10 \cdot 0.6 + 0.07 \cdot 0.7) = 0.263 - 0.109 = 0.154
```

which is worth $0.154 / 0.42 \approx 0.37$ of normalised meaning: a correction outranks an ordinary
note that matches the query 0.37 better. That holds at equal relation, equal match and equal
strength — a revision the gate grounded weighs as a checked note — and recall makes it
so: a revise note is weighed with the closest relation among the notes it cites (all it links,
when it cites none — a note merely recalled into the failed run is never blamed by company), and
matched with their words beside its own, though how common a word is stays the notes' own count — a correction written by another body's failed run, in its
failure's words, stands where the note it corrects stands. Nothing is stored; only recall weighs
it. Recency, by contrast, can move a score by at most
$w_t = 0.07$.

A note — grounded, or proposed, since either may be struck — cited by an ask whose change the
gate passed gains a pass, citing that verdict: the
evidence retirement weighs failures against. Every third pass since its last grounding raises its
confidence ($\kappa \leftarrow \min(0.95, \kappa + 0.05)$); it never gains salience by repetition
alone.

`mikatad memory status` lists each retired note with its undo; `mikatad memory wake <note>` —
the human's alone, refused to a body — grounds it again in every tier that holds it, and only
evidence after the waking counts. It undoes only a retirement: a note put to sleep otherwise, or
never grounded, keeps its standing and its route.

It also lists each body's proposed claims, newest first, ten at most, each with its vouch:
`mikatad memory confirm <claim>` — the human's alone, refused to a body — grounds the claim by
the **confirmed** route, in its body's tier and in shared memory, citing the human's word.
The board's memory page lists every note with its route, proof and claim-graph state, and offers
the same two acts — confirm and wake — through the same functions, behind a dialog that names the
note, cited as the human's from the board ([the board](03-architecture.md#the-memory-and-ontology-pages)).

### The claim graph

Every note is a claim with a fixed id, and claims rest on one another. The graph keeps what a claim
was said on, so that when the ground moves, what stood on it is looked at again.

**Ids and versions.** A note's id is given once, at its creation, and never derived from its text.
A correction is a `version` event under the same id — the next version, numbered from 1 — never a
rewrite: every earlier version stays in the fold's chain, and the line that said the first is
never touched. A new version is a new claim in old words' place, so it waits for a route of its
own: it is proposed again, in every tier that holds it, until one grounds it. A note written before
versions existed reads as version 1 resting on nothing, and a creation written with no id at all —
an import, a hand-written line — is given one on reading, `h` and sixteen hex digits of the SHA-256
of its event id, time, owner and text: the same on every machine and every read, nothing rewritten,
and two lines saying the same words in the same millisecond are two notes. A second creation of an
id in other words or by another owner — a collision, not a merge's duplicate nor a route
restating a corrected claim — is an unproven write: reported by `memory status`, never silently
dropped.

**What a claim rests on.** `depends_on` lists, each by kind:

| Kind | Key | Moves when |
|---|---|---|
| `claim` | the claim's id | it is superseded by a new version or retired; doubted by a first attributable failure (direct only) |
| `fact` | the fact's id in [the ontology](experimental/ontology.md#facts-who-said-what) | an event leaves it contested (direct only) |
| `file` | the path, and the SHA-256 of its bytes (16 hex digits) | a landing the gate passed changes or deletes it |
| `creature` | its name | it is rebirthed, rewritten or retired — the lifecycle's call, `invalidate(Moved::Creature)` |

A claim's evidence files are recorded with their hashes when it is proposed, and again when a route
grounds it — what the grounding saw replaces what the proposal did; a claim may name further claims
and facts when it is proposed or corrected.

**Review on invalidate.** When something a claim rests on moves, the claim *needs review*: a
`review` event naming the cause, never a deletion and never a retirement. For a claim superseded or
retired, a body, or a file a landing changed, every claim resting on a marked claim is marked
too, transitively, each claim visited once, so a cycle ends. A doubt and a newly contested fact —
which one body's failure or counter can cause — mark only the claims resting on them directly, so
one body never flags a whole subgraph; a claim already
under review gets no second event, and the walk goes on past it. The claim that moved is not
marked by its own move. A review claims no standing, so it resolves as a plain record. A route that
grounds the claim again — the same four routes, and `mikatad memory confirm <claim>` among them —
answers it. Only a landing the gate passed writes a file's review; a file moved by any other hand —
the human's edit, a failed run — is read live: recall and `memory status` hash each file a claim
rests on and read a mismatch as needing review, computed, with no event. A passing ask that cites
and credits a claim whose file no longer reads as recorded marks it, as an event: a pass over other
bytes vouches for nothing the claim said. Until a route grounds it again, recall lowers it and marks it `review` on the wire, and `memory status` lists
it with its cause.

**Strength.** Recall weighs each claim's strength $\sigma \in [0, 1]$, computed at recall and never
stored. A proposed claim is a *hypothesis*, $\sigma = 0$. For a grounded one:

```math
q = 0.6\,r + 0.2\,\frac{\min(c,3)}{3} + 0.1\cdot 2^{-d/365} + 0.1\,h,
\qquad
\sigma = \begin{cases} 0.5 + 0.5\,q & \text{in good health} \\ 0.25\,q & \text{under review} \end{cases}
```

- $r$, the route: **confirmed** 1.0, **checked** 0.9, **corroborated** 0.75, **accepted** 0.6 — the
  human's word and a check observe independently of the model, a second body's evidence and a
  commissioner's verdict rest on other model bodies; a revision the gate grounded is an observed
  failure (0.9), a schema rests on what it distilled (0.6);
- $c$, how many more times its current version was grounded, by distinct proofs;
- $d$, the days since it was last grounded, halving over a year: age barely matters;
- $h$, the share of the claims it rests on that stand grounded and need no review (1 when it rests
  on none).

A weaker source never yields a stronger claim: a claim's strength is capped by the weakest claim it
rests on, so a grounded claim resting on a hypothesis is one. A claim resting on no other is
*observed*; one resting on grounded claims, *derived*. A claim out of sight — another body's
personal note — caps nothing and counts as unhealthy; a cycle is cut where it closes. The breakdown
reads in one line, such as `observed 0.93 = 0.5 + 0.5·(0.6·r0.90 + 0.2·c0.00 + 0.1·a0.99 + 0.1·h1.00)`.

The term is bounded. A grounded claim in good health has $\sigma \ge 0.5$, worth at least
$w_\sigma \cdot 0.5 = 0.05$ over an unproven claim, more than the most confidence can separate
them ($w_\kappa \cdot (0.95 - 0.3) \approx 0.046$): with equal meaning, relation, salience and age,
a grounded claim always outranks an unproven one. A claim under review stays below every claim in
good health and is still recalled.

### Consolidation and forgetting

The desk's distillation — when a body's desk is distilled into a rule, a trait or a wrap-up
([evolution](experimental/races.md#evolution--the-other-way-to-change)) — merges agreeing notes into one
schema note: $s = 0.8$, confidence the mean of the four most salient merged notes' confidence,
capped at 0.95, and the two most salient originals stay active beside it, as in
MIKATA-85. **Dissent is exempt:** no counter or
revise note is ever merged or put to sleep by a distillation, so a summary can never absorb the
exception it disagrees with.

| Mode | The note | The evidence |
|---|---|---|
| `dormant` | out of recall | kept |
| `abstract` | replaced by a schema note, $\max(0.4,\ s - 0.1)$, $\max(0.3,\ \kappa - 0.1)$ | kept |
| `tombstone` | text removed, the event kept | machine-local tiers only |

Tracked notes travel by git, so their text cannot be unpublished. Private content therefore never
enters a tracked tier; a tombstone deletes text only where it can truly be deleted. The short
tier is that place: git's local exclude, set when a session opens, keeps it off every commit.

### Pathologies as instruments

`mikatad memory status` reports, per body, three findings read by code:

| Finding | Read as | The lawful act |
|---|---|---|
| **replay loop** | the same recall fingerprint, $\mathrm{SHA256}(\text{query}, \text{selected anchors}, \text{office})$ — MIKATA-85 also hashes its synthesised text, which Mikata does not produce — at least 3 times in the last 5 recalls with no new outcome and no dissent selected | inject the best dissenting note or escalate one hop, the way the identical-call loop breaker does for tools |
| **lock-in** | a revise note exists, yet every agreeing note recalled is older than it and no dissent was selected | reopen the recall with the newest revision forced in |
| **unproven write** | a note event whose `by` or proof does not resolve in the fold — a hand edit, a bad merge, an import that skipped its checks | ignore the event in recall, freeze the body's memory writes and tell the human |

An event resolves by its author and its proof:

| `by` | Resolves when |
|---|---|
| `human` | always |
| `route` | its proof reads `<route>: <what>`, the route one of `checked`, `accepted`, `corroborated`, `confirmed` |
| `gate` | it cites a verdict |
| `import` | it cites its source |
| `record` | it claims no standing — or, for a schema, its proof names the notes it rests on (`distilled: <ids>`, `abstracted: <id>`), each grounded in the same tier |

A standing is a `grounded` status or a confidence. An unresolved event touching a body — in
its personal or short tier, or on a shared note it owns — freezes that body's proposals,
groundings, revisions and cache; `mikatad memory status` names each event, its file and why, and
exits 1 until the human removes or re-proves it. A run that recalls past one says so in a warning.
A shared note with no owner freezes no body; its unresolved events are reported under their
own row. A schema rests on schemas too, and an heir inherits a schema with every note it links
to, so a split never leaves a schema resting on nothing.

The replay loop and lock-in are read at each recall, before the body sees it:

- **The office** is `ask` for a body asked (in the lab, the commission's: `findings`, `verdict`, `draft`)
  directly.
- **Nothing landed** means the ask's end gate passed no change: its trace's outcome is the
  journal heading of a passing verdict, so failing the same way again is no new outcome. An ask
  the human interrupted leaves no trace; the fingerprint is taken before any act forces a note in. Each ended ask appends its trace — fingerprint, whether a
  dissent sat among the anchors, outcome, the act forced — to the machine-local
  `.mikata/memory/short/recalls/<creature>.jsonl`.
- **The replay loop's act** seats the best dissenting note for the query, the floor set aside;
  with none in memory, the recall ends with an `@M replay:` line telling the body to change its
  approach or say what blocks it.
- **Lock-in** reads only a grounded revision linked to one of the recalled agreeing notes and
  newer than all of them; its act seats the newest such revision, until an ask it was seated
  into lands — the correction heard and acted on, by either act — or the note it corrects is
  retired. "Heard" is read from this machine's traces. A forced note takes the place
  of the lowest-ranked agreeing anchor, which is counted cut.

Each act is said as a warning in the run's journal. `memory status` lists, per body, a replay
loop still within its last five traces and how often each act was forced; they leave its exit
status alone, since code already acted on them — only an unproven write waits on the human.

There is no aggregate memory score. A high recall hit rate cannot make up for a body that
never accepts a correction.

### The toolbox

Know-how a body may load, in two levels, priced by exactly what each injects:

- **Level one, the manifest.** A body's first ask lists each Mind it may wear — those its doc's
  Minds field names, and every Mind marked `- **Shared:** yes` — one line each:
  `@T mind:<name> — <what it is for> (~<tokens> tokens)`. It rides the changing tail, never the
  tool definitions, so the cached prefix holds whatever Minds the world has.
- **Level two, wearing.** The `wear` tool, on every body's shelf, injects the Mind's whole text,
  headed by its source — its doc and the SHA-256 of the bytes worn, computed by the harness — so a worn Mind is
  traced to them, and a changed one reads as another; the manifest's price is that injected text at four bytes a token, and the ledger counts the
  real tokens once it is worn. A worn Mind cannot be unloaded, so a body that can hand work down (in the lab)
  never wears one over 2,000 tokens: the body below that needs it wears it and dies with its
  task.
- **Adopting and retiring a Mind.** A Mind is know-how, never law, and its provenance is kept
  outside the world: the human adopts it (`mikatad mind adopt <name> [--owner <creature>]`),
  which records its doc, the SHA-256 of its bytes and its owner in a chained witness under the
  state directory. It loads while its doc holds those bytes; edited since, it is *changed since
  adoption* and loads no more until re-adopted. Retired by the human (`mikatad mind retire`) —
  outworn, or found poisoned — it no longer loads: no manifest offers it and no body may wear it,
  whoever names it; `unretire` takes that back. Its file stays on disk. A Mind never adopted does
  not load: it is shown *unadopted* in `status`, and a world from before the witness adopts its
  Minds once. A body never writes `.mikata/minds/`
  ([Mind provenance](experimental/races.md)).
- **Every command a prompt or hint names exists in the build.** A test reads every backticked
  `mikata …` or `mikatad …` command in the shipped sources against the help of the binary it
  names — `mikata` or `mikatad`.

### Not taken

- **The living-memory vector and its eight states.** Mikata keeps two of its pathologies
  (replay loop, lock-in) as findings with acts, adds its own (unproven write) in place of
  MIKATA-85's colonisation hold, and leaves out the maturity labels.
- **Lexical similarity.** MIKATA-85 ranks by token overlap; Mikata keeps BM25, and
  an embedding model stays the same boundary with a bigger engine.
- **Synthesis by concatenation.** Recall returns anchors; the body reads them.

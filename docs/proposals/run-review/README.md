# Mikata run review proposal

A design review of 0b94712d. The [terminal](tui.png) and [board](board.png) are static concepts with illustrative data. The goal is to let someone returning to a run answer three questions in one glance. Did the change land? What evidence supports that? What needs me?

## Implementation status

The [terminal](../../img/tui/dashboard-dark.png) now uses subdued frames and a compact verdict.
The [board](../../img/board/sessions-dark.png) includes Conversation, Review and Changes for
sessions and journals. See [Review a run](../../03-architecture.md#review-a-run) for the shipped
controls on this branch. The action queue, correction preview and user study remain proposals.

## What to keep and change

The original layouts gave raw output and panel borders much of the visual emphasis. Both already have useful evidence. Keep the fonts, brand gradient as a thin accent, existing views, keyboard controls, approvals and full history. Give the most space to the outcome and the first actionable exception.

## [M15 — Run review](https://github.com/Kaginari/mikata/milestone/19)

| Step | Scope |
|---|---|
| [#530](https://github.com/Kaginari/mikata/issues/530) | Separate failed and unverified checks |
| [#531](https://github.com/Kaginari/mikata/issues/531) | Keep the terminal verdict readable in narrow columns |
| [#532](https://github.com/Kaginari/mikata/issues/532) | Build the board review view |
| [#533](https://github.com/Kaginari/mikata/issues/533) | Preview and keep corrections |
| [#534](https://github.com/Kaginari/mikata/issues/534) | Validate both clients |

## Delivery order

1. **Establish the evidence available.** Replay a successful run, failed check, unavailable verifier, interrupted run and pending approval through both clients. Map the existing wire events to the same expected labels in fixtures. Separate whether work landed from what was tested. Include an unchecked pass (changes with no verify line run) in the fixtures. It must never claim verification. Never infer that changes were held from a failed test alone. Show expected and actual only when recorded explicitly. If a check cannot be linked to a requirement, show it separately. Keep the original sanitized output accessible. Start without a wire change.
2. **Terminal first.** In mikata-tui's view, transcript, gate and sidebar modules, group routine reads and edits into expandable summaries. Put the verdict and failing case immediately above the composer. Retain the newest event during execution. Preserve scroll position when reading history. Keep pending approvals in front with scope and command visible. At 80×24 move file details behind expansion. At 120×36 show a slim sidebar. Snapshot both sizes, Focus and Advanced, long paths, Unicode and no-color output. Verify Alt+Up/Down and Ctrl+T still select and expand cards.
3. **Board review.** Start in Session.tsx and session.css. Keep Conversation as the live view. Add Review and Changes for the selected run. Group sessions awaiting action above recent history. Select a failed row to reveal the exact check, output and file when known. Collapse successful runs to a short summary. At 390px stack details under the selected row and move navigation into a drawer. Preserve the selected run on refresh. Test keyboard navigation, focus restoration, reconnect and replay without duplicate announcements.
4. **Correction parity.** Reuse the terminal's preview, keep, drop and withdraw semantics. Check server support before exposing controls. Bind the preview to the original session and answer, reject stale submissions, and make retries idempotent. Persist only on explicit Keep. Show the scope and withdrawal action. Never run a proposed command on preview. If a held run has no eligible answer, offer a follow-up instead of Keep. Test from both clients against the same session.
5. **Validate before switching defaults.** Compare current and proposed views on equivalent replay fixtures in alternating order with five users. Target four of five identifying the outcome and failed case within ten seconds without help on each surface. Require zero mistaken approvals or unverified runs called passed. Track time to open evidence and correct an answer. These are proposed targets, not measured results.

## Research priorities

- [Screens 87 and 88](https://github.com/Kaginari/mikata/blob/main/bench/screens.jsonl) resolve the earlier question about disabled units. On Haiku the bare setup passed 11/16 versus 14/16 with defaults, but it injected seven disabled-unit messages. The silent comparison recorded on 11 December reached 15/24 versus 17/24, meeting the preset threshold. Use the bare loop as the reference. The result does not isolate a memory benefit. Report elapsed time and cost per pass alongside passes, by model.
- [Roadmap](../../roadmap.md) reports a wrong value visible in 18/26 failures in the before/after output. Make that evidence easy to inspect. The automated retry experiment missed its threshold. Keep retries manual. A separate correction experiment got the named case right 8/8 times, with 7/8 whole tasks passing by attempt four. Test whether board users can express an equally precise correction.
- Thirty runs produced 28 copies of one fact. Group exact repeats within the same scope and retain source observations, contradictions and withdrawal history. Compare prompt tokens, passes and cost on kept checkouts before changing recall. Avoid treating repetition as independent support.
- [DIKWP-MESH analysis](../../experimental/research/dikwp-mesh.md) suggests surfacing individual conflicts. Try a specific warning when a kept correction and observed output disagree. Avoid a combined confidence score. Leave ontology expansion and collective modes in the lab.

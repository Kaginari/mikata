//! Replay compaction: a pure function over a copy of the conversation. Old tool outputs fold to
//! a caption; every block that carries meaning — the text, the tool calls, the thinking bound to
//! them — stays. The journal is never touched: compaction shapes only what is sent.

use std::collections::{BTreeSet, HashMap, HashSet};

use mikata_provider::{Block, Message, Role};

/// The last exchanges kept whole when a run compacts.
pub const KEEP_RECENT: usize = 4;

/// The tools that change the file their `path` names. A `move` changes its `from` and its `to`;
/// a `patch` names its files inside its diff, so any patch is taken to change every file read
/// before it.
const CHANGES: [&str; 4] = ["edit", "multiedit", "write", "delete"];

/// The reads a fold leaves whole: the newest `read` results, newest first, while they fit in
/// `budget` bytes (the run gives it the bytes a fold must take out to be worth making) — each window once (its newest copy), and none of a file changed after
/// it was read. Folding a read the body is still working from only sends it back to read the
/// same lines again: with a short context line on a big file, a run read 46 windows of one file,
/// each fold taking out the windows it had just read (bench step 76).
#[must_use]
pub fn kept_reads(messages: &[Message], budget: usize) -> BTreeSet<String> {
    let sizes: HashMap<&str, usize> = messages
        .iter()
        .filter(|m| m.role == Role::User)
        .flat_map(|m| &m.content)
        .filter_map(|b| match b {
            Block::ToolResult {
                tool_use_id,
                content,
                ..
            } => Some((tool_use_id.as_str(), content.len())),
            _ => None,
        })
        .collect();
    let calls = messages
        .iter()
        .filter(|m| m.role == Role::Assistant)
        .flat_map(|m| &m.content)
        .filter_map(|b| match b {
            Block::ToolUse { id, name, input } => Some((id.as_str(), name.as_str(), input)),
            _ => None,
        })
        .collect::<Vec<_>>();
    // A file as a call names it: its path, without a `#symbol`.
    let path = |input: &serde_json::Value, key: &str| {
        input
            .get(key)
            .and_then(|p| p.as_str())
            .map(|p| p.split('#').next().unwrap_or(p).to_string())
    };
    let (mut kept, mut changed, mut windows, mut room) =
        (BTreeSet::new(), HashSet::new(), HashSet::new(), budget);
    for &(id, name, input) in calls.iter().rev() {
        match name {
            // Every read before a patch may be stale: none of them is kept.
            "patch" => break,
            "move" => changed.extend(["from", "to"].iter().filter_map(|k| path(input, k))),
            n if CHANGES.contains(&n) => changed.extend(path(input, "path")),
            "read" => {
                let Some(file) = path(input, "path") else {
                    continue;
                };
                // The window as asked: the path (with its symbol) and its range.
                let window = ["path", "offset", "end", "limit"]
                    .map(|k| input.get(k).map(ToString::to_string));
                let size = sizes.get(id).copied().unwrap_or(0);
                if changed.contains(&file) || !windows.insert(window) || size > room {
                    continue;
                }
                room -= size;
                kept.insert(id.to_string());
            }
            _ => {}
        }
    }
    kept
}

/// Whether a result in the folded part is sent folded: a long one that is not a kept read.
fn folds(block: &Block, kept: &BTreeSet<String>) -> bool {
    matches!(block, Block::ToolResult { tool_use_id, content, .. }
        if content.len() > 200 && !kept.contains(tool_use_id.as_str()))
}

/// The conversation as sent: every tool result in `messages[..upto]` folded to a caption.
#[must_use]
pub fn fold(messages: &[Message], upto: usize) -> Vec<Message> {
    fold_keeping(messages, upto, &BTreeSet::new())
}

/// [`fold`], leaving whole the results `kept` names: the reads chosen by [`kept_reads`] when the
/// fold was made. The run keeps that choice until its next fold, so what it sends before the
/// fold mark stays the same bytes between folds and the cached prefix holds.
#[must_use]
pub fn fold_keeping(messages: &[Message], upto: usize, kept: &BTreeSet<String>) -> Vec<Message> {
    messages
        .iter()
        .enumerate()
        .map(|(i, m)| {
            if i >= upto || m.role != Role::User {
                return m.clone();
            }
            let content = m
                .content
                .iter()
                .map(|b| match b {
                    Block::ToolResult { tool_use_id, content, is_error, cache, references } if folds(b, kept) => Block::ToolResult {
                        tool_use_id: tool_use_id.clone(),
                        content: format!(
                            "[folded: {} lines of earlier output — call the tool again if you need it]",
                            content.lines().count()
                        ),
                        is_error: *is_error,
                        cache: *cache,
                        // A deferred tool once loaded stays loaded: its reference is kept.
                        references: references.clone(),
                    },
                    other => other.clone(),
                })
                .collect();
            Message { role: m.role, content }
        })
        .collect()
}

/// Where to fold up to when a run compacts now: everything but the last [`KEEP_RECENT`]
/// exchanges (an assistant turn and the user turn after it).
#[must_use]
pub fn fold_point(messages: &[Message]) -> usize {
    messages.len().saturating_sub(2 * KEEP_RECENT)
}

/// How much folding `messages[from..upto]` would take out of the next request, in bytes.
#[must_use]
pub fn foldable(messages: &[Message], from: usize, upto: usize) -> usize {
    foldable_keeping(messages, from, upto, &BTreeSet::new())
}

/// [`foldable`], not counting the results `kept` names.
#[must_use]
pub fn foldable_keeping(
    messages: &[Message],
    from: usize,
    upto: usize,
    kept: &BTreeSet<String>,
) -> usize {
    messages
        .get(from..upto.min(messages.len()))
        .unwrap_or_default()
        .iter()
        .filter(|m| m.role == Role::User)
        .flat_map(|m| &m.content)
        .map(|b| match b {
            Block::ToolResult { content, .. } if folds(b, kept) => content.len(),
            _ => 0,
        })
        .sum()
}

/// The last block of `messages` a cache breakpoint can sit on: a text or a tool result, never
/// in a mid-conversation system message.
fn tail(messages: &[Message]) -> Option<(usize, usize)> {
    messages
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, m)| m.role != Role::System)
        .find_map(|(i, m)| {
            m.content
                .iter()
                .rposition(|b| matches!(b, Block::Text { .. } | Block::ToolResult { .. }))
                .map(|j| (i, j))
        })
}

/// Mark the conversation as sent for the provider's prefix cache, with at most `budget`
/// breakpoints: its tail, so the next turn reads everything up to here, and the previous
/// request's tail — everything before the latest reply is exactly what that request sent — so a
/// turn that appends many blocks still finds the entry the last one wrote.
pub fn mark_cache(messages: &mut [Message], budget: usize) {
    let last_reply = messages.iter().rposition(|m| m.role == Role::Assistant);
    let points = [
        tail(messages),
        last_reply.and_then(|r| tail(&messages[..r])),
    ];
    for (i, j) in points.into_iter().flatten().take(budget) {
        if let Block::Text { cache, .. } | Block::ToolResult { cache, .. } =
            &mut messages[i].content[j]
        {
            *cache = true;
        }
    }
}

/// A conversation as the provider's prefix cache sees it: for each message a mark of its role,
/// then each block — its breakpoints aside, which move every turn and change no byte the cache
/// compares. Blocks added to the last message read as appended, as the cache reads them.
#[must_use]
pub fn fingerprints(messages: &[Message]) -> Vec<u64> {
    use std::hash::{Hash, Hasher};
    let mut out = Vec::new();
    for m in messages {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        ("role", m.role == Role::User, m.role == Role::System).hash(&mut h);
        out.push(h.finish());
        for b in &m.content {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            match b {
                Block::Text { text, .. } => ("text", text).hash(&mut h),
                Block::ToolUse { id, name, input } => {
                    ("use", id, name, input.to_string()).hash(&mut h);
                }
                Block::ToolResult {
                    tool_use_id,
                    content,
                    is_error,
                    ..
                } => ("result", tool_use_id, content, is_error).hash(&mut h),
                Block::Opaque(v) => ("opaque", v.to_string()).hash(&mut h),
            }
            out.push(h.finish());
        }
    }
    out
}

/// Where the request `now` first changed what the request `before` sent — an index into their
/// [`fingerprints`] — or `None` when `now` only appends to it: a request is append-only between
/// folds.
#[must_use]
pub fn moved(before: &[u64], now: &[u64]) -> Option<usize> {
    before
        .iter()
        .zip(now)
        .position(|(a, b)| a != b)
        .or_else(|| (now.len() < before.len()).then_some(now.len()))
}

/// The newest of the conversation a structured compaction keeps verbatim, in bytes of content.
pub const KEEP_BYTES: usize = 40_000;

/// A message's size in bytes of content: its text, its tool calls' arguments, its results.
#[must_use]
pub fn bytes(m: &Message) -> usize {
    m.content
        .iter()
        .map(|b| match b {
            Block::Text { text, .. } => text.len(),
            Block::ToolUse { input, .. } => input.to_string().len(),
            Block::ToolResult { content, .. } => content.len(),
            Block::Opaque(_) => 0,
        })
        .sum()
}

/// Where the verbatim tail of a structured compaction starts: the earliest assistant turn from
/// which the rest of `messages` fits in `budget` bytes — an assistant turn, so every tool result
/// kept has its call beside it. `messages.len()` when even the last exchange does not fit.
#[must_use]
pub fn tail_from(messages: &[Message], budget: usize) -> usize {
    let mut size = 0;
    let mut from = messages.len();
    for (i, m) in messages.iter().enumerate().rev() {
        size += bytes(m);
        if size > budget {
            break;
        }
        if m.role == Role::Assistant {
            from = i;
        }
    }
    from
}

/// The conversation a structured compaction leaves: the ask with the body's summary of all that
/// came before, then the newest `tail` verbatim.
#[must_use]
pub fn compacted(ask: &str, summary: &str, tail: &[Message]) -> Vec<Message> {
    let mut out = vec![Message {
        role: Role::User,
        content: vec![Block::Text {
            text: format!(
                "{ask}\n\n[compacted — the conversation before this point, in your own summary; \
                 the newest exchanges follow verbatim]\n\n{summary}"
            ),
            cache: false,
        }],
    }];
    out.extend(tail.iter().cloned());
    out
}

#[cfg(test)]
mod tests {
    use super::{compacted, fold_keeping, foldable_keeping, kept_reads, tail_from};
    use mikata_provider::{Block, Message, Role};
    use serde_json::{Value, json};

    /// The budget the tests keep reads in: 32 000 bytes, a 40 000-token line's.
    const BUDGET: usize = 32_000;

    /// A call and its long result, as two messages.
    fn call(id: &str, name: &str, input: Value) -> [Message; 2] {
        [
            Message {
                role: Role::Assistant,
                content: vec![Block::ToolUse {
                    id: id.into(),
                    name: name.into(),
                    input,
                }],
            },
            Message {
                role: Role::User,
                content: vec![Block::ToolResult {
                    tool_use_id: id.into(),
                    content: format!("{id}: {}", "x".repeat(300)),
                    is_error: false,
                    cache: false,
                    references: vec![],
                }],
            },
        ]
    }

    /// The ids of the results `fold` sent whole.
    fn whole(messages: &[Message], upto: usize) -> Vec<String> {
        fold_keeping(messages, upto, &kept_reads(messages, BUDGET))
            .iter()
            .flat_map(|m| m.content.clone())
            .filter_map(|b| match b {
                Block::ToolResult {
                    tool_use_id,
                    content,
                    ..
                } if !content.starts_with("[folded") => Some(tool_use_id),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_fold_keeps_the_newest_reads_while_their_files_stand() {
        let m: Vec<Message> = [
            call(
                "r1",
                "read",
                json!({"path": "src/a.js", "offset": 1, "end": 40}),
            ),
            call(
                "r2",
                "read",
                json!({"path": "src/a.js", "offset": 40, "end": 80}),
            ),
            call("r3", "read", json!({"path": "src/b.js#parse"})),
            call(
                "e1",
                "edit",
                json!({"path": "src/b.js", "old_string": "a", "new_string": "b"}),
            ),
            call(
                "r4",
                "read",
                json!({"path": "src/a.js", "offset": 1, "end": 40}),
            ),
            call("g1", "grep", json!({"pattern": "foo"})),
        ]
        .concat();
        let upto = m.len();
        // Both windows of a.js stay, r1's copy only as r4; b.js's read before its edit, the
        // edit's own long result and the grep fold.
        assert_eq!(whole(&m, upto), vec!["r2", "r4"]);
        assert_eq!(
            foldable_keeping(&m, 0, upto, &kept_reads(&m, BUDGET)),
            4 * (4 + 300)
        );
        // Only what lies before `upto` folds: there, r1 alone.
        assert_eq!(whole(&m, 2), vec!["r2", "r3", "e1", "r4", "g1"]);
    }

    #[test]
    fn the_kept_reads_fit_their_budget_newest_first() {
        // Each result is "r000: " and 300 bytes.
        let fit = BUDGET / (6 + 300);
        let m: Vec<Message> = (0..fit + 3)
            .flat_map(|i| {
                call(
                    &format!("r{i:03}"),
                    "read",
                    json!({"path": format!("f{i}.txt")}),
                )
            })
            .collect();
        let kept = whole(&m, m.len());
        assert_eq!(kept.len(), fit);
        assert_eq!(kept.first().map(String::as_str), Some("r003"));
    }

    #[test]
    fn a_budget_of_nothing_keeps_no_read() {
        let m: Vec<Message> = [call("r1", "read", json!({"path": "a.js"}))].concat();
        assert!(kept_reads(&m, 0).is_empty());
    }

    #[test]
    fn a_patch_or_a_move_lets_the_reads_before_it_fold() {
        let patched: Vec<Message> = [
            call("r1", "read", json!({"path": "a.js"})),
            call("p1", "patch", json!({"patch": "*** a.js"})),
        ]
        .concat();
        assert_eq!(whole(&patched, patched.len()), Vec::<String>::new());
        let moved: Vec<Message> = [
            call("r1", "read", json!({"path": "a.js"})),
            call("r2", "read", json!({"path": "b.js"})),
            call("m1", "move", json!({"from": "a.js", "to": "c.js"})),
        ]
        .concat();
        assert_eq!(whole(&moved, moved.len()), vec!["r2"]);
    }

    fn text(role: Role, t: &str) -> Message {
        Message {
            role,
            content: vec![Block::Text {
                text: t.into(),
                cache: false,
            }],
        }
    }

    #[test]
    fn the_tail_starts_at_an_assistant_turn_and_may_be_empty() {
        let small = [
            text(Role::User, "ask"),
            text(Role::Assistant, "a"),
            text(Role::User, "r"),
            text(Role::Assistant, "b"),
            text(Role::User, "s"),
        ];
        assert_eq!(
            tail_from(&small, 1_000),
            1,
            "all but the ask fits, from the first assistant"
        );
        assert_eq!(
            tail_from(&small, 2),
            3,
            "from the last assistant turn that fits"
        );
        let big = [
            text(Role::Assistant, "a"),
            text(Role::User, &"x".repeat(50_000)),
        ];
        assert_eq!(
            tail_from(&big, 40_000),
            2,
            "a result past the budget: nothing kept"
        );
        let alone = compacted("ask", "## Goal\nx", &big[2..]);
        assert_eq!(alone.len(), 1, "the head alone");
        assert_eq!(alone[0].role, Role::User);
    }
}

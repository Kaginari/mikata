/**
 * A workspace's agent session (`#/w/<world>`, `#/w/<world>/s/<chat>`): the conversation as a
 * timeline of steps, the composer under it, and the Live run beside it — Plan · Work · Verify ·
 * Land, the log, what the run is held to, what it spends.
 *
 * Every line is the session's own: its events, the world's desk (verify line, `Done when`,
 * branch) and the session's hello. A number the core does not give is not drawn; a bar is drawn
 * only against a line the core gives (the context's stress line).
 */

import type { BoardWorld } from '@mikata/protocol';
import {
  ArrowDown,
  Bot,
  Check,
  ChevronDown,
  CircleCheck,
  CircleX,
  Clock,
  Coins,
  Compass,
  Cpu,
  Eye,
  GitBranch,
  HelpCircle,
  Hourglass,
  Layers,
  LoaderCircle,
  type LucideIcon,
  OctagonX,
  Pencil,
  Power,
  RotateCcw,
  Send,
  Shield,
  ShieldAlert,
  SlidersHorizontal,
  Square,
  SquareCheck,
  User,
  X,
  Zap,
} from 'lucide-react';
import {
  type CSSProperties,
  memo,
  type ReactNode,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import type { Call, ChatView, Entry } from '../data/chat.ts';
import { type DoneLine, humanWords, running, summary } from '../data/chat.ts';
import type { Chats } from '../data/chats.ts';
import { GUARDS, type Opened, openedWith, useComposition } from '../data/compose.ts';
import { type Desk, useDesk } from '../data/desk.ts';
import { changeOf } from '../data/diff.ts';
import { useHarness } from '../data/harness.ts';
import { byRun, useInsights } from '../data/insights.ts';
import { type Live, useLive } from '../data/live.ts';
import { counted, kept, spoken } from '../data/words.ts';
import { format } from '../router.ts';
import { Markdown } from '../safe/Markdown.tsx';
import { Safe } from '../safe/Safe.tsx';
import { Approval } from '../ui/Approval.tsx';
import { Icon } from '../ui/Icon.tsx';
import { RunRow } from '../ui/RunRow.tsx';
import { type SessionPane, SessionSwitch, useAnnouncements } from './Chat.tsx';
import { logLines, Steps, stages, stamp } from './run.tsx';
import { SessionUnits } from './SessionUnits.tsx';
import './session.css';

// ── the steps of a turn, read from its entries ──────────────────────────────────────────────────

type Mark = 'ok' | 'now' | 'failed';

/** One step of the body's turn, as the timeline draws it. */
export type Step =
  | { kind: 'edit'; key: string; mark: Mark; call: Call; path: string }
  | { kind: 'run'; key: string; mark: Mark; call: Call; verify: boolean }
  | { kind: 'look'; key: string; mark: Mark; calls: Call[] }
  | { kind: 'plan'; key: string; mark: Mark }
  | { kind: 'other'; key: string; mark: Mark; call: Call }
  | { kind: 'say'; key: string; text: string }
  | { kind: 'changes'; key: string; text: string }
  | { kind: 'note'; key: string; text: string; alarm: boolean }
  | {
      kind: 'verdict';
      key: string;
      ok: boolean;
      word: string;
      unchecked: boolean;
      changed: readonly string[];
      unverified: readonly string[];
      failures: readonly string[];
      verifiedBy: readonly string[];
      /** When it came (ms), if seen live. */
      at?: number | undefined;
    }
  | { kind: 'ending'; key: string; text: string };

/** A turn: the human's words and the steps that answered them. */
export interface Turn {
  key: string;
  ask: string;
  /** The `Done when` list the ask holds: the human's, a reader's, or a correction kept. */
  list: readonly DoneLine[];
  steps: Step[];
  /** When its first step began (ms), if seen live. */
  began?: number | undefined;
}

const markOf = (c: Call): Mark =>
  c.outcome === undefined ? (c.stopped ? 'failed' : 'now') : c.outcome.isError ? 'failed' : 'ok';

const pathOf = (c: Call): string => {
  const i = c.input as Record<string, unknown> | null;
  return typeof i?.path === 'string' ? i.path : '';
};

const commandOf = (c: Call): string => {
  const i = c.input as Record<string, unknown> | null;
  return typeof i?.command === 'string' ? i.command : '';
};

/** The rows the timeline draws at first, and how many more each "Show earlier" adds. */
export const WINDOW = 200;

/**
 * The newest `limit` rows of `all` — a turn's ask is a row, each step a row — and how many rows
 * are left out above. A turn cut through keeps its newest steps, without its ask: a long session
 * draws what is near the end, not every step it ever took.
 */
export function windowed(all: readonly Turn[], limit: number): { shown: Turn[]; hidden: number } {
  const shown: Turn[] = [];
  let room = Math.max(0, limit);
  let hidden = 0;
  for (let i = all.length - 1; i >= 0; i--) {
    const t = all[i] as Turn;
    const rows = t.steps.length + (t.ask ? 1 : 0);
    if (room >= rows) {
      shown.unshift(t);
      room -= rows;
    } else if (room > 0) {
      const steps = t.steps.slice(t.steps.length - Math.min(room, t.steps.length));
      shown.unshift({ ...t, ask: '', steps });
      hidden += rows - steps.length;
      room = 0;
    } else {
      hidden += rows;
    }
  }
  return { shown, hidden };
}

/** Two steps alike for drawing: their own fields the same (lists of calls item by item). */
function sameStep(a: Step, b: Step): boolean {
  if (a === b) return true;
  const ka = Object.keys(a) as (keyof Step)[];
  if (ka.length !== Object.keys(b).length) return false;
  return ka.every((k) => {
    const x = a[k] as unknown;
    const y = b[k] as unknown;
    if (Array.isArray(x) && Array.isArray(y)) {
      return x.length === y.length && x.every((v, i) => v === y[i]);
    }
    return x === y;
  });
}

/** The view's entries as turns of steps. `verify` is the world's verify line. */
export function turns(view: ChatView | undefined, verify: readonly string[]): Turn[] {
  const out: Turn[] = [];
  let turn: Turn | undefined;
  const push = (s: Step) => {
    if (!turn) {
      turn = { key: `t-${s.key}`, ask: '', list: [], steps: [] };
      out.push(turn);
    }
    turn.steps.push(s);
  };
  const line = verify.map((v) => v.trim());
  const callStep = (c: Call, key: string): Step => {
    const mark = markOf(c);
    const path = pathOf(c);
    if (['edit', 'multiedit', 'write', 'patch'].includes(c.name)) {
      return path.endsWith('.mikata/tmp/plan.md') || path.endsWith('plan.md')
        ? { kind: 'plan', key, mark }
        : { kind: 'edit', key, mark, call: c, path };
    }
    if (c.name === 'bash') {
      return { kind: 'run', key, mark, call: c, verify: line.includes(commandOf(c).trim()) };
    }
    return { kind: 'other', key, mark, call: c };
  };
  for (const e of view?.entries ?? []) {
    switch (e.kind) {
      case 'user':
        turn = { key: e.key, ask: humanWords(e.text), list: e.list ?? [], steps: [] };
        out.push(turn);
        break;
      case 'tool':
        if (turn && turn.began === undefined) turn.began = e.call.began;
        push(callStep(e.call, e.key));
        break;
      case 'group': {
        if (turn && turn.began === undefined) turn.began = e.calls[0]?.began;
        const marks = e.calls.map(markOf);
        const mark: Mark = marks.includes('failed')
          ? 'failed'
          : marks.includes('now')
            ? 'now'
            : 'ok';
        push({ kind: 'look', key: e.key, mark, calls: e.calls });
        break;
      }
      case 'assistant': {
        const text = spoken(e.text);
        const last = turn?.steps[turn.steps.length - 1];
        if (last?.kind === 'say' && !e.head) last.text = `${last.text}\n\n${text}`;
        else if (text.trim() !== '') push({ kind: 'say', key: e.key, text });
        break;
      }
      case 'changes':
        push({ kind: 'changes', key: e.key, text: e.text });
        break;
      case 'note':
        push({ kind: 'note', key: e.key, text: e.text, alarm: false });
        break;
      case 'warning': {
        const plain = kept(e.text);
        push({
          kind: 'note',
          key: e.key,
          text: plain ?? counted(e.text),
          alarm: plain === undefined,
        });
        break;
      }
      case 'verdict':
        push({
          kind: 'verdict',
          key: e.key,
          ok: e.verdict === 'PASS',
          word: e.verdict,
          unchecked: e.unchecked === true,
          changed: e.changed,
          failures: e.failures,
          unverified: e.unverified,
          verifiedBy: e.verifiedBy ?? [],
          at: e.at,
        });
        break;
      case 'ending':
        if (e.ending !== 'answered') push({ kind: 'ending', key: e.key, text: e.ending });
        break;
      default:
        break;
    }
  }
  return out;
}

/** The human's own verify line, as the gate names whose check held. */
const PINNED = "the human's pin";

/** What a pass proved, and no more: whose check held, or that nothing changed to check. */
export function proof(changed: number, by: readonly string[]): [word: string, why: string] {
  const word = changed > 0 ? 'Landed' : 'Answered';
  if (by.includes(PINNED))
    return [word, 'Your verify line ran green, and no test was deleted or skipped.'];
  if (by.length > 0) return [word, `Verified by ${by.join(', ')}, not by a line you pinned.`];
  return changed > 0
    ? [word, 'The end gate passed, and no test was deleted or skipped.']
    : [word, 'No file changed, so there was nothing to verify.'];
}

/** What a landed turn came to, as its receipt says it: only what this view holds. */
export function receipt(t: Turn, verify: readonly string[]): [string, string][] {
  const v = [...t.steps].reverse().find((s) => s.kind === 'verdict');
  if (v?.kind !== 'verdict' || !v.ok || v.unchecked) return [];
  let added = 0;
  let removed = 0;
  let calls = 0;
  for (const s of t.steps) {
    if (s.kind === 'look') calls += s.calls.length;
    else if ('call' in s) calls += 1;
    if (s.kind !== 'edit' || s.mark !== 'ok') continue;
    const c = changeOf(s.call.name, s.call.input);
    added += c?.kind === 'diff' ? c.added : (c?.lines ?? 0);
    removed += c?.kind === 'diff' ? c.removed : 0;
  }
  const n = v.changed.length;
  const out: [string, string][] = [];
  if (n > 0) out.push(['Changed', `${n} ${n === 1 ? 'file' : 'files'}`]);
  const lines = [added > 0 && `+${added}`, removed > 0 && `−${removed}`].filter(Boolean);
  if (lines.length > 0) out.push(['Lines', lines.join(' ')]);
  if (t.began !== undefined && v.at !== undefined) out.push(['Time', mmss(v.at - t.began)]);
  if (calls > 0) out.push(['Steps', String(calls)]);
  const line = v.verifiedBy.includes(PINNED) ? verify[0] : undefined;
  if (line) out.push(['Verified by', verify.length > 1 ? `${line} +${verify.length - 1}` : line]);
  return out;
}

// ── small parts ─────────────────────────────────────────────────────────────────────────────────

const clock = (ms: number | undefined) =>
  ms === undefined
    ? ''
    : new Date(ms).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hour12: false });

const secs = (ms: number | undefined) =>
  ms === undefined ? '' : ms < 1000 ? `${Math.round(ms)}ms` : `${(ms / 1000).toFixed(2)}s`;

const mmss = (ms: number) => {
  const s = Math.max(0, Math.floor(ms / 1000));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
};

function StepMark({ mark }: { mark: Mark }) {
  const [icon, cls]: [LucideIcon, string] =
    mark === 'ok'
      ? [CircleCheck, 'ok']
      : mark === 'failed'
        ? [CircleX, 'alarm']
        : [LoaderCircle, 'now'];
  return (
    <span className="mapp-mark" data-mark={cls}>
      <Icon icon={icon} className={mark === 'now' ? 'mn-spin' : undefined} />
    </span>
  );
}

/** A tick box: lime and ticked when `ok`, an empty frame otherwise. */
function Tick({ ok }: { ok: boolean }) {
  return (
    <span className="mapp-tick" data-ok={ok}>
      {ok && <Icon icon={Check} />}
    </span>
  );
}

/** A command's last lines, `ok`, `passed` and `failed` lit. */
function Output({ text }: { text: string }) {
  const lines = text
    .split('\n')
    .filter((l) => l.trim() !== '')
    .slice(-3);
  return (
    <div className="mapp-out">
      {lines.map((l, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: a fixed slice of lines
        <p key={i}>
          {l
            .split(/(\bok\b\.?|\bOK\b|\bpassed\b|\bFAILED\b|\bfailed\b|\berror\b)/)
            .map((part, j) => {
              const tone = /^(ok\.?|OK|passed)$/.test(part)
                ? 'ok'
                : /^(FAILED|failed|error)$/.test(part)
                  ? 'alarm'
                  : undefined;
              return tone ? (
                // biome-ignore lint/suspicious/noArrayIndexKey: parts of one line, in order
                <b key={j} data-status={tone}>
                  <Safe text={part} />
                </b>
              ) : (
                // biome-ignore lint/suspicious/noArrayIndexKey: parts of one line, in order
                <Safe key={j} text={part} />
              );
            })}
        </p>
      ))}
    </div>
  );
}

function StepBody({
  s,
  desk,
  landed,
  facts,
  onRepair,
}: {
  s: Step;
  desk: Desk;
  landed: boolean;
  /** A landing's receipt, by its label. */
  facts?: readonly [string, string][] | undefined;
  /** On the refusal the human can answer now: asks the body to repair what it names. */
  onRepair?: ((failures: readonly string[]) => void) | undefined;
}) {
  switch (s.kind) {
    case 'plan':
      return (
        <li className="mapp-step">
          <StepMark mark={s.mark} />
          <h3>{s.mark === 'now' ? 'writing Done when list…' : 'wrote Done when list'}</h3>
          {desk.done.length > 0 && (
            <div className="mapp-box mapp-hatch">
              {desk.done.map((d) => (
                <p key={d} className="mapp-check" data-ok={landed}>
                  {landed ? <Icon icon={Check} /> : <span className="mapp-ring" />}{' '}
                  <Safe text={d} />
                </p>
              ))}
            </div>
          )}
        </li>
      );
    case 'edit': {
      const change = changeOf(s.call.name, s.call.input);
      const added = change?.kind === 'diff' ? change.added : change?.lines;
      const removed = change?.kind === 'diff' ? change.removed : 0;
      const shown =
        change?.kind === 'diff'
          ? change.lines.filter((l) => l.kind === 'add').slice(0, 2)
          : (change?.head.slice(0, 2).map((text, n) => ({ kind: 'add' as const, text, n })) ?? []);
      const isNew = s.call.name === 'write' && change?.kind === 'file';
      return (
        <li className="mapp-step">
          <StepMark mark={s.mark} />
          <h3>
            {s.mark === 'now' ? 'editing' : s.mark === 'failed' ? 'edit failed' : 'edited'}{' '}
            <Safe text={s.path} />
          </h3>
          <div className="mapp-box">
            <p className="mapp-file">
              <Icon icon={Pencil} /> <Safe text={s.path} />
              {added !== undefined && <b data-status="ok">+{added}</b>}
              {removed > 0 && <b data-status="alarm">−{removed}</b>}
              <span className="mapp-chip" data-status="gold">
                {s.mark === 'failed'
                  ? 'Failed'
                  : s.mark === 'now'
                    ? 'Pending'
                    : isNew
                      ? 'A added'
                      : 'M modified'}
              </span>
            </p>
            {shown.map((l) => (
              <p key={l.n} className="mapp-sub">
                └ <Safe text={l.text.trim()} />
              </p>
            ))}
            {s.call.outcome?.isError && (
              <p className="mapp-sub" data-status="alarm">
                <Safe text={s.call.outcome.content.split('\n')[0] ?? ''} />
              </p>
            )}
          </div>
        </li>
      );
    }
    case 'run':
      return (
        <li className="mapp-step">
          <StepMark mark={s.mark} />
          <h3>
            {s.mark === 'now'
              ? s.verify
                ? 'running verify command…'
                : 'running a check…'
              : s.mark === 'failed'
                ? 'Command failed'
                : 'Command completed'}
          </h3>
          <div className="mapp-box">
            <p className="mapp-cmd">
              $ <Safe text={commandOf(s.call)} />
              {s.call.took !== undefined && (
                <span className="mapp-chip">
                  <Icon icon={Clock} /> {secs(s.call.took)}
                </span>
              )}
            </p>
            {s.call.outcome && <Output text={s.call.outcome.content} />}
            {s.call.outcome && s.call.outcome.content.trim().split('\n').length > 3 && (
              <details className="ss-output">
                <summary>Recorded output</summary>
                <Safe text={s.call.outcome.content} lines />
              </details>
            )}
          </div>
        </li>
      );
    case 'look':
      return (
        <li className="mapp-step mapp-step-quiet">
          <StepMark mark={s.mark} />
          <h3>
            looking: {s.calls.length} {s.calls.length === 1 ? 'call' : 'calls'} —{' '}
            <Safe
              text={s.calls
                .slice(0, 3)
                .map((c) => `${c.name} ${summary(c.name, c.input)}`.trim())
                .join(' · ')}
            />
          </h3>
        </li>
      );
    case 'other':
      return (
        <li className="mapp-step mapp-step-quiet">
          <StepMark mark={s.mark} />
          <h3>
            <Safe text={`${s.call.name} ${summary(s.call.name, s.call.input)}`.trim()} />
          </h3>
        </li>
      );
    case 'say':
      return (
        <li className="mapp-step mapp-say">
          <div className="mapp-box mapp-answer">
            <Markdown text={s.text} />
          </div>
        </li>
      );
    case 'changes': {
      const [head = '', ...rest] = s.text.split('\n');
      const lines = rest.filter((l) => l.trim() !== '' && !l.includes('what-changed.md'));
      return (
        <li className="mapp-step mapp-step-quiet">
          <h3 className="mapp-holo">
            <Safe text={head} />
          </h3>
          <div className="mapp-box">
            {lines.slice(0, 8).map((l, i) => (
              <p
                // biome-ignore lint/suspicious/noArrayIndexKey: a fixed slice of lines
                key={i}
                data-status={l.startsWith('- ') ? 'alarm' : l.startsWith('+ ') ? 'holo' : undefined}
              >
                <Safe text={l} />
              </p>
            ))}
            {lines.length > 8 && <p className="mapp-sub">… +{lines.length - 8} lines</p>}
          </div>
        </li>
      );
    }
    case 'note':
      return (
        <li className="mapp-note" data-status={s.alarm ? 'gold' : undefined}>
          <Safe text={s.text} lines />
        </li>
      );
    case 'verdict': {
      if (!s.ok) {
        // The end gate refused the answer: the one place a failure wears the full red.
        const count = (n: number, status: string) =>
          n ? `${n} ${n === 1 ? 'check' : 'checks'} ${status}` : '';
        const summary = [
          count(s.failures.length, 'failed'),
          count(s.unverified.length, 'unverified'),
          'the end gate blocked the answer.',
        ]
          .filter(Boolean)
          .join(' · ');
        const reasons = [...s.failures, ...s.unverified.map((reason) => `Unverified: ${reason}`)];
        const n = reasons.length;
        return (
          <li className="mapp-blocked">
            <div className="mapp-blocked-head">
              <Icon
                icon={s.word === 'NOT_VERIFIED' ? HelpCircle : OctagonX}
                className="mapp-blocked-icon"
              />
              <p className="mapp-blocked-text">
                <b>{s.word === 'NOT_VERIFIED' ? 'Not verified' : 'Verification failed'}</b>
                <span>{summary}</span>
              </p>
            </div>
            {n > 0 && (
              <ul className="mapp-blocked-list">
                {reasons.slice(0, 6).map((f, index) => (
                  // biome-ignore lint/suspicious/noArrayIndexKey: immutable verdicts may repeat the same reason.
                  <li key={`${index}:${f}`}>
                    <Icon icon={index < s.failures.length ? X : HelpCircle} /> <Safe text={f} />
                  </li>
                ))}
                {n > 6 && <li className="mapp-more">and {n - 6} more</li>}
              </ul>
            )}
            {onRepair && (
              <div className="mapp-blocked-actions">
                <button type="button" className="mapp-repair" onClick={() => onRepair(reasons)}>
                  <Icon icon={RotateCcw} /> Retry &amp; repair
                </button>
              </div>
            )}
          </li>
        );
      }
      if (s.unchecked)
        return (
          <li className="mapp-landed" data-status="unchecked">
            <Icon icon={HelpCircle} className="mapp-landed-icon" />
            <p>Landed without verification. No verify command ran.</p>
          </li>
        );
      const [word, why] = proof(s.changed.length, s.verifiedBy);
      return (
        <li className="mapp-landed" data-ok={s.ok}>
          <Icon icon={Check} className="mapp-landed-icon" />
          <div>
            <p>
              <b>{word}</b> <Safe text={why} />
            </p>
            {facts && facts.length > 0 && (
              <dl className="mapp-receipt">
                {facts.map(([name, value]) => (
                  <div key={name}>
                    <dt>{name}</dt>
                    <dd>
                      <Safe text={value} />
                    </dd>
                  </div>
                ))}
              </dl>
            )}
          </div>
        </li>
      );
    }
    case 'ending':
      return (
        <li className="mapp-note" data-status="alarm">
          ■ <Safe text={s.text} />
        </li>
      );
    default:
      return null;
  }
}

/** A step, drawn again only when it changed: an event redraws the step it touched, not all. */
const StepView = memo(
  StepBody,
  (a, b) =>
    a.desk === b.desk &&
    a.landed === b.landed &&
    a.onRepair === b.onRepair &&
    String(a.facts) === String(b.facts) &&
    sameStep(a.s, b.s),
);

// ── the screen ──────────────────────────────────────────────────────────────────────────────────

/** No ask: one array, so the announcements' effect does not rerun for a new empty one. */
const NO_ASKS: Live['asks'] = [];

/** What the header and the Live run's badge say. */
type State =
  | 'Ready'
  | 'Starting'
  | 'Running'
  | 'Thinking'
  | 'Checking'
  | 'Recovering'
  | 'Needs you'
  | 'Unchecked'
  | 'Verified'
  | 'Blocked'
  | 'Failed'
  | 'Paused'
  | 'Answered'
  | 'Ended';

/** The badge's word for a phase of the running ask. */
const STATE_OF: Record<Phase, State> = {
  thinking: 'Thinking',
  running: 'Running',
  checking: 'Checking',
  waiting: 'Needs you',
  recovering: 'Recovering',
  unchecked: 'Unchecked',
  verified: 'Verified',
  blocked: 'Blocked',
  failed: 'Failed',
  paused: 'Paused',
  idle: 'Answered',
};

/** The Live run: Plan · Work · Verify · Land, the log, Done when, the guardrails, the numbers. */
function LiveRun({
  v,
  desk,
  hello,
  planOn,
  state,
  wall,
  steps,
  cost,
  ctx,
  landed,
  doneList,
  guardsOff,
  phase,
  onStop,
}: {
  v: ChatView | undefined;
  desk: Desk;
  hello: Live['hello'];
  planOn: boolean;
  state: State;
  wall: number;
  steps: number;
  cost: string;
  ctx: number | undefined;
  landed: boolean;
  /** The `Done when` list the current ask is held to ([`currentList`]). */
  doneList: readonly string[];
  /** The guards the session runs without, as it says them. */
  guardsOff: readonly string[];
  /** Where the ask now running stands ([`phaseOf`]). */
  phase: { phase: Phase; word: string };
  onStop: (() => void) | undefined;
}) {
  // The Live run follows the ask now running: what an earlier ask did is in the timeline.
  const now = useMemo(() => latestTurn(v), [v]);
  const st = stages(now, planOn);
  const gateOn = !guardsOff.includes('gate');
  const askOn = !guardsOff.includes('approval');
  const secretsOn = !guardsOff.includes('secrets');
  const lines = logLines(now);
  const from = lines.find((l) => l[3] !== undefined)?.[3];
  const sandboxOn = hello ? !hello.sandbox.startsWith('none') : undefined;
  const log = useRef<HTMLDivElement>(null);
  // biome-ignore lint/correctness/useExhaustiveDependencies: follows the log as it grows
  useEffect(() => {
    const el = log.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [lines.length]);
  const done = landed ? doneList.length : 0;
  return (
    <aside className="ss-live" aria-label="Live run">
      <div className="ss-livehead">
        <h2>
          <Icon icon={Zap} /> Live run
        </h2>
        {onStop ? (
          <button type="button" className="ss-stop" onClick={onStop}>
            <Icon icon={Square} /> Stop
          </button>
        ) : (
          <span className="ss-badge" data-state={state}>
            {state.toUpperCase()}
          </span>
        )}
      </div>
      <Steps st={st} label="Stages" />
      {hello && (
        <p
          className="ss-model"
          data-busy={v?.busy ? 'true' : 'false'}
          data-phase={phase.phase}
          aria-live="polite"
        >
          <Icon icon={Cpu} />
          <b className="ss-modelname">
            <Safe text={hello.model} />
          </b>
          <span>{phase.word}</span>
        </p>
      )}
      <div className="ss-log" role="log" aria-label="Run log" ref={log}>
        {lines.length === 0 ? (
          <p className="ss-muted">
            {state === 'Ready' ? 'Waiting for an ask…' : 'Waiting for the first step…'}
          </p>
        ) : (
          lines.map(([mark, tone, line, at], i) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: the lines only grow, in order
            <p key={i} style={{ '--i': Math.min(i, 12) } as CSSProperties}>
              <time>[{stamp((at ?? from ?? 0) - (from ?? 0))}]</time>{' '}
              <span data-status={tone}>{mark}</span> <Safe text={line} />
            </p>
          ))
        )}
        {v?.busy && <span className="ss-caret" aria-hidden="true" />}
      </div>

      <Fold
        id="done"
        label="Done when"
        head={
          <>
            <Icon icon={SquareCheck} /> Done when{' '}
            <small>
              {done}/{doneList.length}
            </small>
          </>
        }
      >
        {doneList.length === 0 ? (
          <p className="ss-muted">
            No list for this ask: write one under <code>## Done when</code>, or name a reader.
          </p>
        ) : (
          doneList.map((d) => (
            <p key={d} className="ss-check" data-ok={landed}>
              <Tick ok={landed} /> <Safe text={d} />
            </p>
          ))
        )}
      </Fold>

      <Fold
        id="guardrails"
        label="Guardrails"
        head={
          <>
            <Icon icon={Shield} /> Guardrails
          </>
        }
      >
        <p className="ss-check" data-ok={sandboxOn === true}>
          <Tick ok={sandboxOn === true} />
          <span>Sandbox</span>
          <b>{sandboxOn === undefined ? 'at start' : sandboxOn ? 'on' : 'off'}</b>
        </p>
        <p className="ss-check" data-ok={gateOn && desk.verify.length > 0}>
          <Tick ok={gateOn && desk.verify.length > 0} />
          <span>Verify must pass</span>
          <b>{!gateOn ? 'gate off' : desk.verify.length > 0 ? 'pinned' : 'none'}</b>
        </p>
        <p className="ss-check" data-ok={gateOn}>
          <Tick ok={gateOn} />
          <span>Test preservation</span>
          <b>{gateOn ? 'on' : 'off'}</b>
        </p>
        <p className="ss-check" data-ok={askOn}>
          <Tick ok={askOn} />
          <span>External actions</span>
          <b>{askOn ? 'ask first' : 'run unasked'}</b>
        </p>
        <p className="ss-check" data-ok={secretsOn}>
          <Tick ok={secretsOn} />
          <span>Secret files</span>
          <b>{secretsOn ? 'held' : 'readable'}</b>
        </p>
      </Fold>

      <dl className="ss-tiles">
        <div>
          <dt>
            <Icon icon={Clock} /> Wall time
          </dt>
          <dd>{mmss(wall)}</dd>
        </div>
        <div>
          <dt>
            <Icon icon={Layers} /> Steps
          </dt>
          <dd>{steps}</dd>
        </div>
        <div>
          <dt>
            <Icon icon={Coins} /> Cost
          </dt>
          <dd>{cost}</dd>
        </div>
      </dl>
      {ctx !== undefined && (
        <div className="ss-meter">
          <span>
            Context <b>{Math.round(ctx * 100)}%</b>
          </span>
          <div>
            <i style={{ width: `${Math.min(100, Math.max(2, ctx * 100))}%` }} />
          </div>
        </div>
      )}
    </aside>
  );
}

function Screen({
  w,
  live,
  desk,
  onAsk,
  starting,
  why,
  planOn,
  opened,
}: {
  w: BoardWorld;
  live: Live | undefined;
  desk: Desk;
  onAsk: (text: string) => void;
  starting: boolean;
  why: string | undefined;
  planOn: boolean;
  /** What this tab opened the session with, and the guards that were switched off for it. */
  opened?: { with: Opened; guardsOff: string[] } | undefined;
}) {
  const v = live?.view;
  const hello = live?.hello;
  const [draft, setDraft] = useState('');
  const [configuring, setConfiguring] = useState(false);
  const [now, setNow] = useState(() => Date.now());
  const [pane, setPane] = useState<SessionPane>('Conversation');
  const convo = useRef<HTMLElement>(null);
  useEffect(() => {
    const t = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(t);
  }, []);
  useAnnouncements(v, live?.asks ?? NO_ASKS);
  const all = useMemo(() => turns(v, desk.verify), [v, desk.verify]);
  const last = all[all.length - 1];
  const verdict = [...(last?.steps ?? [])].reverse().find((s) => s.kind === 'verdict');
  const landed = verdict?.kind === 'verdict' && verdict.ok;
  const doneNow = useMemo(() => currentList(last, desk), [last, desk]);
  const [limit, setLimit] = useState(WINDOW);
  const { shown, hidden } = useMemo(() => windowed(all, limit), [all, limit]);
  // The conversation follows its end until the reader scrolls up, and again once they are back. The
  // end is where the rows really end: they are drawn as they come near, taller than first taken.
  const follow = useRef(true);
  const [away, setAway] = useState(false);
  const asked = all.length;
  const toEnd = useCallback(() => {
    follow.current = true;
    setAway(false);
    const el = convo.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, []);
  // biome-ignore lint/correctness/useExhaustiveDependencies: a new ask, or the pane opened again
  useLayoutEffect(toEnd, [asked, pane]);
  // biome-ignore lint/correctness/useExhaustiveDependencies: follows the transcript as it grows
  useLayoutEffect(() => {
    const el = convo.current;
    if (!el || pane !== 'Conversation') return;
    const pin = () => {
      if (follow.current) el.scrollTop = el.scrollHeight;
    };
    pin();
    if (typeof ResizeObserver === 'undefined') return;
    const sizes = new ResizeObserver(pin);
    for (const row of el.children) sizes.observe(row);
    return () => sizes.disconnect();
  }, [v?.entries.length, v?.streaming, pane, limit]);
  const onScroll = () => {
    const el = convo.current;
    if (!el) return;
    const end = el.scrollHeight - el.scrollTop - el.clientHeight < 48;
    follow.current = end;
    setAway(!end);
  };

  const busy = v?.busy ?? false;
  const steps = (v?.entries ?? []).reduce(
    (n, e) => n + (e.kind === 'tool' ? 1 : e.kind === 'group' ? e.calls.length : 0),
    0,
  );
  const lastBegan = last?.began;
  const lastEnd = [...(v?.entries ?? [])]
    .reverse()
    .flatMap((e: Entry) => (e.kind === 'tool' ? [e.call] : e.kind === 'group' ? e.calls : []))
    .find((c) => c.began !== undefined);
  // The ask ends with the gate's word, not with the last call before it.
  const judged = last?.steps.findLast((s) => s.kind === 'verdict')?.at;
  const ended =
    judged ?? (lastEnd?.began === undefined ? undefined : lastEnd.began + (lastEnd.took ?? 0));
  const wall =
    v?.since !== undefined
      ? now - v.since
      : lastBegan !== undefined && ended !== undefined
        ? ended - lastBegan
        : 0;
  const u = v?.usage;
  // What was spent and not priced is said, never shown as nothing.
  const priced = `$${(u?.usd ?? 0).toFixed(3)}`;
  const cost = !u?.unpriced ? priced : u.usd > 0 ? `${priced}+` : 'unpriced';
  const ctx = u && u.stressLine > 0 ? u.occupancy / u.stressLine : undefined;
  const k = (n: number) => (n >= 1000 ? `${(n / 1000).toFixed(1)}k` : String(n));
  const sandboxOn = hello ? !hello.sandbox.startsWith('none') : undefined;
  // The guards switched off, as the session itself says them (every tab, wherever it was started);
  // what this tab noted is only a fallback for a server that does not say them.
  // The latest word wins: a `guards` event after a turn, else the hello as the session opened.
  const said = v?.guardsOff ?? (hello as { guardsOff?: unknown } | undefined)?.guardsOff;
  const guardsOff = Array.isArray(said)
    ? said.filter((g): g is string => typeof g === 'string')
    : (opened?.guardsOff ?? []);
  const ph = useMemo(() => phaseOf(v, live?.asks.length ?? 0), [v, live?.asks.length]);
  const state: State = starting
    ? 'Starting'
    : !busy && (ph.phase === 'idle' || all.length === 0)
      ? live?.closed
        ? 'Ended'
        : all.length > 0
          ? 'Answered'
          : 'Ready'
      : STATE_OF[ph.phase];
  const heading = all.find((t) => t.ask)?.ask.split('\n')[0] ?? 'Untitled session';
  const observer = live?.role === 'observer';
  const ready = !live || (live.role === 'controller' && live.link !== 'closed');
  // The refusal the human can answer now: the last ask's, the session idle, this tab in control.
  const repairAt =
    !busy &&
    live?.role === 'controller' &&
    live.link !== 'closed' &&
    verdict?.kind === 'verdict' &&
    !verdict.ok
      ? verdict.key
      : undefined;
  const repair = (failures: readonly string[]) =>
    onAsk(
      [
        'The end gate refused the last answer:',
        ...failures.slice(0, 12).map((f) => `- ${f}`),
        '',
        'Repair what it names, run the checks again, then answer.',
      ].join('\n'),
    );
  // As the terminal app does: a line sent while a turn runs waits behind it; steering — Steer, or
  // `/send <text>` — is the explicit act that folds words into the running turn.
  const send = (steer = false) => {
    let text = draft.trim();
    if (text.startsWith('/send ')) {
      text = text.slice(6).trim();
      steer = true;
    }
    if (!text || starting || !ready) return;
    setDraft('');
    setPane('Conversation');
    if (steer && busy && live) void live.steer(text);
    else onAsk(text);
  };

  // A landing seen as it happens is played once; one already there when the page opened is not.
  const wasBusy = useRef(false);
  const [fresh, setFresh] = useState(false);
  useEffect(() => {
    if (wasBusy.current && !busy && ph.phase === 'verified') setFresh(true);
    if (busy) setFresh(false);
    wasBusy.current = busy;
  }, [busy, ph.phase]);

  const evidence: Step[] = [];
  if (last && pane === 'Review') {
    if (verdict) evidence.push(verdict);
    evidence.push(...last.steps.filter((s) => s.kind === 'ending' || s.kind === 'run'));
  } else if (last && pane === 'Changes') {
    evidence.push(...last.steps.filter((s) => s.kind === 'edit' || s.kind === 'changes'));
  }
  return (
    <div className="mapp ss" data-state={state} data-fresh={fresh || undefined}>
      <section className="ss-main" aria-label="Agent session">
        <header className="ss-head">
          <div className="ss-titles">
            <h1>
              <span className="ss-title">
                <Safe text={heading} />
              </span>
              <span className="ss-badge" data-state={state}>
                {state === 'Running' && <i className="ss-pulse" aria-hidden="true" />}
                {state.toUpperCase()}
              </span>
            </h1>
            <ul className="ss-chips" aria-label="This session">
              {guardsOff.length > 0 && (
                <li data-status="alarm" title="Guards this session runs without">
                  <Icon icon={ShieldAlert} /> <Safe text={`guards off: ${guardsOff.join(', ')}`} />
                </li>
              )}
              {opened && (
                <li title="What this session was opened with, from the Harness Builder">
                  <Icon icon={SlidersHorizontal} />{' '}
                  <Safe
                    text={
                      [
                        opened.with.profile,
                        opened.with.units,
                        opened.with.steps && `${opened.with.steps} steps`,
                        opened.with.minutes && `${opened.with.minutes} min`,
                        opened.with.context && `${Math.round(opened.with.context / 1000)}k context`,
                      ]
                        .filter(Boolean)
                        .join(' · ') || 'default harness'
                    }
                  />
                </li>
              )}
              {desk.branch && (
                <li>
                  <Icon icon={GitBranch} /> <Safe text={desk.branch} />
                </li>
              )}
              <li data-status={sandboxOn === false ? 'alarm' : sandboxOn ? 'ok' : undefined}>
                <Icon icon={Shield} /> Sandbox{' '}
                {sandboxOn === undefined ? '' : sandboxOn ? 'on' : 'off'}
              </li>
              {hello && (
                <li>
                  <Icon icon={Cpu} /> <Safe text={hello.model} />
                </li>
              )}
              {hello && (
                <li>
                  <Icon icon={Layers} /> <Safe text={hello.mode} />
                </li>
              )}
            </ul>
          </div>
          {live && live.link !== 'closed' && (
            <button
              type="button"
              className="ss-configure"
              aria-haspopup="dialog"
              onClick={() => setConfiguring(true)}
            >
              <Icon icon={SlidersHorizontal} /> Configure
            </button>
          )}
          {live?.role === 'controller' && live.link !== 'closed' && (
            <button type="button" className="ss-configure" onClick={() => void live.end()}>
              <Icon icon={Power} /> End session
            </button>
          )}
        </header>

        {last && <SessionSwitch pane={pane} setPane={setPane} />}
        {pane !== 'Conversation' && last ? (
          <section className="ss-convo ss-review" aria-label={pane} key={pane + last.key}>
            <p className="ss-eyebrow">Latest ask</p>
            <h2>
              <Safe text={last.ask || 'Session activity'} />
            </h2>
            {pane === 'Review' && !verdict && <p>No verdict recorded yet.</p>}
            {pane === 'Review' && doneNow.length > 0 && (
              <details open>
                <summary>Done when</summary>
                <ul>
                  {doneNow.map((line) => (
                    <li key={line}>
                      <Safe text={line} />
                    </li>
                  ))}
                </ul>
              </details>
            )}
            {pane === 'Changes' && verdict?.kind === 'verdict' && (
              <details open>
                <summary>Files reported by the end gate · {verdict.changed.length}</summary>
                <ul>
                  {verdict.changed.map((path) => (
                    <li key={path}>
                      <Safe text={path} />
                    </li>
                  ))}
                </ul>
              </details>
            )}
            {evidence.length === 0 && (
              <p className="ss-muted">
                {pane === 'Changes'
                  ? 'No edits or before-and-after output recorded.'
                  : 'No command output recorded.'}
              </p>
            )}
            <ol className="mapp-steps">
              {evidence.map((s) => (
                <StepView
                  key={s.key}
                  s={s}
                  desk={desk}
                  landed={landed}
                  onRepair={s.key === repairAt ? repair : undefined}
                />
              ))}
            </ol>
          </section>
        ) : (
          <section
            className="ss-convo"
            aria-label="The conversation"
            ref={convo}
            onScroll={onScroll}
          >
            {all.length === 0 && (
              <div className="ss-empty">
                <span className="ss-orb" aria-hidden="true">
                  <Icon icon={Bot} />
                </span>
                <h2>
                  Ready in <Safe text={w.name} />
                </h2>
                <p>
                  Say what to change and how you will know it is done.{' '}
                  {guardsOff.includes('approval')
                    ? 'Approval is off for this session: acts outside the workspace run without asking.'
                    : 'Every act outside the workspace asks you first.'}
                </p>
              </div>
            )}
            {hidden > 0 && (
              <button
                type="button"
                className="ss-earlier"
                onClick={() => setLimit((l) => l + WINDOW)}
              >
                Show earlier steps <small>({hidden} more)</small>
              </button>
            )}
            {shown.map((t, ti) => (
              <article
                key={t.key}
                className="mapp-turn"
                style={{ '--i': Math.min(ti, 6) } as CSSProperties}
              >
                {t.ask && (
                  <div className="ss-msg ss-msg-user">
                    <p className="mapp-who">
                      <Icon icon={User} /> You <time>{clock(t.began)}</time>
                    </p>
                    <div className="mapp-ask">
                      <Safe text={t.ask} lines />
                    </div>
                  </div>
                )}
                {t.steps.length > 0 && (
                  <div className="ss-msg">
                    <p className="mapp-who mapp-who-body">
                      <Icon icon={Bot} /> Mikata <time>{clock(t.began)}</time>
                    </p>
                    <ol className="mapp-steps">
                      {t.steps.map((s) => (
                        <StepView
                          key={s.key}
                          s={s}
                          desk={desk}
                          landed={t.key === last?.key && landed}
                          facts={s.kind === 'verdict' ? receipt(t, desk.verify) : undefined}
                          onRepair={t.key === last?.key && s.key === repairAt ? repair : undefined}
                        />
                      ))}
                    </ol>
                  </div>
                )}
              </article>
            ))}
            {v?.streaming && (
              <div className="mapp-box mapp-answer ss-streaming">
                <Markdown text={spoken(v.streaming)} />
                <span className="ss-caret" aria-hidden="true" />
              </div>
            )}
            {busy && (
              <p className="mapp-working">
                <Icon icon={LoaderCircle} className="mn-spin" /> working… {mmss(wall)} ·{' '}
                {k(v?.turnTokens ?? 0)} tokens
              </p>
            )}
          </section>
        )}
        {away && pane === 'Conversation' && (
          <div className="ss-latest">
            <button type="button" className="ss-configure" onClick={toEnd}>
              <Icon icon={ArrowDown} /> Latest
            </button>
          </div>
        )}
        {v && v.queued.length > 0 && (
          <ul className="ss-queued" aria-label="Queued">
            {v.queued.map((q, i) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: the queue's lines, in order
              <li key={i}>
                <Icon icon={Hourglass} /> queued: <Safe text={q} />
              </li>
            ))}
          </ul>
        )}
        {live &&
          live.link !== 'closed' &&
          (observer || (live.role === undefined && live.hello)) && (
            <p className="ss-observer">
              <Icon icon={Eye} />
              <span>
                {live.controlled
                  ? 'This tab observes: another tab of this browser controls the session.'
                  : 'No tab controls this session.'}
              </span>
              <button type="button" className="ss-configure" onClick={() => void live.takeOver()}>
                Take over
              </button>
            </p>
          )}
        <form
          className="ss-composer"
          data-busy={busy}
          onSubmit={(e) => {
            e.preventDefault();
            send();
          }}
        >
          <textarea
            aria-label="Ask Mikata"
            rows={2}
            value={draft}
            disabled={!ready}
            placeholder={
              live?.link === 'closed'
                ? 'This session has ended'
                : busy
                  ? 'Queued for after this turn — or Steer to fold it into the run…'
                  : 'Ask Mikata to change, inspect or explain something…'
            }
            onChange={(e) => setDraft(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter' && !e.shiftKey) {
                e.preventDefault();
                send();
              }
              if (e.key === 'Escape' && busy) void live?.interrupt();
            }}
          />
          <div className="ss-composerfoot">
            <span className="ss-keys">
              <kbd>Enter</kbd> {busy ? 'queue' : 'send'} <kbd>Shift+Enter</kbd> newline
              {busy && (
                <>
                  {' '}
                  <kbd>Esc</kbd> stop
                </>
              )}
            </span>
            {busy && (
              <button type="button" className="ss-stop" onClick={() => void live?.interrupt()}>
                <Icon icon={Square} /> Stop
              </button>
            )}
            {busy && (
              <button
                type="button"
                className="ss-configure"
                title="Fold these words into the running turn: it reads them after its next step"
                disabled={!draft.trim() || !ready}
                onClick={() => send(true)}
              >
                <Icon icon={Compass} /> Steer
              </button>
            )}
            <button
              type="submit"
              className="pf-primary"
              disabled={!draft.trim() || starting || !ready}
            >
              <Icon icon={Send} /> {busy ? 'Queue' : 'Send'}
            </button>
          </div>
        </form>
        {why && (
          <p className="mapp-why" role="alert">
            <Safe text={why} />
          </p>
        )}
      </section>

      <LiveRun
        v={v}
        desk={desk}
        hello={hello}
        planOn={planOn}
        state={state}
        wall={wall}
        steps={steps}
        cost={cost}
        ctx={ctx}
        landed={landed}
        doneList={doneNow}
        guardsOff={guardsOff}
        phase={ph}
        onStop={busy && live ? () => void live.interrupt() : undefined}
      />
      {live && configuring && (
        <SessionUnits w={w} live={live} onClose={() => setConfiguring(false)} />
      )}
      {live && <Approval live={live} />}
    </div>
  );
}

/** The chat `session`, live. */
function WithLive({ session, children }: { session: string; children: (live: Live) => ReactNode }) {
  const live = useLive(session);
  return <>{children(live)}</>;
}

/**
 * A workspace's session: the one `session` names, else its newest live one, else a composer
 * whose first ask opens a new session at its own address.
 */
export function SessionView({
  w,
  chats,
  session,
}: {
  w: BoardWorld;
  chats: Chats;
  session?: string | undefined;
}) {
  const desk = useDesk(w.id);
  const harness = useHarness(w.id);
  const c = useComposition(w.id);
  // The plan as the workspace's composition has it: a flip over the configuration, else the unit.
  const planOn =
    c.flips.plan ??
    (harness.state === 'ready'
      ? (harness.data.units.find((u) => u.id === 'plan')?.on ?? false)
      : true);
  const id = session ?? chats.live[0]?.id;
  // What this tab opened the session with: a guard switched off for it is said in the alarm's tone.
  const opened = useMemo(() => {
    const with_ = id ? openedWith(id) : undefined;
    if (!with_) return undefined;
    const guardsOff = (with_.units ?? '')
      .split(',')
      .filter((t) => t.startsWith('-') && GUARDS.has(t.slice(1)))
      .map((t) => t.slice(1));
    return { with: with_, guardsOff };
  }, [id]);

  if (!id) return <NoSession w={w} chats={chats} />;
  return (
    <WithLive key={id} session={id}>
      {(live) => (
        <Screen
          w={w}
          live={live}
          desk={desk}
          onAsk={(t) => void live.prompt(t)}
          starting={false}
          why={live.closed}
          planOn={planOn}
          opened={opened}
        />
      )}
    </WithLive>
  );
}

/** A workspace with no session running: a session is started in the Harness Builder, where its
 * profile and units are chosen. */
function NoSession({ w, chats }: { w: BoardWorld; chats: Chats }) {
  const load = useInsights(w.id, 'all');
  const sums = useMemo(
    () => byRun(load.state === 'ready' ? load.data.asks : [], w.id),
    [load, w.id],
  );
  return (
    <div className="mapp ss ss-none">
      <section className="ss-main" aria-label="Agent session">
        <div className="ss-empty">
          <span className="ss-orb" aria-hidden="true">
            <Icon icon={Bot} />
          </span>
          <h2>
            No session runs in <Safe text={w.name} />
          </h2>
          <p>
            A session starts from the Harness Builder, where its profile and units are chosen; with
            the approval unit on, every act outside the workspace asks you first.
          </p>
          <a
            className="pf-primary"
            href={format({ name: 'section', world: w.id, section: 'builder' })}
          >
            <Icon icon={Layers} /> Open the Harness Builder
          </a>
        </div>
        {chats.runs.length > 0 && (
          <section className="ss-recent" aria-label="Latest runs">
            <h2 className="pg-section">Latest runs</h2>
            <ul className="run-list">
              {chats.runs.slice(0, 5).map((r) => (
                <li key={r.id}>
                  <RunRow w={w} r={r} sum={sums.get(r.id)} now={Date.now()} />
                </li>
              ))}
            </ul>
          </section>
        )}
      </section>
    </div>
  );
}

/**
 * Where the ask now running stands, as one of the states the theme colours (`--mn-state-*`), with
 * the words the Live run says for it. A failed call the body can repair is *recovering*, not a
 * failure of the run; the end gate refusing the answer is *blocked*.
 */
export type Phase =
  | 'thinking'
  | 'running'
  | 'checking'
  | 'waiting'
  | 'recovering'
  | 'unchecked'
  | 'verified'
  | 'blocked'
  | 'failed'
  | 'paused'
  | 'idle';

export function phaseOf(v: ChatView | undefined, asks = 0): { phase: Phase; word: string } {
  const turn = latestTurn(v);
  const entries = turn?.entries ?? [];
  const verdict = [...entries].reverse().find((e) => e.kind === 'verdict');
  const refused = verdict?.kind === 'verdict' && verdict.verdict !== 'PASS';
  if (!v?.busy) {
    if (verdict?.kind === 'verdict') {
      if (!refused && verdict.unchecked)
        return { phase: 'unchecked', word: 'no verify command ran' };
      if (!refused && verdict.changed.length === 0 && !verdict.verifiedBy?.length)
        return { phase: 'idle', word: 'answered' };
      return refused
        ? { phase: 'blocked', word: 'the end gate blocked the answer' }
        : { phase: 'verified', word: 'verified' };
    }
    const ending = [...entries].reverse().find((e) => e.kind === 'ending');
    if (ending?.kind === 'ending') {
      return /error|crash|fail/i.test(ending.ending)
        ? { phase: 'failed', word: ending.ending }
        : { phase: 'paused', word: `stopped: ${ending.ending}` };
    }
    return { phase: 'idle', word: 'idle' };
  }
  if (asks > 0) return { phase: 'waiting', word: 'waiting for you' };
  if (refused) return { phase: 'recovering', word: 'repairing what the end gate refused' };
  if (v.answered && verdict === undefined)
    return { phase: 'checking', word: 'the end gate checks' };
  const calls = entries.flatMap((e) =>
    e.kind === 'tool' ? [e.call] : e.kind === 'group' ? e.calls : [],
  );
  const live = calls.findLast(running);
  if (live) return { phase: 'running', word: `running ${live.name}` };
  const done = calls.findLast((c) => c.outcome !== undefined);
  if (done?.outcome?.isError)
    return { phase: 'recovering', word: `repairing a failed ${done.name}` };
  if (v.streaming !== '') return { phase: 'running', word: 'writing' };
  return { phase: 'thinking', word: 'thinking' };
}

/** A session's view from its latest ask on: the whole view when it holds no ask yet. */
export function latestTurn(v: ChatView | undefined): ChatView | undefined {
  const at = v?.entries.findLastIndex((e) => e.kind === 'user') ?? -1;
  return v && at > 0 ? { ...v, entries: v.entries.slice(at) } : v;
}

/**
 * The `Done when` list the current ask is held to: the list its own text carries (the human's, a
 * reader's, or a correction kept); else the plan's, only when this ask wrote the plan. A list left
 * in the plan by an earlier ask is that ask's, never this one's.
 */
export function currentList(turn: Turn | undefined, desk: Desk): string[] {
  if (!turn) return [];
  if (turn.list.length > 0) return turn.list.map(([name, text]) => `${name} ${text}`);
  return turn.steps.some((s) => s.kind === 'plan') ? desk.done : [];
}

/** The folds a reader closed, kept in this browser. */
const FOLDS = 'mikata.live.folds';

function foldsShut(): Set<string> {
  try {
    const v = JSON.parse(window.localStorage.getItem(FOLDS) ?? '[]') as unknown;
    return new Set(Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string') : []);
  } catch {
    return new Set();
  }
}

/**
 * A section of the Live run the reader may fold and unfold (its head a button), open unless they
 * closed it; kept closed in this browser until they open it again.
 */
function Fold({
  id,
  label,
  head,
  children,
}: {
  id: string;
  label: string;
  head: ReactNode;
  children: ReactNode;
}) {
  const [open, setOpen] = useState(() => !foldsShut().has(id));
  const toggle = () =>
    setOpen((was) => {
      const shut = foldsShut();
      if (was) shut.add(id);
      else shut.delete(id);
      try {
        window.localStorage.setItem(FOLDS, JSON.stringify([...shut]));
      } catch {
        // kept for this page only
      }
      return !was;
    });
  return (
    <section className="ss-card ss-fold" aria-label={label} data-open={open}>
      <h3>
        <button
          type="button"
          className="ss-foldhead"
          aria-expanded={open}
          aria-controls={`ss-fold-${id}`}
          onClick={toggle}
        >
          <Icon icon={ChevronDown} className="ss-chevron" />
          {head}
        </button>
      </h3>
      <div id={`ss-fold-${id}`} className="ss-foldbody" hidden={!open}>
        {children}
      </div>
    </section>
  );
}

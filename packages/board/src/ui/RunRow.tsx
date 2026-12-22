/**
 * A past run on one line — how it ended, what it was asked, what it took —, as the Runs page and
 * an empty workspace list it. How it ended comes from its journal ([`byRun`](../data/insights.ts));
 * a run the insights do not hold says only what its own ending says, never a guess.
 */
import type { BoardRun, BoardWorld } from '@mikata/protocol';
import {
  Check,
  Circle,
  type LucideIcon,
  MessageSquare,
  OctagonX,
  Square,
  TriangleAlert,
} from 'lucide-react';
import { duration, money, type Outcome, type RunSum } from '../data/insights.ts';
import { format } from '../router.ts';
import { Safe } from '../safe/Safe.tsx';
import { ago } from '../time.ts';
import { Icon } from './Icon.tsx';

/** How a run can be said to have ended; `past` when nothing says it. */
export type RunEnd = Outcome | 'past';

export const RUN_ENDS: Record<RunEnd, [string, LucideIcon]> = {
  landed: ['Landed', Check],
  blocked: ['Blocked', OctagonX],
  answered: ['Answered', MessageSquare],
  stopped: ['Stopped', Square],
  failed: ['Failed', TriangleAlert],
  open: ['Cut short', Circle],
  past: ['Ended', Circle],
};

/** How `r` ended: its journal's word, else its own ending's. */
export function endOf(r: BoardRun, sum: RunSum | undefined): RunEnd {
  if (sum) return sum.outcome;
  if (r.why.startsWith('failed')) return 'failed';
  if (r.why === 'answered') return 'answered';
  return r.state === 'stopped' ? 'stopped' : 'past';
}

/** How a run ended: its mark and its word, in its colour. */
export function EndMark({ end }: { end: RunEnd }) {
  const [word, icon] = RUN_ENDS[end];
  return (
    <span className="run-end" data-outcome={end}>
      <Icon icon={icon} />
      {word}
    </span>
  );
}

export function RunRow({
  w,
  r,
  sum,
  now,
  lit,
  onLit,
}: {
  w: BoardWorld;
  r: BoardRun;
  sum: RunSum | undefined;
  now: number;
  /** Its bar in the strip is under the pointer. */
  lit?: boolean;
  onLit?: (run: string | undefined) => void;
}) {
  const end = endOf(r, sum);
  // What went wrong, in the run's own words; a run that did its work says nothing more.
  const why =
    end === 'failed' || end === 'blocked' || end === 'stopped'
      ? r.why.replace(/^failed: /, '')
      : '';
  return (
    <a
      className="pg-run"
      data-outcome={end}
      data-lit={lit || undefined}
      href={format({ name: 'run', world: w.id, run: r.id })}
      onMouseEnter={onLit && (() => onLit(r.id))}
      onMouseLeave={onLit && (() => onLit(undefined))}
    >
      <EndMark end={end} />
      <span className="run-what">
        <b>
          <Safe text={r.ask.split('\n')[0] || r.id} />
        </b>
        {why && (
          <small>
            <Safe text={why} />
          </small>
        )}
      </span>
      <span className="run-facts">
        {sum && sum.added + sum.removed > 0 && (
          <span className="run-diff">
            {sum.added > 0 && <i data-status="ok">+{sum.added}</i>}{' '}
            {sum.removed > 0 && <i data-status="alarm">−{sum.removed}</i>}
          </span>
        )}
        {sum && sum.secs > 0 && <span>{duration(sum.secs)}</span>}
        {sum?.usd !== undefined && <span>{money(sum.usd)}</span>}
        <time dateTime={r.when}>{ago(r.when, now)}</time>
      </span>
    </a>
  );
}

/**
 * The workspace's runs (`#/w/<world>/runs`): the live sessions, every recent run as a bar — its
 * height the time it took, its colour how it ended —, then the runs by day, each a line that
 * opens it. How a run ended is its journal's word: a run that failed is never counted as fine.
 */
import type { BoardRun, BoardWorld } from '@mikata/protocol';
import { Activity, ArrowRight, ChartColumnIncreasing, ScrollText } from 'lucide-react';
import { useMemo, useState } from 'react';
import type { Chats } from '../data/chats.ts';
import { byRun, duration, money, pct, summarize, useInsights } from '../data/insights.ts';
import { format } from '../router.ts';
import { Safe } from '../safe/Safe.tsx';
import { Icon } from '../ui/Icon.tsx';
import { PageHead } from '../ui/PageHead.tsx';
import { EndMark, endOf, RUN_ENDS, type RunEnd, RunRow } from '../ui/RunRow.tsx';

/** The most bars the strip draws, the newest. */
const BARS = 60;
/** The runs listed at first. */
const ROWS = 40;

/** The day a run began, in the reader's own time zone, as its list's heading. */
export function dayOf(iso: string, now: number): string {
  const d = new Date(iso);
  const day = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const back = Math.round((day(new Date(now)) - day(d)) / 86_400_000);
  if (back <= 0) return 'Today';
  if (back === 1) return 'Yesterday';
  return d.toLocaleDateString([], {
    weekday: 'short',
    month: 'short',
    day: 'numeric',
    ...(d.getFullYear() === new Date(now).getFullYear() ? {} : { year: 'numeric' }),
  });
}

export function RunsView({ w, chats, now }: { w: BoardWorld; chats: Chats; now: number }) {
  const load = useInsights(w.id, 'all');
  const asks = load.state === 'ready' ? load.data.asks : undefined;
  const sums = useMemo(() => byRun(asks ?? [], w.id), [asks, w.id]);
  const total = asks && summarize(asks);
  const [lit, setLit] = useState<string | undefined>();
  const [rows, setRows] = useState(ROWS);
  // A live session's run is listed once, as the live session.
  const liveRuns = new Set(chats.live.map((c) => c.run));
  const past = chats.runs.filter((r) => !liveRuns.has(r.id));
  const askOf = (run: string) => chats.runs.find((r) => r.id === run)?.ask.split('\n')[0];
  const strip = past.slice(0, BARS).reverse();
  const most = Math.max(1, ...strip.map((r) => sums.get(r.id)?.secs ?? 0));
  const counts = (Object.keys(RUN_ENDS) as RunEnd[])
    .map((e): [RunEnd, number] => [e, strip.filter((r) => endOf(r, sums.get(r.id)) === e).length])
    .filter(([, n]) => n > 0);
  const under = lit === undefined ? undefined : strip.find((r) => r.id === lit);
  const days: [string, BoardRun[]][] = [];
  for (const r of past.slice(0, rows)) {
    const day = dayOf(r.when, now);
    const last = days[days.length - 1];
    if (last?.[0] === day) last[1].push(r);
    else days.push([day, [r]]);
  }
  return (
    <div className="pg">
      <PageHead icon={Activity} place={w.name} title="Agent runs">
        <nav className="pg-links" aria-label="More about the runs">
          <a href={format({ name: 'section', world: w.id, section: 'journal' })}>
            <Icon icon={ScrollText} /> Run journal
          </a>
          <a href={format({ name: 'metrics' })}>
            <Icon icon={ChartColumnIncreasing} /> Metrics
          </a>
        </nav>
      </PageHead>

      {chats.failed && (
        <p className="mapp-why" role="alert">
          <Safe text={chats.failed} />
        </p>
      )}

      {chats.live.length > 0 && (
        <ul className="run-list run-live" aria-label="Live now">
          {chats.live.map((c) => (
            <li key={c.id}>
              <a
                className="pg-run"
                data-state="live"
                href={format({ name: 'session', world: w.id, session: c.id })}
              >
                <span className="run-end">
                  <i className="pf-dot" aria-hidden="true" /> Live
                </span>
                <span className="run-what">
                  <b>
                    <Safe text={askOf(c.run) || 'Untitled session'} />
                  </b>
                </span>
                <span className="run-facts">
                  {c.asks > 0 && <span className="pf-needs">needs you</span>}
                  <span>
                    Open <Icon icon={ArrowRight} />
                  </span>
                </span>
              </a>
            </li>
          ))}
        </ul>
      )}

      {past.length === 0 ? (
        <p className="ss-muted">No past run yet: start a session from the Harness Builder.</p>
      ) : (
        <>
          <section className="run-board" aria-label="Recent runs at a glance">
            <dl className="run-totals">
              <div>
                <dt>Asks landed</dt>
                <dd>{pct(total?.landedShare)}</dd>
              </div>
              <div>
                <dt>Median ask</dt>
                <dd>{total && total.asks > 0 ? duration(total.medianSecs) : '—'}</dd>
              </div>
              <div>
                <dt>Spent</dt>
                <dd>{money(total?.usd)}</dd>
              </div>
            </dl>
            {/* The bars are the list below, drawn: the keyboard and a screen reader have the list. */}
            <div className="run-strip" aria-hidden="true">
              {strip.map((r) => {
                const sum = sums.get(r.id);
                return (
                  <a
                    key={r.id}
                    tabIndex={-1}
                    data-outcome={endOf(r, sum)}
                    data-lit={lit === r.id || undefined}
                    href={format({ name: 'run', world: w.id, run: r.id })}
                    onMouseEnter={() => setLit(r.id)}
                    onMouseLeave={() => setLit(undefined)}
                  >
                    <i style={{ height: `${Math.max(6, ((sum?.secs ?? 0) / most) * 100)}%` }} />
                  </a>
                );
              })}
            </div>
            <div className="run-under">
              {under ? (
                <p>
                  <EndMark end={endOf(under, sums.get(under.id))} />
                  <span>
                    {sums.get(under.id) && `${duration(sums.get(under.id)?.secs ?? 0)} · `}
                    <Safe text={under.ask.split('\n')[0] || under.id} />
                  </span>
                </p>
              ) : (
                <ul aria-label="How they ended">
                  {counts.map(([e, n]) => (
                    <li key={e}>
                      <EndMark end={e} /> {n}
                    </li>
                  ))}
                  <li className="run-scale">
                    last {strip.length}, newest right · height is time, up to {duration(most)}
                  </li>
                </ul>
              )}
            </div>
          </section>

          {load.state === 'failed' && (
            <p className="hint" role="status">
              How the runs ended could not be read: <Safe text={load.reason} />
            </p>
          )}

          {days.map(([day, list]) => (
            <section key={day}>
              <h2 className="pg-section">{day}</h2>
              <ul className="run-list">
                {list.map((r) => (
                  <li key={r.id}>
                    <RunRow
                      w={w}
                      r={r}
                      sum={sums.get(r.id)}
                      now={now}
                      lit={lit === r.id}
                      onLit={setLit}
                    />
                  </li>
                ))}
              </ul>
            </section>
          ))}
          {past.length > rows && (
            <button type="button" className="ss-earlier" onClick={() => setRows((n) => n + ROWS)}>
              Show earlier runs <small>({past.length - rows} more)</small>
            </button>
          )}
          {past.length <= rows && chats.more > 0 && (
            <p className="hint">
              {chats.more} older {chats.more === 1 ? 'run is' : 'runs are'} on disk, not listed.
            </p>
          )}
        </>
      )}
    </div>
  );
}

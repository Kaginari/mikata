/**
 * The journal: `log.md` entry by entry, newest first, with a table of contents and a search. Each
 * entry's text is a body's Markdown, rendered through the board's inert subset — raw HTML stays
 * text, links are allowlisted, images never load. The server reads only the file's end and cuts
 * each entry; the page says both.
 */
import type { BoardWorld, JournalEntry } from '@mikata/protocol';
import { ScrollText } from 'lucide-react';
import { useEffect, useState } from 'react';
import { type JournalQuery, useJournal } from '../data/bodies.ts';
import { Markdown } from '../safe/Markdown.tsx';
import { Safe } from '../safe/Safe.tsx';
import { shown } from '../safe/shown.ts';
import { Empty } from '../ui/Empty.tsx';
import { Mark } from '../ui/Mark.tsx';
import { PageHead } from '../ui/PageHead.tsx';
import { Pager } from './Memory.tsx';
import { Source } from './Source.tsx';
import './bodies.css';
import { shownBody } from '../data/names';

const anchor = (n: number) => `journal-entry-${n}`;

/** The end gate's verdict an entry's title says (`gate: PASS`), in words; none for any other. */
export function gateWord(title: string): [string, 'ok' | 'alarm' | 'gold'] | undefined {
  const m = /^gate: (PASS|FAIL|NOT_VERIFIED)\b(?:, (.+))?$/.exec(title);
  if (!m) return undefined;
  const more = m[2] ? `, ${m[2]}` : '';
  if (m[1] === 'PASS') return [`Passed the end gate${more}`, 'ok'];
  if (m[1] === 'FAIL') return [`Refused by the end gate${more}`, 'alarm'];
  return [`Not verified${more}`, 'gold'];
}

const GLYPH = { ok: '✓', alarm: '✕', gold: '⚠' } as const;

function Title({ text }: { text: string }) {
  const gate = gateWord(text);
  return gate ? (
    <Mark tone={gate[1]} glyph={GLYPH[gate[1]]}>
      <Safe text={gate[0]} />
    </Mark>
  ) : (
    <Safe text={text} />
  );
}

/** When an entry was written, in the reader's own time; what it says when that is no time. */
function when(at: string): string {
  const t = new Date(at);
  if (Number.isNaN(t.getTime())) return at;
  return t.toLocaleString([], {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  });
}

function Entry({ e }: { e: JournalEntry }) {
  return (
    <article className="panel journal-entry" id={anchor(e.n)} tabIndex={-1}>
      <header className="journal-head">
        <h2 className="journal-title">
          <Title text={e.title} />
        </h2>
        <p className="panel-note">
          {e.at && (
            <time dateTime={e.at} title={shown(e.at)}>
              <Safe text={when(e.at)} />
            </time>
          )}
          {e.body && (
            <>
              {' '}
              · <Safe text={shownBody(e.body)} />
            </>
          )}{' '}
          · entry {e.n}
        </p>
      </header>
      <Markdown text={e.text} />
      {e.cut && (
        <p className="panel-note">
          <Mark tone="gold" glyph="✂">
            cut: the rest of this entry is in log.md
          </Mark>
        </p>
      )}
    </article>
  );
}

export function JournalView({ w }: { w: BoardWorld }) {
  const [q, setQ] = useState<JournalQuery>({});
  const [typed, setTyped] = useState('');
  const [jump, setJump] = useState<number>();
  const load = useJournal(w.id, q);
  const j = load.state === 'loading' ? undefined : load.data;
  const go = (n: number) => {
    if (!j) return;
    const at = j.toc.findIndex((t) => t.n === n);
    if (at < 0) return;
    const offset = Math.floor(at / j.limit) * j.limit;
    const focus = () => document.getElementById(anchor(n))?.focus();
    if (offset === j.offset) focus();
    else {
      setJump(n);
      setQ((was) => ({ ...was, offset }));
    }
  };
  useEffect(() => {
    if (jump === undefined || !j?.entries.some((e) => e.n === jump)) return;
    document.getElementById(anchor(jump))?.focus();
    setJump(undefined);
  }, [j, jump]);
  return (
    <div className="page page-wide">
      <PageHead
        icon={ScrollText}
        place={w.name}
        title="Journal"
        sub="Every answer the end gate judged, newest first, as log.md keeps it."
      />
      <form
        className="filters journal-search"
        aria-label="search the journal"
        onSubmit={(e) => {
          e.preventDefault();
          setQ({ q: typed.trim() === '' ? undefined : typed.trim(), offset: 0 });
        }}
      >
        <label className="filter">
          <span className="filter-label">search</span>
          <input
            type="search"
            value={typed}
            maxLength={200}
            placeholder="a word, a body, a verdict"
            onChange={(e) => setTyped(e.target.value)}
          />
        </label>
        <button type="submit" className="button button-small">
          Search
        </button>
        {q.q && (
          <button
            type="button"
            className="button button-small"
            onClick={() => {
              setTyped('');
              setQ({});
            }}
          >
            Clear
          </button>
        )}
      </form>
      {load.state === 'loading' && (
        <Empty glyph="⣾" title="Loading the journal…">
          Asking the board server for log.md.
        </Empty>
      )}
      {load.state === 'failed' && (
        <p className="hint" role="status">
          <Mark tone="alarm" glyph="✕">
            The journal could not be read: <Safe text={load.reason} />
          </Mark>
        </p>
      )}
      {j && (
        <p className="knowledge-strip mono">
          <span>{j.q ? `${j.total} of ${j.all} entries match` : `${j.all} entries`}</span>
          {j.older && (
            <span>
              {' '}
              ·{' '}
              <Mark tone="gold" glyph="⚠">
                only the end of log.md is read: older entries are not shown
              </Mark>
            </span>
          )}
          {j.unreadable > 0 && <span> · {j.unreadable} row(s) did not read</span>}
        </p>
      )}
      {j &&
        (j.entries.length === 0 ? (
          <Empty glyph="▤" title={j.bytes === null ? 'No journal yet' : 'No entry here'}>
            {j.bytes === null
              ? 'This world has no .mikata/log.md yet.'
              : 'No entry matches the search.'}
          </Empty>
        ) : (
          <div className="journal-grid">
            <nav className="panel journal-toc" aria-label="entries">
              <h2 className="panel-title">Entries</h2>
              <ol>
                {j.toc.map((t) => (
                  <li key={t.n}>
                    <button type="button" className="link-button" onClick={() => go(t.n)}>
                      {t.at && (
                        <span className="mono journal-toc-at">
                          <Safe text={when(t.at)} />
                        </span>
                      )}{' '}
                      <Title text={t.title} />
                    </button>
                  </li>
                ))}
              </ol>
            </nav>
            <div className="journal-entries">
              {j.entries.map((e) => (
                <Entry key={e.n} e={e} />
              ))}
              <Pager
                offset={j.offset}
                limit={j.limit}
                total={j.total}
                onMove={(offset) => setQ((was) => ({ ...was, offset }))}
              />
            </div>
          </div>
        ))}
      {j && (
        <Source
          what="journal"
          p={{
            source: j.source,
            trusted: false,
            why: 'a body can write it: shown, granting nothing',
          }}
        />
      )}
    </div>
  );
}

import type { BoardRun } from '@mikata/protocol';
import { expect, test } from 'vitest';
import { byRun, type InsightAsk } from '../data/insights.ts';
import { fixtureInsights } from '../data/insightsFixtures.ts';
import { endOf } from '../ui/RunRow.tsx';
import { gateWord } from './Journal.tsx';
import { dayOf } from './Runs.tsx';

test('the asks of one run are summed, and the last one says how it ended', () => {
  const base = fixtureInsights.asks[0] as InsightAsk;
  const ask = (n: number, more: Partial<InsightAsk>): InsightAsk => ({ ...base, n, ...more });
  const sums = byRun(
    [
      ask(2, { outcome: 'failed' }),
      ask(1, { outcome: 'landed' }),
      ask(3, { world: 'another', outcome: 'landed' }),
    ],
    base.world,
  );
  expect(sums.size).toBe(1);
  expect(sums.get(base.run)).toMatchObject({ asks: 2, outcome: 'failed' });
});

test('a question after the work leaves the run as the work ended', () => {
  const base = fixtureInsights.asks[0] as InsightAsk;
  const ended = (...outcomes: InsightAsk['outcome'][]) =>
    byRun(
      outcomes.map((outcome, i) => ({ ...base, n: i + 1, outcome })),
      base.world,
    ).get(base.run)?.outcome;
  expect(ended('landed', 'answered')).toBe('landed');
  expect(ended('failed', 'answered')).toBe('failed');
  expect(ended('answered', 'answered')).toBe('answered');
});

test('a run that failed is never read as fine, summed or not', () => {
  const run = (why: string, state = 'past') => ({ why, state }) as BoardRun;
  expect(endOf(run('failed: 404'), undefined)).toBe('failed');
  expect(endOf(run('answered'), undefined)).toBe('answered');
  expect(endOf(run('', 'stopped'), undefined)).toBe('stopped');
  expect(endOf(run(''), undefined)).toBe('past');
});

test("days are the reader's own; a year is said only when it is another", () => {
  const now = new Date(2026, 11, 22, 0, 5).getTime();
  const at = (y: number, m: number, d: number, h: number) => new Date(y, m, d, h).toISOString();
  expect(dayOf(at(2026, 11, 22, 0), now)).toBe('Today');
  expect(dayOf(at(2026, 11, 21, 23), now)).toBe('Yesterday');
  expect(dayOf(at(2026, 11, 1, 9), now)).not.toContain('2026');
  expect(dayOf(at(2025, 11, 1, 9), now)).toContain('2025');
});

test("the gate's word in the journal is said in words, anything else left as it is", () => {
  expect(gateWord('gate: PASS')).toEqual(['Passed the end gate', 'ok']);
  expect(gateWord('gate: PASS, unchecked')?.[0]).toBe('Passed the end gate, unchecked');
  expect(gateWord('gate: FAIL')?.[1]).toBe('alarm');
  expect(gateWord('gate: NOT_VERIFIED')?.[1]).toBe('gold');
  expect(gateWord('gate: PASSABLE')).toBeUndefined();
});

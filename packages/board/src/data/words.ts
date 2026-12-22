/** What the harness writes for itself, as a human reads it: used by the live timeline and by a past
 * run's transcript alike. */

/** A memory note's id: `n` then hex and digits in dashed parts — never a word a human reads. */
const NOTE_ID = /^n[0-9a-f]{6,}-[0-9a-f-]{8,}[,.;]?$/;

/** A warning's trailing list of note ids, counted: `… changed: 13 notes`. */
export function counted(text: string): string {
  const words = text.split(/\s+/);
  const first = words.findIndex((w) => NOTE_ID.test(w));
  if (first < 0) return text;
  const rest = words.slice(first).filter((w) => w !== '');
  if (rest.length < 2 || !rest.every((w) => NOTE_ID.test(w))) return text;
  return `${words.slice(0, first).join(' ').replace(/:$/, '')}: ${rest.length} notes`;
}

/** The memory's account of a turn, `[memory: 1 claim(s) of summoner's kept, …]`, said plainly. */
export function kept(text: string): string | undefined {
  const m =
    /^\[memory: (\d+) claim\(s\) of .+?'s kept, (\d+) grounded by checked, (\d+) by corroborated(.*)\]$/s.exec(
      text,
    );
  if (!m) return undefined;
  const [, n = '0', checked = '0', seconded = '0', why = ''] = m;
  const parts = [`memory kept ${n} note${n === '1' ? '' : 's'}`];
  if (checked !== '0') parts.push(`${checked} checked`);
  if (seconded !== '0') parts.push(`${seconded} seconded`);
  const unchecked = [...why.matchAll(/; (\d+) not checked/g)].reduce((s, x) => s + Number(x[1]), 0);
  if (unchecked > 0) parts.push(`${unchecked} not checked`);
  const count = (re: RegExp) => [...why.matchAll(re)].reduce((s, x) => s + Number(x[1]), 0);
  // Held for a later check, and grounded later: a claim on a test its own session wrote.
  const held = count(/; (\d+) held for a later check/g);
  if (held > 0) parts.push(`${held} held`);
  const later = count(/; (\d+) earlier grounded/g);
  if (later > 0) parts.push(`${later} grounded later`);
  return parts.join(' · ');
}

/** The body's answer as the human reads it: its `@U` lines are the harness's. */
export function spoken(text: string): string {
  const lines = text.split('\n').filter((l) => !l.trimStart().startsWith('@U '));
  while (lines.length > 0 && /^\s*(---)?\s*$/.test(lines[lines.length - 1] ?? '')) lines.pop();
  return lines.join('\n');
}

import { readFileSync } from 'node:fs';
import { expect, test } from 'vitest';
import { described, rank } from './Builder.tsx';

/** Every unit the build has, read from its own list: the Builder names each and gives it a place. */
test('the Builder names every unit of the build', () => {
  const units = readFileSync(
    new URL('../../../../crates/mikata-loop/src/units.rs', import.meta.url),
    'utf8',
  );
  const ids = [...units.matchAll(/^pub const [A-Z_]+: &str = "([a-z_]+)";$/gm)].map((m) => m[1]);
  expect(ids).toContain('memory');
  expect(ids).toContain('requirements');
  const unknown = rank('no such unit');
  for (const id of ['returns', ...ids] as string[]) {
    const unit = { id, kind: 'native', version: '1', on: true, frame: false, tightens: false };
    expect(described(unit).name, id).not.toBe(id);
    expect(rank(id), id).toBeLessThan(unknown);
  }
});

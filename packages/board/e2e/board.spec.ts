/**
 * The board end to end, at phone (390×844) and desktop (1440×900) in both themes: screenshots,
 * rendered text contrast (WCAG AA), a label on every coloured node, the router, the drawer, the
 * theme and hostile text.
 */
import { fileURLToPath } from 'node:url';
import { expect, type Page, test } from '@playwright/test';
import { FIXTURE_NOW, fixtureWorlds } from '../src/data/fixtures.ts';
import { fixtureInsights } from '../src/data/insightsFixtures.ts';
import { fixtureIntegrations, fixtureMetrics } from '../src/data/metricsFixtures.ts';

/** Where the screenshots go: test-results/screens/<project>-<theme>-<page>.png. */
const screen = (file: string) =>
  fileURLToPath(new URL(`../test-results/screens/${file}.png`, import.meta.url));

const LIVE = fixtureWorlds.worlds.find((w) => w.name === 'tempest-try');
if (!LIVE) throw new Error('the fixtures hold tempest-try');

/** The workspace's harness, for the rail's runtime status and the session's Live run. */
const UNITS = {
  units: ['memory', 'plan', 'gate', 'secrets'].map((id) => ({
    id,
    kind: 'native',
    version: '1',
    on: true,
    frame: false,
    tightens: false,
  })),
  profiles: [],
  holes: [],
};

/**
 * Opens the board at `hash`, with `/api/worlds` answering `body` and each workspace's reads
 * answered by fixtures (its harness, its desk, no runs). Every CSP violation the page reports is
 * collected, and `violations` reads them: the page runs under the board server's own CSP.
 */
async function open(page: Page, hash: string, body: unknown = fixtureWorlds) {
  await page.addInitScript(() => {
    const seen: string[] = [];
    (window as { __csp?: string[] }).__csp = seen;
    document.addEventListener('securitypolicyviolation', (e) =>
      seen.push(`${e.violatedDirective} ${e.blockedURI}`),
    );
  });
  await page.clock.setFixedTime(FIXTURE_NOW);
  const json = (b: unknown) => ({ contentType: 'application/json', body: JSON.stringify(b) });
  await page.route('**/api/worlds', (r) => r.fulfill(json(body)));
  await page.route('**/api/session', (r) => r.fulfill(json({ csrf: 'ab'.repeat(32) })));
  await page.route('**/api/sessions', (r) => r.fulfill(json({ sessions: [] })));
  await page.route('**/api/w/**', (r) => {
    const part = new URL(r.request().url()).pathname.split('/')[4];
    if (part === 'units') return r.fulfill(json(UNITS));
    if (part === 'desk') {
      return r.fulfill(json({ verify: ['cargo test'], done: [], branch: 'main' }));
    }
    if (part === 'runs') return r.fulfill(json({ runs: [], more: 0 }));
    return r.fulfill(json({}));
  });
  await page.route('**/api/metrics?*', (r) => r.fulfill(json(fixtureMetrics)));
  await page.route('**/api/insights?*', (r) => r.fulfill(json(fixtureInsights)));
  await page.route('**/api/integrations', (r) => r.fulfill(json(fixtureIntegrations)));
  await page.routeWebSocket('**/ws/board', () => {});
  await page.routeWebSocket('**/ws/session/**', () => {});
  await page.goto(`/${hash}`);
  await expect(page.locator('.shell')).toBeVisible();
}

/** The CSP violations the page has reported. */
function violations(page: Page) {
  return page.evaluate(() => (window as { __csp?: string[] }).__csp ?? ['no CSP listener']);
}

/**
 * Every visible text node whose colour misses WCAG AA on what is behind it: 4.5:1, or 3:1 for
 * large text. Backgrounds are composited up the tree over the page's own.
 */
function lowContrast(page: Page) {
  return page.evaluate(() => {
    type C = [number, number, number, number];
    const parse = (s: string): C | undefined => {
      const n = (s.match(/-?[\d.]+(?:e-?\d+)?/g) ?? []).map(Number);
      const [r = 0, g = 0, b = 0, a = 1] = n;
      if (s === 'transparent') return [0, 0, 0, 0];
      if (s.startsWith('color')) return [r * 255, g * 255, b * 255, a];
      if (s.startsWith('rgb') && n.length >= 3) return [r, g, b, a];
      return undefined;
    };
    const over = (top: C, under: C): C => {
      const a = top[3] + under[3] * (1 - top[3]);
      if (a === 0) return [0, 0, 0, 0];
      const m = (i: 0 | 1 | 2) => (top[i] * top[3] + under[i] * under[3] * (1 - top[3])) / a;
      return [m(0), m(1), m(2), a];
    };
    const lum = (c: C) => {
      const ch = (v: number) => {
        const x = v / 255;
        return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
      };
      return 0.2126 * ch(c[0]) + 0.7152 * ch(c[1]) + 0.0722 * ch(c[2]);
    };
    const backdrop = (el: Element | null): C => {
      const layers: C[] = [];
      for (let e = el; e; e = e.parentElement) {
        const c = parse(getComputedStyle(e).backgroundColor);
        if (c && c[3] > 0) layers.push(c);
        if (c && c[3] >= 1) break;
      }
      let acc: C = [255, 255, 255, 1];
      for (const l of layers.reverse()) acc = over(l, acc);
      return acc;
    };
    const out: string[] = [];
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      const el = n.parentElement;
      if (!el || !n.textContent?.trim()) continue;
      const r = el.getBoundingClientRect();
      const cs = getComputedStyle(el);
      if (r.width === 0 || r.height === 0 || cs.visibility === 'hidden') continue;
      if (el.closest('[hidden]')) continue;
      const fg = parse(cs.color);
      if (!fg) {
        out.push(`${n.textContent.trim()}: unreadable colour ${cs.color}`);
        continue;
      }
      if (fg[3] === 0) continue; // gradient text: the wordmark, a logotype
      const bg = backdrop(el);
      const shown = over(fg, bg);
      const [hi, lo] = [lum(shown), lum(bg)].sort((a, b) => b - a) as [number, number];
      const ratio = (hi + 0.05) / (lo + 0.05);
      const px = Number.parseFloat(cs.fontSize);
      const large = px >= 24 || (px >= 18.66 && Number(cs.fontWeight) >= 700);
      const disabled = el.closest(':disabled, [aria-disabled="true"]') !== null;
      if (!disabled && ratio < (large ? 3 : 4.5)) {
        out.push(`${n.textContent.trim().slice(0, 40)}: ${ratio.toFixed(2)}`);
      }
    }
    return out;
  });
}

/** Coloured nodes without words beside them. */
function unlabelled(page: Page) {
  return page.$$eval('[data-tone], [data-race]', (els) =>
    els
      .filter((e) => !(e.querySelector('.mark-label')?.textContent ?? '').trim())
      .map((e) => `${e.tagName} ${e.className}`),
  );
}

const GONE =
  fixtureWorlds.missing.find((m) => m.name === 'old-spike') ??
  (() => {
    throw new Error('the fixtures hold old-spike, missing');
  })();

const PAGES: [string, string][] = [
  ['session', `#/w/${LIVE.id}`],
  ['runs', `#/w/${LIVE.id}/runs`],
  ['world-missing', `#/w/${GONE.id}`],
  ['settings', '#/settings'],
  ['metrics', '#/metrics'],
  ['integrations', '#/integrations'],
];

for (const theme of ['dark', 'light'] as const) {
  test.describe(`${theme} theme`, () => {
    test.use({ colorScheme: theme });

    for (const [name, hash] of PAGES) {
      test(`${name}: screenshot, contrast, labels`, async ({ page }, info) => {
        await page.emulateMedia({ reducedMotion: 'reduce' });
        await open(page, hash);
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await expect(page.locator('.shell[data-load="ready"]')).toBeAttached();
        await page.screenshot({
          path: screen(`${info.project.name}-${theme}-${name}`),
          fullPage: name === 'metrics' || name === 'integrations',
        });
        expect(await lowContrast(page)).toEqual([]);
        expect(await unlabelled(page)).toEqual([]);
        expect(await violations(page)).toEqual([]);
      });
    }

    test('the open drawer reads too', async ({ page }, info) => {
      test.skip(info.project.name !== 'phone', 'the drawer is the phone layout');
      await page.emulateMedia({ reducedMotion: 'reduce' });
      await open(page, `#/w/${LIVE.id}/runs`);
      await page.getByRole('button', { name: 'Menu' }).click();
      await expect(page.locator('#pf-rail')).toBeVisible();
      await page.screenshot({ path: screen(`${info.project.name}-${theme}-rail`) });
      expect(await lowContrast(page)).toEqual([]);
      expect(await unlabelled(page)).toEqual([]);
    });
  });
}

test("the page runs under the board server's CSP", async ({ page }) => {
  const res = await page.request.get('/');
  expect(res.headers()['content-security-policy']).toContain("require-trusted-types-for 'script'");
  await open(page, '#/settings');
  await page.getByRole('radio', { name: 'light' }).check();
  await page.goto(`/#/w/${LIVE.id}/s/r-17`);
  await expect(page.getByRole('textbox', { name: 'Ask Mikata' })).toBeVisible();
  expect(await violations(page)).toEqual([]);
});

test('the front page opens the workspace worked in last; the rail lists every one', async ({
  page,
}, info) => {
  await open(page, '#/');
  await expect(page).toHaveURL((u) => u.hash === `#/w/${LIVE.id}`);
  if (info.project.name === 'phone') await page.getByRole('button', { name: 'Menu' }).click();
  const picker = page.getByRole('combobox', { name: 'Workspace' });
  await expect(picker).toHaveValue(LIVE.id);
  for (const name of ['sqlglot', 'tempest-try', 'notes']) {
    await expect(picker.locator('option', { hasText: name })).toHaveCount(1);
  }
});

test('deep links land, the back button returns', async ({ page }) => {
  await open(page, `#/w/${LIVE.id}/memory`);
  await expect(page.locator('a.pf-navlink[aria-current="page"]')).toContainText('Memory');
  await page.goto(`/#/w/${LIVE.id}/s/r-17`);
  await expect(page.getByRole('textbox', { name: 'Ask Mikata' })).toBeVisible();
  await page.goBack();
  await expect(page.locator('a.pf-navlink[aria-current="page"]')).toContainText('Memory');
  await expect(page).toHaveTitle(/tempest-try · Mikata/);
});

test('an unknown address and an unknown workspace are said to be', async ({ page }) => {
  await open(page, '#/nowhere/at/all');
  await expect(page.getByText('Nothing at this address')).toBeVisible();
  await page.goto('/#/w/ghost-0/s/x');
  await expect(page.getByText('No such workspace')).toBeVisible();
  await page.goto(`/#/w/${GONE.id}`);
  await expect(page.getByRole('heading', { name: 'old-spike is missing' })).toBeVisible();
  await expect(page.getByText('mikatad board forget /tmp/old-spike')).toBeVisible();
});

test('the theme holds across a reload, from the top bar or the settings', async ({ page }) => {
  await open(page, '#/settings');
  await page.getByRole('radio', { name: 'light' }).check();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  // The top bar's button walks auto → light → dark.
  await page.getByRole('button', { name: /^Theme: light/ }).click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
});

test('the rail is a drawer at phone width, focus in and back', async ({ page }, info) => {
  test.skip(info.project.name !== 'phone', 'phone only');
  await open(page, `#/w/${LIVE.id}/runs`);
  const rail = page.locator('#pf-rail');
  await expect(rail).toBeHidden();
  expect(await rail.evaluate((e) => (e as HTMLElement).inert)).toBe(true);
  const menu = page.getByRole('button', { name: 'Menu' });
  await menu.click();
  await expect(rail).toBeVisible();
  expect(await rail.evaluate((e) => (e as HTMLElement).inert)).toBe(false);
  await expect(page.locator('#pf-rail :focus')).toHaveCount(1);
  await page.keyboard.press('Escape');
  await expect(rail).toBeHidden();
  await expect(page.getByRole('button', { name: 'Menu' })).toBeFocused();
  await page.getByRole('button', { name: 'Menu' }).click();
  await rail.getByRole('link', { name: 'Harness Builder', exact: true }).click();
  await expect(rail).toBeHidden();
  await expect(page).toHaveURL(/\/builder$/);
});

test('hostile text from the server stays text', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(e.message));
  const evil = {
    ...LIVE,
    id: 'evil-1',
    name: '<img src=x onerror="window.__pwned=1">‮gnp.exe',
    path: '/tmp/<script>window.__pwned=2</script>',
    remote: 'javascript:window.__pwned=3',
  };
  await open(page, '#/w/evil-1', { worlds: [evil] });
  await expect(page.locator('.ss-empty')).toContainText('<img src=x');
  await expect(page.locator('.ss-empty .safe-esc')).toHaveText('\\u{202e}');
  await expect(page.locator('.pf-path')).toContainText('<script>');
  expect(
    await page.locator('main img, main script, .pf-rail script, a[href^="javascript"]').count(),
  ).toBe(0);
  expect(await page.evaluate(() => (window as { __pwned?: number }).__pwned)).toBeUndefined();
  expect(errors).toEqual([]);
});

test('a page that loads with no console error', async ({ page }) => {
  const errors: string[] = [];
  page.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
  await open(page, `#/w/${LIVE.id}`);
  await expect(page.locator('.ss')).toBeVisible();
  expect(errors).toEqual([]);
});

test('the metrics page reads every ask: its numbers, its charts with legends, hover, and hostile words as text', async ({
  page,
}) => {
  await open(page, '#/metrics');
  const kpis = page.getByRole('region', { name: 'Headline numbers' });
  await expect(kpis).toContainText('Asks');
  // Nothing on it is wider than its card, at either width: a wide table scrolls in its card.
  const sticksOut = await page.evaluate(
    () =>
      [...document.querySelectorAll('main .mx-card > *')].filter((e) => {
        const card = (e.parentElement as Element).getBoundingClientRect();
        return e.getBoundingClientRect().right > card.right + 1;
      }).length,
  );
  expect(sticksOut).toBe(0);
  expect(
    await page.evaluate(() => {
      const d = document.scrollingElement as Element;
      return d.scrollWidth - d.clientWidth;
    }),
  ).toBeLessThanOrEqual(0);
  await expect(kpis).toContainText('6 calls unpriced');
  await expect(page.locator('.mx-hit')).toHaveCount(13);
  await expect(page.locator('.mx-legend').first()).toContainText('Tools');
  // A bar says what it is, to the pointer and to the keyboard.
  await page.locator('.mx-hit').nth(4).hover();
  await expect(page.getByRole('tooltip')).toContainText('Blocked by the end gate');
  // Away from the charts: onto the page's heading, wherever the page has scrolled to.
  await page.getByRole('heading', { name: 'Metrics', level: 1 }).hover();
  await expect(page.getByRole('tooltip')).toHaveCount(0);
  await page.locator('.mx-hit').first().focus();
  await expect(page.getByRole('tooltip')).toContainText('Landed');
  // The pointer passing over and away does not take the focused bar's card with it.
  await page.locator('.mx-hit').nth(4).hover();
  await expect(page.getByRole('tooltip')).toContainText('Blocked by the end gate');
  await page.getByRole('heading', { name: 'Metrics', level: 1 }).hover();
  await expect(page.getByRole('tooltip')).toContainText('Landed');
  await expect(page.getByRole('region', { name: 'Harnesses compared' })).toContainText('-reader');
  expect(await page.locator('main').textContent()).not.toContain('$0.00');
  expect(await page.locator('main img, main script').count()).toBe(0);
  await expect(page.locator('main .safe-esc').first()).toHaveText('\\u{202e}');
  await page.getByRole('button', { name: '28d' }).click();
  await expect(page.getByRole('button', { name: '28d' })).toHaveAttribute('aria-pressed', 'true');
});

test('the integrations page is read-only and shows key sources, never values', async ({ page }) => {
  await open(page, '#/integrations');
  await expect(page.getByText('env OPENROUTER_API_KEY: set')).toBeVisible();
  expect(await page.locator('main input, main textarea, main select').count()).toBe(0);
  await page.getByText('How to add an MCP server').click();
  await expect(
    page.locator('details', { hasText: 'How to add an MCP server' }).locator('.howto-text'),
  ).toBeVisible();
});

test('Slate is the default and an explicit Native choice survives reload', async ({ page }) => {
  await open(page, '#/settings');
  const root = page.locator('html');
  await expect(root).toHaveAttribute('data-palette', 'slate');
  await page.getByText('Native', { exact: true }).click();
  await expect(root).not.toHaveAttribute('data-palette');
  await page.reload();
  await expect(page.getByRole('radio', { name: /Native/ })).toBeChecked();
  await page.getByText('Slate', { exact: true }).click();
  await expect(root).toHaveAttribute('data-palette', 'slate');
});

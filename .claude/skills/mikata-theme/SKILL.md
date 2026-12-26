---
name: mikata-theme
description: Mikata's design system — Slate (the default on the board and in the terminal) and the native Bio Digital (dark) and Bio Pearl (light) looks. Use when building or styling any Mikata surface: the board, the docs site, the website, the CLI's colours, cards, decks, banners or other images.
---

# The Mikata design system

## Slate, the default (since 2026-12-18, PR #535)

**Slate** is what a reader sees first, on the board and in the terminal: calm blue-gray surfaces,
a soft blue brand, colour kept for what changed and what failed. The owner chose it over the neon
look for long sessions.

| Role | Dark | Light |
|---|---|---|
| page / panel / raised | `#0D1119` / `#141B26` / `#1D2735` | `#F3F6FB` / `#FFFFFF` / `#EAF0F8` |
| line / strong | `#303C4D` / `#475B74` | `#CDD8E6` / `#94A9C5` |
| text / muted | `#E8EDF6` / `#AAB8CB` | `#182339` / `#4A5B74` |
| brand stops (hot, coral, amber roles) | `#91AFFF`, `#83C4EF`, `#71CECE` | `#365AB1`, `#21699A`, `#126E75` |
| verified (mint) | `#79DBB2` | `#09674C` |
| warning, unchecked (amber) | `#F2C37C` | `#865104` |
| error (coral) | `#FF939D` | `#B42542` |
| info | `#92CAFF` | `#235BA5` |
| your prompt (terminal) | lavender `#C4B5FD` | `#6548A6` |

Slate's rules:
- **Quiet by default.** No neon glow, no success glow, no decorative gradients or pulses; thin
  borders; tool cards neutral. Strong colour only for a change, a failure or a warning.
- **Mint** means verified; **amber** means attention, including a change that landed without a
  check (Unchecked); **coral** means failed. Never colour alone: an icon and a word with it.
- The Mikata logo keeps its own pink-to-amber colours on every palette: the brand lives in the
  mark, not in the chrome.

Where it lives: the board sets `data-palette="slate"` over `data-scheme="neon"` (Settings →
Palette; **Native** is Bio), `packages/theme/src/tokens.css` under `/* ── palettes`, mirrored in
`src/index.ts`'s `palettes`; the terminal's `Scheme::Slate` in `crates/mikata-tui/src/theme.rs`
(`/theme slate|neon|studio`). The website (mikata.kaginari.org) keeps Bio by the owner's choice (2026-12-20); only its
terminal screenshot shows Slate.

## Bio Digital and Bio Pearl, the native look

**Bio Digital** (dark: immersive, technical) and **Bio Pearl** (light: clean, sophisticated): a
living, modular AI engineering environment. Mikata's mark
(`assets/source/mikata-mark.png`: a living cell flowing into a digital one, hot pink through coral
to amber) is its reference. It is the `neon` scheme: the board's **Native** palette and
`/theme neon` in the terminal, no longer the default. The races keep their **hex** frames and
their own colours in the experimental modes only.

The rules (the owner's, 2026-11-25):
- **Hot pink, coral, amber** are the brand. The pink-to-amber gradient is reserved for branding,
  primary actions, selected navigation and the runtime's important connections.
- **Lime** (yellow-green) is biological energy: active agents, successful execution, verification,
  connected plugins. Never a conventional emerald or turquoise. Words on lime are dark olive
  (`--mn-success-on`). The bio gradient is reserved for meaningful execution and verification.
- **Icons**: Lucide line icons, one stroke width (the board's `ui/Icon.tsx`: `Icon`, and `Glyph`
  for the status glyph names). Never an emoji as an interface icon.
- **Type**: Space Grotesk for the interface, JetBrains Mono for code, logs,
  configuration and technical metrics.
- The Harness Builder stays visibly connected: the runtime at the centre, edges to every unit and
  plugin (native pink, plugin amber, off dashed grey, live lime).

## The source of truth

- `packages/theme/src/tokens.css` — the web tokens (`--mn-*`), dark by default, light under
  `:root[data-theme="light"]`, and the components below. Import it as `@mikata/theme/tokens.css`.
- `packages/theme/src/index.ts` — the same palette for TypeScript (`dark`, `light`, `races`) and
  `contrast()`. The CLI's Ink colours come from here.
- Its test holds the two files equal and every text colour at WCAG AA on every surface. A new
  colour goes into both files and the test's lists.

Read colours from tokens, always: a hex literal in a component is a second source of truth.

## The vocabulary

Semantic roles, derived for every scheme in `:root`, set exactly for Bio Digital and Bio Pearl and overridden per palette (Slate above):

| Word | Token | Meaning |
|---|---|---|
| surface | `--mn-bg`, `--mn-panel`, `--mn-panel-raised`, `--mn-surface-hover` | page, container, a container on a container, hover |
| line | `--mn-line`, `--mn-line-strong` | borders, dividers |
| text | `--mn-text`, `--mn-text-muted`, `--mn-text-faint` | words, secondary words, metadata |
| brand fills | `--mn-hot`, `--mn-coral`, `--mn-amber` | fills, edges, gradients — not words on the light page |
| brand words | `--mn-holo` (hot), `--mn-gold` (amber) | the brand as text, AA on every surface |
| brand gradients | `--mn-gradient`, `--mn-gradient-full` | branding, primary actions, selection, connections |
| on the brand | `--mn-brand-surface` + `--mn-on-brand` | a bar, a primary button, a selected item, with its words |
| brand as words | `--mn-brand-ink` | a title clipped to the brand, AA on the page |
| **bio** | `--mn-success-fill`, `--mn-success-text`, `--mn-success-bg`, `--mn-success-border`, `--mn-success-on`, `--mn-gradient-bio` | alive, connected, verified |
| semantic | `--mn-warning(-bg)`, `--mn-error(-bg)`, `--mn-info(-bg)`, `--mn-alarm` | attention, failure, information |
| failure | `--mn-error-text`, `-border`, `-hover`, `-critical`, `--mn-glow-error`, `--mn-gradient-error` | a vermilion measured apart from the brand pink; the full red (panel, edge, glow) only where the end gate refused an answer — a failed call is a mark on its own line |
| run state | `--mn-state-running`, `-thinking`, `-verified`, `-waiting`, `-failed`, `-blocked`, `-recovering`, `-paused`, `-disabled` | what a run is doing; always with an icon and a word, never colour alone: running and verified are one family, failed and blocked one red |
| graph | `--mn-edge-native`, `--mn-edge-plugin`, `--mn-edge-active`, `--mn-edge-disabled`, `--mn-canvas-grid` | the Builder's wires and canvas |
| effects | `--mn-glow`, `--mn-glow-soft`, `--mn-glow-success`, `--mn-shadow` | glow and depth |
| race colour | `--mn-race-<race>` / `races.<race>` | anything that belongs to one race: its lane, prefix, card |
| panel | `.mn-panel` | rounded, thin holo border, inner glow |
| **hex** | `.mn-hex` | the frame of every race icon |
| title | `.mn-title` | the name and page titles only |
| data | `.mn-mono` | ids, logs, numbers, wire lines |
| interactive | `.mn-interactive` | hover: border brightens and pulses, one scan line; active: gold flash |
| stream | `.mn-stream` | faint scrolling code behind a page — decoration, never content |

Type: `--mn-font-ui` and `--mn-font-title` are Space Grotesk, `--mn-font-mono` JetBrains Mono; the board
bundles both (`@fontsource`, imported in `main.tsx`; the CSP allows no other font source).

## The assets

| What | Where |
|---|---|
| Mikata's logo, for dark and light pages | `assets/brand/mikata-logo-{dark,light}.png`, from `assets/source/mikata-logo-{dark,light}.svg` |
| Mikata's icon (the mark on its tile) | `assets/brand/mikata-icon{,@256,@128,@64,@32}.png`, `favicon.ico`, from `assets/source/mikata-icon.svg` |
| the link card | `assets/brand/social-preview.png` (1280×640) |
| Mnemorph's emblem, banner and deck (the races, experimental) | `docs/experimental/assets/mnemorph-*` |
| race icons, already cut to hexagons | `assets/portraits/<race>{,@64,@32}.png` |
| race cards | `assets/cards/<race>.png` — drawn by `python3 tools/cards.py` |
| fonts for images | `assets/fonts/` (Cinzel, Rajdhani; OFL) |

## A surface is done when

1. Every colour, font and radius is a token.
2. It reads in **both** modes: switch `data-theme` and look at each. Text keeps WCAG AA (4.5:1)
   on every surface **and on its own tint** (a tag's text on its tag's background).
3. Motion stops under `prefers-reduced-motion` — the tokens' components already do; new animation
   joins that block.
4. Focus is visible on every interactive element (`.mn-interactive` gives the holo ring).
5. Diagrams and other paper-drawn images keep their light sheet in dark mode (the site's
   `.mermaid` rule).
6. You have **seen** it: a screenshot of each mode, not only a passing build.

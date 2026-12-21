# UI Skills Compliance (Stage 1)

Stage 1 has no rendered UI surface. This document records how every normative
rule from the required skills is carried into the Rust rewrite so that Stage 3/4
implementation and the end-of-UI-stage audit can be checked against it.

## Required commands and saved outputs

Run with a temporary npm cache because the default cache was locked:

```powershell
$cache = Join-Path $env:LOCALAPPDATA 'Temp\opencode\npm-cache2'
npx --yes --cache $cache ui-skills@0.2.4 start
npx --yes --cache $cache ui-skills@0.2.4 categories
npx --yes --cache $cache ui-skills@0.2.4 list
npx --yes --cache $cache ui-skills@0.2.4 list --category motion
npx --yes --cache $cache ui-skills@0.2.4 get baseline-ui
```

Outputs are in `docs/ui-skills/`: `start.txt`, `categories.txt`, `list.txt`,
`list-motion.txt`, `baseline-ui.txt`, `fixing-motion-performance.txt`,
`fixing-accessibility.txt`, `create-design-md.txt`, `improve-ui.txt`,
`animation-systems.txt`, `animate.txt` (disambiguation output),
`animate-emilkowalski.txt`, and `animation-performance.txt`.

## Stack mapping

| Skill rule | Rust/Dioxus mapping | Stage 1 status |
|---|---|---|
| React `motion/react` / `framer-motion` for JS animation | No JS app logic is planned. Motion will be Rust-driven CSS transitions/keyframes or WAAPI through the webview, or native equivalents if the G1 fallback stack is chosen. | Satisfied by absence; revisit if an audited JS shim is introduced. |
| `tw-animate-css` for Tailwind entrance/micro-animations | Optional Tailwind layer loaded from local assets only; no remote CSS. | Not used yet. |
| `cn` class-logic utility | Rust helper that composes static class names and resolves variants; no JS class merging. | Not used yet. |
| `useEffect` for render logic | Rust state machine in `leaklens-app`; effects are explicit commands, not JS hooks. | Satisfied by architecture. |
| Base UI / Radix / React Aria primitives | `dioxus-primitives` is the planned primitive owner for keyboard/focus behavior. | Planned in ADR-0002. |

## Baseline UI rules

| # | Rule | Stage 1 disposition | Implementation hook |
|---|---|---|---|
| 1 | MUST use Tailwind CSS defaults unless custom values already exist or are explicitly requested | Accepted; no custom tokens yet | `DESIGN.md` omits token sections until Stage 4 evidence exists |
| 2 | MUST use `motion/react` when JavaScript animation is required | N/A: no JavaScript app logic | Motion surface is Rust + CSS; audited shim only if G1 requires it |
| 3 | SHOULD use `tw-animate-css` for entrance and micro-animations in Tailwind CSS | Deferred | Local CSS asset in Stage 4 |
| 4 | MUST use `cn` for class logic | N/A: no JS class logic | Rust class composer if needed |
| 5 | MUST use accessible component primitives for keyboard/focus behavior | Accepted | `dioxus-primitives` |
| 6 | MUST use the project's existing component primitives first | Accepted | No primitives exist yet; first shared primitive must be recorded in `DESIGN.md` |
| 7 | NEVER mix primitive systems within the same interaction surface | Accepted | One primitive owner per surface |
| 8 | SHOULD prefer Base UI for new primitives if compatible with the stack | Mapped to `dioxus-primitives` as the compatible Rust equivalent | ADR-0002 |
| 9 | MUST add `aria-label` to icon-only buttons | Accepted | Stage 4 component checklist |
| 10 | NEVER rebuild keyboard or focus behavior by hand unless explicitly requested | Accepted | Use `dioxus-primitives` |
| 11 | MUST use an AlertDialog for destructive or irreversible actions | Accepted | Irreversible SEAL actions use a focus-trapped dialog primitive |
| 12 | SHOULD use structural skeletons for loading states | Accepted | Rust state machine emits `Loading` state; CSS skeleton, not spinner-only |
| 13 | NEVER use `h-screen`; use `h-dvh` | Accepted | Tailwind class rule in Stage 4 |
| 14 | MUST respect `safe-area-inset` for fixed elements | Accepted | CSS env()/Tailwind safe-area utilities |
| 15 | MUST show errors next to where the action happens | Accepted | Error state owned by the relevant Rust component |
| 16 | NEVER block paste in `input` or `textarea` | Accepted; core MEASURE flow depends on paste | No paste handler restrictions |
| 17 | NEVER add animation unless explicitly requested | Accepted | Zero animation in Stage 1 |
| 18 | MUST animate only compositor props (`transform`, `opacity`) | Accepted | Motion token contract in Stage 4 |
| 19 | NEVER animate layout properties | Accepted | CSS lint review + G1 trace |
| 20 | SHOULD avoid animating paint properties except small local UI | Accepted | Small text/icon states only |
| 21 | SHOULD use `ease-out` on entrance | Accepted | Motion token contract |
| 22 | NEVER exceed `200ms` for interaction feedback | Accepted | G1 measurement gate |
| 23 | MUST pause looping animations when off-screen | Accepted | IntersectionObserver or native lifecycle pause |
| 24 | SHOULD respect `prefers-reduced-motion` | Accepted | CSS media query + Rust setting |
| 25 | NEVER introduce custom easing curves unless explicitly requested | Accepted | Small named curve set only |
| 26 | SHOULD avoid animating large images or full-screen surfaces | Accepted | Live Lens frames are not animated CSS surfaces |
| 27 | MUST use `text-balance` for headings and `text-pretty` for body | Accepted | Tailwind defaults in Stage 4 |
| 28 | MUST use `tabular-nums` for data | Accepted | Findings/score views in Stage 4 |
| 29 | SHOULD use `truncate` or `line-clamp` for dense UI | Accepted | Findings list |
| 30 | NEVER modify `letter-spacing` unless explicitly requested | Accepted | No tracking utilities |
| 31 | MUST use a fixed `z-index` scale | Accepted | Named scale, no arbitrary values |
| 32 | SHOULD use `size-*` for square elements | Accepted | Tailwind rule |
| 33 | NEVER animate large `blur()` or `backdrop-filter` surfaces | Accepted | No blur effects in Stage 1 |
| 34 | NEVER apply `will-change` outside an active animation | Accepted | Surgical use only after measurement |
| 35 | NEVER use `useEffect` for render logic | N/A: Rust state machine | No JS hooks |
| 36 | NEVER use gradients unless explicitly requested | Accepted | `.confidentiality_high` design direction is restrained/flat |
| 37 | NEVER use purple or multicolor gradients | Accepted | No gradients |
| 38 | NEVER use glow effects as primary affordances | Accepted | Solid bars and focus rings only |
| 39 | SHOULD use Tailwind default shadow scale | Accepted | No custom shadows yet |
| 40 | MUST give empty states one clear next action | Accepted | MEASURE/SEAL/PROVE empty states in Stage 4 |
| 41 | SHOULD limit accent color usage to one per view | Accepted | `DESIGN.md` |
| 42 | SHOULD use existing theme/Tailwind tokens before new ones | Accepted | No custom tokens until evidence exists |

## Motion performance rules

| Rule | Stage 1 disposition | Implementation hook |
|---|---|---|
| Do not interleave layout reads and writes in the same frame | Accepted | Rust frame scheduler batches measurement before writes |
| Do not animate layout continuously on large/meaningful surfaces | Accepted | Compositor-only motion |
| Do not drive animation from scroll events | Accepted | No scroll-linked motion planned |
| No rAF loops without a stop condition | Accepted | Any WAAPI/rAF loop must have a Rust-owned stop signal |
| Do not mix multiple animation systems that each measure/mutate layout | Accepted | One motion owner per surface |
| Default to transform and opacity | Accepted | Motion tokens |
| JS-driven animation only when interaction requires it | Accepted | Rust owns interaction intent |
| Paint/layout animation only on small isolated surfaces | Accepted | Exception requires written justification |
| Measure once, then animate via transform/opacity | Accepted | FLIP-style where needed |
| Batch DOM reads before writes | Accepted | Rust state update batches metrics |
| Do not read layout repeatedly during animation | Accepted | G1 trace |
| Prefer FLIP for layout-like effects | Deferred | Stage 4 |
| Prefer Scroll/View timelines when available | N/A unless a scroll surface is added | Revisit per surface |
| Use IntersectionObserver for visibility and pausing | Accepted | Webview lifecycle hook |
| Do not poll scroll position | Accepted | No scroll polling |
| Pause/stop animations when off-screen | Accepted | Lifecycle hook |
| Scroll-linked motion must not trigger continuous layout/paint on large surfaces | Accepted | No large scroll-linked motion |
| Paint animation only on small isolated elements | Accepted | Text/icon exceptions only |
| Do not animate paint-heavy properties on large containers | Accepted | No large paint animation |
| Do not animate CSS variables for transform/opacity/position | Accepted | No variable animation |
| Do not animate inherited CSS variables | Accepted | Locally scoped only |
| Compositor motion requires layer promotion; never assume it | Accepted | Validate with G1 trace |
| Use `will-change` temporarily and surgically | Accepted | Only during active animation |
| Avoid many/large promoted layers | Accepted | Live Lens frame budget |
| Validate layer behavior with tooling when performance matters | Accepted | G1 evidence |
| Keep blur animation small and one-shot; never continuously or on large surfaces | Accepted | No blur animation in Stage 1 |
| Prefer opacity/translate before blur | Accepted | Motion decision order |
| Use view transitions only for navigation-level changes | Accepted | No view transitions yet |
| Avoid view transitions for interaction-heavy UI or interruptible/cancellable flows | Accepted | No view transitions yet |
| Treat size changes as potentially layout-triggering | Accepted | G1 measurement |
| Do not migrate/rewrite animation libraries unless requested | Accepted | No migration; Rust rewrite is the requested project change |
| Never partially migrate APIs or mix styles in one component | Accepted | One owner per surface |
| Enforce critical rules first | Accepted | Review order in Stage 4 audits |

## Accessibility rules

| Rule | Stage 1 disposition | Implementation hook |
|---|---|---|
| Every interactive control must have an accessible name | Accepted | Stage 4 component contract |
| Icon-only buttons must have `aria-label`/`aria-labelledby` | Accepted | Stage 4 component contract |
| Every input/select/textarea must be labeled | Accepted | Stage 4 form contract |
| Links must have meaningful text | Accepted | Copy review |
| Decorative icons must be `aria-hidden` | Accepted | Component contract |
| No `div`/`span` buttons without full keyboard support | Accepted | Native/`dioxus-primitives` only |
| All interactive elements reachable by Tab | Accepted | Focus-order test |
| Focus must be visible | Accepted | Focus-ring token |
| Do not use `tabindex > 0` | Accepted | Static assertion in review |
| Escape closes dialogs/overlays when applicable | Accepted | Dialog primitive |
| Modals trap focus while open | Accepted | Dialog primitive |
| Restore focus to trigger on close | Accepted | Dialog primitive |
| Set initial focus inside dialogs | Accepted | Dialog primitive |
| Dialog open must not scroll unexpectedly | Accepted | Dialog primitive |
| Prefer native elements over role hacks | Accepted | Dioxus semantic elements |
| Role-based widgets must include required ARIA attributes | Accepted | Primitive contract |
| Lists use `ul`/`ol` with `li` | Accepted | Component contract |
| Do not skip heading levels | Accepted | Copy/structure review |
| Tables use `th` for headers | Accepted | Component contract |
| Errors linked with `aria-describedby` | Accepted | Form contract |
| Required fields announced | Accepted | Form contract |
| Invalid fields set `aria-invalid` | Accepted | Form contract |
| Helper text associated with inputs | Accepted | Form contract |
| Disabled submit actions explain why | Accepted | Form contract |
| Critical form errors use `aria-live` | Accepted | Announcement contract |
| Loading states use `aria-busy` or status text | Accepted | Rust `Loading` state |
| Toasts must not be the only way to convey critical information | Accepted | Persistent status region |
| Expandable controls use `aria-expanded`/`aria-controls` | Accepted | Primitive contract |
| Sufficient contrast for text/icons | Accepted | Token contrast check in Stage 4 |
| Hover-only interactions have keyboard equivalents | Accepted | Keyboard contract |
| Disabled states not color-only | Accepted | Text/icon state |
| Do not remove focus outlines without a visible replacement | Accepted | Focus-ring token |
| Images have correct alt text | Accepted | Asset contract |
| Videos with speech have captions when relevant | Accepted; no video planned | Revisit if media is added |
| Respect `prefers-reduced-motion` | Accepted | CSS + Rust setting |
| Avoid autoplaying media with sound | Accepted | No media planned |
| Prefer minimal changes; do not refactor unrelated UI | Accepted | Improve-ui workflow |
| Do not add ARIA when native semantics already solve it | Accepted | Native-first |
| Do not migrate UI libraries unless requested | Accepted | No UI library migration; Rust rewrite is the request |

## DESIGN.md and improve-ui gates

| Rule/gate | Result |
|---|---|
| Repository mode with source available | Used; no URL reconstruction |
| Evidence recorded as role → value → source → scope → recurrence → confidence | Stage 1 records omissions instead of inventing values |
| YAML frontmatter shape is a hard gate | Satisfied: minimal frontmatter + `omitted` list |
| Token groups are mappings, never scalars/sequences | No token groups emitted in Stage 1 |
| Export target identified | `css-tailwind` |
| Prose rules supported by explicit guidance | Yes: `docs/ui-skills/*` |
| Lint before reporting | `0 errors, 0 warnings, 6 info` |
| Export compatibility checked | Exit 0; no populated categories, no retained export file |
| Improve-ui is read-only on product source | No product source changed by the audit |
| Findings require contract + runtime + correction proofs | No findings: no rendered surface |
| End-of-UI-stage audit | `docs/ui-skills/improve-ui-audit-stage1.txt` records "No supported findings" |

## Animation decision gates

- `animate-emilkowalski`: decide whether motion should exist before writing it;
  zero code is a valid answer. Stage 1 adds no animation.
- `animation-performance`: frame time is the question, not taste. Gate G1 records
  measured frame pacing before Live Lens motion expands.
- `animation-systems`: one strong moment, choreographed reading order, ease-out
  entrances, reduced-motion support. Stage 1 only records the direction; tokens
  land with the first audited UI surface.

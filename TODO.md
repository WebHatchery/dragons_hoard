# Dragon's Hoard TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 - Finish wager-first gameplay composition.** The free-spin banner now presents the
  pending plan choice without prematurely repeating a default. Review the remaining wager, reel,
  bankroll, and ledger hierarchy and exercise the choice and Spin controls with agent input.

- [ ] **P1 — Verify responsive mode boundaries and fix reproduced geometry defects.**
  `src/ui/frame.rs::logical_size` already contains a portrait breakpoint correction. Probe both
  sides of that breakpoint, short landscape, and tall portrait with agent input; reflow reels, wager
  controls, and hints where they overlap instead of reimplementing the completed fix.

- [ ] **P1 — Make reference and purchase overlays readable.** In `src/ui/rules.rs` and related
  feature-buy/machine comparison views, replace shrink-to-fit text with bounded pages/scrolling.
  Keep prices, rules, limits, Back, and confirmation reachable with matching hit bounds.

- [ ] **P1 — Check dense feature choices and feedback ordering.** Exercise seam choices, Vault Pick,
  Gamble, Wrath, Auto stop, free-spin completion, and session-limit stops. Fix reproduced hidden
  choices, background inputs, duplicate awards, or summaries arriving before their animations
  finish.

- [ ] **P2 — Organize the More menu by player purpose.** Update `src/ui/menu.rs` so settings,
  help/rules, machine selection, records, and session controls have clear routes rather than a flat
  action catalogue. Verify the grouped routes and their shortened labels with pointer and touch input.

- [ ] **P2 — Make guidance contextual and temporary.** Anchor hints to the current responsive frame
  and keep essential feature instructions reopenable; remove permanent repeated statistics/tutorial
  prose from the reel area.

- [ ] **P2 — Refresh local browser evidence and the viewport contract.** Use agent-driven pointer
  and emulated-touch input to verify canvas scaling, resize, long labels, modal cancellation, and
  dense feature states. Replace equivalent captures and document measured supported sizes in README
  without a publishing dependency.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The recorded client output is 1904x1022. Check window borders and work-area clamping.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `shared_settings` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.

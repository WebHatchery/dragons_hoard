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

- [x] **P2 - Verify the default request and Windows work-area limit.**
  `src/main.rs::window_conf` requests a 1920x1080 client by default. On the
  1920x1080 Windows desktop, its decorated window is clamped to a 1904x1022
  client; do not force it past the taskbar/work area or change desktop settings.
  A 1280x720 capture request similarly yields a 1264x681 client, and the shared
  Settings page remains within that compact viewport. The menu draws and
  hit-tests this page in the same screen-space coordinates, without the game's
  virtual-resolution camera. No resolution picker is needed for this limit.
- [x] **P2 - Preserve the shared and Cabinet settings routes.** The toolkit
  Settings page remains the in-game Escape > Settings destination, exposes the
  Fullscreen toggle, and keeps the project's Cabinet tab. The game has no
  separate title menu; its main view starts directly at the slot machine.
  `ui_shared_settings.png` was refreshed from the default-size hidden capture.
  The capture harness is read-only; hashes of all 14 existing save JSON files
  matched before and after the default capture. The page was also visually
  checked at the compact size. The fresh-profile fallback is source-checked
  (`Preferences::default` uses `GameSettings::default`, fullscreen off), but a
  separate Windows account was not launched; captures read the existing profile
  read-only. Mouse clicks and fullscreen changes were not manually exercised;
  saved settings were not altered.

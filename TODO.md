# Feast Frenzy TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Surface asset and sound-load diagnostics.** `src/assets.rs` and `src/audio.rs` discard
  load errors. Preserve pack/texture/cue paths in diagnostics, retain deliberate loose-file or
  silent fallbacks, and show a recoverable message when an essential asset is unavailable.

- [ ] **P1 — Validate loaded service state beyond its version.** `src/persistence.rs::load_game`
  validates the version and migrates but does not perform content-reference validation there. Check
  restored recipes, stations, guests, timers, and progression against loaded data before
  installation; reject invalid state without overwriting the active session.

- [ ] **P1 — Complete the agent-driven service interaction sequence.** Run Cook -> Carry -> inspect
  -> Serve -> Clear -> VIP -> closing ledger in a local browser build. Include pause, Help,
  Settings, management, prestige cancel/confirm, and save/reload; repair reproduced duplicate
  actions or input passing through overlays.

- [ ] **P2 — Verify minimum-canvas picking and dense catalogues.** Exercise 844x390 landscape,
  portrait recovery, enlarged text, and high-DPI/resize changes using browser automation. Keep all
  recipe, upgrade, clientele, and prestige pages reachable and replace only the affected captures.

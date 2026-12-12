# Feast Frenzy TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Verify packed-sound recovery.** Exercise a corrupt packed cue with a valid loose
  file and confirm the fallback plays; check browser audio and diagnostic output as well.

- [ ] **P1 — Diagnose visual asset-load failures.** Preserve pack and texture paths and errors
  while retaining deliberate loose-file and visual fallbacks.

- [ ] **P1 — Recover visibly from missing essential assets.** Show a recoverable message when
  essential assets cannot load, with an action to retry after the underlying problem is fixed.

- [ ] **P1 - Finish validating loaded service state.** Kitchen and guest references, course colors,
  guest timers and saved recipe IDs are checked before installation. Validate guest numeric fields
  and table bounds, remaining timers and progression against loaded data; verify rejected loads
  preserve the active session and save.

- [ ] **P1 — Complete the agent-driven service interaction sequence.** Run Cook -> Carry -> inspect
  -> Serve -> Clear -> VIP -> closing ledger in a local browser build. Include pause, Help,
  Settings, management, prestige cancel/confirm, and save/reload; repair reproduced duplicate
  actions or input passing through overlays.

- [ ] **P2 — Verify minimum-canvas picking and dense catalogues.** Exercise 844x390 landscape,
  portrait recovery, enlarged text, and high-DPI/resize changes using browser automation. Keep all
  recipe, upgrade, clientele, and prestige pages reachable and replace only the affected captures.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The recorded client output is 1920x1061. Check window borders and work-area clamping.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `settings` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.

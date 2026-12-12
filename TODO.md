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
  window with a fresh profile and no size overrides. A previous capture measured
  1920x1061; the latest no-override capture measured 1904x1022 (2026-12-12).
  Check window borders and work-area clamping. Correct any mismatch while
  preserving saved choices and smaller viewports.
  Repeat the hidden capture for `settings` at 1920x1080, confirm the PNG
  dimensions, and check Settings, gameplay layout and pointer alignment.

  - Verified 2026-12-12: `src/main.rs` requests 1920x1080 already. Hidden default
    captures measured 1904x1022; fullscreen captures measured 1920x1080 and fit.
    Do not force an oversized window or alter the desktop display.
  - A 1280x720 capture fit visually, but the Settings PNG was 1264x681 while
    gameplay was 1280x720; smaller-size pointer alignment remains unverified.
  - Title and paused gameplay route to the same toolkit Settings page. Audio and
    fullscreen controls are enabled. Captures preserve fullscreen Off; no
    preference, save, toggle, or persistence interaction was changed or tested.

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Dining rush** (`src/ui/layout.rs`, `src/ui/dining.rs`, `src/ui/actors.rs`, `src/ui/guest_status.rs`, `src/ui/floaters.rs`).
  The resource bar and guest tags compete with tables. Drop badge surrounds and
  defer regular profiles and renown. Keep order, patience and payment at the
  guest, clearing old floaters. Check simultaneous ready and departing guests.

- [ ] **Kitchen, lounge and teaching** (`src/ui/kitchen.rs`, `src/ui/lounge.rs`, `src/ui/tutorial_panel.rs`).
  The wide lesson covers service space. Replace it with a dismissible step by the
  active station. Remove locked lounge plates and defer full instructions to Help.
  Keep station load, ready dishes and timers legible. Check first service, unlock
  and minimum rush.

### P2

- [ ] **House management** (`src/ui/management.rs`, `src/ui/specialization.rs`).
  Replace repeated bordered client and upgrade rows with names and prices. Show
  effects for one selection beside cash and purchase. Preserve Back to Service.
  Test empty larder and unavailable specialization.

- [ ] **Day close and prestige** (`src/ui/day_summary.rs`, `src/ui/prestige_modal.rs`).
  Strip ledger dividers and defer routine transactions. Pair net earnings or reset
  effects with advance and cancel where applicable. Check loss, eligibility and
  dense summary.

### P3

- [ ] **Menu** (`src/ui/menu.rs`).
  Keep the painted café and title dominant. Remove surplus backing around
  secondary controls and defer instructions until Help. Verify first launch and
  resume.

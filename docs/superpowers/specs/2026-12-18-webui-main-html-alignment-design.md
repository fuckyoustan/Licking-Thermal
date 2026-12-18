# WebUI Main HTML Alignment Design

## Intent

Align the Compose WebUI on `lickt-test` with the original `src/webroot/index.html` and `assets/style.css` from branch `main`, including both page arrangement and visual styling. Keep the existing thermal controls, bridge behavior, and localized content working.

## Goals

- Match the original three-tab structure, order, spacing, card grouping, and navigation treatment.
- Use the original dark Miuix palette, compact preference rows, rounded charcoal cards, blue accent, 620px content width, banner chips, and floating icon-only navigation as the visual reference.
- Home: banner with thermal status and PID chips, one grouped device-information card, separate Log and Support cards.
- Apps: sticky rounded search field followed by one continuous app-list card.
- Settings: Global Config, Appearance (including banner controls), General, then a Developer profile card with GitHub and Telegram actions.
- App settings: full-screen page with back header, centered app hero, Application section, and Preferences section.
- Preserve thermal/global/per-app behavior, KernelSU/APatch bridge calls, Monet, optional blur and blur modes, fullscreen, banner upload/reset, and `en`, `id`, `ja`, `jv` translations.

## Non-goals and constraints

- Do not change bridge contracts, persisted configuration formats, or thermal semantics.
- Keep the implementation in the existing Kotlin/Compose WebUI; do not restore the HTML/JavaScript UI as the runtime implementation.
- Preserve current safe loading and unavailable-host states.
- Blur remains optional and off by default; preserve the existing theme/Monet behavior.

## Approaches

1. **Restyle and rearrange existing Miuix components (chosen).** Reuse the existing preference controls, cards, theme, and state operations while matching the main-branch HTML structure and visual tokens. This keeps behavior consistent and minimizes bespoke control code.
2. **Rebuild the screens from low-level Compose primitives.** This could reproduce individual CSS details more literally, but duplicates existing control behavior and increases maintenance risk without changing the intended appearance.

The first approach is selected because the project already uses Miuix components and the goal is parity in layout and appearance while preserving the active Compose implementation and thermal behavior.

## Builder calls

- Use the original `main` HTML and CSS as the visual source of truth; retain responsive centered content and bottom safe-area spacing.
- Move existing banner settings into the Appearance section and move developer links into a profile card on Settings, matching the original hierarchy.
- Replace the app-settings dialog presentation with a full-screen detail page while reusing the same app state and persistence operations.
- Keep the existing Compose navigation/state model and make the navigation bar float over screen content like the original.

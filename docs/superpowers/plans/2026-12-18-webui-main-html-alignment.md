# Main HTML WebUI Alignment Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans or superpowers:subagent-driven-development to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Match the layout and appearance of the original main-branch HTML WebUI while retaining the Compose implementation and existing thermal behavior.

**Architecture:** Restyle existing Miuix components and rearrange the current screen composables. Shared metrics govern card spacing and content width; existing `AppState` and bridge operations remain authoritative. Replace the app-settings dialog presentation with a full-screen detail page, preserving its persistence callbacks.

**Tech Stack:** Kotlin/Compose Multiplatform WasmJS, Miuix 0.9.5-rc06, Gradle with Java 21, Node built-in test runner for source-structure regression checks.

**Spec:** `docs/superpowers/specs/2026-12-18-webui-main-html-alignment-design.md`

## Global Constraints

- Do not change bridge contracts, persisted configuration formats, or thermal semantics.
- Keep the implementation in the existing Kotlin/Compose WebUI; do not restore the HTML/JavaScript UI as the runtime implementation.
- Preserve current safe loading and unavailable-host states.
- Blur remains optional and off by default; preserve the existing theme/Monet behavior.
- Preserve banner upload/reset, fullscreen, and `en`, `id`, `ja`, `jv` translations.
- Reference `main:src/webroot/index.html` and `main:src/webroot/assets/style.css`; no dependency or workflow changes planned.

## Review Focus

- Unavailable host or loading/error: never show a real-looking disabled status from initial defaults; device actions remain unavailable (Tasks 2 and 5).
- Small viewport, large font, long app/package names: details scroll, actions remain reachable, navigation does not obscure final content (Tasks 1, 3 and 5).
- Custom config off, aggressive off, kill versus spoof: preserve enabled/visible conditions and success-only persistence (Task 3).
- HAL off, manual mode, unsupported fast charge, failed global/banner/fullscreen write: preserve conditional rows and existing failure feedback (Tasks 4 and 5).
- Blur off/on, missing artwork, system light/dark and Monet: readable surfaces and fallbacks, no full-screen wallpaper replacing the original plain-page composition (Tasks 1, 2, 4 and 5).

## File Map

All Kotlin paths below are relative to `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/`.

- `App.kt`: centered shell, collapsing header, floating icon-only navigation, full-screen detail routing.
- `UiComponents.kt`: shared 16dp cards, stacked device rows, section and action styling.
- `Theme.kt`: align dark palette with HTML tokens; retain system light mode and Monet.
- `HomeScreen.kt`: banner status/PID chips, device card, Log, Support.
- `AppsScreen.kt`: rounded search and continuous lazy app-list card, reusable app artwork.
- `AppSettingsDialog.kt`: full-screen app settings presentation and existing save helpers; rename file to `AppSettingsScreen.kt` if entry point is renamed.
- `SettingsScreen.kt`: Appearance/banner grouping and developer profile/actions.
- `Lang.kt`, `src/webroot/assets/lang/{en,id,ja,jv}.json`: synchronize changed copy (especially blur description).
- `tests/webui-layout.test.mjs`: dependency-free source-structure checks. These checks verify declared structure only, not runtime layout or bridge execution.
- `docs/superpowers/plans/2026-12-18-webui-main-html-alignment.md`: execution and verification checklist.

## Task 1: Shared styling and original shell

**Interfaces:** Keep `App()`, `PrefCard(backdrop: Backdrop?, glassEnabled: Boolean, content: @Composable () -> Unit)`, `DeviceRow(label: String, value: String)` and existing screen parameters compatible. Any added optional card spacing parameter must preserve callers.

- [x] Add Node tests `shellUsesCenteredPhoneWidthAndFloatingIcons` and `sharedCardsMatchHtmlMetrics`; assert 620dp content constraint, icon-only floating navigation, 16dp card radius, 16dp outer margins, and stacked device label/value layout.
- [x] Run `node --test tests/webui-layout.test.mjs`; confirm new assertions fail against the current shell/cards.
- [x] Adjust `UiComponents.kt`, `Theme.kt`, and `App.kt`: dark background #000000, container #242424, primary #277AF7; preserve system light/Monet. Center content at max 620dp. Use a 52dp collapsed header and 32sp large title where Miuix APIs allow. Match floating pill navigation (48dp icon targets, 12dp gaps, 36dp bottom offset plus safe inset); retain accessible destination labels without visible text.
- [x] Remove the wallpaper/ambient page backdrop and glass cards so the composition matches HTML. Retain optional Gaussian/progressive blur on header/search/navigation with readable fallback. Keep backdrop producers separate from their consumers; check installed APIs before changing them.
- [x] Run the Node checks and `:composeApp:compileKotlinWasmJs`; inspect narrow/wide shell and last-item bottom spacing in a browser when available.

## Task 2: Home composition

**Interfaces:** Keep `HomeScreen(state: AppState, scrollBehavior: ScrollBehavior, backdrop: Backdrop?)`; consume only existing home state and save/support operations.

- [x] Add `homeMatchesOriginalHierarchy` and `homeBannerDoesNotPresentDefaultsWhileLoading` checks: banner contains status/PID chips, no separate StatusCard/developer section, device info remains grouped, Log precedes Support, loading/error/host guards retained. Run and confirm failures.
- [x] Rebuild `HomeBanner`: 150dp height, 16dp outer margin, 16dp corners, artwork without whole-image blur, chips at top left/right. Use localized loading/unavailable/error text instead of initial status/PID until home data is available.
- [x] Use stacked title/summary device rows; remove Home section headings and developer links. Use separate Log and Support arrow-action cards with 12dp gaps and no decorative leading icons. Preserve save-log host guard and callbacks.
- [x] Run Node checks and compile; inspect missing banner, host unavailable, loading/error and successful data branches. Record if device-only states cannot be exercised.

## Task 3: Apps list and full-screen app settings

**Interfaces:** Preserve `AppsScreen(state, scrollBehavior, backdrop)`; introduce `AppSettingsScreen(state: AppState, entry: AppEntry, backdrop: Backdrop)` replacing the dialog entry point. Keep `saveEntry` and immutable config-copy semantics unchanged. Reuse app artwork loading for list and hero.

- [x] Add `appsUseContinuousListSurface` and `appSettingsUseFullScreenSections`; assert a shared lazy-list card surface instead of one PrefCard per app, a back action, hero label/package/icon, Application toggle section, Preferences card beginning with Custom Config, and no OverlayDialog for app settings. Run and confirm failures.
- [x] Make search a rounded standalone 45dp-minimum control; preserve case-insensitive name/package filtering and add a clear action. Keep lazy list keys, icon fallback, enabled indicator, loading/retry/empty/host states; round only outer list corners without composing the full installed-app list eagerly.
- [x] Render a full-screen app detail page above the tab shell with back action clearing `editingPkg`; hide tab navigation while open. Use a centered 68dp app icon, 24sp name and 14sp package, then grouped Application and Preferences cards. Ensure detail content scrolls independently and the root Scaffold still hosts overlays.
- [x] Preserve custom-config-disabled controls, conditional AggHal, policy visible only for spoof (`zone != "1"`), host guards, and success-only `state.apps` updates. Run Node checks/compile; inspect long labels, missing icons, custom off/on, aggressive off/on, zones and back navigation.

## Task 4: Settings grouping, profile and copy

**Interfaces:** Keep `SettingsScreen(state, scrollBehavior, backdrop)`, all existing state setters and banner operations. Use existing developer URLs and `assets/shit.jpg` with fallback.

- [x] Add `settingsMatchOriginalOrder` and `localesRemainSynchronized`; assert Global Config → Appearance → General → Developer, banner controls before Monet within Appearance, no separate Banner section, localized developer copy and matching locale keys. Run and confirm failures.
- [x] Merge banner choose/reset into Appearance ahead of Monet/blur; remove the extra banner preview/group. Keep conditional thermal rows and all existing handlers. Match compact title/info-icon/value layout without decorative leading icons where HTML has none.
- [x] Add developer profile card with avatar, @fuckyoustan, localized role, and side-by-side GitHub/Telegram actions using the existing URLs. Do not move these actions back to Home.
- [x] Align blur descriptions with header/navigation behavior in Kotlin and all four JSON catalogs; reuse existing translations for all other copy where possible.
- [x] Run Node checks and compile; inspect all locales, banner errors, unsupported fast charge, fullscreen rejection and failed writes where a host is available. Audit callbacks for unchanged behavior regardless of runtime access.

## Task 5: Integrated verification and review

**Interfaces:** Consume all screen changes; no changes to bridge, build workflow or dependency versions.

- [x] Run `node --test tests/webui-layout.test.mjs` and validate all four locale JSON files; expect PASS and key parity.
- [x] Run `.\gradlew.bat :composeApp:wasmJsBrowserDistribution --no-daemon` from `src/webui` with Java 21; expect `BUILD SUCCESSFUL`. Run `git diff --check`; expect no whitespace errors.
- [x] Compare rendered Home, Apps, Settings and app details to main HTML/CSS at phone width and width above 620px if browser tooling is available. Check final content reachability, floating navigation, title collapse, opaque cards, missing artwork, blur off/Gaussian/progressive and light/dark/Monet. Record untested runtime states explicitly rather than treating source checks as visual proof. (Browser tooling unavailable; no rendered comparison was performed.)
- [x] Review diff for unchanged bridge contracts, thermal conditions and persistence formats; request independent review per the selected execution workflow. Address findings and rerun affected checks.
- [x] Update checklist and report changed behavior, actual verification results and remaining device-only checks. Do not push unless authorized for this new revision.

## Self-review

All approved screen/layout requirements map to Tasks 1–4; cross-screen, build and behavior audits map to Task 5. Existing entry points remain compatible except the explicitly renamed app detail screen. Source tests cover structural regressions only; browser/device checks are required for visual and host behavior claims. No new dependencies or thermal state model are required.

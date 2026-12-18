# Licking Thermal Vue WebUI Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the current imperative WebUI with a Vue SPA styled after Encore while preserving Thermal behavior and packaging the Vite bundle into the module ZIP through CI.

**Architecture:** Keep Vue source in `src/webui`; split host bridge access, Thermal persistence, app-package data, preferences, routing, and view components into focused modules. Use Vue Router hash history and Pinia for shared state. GitHub Actions builds the app to `src/webui/dist`, then stages that output as the module's `webroot`.

**Tech Stack:** Node.js 22.12.0, npm, Vue 3, Vite, Vue Router 4, Pinia, Vue I18n, Tailwind CSS v4, Vitest, `@vitejs/plugin-vue`, `@tailwindcss/vite`.

**Spec:** `docs/superpowers/specs/2026-12-18-thermal-vue-redesign-design.md`

## Global Constraints

- Preserve the existing KSU/APatch bridge behavior, shell command semantics, file paths, configuration formats, conditions, defaults, and localStorage keys.
- Keep all current Home, Apps, global Settings, and per-app configuration capabilities.
- Keep the four existing locales (`en`, `id`, `ja`, `jv`) and the current banner artwork and custom banner flow.
- Build the Vue app in GitHub Actions and package its generated static files into the module ZIP at `webroot/`; do not commit generated bundles.
- Load KernelSU host styles `/internal/colors.css` and `/internal/insets.css`; retain support for `window-inset-*` values.
- Use static-safe hash routing so opening/reloading a detail URL does not require server-side history fallback from the WebUI host.
- No changes to paths or formats for `thermal.conf`, `AppConfigs.txt`, `PornCategories.txt`, `CurrentState`, or `zpolicy`.
- No push is authorized; work remains on local branch `lickt-test-v2`.

## Review Focus

- Missing or delayed `window.ksu` bridge: bridge-backed actions show an error and do not claim that a write succeeded. (Bridge service task.)
- Package name absent from the installed-app query or package metadata/icon bridge: app list stays usable with package-name and icon fallbacks. (App repository task.)
- Existing config rows with missing/extra fields or unknown values: parser preserves current defaults and does not corrupt unrelated app rows on save. (Thermal repository task.)
- Repeated navigation to app details while search is active: route displays the selected package and returning to Apps retains its search and scroll state. (Router/store task.)
- CI stage already contains the root `banner.jpg` override and the Vue build emits relative assets: generated app remains self-contained and root banner override remains highest priority. (Packaging task.)

---

## File structure

### New frontend source: `src/webui/`

- `package.json`, `package-lock.json`: pinned frontend dependency graph and build/test scripts.
- `index.html`, `vite.config.js`, `postcss`/Tailwind entry configuration as required: Vite entry and static output setup (`base: './'`, output `dist`).
- `public/assets/lang/{en,id,ja,jv}.json`, `public/assets/banner.jpg`, `public/assets/shit.jpg`: runtime files served from stable relative URLs; copy the current catalogs and artwork without changing their content.
- `src/main.js`: create Vue app, install Pinia/router/i18n, and mount.
- `src/router/index.js`: hash routes `/#/`, `/#/apps`, `/#/apps/:packageName`, `/#/settings`; unknown paths return Home.
- `src/i18n/index.js`: load the four catalogs, persist `licking_lang`, and provide English fallback.
- `src/services/ksuBridge.js`: Promise-based wrappers around the existing `window.ksu` APIs.
- `src/services/thermalRepository.js`: device/status reads, `thermal.conf` access, thermal policy, panic action, and log save; retain current paths and shell command semantics.
- `src/services/appRepository.js`: installed package enumeration, UID and metadata/icon resolution, app config parsing/serialization, and save operations.
- `src/stores/thermal.js`: shared global Thermal state and actions.
- `src/stores/apps.js`: app list, search, active package membership, per-app state, and save actions.
- `src/stores/preferences.js`: language, Monet, blur, fullscreen, and banner preferences.
- `src/components/AppShell.vue`, `AppNavigation.vue`, `PageHeader.vue`, `PreferenceRow.vue`, `SwitchControl.vue`, `SelectControl.vue`, `InfoDialog.vue`: shell and reusable UI elements.
- `src/views/HomeView.vue`, `AppsView.vue`, `AppSettingsView.vue`, `SettingsView.vue`: route-level screens.
- `src/assets/main.css`: host color/inset integration, Encore-like tokens/fallback, responsive layout, transitions, and focused component styles.
- `src/services/*.test.js`, `src/stores/*.test.js`, `src/router/*.test.js`: Vitest behavior coverage for bridge contracts, Thermal/app persistence formats, preference persistence, and static-safe routes.

### Existing files

- `.github/workflows/build.yml`: add Node setup, npm locked install, production build, and copy of `src/webui/dist` into `$STAGE/webroot`; preserve Rust builds, module files, root banner override, archive naming, and Telegram condition.
- `src/webroot/`: remove the old active HTML/CSS/JS entrypoint after the generated Vue app becomes the sole packaged UI. Retain legacy files in the source tree only if a repository reference still needs them; they must not be copied into the active package.

## Tasks

### Task 1: Create the Vite/Vue project and local build

**Files:**
- Create: `src/webui/package.json`, `src/webui/package-lock.json`
- Create: `src/webui/index.html`, `src/webui/vite.config.js`
- Create: `src/webui/src/main.js`, `src/webui/src/assets/main.css`
- Create: `src/webui/public/assets/lang/{en,id,ja,jv}.json`
- Create: `src/webui/public/assets/banner.jpg`, `src/webui/public/assets/shit.jpg`

**Interfaces:**
- Produces `src/webui/dist/index.html` with relative local JS/CSS/assets and stable public paths for translations and artwork.

- [x] Create the npm project with the Tech Stack dependencies, scripts `dev`, `build`, and `test`, configure Vitest, and generate the lockfile using npm.
- [x] Configure Vite Vue and Tailwind v4 plugins, `base: './'`, and `build.outDir: 'dist'`; do not enable an HTTPS-only dev server requirement.
- [x] Copy the existing four locale catalogs and artwork byte-for-byte into Vite public assets.
- [x] Add a minimal Vue mount and host CSS links for `/internal/colors.css` and `/internal/insets.css`; define a dark plum fallback theme and use existing host dynamic color tokens when available.
- [x] Build from `src/webui` with `npm run build`; confirm output exists and all generated entry asset URLs are relative.
- [x] Run `npm test -- --run --passWithNoTests` to verify the configured test runner starts; bridge behavior tests belong to Task 2, where the bridge implementation is introduced.

### Task 2: Implement the KSU/APatch bridge service

**Files:**
- Create: `src/webui/src/services/ksuBridge.js`

**Interfaces:**
- Exports `exec(command: string, options?: object): Promise<{ errno: number, stdout: string, stderr: string }>`.
- Exports wrappers matching current uses: `spawn(command, args, options)`, `fullScreen(enabled)`, `enableEdgeToEdge(enabled)`, `toast(message)`, `moduleInfo()`, `listPackages(type)`, `getPackagesInfo(packages)`, and optional bridge probing/version helpers.
- Exports a typed/structured `BridgeUnavailableError` or equivalent for missing required operations.

- [x] Port callback naming, callback cleanup, argument serialization, and rejection behavior from `src/webroot/assets/script.js` without changing the host API contract.
- [x] Add `src/webui/src/services/bridge.test.js` first; assert callback resolution/cleanup and rejection when `ksu.exec` is absent, and watch it fail before implementing the service.
- [x] Keep optional bridge APIs optional and preserve existing fallback order for package metadata and icons.
- [x] Ensure missing required APIs reject clearly and never return a success-shaped result.
- [x] Review the wrapper exports against all existing `window.ksu` call sites in `src/webroot/assets/script.js`.
- [x] Run `npm test -- --run src/services/bridge.test.js`; all bridge contract assertions pass.

### Task 3: Implement Thermal and device persistence

**Files:**
- Create: `src/webui/src/services/thermalRepository.js`
- Create: `src/webui/src/stores/thermal.js`

**Interfaces:**
- Repository exports `readDeviceInfo()`, `readStatus()`, `readGlobalConfig()`, `writeConfigValue(key, value)`, `checkFastChargeSupport()`, `readThermalPolicies()`, `writeGlobalZonePolicy(zone, policy)`, `setPanicDisabled(disabled)`, and `saveLog()`.
- Store exposes loading/error/status/PID/device information, global control values, policy options, fast-charge capability, and actions backed by the repository.

- [x] Port exact paths `/data/adb/modules/LickingT/thermal.conf`, `/data/adb/modules/LickingT/CurrentState`, `/data/adb/modules/LickingT/service.sh`, `/sys/class/thermal/*`, `/data/adb/modules/LickingT/zpolicy`, and `/sdcard/Download/LickT.log` from the current script.
- [x] Preserve `MODE` conversion (`automatic` ↔ `auto`, or `static`), and exact keys `HAL`, `AggHal`, `DISABLE_PANIC`, `ZONE`, and `Charge`.
- [x] Preserve current panic shell operation and persist `DISABLE_PANIC` only after the bridge action succeeds.
- [x] Preserve global zone/policy writes to thermal zones and `zpolicy`; preserve fast-charge capability caching in `licking_fastcharge_support`.
- [x] Implement the five-second status refresh lifecycle in the store with explicit start/stop actions; Task 5 wires start/stop to shell mount/unmount.
- [x] Add explicit loading/error values so failed privileged reads show unavailable/unknown state instead of fabricated values.
- [x] Review every repository path and serialized config key against the current script before moving on.
- [x] Add and run `src/webui/src/services/thermalRepository.test.js`; cover config key/value parsing, `automatic` to `auto` mapping, policy serialization, and failure propagation before the service is considered complete. Store lifecycle coverage is in `src/webui/src/stores/thermal.test.js`.

### Task 4: Implement installed-app and per-app configuration data

**Files:**
- Create: `src/webui/src/services/appRepository.js`
- Create: `src/webui/src/stores/apps.js`

**Interfaces:**
- Repository exports `loadInstalledApps()`, `loadAppSettings(packageName)`, and `saveAppSettings(state)`.
- Store exposes `apps`, `searchQuery`, `activePackages`, `appConfigs`, `filteredApps`, `loadApps()`, and `saveAppSettings(packageName)`.

- [x] Preserve package queries `pm list packages -3` and `pm list packages -U`, UID extraction, `getPackagesInfo` enrichment, icon bridge and fallback, and enabled-first/name sorting.
- [x] Preserve search over localized app label and package ID; provide package name and fallback icon when metadata is absent.
- [x] Parse `/data/adb/modules/LickingT/PornArchive/PornCategories.txt` as active package membership and `/data/adb/modules/LickingT/AppConfigs.txt` using `package:agg:policy:zone:aggHal`.
- [x] Serialize booleans using existing `1`/`0` encodings, retain current defaults, and only persist customized records while updating active package membership as before.
- [x] Preserve conditional semantics: AggHal requires Aggressive; custom controls are disabled when custom override is off; policy appears only for zone other than `"1"`.
- [x] Review parser and serializer behavior against representative existing rows and current save behavior in `src/webroot/assets/script.js`.
- [x] Add and run `src/webui/src/services/appRepository.test.js`; cover package membership, exact `package:agg:policy:zone:aggHal` serialization, default values for incomplete rows, and stable preservation of unrelated rows.

### Task 5: Add router, shell, navigation, and shared preferences

**Files:**
- Create: `src/webui/src/router/index.js`
- Create: `src/webui/src/i18n/index.js`
- Create: `src/webui/src/stores/preferences.js`
- Create: `src/webui/src/components/AppShell.vue`, `AppNavigation.vue`, `PageHeader.vue`
- Modify: `src/webui/src/main.js`, `src/webui/src/assets/main.css`

**Interfaces:**
- Router uses Vue Router 4 hash history for `/`, `/apps`, `/apps/:packageName`, and `/settings`.
- Preferences store exposes `language`, `monetEnabled`, `blurMode`, `fullscreen`, banner state, and actions to load/persist/apply them.

- [x] Register Pinia, router, and Vue I18n in `main.js`; set English as fallback and load existing `en`, `id`, `ja`, `jv` JSON catalogs.
- [x] Preserve localStorage keys `licking_lang`, `licking_fullscreen`, `licking_monet`, and `licking_blur`; retain blur default off with Gaussian/progressive modes.
- [x] Preserve Monet default and host dynamic color behavior by toggling `html[data-monet]`; preserve fullscreen bridge error behavior and reset toggle if unsupported.
- [x] Build responsive shell: labeled Home/Apps/Settings bottom navigation on phones; left rail from 768px; centered content around 48rem; use host window insets and safe navigation padding.
- [x] Keep top-level route scroll state when switching tabs; show a back action on app detail; unknown routes redirect Home.
- [x] Start Thermal status refresh on shell mount and stop its timer on shell unmount.
- [x] Ensure splash/loading feedback exits after initialization and has a five-second failsafe.
- [x] Review all four catalogs for untranslated new shell labels; add only necessary translation entries, with English fallback.
- [x] Add and run `src/webui/src/router/index.test.js`; assert all four hash routes resolve and unknown paths redirect to Home.

### Task 6: Build Home and global Settings screens

**Files:**
- Create: `src/webui/src/views/HomeView.vue`, `SettingsView.vue`
- Create: `src/webui/src/components/PreferenceRow.vue`, `SwitchControl.vue`, `SelectControl.vue`, `InfoDialog.vue`
- Create: `src/webui/src/services/bannerRepository.js` and `bannerRepository.test.js`
- Modify: `src/webui/src/stores/preferences.js`, `src/webui/src/assets/main.css`

**Interfaces:**
- Home reads device/status state from the Thermal store and preferences/banner state from the preferences store.
- Settings binds global Thermal controls to the Thermal store and local preferences to the preferences store.

- [x] Create Home with service state (`Horny`, `NotHorny`, unknown/loading), PID, module version, model, Android release, chipset, kernel, banner, Save Log, and Support.
- [x] Preserve Support URL `https://t.me/EverythingAboutArchive/221`, developer GitHub URL `https://github.com/fuckyoustan`, and Telegram URL `tg://resolve?domain=EverythingAboutArchive`.
- [x] Preserve banner image validation (maximum 5 MiB and supported image types), chunked bridge-backed writes, `/data/adb/licking_banner.*` backup, localStorage fallback, reset behavior, and default artwork.
- [x] Test banner validation limits and chunked writes to both served WebUI and persistent backup paths.
- [x] Create grouped Settings controls for Aggressive/HAL/AggHal, panic, fast charge, mode, zone/policy, appearance/banner/Monet/blur, language/fullscreen, and developer actions.
- [x] Preserve existing mode/capability-based row visibility, info content, confirmations, error messages, and toast outcomes.
- [x] Match Encore visual treatment with grouped rounded surface rows and responsive spacing; preserve accessible labels and keyboard focus for controls/dialogs.
- [x] Review each current Settings control and action in `src/webroot/index.html` and `script.js` against the resulting screen.
- [x] Run `npm test -- --run`; bridge, Thermal repository, app repository, and route suites remain green.

### Task 7: Build Apps list and routed app detail

**Files:**
- Create: `src/webui/src/views/AppsView.vue`, `AppSettingsView.vue`
- Modify: `src/webui/src/components/PreferenceRow.vue`, `SwitchControl.vue`, `SelectControl.vue`

**Interfaces:**
- Apps view consumes `apps`, `searchQuery`, `filteredApps`, and `loadApps()` from the apps store.
- App detail reads `packageName` from the route and uses apps and Thermal stores for its current settings and global option labels.

- [x] Build searchable, clearable app list with app icon, label, package, enabled state, loading/empty states, and route navigation to `#/apps/:packageName`.
- [x] Preserve package label/icon fallback, enabled-first/name order, search matching, and app-list scroll/search state when opening and returning from detail.
- [x] Build detail page with back navigation, app icon/name/package, enabled toggle, custom override, aggressive, conditional AggHal, zone and conditional spoof policy controls.
- [x] Persist each changed value immediately using the existing file formats and show current success/error feedback; revert visual switch state if a bridge save fails.
- [x] Review detail visibility and serialization against all branches of `openGameSettings` and the app setting event handlers in the existing script.
- [x] Run `npm test -- --run`; verify the app repository and route suites still pass.

### Task 8: Package the Vue bundle through CI and remove the old active UI

**Files:**
- Modify: `.github/workflows/build.yml`
- Delete or retire from package input: `src/webroot/index.html`, `src/webroot/assets/style.css`, `src/webroot/assets/script.js`
- Preserve/copy as appropriate: `src/webroot/assets/lang/*.json`, `banner.jpg`, `shit.jpg`

**Interfaces:**
- CI runs `npm ci` and `npm run build` in `src/webui`; Vite writes to `src/webui/dist`; packaging copies `src/webui/dist/.` to `$STAGE/webroot/`.

- [x] Add `actions/setup-node@v4` with Node `22.12.0` and npm cache keyed to `src/webui/package-lock.json`.
- [x] Run `npm ci --prefix src/webui` and `npm run build --prefix src/webui` before module staging.
- [x] Stage generated `src/webui/dist/.` as the only active WebUI in `$STAGE/webroot/`; do not also copy the legacy entrypoint or load `assets/script.js`.
- [x] Preserve `$STAGE/webroot/assets/banner.jpg` override from repository-root `banner.jpg`, all module files and Rust binaries, ZIP name `LickingT.zip`, checksums, and the existing conditional Telegram upload.
- [x] Keep old checked-in UI files only if another repository consumer needs them; otherwise remove them after verifying no remaining build/package reference. Never leave a stale entrypoint in the packaged output.
- [x] Run `npm ci` and `npm run build` locally from `src/webui`; inspect `dist/index.html` and output tree for relative assets, locale JSON, and artwork.
- [x] Run `npm test -- --run` from `src/webui`; all automated suites pass.
- [x] Review the workflow diff to confirm the frontend step runs before assembly and no existing Rust/package/upload step was dropped.

### Task 9: Final integration review

**Files:**
- Review: all files created or modified by Tasks 1–8.

- [x] Compare every acceptance criterion in the approved design with the implementation, including paths, formats, keys, bridge APIs, visibility conditions, locales, host CSS, and banner rules.
- [x] Confirm only one `index.html` is present in the generated package webroot and all linked app assets resolve within the bundle or to documented host-owned paths.
- [x] Confirm the repository remains on `lickt-test-v2` and no push or unrelated Rust/daemon changes were introduced.

## Plan self-review

- **Spec coverage:** Project scaffold and bundle paths are Task 1; bridge and missing-host errors Task 2; Thermal keys, files, policy, panic, log, status and capability Task 3; app package queries, metadata, sorting, search, parsing, serialization and visibility Task 4; routes, locales, preferences, colors, insets, responsive shell, scroll and splash Task 5; Home, banner, links, settings, confirmations and appearance Task 6; app list/detail behavior Task 7; build staging and package behavior Task 8; full acceptance and branch review Task 9.
- **Step scan:** Each checkbox is a single file or behavior change with a direct review, build, or test outcome; tests exercise behavior through service and router contracts.
- **Interface consistency:** Service and store exports are defined in their owning tasks and consumed by later views; route paths and persistent keys match the design.
- **Review Focus:** Each of the five failure modes is pinned to an explicit owning task and checklist item.
- **Proportion:** The plan resolves file boundaries and sequencing without transcribing view or service implementations.

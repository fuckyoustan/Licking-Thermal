# Licking Thermal Miuix WebUI Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rombak WebUI WasmJS mengikuti API dan pola Miuix terbaru sambil mempertahankan fitur thermal, banner, Monet, blur, fullscreen, empat bahasa, dan bridge host.

**Architecture:** Pisahkan shell dan tema, state aplikasi, komponen bersama, layar Home/Apps/Settings, dan dialog ke file terfokus di `wasmJsMain`. `Bridge.kt` dan `Web.kt` tetap menjadi batas operasi perangkat/JavaScript; perubahan state yang menulis ke host hanya diterapkan sesudah operasi berhasil.

**Tech Stack:** Kotlin 2.5.0, Compose Multiplatform 1.13.0, WasmJS, Miuix `0.9.5-rc06`, Java 21 di GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-17-webui-miuix-redesign-design.md`

## Global Constraints

- Target tetap Compose Multiplatform WasmJS; jangan pindahkan UI ke `commonMain`.
- Pakai Miuix multiplatform `miuix-ui`, `miuix-preference`, dan `miuix-icons-symbol` versi `0.9.5-rc06`, kecuali verifikasi kompatibilitas membuktikan perlu dinaikkan.
- Semua overlay Miuix tetap berada di bawah `Scaffold`.
- Host runtime hanya KernelSU/APatch yang menyediakan `window.ksu`; tanpa host tampilkan unavailable dan nonaktifkan aksi perangkat, tanpa data simulasi.
- Layout ditujukan untuk WebView ponsel dengan NavigationBar di bawah.
- Blur opt-in, default OFF; hanya background/banner dan overlay yang diblur, preference cards opaque, fallback opaque.
- Tema mengikuti sistem; Monet toggle tersimpan secara terpisah.
- Operasi tulis mempertahankan state lama jika bridge gagal dan memberi toast error.
- Semua string UI, accessibility, fallback, opsi, dan error tersedia dalam katalog `en`, `id`, `ja`, `jv`.
- Build WasmJS produksi diverifikasi melalui GitHub Actions, task `:composeApp:wasmJsBrowserDistribution`; workflow tetap menyalin dist dan asset bahasa/banner ke zip module.

## Review Focus

- Host `window.ksu` tidak tersedia: layar memberi status unavailable, data tidak dipalsukan, dan aksi perangkat dinonaktifkan. Milik Task 2; verifikasi tampilan root/Home serta gating aksi di tiap layar.
- Operasi tulis gagal: kontrol tetap menunjukkan nilai sebelum perubahan dan toast error terlokalisasi muncul. Milik Task 2 dan Task 6; inspeksi semua callback tulis bridge.
- Preferensi blur belum tersimpan atau berisi nilai asing: efek tetap OFF dengan fallback tampilan opaque. Milik Task 5; periksa nilai storage kosong/invalid.
- Filter aplikasi kosong, pencarian tanpa hasil, icon tidak tersedia, dan dialog memilih indeks yang invalid: layar tetap dapat dipakai dan tidak crash. Milik Task 4; inspeksi setiap fallback.
- Katalog bahasa tidak lengkap atau berisi teks non-ASCII: seluruh key UI tersedia di empat locale dan nama bahasa/simbol derajat terbaca. Milik Task 7; bandingkan key sets dan inspeksi encoding.

---

## File Map

- Modify `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/App.kt`: root app, pemilihan page, `MiuixTheme`, `Scaffold`, top/bottom bars, overlay host placement.
- Create `.../AppState.kt`: state UI, loading/error, host readiness, dan operasi aplikasi; tanpa markup layar.
- Create `.../Theme.kt`: system theme, Monet seed/fallback, `ThemeController`, dan opt-in background/overlay blur helper yang kompatibel WasmJS.
- Create `.../UiComponents.kt`: card wrapper, info action, status/device rows, loading/empty/host unavailable components.
- Create `.../HomeScreen.kt`: banner, thermal status, device information, save-log/support/developer actions.
- Create `.../AppsScreen.kt`: search, app list, async icons, empty/loading state, enabled badge.
- Create `.../AppSettingsDialog.kt`: per-app preferences dan info dialog, semua overlay di bawah root Scaffold.
- Create `.../SettingsScreen.kt`: global thermal preferences, banner, Monet, blur, language, fullscreen.
- Modify `.../Lang.kt`: empat katalog lengkap untuk seluruh string user-facing; hilangkan label/option/a11y hard-coded dari composables.
- Modify `.../Bridge.kt` and `.../Web.kt` only where needed to expose host availability or reliable operation results without changing existing module paths/configuration/JS contracts.
- Modify `src/webui/composeApp/build.gradle.kts` only if documented Miuix dependency compatibility requires it.
- Modify `.github/workflows/build.yml` only if needed to retain CI build and stage WasmJS dist plus language/banner assets.

## Execution Tasks

### Task 1: Verify Miuix APIs and dependency compatibility

**Files:**
- Read: `src/webui/composeApp/build.gradle.kts`
- Read: current Dokka signatures for `Scaffold`, `TopAppBar`, `NavigationBar`, `BasicComponent`, `TextField`/`SearchBar`, preference components, overlays, theme, blur (if available)
- Modify: `src/webui/composeApp/build.gradle.kts` only if required

**Interfaces:**
- Produces confirmed signatures and dependency version for all following UI tasks.

- [ ] Inspect Dokka and the resolved `0.9.5-rc06` API for components used by the target UI, including overlay hosting and blur availability on WasmJS.
- [ ] Record the exact usable signatures and choose the documented search component; use a local dependency metadata inspection or CI compile as needed, without adding a JVM target.
- [ ] Keep current dependencies if compatible; change coordinates/version only when evidence demonstrates the current artifact/API is unavailable.

### Task 2: Extract app state and implement safe host operations

**Files:**
- Create: `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/AppState.kt`
- Modify: `.../Bridge.kt`, `.../Web.kt` if operation results/host detection are missing
- Modify: `.../App.kt` temporarily to consume extracted `AppState`

**Interfaces:**
- Produces `class AppState(val scope: CoroutineScope)` with localized lookup, host readiness, `loadHome()`, `loadGlobals()`, `loadApps()`, `refreshBanner()`, app edit state, and write actions used by screens.
- Bridge calls remain suspend operations; action results must distinguish success/failure where writes currently return `Unit`.

- [ ] Move `AppState`, its data-loading methods, and state-only helpers out of `App.kt` without changing UI behavior.
- [ ] Add/read host readiness from the existing JS bridge; on absent host, prevent device reads/writes and expose unavailable state for rendering.
- [ ] Convert bridge write methods used by UI to report operation success reliably; preserve old module paths, file formats, shell semantics, and `window.ksu` contract.
- [ ] Centralize write callbacks so state updates only after success; on failure preserve the prior state and display localized error feedback.
- [ ] Ensure asynchronous load flags clear in `finally` and failures produce explicit state instead of uncaught coroutine failures.

### Task 3: Build root shell and theme

**Files:**
- Modify: `.../App.kt`
- Create: `.../Theme.kt`

**Interfaces:**
- `AppTheme(state: AppState, content: @Composable () -> Unit)` wraps content in Miuix theme.
- `App()` creates state, loads initial device data, hosts one `Scaffold`, and routes page content.

- [ ] Implement the documented Miuix `MiuixTheme -> Scaffold` shell, top app bar, phone-sized page content, and bottom `NavigationBar` for Home, Apps, Settings.
- [ ] Render all overlay dialogs under the same Scaffold content hierarchy.
- [ ] Map system light/dark and optional Monet seed to the confirmed `ThemeController` API with a safe seed fallback.
- [ ] Add an opaque-safe blur treatment only if the dependency exposes a WasmJS-compatible visual effect; apply it to banner/background and overlays, never preference cards.
- [ ] Render unavailable-host status and prevent navigation screens from showing placeholder device data as real readings.

### Task 4: Implement shared components and Home screen

**Files:**
- Create: `.../UiComponents.kt`
- Create: `.../HomeScreen.kt`

**Interfaces:**
- `PrefCard(content: @Composable () -> Unit)` and shared status/device/loading/empty/host-unavailable components.
- `HomeScreen(state: AppState, scrollBehavior: ScrollBehavior)`.

- [ ] Move reusable preference card, info action, status row, and device rows into `UiComponents.kt` using current Miuix APIs.
- [ ] Build Home banner preview/fallback, thermal status and PID, device details, save-log, support, and developer links using localized labels.
- [ ] Keep asynchronous actions scoped and surface bridge failures through localized toast feedback.
- [ ] Show loading and host-unavailable states without blocking unrelated page content.

### Task 5: Implement Apps screen and app settings overlays

**Files:**
- Create: `.../AppsScreen.kt`
- Create: `.../AppSettingsDialog.kt`

**Interfaces:**
- `AppsScreen(state: AppState, scrollBehavior: ScrollBehavior)`.
- `AppSettingsDialog(state: AppState, entry: AppEntry)` and localized info dialog component.

- [ ] Implement the verified Miuix search API, filtering by app label/package, and scrollable app rows with async icon and initial fallback.
- [ ] Localize enabled badge, search/empty/loading labels and icon accessibility descriptions.
- [ ] Render per-app configuration overlay inside the root Scaffold; preserve enabled/custom/agg/aggHal/zone/policy behavior and file format.
- [ ] Stage app config edits and apply UI state only after `saveAppConfigs` succeeds; on failure retain prior values and show localized error.
- [ ] Safely handle empty policies and invalid selected indices; maintain dialog dismiss behavior.

### Task 6: Implement global Settings and appearance controls

**Files:**
- Create: `.../SettingsScreen.kt`
- Modify: `.../AppState.kt`, `.../Bridge.kt` only as required for result-bearing operations

**Interfaces:**
- `SettingsScreen(state: AppState, scrollBehavior: ScrollBehavior)`.
- State operations commit HAL, AggHal, panic, fast charge, mode, zone, policy, banner, Monet, blur, language and fullscreen only upon successful operation/persistence.

- [ ] Build global thermal, appearance/banner, and general preference groups with documented Miuix preferences and supported action slots.
- [ ] Route every host write through commit-after-success operations; failed HAL/AggHal/panic/charge/mode/zone/policy/banner/fullscreen actions retain the previous value and show localized error.
- [ ] Make blur default OFF for missing/invalid storage, persist selected Gaussian/progressive mode, and use opaque fallback when blur support is unavailable.
- [ ] Keep system-following theme and Monet toggle; preserve banner choose/reset and fullscreen bridge behavior.
- [ ] Keep all overlays under Scaffold; show informative controls disabled when host is unavailable while leaving purely local appearance/language controls usable.

### Task 7: Complete localization and remove legacy UI

**Files:**
- Modify: `.../Lang.kt`
- Modify: `.../App.kt`, `.../AppState.kt`, `.../UiComponents.kt`, `.../HomeScreen.kt`, `.../AppsScreen.kt`, `.../AppSettingsDialog.kt`, `.../SettingsScreen.kt`

**Interfaces:**
- Every user-visible label, accessibility description, fallback, mode/zone option, badge, and error is retrieved through `state.t(key)` or localized language names.

- [ ] Add matching keys and translated values to `en`, `id`, `ja`, `jv` for strings introduced or moved during extraction.
- [ ] Replace hard-coded visible text including `ENABLED`, mode/zone options, banner fallback, and accessibility text with catalog entries; preserve proper Japanese/Javanese UTF-8 and `°C`.
- [ ] Compare catalog key sets mechanically or via a small read-only script and inspect for missing/duplicate keys and mojibake.
- [ ] Remove the old `Settings.kt` and obsolete implementations/imports from `App.kt` only after all new files own their behavior; do not delete bridge or asset code.

### Task 8: CI WasmJS build and module staging verification

**Files:**
- Modify: `.github/workflows/build.yml` only if required to maintain build/staging
- Inspect: `src/webui/composeApp/build.gradle.kts`, production distribution and workflow output

**Interfaces:**
- CI runs Java 21 task `:composeApp:wasmJsBrowserDistribution` and assembles `LickingT.zip` with WasmJS distribution and language/banner assets.

- [ ] Review workflow to confirm it still copies `composeApp/build/dist/wasmJs/productionExecutable` into `webroot`, alongside `assets/lang`, `banner.jpg`, and `shit.jpg`.
- [ ] Commit implementation changes and push them to the current branch to trigger GitHub Actions.
- [ ] Inspect the CI run; when compilation fails, use its compiler diagnostics as evidence, fix the root cause, and push the next correction.
- [ ] Confirm the WasmJS build and module zip assembly steps succeed; report any external packaging/delivery step separately if GitHub credentials/secrets block it.

## Final Acceptance Review

- [ ] CI WasmJS build succeeds and workflow stages the expected dist and assets.
- [ ] Miuix calls match the API signatures confirmed for the active dependency; all overlays are below `Scaffold`.
- [ ] Host-unavailable, write failure, default blur, app search/empty/icon/policy fallbacks, and locale completeness are reviewed against Review Focus.
- [ ] Home, Apps, Settings, app dialog, banner, Monet, blur, fullscreen, four locales, and KernelSU/APatch bridge remain connected.

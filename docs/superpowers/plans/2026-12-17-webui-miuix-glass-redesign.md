# Licking Thermal Miuix Glass WebUI Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rombak WebUI WasmJS Licking Thermal menjadi UI ponsel yang mengikuti gaya halaman glass demo Miuix tanpa mengubah fitur thermal maupun kontrak bridge.

**Architecture:** Pertahankan `AppState`, bridge host, dan alur 3 halaman. Saat blur aktif, gambar underlay wallpaper bertema dari banner lokal (atau fallback warna/ambient Miuix), rekam hanya underlay itu ke backdrop, lalu gambar Scaffold transparan di atasnya dengan glass panels yang membaca backdrop tersebut; saat blur OFF gunakan Scaffold dan cards opaque biasa. GlassCard hanya memberi fill translucent, jadi surface konten yang memerlukan refraksi/blur memakai `Modifier.glassPanel` dengan backdrop eksplisit dan fallback surface opaque yang kontras.

**Tech Stack:** Kotlin 2.5.0, Compose Multiplatform 1.13.0, target WasmJS, Miuix `0.9.5-rc06`, GitHub Actions Java 21.

**Spec:** `docs/superpowers/specs/2026-12-17-webui-miuix-demo-redesign-design.md`

## Global Constraints

- Target tetap Compose Multiplatform WasmJS di `src/webui/`.
- Tampilan hanya memakai alur ponsel vertikal di semua lebar: top app bar, konten scroll, lalu bottom navigation untuk Home, Apps, Settings.
- Inspirasi visual utama berasal dari halaman glass demo Miuix dan API source versi proyek `0.9.5-rc06`.
- Blur tetap opt-in/default OFF; saat aktif glass treatment dipakai pada surface layar dan overlay; gunakan fallback opaque/semi-opaque yang terbaca bila blur tidak didukung.
- Tema tetap mengikuti sistem dan toggle Monet yang sudah ada; seed Monet berasal dari bridge dan fallback biru tetap dipertahankan.
- Pertahankan semua kontrol global serta per aplikasi, termasuk kondisi tampil/aktif masing-masing.
- Host runtime tetap KernelSU/APatch; tanpa bridge tampilkan unavailable state dan disable aksi perangkat, tanpa data simulasi.
- Semua overlay tetap berada di bawah `Scaffold`.
- Semua string UI baru atau diubah tersedia di katalog `en`, `id`, `ja`, dan `jv`.
- Operasi tulis hanya mengubah state UI setelah bridge sukses; kegagalan mempertahankan nilai lama dan menampilkan feedback terlokalisasi.
- Jangan ubah kontrak `window.ksu`, format config, path Android, command thermal, dependency Miuix, maupun staging module ZIP.
- Verifikasi distribusi lewat GitHub Actions Java 21 menjalankan `:composeApp:wasmJsBrowserDistribution` dan menyusun module ZIP.

## Review Focus

- `state.blur=false`, nilai preferensi blur kosong/invalid, atau runtime shader tidak tersedia: seluruh surface dan dialog tetap tampil dengan fallback terbaca tanpa efek pecah. Uji cabang blur OFF/ON serta fallback dalam Task 1 dan Task 5.
- `window.ksu` tidak tersedia: Home/Apps menunjukkan host-unavailable, data perangkat tidak dipalsukan, dan aksi perangkat tidak berjalan. Periksa di Task 2, Task 3, dan Task 5.
- App custom config OFF, aggressive OFF, atau zone kill: kontrol custom tetap terlihat namun disabled; disable HAL hanya muncul saat aggressive ON; policy tersembunyi saat zone kill dan tampil saat spoof (`zone != "1"`). Periksa di Task 3.
- Global HAL OFF, mode bukan automatic, fast charge unsupported, atau zone kill: AggHal/fast charge/policy mempertahankan kondisi tampilan saat ini; policy tampil saat spoof (`zone != "1"`). Periksa di Task 4.
- Bridge write gagal untuk kontrol global/per-app, panic, policy, banner, atau fullscreen: state tampilan lama dipertahankan dan pesan gagal localized. Periksa callback yang disentuh di Task 2–4 dan audit di Task 5.

---

## File Map

- Modify `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/App.kt`: shell ponsel, captured background underlay, glass/standard top bar dan bottom navigation, pemilihan layar, serta placement overlay di bawah Scaffold.
- Modify `.../UiComponents.kt`: `PrefCard` using `glassPanel` with explicit backdrop and opaque fallback, host-unavailable card, and shared row/section visuals.
- Modify `.../HomeScreen.kt`: banner hero, status thermal, device info, save-log, support, developer.
- Modify `.../AppsScreen.kt`: search, loading/empty/error, app rows, ikon, enabled badge.
- Modify `.../AppSettingsDialog.kt`: grup kontrol app dengan field dan kondisi visibilitas/enablement yang tetap sama.
- Modify `.../SettingsScreen.kt`: grup Thermal, Appearance, Banner, General beserta banner preview dan semua preference.
- Modify `.../Lang.kt` dan `src/webroot/assets/lang/{en,id,ja,jv}.json` hanya jika label UI baru diperlukan; Kotlin lookup dan JSON tetap sinkron.
- Jangan mengubah `AppState.kt`, `Bridge.kt`, `Web.kt`, atau `Theme.kt` kecuali pemeriksaan implementasi membuktikan kebutuhan UI; bila disentuh, jangan mengubah persistensi atau kontrak operasi.
- Jangan mengubah `build.gradle.kts` maupun `.github/workflows/build.yml` karena dependency glass dan tugas CI sudah tersedia.

## Execution Tasks

### Task 1: Glass app shell and shared surfaces

**Files:**
- Modify: `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/App.kt`
- Modify: `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/UiComponents.kt`
- Read only: Miuix `GlassTopAppBar`, `GlassNavigationBar`, `GlassNavigationItem`, `GlassCard`, and backdrop APIs from checked-out source `v0.9.5-rc06`.

**Interfaces:**
- Consumes: existing `AppState.blur`, `AppState.blurMode`, `AppState.bannerBytes`, `AppState.t(key)`, `rememberLayerBackdrop()`, and current page functions.
- Produces: screen signatures `HomeScreen(state: AppState, scrollBehavior: ScrollBehavior, backdrop: Backdrop?)`, `AppsScreen(state: AppState, scrollBehavior: ScrollBehavior, backdrop: Backdrop?)`, and `SettingsScreen(state: AppState, scrollBehavior: ScrollBehavior, backdrop: Backdrop?)`; shared `PrefCard(backdrop: Backdrop?, glassEnabled: Boolean = false, content: @Composable () -> Unit)`; `HostUnavailable(state: AppState, message: String = state.t("hostUnavailable"), backdrop: Backdrop? = null, glassEnabled: Boolean = false)`.

- [ ] Confirm exact APIs in `miuix-glass` source for glass bars and cards; retain existing `0.9.5-rc06` dependencies.
- [ ] Add a captured full-screen underlay behind Scaffold: use the selected banner blurred and tinted when enabled, with a themed ambient fallback; leave only theme background when disabled. Keep the backdrop capture source separate from cards, Scaffold, and overlays to prevent self-sampling.
- [ ] Render `GlassTopAppBar` and floating `GlassNavigationBar` against the underlay when `state.blur` is true; retain `TopAppBar` and `NavigationBar` when false, all 3 destinations and selected states unchanged.
- [ ] Keep `InfoDialog` and `AppSettingsDialog` inside the Scaffold host and sample the underlay backdrop.
- [ ] Implement `PrefCard(backdrop, glassEnabled, content)` using `Modifier.glassPanel` with backdrop only when enabled; pass an opaque clipped themed surface fallback (not GlassCard's translucent fill) for null backdrop/unsupported runtime shaders; use current Card otherwise.
- [ ] Implement `HostUnavailable(..., backdrop, glassEnabled)` via shared card treatment without changing host gating.
- [ ] Run `.\gradlew.bat :composeApp:wasmJsBrowserDistribution --no-daemon` from `src/webui` if Java is available; otherwise record the limitation and validate once using CI after authorized publication.

### Task 2: Recompose Home dashboard

**Files:**
- Modify: `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/HomeScreen.kt`
- Modify if required: `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/UiComponents.kt`

**Interfaces:**
- Consumes Task 1 `PrefCard(backdrop, glassEnabled, content)`, `HostUnavailable(state, message, backdrop, glassEnabled)`, and `HomeScreen(state, scrollBehavior, backdrop)`.
- Produces Home composition only; existing `AppState` and host operations remain the source of displayed values.

- [ ] Compose a full-width banner hero first, retaining custom banner, fallback, existing blur mode, localized content description, and no fabricated host data; use the captured backdrop on glass surfaces.
- [ ] Make thermal status the primary summary card below the banner; retain localized status label and PID, with a semantic text label accompanying status color.
- [ ] Group version/device/Android/chipset/kernel rows into one scannable information card; retain empty/error/loading/host-unavailable behavior.
- [ ] Separate Save Log into a clear action group; retain its current host check, `saveLog` call, and localized success/failure feedback.
- [ ] Group support and developer links lower in the page, preserving their existing URLs and actions.
- [ ] Pass `state.blur` to cards and validate blur ON/OFF plus host unavailable; run WasmJS production distribution and expect success.

### Task 3: Recompose Apps list and app configuration dialog

**Files:**
- Modify: `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/AppsScreen.kt`
- Modify: `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/AppSettingsDialog.kt`

**Interfaces:**
- Consumes Task 1 existing `AppsScreen(state, scrollBehavior, backdrop)`, `PrefCard(backdrop, glassEnabled, content)`, and current `AppSettingsDialog(state, entry, backdrop)`.
- Produces visually grouped app rows/dialog only; use current `AppEntry`, `AppConfig`, and existing `saveEntry`/bridge success callbacks.

- [ ] Recompose search as the leading full-width control using the installed Miuix TextField API; keep case-insensitive filtering by label and package name.
- [ ] Rebuild each app row around app icon/fallback avatar, primary app label, secondary package name, and enabled badge; preserve list keys and click-to-edit behavior.
- [ ] Preserve loading, retryable load error, no-result, and host-unavailable states with localized text and no fake app records.
- [ ] Organize dialog controls in visual sections without removing or changing settings: enabled, custom config, aggressive mode, disable HAL, zone, policy.
- [ ] Preserve the exact behavior: custom-config OFF leaves dependent configuration controls visible but disabled; disable HAL appears only when aggressive is ON; policy is hidden for kill (`zone == "1"`) and appears for spoof (`zone != "1"`); all writes update `state.apps` only on successful save.
- [ ] Verify query with no results, missing icon, unavailable host, custom config OFF, aggressive OFF/ON, both zones, and failed save; run WasmJS distribution and expect success.

### Task 4: Recompose global settings and appearance groups

**Files:**
- Modify: `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/SettingsScreen.kt`
- Modify only for genuinely new UI copy: `src/webui/composeApp/src/wasmJsMain/kotlin/lickt/Lang.kt`, `src/webroot/assets/lang/en.json`, `id.json`, `ja.json`, `jv.json`.

**Interfaces:**
- Consumes Task 1 existing `SettingsScreen(state, scrollBehavior, backdrop)`, `PrefCard(backdrop, glassEnabled, content)`, and existing preference callbacks.
- Produces grouped Thermal, Appearance, Banner, General settings while preserving current `AppState` write callbacks and localized strings.

- [ ] Rebuild Settings into distinct Thermal, Appearance, Banner, and General groups using Miuix preference components and the shared blur-aware surface.
- [ ] Preserve HAL/Aggressive Mode, AggHal conditional on HAL, kernel panic, fast charge conditional on automatic mode plus host capability, operation mode, thermal zone, and policy visible for spoof (`zone != "1"`).
- [ ] Keep banner preview, choose, reset, format/size errors and success/failure feedback together in the Banner group; all banner actions remain disabled without host.
- [ ] Preserve Monet toggle, bridge-provided seed and blue fallback, blur toggle plus Gaussian/progressive choice, language `en/id/ja/jv`, and host-supported fullscreen behavior.
- [ ] If any copy is new, add translations to all four language sources and `Lang.kt`; verify key-set parity and Japanese/Javanese rendering.
- [ ] Verify unsupported-host, failed global write, HAL/mode/zone-dependent visibility, banner failures, blur OFF/ON, all four locales, and fullscreen rejection; run WasmJS distribution and expect success.

### Task 5: Integrated visual and behavior verification

**Files:**
- Inspect all modified Kotlin screens and localization sources; make only fixes needed to meet the spec.
- No dependency, bridge, or workflow changes expected.

**Interfaces:**
- Consumes all preceding task outputs; produces a WasmJS distribution and verified visual/behavior checklist.

- [ ] Review source/demo comparison against Miuix glass page patterns: vertical phone flow at every width, glass header and floating bottom navigation when blur is enabled, content hierarchy, grouped cards, and legible opaque/semi-opaque fallbacks.
- [ ] Audit all UI copy for hard-coded user-facing strings; compare new/changed locale keys across `en`, `id`, `ja`, `jv` and generated `Lang.kt`.
- [ ] Audit all overlay calls to ensure they remain descendants of the root Scaffold and use `glassDialogSurface(backdrop)` only when blur is enabled.
- [ ] Run `.\gradlew.bat :composeApp:wasmJsBrowserDistribution --no-daemon` from `src/webui` locally if Java is available; otherwise use GitHub Actions on the feature branch after authorized publication and inspect the production distribution step result.
- [ ] Verify workflow still assembles `LickingT.zip` with WasmJS production output and language/banner assets; do not modify build workflow unless this acceptance check identifies a concrete regression.
- [ ] Inspect final diff for unchanged `window.ksu`, config paths/formats, device commands, host guards, and success-only state commits.

## Self-review

- Spec coverage: shell and glass fallbacks are Task 1; Home content/host states Task 2; Apps, every app setting and write semantics Task 3; every global/appearance control and locale Task 4; full integration, overlays, build and ZIP packaging Task 5.
- Type consistency: shell retains the existing screen entry points; `PrefCard` and `HostUnavailable` expose the exact parameters consumed by Tasks 2–4; existing dialog signature stays intact.
- Test coverage: each screen task ends in a WasmJS compile/distribution check and lists the critical state combinations it owns; Task 5 covers package and cross-screen checks.
- Proportion: five tasks correspond to separately reviewable shell, dashboard, app-management, settings, and integration deliverables; no new runtime subsystem or dependency is planned.

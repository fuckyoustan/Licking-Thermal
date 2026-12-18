# Licking Thermal Encore Parity Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Rebuild the Vue WebUI's presentation layer so Licking Thermal matches Encore Tweak's navigation, page archetypes, components, typography, colors, and transitions while preserving every Thermal integration and setting.

**Architecture:** Keep the existing Vue 3 + Vite + Router + Pinia + Vue I18n + Tailwind v4 app and all services/stores. Replace the custom presentation layer with Encore-derived CSS tokens/utilities, fonts, icons, and UI primitives. Split the Settings form into an Encore-style hub and focused subpages, and restyle Home, Apps, and App Settings after their Encore counterparts. Reads/writes continue through existing stores/repositories.

**Tech Stack:** Vue 3, Vite 7, Vue Router 4 (hash history), Pinia, Vue I18n, Tailwind CSS v4, Vitest + `@vue/server-renderer` SSR tests.

**Spec:** `docs/superpowers/specs/2026-12-18-thermal-encore-parity-design.md`

**Reference source:** Encore checkout at `C:\Users\muhammad navis\AppData\Local\Temp\encore\webui\src` (read-only reference for structure/classes; copy only the fonts specified below).

## Global Constraints

- Do not modify `src/rust/`, `src/service.sh`, `src/customize.sh`, `src/module.prop`, `.github/workflows/build.yml`, or `src/webui/vite.config.js` (relative base `./` and single output stay).
- Preserve paths `/data/adb/modules/LickingT/thermal.conf`, `CurrentState`, `zpolicy`, `LickT.log`, `AppConfigs.txt`, `PornArchive/PornCategories.txt`, `/sdcard/Download/LickT.log`.
- Preserve app config row format `pkg:agg:policy:zone:aggHal`, merge-only-edited-row saving, unknown-field preservation, and package fallback behavior in `appRepository.js`.
- Preserve localStorage keys `licking_lang`, `licking_monet`, `licking_blur`, `licking_fullscreen`, `licking_fastcharge_support` and all existing banner keys/limits (5 MiB, 90,000-char chunks).
- Preserve existing locale codes `en`, `id`, `ja`, `jv`; add new keys to all four; never remove or alter existing values.
- Use existing store actions immediately (no Encore debounce); failed writes keep previous state and show failure toasts.
- Keep host stylesheet links `/internal/insets.css` and `/internal/colors.css` in `src/webui/index.html`; do not add Encore's remote `mui.kernelsu.org` imports.
- Keep existing visible hooks where named: `data-home-status`, `data-setting` values, `data-zone`, `data-custom-disabled`, `data-external-url`, `.info-dialog-overlay`, `role="dialog"`, `aria-modal="true"`, `aria-label="Back"` on the App Settings back link.
- No push. No commit unless asked; if committing locally, never push.

## Review Focus

1. **Conditional settings controls**: `disable-hal` only when `hal`; `fast-charge` only when `fastChargeSupported && mode === 'automatic'`; global policy only when `zone !== '1'`; per-app `agg-hal` only when `agg`, per-app policy only when `zone !== '1'`, and dependent controls disabled when `!isCustomized`. Pinned in Tasks 5, 6, 7.
2. **Save Log modal state**: loading cannot be mistaken for success; `Log file not found` and shell errors show error state; closing/reopening resets and runs again. Pinned in Task 3.
3. **Intent safety**: launch/app-info/link commands reject invalid package names and non-allowlisted URLs before calling `exec`; valid calls match exact Android shell commands. Pinned in Task 3.
4. **Locale integrity**: all four catalogs have identical key sets, existing values are unchanged, and new labels are non-empty. Pinned in Tasks 6, 7, 9.
5. **Child route transitions and nested route coverage**: top-level swaps do not animate, parent↔child uses open/close, unknown paths still redirect Home. Pinned in Tasks 2, 6, 7.

---

### Task 1: Encore visual foundation and shared primitives

**Files:**
- Create: `src/webui/src/assets/fonts/` (copy all 10 `googlesansflex-*.woff2` files from Encore)
- Create: `src/webui/src/assets/fonts.css`, `src/webui/src/assets/base.css`, `src/webui/src/assets/copy_guard.css`
- Modify: `src/webui/src/assets/main.css` (becomes imports of Tailwind + the three files above and Encore page-transition styles)
- Create: `src/webui/src/components/Ripple.vue`, `ToggleSwitch.vue`, `RadioButton.vue`, `LoadingSpinner.vue`, `Modal.vue`, `DropdownMenu.vue`, `MenuItem.vue`
- Create: `src/webui/src/components/icons/` with SVG components: `Android.vue`, `ArrowLeft.vue`, `Candy.vue`, `CheckCircle.vue`, `ChevronRight.vue`, `Chipset.vue`, `Close.vue`, `Console.vue`, `ContentSave.vue`, `DotsVertical.vue`, `Error.vue`, `Feather.vue`, `Games.vue`, `Home.vue`, `InformationOutline.vue`, `Language.vue`, `NoEntry.vue`, `OpenInNew.vue`, `Search.vue`, `Settings.vue`, `Star.vue`, `StarlyGear.vue`, `Tune.vue` (port from Encore icons; same `size` prop and `currentColor` SVG style)
- Test: `src/webui/src/components/primitives.test.js`

**Interfaces:**
- Consumes: nothing from later tasks.
- Produces:
  - CSS utilities/classes used by all views: Encore tokens (`bg-primary-container`, `text-on-secondary-container`, `border-outline-variant`, `bg-surface-dim`, etc.), `.page`, `.main-content`, `.scrollbar-hidden`, `.pb-safe-nav`, `.md3-list`, `.md3-list-item`, `.single-card-item`, `.copy-protected`, `.allow-copy`, `.page-open-*`, `.page-close-*`.
  - `ToggleSwitch` props `{ modelValue: boolean (required), disabled?: boolean, id?: string, label?: string }`, emits `update:modelValue(boolean)`. Uses Encore track/thumb/check markup and adds `:aria-label="label"` on the native checkbox.
  - `RadioButton` props `{ id?: string, name: string, value: string|number|boolean, modelValue: string|number|boolean, disabled?: boolean, size?: 'sm'|'md'|'lg', color?: 'primary'|'secondary'|'tertiary'|'error', label?: string }`, emits `update:modelValue(value)`.
  - `LoadingSpinner` props `{ size?: number (default 40), color?: string (default 'text-primary') }`.
  - `Modal` props `{ open: boolean, closeOnOutsideClick?: boolean (default true), labelledBy?: string }`, emits `close`, exposes `role="dialog"`, `aria-modal="true"`, `aria-labelledby`, Encore overlay/panel classes, scale/fade transition, default slot + `#actions` slot.
  - `Ripple` visual wrapper with pointer ripple/hover/focus and reduced-motion behavior; accepts `as` (`'div'|'button'|'a'|Component`, default `'div'`), `disabled?: boolean`, forwards attrs and slot. Native button/link usage stays semantically clickable without double keyboard activation.
  - `DropdownMenu` (exposes `open()`, `close()`, `toggle()` via `defineExpose`; trigger slot; backdrop close; menu slot gets `{ close }`) and `MenuItem` (`icon` slot, default slot, emits click, closes via parent).
  - Icons render `<svg width=size height=size viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">`; Home/Games/Settings accept `active?: boolean` as in Encore.

- [x] **Step 1: Copy Encore font files and port CSS foundation**

Copy the 10 woff2 files from `C:\Users\muhammad navis\AppData\Local\Temp\encore\webui\src\assets\fonts\` to `src/webui/src/assets/fonts/`. Port `fonts.css` (`url('./fonts/...')` relative), `copy_guard.css`, and Encore `base.css`'s `@theme` tokens/utilities minus the two remote `@import url('https://mui.kernelsu.org/...')` lines. Keep `html/body/#app` height/overflow rules, `.pb-safe-nav` desktop override, `.md3-list` rules, and page-transition CSS from Encore `App.vue` (moved into `main.css` so it is global). Keep existing `@import 'tailwindcss';` once at the top of `main.css`.

- [x] **Step 2: Write failing primitive tests**

Create `src/webui/src/components/primitives.test.js` using `createSSRApp` + `renderToString` like existing tests. Cover:
```js
it('renders ToggleSwitch checked, labelled and disabled states', async () => {
  const html = await render(ToggleSwitch, { modelValue: true, label: 'Monet Colors' })
  expect(html).toContain('type="checkbox"')
  expect(html).toContain('checked')
  expect(html).toContain('aria-label="Monet Colors"')
  const disabled = await render(ToggleSwitch, { modelValue: false, disabled: true, label: 'Blur' })
  expect(disabled).toContain('disabled')
})
it('renders RadioButton checked and disabled state', async () => {
  const html = await render(RadioButton, { name: 'lang', value: 'id', modelValue: 'id', label: 'Bahasa Indonesia' })
  expect(html).toContain('type="radio"')
  expect(html).toContain('checked')
  expect(html).toContain('Bahasa Indonesia')
})
it('renders Modal only when open with dialog semantics', async () => {
  const closed = await render(Modal, { open: false }, '<p>Body</p>')
  expect(closed).not.toContain('Body')
  const open = await render(Modal, { open: true, labelledBy: 'save-log-title' }, '<p>Body</p>')
  expect(open).toContain('role="dialog"')
  expect(open).toContain('aria-modal="true"')
  expect(open).toContain('aria-labelledby="save-log-title"')
})
it('renders a spinner and an icon with the requested size', async () => {
  expect(await render(LoadingSpinner, { size: 32 })).toContain('width="32"')
  expect(await render(ChevronRight, { size: 22 })).toContain('width="22"')
})
```
(Define a small local `render(component, props, slotHtml)` helper using `h(component, props, () => slotHtml ? h('div', { innerHTML: slotHtml }) : undefined)`; for Modal's slot, pass `h('p', 'Body')` directly instead of innerHTML if simpler.)

- [x] **Step 3: Run primitives tests and confirm RED**

Run from `src/webui`: `npm test -- --run src/components/primitives.test.js`
Expected: FAIL because components do not exist.

- [x] **Step 4: Implement the CSS foundation, icons, and primitives**

Port Encore's implementations for the shared components, adapting import paths and adding the props/label accessibility described in Interfaces. Ensure `Modal` uses `<Teleport>` only in browser (`typeof document !== 'undefined'` guard) or a plain fixed overlay in SSR so SSR assertions on class/role work. `DropdownMenu` uses `onMounted`/`onBeforeUnmount` for document listeners and guards `document` access. Do not copy Encore mascot images. Add reduced-motion rules for ripple/page transitions.

- [x] **Step 5: Run primitives tests and build**

Run: `npm test -- --run src/components/primitives.test.js` → expected PASS.
Run: `npm run build` → expected success, fonts emitted under `dist/assets/` and no unresolved font/asset URLs.

---

### Task 2: Encore shell, navigation, and page transitions

**Files:**
- Create: `src/webui/src/router/transitions.js`, `src/webui/src/router/transitions.test.js`
- Modify: `src/webui/src/components/AppShell.vue`, `src/webui/src/components/AppNavigation.vue`
- Modify: `src/webui/src/router/index.js`, `src/webui/src/router/index.test.js`
- Test: `src/webui/src/components/AppNavigation.test.js`

**Interfaces:**
- Consumes: icons Home/Games/Settings, LoadingSpinner, CSS classes from Task 1.
- Produces:
  - `getPageTransition(fromPath: string, toPath: string): '' | 'page-open' | 'page-close'` matching Encore `App.vue`:
    - both in `['/', '/apps', '/settings']` → `''`;
    - `to` starts with `from === '/' ? '' : from` and `to.length > from.length` → `'page-open'`;
    - `from` starts with `to === '/' ? '' : to` and `from.length > to.length` → `'page-close'`;
    - else `''`.
  - `AppShell.vue`: root `.app-shell.copy-protected.min-h-screen.flex.flex-col.bg-background.text-on-background.overflow-hidden`; `<main class="main-content flex-1 md:ml-20 overflow-hidden relative">`; transition name from route watcher; `<KeepAlive><component :is="Component" :key="route.path" /></KeepAlive>`; existing startup gate/failsafe + `startStatusRefresh` kept, scrim styled with LoadingSpinner on background.
  - `AppNavigation.vue`: Encore `Navigation.vue` markup/classes (`footer fixed ... md:w-23 md:h-full md:flex-col`, `.footer-btn`, `.footer-btn-icon`, active pill `bg-secondary-container px-5`, label `text-xs font-medium`), existing labels via `$t('navHome'|'navApps'|'navSettings')`, `aria-label` from `$t('navigationLabel')`, active logic: Home exact `/`, others `route.path.startsWith(path)`. ResizeObserver guards missing observer (SSR) and sets `--nav-height` to nav border-box height.

- [x] **Step 1: Write failing transition and navigation tests**

`transitions.test.js`:
```js
import { getPageTransition } from './transitions.js'
it('does not animate swaps between top-level pages', () => {
  expect(getPageTransition('/', '/apps')).toBe('')
  expect(getPageTransition('/apps', '/settings')).toBe('')
  expect(getPageTransition('/settings', '/')).toBe('')
})
it('opens children and closes back to parent', () => {
  expect(getPageTransition('/apps', '/apps/com.example')).toBe('page-open')
  expect(getPageTransition('/settings', '/settings/thermal')).toBe('page-open')
  expect(getPageTransition('/settings/thermal', '/settings')).toBe('page-close')
  expect(getPageTransition('/apps/com.example', '/apps')).toBe('page-close')
  expect(getPageTransition('/settings/thermal', '/settings/appearance')).toBe('')
})
it('treats root as parent for deeper paths', () => {
  expect(getPageTransition('/', '/settings/thermal')).toBe('page-open')
  expect(getPageTransition('/settings/thermal', '/')).toBe('page-close')
})
```
`AppNavigation.test.js`: SSR render with MemoryRouter at `/settings/thermal`, fake i18n mapping keys to themselves, Pinia if needed; assert 3 links, `href="/settings"`, active classes/`aria-current` on Settings link, `aria-label="navigationLabel"`, and no text glyphs (`⌂`, `▦`, `⚙`) in output.

- [x] **Step 2: Run new tests and confirm RED**

Run: `npm test -- --run src/router/transitions.test.js src/components/AppNavigation.test.js`
Expected: FAIL (missing module/old navigation).

- [x] **Step 3: Implement transition helper, shell, and navigation**

Implement `transitions.js`; rewrite `AppNavigation.vue` and `AppShell.vue` using Task 1 icons/spinner and Encore classes. In `AppShell`, watch `route.path` with `watch(() => route.path, (to, from) => { transitionName.value = getPageTransition(from, to) })`; apply `<Transition :name="transitionName">`. Keep navigation outside `<main>` as in Encore. Cleanup ResizeObserver and status refresh on unmount.

- [x] **Step 4: Update router tests and run**

Extend `router/index.test.js` to keep existing top-level/detail/catch-all assertions. Run:
`npm test -- --run src/router/transitions.test.js src/components/AppNavigation.test.js src/router/index.test.js`
Expected: PASS.
Run `npm run build` → expected success with only `/internal/insets.css` and `/internal/colors.css` warnings.

---

### Task 3: Android intents service, Save Log composable/modal, and Home

**Files:**
- Create: `src/webui/src/services/androidIntents.js`, `src/webui/src/services/androidIntents.test.js`
- Create: `src/webui/src/composables/useSaveLog.js`, `src/webui/src/composables/useSaveLog.test.js`
- Create: `src/webui/src/components/SaveLogModal.vue`
- Modify: `src/webui/src/views/HomeView.vue`, `src/webui/src/views/HomeView.test.js`

**Interfaces:**
- Consumes: `exec` from `ksuBridge.js`, `useThermalStore().saveLog()`, `LOG_DESTINATION_PATH` from `thermalRepository.js`, Modal/LoadingSpinner/icons/Ripple from Task 1.
- Produces:
  - `androidIntents.js` exports:
    - `SUPPORT_URL = 'https://t.me/EverythingAboutArchive/221'`, `GITHUB_URL = 'https://github.com/fuckyoustan'`, `TELEGRAM_URL = 'tg://resolve?domain=EverythingAboutArchive'`, `ALLOWED_EXTERNAL_URLS = [SUPPORT_URL, GITHUB_URL, TELEGRAM_URL]`.
    - `isValidPackageName(packageName): boolean` using `/^[A-Za-z][\w]*(\.\w+)+$/`.
    - `launchApp(packageName): Promise<unknown>` → throws `Error('Invalid package name')` before `exec` if invalid; otherwise executes `monkey -p '<pkg>' -c android.intent.category.LAUNCHER 1` (single-quote escaping for shell).
    - `openAppInfo(packageName): Promise<unknown>` → validates; executes `am start -a android.settings.APPLICATION_DETAILS_SETTINGS -d 'package:<pkg>'`.
    - `openUrl(url): Promise<unknown>` → throws `Error('Unsupported URL')` before `exec` if not allowlisted; executes `am start -a android.intent.action.VIEW -d '<url>'` with shell escaping.
  - `useSaveLog()` returns `{ status: Ref<'idle'|'loading'|'success'|'error'>, error: Ref<string>, run: () => Promise<void>, reset: () => void }`. `run()` sets `status='loading'`, clears `error`, awaits `thermal.saveLog()`; on success `status='success'`; on failure `status='error'` and `error=String(error?.message || error)`. `reset()` sets `status='idle'` and `error=''`.
  - `SaveLogModal.vue` props `{ open: boolean }`, emits `close`. Watches `open` immediate: when true calls `reset()` then `run()`; renders `Modal` with heading `saveLogTitle` when loading/success/error: loading = LoadingSpinner size 40 + `saveLogExporting`; success = CheckCircle size 48 + `saveLogSuccess` + destination path pill (exports `LOG_DESTINATION_PATH`); error = Error icon size 48 in `text-error` + translated failure title (`toastLogNotFound` if error === 'Log file not found' else `toastLogSaveFailed`) + detail. Actions slot has Close button (`btnClose`) only for success/error; loading has none. `closeOnOutsideClick` false; clicking Close emits `close`.
  - `HomeView.vue`: Encore `Home.vue` structure with sticky header, status card (`data-home-status`, avatar `assets/shit.jpg`, localized status label + `PID: <pid>` or `PID: NULL`), custom banner image with existing `recoverBanner`, info card rows for Version/Device/Android Version/Chipset/Kernel from `thermal.deviceInfo` with icons (`Star`, `Android`, `Android`/`Chipset`, `StarlyGear`, `Chipset` as appropriate; use Encore row classes) and values with `allow-copy`, Support action Ripple/button with `:data-external-url="SUPPORT_URL"` calling `openUrl(SUPPORT_URL)` with failure toast, and Save Log action with `data-action="save-log"` opening `SaveLogModal`. Keep status fallbacks and loading label.

- [x] **Step 1: Write failing service and composable tests**

`androidIntents.test.js` (mock `./ksuBridge.js` with `exec: vi.fn()`):
```js
it('rejects invalid package names instead of executing shell commands', async () => {
  await expect(launchApp('com.example; rm -rf /')).rejects.toThrow('Invalid package name')
  await expect(openAppInfo('single')).rejects.toThrow('Invalid package name')
  expect(exec).not.toHaveBeenCalled()
})
it('launches apps and opens app info with Encore intent commands', async () => {
  await launchApp('com.example.game')
  expect(exec).toHaveBeenLastCalledWith("monkey -p 'com.example.game' -c android.intent.category.LAUNCHER 1")
  await openAppInfo('com.example.game')
  expect(exec).toHaveBeenLastCalledWith("am start -a android.settings.APPLICATION_DETAILS_SETTINGS -d 'package:com.example.game'")
})
it('opens only allowlisted external URLs', async () => {
  await expect(openUrl('https://evil.example')).rejects.toThrow('Unsupported URL')
  expect(exec).not.toHaveBeenCalled()
  await openUrl(SUPPORT_URL)
  expect(exec).toHaveBeenCalledWith(`am start -a android.intent.action.VIEW -d '${SUPPORT_URL}'`)
})
```
`useSaveLog.test.js` (mock `../stores/thermal.js` returning `{ saveLog: vi.fn() }` or use Pinia + mock `../services/ksuBridge.js` for exec; set active pinia):
```js
it('moves from loading to success when the log is saved', async () => {
  const { status, error, run } = useSaveLog()
  const pending = run()
  expect(status.value).toBe('loading')
  await pending
  expect(status.value).toBe('success')
  expect(error.value).toBe('')
})
it('reports failure and resets back to idle', async () => {
  // make thermal.saveLog reject with new Error('Log file not found')
  const { status, error, run, reset } = useSaveLog()
  await run()
  expect(status.value).toBe('error')
  expect(error.value).toBe('Log file not found')
  reset()
  expect(status.value).toBe('idle')
  expect(error.value).toBe('')
})
```

- [x] **Step 2: Run tests and confirm RED**

Run: `npm test -- --run src/services/androidIntents.test.js src/composables/useSaveLog.test.js`
Expected: FAIL (modules missing).

- [x] **Step 3: Implement androidIntents and useSaveLog; run focused tests**

Implement exported functions/constants and composable exactly as Interfaces. Run focused tests → PASS.

- [x] **Step 4: Update HomeView tests (RED against old view)**

Rewrite/extend `HomeView.test.js` SSR assertions:
```js
expect(html).toContain('data-home-status="Horny"')
expect(html).toContain('PID: 4242')
expect(html).toContain('2.1')
expect(html).toContain('Device')
expect(html).toContain('assets/shit.jpg')
expect(html).toContain('https://t.me/EverythingAboutArchive/221')
expect(html).toContain('data-action="save-log"')
expect(html).toContain('md3') // not required; prefer checking Encore container class e.g. 'bg-secondary-container'
```
Use concrete class assertion `bg-secondary-container` on status card and ensure banner `src` appears. Run test → expected FAIL on new hooks/classes.

- [x] **Step 5: Implement SaveLogModal and rewrite HomeView; run tests**

Implement SaveLogModal with Task 1 primitives; rewrite HomeView; keep `useThermalStore`/`usePreferencesStore` and `recoverBanner`. Run:
`npm test -- --run src/services/androidIntents.test.js src/composables/useSaveLog.test.js src/views/HomeView.test.js`
Expected: PASS.

---

### Task 4: Apps view in Encore `Games.vue` structure

**Files:**
- Modify: `src/webui/src/views/AppsView.vue`, `src/webui/src/views/AppsView.test.js`

**Interfaces:**
- Consumes: Task 1 primitives/icons; `useAppsStore`; existing `FALLBACK_APP_ICON`/`resolvePackageIcon`; router name `AppSettings`.
- Produces: `AppsView.vue` with Encore `Games.vue` markup: outer `.page` `h-full flex flex-col overflow-hidden bg-surface`, inner `max-w-3xl mx-auto h-full flex flex-col w-full`, header `flex-none p-5 pb-0` h1 `text-xl font-semibold mb-6`, search pill `bg-surface-container mb-4 p-3 rounded-full` with Search icon, input (existing `v-model="store.searchQuery"`, `:placeholder="$t('searchPlaceholder')"`, accessible label), Close clear button `v-if="store.searchQuery"` with `:aria-label="$t('clearSearch')"`, scroll `scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll px-5` saving/restoring `scrollTop` via `onBeforeRouteLeave`/`onActivated` and pointerdown/focusin capture, loading LoadingSpinner `text-primary pt-8` + status label (`loadingApps`), error message `role="alert"`, empty state `noApps`, list rows wrapped in `div.md3-list` (+ `single-card-item` when exactly one result), RouterLink `.md3-list-item` with Ripple visuals, `:data-enabled`, circular icon `w-12 h-12 rounded-full object-cover`, label `truncate`, package secondary line only when `app.packageName !== (app.appLabel || app.packageName)`, enabled-only badge (`appEnabled`, primary classes), trailing chevron circle `bg-surface-dim`. Keep icon error fallback logic.

- [x] **Step 1: Update AppsView tests for Encore structure (RED)**

Keep existing behavior assertions and add:
```js
expect(html).toContain('bg-surface-container')
expect(html).toContain('md3-list')
expect(html).toContain('data-enabled="true"')
expect(html).toContain('href="/apps/org.example.game"')
// disabled app row must not render the enabled badge text
expect(html.match(/>Enabled</g) || []).toHaveLength(1) // one enabled app of two
```
Also keep/verify loading (`loadingApps`), empty + clear search label, search placeholder. Use existing render helper, add router route with AppSettings and initial `/apps`. Run: `npm test -- --run src/views/AppsView.test.js` → expected FAIL (new classes/badge rule).

- [x] **Step 2: Rewrite AppsView with Encore `Games.vue` structure**

Implement the template/classes above; keep `onMounted` load guard and icon error fallback. Use `RouterLink` directly with `.md3-list-item` classes and an inner flex row (rather than a non-semantic clickable div) so links remain accessible; add ripple via CSS or `Ripple` inside without double keyboard activation. Badge rendered with `v-if="store.activePackages.includes(app.packageName)"`. Scroll retention: `let savedScrollTop = 0`; `onBeforeRouteLeave` saves `scrollEl.value?.scrollTop`; `onActivated` restores with `requestAnimationFrame`/nextTick guard; capture scroll before pointerdown/focusin (if focus moves scroll into view). Guard missing DOM in SSR.

- [x] **Step 3: Run Apps tests**

Run: `npm test -- --run src/views/AppsView.test.js` → expected PASS.
Then run full suite `npm test -- --run` → expected all pass so far.

---

### Task 5: App Settings in Encore `GameSettings.vue` structure

**Files:**
- Modify: `src/webui/src/views/AppSettingsView.vue`, `src/webui/src/views/AppSettingsView.test.js`

**Interfaces:**
- Consumes: `androidIntents.launchApp`, `openAppInfo`; Task 1 primitives (ToggleSwitch, RadioButton, DropdownMenu, MenuItem, icons, Ripple); `InfoDialog`; existing apps/thermal stores; `resolvePackageIcon`.
- Produces:
  - Page `.page h-full flex flex-col overflow-hidden bg-surface`, `max-w-3xl` wrapper.
  - Header `flex-none p-5 mb-2 relative z-50` with `RouterLink` to `/apps` `aria-label="Back"` + ArrowLeft icon, title `gameSettings` (`text-xl font-semibold`), DropdownMenu trigger button `aria-label` (new key `asMoreActions`) with DotsVertical, menu MenuItems: Launch app (OpenInNew) → `launchApp(packageName)`, App info (InformationOutline) → `openAppInfo(packageName)`, failures toast `toastFailed: message`.
  - Scroll `scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll px-5`; wrapper `max-w-3xl mx-auto pb-4 space-y-6` with `:data-zone="config.zone"` and `data-custom-disabled` on preferences controls.
  - App identity row (`data-setting="application"` optional) circular icon + app name + package (`allow-copy`).
  - Enable Tweaks row `data-setting="enabled"` with Candy icon and ToggleSwitch (immediate store update + toast, same handler).
  - `hr border-outline-variant opacity-65 -mx-5`.
  - Preferences heading (`asSectionPref`) with `opacity-50` when `!config.isCustomized`; rows in GameSettings style:
    - `data-setting="custom-config"` Custom Config toggle (Feather), desc `asCustomConfigDesc`.
    - `data-setting="agg"` Aggressive Mode toggle (NoEntry/Feather), desc `asAggModeDesc`, info `aggressive`; disabled when `!isCustomized`.
    - `data-setting="agg-hal"` visible iff `config.agg`, Disable Thermal HAL toggle, desc `asDisableHalDesc`, info `disableHal`; disabled when `!isCustomized`.
    - `data-setting="thermal-zone"` Thermal Zone with RadioButton group (`zoneKill` value `1`, `zoneSpoof` value `0`), desc `asZoneDesc`, each disabled when `!isCustomized`; keep `data-zone`.
    - `data-setting="thermal-policy"` visible iff `config.zone !== '1'`, Thermal Policy RadioButton group from `policyOptions` (fallback `['stepwise']`), desc `asPolicyDesc`, info `zonePolicy`; disabled when `!isCustomized`.
  - Info icons call `showInfo(key)` and open `InfoDialog` as today; `update()` save/toast semantics unchanged.
  - Radio selection handlers emit target value; `update('zone', value)` / `update('policy', value)`; if disabled no event. Selected state comes from computed `config`.

- [x] **Step 1: Extend AppSettings tests (RED)**

Update `AppSettingsView.test.js` with existing assertions plus:
```js
expect(html).toContain('data-setting="enabled"')
expect(html).toContain('data-setting="custom-config"')
expect(html).toContain('data-setting="agg"')
expect(html).toContain('data-setting="agg-hal"')
expect(html).toContain('data-setting="thermal-zone"')
expect(html).toContain('data-setting="thermal-policy"')
expect(html).toContain('data-zone="0"')
expect(html).toContain('asLaunchApp')
expect(html).toContain('asAppInfo')
// zone radio options
expect(html).toContain('type="radio"')
expect(html).toContain('value="1"')
expect(html).toContain('value="0"')
```
Second test (agg false, zone '1', isCustomized false) asserts no `data-setting="agg-hal"`/`thermal-policy`, `data-custom-disabled="true"`, `aria-label="Back"`, and disabled radio attributes on zone options. Add third test: zone `'0'` with two policy options renders policy radios checked for `config.policy`. Run test → expected FAIL (old markup select boxes/no menu labels).

- [x] **Step 2: Rewrite AppSettingsView**

Implement Encore GameSettings layout and radio groups; keep all store calls and toast messages. Menu handlers:
```js
async function launch() { try { await launchApp(packageName.value) } catch (error) { toast(`${t('toastFailed')}: ${error?.message || error}`) } }
async function showAppInfo() { try { await openAppInfo(packageName.value) } catch (error) { toast(`${t('toastFailed')}: ${error?.message || error}`) } }
```
Use DropdownMenu/MenuItem; ensure the trigger button remains keyboard accessible.

- [x] **Step 3: Run AppSettings tests**

Run: `npm test -- --run src/views/AppSettingsView.test.js src/services/androidIntents.test.js` → expected PASS.

---

### Task 6: Thermal Tweaks and Mode & Zone subpages

**Files:**
- Create: `src/webui/src/views/ThermalSettingsView.vue`, `ThermalSettingsView.test.js`
- Create: `src/webui/src/views/ModeZoneSettingsView.vue`, `ModeZoneSettingsView.test.js`
- Modify: `src/webui/src/router/index.js`, `src/webui/src/router/index.test.js`

**Interfaces:**
- Consumes: Task 1 primitives/icons; `InfoDialog`; `useThermalStore`; router names `ThermalSettings`, `ModeZoneSettings`.
- Produces:
  - Routes: `{ path: '/settings/thermal', name: 'ThermalSettings', component: ThermalSettingsView }`, `{ path: '/settings/mode-zone', name: 'ModeZoneSettings', component: ModeZoneSettingsView }`.
  - `ThermalSettingsView.vue`: LiteMode page: outer `.page h-full flex flex-col overflow-hidden bg-surface`, inner max-w-3xl column; header `flex-none p-5 pb-3` back button/RouterLink to `/settings` with ArrowLeft and `aria-label="Back"`; scroll `scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll px-5`; content `max-w-3xl mx-auto pb-4 space-y-6`; h1 `text-4xl text-on-surface mt-12 mb-6` with `settingsThermalTitle`; toggle cards (`bg-primary-container rounded-3xl p-5 -mx-1.5`) with title `text-base font-medium text-on-primary-container`, info icon button where applicable, ToggleSwitch with `label`:
    - `data-setting="aggressive"` → `thermal.hal` via `updateConfig('HAL', value, 'hal')`, info `aggressive`.
    - `data-setting="disable-hal"` `v-if="thermal.hal"` → `thermal.aggHal` via `updateConfig('AggHal', value, 'aggHal')`, info `disableHal`.
    - `data-setting="disable-panic"` → `thermal.disablePanic` via `updatePanic(value)`, info `kernelPanic`.
    - `data-setting="fast-charge"` `v-if="thermal.fastChargeSupported && thermal.mode === 'automatic'"` → `thermal.charge` via `updateConfig('Charge', value, 'charge')`, info `fastCharge`.
    - Bottom InformationOutline + `settingsThermalNote` paragraph.
    - All updates preserve old try/catch toasts (`toastSaved`, `toastFailed`). Info icon opens `InfoDialog`.
  - `ModeZoneSettingsView.vue`: LanguageSelection-style page: header back + h1 `text-xl font-semibold` with `settingsModeZoneTitle`; scroll `px-5`; groups with section heading + info icon:
    - `data-setting="operation-mode"`: RadioButtons name `operation-mode` values `automatic` (`modeAutomatic`) and `static` (`modeStatic`), checked from `thermal.mode`; change calls `updateMode` (`thermal.setMode`, toastSaved/toastFailed).
    - `data-setting="thermal-zone"`: RadioButtons name `thermal-zone` values `1` (`zoneKill`) and `0` (`zoneSpoof`), checked from `thermal.zone`; change calls `updateZone` (`thermal.setConfig('ZONE', zone, 'zone')`).
    - `data-setting="thermal-policy"` `v-if="thermal.zone !== '1'"`: RadioButtons name `thermal-policy` from `thermal.policyOptions`, checked from `thermal.currentPolicy`; change calls `updatePolicy` using `thermal.setZonePolicy(thermal.zone, policy)` with `toastPolicyUpdated`/`toastFailed`.
    - Info icons for `modeOptions`, `thermalZone`, `zonePolicy`; InfoDialog close label `btnGotIt`.
  - Each radio row follows LanguageSelection layout: `div.px-4.py-3.5.cursor-pointer` with RadioButton `:label`; selected value only changes after store action resolves.

- [x] **Step 1: Write failing view and router tests**

`ThermalSettingsView.test.js`:
- Test translated labels for every mode/zone across all catalogs (move this assertion here from old Settings test).
- Test condition visibility (SSR with MemoryRouter at `/settings/thermal`, Pinia, fake i18n):
```js
thermal.hal = false; thermal.mode = 'automatic'; thermal.fastChargeSupported = true; thermal.zone = '1'
const hidden = await renderThermal()
expect(hidden).not.toContain('data-setting="disable-hal"')
expect(hidden).toContain('data-setting="fast-charge"')
expect(hidden).toContain('data-setting="aggressive"')
expect(hidden).toContain('data-setting="disable-panic"')
thermal.hal = true; thermal.mode = 'static'
const shown = await renderThermal()
expect(shown).toContain('data-setting="disable-hal"')
expect(shown).not.toContain('data-setting="fast-charge"')
```
`ModeZoneSettingsView.test.js`:
```js
thermal.zone = '1'; thermal.mode = 'automatic'; thermal.policyOptions = ['stepwise', 'userspace']
const hidden = await renderModeZone()
expect(hidden).toContain('modeAutomatic'); expect(hidden).toContain('zoneKill'); expect(hidden).toContain('zoneSpoof')
expect(hidden).not.toContain('data-setting="thermal-policy"')
thermal.zone = '0'; thermal.currentPolicy = 'userspace'
const shown = await renderModeZone()
expect(shown).toContain('data-setting="thermal-policy"')
expect(shown).toContain('stepwise'); expect(shown).toContain('userspace')
```
Router tests: resolve `/settings/thermal` to name `ThermalSettings`, `/settings/mode-zone` to `ModeZoneSettings`.
Run new tests → expected FAIL (views/routes missing).

- [x] **Step 2: Implement both views and routes; run tests**

Create the views and add routes. Run:
`npm test -- --run src/views/ThermalSettingsView.test.js src/views/ModeZoneSettingsView.test.js src/router/index.test.js`
Expected: PASS.

---

### Task 7: Appearance, Language, and Developer subpages

**Files:**
- Create: `src/webui/src/views/AppearanceSettingsView.vue`, `AppearanceSettingsView.test.js`
- Create: `src/webui/src/views/LanguageSettingsView.vue`, `LanguageSettingsView.test.js`
- Create: `src/webui/src/views/DeveloperSettingsView.vue`, `DeveloperSettingsView.test.js`
- Modify: `src/webui/src/router/index.js`, `src/webui/src/router/index.test.js`

**Interfaces:**
- Consumes: Task 1 primitives/icons; Task 3 `androidIntents.openUrl`, `GITHUB_URL`, `TELEGRAM_URL`; `InfoDialog` not needed except existing; `usePreferencesStore`; `useThermalStore` (for version if shown, optional).
- Produces:
  - Routes `/settings/appearance` (`AppearanceSettings`), `/settings/language` (`LanguageSettings`), `/settings/developer` (`DeveloperSettings`).
  - `AppearanceSettingsView.vue`: LiteMode-style page with back to `/settings`, h1 `setSectionAppearance`, padded scroll:
    - Banner visual `<img :src="preferences.bannerSrc" alt="" @error="recoverBanner" class="w-full aspect-video object-cover rounded-3xl -mx-1.5">` (wrap to preserve width; use exact visual card styling consistent with Encore).
    - Hidden file input `accept="image/*,.ico"`, Change Banner button (Ripple/button with text `setBannerChange`) triggering input click; `@change="chooseBanner"` calls `preferences.saveBanner(file)` and clears input value; Reset button `v-if="preferences.bannerIsCustom"` calls `preferences.resetBanner()` with `setBannerReset`; helper text `setBannerFormats`. `recoverBanner` copied from old SettingsView.
    - Toggle cards `bg-primary-container rounded-3xl p-5 -mx-1.5`:
      - `data-setting="monet"` `setMonet` title + `setMonetDesc`, ToggleSwitch model `preferences.monetEnabled`, handler `preferences.setMonetEnabled(value); toast(t(value ? 'toastMonetOn' : 'toastMonetOff'))`.
      - `data-setting="blur"` `setBlur` + `setBlurDesc`, ToggleSwitch model `preferences.blurMode !== 'off'`, handler `preferences.setBlurMode(value ? 'gaussian' : 'off')`.
      - Blur mode block `v-if="preferences.blurMode !== 'off'"` `data-setting="blur-mode"` with label `setBlurMode` and RadioButtons name `blur-mode` values `gaussian`/`progressive` labels `blurGaussian`/`blurProgressive`, model `preferences.blurMode`, selecting calls `preferences.setBlurMode`.
      - `data-setting="fullscreen"` `setFullscreen` + `setFullscreenDesc`, ToggleSwitch model `preferences.fullscreen`, update `preferences.setFullscreen`.
  - `LanguageSettingsView.vue`: LanguageSelection-style: back to `/settings` + title `setLang`, scroll with four options `[ { value: 'en', label: 'English' }, { value: 'id', label: 'Bahasa Indonesia' }, { value: 'ja', label: '日本語' }, { value: 'jv', label: 'Basa Jawa' } ]`, each wrapper `px-4 py-3.5 cursor-pointer` with RadioButton name `language` model `preferences.language`, update calls `preferences.setLanguage(value)`. No system option.
  - `DeveloperSettingsView.vue`: back to `/settings` + title `setSectionDev`; profile block with avatar `assets/shit.jpg`, strong `@fuckyoustan`, text `devDescFull`; section heading `settingsLinks`; `.md3-list` rows (Ripple buttons with `data-external-url`): GitHub (`GITHUB_URL`) and Telegram (`TELEGRAM_URL`), leading icon circle (OpenInNew/Console), title `GitHub`/`Telegram`, trailing ChevronRight circle; click calls `openUrl(url)` and shows `toastFailed` toast on error.

- [x] **Step 1: Write failing view tests**

`AppearanceSettingsView.test.js`: SSR at `/settings/appearance`; assertions:
```js
preferences.bannerSrc = './assets/banner.jpg'; preferences.blurMode = 'off'; preferences.bannerIsCustom = false
const html = await renderAppearance()
expect(html).toContain('data-setting="monet"')
expect(html).toContain('data-setting="blur"')
expect(html).toContain('data-setting="fullscreen"')
expect(html).not.toContain('data-setting="blur-mode"')
expect(html).toContain('setBannerFormats')
expect(html).not.toContain('setBannerReset')
preferences.blurMode = 'gaussian'; preferences.bannerIsCustom = true
const shown = await renderAppearance()
expect(shown).toContain('data-setting="blur-mode"')
expect(shown).toContain('blurGaussian'); expect(shown).toContain('blurProgressive')
expect(shown).toContain('setBannerReset')
```
`LanguageSettingsView.test.js`: SSR at `/settings/language`, `preferences.language = 'ja'`; assert all four labels appear, four `type="radio"` inputs, `value="ja"` checked, no `value="system"`.
`DeveloperSettingsView.test.js`: SSR at `/settings/developer`; assert `@fuckyoustan`, `assets/shit.jpg`, both `data-external-url` values (`https://github.com/fuckyoustan`, `tg://resolve?domain=EverythingAboutArchive`), labels `GitHub` and `Telegram`.
Router test: resolve all three paths to expected names. Run → expected FAIL.

- [x] **Step 2: Implement the three views and routes; run tests**

Create views/routes. Run:
`npm test -- --run src/views/AppearanceSettingsView.test.js src/views/LanguageSettingsView.test.js src/views/DeveloperSettingsView.test.js src/router/index.test.js`
Expected: PASS.

---

### Task 8: Settings hub with Save Log modal

**Files:**
- Modify: `src/webui/src/views/SettingsView.vue`, `SettingsView.test.js`

**Interfaces:**
- Consumes: Task 1 primitives/icons (`Feather`, `Tune`, `Star`, `Language`, `ContentSave`, `Console`, `ChevronRight`), Task 3 `SaveLogModal`; existing stores; RouterLink; scroll retention.
- Produces: Encore Settings hub:
  - Page `.page h-full flex flex-col overflow-hidden bg-surface`; sticky header `sticky top-0 z-10 bg-background` > `max-w-3xl mx-auto p-5 pb-3` h1 `text-xl font-semibold` `navSettings`; scroll `scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll` with save/restore like Apps; content `max-w-3xl mx-auto p-5 py-1`.
  - Section headings `px-4 py-2 mb-1 text-sm font-medium text-on-surface-variant`; `space-y-1.5 mb-4` groups with `div.md3-list` per item, Ripple/link `.md3-list-item` and inner `flex items-center justify-between px-5 py-4`: leading `w-10 h-10 rounded-full bg-primary-container` + `w-5 h-5 text-on-primary-container` icon, title `text-sm font-medium`, description `text-xs text-on-surface-variant mt-1 line-clamp-2`, trailing `w-7 h-7 rounded-full bg-surface-dim` ChevronRight.
  - Preferences section (`asSectionPref`): Thermal Tweaks (`settingsThermalTitle`/`settingsThermalDesc`, Feather, `/settings/thermal`), Mode & Zone (`settingsModeZoneTitle`/`settingsModeZoneDesc`, Tune, `/settings/mode-zone`), Appearance (`setSectionAppearance`/`settingsAppearanceDesc`, Star, `/settings/appearance`), Language (`setLang`/`settingsLanguageDesc`, Language, `/settings/language`).
  - Others section (`settingsSectionOthers`): Save Log (`saveLogTitle`/`saveLogDesc`, ContentSave, `button` or link-like Ripple with `data-action="save-log"` opening modal), Developer (`setSectionDev`/`settingsDeveloperDesc`, Console, `/settings/developer`).
  - `<SaveLogModal :open="saveLogOpen" @close="saveLogOpen = false" />`.
  - Hrefs use RouterLink for navigation items, button for Save Log. Native focusable elements preserve keyboard access.

- [x] **Step 1: Rewrite SettingsView tests for hub (RED)**

`SettingsView.test.js` should assert (SSR at `/settings`, i18n real en catalog or key mapping):
```js
expect(html).toContain('href="/settings/thermal"')
expect(html).toContain('href="/settings/mode-zone"')
expect(html).toContain('href="/settings/appearance"')
expect(html).toContain('href="/settings/language"')
expect(html).toContain('href="/settings/developer"')
expect(html).toContain('data-action="save-log"')
expect(html).toContain('md3-list')
expect(html).toContain('bg-primary-container')
```
(These hrefs are what `createMemoryHistory()` renders in SSR tests; with the real hash history at runtime they become `#/...`.)
Also ensure it does NOT include old inline controls like `data-setting="blur"`/`monet` on the hub (no duplicate Settings form). Keep the catalog translation test only if moved here (mode/zone catalog coverage belongs to Thermal/ModeZone tests in Task 6). Run → expected FAIL (old SettingsView markup).

- [x] **Step 2: Implement Settings hub**

Rewrite SettingsView using store/composable from Task 3 for Save Log modal, RouterLinks/icons/classes above, and scroll retention. Remove old local config functions from this view that now live in subpages. Run:
`npm test -- --run src/views/SettingsView.test.js` → PASS.

- [x] **Step 3: Run full suite**

Run: `npm test -- --run` → expected all current tests pass.

---

### Task 9: Locales, legacy cleanup, and final acceptance

**Files:**
- Modify: `src/webui/public/assets/lang/en.json`, `id.json`, `ja.json`, `jv.json`
- Create: `src/webui/src/i18n/catalog.test.js`
- Delete after grep confirms unused: `src/webui/src/components/PageHeader.vue`, `PreferenceRow.vue`, `SelectControl.vue`, `SwitchControl.vue`
- Modify docs/ledger if used.

**Interfaces:**
- Consumes: all new keys referenced in Tasks 3-8:
  - `settingsThermalTitle`, `settingsThermalDesc`, `settingsThermalNote`
  - `settingsModeZoneTitle`, `settingsModeZoneDesc`
  - `settingsAppearanceDesc`
  - `settingsLanguageDesc`
  - `settingsDeveloperDesc`, `settingsLinks`, `settingsSectionOthers`
  - `asLaunchApp`, `asAppInfo`, `asMoreActions`
  - `saveLogExporting`, `saveLogSuccess`, `btnClose`
- Produces: all four catalogs with identical flattened key set, all pre-existing key values unchanged, new keys translated naturally in English, Indonesian, Japanese, and Javanese.

- [x] **Step 1: Write failing catalog parity test**

Create `src/webui/src/i18n/catalog.test.js`:
```js
import en from '../../public/assets/lang/en.json'
// import id, ja, jv
function flatten(value, prefix = '') { /* recursively flatten objects to dot keys */ }
it('keeps identical keys in all locale catalogs', () => {
  const keys = Object.keys(flatten(en)).sort()
  for (const catalog of [id, ja, jv]) {
    expect(Object.keys(flatten(catalog)).sort()).toEqual(keys)
    for (const value of Object.values(flatten(catalog))) expect(String(value).trim().length).toBeGreaterThan(0)
  }
})
it('provides every new Encore parity UI key', () => {
  for (const catalog of [en, id, ja, jv]) {
    for (const key of ['settingsThermalTitle', 'settingsThermalDesc', 'settingsThermalNote', 'settingsModeZoneTitle', 'settingsModeZoneDesc', 'settingsAppearanceDesc', 'settingsLanguageDesc', 'settingsDeveloperDesc', 'settingsLinks', 'settingsSectionOthers', 'asLaunchApp', 'asAppInfo', 'asMoreActions', 'saveLogExporting', 'saveLogSuccess', 'btnClose']) {
      expect(catalog[key]).toBeTruthy()
    }
  }
})
```
Run: `npm test -- --run src/i18n/catalog.test.js` → expected FAIL (missing keys).

- [x] **Step 2: Add translations to all four catalogs**

Add the keys with natural translations:
- en: `Thermal Tweaks`, `Disable aggressive tweaks that may heat the device`, `Changes apply immediately. Some tweaks only appear when supported by your device.`, `Mode & Zone`, `Choose operation mode, thermal zone, and policy`, `Customize banner, colors, blur, and full screen`, `Choose the app language`, `Developer profile and links`, `Links`, `Others`, `Launch app`, `App info`, `More actions`, `Exporting log…`, `Log saved to Downloads`, `Close`.
- id/ja/jv: equivalent natural translations (check existing catalog style/tone; do not alter existing values). Use UTF-8 and verify bytes.

Run catalog test → PASS.

- [x] **Step 3: Remove obsolete components after usage check**

Run grep for `PageHeader`, `PreferenceRow`, `SelectControl`, `SwitchControl` across `src/webui/src`; expected no imports/usages. Delete those four files if unused. Confirm `InfoDialog`, `Modal`, `ToggleSwitch`, `RadioButton`, etc. remain.

- [x] **Step 4: Run full test suite and production build**

Run from `src/webui`:
- `npm test -- --run` → expected all test files pass (count increases from 53; no failures).
- `npm run build` → expected success; only host-owned `/internal/insets.css` and `/internal/colors.css` warnings.
- Assert `dist/index.html` is the only `index.html`, hashed JS/CSS/font assets linked relative exist, all four locale JSON files and brand images (`banner.jpg`, `shit.jpg`) are present.

- [x] **Step 5: Contract and locale integrity checks**

- UTF-8 Node comparison (not PowerShell parsing) of pre-existing values in each locale file against git base `3542a547c901a845b5fe0831ab5552fa94125c07`/current branch HEAD before changes; all common keys' values must equal original.
- `git diff --exit-code HEAD -- src/rust src/service.sh src/customize.sh src/module.prop .github/workflows/build.yml` → no diff.
- `git diff --check` → clean.
- Confirm branch `lickt-test-v2`; no push.
- Final self-review against spec acceptance criteria; update plan checkboxes and any ledger.

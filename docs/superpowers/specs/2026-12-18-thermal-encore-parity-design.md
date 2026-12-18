# Licking Thermal WebUI — Encore Parity Redesign

Date: 2026-12-18
Status: Proposed — awaiting user approval
Branch: `lickt-test-v2`

## Intent

Make the Licking Thermal WebUI look and behave like Encore Tweak's WebUI: the same page archetypes, typography, Material You color roles, navigation bar/rail, page transitions, list/ripple/toggle/radio/modal components, and split settings flow. Every existing Thermal capability and integration must keep working with the same files, keys, and bridge calls.

The current Vue migration is functionally complete but visually differs from Encore: it uses generic cards, text-glyph navigation, a single long Settings form, native selects, and a fade transition. This redesign ports Encore's presentation layer on top of the existing Vue architecture rather than adding Encore product features.

## Why this approach

- The user explicitly chose full structural parity, not just a color/typography reskin.
- Encore's quality comes from consistent page archetypes reused across screens (top-level list/tab page, hub page, detail page, big-title toggle/radio subpage), not only from Tailwind tokens.
- Retaining the existing services/stores preserves the Thermal contract while changing how users reach and manipulate settings.

## Approaches considered

1. **Port Encore's presentation layer and page archetypes (chosen).**
   Port the visual foundation, shared components, shell/navigation, transitions, and split the Settings form into an Encore-style hub plus focused subpages. Keep Thermal's features and services, expressed through the closest Encore pattern.
   - Pros: closest to "sama persis seperti encore" in navigation and flow, not only visuals; reusable primitives prevent drift.
   - Costs: restructures Settings routes/tests, adds icon/font assets and new components, requires porting several Encore interaction details (ripple, focus/scroll retention, page transitions, modal states).
2. **Reskin current pages only.**
   Keep the current four views and single Settings form; port colors, fonts, card/list styles, nav icons, and ToggleSwitch only.
   - Pros: smallest change; few route/test changes.
   - Costs: Settings still looks like a form page, not Encore; misses the split flow and subpage archetypes the user asked to match.
3. **Adapt Encore's UI project wholesale.**
   Drop in Encore's WebUI/settings structure and prune unsupported features.
   - Pros: fastest visual parity.
   - Costs: high risk of dead or misleading Encore-only features (Lite Mode, Disable Tweaks, profiles, etc.) and accidental breakage of Thermal's bridge and persistence contracts.

## Goals

- Match Encore's visible structure: labeled bottom navigation on phones, left rail on `md+`, `max-w-3xl` content column, `Google Sans Flex` typography, Material You host tokens with fallbacks, and Encore's page-open/page-close transitions.
- Port Encore's visual/interaction primitives: ripple, ToggleSwitch, RadioButton, DropdownMenu/MenuItem, Modal, LoadingSpinner, and the SVG icon style.
- Restructure Settings into an Encore-style hub with focused subpages for Thermal Tweaks, Mode & Zone, Appearance, Language, and Developer/Links. Running Save Log uses an Encore-style modal from the hub (and Home).
- Bring Home, Apps, and App Settings in line with Encore's `Home.vue`, `Games.vue`, and `GameSettings.vue` structure, spacing, and component patterns.
- Preserve every existing Thermal capability, translation key, persisted key, file format, bridge call, banner rule, and host CSS integration.

## Non-goals

- Do not add Encore-only features (Lite Mode, Disable Tweaks profiles, Encore config sync, app launcher lists unrelated to Thermal, etc.).
- Do not change Rust/daemon code, `service.sh`, `customize.sh`, `module.prop`, the KSU/APatch bridge API, or CI packaging semantics.
- Do not change locale codes (`en`, `id`, `ja`, `jv`) or remove existing translations.
- Do not switch away from Vue/Vite/Pinia/Vue Router/Vue I18n/Tailwind v4.
- Do not change immediate-save semantics to Encore's delayed debounce; preserve Thermal's existing save/rollback behavior and toasts.

## Constraints and contracts to preserve

- Runtime paths: `/data/adb/modules/LickingT/thermal.conf`, `CurrentState`, `zpolicy`, `LickT.log`, `AppConfigs.txt`, `PornArchive/PornCategories.txt`.
- App config format `pkg:agg:policy:zone:aggHal` and merge/preservation rules already fixed on this branch.
- localStorage keys: `licking_lang`, `licking_monet`, `licking_blur`, `licking_fullscreen`, `licking_fastcharge_support`; existing banner keys in `bannerRepository`/preferences.
- Banner rules: max 5 MiB, chunked 90,000-character writes, fallback banner, reset behavior, errors surfaced as toasts.
- Bridge contract in `ksuBridge.js`; new Android intent helpers wrap `exec` only and must validate package names before shell use.
- Vue Router uses hash history and bundle assets stay relative (`base: './'`). Host-owned `/internal/insets.css` and `/internal/colors.css` links stay in `index.html`.
- Generated package contains one `index.html`; all linked assets resolve within the bundle or to those host-owned CSS paths.
- Known settings visibility conditions:
  - `disable-hal` (`aggHal`) only when `hal` is true.
  - `fast-charge` only when `fastChargeSupported && mode === 'automatic'`.
  - global thermal policy only when `zone !== '1'`.
  - per-app policy only when app `zone !== '1'`; per-app dependent controls disabled when `!isCustomized`.
- No push during this round until the user explicitly asks.

## Design foundation (ported from Encore)

### Styling

- Replace the custom `main.css` look with an Encore-derived foundation in `src/webui/src/assets/`:
  - Tailwind v4 entry and `@theme` with Encore's complete Material You color-role tokens, each falling back to the host variables and bundled dark-theme fallbacks.
  - Global skeleton rules: hidden overflow on `html/body`, `100dvh` shell, safe-area top inset, body typography, `.page` sizing, `.main-content` rail offset at `md+`.
  - Utilities copied from Encore: `.scrollbar-hidden`, `.pb-safe-nav` driven by `--nav-height`, `.md3-list`, `.md3-list-item`, `.single-card-item`, `.copy-protected`, `.allow-copy`, page transition classes, and ripple styles.
  - `Google Sans Flex` loaded locally via `@font-face` using the subset woff2 files from Encore, stored under `src/webui/src/assets/fonts/` so Vite fingerprints them and keeps URLs relative.
- Keep existing brand imagery (`public/assets/banner.jpg`, `public/assets/shit.jpg`); do not ship Encore mascots or illustrations. Frozen/status artwork in the Home status card uses the existing Licking Thermal avatar asset.
- Keep host CSS links in `index.html`. Update `meta theme-color` if the fallback background token changes.

### Shared components

Port Encore-style components under `src/webui/src/components/`:

- `Ripple.vue`: pointer ripple and hover overlay; supports rendering as link/button or wrapping slot content, keyboard activation, and disabled state. Interactive rows remain real `RouterLink`/`button` elements where possible so keyboard and semantics are preserved.
- `ToggleSwitch.vue`: Encore track/thumb/check styling, label association, disabled appearance. Replaces `SwitchControl.vue`.
- `RadioButton.vue`: Encore radio input/visuals with label and disabled support.
- `Modal.vue`: Encore overlay/panel/header/footer transitions and slots, with dialog semantics.
- `DropdownMenu.vue` + `MenuItem.vue`: Encore menu trigger/backdrop/animation used by App Settings.
- `LoadingSpinner.vue`: Encore spinner.
- `icons/`: inline SVG Vue components in Encore's 24×24 `currentColor` style, with `size` and optional active variants. Port the needed Encore icons (Home, Games, Settings, Search, Close, ChevronRight, ArrowLeft, DotsVertical, OpenInNew, InformationOutline, Candy, Feather, NoEntry, CheckCircle, Error, Star, Android, Chipset, Console/StarlyGear as applicable) and add matching simple icons for Palette, Language, Code/Terminal, and Download/Save where Encore has no direct equivalent.
- Retain `InfoDialog.vue` API and test hooks (`.info-dialog-overlay`, `role="dialog"`, `aria-modal="true"`), restyled to match Encore's Modal look. Add a reusable small info-icon button pattern for opening it.
- Replace `PageHeader.vue`, `PreferenceRow.vue`, `SelectControl.vue`, and `SwitchControl.vue` usages with the ported patterns; remove the obsolete components once unused.

### Shell, navigation, transitions, scroll

- `App.vue`/`AppShell.vue`: Encore root skeleton (`id="app"`, full-height flex column, hidden overflow, background/on-background, `copy-protected` with `allow-copy` on selectable values). Keep the startup load gate (`thermal.load` + `preferences.load`, 5-second failsafe) and style its scrim as a simple centered spinner on background.
- `AppNavigation.vue`: port Encore's `Navigation.vue`: labeled 3-tab bar fixed at the bottom on phones and a fixed left rail (`5.75rem`, centered items) on `md+`; active pill/icon fill state; SVG Home/Games/Settings icons; safe-area inline padding; `ResizeObserver` updates `--nav-height` (with desktop reset) so `.pb-safe-nav` works. Keep the existing navigation aria-label and i18n labels.
- Page transitions: port Encore's `App.vue` route watcher and `<Transition>`/`<KeepAlive>` scheme. Top-level routes (`/`, `/apps`, `/settings`) switch without animation; navigating from a top-level route to a child uses `page-open`; navigating from a child to its parent uses `page-close`; unrelated routes swap without directional animation. Cache views by route path.
- Scroll retention: port Encore's save-on-leave/restore-on-activate behavior for Apps and Settings hub, plus pre-focus `scrollIntoView` scroll capture. Subpages start at top.

## Routes and pages

### Route map

| Path | View | Encore archetype |
| --- | --- | --- |
| `/` | `HomeView` | `Home.vue` |
| `/apps` | `AppsView` | `Games.vue` |
| `/apps/:packageName` | `AppSettingsView` | `GameSettings.vue` |
| `/settings` | `SettingsView` (hub) | `Settings.vue` |
| `/settings/thermal` | `ThermalSettingsView` | `LiteMode.vue` (big-title toggle page) |
| `/settings/mode-zone` | `ModeZoneSettingsView` | `LanguageSelection.vue` (back/title + radio list) |
| `/settings/appearance` | `AppearanceSettingsView` | `LiteMode.vue` (big-title page + radio list) |
| `/settings/language` | `LanguageSettingsView` | `LanguageSelection.vue` |
| `/settings/developer` | `DeveloperSettingsView` | back/title page + Settings-style link list |
| unknown | redirect `/` | existing behavior |

All routes keep hash history. Existing path names `/`, `/apps`, `/apps/:packageName`, `/settings` stay valid. Child transitions use depth relative to `/`, `/apps`, and `/settings`; `/apps/:packageName` and `/settings/*` are children for transition purposes.

### Home (`/`)

Port `Home.vue` layout:

- Sticky background header (`max-w-3xl`, `p-5 pb-3`) with title and scrolling content area using `pb-safe-nav`.
- Status card: `bg-secondary-container`, brand avatar at Encore's size on one side, localized status (`statusActive` / `statusBalanced` / `statusDisabled`) and PID text on the other; keep `data-home-status` hook for Thermal status.
- Banner: full-width rounded image card using `preferences.bannerSrc` (custom banner feature), with a graceful fallback path.
- Device info card: `bg-surface-container`, rows with Encore's icon-left/title/value layout for Model, Android version, Chipset, Kernel, and Licking Thermal version; values use `allow-copy`. Values come from the existing thermal store (Unknown fallbacks).
- Two full-width Ripple action cards matching Encore's Support/Learn cards:
  - Support: external Telegram link used today (`https://t.me/EverythingAboutArchive/221`).
  - Save Log: opens the shared Save Log modal (same operation previously on Home).
- No fake Learn/community links; keep only real destinations.

### Apps (`/apps`)

Port `Games.vue` closely:

- Header title (`navApps`) and Encore pill search field with Search/Close icons, clear button and existing accessible label/placeholder.
- Scroll list with Encore `.md3-list` grouping (`single-card-item` when one result), Ripple rows, circular 48px app icon with existing icon fallback handling, app name, package secondary line when different from label, enabled-only primary badge, and trailing surface-dim chevron circle.
- Preserve loading spinner, error message, empty state with clear-search action, enabled-first ordering, and scroll retention.
- Rows navigate to `/apps/:packageName` using RouterLink semantics.

### App Settings (`/apps/:packageName`)

Port `GameSettings.vue` structure:

- Header: back arrow + title (`gameSettings`) + trailing DotsVertical dropdown with "Launch app" and "App info". New `androidIntents.js` service wraps `exec` with Encore's package validation and exact intents (`monkey` launch, `am start` app details); failures show `toastFailed` toast and never run unvalidated package names.
- App identity row: circular icon + app name + package (`allow-copy`).
- Enable Tweaks row: Candy icon + ToggleSwitch using existing `enabled` save/rollback and toasts.
- Divider and Preferences heading matching Encore, dimmed (`opacity-50`) when custom config is off.
- Preference rows in Encore GameSettings style (icon, title, description, control, info icon where the row has help content):
  - Custom Config toggle (description `asCustomConfigDesc`).
  - Aggressive Mode toggle with info (`aggressive`), dependent controls disabled when not customized.
  - Disable Thermal HAL toggle with info (`disableHal`), visible only when `agg` is true.
  - Thermal Zone: RadioButton group (Kill Thermal Zone / Spoof to 30°C), keeping `data-setting="thermal-zone"` and `data-zone`. Disabled when not customized.
  - Thermal Policy: RadioButton group from `thermal.policyOptions` (fallback `['stepwise']`), visible only when zone !== `'1'`, with info (`zonePolicy`), disabled when not customized. Keep `data-setting="thermal-policy"`.
- Keep `data-custom-disabled` on dependent controls container and existing save/rollback semantics from the apps store. Keep `InfoDialog` for help modals.
- Selecting a radio option while disabled cannot fire; pending/failed saves retain the current value and show the same failure toast.

### Settings hub (`/settings`)

Port `Settings.vue` hub exactly in structure:

- Sticky header with title and scroll with `pb-safe-nav`; scroll position saved/restored.
- Sections with `px-4 py-2 mb-1 text-sm font-medium text-on-surface-variant` headings and separated `.md3-list` groups.
- **Preferences** items (leading primary-container icon circle, title, 2-line description, trailing chevron circle):
  - Thermal Tweaks → `/settings/thermal`: HAL, panic, fast-charge toggles.
  - Mode & Zone → `/settings/mode-zone`: operation mode, thermal zone, policy.
  - Appearance → `/settings/appearance`: banner, Monet, blur, fullscreen.
  - Language → `/settings/language`: app language.
- **Others**:
  - Save Log: Ripple action item that opens the shared Save Log modal.
  - Developer → `/settings/developer`: developer profile and links.
- New i18n keys for item titles/descriptions in all four locales; existing labels (`navSettings`, `setSection*`, etc.) are reused where suitable and not removed.

### Shared Save Log modal

- `SaveLogModal.vue` uses the ported `Modal` (`closeOnOutsideClick=false`, dialog semantics) and the thermal store's `saveLog()`.
- Opening starts the existing copy operation and shows three states modeled on Encore: loading (spinner + exporting label), success (check icon + success label + destination path `/sdcard/Download/LickT.log` in a pill), error (error icon + message). Loading hides actions; success/error show a single close/OK action as appropriate. Closing resets the state; re-opening runs again.
- Error message keeps the repository's message (`Log file not found` or shell error); show the translated failure prefix plus detail.
- No toast-only behavior remains for Save Log on Home/hub; the modal is the feedback surface.

### Thermal Tweaks (`/settings/thermal`)

Big-title (`LiteMode.vue`) pattern:

- Back-only header and `h1` `text-4xl` title.
- Toggle cards (`bg-primary-container rounded-3xl p-5 -mx-1.5`, title `text-base font-medium text-on-primary-container`, ToggleSwitch) with info-icon triggers where help content exists:
  - Aggressive Mode → `thermal.hal`; writes `HAL` via `thermal.setConfig`.
  - Disable Thermal HAL → `thermal.aggHal`; visible only when `hal` is true. Preserve `data-setting="disable-hal"`.
  - Disable Kernel Panic → `thermal.disablePanic`; calls `thermal.setPanicDisabled`.
  - Fast Charge → `thermal.charge`; visible only when `fastChargeSupported && mode === 'automatic'`; preserve `data-setting="fast-charge"`.
- Each change uses the existing immediate save, toast success, and toast failure behavior. No optimistic flip before the write succeeds (current store semantics).
- Info icons open the same `infoModals` content in `InfoDialog`.
- Bottom Encore-style info icon + brief paragraph (new key `settingsThermalNote` explaining changes apply immediately and may depend on device support).

### Mode & Zone (`/settings/mode-zone`)

Radio-list pattern like `LanguageSelection.vue`:

- Header with back arrow + title (`text-xl font-semibold`), scrollable content `px-5`.
- Groups with a small heading and info-icon button:
  - Operation Mode: Automatic (By App) and Static (Always On), using existing `modeAutomatic`/`modeStatic`; selection calls `thermal.setMode`, toast success/failure.
  - Thermal Zone: Kill Thermal Zone (`1`) and Spoof to 30°C (`0`), using `zoneKill`/`zoneSpoof`; selection calls `thermal.setConfig('ZONE', zone, 'zone')`.
  - Thermal Policy: visible only when `thermal.zone !== '1'`; RadioButton options from `thermal.policyOptions`; selection calls `thermal.setZonePolicy(thermal.zone, policy)` with `toastPolicyUpdated` / failure semantics. Keep `data-setting="thermal-policy"`.
- Selected radio state is driven by store values, which only change after a successful save.

### Appearance (`/settings/appearance`)

Big-title (`LiteMode.vue`) page combining existing Appearance + Fullscreen controls:

- Back-only header, `h1` title (`setSectionAppearance` or new `settingsAppearance`), scrollable `px-5`.
- Banner preview using `preferences.bannerSrc`, rounded Encore-style visual card. Below it: Change Banner action (triggering hidden file input, existing accepted formats/limit and `preferences.saveBanner`) and Reset action only when `bannerIsCustom` (`preferences.resetBanner`), plus `setBannerFormats` helper text. Keep `recoverBanner` fallback behavior on image error.
- Toggle cards (`bg-primary-container rounded-3xl`):
  - Monet Colors (`preferences.monetEnabled`, `preferences.setMonetEnabled`, same toast keys).
  - Blur Effect (`preferences.blurMode !== 'off'`; enabling uses `gaussian`, disabling uses `off`; toggling persists via `preferences.setBlurMode`). Under it, when blur is on, a Blur Mode radio list (Gaussian / Progressive, existing `blurGaussian`/`blurProgressive`) in the LanguageSelection style; selecting calls `preferences.setBlurMode`.
  - Fullscreen (`preferences.fullscreen`, `preferences.setFullscreen`), with the existing unsupported-toast fallback.
- Short card descriptions use existing `setMonetDesc`/`setBlurDesc`/`setFullscreenDesc` in on-primary-container secondary text. Bottom info paragraph optional using existing helper copy; no new fake settings.

### Language (`/settings/language`)

Port `LanguageSelection.vue` closely:

- Header back arrow + `setLang` title; list of four RadioButton rows in current order: English, Bahasa Indonesia, 日本語, Basa Jawa.
- Selecting calls `preferences.setLanguage(code)`; async locale load updates the visible catalog and persists `licking_lang`. Current selected code comes from `preferences.language`. No "Follow system" option because locale loading and store validation only support the four explicit languages.

### Developer (`/settings/developer`)

- Header back arrow + `setSectionDev` title; content uses Encore spacing/type.
- Profile block with circular `assets/shit.jpg` avatar, `@fuckyoustan`, and `devDescFull`.
- "Links" section using `.md3-list` Ripple rows with leading primary-container icon circle, title, URL secondary text, trailing chevron:
  - GitHub → `https://github.com/fuckyoustan`
  - Telegram → `tg://resolve?domain=EverythingAboutArchive`
- Links open through a new `androidIntents.js` helper (`am start -a android.intent.action.VIEW -d '<escaped-url>'`, restricted to the two known URLs or an allowlist/explicit constant); failures toast `toastFailed`. Use icons consistent with Encore's `OpenInNew`/brand row style rather than large legacy buttons.

## State, services, and i18n

- Keep `ksuBridge.js`, `thermalRepository.js`, `appRepository.js`, `bannerRepository.js`, and all stores' existing public actions/state contracts. Existing service/store tests remain the regression guard.
- Add `androidIntents.js` for validated package launch/app-info and link opening; unit-test validation and exact shell commands.
- New i18n keys (thermals hub/subpages, download/save-log modal labels, link section, app action labels/toasts, brief notes) added to all four catalogs. Do not alter or remove existing values. Locale verification compares pre-existing values against the branch base using UTF-8-safe Node reads.
- New view components read/write only through existing stores/composables so save conditions and rollback behavior stay identical.

## Accessibility and interaction details

- Use real links/buttons for navigation and actions; Ripple is decorative. Preserve aria-labels for back, search clear, dropdown/menu trigger, info buttons, and dialog semantics.
- ToggleSwitch and RadioButton use native inputs with labels; disabled controls are non-interactive and visually dimmed.
- Dropdown closes on backdrop click/selection; Modal traps/returns focus where feasible and exposes `role="dialog"`/`aria-modal="true"`; InfoDialog keeps its existing hooks.
- Respect reduced motion for page transitions/ripples if already supported or add a small media query without altering timings for normal motion.
- Scrollable content keeps bottom padding equal to nav height on mobile and safe-area padding on desktop via `pb-safe-nav`.

## Verification

- Full test suite (`npm test -- --run`) passes; add/update tests for:
  - Router table including all new routes and parent/child transition classification helper.
  - Home: Encore structure hooks, status/PID/device info, banner, Support URL, Save Log action opens modal state.
  - Apps: search empty/clear, list grouping, enabled badge, navigation links, icon/fallback, scroll save/restore helper if extracted.
  - App Settings: identity, enable, custom/agg/conditional agg-HAL, radio zone/policy visibility and disabled states, launch/app-info menu + intent command, info modals.
  - Settings hub: section/item presence, links, Save Log action, modal loading/success/error states via mocked store.
  - Thermal Tweaks: exact conditional rows (`disable-hal`, `fast-charge`), toggles/info, save calls.
  - Mode & Zone: all options translated, policy visibility, store calls.
  - Appearance: banner preview/change/reset conditions, Monet/blur/blur-mode visibility, fullscreen call.
  - Language: exactly four languages, selection calls `setLanguage`.
  - Developer: profile text, exact GitHub/Telegram destinations and intent call.
  - Shared components: ToggleSwitch/RadioButton disabled and checked rendering, Modal/dialog hooks, DropdownMenu items.
  - Locale parity: same key sets across en/id/ja/jv and pre-existing string values preserved.
- `npm run build` passes with only host-owned `/internal/*.css` warnings; generated `dist` has one `index.html`, relative hashed JS/CSS/font assets that exist, four locale files, and brand images.
- Confirm `git diff` does not touch Rust/daemon/module.prop/CI packaging; branch stays `lickt-test-v2`; no push.

## Acceptance criteria

- On a phone-width viewport the app shows Encore's labeled bottom bar; at `md+` it shows the left rail; content uses Encore's centered column, font, colors, spacing, list treatments, and page transitions.
- Settings opens to an Encore-style hub; every former setting is reachable on a focused subpage and behaves as before (conditions, persistence, toasts, fullscreen fallback, banner rules).
- Home, Apps, and App Settings visually follow their Encore counterparts while showing only real Thermal data/actions.
- Save Log runs from Home and the hub and reports progress/success/error in an Encore-style modal.
- Existing KSU/APatch calls, config paths/format, app-config preservation, localStorage keys, locales, and banner behavior are unchanged.
- All tests and the production build pass; no push is made without a new explicit request.

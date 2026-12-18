# Licking Thermal Vue WebUI Redesign

## Intent

Rebuild the Licking Thermal WebUI as a Vue single page application whose visual structure follows Encore Tweak: a persistent responsive navigation shell, Material You colors, grouped settings, searchable app list, and routed detail pages. The audience is users managing Thermal behavior from a KernelSU/APatch WebUI. The redesign should make the existing controls easier to scan while keeping every Thermal integration and persisted setting working.

## Goals

- Replace the current single HTML document and imperative DOM-driven interface with Vue 3, Vite, Vue Router, Vue I18n, Pinia, and Tailwind CSS v4.
- Match Encore's responsive structure: labeled bottom navigation on phones; a left navigation rail and offset content on wide screens; centered content capped around 48rem; safe area and host inset handling.
- Keep all current Home, Apps, global Settings, and per-app configuration capabilities, reorganized into Encore-style routed pages.
- Preserve the existing KSU/APatch bridge behavior, shell command semantics, file paths, configuration formats, conditions, defaults, and localStorage keys.
- Keep the four existing locales (`en`, `id`, `ja`, `jv`) and the current banner artwork and custom banner flow.
- Build the Vue app in GitHub Actions and package its generated static files into the module ZIP at `webroot/`; do not commit generated bundles.

## Non-goals

- Changing Thermal daemon behavior, shell scripts, thermal policies, or module configuration contracts.
- Adding new Thermal features or changing the meaning/defaults of existing controls.
- Migrating or rewriting the Rust daemon.
- Publishing or pushing changes as part of this redesign.

## Anti-goals

- No control that previously persisted or called the bridge should become decorative or silently stop working.
- No changes to paths or formats for `thermal.conf`, `AppConfigs.txt`, `PornCategories.txt`, `CurrentState`, or `zpolicy`.
- No framework migration that requires a server-side router or network access at runtime.
- No replacement of KernelSU/APatch's dynamic color and inset styles with fixed-only colors or guessed safe-area values.

## Approaches considered

1. **Restyle current HTML/CSS/JS.** This keeps the existing architecture and has the smallest toolchain change, but does not provide the Vue routes/components the user selected and makes the Encore-like screen organization harder to maintain.
2. **Migrate to Vue with CI-generated bundle (chosen).** Keep Vue source under `src/webui`, compile with Vite in CI, and copy the output to the module staging `webroot` before ZIP creation. This gives routed pages and reusable components while ensuring each ZIP contains a fresh bundle without tracking generated output. The user selected this approach.
3. **Migrate to Vue and commit generated bundle.** This avoids changing CI but duplicates source and generated files in version control and permits them to drift. Not selected.

## Visual and navigation design

- Use Encore's Material You visual language: host-provided dynamic color variables with a dark plum fallback palette, rounded surface-container cards and grouped rows, clear primary/secondary text, and restrained transitions.
- Load KernelSU host styles `/internal/colors.css` and `/internal/insets.css`; retain support for `window-inset-*` values.
- Use a persistent three-destination navigation shell: Home, Apps, Settings. On narrow screens it is a labeled bottom bar; at 768px and wider it becomes a left rail. Detail routes keep the shell and expose a back action.
- Use static-safe hash routing so opening/reloading a detail URL does not require server-side history fallback from the WebUI host.
- Use independent scroll areas and preserve each top-level page's scroll position when switching routes.
- Keep the existing brand identity and banner image; use the existing custom banner preference and reset behavior.

### Route and page map

| Route | Content |
| --- | --- |
| `/#/` | Home: service state/PID, module and device information, banner, Save Log, Support |
| `/#/apps` | Installed third-party app search and enabled-first list |
| `/#/apps/:packageName` | App icon/name/package, enabled and custom override controls, conditional Aggressive/AggHal/zone/policy controls |
| `/#/settings` | Global Thermal controls, appearance, language/fullscreen, and developer actions grouped into sections |

Global settings remain on the Settings screen unless a standalone subpage materially improves the existing selection flow. Existing modal/info interactions can remain dialogs rather than being promoted to unrelated destinations.

## Feature and behavior preservation

### Bridge and device services

- Move the existing bridge wrappers behind Vue service modules, preserving callback cleanup and error behavior for `ksu.exec`, process spawning, fullscreen, edge-to-edge, toast, module info, package listing/details/icons, and optional bridge probes.
- Do not introduce browser-only substitutes that report successful writes. When a required host bridge is unavailable, expose a clear error state/toast and keep the UI usable for non-bridge preferences.
- Preserve shell command construction and all existing Thermal file paths. Keep status polling at five-second intervals and device/module information reads.

### Home

- Preserve the current daemon state mapping (`Horny`, `NotHorny`, and unknown/loading), service PID lookup, module version, model, Android release, chipset, and kernel display.
- Preserve Save Log copying `/data/adb/modules/LickingT/LickT.log` to `/sdcard/Download/LickT.log`, and Support external-link behavior.
- Preserve default banner, custom image validation (maximum 5 MiB and supported image types), bridge-backed write and reset behavior, backup location `/data/adb/licking_banner.*`, and localStorage fallback.

### Apps and per-app settings

- Preserve installed third-party package enumeration, UID lookup, package label/icon enrichment and fallback, enabled-first/name sorting, and search across app label and package ID.
- Preserve membership in `/data/adb/modules/LickingT/PornArchive/PornCategories.txt` and custom rows in `/data/adb/modules/LickingT/AppConfigs.txt` using exactly `package:agg:policy:zone:aggHal` with current boolean encoding and defaults.
- Preserve immediate persistence after app setting changes. AggHal remains conditional on Aggressive; custom controls remain disabled unless custom override is enabled; policy remains visible only for spoof zone (zone value other than `"1"`).

### Global Thermal settings

- Preserve `thermal.conf` keys and semantics: `MODE` (`automatic` maps to `auto`, or `static`), `HAL`, `AggHal`, `DISABLE_PANIC`, `ZONE`, and `Charge`.
- Preserve mode- and capability-dependent visibility, cached fast-charge support, global zone/policy behavior including thermal-zone policy writes and `zpolicy`, and the current panic-disable shell action.
- Preserve all existing info copy and confirmations attached to actions.

### Preferences and locale

- Preserve localStorage keys and behavior: `licking_lang`, `licking_fullscreen`, `licking_monet`, `licking_blur`, `licking_fastcharge_support`, and banner-related keys. Blur defaults off and supports Gaussian/progressive modes. Monet defaults and color behavior remain unchanged.
- Reuse the four existing translation JSON catalogs. Vue I18n may add keys needed for new labels, but existing user-facing strings should remain translated and unknown keys should fall back to English.
- Keep the splash/loading feedback and bridge error feedback in the new shell.

## Build and packaging

- Add a Vite project under `src/webui`; its `index.html` is the build entry. Source modules will live under `src/webui/src`.
- Put runtime static files needed by the WebUI in Vite's public assets (or import them as assets), including the existing locale JSON and bundled artwork. The generated webroot must retain paths expected by existing banner code and the host.
- Configure Vite for relative asset URLs and static output suitable for the KernelSU/APatch WebUI file server. Runtime references to host-owned `/internal/colors.css` and `/internal/insets.css` stay absolute.
- Update `.github/workflows/build.yml` to install the supported Node LTS version, run a locked dependency install and Vite production build, then copy the generated output into `$STAGE/webroot/` before creating the module ZIP. Preserve the existing root `banner.jpg` override behavior and Telegram upload conditions.
- Keep `src/webroot` as the current distributable/compatibility content only as needed during migration; the package must contain exactly one active entrypoint, with no stale legacy scripts loaded by the generated `index.html`.

## Constraints and decisions

- Work is on local branch `lickt-test-v2`, created from `lickt-test`; no push is authorized.
- The selected architecture is Vue full migration, and the selected artifact flow is CI build to staging.
- The runtime is a KernelSU/APatch WebView with a native `window.ksu` bridge and local module files. Browser development cannot fully exercise privileged operations.
- The project currently has no frontend package manifest or Node build step.
- Design-stage implementation details left to the builder: exact component boundaries, state/store organization, icon source, CSS organization, precise Node LTS pin, and how to keep the old static source files during transition. These choices must preserve the behavior and package contract above.

## Acceptance criteria

- The packaged ZIP serves the Vue app at its WebUI root with all JS/CSS/assets referenced locally and no server-side route fallback requirement.
- Home, Apps, app detail, and Settings provide the complete existing feature set, with mobile and wide-screen Encore-style navigation.
- Every persisted key, bridge entry point, Thermal file path, app config serialization, visibility condition, and destructive/action confirmation listed above remains compatible.
- The four locales, host dynamic colors, host insets, fullscreen, banner customization, and status refresh work in the packaged app.
- CI builds the frontend before staging and produces the same expected module ZIP layout and conditional Telegram upload behavior.

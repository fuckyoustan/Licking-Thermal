# Plan: Production WebUI restyle ke gaya PingPimp + push main

## Goal
Terapkan tampilan yang sudah disetujui (`pingpimp-banner-status.html`, palet ungu M3,
segmented rows, banner chip status/PID) ke WebUI produksi `src/webroot/`, lalu commit
`src/webroot/**` + 7 file Rust spam-log (sudah dimodifikasi) dan push ke `main`.

## Constraints (selalu dijaga)
- JANGAN ubah perilaku/ID/class yang dipakai `script.js` (1555 baris, tidak disentuh).
- Semua fitur production tetap hidup: banner upload/reset, Monet, blur, bahasa (i18n),
  fullscreen, search/app list, per-app settings overlay, info dialog, splash.
- Tag `html[data-monet=on]` monet override TETAP menang atas palet PingPimp.
- Auto light/dark via `prefers-color-scheme` (sesuai mockup). Tidak ada tombol tema.
- Status/PID di dalam banner (kiri/kanan atas), tanpa kartu terpisah.
- TIDAK ada dependency/aset baru: ikon tetap SVG sprite inline (tidak impor
  `pingpimp-symbols.woff2` dari ZIP PingPimp — brand asset tak berlisensi, dan
  sprite sudah ada). Ponytail: ganti ke font ikon bila kelak ada lisensi sah.
- `.superpowers/` tidak ikut commit.

## Files
- `src/webroot/assets/style.css` — rewrite desain (file ini).
- `src/webroot/index.html` — 2 edit kecil (banner chips wrapper + nav labels).
- `src/webroot/assets/script.js` — tanpa perubahan (verifikasi saja).

## Task 1: style.css — token palette PingPimp (M3 purple)
- `:root` dark (default): pp tokens dari mockup:
  `--pp-bg/--pp-surface/--pp-surface-high/--pp-surface-highest/--pp-text/--pp-muted/--pp-outline/--pp-primary/--pp-on-primary/--pp-primary-container/--pp-on-primary-container/--pp-secondary-container/--pp-on-secondary-container`.
- Petakan ke `--m-*` (nama lama dipertahankan agar HTML/JS tak berubah):
  surface→bg, surface-container→surface, surface-container-high→surface-high,
  surface-container-highest→surface-highest, on-surface→text, summary/muted,
  smalltitle→primary, secondary-variant→secondary-container,
  on-secondary-variant→on-secondary-container, switch-off→surface-highest,
  divider→outline. Radius: card 16, dialog 28, btn 100px; tambah `--m-inner:5px`,
  `--m-gap:2px`.
- `@media (prefers-color-scheme: light)` override pp tokens ke nilai light mockup
  (`--pp-bg:#f7f2fa` dst). Semua `--m-*` turut berubah otomatis.
- Blok `html[data-monet=on]` DIAMBIL MENYELURUH (spesifisitas lebih tinggi → menang).
- Tambah `--bar-h:64px` (perbaiki bug sticky mencari `var(--bar-h)` yang tak pernah
  didefinisikan), font Roboto-first, `:focus-visible` 3px primary,
  `prefers-reduced-motion` reset.

## Task 2: style.css — geometry komponen (markup mockup)
- `.m-card` → container segmented: bg transparent, flex column, `gap:2px`, margin
  0 16px 12px. Tile langsung: `.m-card > .m-pref/.m-state/.m-app-row`
  bg=surface, radius=5px; first/last radius luar 16px.
- `.m-pref-group` & `#blur-mode-group` (wrapper bersarang): satu tile bg surface,
  radius, child pref diberi hairline divider tipis.
- `.m-devcard` override jadi satu tile (bg surface radius 16).
- `.m-banner` → figure model mockup: img absolute inset-0; baru `.banner-indicators`
  grid 2 kolom gap 8 margin 12 (di HTML Task 3); `.banner-chip` scrim
  `rgb(20 18 24 / 90%)`, radius 999, 11px bold, warna teks state dipertahankan
  (inline/jS: primary/on-surface/error — kontras terjaga baik di scrim gelap).
- `.m-switch` → model mockup 48x48 hit area, track 47x28 di tengah (bg
  surface-highest + border outline; checked bg primary), thumb 15px off muted /
  20px on-primary; aktif 23px.
- `.m-dd` → pil 100px bg surface-high, value warna text, icon muted.
- `.m-searchbar` → pil 100px bg surface-high + border outline, min-height 52.
- `.m-smalltitle` → primary, 13px, w600, padding 16px 18px 10px.
- `.m-floatnav` → pil floating gaya pingpimp: bg surface-high, padding 8 gap 4,
  min-height 64; item row (icon+label), label hanya tampil saat `.active`;
  active = bg primary + on-primary.
- `.m-dialog` bg surface-high radius 28; `.m-textbtn`/`.m-btn` filled radius 20
  (secondary-container / primary).
- Sekali jalan: aturan lain (splash, blur, overlay, apphero, modal-rows, badge,
  dropdown menu, scrim) cukup token-swap tanpa restructure.

## Task 3: index.html (edit minimal)
- Bungkus kedua chip banner dalam `<div class="banner-indicators">` (persis mockup).
- Tiga tombol nav: ganti `<span class="sr-only" data-i18n=...>` menjadi
  `<span class="nav-text" data-i18n=...>` (label terlihat hanya di item aktif) —
  `applyTranslations()` tetap jalan karena atribut data-i18n sama.

## Task 4: script.js
- Nol perubahan. Verifikasi selector yang dipakai JS ada semua di CSS baru
  (grep old vs new).

## Task 5: verifikasi
- Serve `src/webroot` via server statis (port lokal), buka di browser.
- Cek 2 palet (force prefers-color-scheme), 3 tab, switch, dropdown, search,
  dialog, overlay, banner chips tidak saling tabrakan, poster 96 layout cases
  macam mockup, kontras pasangan warna representatif.
- `git diff --stat` scoped: `src/webroot/**` + 7 rust + plan doc.

## Task 6: commit + push
- Commit: webroot + 7 file Rust + plan doc, pesan jelas (mis. "UI: PingPimp-style
  restyle; log: consolidate spam logs").
- Push branch ke origin `main`. `.superpowers/` tetap untracked.

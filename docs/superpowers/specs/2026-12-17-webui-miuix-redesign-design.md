# Desain Rombak WebUI Licking Thermal dengan Miuix

## Intent

WebUI Licking Thermal perlu dirombak agar struktur dan pemakaian komponennya mengikuti dokumentasi Miuix terbaru untuk Compose Multiplatform WasmJS. Hasilnya harus terasa sebagai aplikasi Miuix yang konsisten, mudah dirawat, dan tetap menyediakan kontrol thermal yang sudah dimiliki WebUI sekarang.

## Tujuan

- Mengikuti pola resmi Miuix: `MiuixTheme`, `Scaffold`, top app bar, navigation bar, basic components, preference components, dan overlay components.
- Memecah UI yang saat ini terkonsentrasi di `App.kt` menjadi bagian yang memiliki tanggung jawab jelas.
- Mempertahankan fitur produk yang sudah ada:
  - dashboard status Licking Thermal dan informasi perangkat;
  - daftar aplikasi pihak ketiga dan konfigurasi per aplikasi;
  - konfigurasi global mode thermal, HAL, panic, fast charge, zona thermal, dan policy;
  - banner custom, reset banner, Monet, blur, fullscreen, dan empat bahasa `en`, `id`, `ja`, `jv`;
  - bridge KernelSU/APatch melalui `ksu.*` dan operasi file/module yang ada.
- Menjaga build WebUI melalui GitHub Actions dengan task WasmJS yang sudah digunakan.

## Non-goals

- Tidak mengubah format konfigurasi module, nama path Android, atau kontrak JavaScript bridge tanpa kebutuhan yang ditemukan saat implementasi.
- Tidak memindahkan UI ke `commonMain`; target tetap WebUI WasmJS.
- Tidak menambahkan sistem navigasi eksternal jika `Scaffold` dan state halaman lokal sudah cukup untuk tiga tujuan utama.
- Tidak mengubah fitur thermal menjadi simulasi atau data lokal palsu.

## Anti-goals

- Jangan mempertahankan pemanggilan API Miuix lama hanya karena layout saat ini sudah menggunakannya.
- Jangan menaruh operasi bridge, parsing shell, dan state presentasi baru di composable.
- Jangan membuat komponen custom yang menduplikasi komponen Miuix yang tersedia di Dokka.
- Jangan mengaktifkan blur secara default jika pengguna belum memilihnya.

## Batasan teknis

- Target: Compose Multiplatform WasmJS.
- Dependency Miuix memakai koordinat multiplatform tanpa suffix platform, seperti dokumentasi getting started. Versi proyek tetap `0.9.5-rc06` kecuali verifikasi dependency menunjukkan versi yang tersedia dan kompatibel harus dinaikkan.
- Modul yang dipakai: `miuix-ui`, `miuix-preference`, dan `miuix-icons-symbol`. Modul tambahan hanya ditambahkan jika komponen yang diperlukan memang digunakan dan tersedia untuk WasmJS.
- Semua `OverlayDialog`, `OverlayDropdownPreference`, dan popup Miuix harus dirender di bawah `Scaffold`.
- Build produksi dilakukan di CI dengan Java 21. Verifikasi lokal boleh dilakukan bila Java tersedia, tetapi CI adalah pemeriksaan build WasmJS utama.
- Runtime resmi hanya host KernelSU/APatch yang menyediakan `window.ksu`. Browser tanpa bridge tidak memakai data demo atau simulasi; UI menampilkan status host tidak tersedia dan menonaktifkan aksi perangkat secara aman.
- Target layout adalah WebView ponsel. Navigasi utama memakai `NavigationBar` bawah dan konten tersusun vertikal; layout desktop khusus tidak menjadi target.

## Pendekatan yang dipertimbangkan

### A. Rombak UI penuh di WasmJS dengan bridge tetap terpisah — dipilih

UI dipecah menjadi shell aplikasi, model/state, komponen bersama, layar Home, Apps, Settings, dan dialog. `Bridge.kt` serta `Web.kt` tetap menjadi lapisan perangkat dan JavaScript. Semua layar menggunakan komponen Miuix yang sesuai dengan API Dokka.

Kelebihan: memenuhi permintaan rombak keseluruhan, menjaga fitur perangkat, dan membatasi risiko pada lapisan UI. Kekurangan: perlu menyesuaikan banyak pemanggilan API dan state yang sekarang tersebar.

### B. Patch kompatibilitas API pada layout sekarang

Hanya mengganti pemanggilan API yang sudah berubah, terutama `TextField`, popup, dan preference.

Kelebihan: diff kecil dan risiko awal rendah. Kekurangan: struktur monolitik, tanggung jawab bercampur, dan inkonsistensi visual tetap ada. Tidak memenuhi tujuan rombak keseluruhan.

### C. Pindahkan seluruh UI ke `commonMain`

Model dan UI dibuat multiplatform, sedangkan bridge WasmJS menjadi implementasi platform.

Kelebihan: arsitektur paling siap untuk target tambahan. Kekurangan: memperbesar ruang perubahan, membutuhkan abstraksi platform baru, dan tidak diperlukan untuk WebUI WasmJS saat ini.

## Desain yang dipilih

### Struktur kode

Kode UI akan dipecah menjadi file-file berikut di `wasmJsMain/kotlin/lickt/`:

- `App.kt`: root app, theme, page selection, dan `Scaffold`.
- `AppState.kt`: state UI dan aksi tingkat aplikasi; tidak berisi markup layar.
- `UiComponents.kt`: `PrefCard`, info action, status row, loading/empty state, dan komponen kecil bersama.
- `HomeScreen.kt`: banner, status, device information, save log, dan links.
- `AppsScreen.kt`: search, list aplikasi, icon loading, dan row aplikasi.
- `AppSettingsDialog.kt`: konfigurasi per aplikasi dan dialog info.
- `SettingsScreen.kt`: konfigurasi global, appearance, banner, language, dan fullscreen.
- `Theme.kt`: pemetaan Monet/system theme ke `ThemeController` dan `MiuixTheme`.
- `Lang.kt`: katalog terjemahan yang sudah ada, dengan perbaikan encoding bila diperlukan.
- `Bridge.kt` dan `Web.kt`: tetap sebagai lapisan perangkat/JavaScript; hanya diperbaiki bila kontrak UI membutuhkan API yang jelas.

### Shell dan navigasi

Root memakai pola dokumentasi Miuix:

```text
MiuixTheme
└── Scaffold
    ├── TopAppBar
    ├── content: page content with nested scroll
    └── NavigationBar
        ├── Home
        ├── Apps
        └── Settings
```

`Scaffold` menjadi host semua overlay. Navigasi tetap memakai state halaman lokal supaya tidak menambah dependency navigasi dan tetap cocok dengan WebUI yang hanya memiliki tiga tujuan.

### Home

- Banner menggunakan `Card`/container Miuix dengan preview gambar dan fallback yang jelas.
- Status thermal ditampilkan sebagai `BasicComponent` atau card ringkas dengan label terjemahan dan PID.
- Informasi perangkat dikelompokkan dalam card dengan row konsisten.
- Aksi save log dan tautan dukungan menggunakan `BasicComponent` dengan icon symbol.
- Loading dan error/fallback memakai state UI yang konsisten, tanpa memblokir seluruh halaman.

### Apps

- Search menggunakan overload `TextField` atau `SearchBar` yang benar-benar tersedia pada versi Miuix yang dipakai; pilihan final ditentukan setelah signature Dokka dan compile CI diverifikasi.
- Daftar memakai `LazyColumn` dan `BasicComponent`.
- Icon aplikasi dimuat asinkron melalui bridge, dengan fallback inisial.
- Status enabled dan konfigurasi per aplikasi tetap terlihat dari row.
- Dialog konfigurasi memakai `OverlayDialog` di bawah `Scaffold`, dengan `SwitchPreference` dan `OverlayDropdownPreference` sesuai signature Miuix.

### Settings

Settings dikelompokkan memakai `SmallTitle` dan `Card`/preference rows:

1. Thermal configuration: HAL, AggHal, panic, fast charge, mode, zona, dan policy.
2. Appearance: banner custom/reset, Monet, blur dan mode blur.
3. General: bahasa dan fullscreen.

Informasi bantuan ditempatkan pada slot action yang benar-benar didukung komponen terkait. Setiap perubahan state tetap memanggil aksi bridge yang sesuai dan memberi feedback melalui toast yang sudah tersedia.

### Theme dan appearance

- `ThemeController` dibuat mengikuti mode system/light/dark serta Monet yang dipilih.
- Seed Monet diambil dari `/internal/colors.css` melalui bridge yang ada, dengan fallback warna aman.
- Tema mengikuti sistem; tidak ada pilihan manual Light/Dark. Monet adalah toggle terpisah dan tersimpan di localStorage.
- Blur adalah efek visual nyata yang opt-in dengan default OFF. Gaussian/progressive diterapkan pada background/banner dan permukaan overlay; card preference tetap opaque agar teks terbaca. Jika blur WasmJS tidak tersedia, gunakan permukaan opaque sebagai fallback.
- Fullscreen tetap memakai bridge `ksu.fullScreen` dengan fallback jika tidak didukung.
- CSS host hanya menangani ukuran halaman, loading shell, dan integrasi runtime; visual utama berasal dari Miuix.

### State dan bridge

UI state dipisahkan dari fungsi suspend bridge. State mutation dilakukan setelah hasil operasi tersedia, dan loading/error state dibuat eksplisit untuk Home, Apps, dan banner. Operasi tulis memakai aturan commit setelah sukses: nilai lama tetap dipertahankan jika bridge gagal, lalu error ditampilkan melalui toast. Tidak ada perubahan state optimistis tanpa rollback. Format file dan shell command yang sudah dipakai module dipertahankan.

### Bahasa

Semua string UI yang terlihat pengguna masuk ke katalog empat bahasa, termasuk status `ENABLED`, opsi mode dan zona, fallback banner, accessibility descriptions, error, dan label bridge. String yang sudah ada dipertahankan semaksimal mungkin. Encoding Jepang/Jawa dan simbol derajat diperiksa agar tidak menghasilkan mojibake pada hasil WasmJS.

## Urutan implementasi

1. Verifikasi signature komponen yang dipakai dari Dokka dan dependency version yang tersedia.
2. Pecah state/theme/root tanpa mengubah perilaku bridge.
3. Pindahkan Home ke struktur baru dan pertahankan semua aksi.
4. Pindahkan Apps dan dialog per aplikasi.
5. Pindahkan Settings, banner, Monet, blur, fullscreen, dan info dialog.
6. Rapikan i18n dan encoding.
7. Hapus kode UI lama yang sudah tidak direferensikan.
8. Build `:composeApp:wasmJsBrowserDistribution` di CI dan perbaiki error berdasarkan log compiler.
9. Verifikasi isi dist dan staging module zip.

## Kriteria penerimaan

- Build CI WasmJS berhasil.
- Tidak ada pemakaian API Miuix yang signature-nya tidak sesuai Dokka untuk versi dependency yang dipakai.
- `Scaffold` membungkus semua komponen overlay yang dipakai.
- Home, Apps, Settings, dialog aplikasi, banner, Monet, blur, fullscreen, i18n, dan bridge tetap berfungsi.
- Default blur OFF ketika belum ada preferensi tersimpan.
- Tidak ada mojibake pada nama bahasa atau string UI yang diperiksa.
- Browser tanpa `window.ksu` menampilkan host unavailable tanpa data simulasi.
- Pengaturan yang gagal ditulis mempertahankan nilai sebelumnya.
- Semua string yang terlihat pengguna tersedia dalam `en`, `id`, `ja`, dan `jv`.
- Perubahan UI terbagi berdasarkan tanggung jawab file dan tidak mencampur shell bridge ke composable.
- Workflow tetap menghasilkan `LickingT.zip` dengan dist WasmJS dan assets bahasa/banner.

## Keputusan builder

- Saya akan memilih antara `TextField` dan `SearchBar` setelah memeriksa signature Dokka dan hasil compile versi dependency yang aktif.
- Saya akan mempertahankan navigasi state lokal selama tidak ada kebutuhan routing tambahan.
- Saya akan menentukan pembagian helper kecil berdasarkan kebutuhan nyata saat ekstraksi file, tanpa membuat abstraksi generik yang tidak dipakai.

## Keputusan dari review builder

- Runtime: host KernelSU/APatch saja; browser biasa hanya menampilkan fallback host unavailable.
- Layout: WebView ponsel dengan navigasi bawah; tidak ada layout desktop khusus.
- Blur: efek nyata pada background/banner dan overlay, dengan fallback opaque; preference cards tetap opaque.
- Tema: mengikuti system theme; Monet tetap toggle terpisah dan disimpan.
- Bridge: commit state setelah operasi berhasil; kegagalan mempertahankan nilai lama dan menampilkan error.
- Lokalisasi: semua string UI, termasuk accessibility dan fallback/error, masuk ke empat bahasa.

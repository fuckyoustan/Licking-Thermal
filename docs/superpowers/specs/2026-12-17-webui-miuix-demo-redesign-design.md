# Desain Ulang Visual WebUI Licking Thermal ala Demo Miuix

## Intent

WebUI hasil build CI sudah berfungsi, tetapi tampilannya belum terasa seperti demo Miuix yang dijadikan acuan. Tujuan perubahan ini adalah merombak komposisi dan gaya visual seluruh layar agar lebih dekat dengan demo WasmJS Miuix, sambil tetap menjadi aplikasi pengaturan thermal Licking Thermal.

## Tujuan

- Mengikuti bahasa visual demo glass Miuix: hierarki tipografi yang jelas, ruang yang lega dan konsisten, permukaan bertingkat, kartu dengan bentuk lembut, glass top/navigation bars, dan efek kaca yang lebih dominan bila blur diaktifkan.
- Merancang ulang Home, Apps, Settings, dan dialog aplikasi secara visual dan komposisional, bukan hanya mengganti warna atau memindahkan padding.
- Mempertahankan susunan ponsel vertikal dan `NavigationBar` di bawah pada semua ukuran; tidak menambah rail atau shell desktop.
- Mempertahankan fitur thermal, banner, Monet, blur, fullscreen, empat bahasa, dan interaksi KernelSU/APatch yang tersedia sekarang, termasuk seluruh inventori kontrol berikut:
- **Global (Settings)**: HAL/aggressive mode, AggHal (kondisional: hanya jika HAL aktif), panic disable, fast charge (kondisional: hanya jika mode `automatic` dan host mendukung), op mode (auto/static), thermal zone (kill/spoof), dan policy (kondisional: tampil untuk zone spoof, kode `"0"`).
- **Per aplikasi (dialog)**: enabled, custom config, aggressive mode, disable HAL (kondisional: hanya jika aggressive aktif), thermal zone, dan policy (kondisional: tampil untuk zone spoof, kode `"0"`).
  - **Appearance/General**: banner pilih/reset, Monet, blur dan mode blur, bahasa, fullscreen.
- Menggunakan komponen serta API dari source Miuix `v0.9.5-rc06` yang sudah dipakai project.

## Non-goals

- Tidak membuat ulang katalog komponen demo Miuix sebagai produk.
- Tidak menambah navigasi adaptif, sidebar, rail, panel desktop, atau layout dua kolom yang mengubah alur ponsel.
- Tidak mengubah kontrak `window.ksu`, format berkas konfigurasi module, command shell thermal, atau path Android.
- Tidak menambah fitur thermal baru atau nilai perangkat simulasi.
- Tidak memperbarui dependency Miuix/Kotlin/Compose kecuali pemeriksaan source/build menunjukkan kebutuhan yang tak bisa dihindari.

## Anti-goals

- Jangan berhenti pada perubahan warna, radius, atau jarak kecil sementara komposisi layar tetap seperti desain yang tidak disukai pengguna.
- Jangan mengorbankan keterbacaan demi permukaan kaca: kartu preference harus tetap terbaca jelas (opaque atau semi-opaque) meski permukaan lain memakai treatment kaca.
- Jangan menampilkan data seolah-olah berasal dari perangkat saat `window.ksu` tidak tersedia.
- Jangan menghilangkan opsi atau informasi yang sudah tersedia di Home, Apps, Settings, banner, atau dialog aplikasi.

## Batasan dan keputusan

- Target tetap Compose Multiplatform WasmJS di `src/webui/`.
- Tampilan hanya memakai alur ponsel vertikal di semua lebar: top app bar, konten scroll, lalu bottom navigation untuk Home, Apps, Settings.
- Inspirasi visual dan pola komponen berasal dari demo `https://compose-miuix-ui.github.io/miuix-wasmJs/` dan repository `https://github.com/compose-miuix-ui/miuix` pada versi yang kompatibel dengan dependency proyek (`0.9.5-rc06`).
- Tema tetap mengikuti sistem dan toggle Monet yang sudah ada. Warna permukaan/teks berasal dari `MiuixTheme`; jangan menulis palet aplikasi tetap yang mengalahkan dynamic color.
- Banner custom tetap menjadi aset identitas Licking Thermal. Blur tetap opt-in/default OFF; bila aktif, efek kaca berlaku pada surface layar dan overlay, dengan opaque fallback bila blur tidak didukung. Preference cards tetap cukup opaque/semi-opaque agar terbaca.
- KernelSU/APatch tetap menjadi runtime perangkat. Tanpa bridge, tampilkan host-unavailable state dan disable aksi perangkat; tautan/support dan pengaturan lokal boleh tetap dipakai.
- Semua string UI baru atau yang dipindahkan harus tersedia di katalog `en`, `id`, `ja`, dan `jv`, termasuk accessibility labels.
- Semua overlay tetap berada di bawah `Scaffold`.
- Build dan staging module ZIP dilakukan melalui GitHub Actions Java 21 dengan task `:composeApp:wasmJsBrowserDistribution`; paket harus menyertakan dist serta asset bahasa/banner yang ada.

## Pendekatan yang dipertimbangkan

### A. Menyalin shell demo secara langsung — tidak dipilih

Gunakan layout adaptif demo, termasuk navigation rail/sidebar untuk layar lebar, lalu tempatkan fitur Licking Thermal di dalamnya. Ini paling mirip dengan seluruh demo, tetapi bertentangan dengan keputusan pengguna untuk ponsel saja dan menambah alur yang tidak dibutuhkan.

### B. Mempertahankan komposisi sekarang dan memoles tema — tidak dipilih

Biarkan urutan dan struktur tiap layar, lalu ubah warna, tipografi, dan padding. Risiko rendah, tetapi tidak menjawab permintaan untuk merombak semuanya mulai dari layout.

### C. Rancang ulang tiap layar untuk ponsel menggunakan pola visual Miuix — dipilih

Pertahankan navigasi bawah dan fitur, lalu bangun kembali hierarki serta kelompok konten Home, Apps, Settings, dan dialog dengan pola komponen Miuix yang sesuai. Ini mengambil karakter visual demo tanpa menambahkan layout desktop atau mengubah kontrak bridge.

## Desain layar

Acuan visual utama adalah **halaman glass demo Miuix**: permukaan layar memakai treatment kaca/blur yang lebih dominan, bukan hanya pada overlay. Treatment ini mengikuti pengaturan blur pengguna (opt-in, default OFF) dan memakai fallback opaque bila blur tidak didukung. Keterbacaan tetap prioritas: teks dan kontrol harus tetap kontras memadai di atas permukaan kaca.

### Shell bersama

- Top app bar Miuix dengan judul sesuai layar dan scroll behavior; Home tetap menampilkan nama produk.
- Konten layar mengisi area scroll vertikal, dengan padding tepi dan jarak antar grup yang konsisten mengikuti skala Miuix.
- `NavigationBar` bawah tetap menjadi satu-satunya navigasi utama.
- Gunakan warna Miuix system/Monet untuk background, teks, divider, status non-semantic, dan surface. Status aktif/nonaktif tetap memiliki label teks agar tidak dibedakan lewat warna saja.
- Saat blur aktif: permukaan layar (kartu/grup konten, top bar bila didukung) memakai treatment kaca dengan backdrop, mengikuti gaya halaman glass demo. Saat blur OFF atau efek tak tersedia: surface opaque biasa.
- Kartu preference selalu memakai surface yang cukup opaque agar daftar kontrol tetap terbaca; jangan memakai glass penuh yang membuat teks kontrol sulit dipindai.

Sketsa struktur:

```text
┌──────────────────────────┐
│ Layar              action│  TopAppBar
├──────────────────────────┤
│ Konten layar              │
│  grup / kartu Miuix       │  vertical scroll
│  grup / kartu Miuix       │
├──────────────────────────┤
│ Home     Apps     Settings│  NavigationBar
└──────────────────────────┘
```

### Home

- Awali dengan banner lebar sebagai hero visual, memakai gambar pilihan pengguna atau fallback yang sudah ada.
- Tampilkan status thermal sebagai kartu ringkas yang paling menonjol setelah banner: label status, indikator, dan PID; pertahankan bahasa status.
- Kelompokkan informasi perangkat dalam satu kartu dengan row berpasangan label/nilai yang mudah dipindai.
- Pindahkan save-log menjadi aksi Miuix yang jelas terpisah dari detail perangkat.
- Kelompokkan tautan dukungan dan developer dalam bagian bawah yang lebih tenang.
- Pertahankan host unavailable, error, dan loading tanpa mengganti layar dengan data dummy.

### Apps

- Tempatkan pencarian sebagai kontrol utama di awal layar dengan komponen Miuix yang tersedia di versi dependency aktif.
- Tampilkan aplikasi sebagai daftar baris kartu/permukaan Miuix yang lebih terstruktur: ikon aplikasi, label, nama package sekunder, dan badge enabled.
- Pertahankan pencarian package/label dan dialog per aplikasi.
- Dialog per aplikasi memuat seluruh kontrol yang ada saat ini dengan visibilitas/enablement kondisional yang dipertahankan: enabled, custom config, aggressive mode, disable HAL (hanya jika aggressive aktif), thermal zone, dan policy (saat zone spoof, kode `"0"`). Bila custom config nonaktif, kontrol konfigurasi tetap tampak tetapi disabled.
- Gunakan overlay Miuix dengan glass surface sesuai pilihan blur, dengan fallback opaque.
- Empty, loading, gagal memuat, dan host unavailable masing-masing memiliki pesan serta aksi yang sesuai.

### Settings

- Susun ulang menjadi grup kartu yang mudah dikenali: Thermal, Appearance, Banner, dan General.
- Gunakan preference components Miuix dengan label primer, summary seperlunya, dan info action pada slot yang didukung.
- Opsi mode, zone, dan policy tetap localized dan menunjukkan nilai saat ini.
- Pertahankan visibilitas kondisional kontrol: AggHal hanya tampil saat HAL aktif; fast charge hanya tampil saat mode `automatic` dan host mendukungnya; policy hanya tampil saat zone spoof (kode `"0"`, kondisi existing `zone != "1"`).
- Banner preview dan tombol pilih/reset diletakkan dalam satu grup yang hierarkinya jelas.
- Monet, blur dan mode blur, bahasa, serta fullscreen tetap tersedia sesuai dukungan host; pengaturan lokal tetap dapat dipakai saat host tidak tersedia.
- Monet tetap membaca seed dari bridge yang ada dengan fallback warna biru bila seed tidak tersedia.

### Dialog dan feedback

- Info dialog dan app settings memakai gaya overlay Miuix dari demo, dengan radius/surface/tipografi yang selaras dengan kartu.
- Dialog tetap bagian dari Scaffold. Surface kaca memakai backdrop yang benar dan fallback opaque.
- Penulisan perangkat mempertahankan aturan yang ada: UI memperbarui nilai hanya setelah bridge sukses; kegagalan menampilkan toast terlokalisasi.

## Struktur kode

- `App.kt`: shell ponsel, top bar, bottom navigation, backdrop, dan overlay host.
- `HomeScreen.kt`, `AppsScreen.kt`, `SettingsScreen.kt`: hierarki dan komposisi visual masing-masing layar.
- `UiComponents.kt`: komponen visual bersama yang benar-benar berulang (section/card/row/host state); jangan membuat design-system wrapper yang tidak perlu.
- `AppSettingsDialog.kt`: struktur dialog konfigurasi per aplikasi.
- `Theme.kt`: mapping tema sistem/Monet; hanya ditambah token bila diperlukan untuk konsistensi antar layar.
- `AppState.kt`, `Bridge.kt`, `Web.kt`: perilaku dan kontrak perangkat dipertahankan; hanya sentuh bila perubahan komposisi membutuhkan penyesuaian presentasi yang tidak mengubah format/command.
- `Lang.kt`: teks yang ditambah atau diubah disediakan dalam empat locale.

## Kriteria penerimaan

- Keempat tampilan utama (Home, Apps, Settings, app dialog) telah mengalami perubahan struktur/hierarki yang terlihat, dengan pola visual merujuk pada halaman glass demo Miuix (acuan utama yang dipilih pengguna).
- Layout tetap vertikal dengan `NavigationBar` bawah pada ukuran ponsel maupun viewport lebar; tidak ada rail/sidebar.
- Semua fungsi lama yang termasuk scope tetap tersedia, termasuk inventori kontrol global dan per-aplikasi beserta kondisi visibilitasnya, dan kontrak bridge/path/config tidak berubah.
- Nilai UI hanya diperbarui setelah operasi bridge sukses; kegagalan menjaga nilai lama dan menampilkan feedback terlokalisasi.
- Tema system/Monet, banner, blur opt-in dan opaque fallback, fullscreen, serta semua locale tetap bekerja.
- Host tanpa bridge tidak menampilkan data perangkat palsu dan tidak menjalankan aksi perangkat.
- Semua string UI memiliki terjemahan `en`, `id`, `ja`, `jv`.
- Overlay tetap di bawah Scaffold dan memakai glass fallback yang aman.
- GitHub Actions berhasil menjalankan `:composeApp:wasmJsBrowserDistribution` serta menyusun module ZIP yang berisi distribusi WasmJS dan asset bahasa/banner.

## Keputusan implementasi yang masih terbuka

- Pilih komponen Miuix yang paling sesuai berdasarkan API source `v0.9.5-rc06`; jangan menyalin komponen demo yang bergantung pada target desktop.
- Atur rincian spacing/typography/radius mengikuti contoh Miuix dan kebutuhan keterbacaan ponsel.
- Jangan menambah font eksternal atau asset font kecuali source Miuix yang kompatibel menyediakan cara yang bisa dipakai di WasmJS dan hasilnya layak di CI.
- Verifikasi hasil melalui build WasmJS di GitHub Actions; Java lokal belum tersedia pada workstation.

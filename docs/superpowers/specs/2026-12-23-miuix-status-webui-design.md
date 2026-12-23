# WebUI MIUIX dengan fokus status

Status dokumen: rancangan untuk persetujuan, belum izin implementasi produksi.

Pemeriksaan builder independen: tidak ada pertanyaan penting yang tersisa untuk menyusun rencana. Persetujuan pengguna tetap diperlukan sebelum implementasi.

## Tujuan dan keputusan pengguna

Rombak WebUI Licking Thermal supaya lebih rapi dan mendekati bahasa visual demo https://compose-miuix-ui.github.io/miuix-wasmJs/. Pengguna memilih antislop DURING dan arah A, berfokus pada status. Sasaran Beranda: pengguna bisa membaca keadaan thermal dan PID tanpa harus mencari teks di atas gambar.

Ini adaptasi estetika, bukan reproduksi pixel-identik demo atau migrasi ke Compose. Mockup terpisah di `.superpowers/brainstorm/miuix-mockup-20261223/content/miuix-status-focus.html` hanya alat diskusi, bukan kode produksi dan tidak menjalankan perintah Android.

## Pendekatan yang dibandingkan

1. Status lebih dulu: kartu status menjadi fokus, informasi perangkat menyusul. Lebih mudah memeriksa keadaan modul, gambar tidak lagi menjadi pusat perhatian. Dipilih pengguna.
2. Banner lebih dulu: mempertahankan dominasi gambar dengan status di bawahnya. Lebih menonjolkan personalisasi, tetapi menunda informasi utama. Tidak dipilih.

Keputusan teknis usulan penulis: lanjutkan HTML/CSS/JavaScript yang ada di `src/webroot`, tanpa framework, paket UI baru, atau perubahan Rust. Jalur `src/webui` bukan lokasi UI proyek ini.

## Beranda

Urutan yang diusulkan:

```text
Licking Thermal

[ Status thermal, teks terbesar dalam kartu ]
[ PID layanan, detail terpisah              ]

[ Banner kustom/bawaan, lebih pendek        ]

Informasi perangkat
[ Versi modul | nilai aktual               ]
[ Perangkat   | nilai aktual               ]
[ Android / Chipset / Kernel               ]

[ Simpan log ]
[ Dukungan   ]

       Beranda   Aplikasi   Pengaturan
```

Keputusan penulis yang perlu terlihat saat persetujuan: banner tetap ditampilkan setelah status, tinggi sasaran sekitar 112 CSS px, menggantikan banner utama 150 px. Unggah/reset banner tetap tersedia. Tidak menambah preferensi persistensi untuk menyembunyikan banner; sakelar banner mockup hanya alat pratinjau.

Pertahankan ID `status-indicator`, `pid-indicator`, `home-banner-img`, semua ID informasi perangkat, dan ID tindakan, atau perbarui semua konsumennya dalam perubahan yang sama. Tidak menambah grafik, suhu, FPS, uptime, atau metrik lain yang belum dibaca kode saat ini.

### Arti status dan kegagalan baca

`updateBannerIndicators()` saat ini membaca `CurrentState` dan menjalankan probe PID terpisah. Pertahankan sumber data, perintah, dan jadwal penyegaran yang sudah ada; nama fungsi boleh dipertahankan meski status tidak lagi melekat pada banner.

- `Horny`: tampilkan padanan terjemahan status aktif/Working.
- `NotHorny`: tampilkan padanan terjemahan Balanced.
- Nilai tidak dikenal, termasuk keluaran fallback `Unknown`: tampilkan status tidak diketahui, jangan mengklaim layanan mati atau thermal aman.
- Sebelum pembacaan pertama: teks sedang membaca status.
- Kesalahan eksekusi: status gagal dibaca, dengan arahan membuka ulang WebUI atau memeriksa akses modul. Jangan diam-diam mempertahankan status lama seolah baru dibaca.
- PID berisi hasil: tampilkan PID aktual, boleh lebih dari satu dan harus membungkus.
- Probe PID berhasil tetapi hasil kosong: proses layanan tidak ditemukan. Ini terpisah dari keadaan thermal dan tidak boleh menyimpulkan keamanan suhu.
- Probe PID gagal: PID gagal dibaca. Kegagalan PID tidak menghapus hasil state yang berhasil, begitu pula sebaliknya.

Teks dan label, bukan warna saja, menyampaikan keadaan. Perubahan ini menyangkut presentasi kegagalan baca, bukan perubahan daemon atau logika kontrol thermal. Semua string baru diterjemahkan pada en/id/ja/jv; ubah `html lang` mengikuti bahasa yang dipilih. Jangan menambahkan klaim manfaat atau keselamatan baru pada teks bantuan.

## Aplikasi dan pengaturan

Pertahankan tiga tujuan navigasi dan seluruh kemampuan yang sudah ada:

- Aplikasi: pencarian nama/paket, daftar aplikasi dan ikon perangkat, pemilihan aplikasi, overlay pengaturan per aplikasi, enable tweaks, custom config, aggressive, disable HAL, thermal zone dan policy. Pertahankan aturan enable/disable serta conditional visibility.
- Global: aggressive, disable HAL, disable kernel panic, fast charge, mode Auto/Static, thermal zone dan policy. Nilai konfigurasi, isi opsi, deteksi dukungan perangkat, dan penulisan file tidak berubah. Opsi tiruan mockup bukan spesifikasi nilai produksi.
- Tampilan: unggah/reset banner, Monet, blur, pilihan Gaussian/progressive.
- Umum: empat bahasa dan fullscreen.
- Developer: foto/aset, identitas, tautan GitHub dan Telegram yang sudah ada, tanpa membuat aset atau identitas baru.
- Bantuan: seluruh dialog info, simpan log, dan dukungan tetap berfungsi.

Daftar memakai satu permukaan per grup, judul bagian tenang, dan nilai di kanan jika cukup ruang. Pada layar sempit atau teks besar, nilai turun ke bawah label, bukan dipotong. Judul/paket panjang membungkus. Navigasi mengambang menampilkan label, boleh memakai simbol SVG proyek yang sudah ada. Item aktif dibedakan bentuk dan bobot teks, bukan warna saja.

## Bahasa visual dan alasannya

Design Read: panel pengaturan Android untuk pengguna modul Licking Thermal, dengan bahasa visual MIUIX, ENERGY 1 / RHYTHM 2 / MOTION 1.

- Latar hitam `#000`, grup arang `#222`, permukaan terangkat `#333`: mempertahankan tema gelap proyek dan referensi serta membedakan konten tanpa banyak kotak. Tema gelap tetap karena ini alat kontrol sistem dengan identitas gelap yang sudah ada, bukan menambah toggle tema baru.
- Teks utama `#f4f4f4`, sekunder `#b4b4bc`: label/detail tetap terbaca, menggantikan abu-abu beropasitas rendah. Pasangan wajib dihitung ulang untuk semua state produksi.
- Aksen teks/fokus `#78abff`, sakelar aktif `#2875ed`: biru menandai interaksi dan pilihan, bukan menghias setiap elemen. Warna error boleh menjadi warna semantik terpisah dengan label tekstual.
- MiSans/HyperOS bila tersedia, lalu font sistem Android/desktop: dekat dengan karakter pengaturan perangkat tanpa unduhan font baru atau klaim MiSans dibundel.
- Judul sekitar 32-40 px fluid, isi sekitar 16-17 px, detail 13-14 px berbasis rem: status/halaman lebih mudah dipindai dan teks bisa membesar.
- Gutter ponsel sekitar 16-20 px, lebar baca maksimum sekitar 620 px, ruang antargrup lebih besar daripada antarbaris: grup terasa saling terkait tanpa nested cards. Pada layar besar tetap panel terpusat, bukan dashboard baru.
- Radius grup sekitar 26 px, input/tombol 16-20 px, navigasi sekitar 32 px: hierarki bentuk khas MIUIX tanpa menjadikan semua elemen kapsul.
- Tanpa glow, pola grid, ilustrasi baru, atau animasi loop. Umpan balik hover/tekan/fokus cukup untuk alat pengaturan; reduced-motion mematikan transisi nonesensial.
- Blur, jika diaktifkan pengguna, dibatasi pada header dan navigasi. Search tetap solid. Mode Gaussian/progressive memakai paling banyak dua permukaan ini, bukan tambahan lapisan blur di semua kartu/modal. Fallback tanpa backdrop-filter tetap terbaca.
- Monet tetap pilihan yang bekerja. Petakan warna sistem ke token semantik, pilih fallback tervalidasi jika pasangan teks/permukaan/fokus tidak memenuhi kontras. Tidak cukup menguji palet statis saja.

## Interaksi dan aksesibilitas

Gunakan satu main aktif, heading berurutan, label form terlihat, tombol native untuk tindakan, nama aksesibel untuk ikon, dan cursor pointer untuk kontrol aktif. Target sentuh minimal 44 x 44 CSS px, ideal 48 px pada panel Android. Native checkbox boleh bergaya MIUIX dengan hit area lebih besar dari track.

Dropdown harus bisa dibuka/dipilih dengan keyboard, ditutup Escape, dan mengembalikan fokus. Builder dapat memilih memperbaiki komponen dropdown yang ada atau native select selama estetika dan seluruh opsi terjaga. Dialog dan overlay menyembunyikan konten tidak aktif dari tab order, memindahkan fokus saat dibuka, menahan fokus bila modal, dan mengembalikannya saat ditutup. Ganti div klik dengan button yang sesuai tanpa merusak event/penulisan konfigurasi.

Hapus larangan zoom viewport. Verifikasi pembesaran teks 200%, fokus tidak tertutup header/nav, semua item akhir bisa digulir ke atas nav, safe-area/insets KernelSU dihormati. Input pencarian tetap terlihat ketika keyboard layar terbuka. Jangan menyamarkan overflow dengan overflow-x hidden pada body.

## Batas lingkup dan perlindungan pekerjaan lama

Implementasi dibatasi ke `src/webroot/index.html`, `assets/style.css`, `assets/script.js`, `assets/lang/*.json`, serta tes/dokumentasi UI yang relevan. Tidak mengubah tujuh file Rust yang sudah kotor, timing backend, HAL, kebijakan thermal, jalur atau nilai konfigurasi, maupun perintah penulisan sistem. Jangan commit scratch `.superpowers/`. Tidak ada push/merge yang diizinkan oleh persetujuan desain ini.

Tidak menambahkan dependency atau migrasi platform. Aset banner/foto dan SVG yang ada dipakai ulang, bukan dibuat ulang. Copy bantuan existing yang tidak tersentuh tidak perlu ditulis ulang di luar kebutuhan label/aksesibilitas.

## Kriteria penerimaan dan bukti

1. Status dan PID terlihat sebelum banner, tidak ditumpangkan pada gambar; placeholder/error tidak menyerupai data perangkat nyata.
2. Tes gagal-lalu-lulus untuk presentasi Horny/NotHorny/unknown/error, PID kosong/error/berisi, hasil parsial independen, dan tidak tertinggal status lama setelah kegagalan refresh.
3. Tes DOM/interaksi untuk pencarian, navigasi, keyboard menu/modal/overlay, visibilitas konfigurasi bersyarat, perubahan bahasa, dan handler konfigurasi yang dipertahankan. Gunakan fake bridge hanya pada tes/preview terisolasi, tidak pada runtime produksi.
4. Klik semua kontrol UI pada harness browser terisolasi dengan data uji berlabel; uji efek perintah melalui boundary tes tanpa menjalankan operasi Android di Windows. Catat perbedaan antara keberhasilan tes adapter dan keberhasilan perangkat nyata.
5. Verifikasi lebar sempit (320 CSS px), ponsel, tablet, desktop, landscape, teks 200%, label en/id/ja/jv panjang, reduced motion, Monet on/off dan variasi palet, blur off/Gaussian/progressive, fullscreen/insets di boundary yang tersedia.
6. Hitung kontras semua pasangan yang dipakai, teks 4.5:1, UI/fokus 3:1, cek 44 px minimum, tidak ada overflow atau kontrol mati. Jalankan Delivery Gate antislop lengkap dengan bukti per item.
7. Lakukan syntax/build/test yang tersedia dan `git diff --check`. Tidak mengklaim Lighthouse/Web Vitals, keyboard layar, atau integrasi KernelSU nyata diuji jika tidak diukur/dijalankan. Pemeriksaan perangkat Android diperlukan sebelum mengklaim verifikasi penuh perangkat.

Builder menetapkan rincian selector baru, test runner paling ringan yang tersedia, dan breakpoint berdasarkan titik layout gagal. Jika uji perangkat tidak tersedia, laporkan keterbatasan dan pisahkan status implementasi dari status verifikasi perangkat.

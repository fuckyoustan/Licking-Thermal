# Thermal Recovery Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Pulihkan perubahan profil dan Fast Charge secara terverifikasi dengan satu backup awal dan catatan kecil per sesi.

**Architecture:** Rust mengumpulkan sasaran sebelum perubahan. Satu pengelola menyimpan acuan di RAM, memisahkan dua catatan pemulihan, memverifikasi hasil dan menahan aktivasi baru saat pemulihan belum selesai.

**Tech Stack:** Rust 2021, pustaka standar, Android API 21 ARM64 dan ARMv7. Jalur berkas Rust relatif ke `src/rust/licking-thermal/src/`.

**Spec:** [Rancangan yang disetujui](../specs/2026-12-28-thermal-restore-design.md)

## Global Constraints

- Backup permanen dibuat sekali saat boot bersih, dibaca paling banyak sekali per proses. CLI tidak membuat acuan. Jangan menimpa acuan rusak.
- Tidak ada proses tambahan, pemindaian luas atau akses file backup saat diam. Tulis satu kelompok sebelum perubahan. Pulihkan bagian independen meski ada kegagalan.
- Simpan data privat secara atomik. Target yang tidak dapat dipulihkan secara andal dilewati. Hindari perubahan di luar temuan 1–5.

## Review Focus

- Acuan terpotong, identitas ROM/kernel berubah atau dua perintah bersamaan: jangan timpa nilai semula.
- Izin berubah sebelum penulisan gagal: pulihkan izin walau nilai belum berubah.
- Mount asing di atas sasaran: jangan lepas milik pihak lain atau mengklaim berhasil.
- Charger berubah sewaktu daemon mati atau backup lama tanpa identitas: jangan terapkan nilai lama.
- Dua kegagalan bersamaan saat boot: tetap usahakan keduanya dan batasi pekerjaan ulang.

---

### Task 1: Acuan permanen dan catatan sesi

**Files:** buat `recovery.rs`, daftarkan di `main.rs`, tes di `recovery.rs`.

**Interfaces:** `Store::open(dir: &Path, identity: &str, boot: &str, create: bool) -> io::Result<Store>`, `Store::save(&self, kind: Kind, entries: &[Entry]) -> io::Result<()>`. `Kind` membedakan acuan, profil dan daya. `Entry` menyimpan sasaran, jenis operasi, nilai awal, izin serta nilai yang diterapkan.

- [ ] Tes `once_per_process`: `assert_eq!((created, reads, idle_scans), (1, 1, 0))` untuk pembuatan pertama, pembukaan pada boot berikutnya dan 100 siklus diam. Tes `corrupt_or_mismatched`: `assert!(reopen.is_err()); assert_eq!(fs::read(path).unwrap(), original);` termasuk acuan terpotong, ID berbeda dan penguncian bersamaan.
- [ ] Jalankan `cargo test recovery` dan pastikan kegagalan sesuai kontrak yang belum ada.
- [ ] Implementasikan penyimpanan berformat versi, validasi isi, kunci lintas proses, tulis sementara lalu sinkronkan dan publikasikan secara atomik. Batasi target ke daftar yang dikenal. Pertahankan data lama jika penerbitan gagal.
- [ ] Ulangi `cargo test recovery`, semua lulus. Commit lokal berkas tahap ini.

### Task 2: Nilai dan izin yang bisa dipulihkan

**Files:** `ops.rs`, `util.rs`, `aggressive.rs`, `amature.rs`, `balance.rs`, `universal.rs`, `daemon.rs`; tes pada `balance.rs` dan `ops.rs`.

**Interfaces:** gunakan `Entry` dan `Store`. `ops::discover(caps: &Caps) -> Vec<Entry>` mengumpulkan sasaran profil yang dapat dipulihkan. `balance::restore_nodes(entries: &mut Vec<Entry>) -> bool` menyisakan hanya kegagalan.

- [ ] Tes `restore_values_and_modes`: `assert_eq!(value, "37"); assert_eq!(mode, 0o440);` termasuk kegagalan menulis setelah chmod. Tes `partial_restore`: `assert_eq!(pending.len(), 1); assert_eq!(second_writes, 1);` dengan dua sasaran dan satu gagal.
- [ ] Jalankan `cargo test balance` untuk melihat kegagalan pada pemulihan nilai dan izin tetap.
- [ ] Kumpulkan jalur kedua mode dan deduplikasi nama asli. Pisahkan izin saja dari nilai, catat nilai dinamis sebelum menulis, verifikasi ulang nilai dan izin, batalkan perubahan sebagian. Hapus penghapusan berkas vendor, perubahan Joyose, antrean boot dan operasi yang tidak dapat dibalik. Hindari penulisan policy di luar sesi daemon.
- [ ] Ulangi `cargo test balance` dan `cargo test ops`, semua lulus. Commit lokal perubahan terkait.

### Task 3: Spoof, HAL dan layanan

**Files:** `universal.rs`, `balance.rs`, `aggressive.rs`, `amature.rs`; tes di `universal.rs`.

**Interfaces:** gunakan catatan profil. `universal::restore_mounts(entries: &mut Vec<Entry>) -> bool`, `universal::restore_services(entries: &mut Vec<Entry>) -> bool`.

- [ ] Tes `partial_mount`: `assert!(!applied); assert!(restored); assert_eq!(unmounted, ["A"]);` untuk A berhasil dan B ditolak. Tes `foreign_mount` dan `failed_spoof_release`: `assert!(!restored); assert_eq!(pending.len(), 1);` saat sasaran tertutup atau pelepasan gagal. Tes layanan: `assert_eq!(restarted, ["previously_running"]);`.
- [ ] Jalankan `cargo test universal`, pastikan uji mencerminkan kegagalan awal.
- [ ] Bandingkan data mount dan identitas berkas sumber milik modul. Verifikasi setelah lepas, abaikan yang sudah selesai. Catat hanya layanan yang teramati berjalan sebelum penghentian. Periksa keadaan setelah perintah dan lanjutkan pemulihan independen.
- [ ] Ulangi `cargo test universal`, semua lulus. Commit lokal tahap ini.

### Task 4: Pengisian per sesi

**Files:** buat `charge.rs`, ubah `main.rs`, `daemon.rs`, `universal.rs`; tes di `charge.rs`.

**Interfaces:** gunakan `Store` dan `Kind` daya. `Charge::start(&mut self, store: &Store) -> bool`, `Charge::restore(&mut self, store: &Store) -> bool`.

- [ ] Tes `scan_failure_keeps_restoring`: `assert_eq!(restored, ["current", "limit"]); assert_eq!(pending.len(), 1);`. Tes `charger_replaced` dan `legacy_backup`: `assert_eq!(stale_writes, 0); assert!(!allowed_same_boot);` lalu batasi pengarsipan ke boot berbeda tanpa sisa perubahan menetap.
- [ ] Jalankan `cargo test charge` untuk memastikan kasus gagal sebelum perbaikan.
- [ ] Ganti pemindaian berulang dengan daftar tersaring yang dapat dipulihkan. Catat nilai dan izin sekali sebelum sesi, periksa kesinambungan sumber, pisahkan sisa `chargebackup.txt` versi lama. Jangan ubah batas daya bila identitas sesi tidak bisa dibuktikan. Pulihkan setiap entri secara independen.
- [ ] Ulangi `cargo test charge`, semua lulus. Commit lokal tahap ini.

### Task 5: Status yang terverifikasi dan beban saat diam

**Files:** `daemon.rs`, `main.rs`, `balance.rs`, serta `src/webroot/assets/script.js` dan `src/webroot/assets/lang/{en,id,ja,jv}.json` dari akar repo. Tes di `daemon.rs` serta simulasi antarmuka.

**Interfaces:** gunakan pengelola kedua sesi. `Recovery::retry(&mut self, now: Instant) -> bool`, `Recovery::ready(&self) -> bool`. Status `RestoreFailed` dibedakan dari `NotHorny` dan `Horny`.

- [ ] Tes `failed_startup`: `assert_eq!(state, "RestoreFailed"); assert!(!ready); assert_eq!(max_delay, 60);`. Tes `independent_retry`: `assert_eq!((thermal_calls, charge_calls), (3, 1));` bila daya pulih langsung. Tes `cli_failure`: `assert_ne!(exit_code, 0);`.
- [ ] Jalankan `cargo test daemon`, periksa kegagalan awal dan bandingkan simulasi audit.
- [ ] Tahan aktivasi baru jika salah satu pemulihan tertunda. Terapkan tiga percobaan awal, jeda meningkat hingga 60 detik, tanpa putaran ulang untuk kondisi manual. Laporkan hanya hasil yang telah diperiksa ke CLI, deskripsi modul dan WebUI. Jangan membuat backup atau memindai saat diam.
- [ ] Jalankan `cargo test`, `cargo clippy --all-targets --target aarch64-linux-android`, `node --check src/webroot/assets/script.js` dari akar untuk JS, `git diff --check`. Pastikan semua tes lulus, tidak ada peringatan baru dan tampilan gagal berbeda dari Balance. Uji Windows melalui salinan sementara bila antarmuka Unix tidak tersedia.
- [ ] Jalankan `cargo build --release --locked --target <target>` dan `cargo test --no-run --locked --target <target>` untuk `aarch64-linux-android` dan `armv7-linux-androideabi` dengan linker NDK API 21. Pastikan kedua target berhasil. Commit lokal tahap ini dan catat batas pengujian perangkat.

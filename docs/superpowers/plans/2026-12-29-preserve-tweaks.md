# Legacy tweak backup Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Pulihkan cakupan aktif `3a89907` dengan backup yang dapat diverifikasi per target.

**Architecture:** Perluas Store dan catatan sesi `67613d6`. Pisahkan perubahan yang bertahan setelah reboot dari perubahan selama boot. Daemon tetap satu-satunya penulis selama aktif.

**Tech Stack:** Rust 2021 std, shell Android, NDK API 21. Nama file Rust relatif terhadap `src/rust/licking-thermal/src/`. Tes unit di file terkait.

**Spec:** `docs/superpowers/specs/2026-12-29-preserve-tweaks-design.md`

## Global Constraints

Backup sekali per instalasi bersih, tambahan satu kali untuk acuan lama, satu pembacaan tiap berkas per proses. Catat nilai dinamis dan izin sebelum perubahan. Tanpa proses tambahan saat diam, scan luas berulang atau fsync tiap node. Lewati satu target yang tidak siap. Jika rollback gagal, tahan aktivasi, pulihkan bagian lain dan laporkan `RestoreFailed`. Tidak ada perubahan nilai target, UI atau opsi panic. Tidak menjalankan aksi fisik. Gunakan `cargo test` pada Unix atau `python AppData/Local/Temp/opencode/ltcheck.py test` dari home untuk salinan uji Windows. Jalankan semua tes sebelum setiap commit lokal.

## Review Focus

- Backup tambahan rusak atau hilang: jangan membuat ulang dari kondisi yang sedang aktif.
- Interupsi di tengah perintah satu node MTK: pulihkan hanya bidang yang dicoba.
- Identitas charger berubah antara pencatatan dan penulisan: jangan sentuh charger pengganti.
- File vendor muncul kembali dan Joyose sudah tidak terpasang sebelumnya: jangan timpa atau memasang milik pengguna.
- Restart dalam boot yang sama dan perubahan policy selama game: hindari pengulangan tweak boot dan gunakan pilihan global terakhir saat Balance.

---

### Task 1: Acuan dan pencatatan per target

**Files:** `recovery.rs`, `balance.rs`, `daemon.rs`, `src/customize.sh`.

**Interfaces:** `Store::supplement(&mut self, discover: impl FnOnce() -> Vec<Entry>) -> io::Result<()>`, `balance::run_batch(store: &Store, kind: Kind, pending: &mut Vec<Entry>, entries: Vec<Entry>, apply: impl FnMut(&Entry) -> bool, undo: impl FnMut(&Entry) -> bool) -> bool`.

- [ ] Tulis `supplement_once` (`assert_eq!(scans,1)`; acuan lama identik, tambahan kosong valid, hilang/rusak ditolak), `skip_recovered` (`assert_eq!(pending,vec![good])` setelah kegagalan yang pulih), `rollback_failed_blocks` (`assert!(!ok)`; target berikutnya tidak disentuh).
- [ ] Jalankan tes penuh; harapkan kegagalan pada antarmuka baru.
- [ ] Tambahkan penyimpanan sekali, penanda versi dan transfer saat upgrade. Catat percobaan, lompatan dan pembatalan per indeks, tetap baca LT1. Jangan ambil acuan saat recovery belum selesai. Integrasikan di `Recovery::apply`; semua dilewati berarti tidak aktif.
- [ ] Jalankan tes penuh; harapkan seluruhnya lulus.
- [ ] Commit `feat: preserve baseline and isolate reversible target failures`.

### Task 2: Target chipset dan format driver

**Files:** `ops.rs`, `balance.rs`, `recovery.rs`, `main.rs`, `daemon.rs`, buat `mtk.rs`.

**Interfaces:** `mtk::commands(path: &str, raw: &str, aggressive: bool) -> Vec<Entry>`, `ops::discover(caps: &Caps) -> Vec<Entry>` ke `Store::supplement` dan `plan_nodes`.

- [ ] Tulis `mtk_reports` (`assert_eq!(gpu.len(),5)`, `assert_eq!(ids,[2,3,4,6,7])`, `assert_eq!(zones.len(),9)`; uji trip 125000/120000, cooler, interval, format asing dan tab/baris baru), `partial_keys` (`assert_eq!(restored,attempted)`), `chip_paths` (`assert_eq!(KGSL.len(),9)`; lokasi alternatif dan MSM).
- [ ] Jalankan tes penuh; harapkan target belum ditemukan.
- [ ] Simpan laporan lengkap terenkode, validasi parser per driver dan format tulis, bedakan identitas bidang pada path sama, periksa hasil per bidang dan pulihkan kelompok terkait jika ada kegagalan. Pulihkan pencarian chipset lama sekali, izin per sesi, hindari alias. Laporkan alasan format asing sekali.
- [ ] Jalankan tes penuh; harapkan seluruhnya lulus.
- [ ] Commit `feat: back up driver reports and restore legacy chipset targets`.

### Task 3: Pengisian dan daya profil

**Files:** `charge.rs`, `balance.rs`, `ops.rs`, `recovery.rs`, `daemon.rs`.

**Interfaces:** `charge::profile_nodes(qcom: bool) -> Vec<Entry>` dan `Charge::start(&mut self, store: &Store) -> bool` memakai `run_batch`.

- [ ] Tulis `legacy_supply` (`assert_eq!(target("temp_warm"),Some("570"))`; temp_hot, 5 pola, 3 arus, 2 tegangan, siop, limit, thermal_limit dan BCL), `replug_before_write` (`assert_eq!(writes,0)`), `cached_scan` (`assert_eq!(scans,1)`).
- [ ] Jalankan tes penuh; harapkan cakupan lama belum lengkap.
- [ ] Kembalikan pencarian lama dengan cache, pisahkan target profil dan pengisian, periksa sumber dan sesi per target sebelum modifikasi, rollback dan restore, hindari klaim aktivasi kosong.
- [ ] Jalankan tes penuh; harapkan seluruhnya lulus.
- [ ] Commit `feat: journal legacy charging targets by source and session`.

### Task 4: Layanan, override dan mount

**Files:** `universal.rs`, `balance.rs`, `recovery.rs`, `daemon.rs`.

**Interfaces:** `universal::extend_plan(store: &Store, entries: &mut Vec<Entry>, spoof: bool, hal: bool) -> io::Result<()>`, `universal::undo(store: &Store, e: &Entry) -> bool` ke `run_batch`.

- [ ] Tulis `legacy_mounts` (`assert!(is_thermal_lib("thermal-engine"))`; vendor di luar lib/bin, semua temp, satu mount asing), `override_status` (`assert_eq!(override_state("Thermal Status: 0"),None)`), `miui_services` (`assert_eq!(stops,1)` saat dua metode untuk satu layanan).
- [ ] Jalankan tes penuh; harapkan metode lama belum tersedia.
- [ ] Kembalikan cakupan HAL/Spoof, MQSAS kedua profil serta init Aggressive HAL, status override yang terbukti via dumpsys. Simpan metode dan status semula, lepas hanya mount modul sebelum menghidupkan kembali layanan.
- [ ] Jalankan tes penuh; harapkan seluruhnya lulus.
- [ ] Commit `feat: record thermal overrides, service owners and legacy mount targets`.

### Task 5: Perubahan yang menetap

**Files:** buat `persistent.rs`, ubah `main.rs`, `daemon.rs`, `recovery.rs`, `src/uninstall.sh`, `src/customize.sh`.

**Interfaces:** `persistent::vendor(store: &Store) -> bool`, `persistent::joyose(store: &Store) -> bool`, `persistent::restore(store: &Store, include_vendor: bool) -> bool`.

- [ ] Tulis `vendor_conflict` (`assert_eq!(read(new),new_data)`; backup lama tetap ada), `joyose_absent` (`assert_eq!(installs,0)`), `reboot_pending` (`assert!(!ready)` sebelum pemulihan selesai).
- [ ] Jalankan tes penuh; harapkan fungsi belum tersedia.
- [ ] Catat identitas file dan paket pengguna 0 sebelum perubahan, pindahkan file reguler tanpa menimpa tujuan, verifikasi pemulihan dan tangani konflik. Pulihkan catatan menetap sebelum inisialisasi serta saat keluar profil dan uninstall. Simpan yang belum pulih di luar modul. Jangan pasang paket yang sebelumnya tidak terpasang.
- [ ] Jalankan tes penuh dan simulasi upgrade/uninstall; harapkan data yang belum pulih tetap ada.
- [ ] Commit `feat: preserve vendor files and Joyose state across restarts`.

### Task 6: Boot dan kebijakan global

**Files:** `daemon.rs`, `ops.rs`, `recovery.rs`, `balance.rs`.

**Interfaces:** `Recovery::boot_once(&mut self) -> bool`, `Recovery::sync_policy(&mut self, policy: &str) -> bool` ke `run_command` dan `monitor`.

- [ ] Tulis `boot_lifecycle` (`assert_eq!(queue_writes,4)` untuk satu perangkat blok termasuk setelah restart daemon; Balance awal mempertahankan dan transisi memulihkan), `live_policy` (`assert_eq!(after,"step_wise")` setelah pilihan global berubah; kosong memulihkan ROM), `idle` (`assert_eq!((extra_scans,extra_backup_reads),(0,0))`).
- [ ] Jalankan tes penuh; harapkan pemicu belum ada.
- [ ] Catat boot sebelum menerapkan antrean dan file vendor, pisahkan kebijakan global dari profil. Bedakan transisi ke Balance, pergantian profil, restart dan reboot. Pertahankan jeda, status pemulihan dan CLI.
- [ ] Jalankan tes penuh; harapkan seluruhnya lulus. Periksa `ltcheck.py build --release 64`, `32`, `test --no-run 64`, `32`, `clippy --all-targets 64`, rustfmt file berubah, `lt-upgrade.py`, `lt-final-package.py`, `git diff --check 67613d6`. Harapkan exit 0. Laporkan keterbatasan simulasi dan periksa perbandingan seluruh tweak dengan acuan `3a89907`.
- [ ] Commit `feat: restore boot tweaks and global policy around Balance transitions`.

# KAKI LIMA

Marketplace berbasis lokasi yang menghubungkan pedagang kaki lima (keliling / mangkal) dengan pembeli.
User story lengkap: [doc/project-plan/USER_STORY.md](doc/project-plan/USER_STORY.md) — kode P1..P8 (pembeli) dan D1..D6 (pedagang) dipakai sebagai referensi di semua dokumen.
Kebutuhan, aturan bisnis (BR-*), status, dan proses bisnis (BP-*): [doc/project-plan/USER_REQUIREMENTS.md](doc/project-plan/USER_REQUIREMENTS.md).
Arsitektur yang disetujui: [doc/arsitektur/arsitektur-kakilima.html](doc/arsitektur/arsitektur-kakilima.html); ringkasan stack & aturan deploy di [PLAN-01 §0](doc/project-plan/PLAN-01-fondasi.md).

## Struktur folder

| Folder | Isi | Pemilik |
|---|---|---|
| `doc/project-plan/` | Aturan bisnis, rencana fitur, status rencana, changelog | kl-system-analyst, kl-tech-writer |
| `doc/arsitektur/` | Dokumen arsitektur (stack, lapisan, deploy) | kl-system-analyst |
| `doc/bpmn/` | Diagram proses & alur status | kl-system-analyst |
| `doc/uiux/` | Spesifikasi layar & mockup HTML (web + HP), `DESIGN_SYSTEM.md` | kl-uiux-expert |
| `doc/bugs-list/` | `BUG_LOG.md`, hasil uji | kl-qa |
| `doc/file-requirement/` | Bahan mentah dari pemilik — **tidak pernah di-commit** | pemilik |
| `web/kakilima/` | Backend Laravel Rust: REST API `/api/v1`, portal Admin (Inertia/React), WebSocket, worker, migration & seeder, `openapi/openapi.yaml` | kl-api, kl-web, kl-db |
| `mobile/kakilima-mob-cust/` | App Flutter **Pembeli** (`id.kakilima.customer`, "KAKI LIMA") — repo git sendiri | kl-mobile |
| `mobile/kakilima-mob-merchan/` | App Flutter **Pedagang** (`id.kakilima.merchant`, "KAKI LIMA Pedagang") — repo git sendiri | kl-mobile |
| `mobile/kakilima-mob-core/` | Paket Flutter bersama `kakilima_core` (klien API hasil generate, tema, widget, auth) — repo git sendiri | kl-mobile |
| `deploy/`, `docker-compose*.yml` (hanya dev lokal), `.env.example` | Infrastruktur | kl-devops |

Folder `mobile/` diabaikan oleh repo root (`.gitignore`). Semua file `.env*` kecuali `.env.example` **tidak pernah di-commit**.

## Keputusan teknis (default — ubah di sini bila berbeda)

- **Backend:** **Laravel Rust** (crate `laravel-rust`, **dikunci 0.7.0** di `Cargo.lock` (KPT-172); naik versi hanya lewat panduan upgrade resmi `docs/upgrade.md` + uji regresi penuh), Rust stable 1.99+, di atas Axum + Tokio. Satu program di `web/kakilima/` melayani API `/api/v1`, portal Admin, WebSocket (Reverb), dan worker antrian.
  - Logika bisnis di modul service yang **tidak bergantung framework**; handler/route tipis. Cadangan bila framework bermasalah: Axum murni dengan struktur lapisan yang sama.
  - **Wajib** membaca dokumentasi resmi sebelum menulis kode: repo `github.com/laravel/rust-framework`, cabang `0.x`, folder `docs`. Info dari artikel pihak ketiga dicek ulang ke sumber itu.
  - CLI `laravel` harus menampilkan "Laravel CLI" pada `laravel --version`; bila tidak, yang terpanggil adalah installer PHP (Herd) — perbaiki PATH dulu.
- **Auth:** HP memakai **token Bearer lewat request guard sendiri** yang meniru desain token resmi 0.7.0 (token resmi hanya untuk pengguna session guard = Admin; tabel `tbs_personal_access_tokens`, hash SHA-256, `RequireScopes` bawaan) (Bearer, tersimpan ter-hash, scope per app `pembeli` / `pedagang`, berlaku 180 hari, diperpanjang selama dipakai, cabut per perangkat / semua). Portal Admin memakai **session cookie** (email + sandi + throttle).
- **Portal Admin:** **Inertia + React + TypeScript + Tailwind** (Vite). Bukan Blade. Klien TypeScript di-generate dari spec OpenAPI.
- **Database:** **PostgreSQL 16**, database `kakilima`, role aplikasi `kakilima_app`. Prefiks tabel: `tbm_` master, `tbr_` transaksi, `tbh_` riwayat/log, `tbs_` sistem/pengaturan, `v_` view (PLAN-01 §5.0). Tipe: `timestamptz` (UTC), `numeric`, `jsonb`, enum = `varchar` + CHECK. Tanpa PostGIS di rilis 1 (haversine + index bounding box `(lat, lng)`). Migration tidak pernah membutuhkan superuser.
- **Antrian & jadwal:** antrian driver **database** (tanpa Redis); scheduler lewat cron `schedule:run` tiap menit.
- **Kontrak API:** **OpenAPI spec-first** di `web/kakilima/openapi/openapi.yaml`. Ubah spec **dulu**, baru kode. Klien Dart (`kakilima_core`) dan TypeScript (portal) di-generate dari spec, **tidak pernah diedit manual**.
- **Mobile:** **dua app Flutter** (stable) — Pembeli dan Pedagang — plus paket bersama `kakilima_core`. Riverpod, go_router, dio. Android lebih dulu. Lokasi latar/geofence dan kanal notifikasi `kl_pesanan_baru` / `kl_lokasi` / `kl_sesi` **hanya di app Pedagang**. `google-services.json` dan keystore tidak pernah di-commit.
- **Peta & lokasi:** Google Maps SDK (bisa diganti OpenStreetMap); pencarian radius pakai koordinat lat/lng.
- **Notifikasi:** Firebase Cloud Messaging (FCM).
- **OTP:** dibuat & diverifikasi backend, dikirim lewat WhatsApp resmi dengan cadangan SMS.
- **File/foto:** storage lokal di dev, S3-compatible di produksi.

## Keamanan (wajib untuk semua agent)

- **Insiden:** server dev dibobol pada 18–21 Des 2026 (malware masuk lewat PostgreSQL yang terbuka ke internet). Server **belum dibangun ulang**. Lihat PLAN-01 §0.1.
- Server yang ada **hanya boleh** dipakai untuk **uji coba internal** (data dummy, kunci uji yang nanti diganti). Produksi / pilot dengan pengguna nyata **hanya** di server bersih atau yang sudah dibangun ulang.
- Pengembangan lokal memakai **PostgreSQL 16 di Docker Desktop laptop**, port hanya di-bind ke `127.0.0.1`.
- Setiap akses ke server **harus dengan izin eksplisit pengguna** dan **baca saja** kecuali disetujui. Jangan pernah mengganggu 3 aplikasi lain di server yang sama.
- Jangan pernah menyalin, menampilkan, mencatat ke log, atau meng-commit kredensial. Jangan pernah membaca file `.env.bak-*`. Tidak ada IP, password, atau kunci di dokumen mana pun.
- Port database **tidak pernah** dibuka ke internet. Aplikasi **tidak pernah** memakai superuser. Akses DB dari laptop ke server hanya lewat VPN atau SSH tunnel.

## Tim agent (`.claude/agents/`)

| Agent | Tugas pokok | Boleh ubah kode? |
|---|---|---|
| kl-system-analyst | Aturan bisnis, BPMN, alur status, analisis dampak, rencana fitur | Tidak, hanya dokumen |
| kl-uiux-expert | Spesifikasi layar & mockup HTML web + HP, review screenshot | Tidak, hanya mockup |
| kl-db | Skema PostgreSQL: migration, index, seeder, data master | Ya, migration & seeder di `web/kakilima/` |
| kl-api | REST API mobile: spec OpenAPI, endpoint, auth token, logika proses (service), FCM | Ya, API & service di `web/kakilima/` |
| kl-web | Portal admin Inertia/React: halaman, dashboard, menu, aset | Ya, portal admin di `web/kakilima/` |
| kl-mobile | Dua app Flutter + `kakilima_core`: layar pembeli & pedagang, peta, notifikasi, build APK | Ya, `mobile/` |
| kl-qa | Review independen, uji kontrak & keamanan, menjalankan checklist uji, mencatat bug | Tidak, hanya `doc/bugs-list/` |
| kl-tech-writer | Status rencana, changelog, indeks dokumen, panduan pengguna | Tidak, hanya dokumen |
| kl-devops | Dev lokal (Docker Desktop), build, systemd/Nginx di server, CI, panduan deploy | Ya, file deploy & config |

## Alur kerja fitur

1. **kl-system-analyst** menulis rencana di `doc/project-plan/PLAN-<nn>-<slug>.md` (aturan, alur status, dampak, checklist uji & deploy).
2. **kl-uiux-expert** membuat spesifikasi + mockup di `doc/uiux/`.
3. **kl-db** → **kl-api** (tulis/ubah `openapi.yaml` lebih dulu, lalu kode) → **kl-web** / **kl-mobile** mengimplementasikan sesuai rencana dengan klien hasil generate dari spec.
4. **kl-qa** mereview & menjalankan checklist (termasuk uji kontrak terhadap spec dan uji keamanan), mencatat bug di `doc/bugs-list/BUG_LOG.md`.
5. **kl-tech-writer** memperbarui status rencana, `CHANGELOG.md`, dan panduan pengguna.
6. **kl-devops** menyiapkan rilis (deploy produksi ditahan sampai server bersih, PLAN-01 D00).

## Konvensi bersama

- **Pedagang adalah orang awam teknologi — buat sesimpel mungkin.** Aksi harian cukup 1 ketukan, isian wajib minimal, fitur lanjutan mati secara default, pedagang boleh dibantu Admin. Lihat prinsip PR-01..05 di `USER_REQUIREMENTS.md` §1.1; setiap desain layar, API, dan alur wajib mengikutinya.
- Bahasa dokumen & UI: Bahasa Indonesia. Nama tabel/kolom/kode: bahasa Inggris snake_case (DB & Rust) / camelCase (Dart & TypeScript); tabel memakai prefiks `tbm_`/`tbr_`/`tbh_`/`tbs_`/`v_`.
- Status pesanan, Open PO, dan request barang mengikuti definisi di `doc/bpmn/` — jangan menambah status tanpa memperbarui dokumen itu.
- Kontrak API hanya di `openapi.yaml`; kode hasil generate tidak diedit manual.
- Jangan commit kredensial; gunakan `.env` (contoh tanpa nilai rahasia di `.env.example`). Lihat bagian **Keamanan**.

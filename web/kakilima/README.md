# KAKI LIMA — backend (`web/kakilima/`)

Satu program Laravel Rust untuk REST API `/api/v1` (app Pembeli & Pedagang), portal Admin
(Inertia + React), WebSocket, dan worker antrian. Rencana & aturan: `doc/project-plan/PLAN-01-fondasi.md`,
aturan kerja & keamanan: `CLAUDE.md` di root proyek.

## Versi yang dikunci

| Komponen | Versi | Di mana dikunci |
|---|---|---|
| Crate `laravel-rust` | **tepat 0.5.0** | `Cargo.toml` (`version = "=0.5.0"`) + `Cargo.lock` (di-commit) |
| Rust | stable ≥ 1.99 (diuji 1.101.0) | `rust-version` di `Cargo.toml` |
| PostgreSQL | 16 (image `postgres:16`) | `docker-compose.dev.yml` |
| Laravel CLI | 0.2.7 | — (alat bantu, bukan dependensi) |

Fitur crate yang aktif: bawaan (`inertia`, `minijinja`) + `database-postgres`, `reverb` (WebSocket
nanti), `s3` (storage produksi). `redis` dan `sqs` dari starter dimatikan (antrian & cache memakai
driver database, tanpa Redis).

Naik versi framework **hanya** lewat keputusan tercatat dan panduan upgrade resmi
(`docs/upgrade.md` di repo `laravel/rust-framework`). Setelah `cargo update`, pastikan:

```shell
cargo tree -i laravel-rust --depth 0   # harus: laravel-rust v0.5.0
```

Dokumentasi resmi yang dipakai: repo `github.com/laravel/rust-framework`, **tag `v0.5.0`**, folder
`docs/` (cabang `0.x` sudah berisi fitur yang belum dirilis — jangan dipakai sebagai acuan 0.5.0).

## Prasyarat (laptop Windows)

- Rust (rustup), Node.js LTS, Git, Docker Desktop.
- Laravel CLI: `laravel --version` harus mencetak `Laravel CLI ...`. Bila yang muncul installer PHP
  (Herd), panggil dengan path lengkap `%USERPROFILE%\.laravel\bin\laravel.exe` atau perbaiki PATH.
  Tanpa CLI pun semua perintah bisa lewat `cargo run -- <perintah>`.
- Bila `cargo` tidak dikenal di terminal, tambahkan `%USERPROFILE%\.cargo\bin` ke PATH
  (Git Bash: `export PATH="$HOME/.cargo/bin:$PATH"`).

## Menjalankan di dev

### 1. Isi `.env` (sekali)

```shell
cp .env.example .env
```

Ganti tiga nilai `<ganti-...>` (`PG_SUPERUSER_PASSWORD`, `DB_APP_PASSWORD`, `DB_TEST_PASSWORD`) dengan
password acak berbeda, hanya huruf/angka (mis. `openssl rand -hex 24`). Isi `APP_KEY` (proyek yang dibuat
dengan `laravel new` sudah terisi).

Buat juga `.env.testing` untuk `cargo test` (role uji terpisah, lihat di bawah):

```ini
APP_ENV=testing
APP_URL=http://127.0.0.1:8000
DB_CONNECTION=postgres
DATABASE_URL=postgres://kakilima_test:<DB_TEST_PASSWORD>@127.0.0.1:5433/kakilima_test
```

`.env` dan `.env.testing` **tidak pernah di-commit** (sudah di `.gitignore`).

### 2. Nyalakan PostgreSQL lokal

```shell
docker compose -f docker-compose.dev.yml up -d
docker compose -f docker-compose.dev.yml ps        # status: healthy
```

- Port hanya di-bind ke **`127.0.0.1:5433`** (tidak bentrok dengan PostgreSQL lain di 5432, tidak
  terbuka ke jaringan).
- Saat volume pertama kali dibuat, `docker/postgres-init/01-roles.sh` membuat:
  - `kakilima_app` — role aplikasi, `NOSUPERUSER NOCREATEDB NOCREATEROLE`, pemilik database `kakilima`,
    `CONNECT` dicabut dari `PUBLIC`. Aplikasi **tidak pernah** memakai superuser.
  - `kakilima_test` — role **khusus uji lokal** dengan `CREATEDB`, karena `refresh_database` membuat
    salinan database bernomor (`kakilima_test_1`, ...) untuk tiap test paralel. Tidak ada di server.
- Mengganti password di `.env` setelah volume dibuat **tidak** mengubah password di database. Untuk
  memulai dari nol (data lokal hilang): `docker compose -f docker-compose.dev.yml down -v`, lalu `up -d`.

### 3. Migrasi

```shell
laravel migrate            # atau: cargo run -- migrate
laravel migrate:status
```

### 4. Server dev

```shell
laravel dev                # aplikasi + worker antrian + Vite, rebuild otomatis
# atau hanya server HTTP:
cargo run
```

Server mendengarkan **`127.0.0.1:8000`** (`SERVER_HOST`/`SERVER_PORT` di `.env`). Cek:

```shell
curl http://127.0.0.1:8000/api/v1/health
# {"status":"ok","db":"ok"}   (503 {"status":"error","db":"error"} bila database mati)
```

`/up` adalah health route bawaan framework (tanpa cek database).

## Verifikasi sebelum menyerahkan pekerjaan

```shell
cargo build
cargo test
cargo clippy -- -D warnings
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Spec API dicek dengan Redocly: `npx @redocly/cli@2 lint openapi/openapi.yaml`.

## Struktur yang relevan

| Path | Isi |
|---|---|
| `openapi/openapi.yaml` | Kontrak API `/api/v1` (spec-first, sumber kebenaran; pemilik kl-api) |
| `src/routes/api.rs` | Route API; prefiks `/api/v1` diatur `api_prefix` di `src/app.rs` |
| `src/http/handlers/` | Handler tipis (mis. `health.rs`) |
| `src/http/api_errors.rs` | Format error API `{"message","code","errors"}` (PLAN-01 §7.1) |
| `database/migrations/` | Migration (pemilik kl-db) |
| `docker-compose.dev.yml`, `docker/postgres-init/` | PostgreSQL 16 lokal |
| `tests/` | Test (`#[laravel::test]`) |

## Keamanan

- Jangan commit `.env*` (kecuali `.env.example`), kunci, atau `google-services.json`.
- Jangan mencatat token, kode OTP, password, atau isi `.env` ke log.
- Database server tidak dipakai untuk pengembangan; port database tidak pernah dibuka ke internet.

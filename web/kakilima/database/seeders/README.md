# Seeder KAKI LIMA

Semua seeder di folder ini **idempoten** (upsert) dan hanya berisi **data master**, jadi aman untuk
produksi, kecuali `demo_cari*` (data uji dev/staging, lihat bawah). Data uji tidak boleh ditambahkan ke seeder `database`.

| Perintah | Isi | Sumber |
|---|---|---|
| `laravel db:seed` | `database` = `categories` → `reason_options` → `settings` → `admins` | PLAN-01 §10.1–§10.4, §6.5, §6.5.1 |
| `laravel db:seed areas` | Kode wilayah Kemendagri ke `tbm_areas` (± 91.600 baris, ± 10 detik) | Lihat di bawah |
| `laravel db:seed demo_cari` | **Data uji dev/staging** PLAN-03: 11 lapak skenario (Bandung, Jakarta, Makassar WITA, Jayapura WIT; terverifikasi, 2 tempat, tanpa tempat, NONAKTIF, menunggu, akun nonaktif, kontak disembunyikan, antar 1 km) | PLAN-03 §10 |
| `laravel db:seed demo_cari_volume` | **Data uji dev/staging** PLAN-03: 10.000 lapak terverifikasi + 13.000 tempat di ± 13 × 16 km Bandung + **2.000 sesi live** (1.000 Keliling, 1.000 Mangkal di tempat utama; posisi 0–9 menit lalu) (± 3 detik) | PLAN-03 DB3-3, U3-30; PLAN-02 DU2-5 |

Sejak PLAN-02, `demo_cari` juga mengisi **katalog** (DU2-1: 3 lapak × 4 produk — 2 Habis, 1 tanpa foto, 1 disembunyikan Admin, 1 hitung stok = 0 — plus lapak Surabaya dengan 200 produk), **jadwal tempat** (DU2-2: Sayur Bu Tini Sen–Jum 06.00–10.00 dan Sab 18.00–02.00 lintas tengah malam; jadwal WITA), lapak Surabaya dengan **10 tempat**, dan lapak WITA bersumber zona `OTOMATIS` (DU2-3). Produk "disembunyikan Admin" memakai akun `admin.data-uji@kakilima.invalid` yang **nonaktif dan tanpa hash sandi sah** (tidak bisa masuk portal). Foto produk menunjuk path `seed/demo/products/...` tanpa berkas.

| `laravel db:seed demo_sesi` | Isi |
|---|---|
| | `demo_cari` + 5 lapak **sesi live** di Sukajadi (PLAN-03 §10): Keliling segar (bisa antar sekarang), Keliling posisi 11 menit lalu, Mangkal, Mangkal keluar radius 6 menit tanpa jawaban, Istirahat Keliling. Waktu relatif terhadap saat dijalankan — **jalankan ulang untuk menyegarkan**. Terpisah dari `demo_cari` karena uji PLAN-03 Tahap A menghitung lapak sekitar Sukajadi |

Perintah `sesi:simulasi` (DU2-4, sesi bergerak) bukan seeder dan dibuat bersama modul domain sesi.

Seeder `demo_*` **tidak** dipanggil `db:seed` default dan menolak berjalan bila `APP_ENV` bukan
`local`/`testing`/`staging`. Nomor HP dummy memakai awalan `+62800` (bukan awalan seluler yang terpakai);
menjalankan ulang tidak menggandakan data. Uji kinerja: `cargo test --test perf_browse -- --ignored --nocapture`
(memakai DB test, tidak menyentuh DB dev).

Di server (tanpa CLI `laravel`) jalankan biner aplikasi: `./kakilima db:seed --force` dan
`./kakilima db:seed areas --force`.

## Variabel `.env`

| Variabel | Dipakai | Catatan |
|---|---|---|
| `ADMIN_SEED_NAME`, `ADMIN_SEED_EMAIL` | `admins` | Wajib. Email disimpan huruf kecil |
| `ADMIN_SEED_PASSWORD` | `admins` | Wajib saat admin awal belum ada, minimal 10 karakter. Akun dibuat `SUPER_ADMIN` dengan `must_change_password = true`. Bila email sudah terdaftar, seeder tidak mengubah apa pun (sandi yang sudah diganti tidak ditimpa), jadi sandi boleh dihapus dari `.env` setelah admin awal dibuat. Nilai sandi tidak pernah dicetak ke log |
| `KONTAK_WA_ADMIN` | `settings` | Nilai awal `kontak.wa_admin` (E.164). Kosong = disimpan JSON `null` + peringatan; seed ulang setelah diisi akan mengisinya selama Admin belum mengubahnya |
| `AREA_DATA_DIR` | `areas` | Default `storage/app/seed/wilayah` (folder `storage/app` di-ignore git) |

Aturan idempoten: kategori hanya ditambah bila belum ada (perubahan Admin tidak ditimpa); alasan
di-upsert per `reason_group` + `code` (label & urutan mengikuti dokumen, `is_active` tidak disentuh);
parameter di-upsert per `code`: metadata (label, arti, rentang, step, satuan, publik) disegarkan
dari dokumen, **`value` tidak ditimpa** kecuali masih JSON `null`.

## Data wilayah (`areas`) — sumber & lisensi

| Data | Repo & versi yang dipakai | Lisensi | Isi |
|---|---|---|---|
| Kode & nama wilayah (wajib) | [`cahyadsn/wilayah`](https://github.com/cahyadsn/wilayah) berkas `db/wilayah.sql`, commit `d68e8d5516f969d1905d0b2940f20034becb0db7` (13 Feb 2026) | **MIT** (Copyright (c) 2017-2025 Cahya DSN) | 38 provinsi, 514 kab/kota, 7.285 kecamatan, 83.762 desa/kelurahan. Header berkas: Kepmendagri No 300.2.2-2138 Tahun 2025 (README repo menyebut 300.2.2-2430 Tahun 2025) |
| Titik pusat (opsional) | [`cahyadsn/wilayah_boundaries`](https://github.com/cahyadsn/wilayah_boundaries) folder `db/prov`, `db/kab`, `db/kec` (dan opsional `db/kel/**`), commit `2c0d8c791af7ca55ee06d17b8f34813e8e6bf1b1` (26 Okt 2026) | **MIT** (Copyright (c) 2024 Cahya DSN). Asal poligon (sumber peta yang dipakai penulis) **tidak disebutkan** di repo — perlu dikonfirmasi pemilik sebelum produksi | `lat`/`lng` centroid poligon yang disederhanakan |

Kode wilayah sendiri adalah isi Keputusan Mendagri (dokumen pemerintah); lisensi MIT berlaku untuk
kompilasi/berkas dari repo di atas. Bila data ikut didistribusikan, sertakan teks lisensi MIT-nya.

Data mentah **tidak di-commit** (besar: `wilayah.sql` 2,9 MB, titik pusat prov+kab+kec 23 MB, kelurahan
± 357 MB). Unduh ke `AREA_DATA_DIR`:

```shell
DIR=storage/app/seed/wilayah
mkdir -p "$DIR/boundaries"
curl -fsSL -o "$DIR/wilayah.sql" \
  https://raw.githubusercontent.com/cahyadsn/wilayah/d68e8d5516f969d1905d0b2940f20034becb0db7/db/wilayah.sql
sha256sum "$DIR/wilayah.sql"
# harus: c4c3396d9380d4edee072af1d9dff83573b574d7cd00a6562cf82e200e954031
```

Titik pusat (opsional): unduh semua berkas `db/prov/*.sql`, `db/kab/*.sql`, `db/kec/*.sql` dari
commit di atas ke `$DIR/boundaries/` (84 berkas, nama berkas dipertahankan; daftar berkas bisa
diambil dari `https://api.github.com/repos/cahyadsn/wilayah_boundaries/git/trees/2c0d8c791af7ca55ee06d17b8f34813e8e6bf1b1?recursive=1`).
Berkas kelurahan (`db/kel/<prov>/*.sql`) boleh ikut ditaruh di folder yang sama bila titik
kelurahan dibutuhkan.

Hasil impor dengan berkas prov+kab+kec: provinsi, kab/kota, dan kecamatan **punya** `lat`/`lng`;
desa/kelurahan **`lat`/`lng` kosong** (centroid kelurahan tidak diimpor). API (E19) dapat memakai
titik kecamatan induk (`parent_code`) sebagai pusat peta untuk kelurahan tanpa titik.

Keamanan: berkas unduhan hanya **dibaca sebagai teks** — importer mengambil baris berbentuk
`('kode','nama'...)` dan memeriksa bentuk kode (`NN`, `NN.NN`, `NN.NN.NN`, `NN.NN.NN.NNNN`) serta
batas koordinat Indonesia; isi SQL berkas **tidak pernah dijalankan**. Zona waktu diturunkan dari
kode provinsi (AT-15). Kode yang hilang dari sumber versi baru ditandai `is_active = false`
(tidak dihapus).

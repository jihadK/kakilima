# PLAN-01 Fondasi

| | |
|---|---|
| Status | Belum mulai |
| Versi | **1.5 — keputusan teknis D-01..D-28 atas temuan implementasi kl-db/kl-api (§12.3); rujukan dokumentasi framework dari tag `v0.5.0`** (2026-12-28) · 1.4 — keputusan mockup M-01..M-16 (§12.2), pembeli boleh melihat tanpa login (tamu), versi Flutter/Android, server lama hanya uji coba internal** (2026-12-25) · v1.3 (2026-12-25: stack Laravel Rust 0.5.0 + PostgreSQL 16 + Inertia/React + dua app Flutter, prefiks tabel, token bawaan, OpenAPI spec-first, deploy tanpa Docker; K-03..K-10, K-12..K-16 diputuskan; ganti nomor lewat Admin, E17/E18, 39 parameter) · v1.2: OTP WhatsApp + cadangan SMS, tautan aplikasi wa.me manual (tanpa QR/otomatis), zona waktu lapak WIB/WITA/WIT, 3 parameter baru, alasan tolak pesanan, kolom kontak & "Bisa antar sekarang" · v1.1: 3 parameter baru, tempat mangkal, kanal notifikasi prioritas tinggi & izin Android |
| Tanggal | 2026-12-28 |
| Ukuran | L (risiko naik karena framework baru 0.x, lihat RK-16) |
| Ketergantungan | — (plan pertama) |
| Acuan | [Arsitektur](../arsitektur/arsitektur-kakilima.html) (disetujui 2026-12-25) · [USER_REQUIREMENTS.md](USER_REQUIREMENTS.md) v1.4 · [DESIGN_SYSTEM.md](../uiux/DESIGN_SYSTEM.md) v2.2 · [STATUS_FLOW.md §4](../bpmn/STATUS_FLOW.md) · [BP-01](../bpmn/BP-01-registrasi-pedagang.md) · [BP-09](../bpmn/BP-09-admin.md) · [ROADMAP.md](ROADMAP.md) |
| Pelaksana | kl-uiux-expert → kl-db → kl-api → kl-web / kl-mobile → kl-qa → kl-tech-writer → kl-devops |

---

## 0. Stack teknis yang berlaku (v1.3)

Ringkasan dari [doc/arsitektur/arsitektur-kakilima.html](../arsitektur/arsitektur-kakilima.html). Rincian perintah kerja per agent ada di `CLAUDE.md` dan `.claude/agents/` (sudah diperbarui ke stack ini 2026-12-25). Sebelum menulis kode, pelaksana wajib membaca dokumentasi resmi Laravel Rust **dari tag versi yang dipakai** (saat ini tag `v0.5.0` di repo `laravel/rust-framework`, folder `docs`) — **bukan** cabang `0.x`, karena cabang itu bisa sudah berisi perubahan versi berikutnya; bila versi naik, rujukan ikut tag baru (v1.5); informasi dari artikel pihak ketiga harus dicek ulang ke sumber itu.

| Lapisan | Keputusan | Dampak ke plan ini |
|---|---|---|
| Backend | **Laravel Rust** (crate `laravel-rust`, **dikunci 0.5.0**, di atas Axum + Tokio, Rust 1.99+), satu program untuk API `/api/v1`, portal Admin, WebSocket, worker. Logika bisnis di modul service yang tidak bergantung framework. Cadangan: Axum murni dengan struktur lapisan sama | Semua aturan §3 ditulis di service, bukan di handler/route |
| Auth HP | **Personal Access Tokens bawaan** (`PersonalAccessToken::create`, Bearer, tersimpan ter-hash), scope berbeda app Pembeli vs app Pedagang, `expires_in` 180 hari, cabut per perangkat / semua | §7.2 E02, E03, E17, E18; AT-01 |
| Auth Admin | Session cookie (email + sandi + throttle) | §6 W01 |
| Portal Admin | **Inertia + React + TypeScript + Tailwind** (Vite), bawaan Laravel Rust. Bukan Blade. Next.js hanya untuk website publik nanti | §6 |
| Database | **PostgreSQL 16**, database `kakilima`. Prefiks: `tbm_` master, `tbr_` transaksi, `tbh_` riwayat/log, `tbs_` sistem/pengaturan, `v_` view. Tanpa PostGIS di rilis 1 (haversine + index bounding box) | §5 |
| Antrian / jadwal | Antrian driver **database** (tanpa Redis); scheduler lewat cron `schedule:run` tiap menit; workflow untuk tenggat (respons 5 menit, tawaran 15 menit, pengingat Open PO) | §8, §13.2 |
| Real-time | WebSocket bawaan (Reverb, protokol Pusher); cadangan polling 10–15 detik | Belum dipakai di PLAN-01; RK-17 |
| Kontrak API | **OpenAPI ditulis manual (spec-first)** di `web/kakilima/openapi/openapi.yaml`; klien TypeScript (Admin) dan Dart (HP) dibuat otomatis dari spec | §7 menjadi bahan spec; RK-18 |
| Mobile | **Dua app Flutter**: Pembeli (`kakilima-mob-cust`, `id.kakilima.customer`) dan Pedagang (`kakilima-mob-merchan`, `id.kakilima.merchant`) + paket bersama `kakilima_core` (`kakilima-mob-core`). Riverpod, go_router, dio. Izin lokasi latar & geofence hanya di app Pedagang | §9 layar per app; §7.3 kanal per app |
| Mobile build *(v1.4)* | **Flutter 3.50.4 / Dart 3.14.4** (stable terbaru saat diputuskan; dikunci di `pubspec.yaml` `environment` + `.fvmrc`/catatan versi, naik versi lewat keputusan tercatat). Android `compileSdk 36` (target SDK mengikuti syarat Play terbaru), `minSdk 26` (Android 8, NFR-05). **Product flavor `dev` / `prod`**: `dev` = `applicationIdSuffix ".dev"` (`id.kakilima.customer.dev`, `id.kakilima.merchant.dev`), nama tampil berakhiran " Dev", menunjuk ke API uji; `prod` tanpa akhiran. **Font dibundel** di `kakilima_core` (tidak diunduh saat runtime). Klien Dart dibuat dengan **openapi-generator `dart-dio`** dari `openapi.yaml`, ditaruh di `kakilima_core`, tidak diedit manual. Nama app: **"KAKI LIMA Pedagang"** (ikon dominan **cokelat**) dan **"KAKI LIMA"** untuk app Pembeli (ikon dominan **oranye**) | §9, §13.2 D09, D14, D29 |
| Deploy dev | Ubuntu 22.04 tanpa Docker, tanpa PostGIS, binary + systemd (`kakilima-web`, `kakilima-worker`) di `/var/www/kakilima/`, Nginx → 127.0.0.1:8000, alamat sementara `kakilima.<ip>.sslip.io` + Certbot. Build di laptop/CI. Server lama **hanya untuk uji coba internal**; production di server bersih (insiden 18–21 Des 2026, §0.1, D00) | §13.2, RK-21 |
| Dev lokal | PostgreSQL 16 di **Docker Desktop laptop**, port hanya di-bind ke `127.0.0.1`; database server **tidak** dipakai untuk pengembangan | §13.2 |

### 0.1 Insiden keamanan server dev (wajib dibaca sebelum deploy)

| Hal | Isi |
|---|---|
| Kejadian | 18–21 Des 2026 server dev terinfeksi malware (Kinsing + cryptominer) lewat PostgreSQL yang terbuka ke internet; penyerang membuat superuser palsu |
| Tindakan pemilik (21 Des) | Port database ditutup dari internet (S5 selesai); semua password DB & user OS diganti. Akses DB kini hanya lewat VPN WireGuard atau SSH tunnel; aplikasi di server memakai koneksi lokal; `pg_hba` membatasi akun aplikasi ke lokal + jaringan VPN, ke database masing-masing; superuser `postgres` hanya login lokal |
| Belum dilakukan | Bangun ulang server dari nol / pemeriksaan integritas data aplikasi lain (keputusan pemilik, T-01-f) |
| Akibat untuk PLAN-01 | Pengembangan & uji jalan di laptop (Docker). **Server lama hanya untuk uji coba internal** (data dummy, rahasia uji); production di server bersih (D00). Saat dibuka: akun DB `kakilima_app` dengan hak minimal (D04) dan hardening D19–D28 wajib |
| Aturan akses | Setiap akses ke server **dengan izin pengguna**; perintah baca saja kecuali disetujui; kredensial tidak pernah disalin/ditampilkan/disimpan ke repo, dokumen, chat, atau log; file `.env.bak-*` di server tidak boleh dibaca |

---

## 1. Latar & referensi

Semua plan berikutnya membutuhkan akun, peran, pedagang yang sudah terverifikasi, kategori, parameter sistem, dan saluran notifikasi. PLAN-01 menyiapkan fondasi itu, plus kerangka portal Admin, sehingga Admin sudah bisa mulai mendaftarkan pedagang (jalur utama, PR-03) sebelum fitur jualan selesai.

| Kode | Isi | Bagian di plan ini |
|---|---|---|
| — (user story) | P1..P8, D1..D6 tidak langsung; PLAN-01 adalah prasyarat semua story. D1/D2 sebagian (pedagang didaftarkan beserta data lapak) | — |
| UR-AKN-01..05 | Login OTP, dua jalur registrasi, verifikasi, ajukan ulang | §3, §5, §6 |
| UR-KAT-07 (kategori) | Master kategori | §5, §6 |
| UR-ADM-01, 03 (daftarkan), 04, 05 (dasar), 06, 09 | Portal Admin | §6 |
| UR-ADM-02 (kerangka) | Dashboard dengan kartu dasar | §6 |
| UR-NTF-01 (infrastruktur), UR-NTF-02 | FCM, token perangkat, kotak notifikasi | §5, §8 |
| BR-AMN-01, BR-AKN-01, BR-AKN-02, aturan parameter §5.1 | | §3 |
| BP-01 (jalur A & B), BP-09 (T0, T1, T2, T3, T5) | | §4 |

---

## 2. Ruang lingkup

### 2.1 Masuk lingkup

| # | Item |
|---|---|
| L1 | Login/daftar dengan nomor HP + OTP (aplikasi), satu nomor = satu akun, isi nama saat pertama kali |
| L2 | Peran: **Pembeli** (setiap akun), **Pedagang** (akun yang punya profil lapak), **Admin** (akun portal terpisah, peran `SUPER_ADMIN` / `ADMIN`). *(v1.3)* Dua app: **app Pembeli** dan **app Pedagang**; akun yang sama bisa masuk di keduanya (K-16) |
| L3 | BP-01 Jalur A: Admin mendaftarkan pedagang (langsung TERVERIFIKASI) + kirim tautan unduh aplikasi |
| L4 | BP-01 Jalur B: pedagang daftar sendiri dari aplikasi (MENUNGGU_VERIFIKASI), perbaiki & ajukan ulang bila ditolak |
| L5 | Verifikasi Admin: setujui, tolak dengan alasan, nonaktifkan, aktifkan kembali (+ riwayat) |
| L6 | Master kategori dagangan (Admin) + API daftar kategori |
| L7 | Parameter sistem tabel 5.1 + rentang nilai + riwayat perubahan + API konfigurasi aplikasi |
| L8 | Portal Admin: login, kerangka layout & menu, dashboard dasar, daftar & detail pedagang, pengguna (dasar), kategori, pengaturan sistem, akun admin |
| L9 | Registrasi token FCM, kirim push, kotak notifikasi di aplikasi, kanal notifikasi Android |
| L10 | Audit trail perubahan oleh Admin ("oleh Admin") dan riwayat status verifikasi |
| L11 | Standar API bersama: envelope, kode error, pagination, format waktu & uang, rate limit, versi aplikasi minimum |
| L12 | *(v1.4, M-07)* **Mode tamu di app Pembeli**: app dibuka langsung ke Beranda/peta tanpa login; login diminta hanya saat aksi yang butuh akun (AT-20). PLAN-01 menyiapkan kerangka, gerbang login, dan kebijakan endpoint publik (§7.1a); isi peta di PLAN-03 |
| L13 | *(v1.4, M-06, M-08)* Layar izin lokasi app Pembeli (H06·L) dan pilihan wilayah dengan mengetik nama kelurahan/daerah bila izin ditolak (H15, E19) |

### 2.2 Di luar lingkup (plan lain)

| Item | Plan |
|---|---|
| Katalog produk & katalog awal yang diisikan Admin (BP-01 langkah A2) | PLAN-02 |
| Jadwal titik mangkal, beberapa titik mangkal, Mulai/Berhenti Jualan, mode Keliling/Mangkal, geofence & "Anda pindah tempat?", kirim lokasi | PLAN-02 |
| Layar penuh pesanan baru (memakai kanal & izin yang disiapkan PLAN-01) | PLAN-04 |
| Efek "hentikan sesi berjualan" saat pedagang dinonaktifkan (kolom `selling_status` sudah disiapkan; PLAN-01 cukup menyetelnya `OFFLINE`) | PLAN-02 |
| Peta & pencarian | PLAN-03 |
| Rekam jejak pembeli, tingkat penyelesaian | PLAN-04 |
| Blokir memesan (`users.order_blocked_until`), buka blokir, laporan masalah | PLAN-07 |
| Dashboard Admin lengkap, cari pesanan | PLAN-08 |
| 2FA Admin, Play Integrity | Rilis 2 (usulan) |

---

## 3. Aturan bisnis yang berlaku

### 3.1 Aturan dari USER_REQUIREMENTS

| ID | Aturan | Penerapan di PLAN-01 |
|---|---|---|
| BR-AMN-01 | Setiap akun wajib nomor HP terverifikasi OTP; satu nomor satu akun | `users.phone` unik (format E.164), `phone_verified_at` diisi saat OTP pertama berhasil |
| BR-AKN-01 | Didaftarkan Admin → langsung TERVERIFIKASI; daftar sendiri wajib diverifikasi | `registration_channel` = `ADMIN` / `MANDIRI` menentukan status awal |
| BR-AKN-02 | Dinonaktifkan Admin → sesi dihentikan, tidak tampil; pesanan aktif tetap dapat diselesaikan | Set `verification_status = NONAKTIF`, `selling_status = OFFLINE`. Pedagang tetap bisa login (lihat AT-07) |
| BR-LOK-05 | Hanya TERVERIFIKASI yang dapat memulai sesi | PLAN-01 menyediakan `seller.can_start_selling` di `/me`; penegakan di PLAN-02 |
| §5.1 | Parameter hanya diubah Admin; dicatat (lama, baru, siapa, kapan); berlaku untuk transaksi **yang dibuat setelah** perubahan; dibatasi rentang wajar | §6.6 rentang per parameter; riwayat di `system_parameter_histories`; lihat AT-10 |
| NFR-07 | Token, akses data milik sendiri, foto ≤ 5 MB | Personal Access Token bawaan Laravel Rust (Bearer, ter-hash, ber-scope per app), pemeriksaan pemilik di service, validasi upload |
| NFR-09, BR-WKT-01..06 | Bahasa Indonesia, Rupiah; zona waktu menyesuaikan lapak (v1.3) | Lihat §5.1 konvensi, AT-15 |

### 3.2 Aturan turunan PLAN-01 (keputusan analis, dapat dikoreksi pemilik produk)

| ID | Aturan |
|---|---|
| AT-01 | *(diubah v1.3)* Satu akun (`tbm_users`) dapat menjadi pembeli **dan** pedagang (K-16: satu nomor satu akun). Pedagang = akun yang memiliki baris `tbm_seller_profiles`. Akun yang sama bisa masuk di **app Pembeli** maupun **app Pedagang**; tiap app menerima token dengan scope sendiri (`pembeli` / `pedagang`). Endpoint pembeli hanya menerima scope `pembeli`, endpoint pedagang hanya scope `pedagang` (403 `TIDAK_DIIZINKAN`). Di app Pedagang, akun tanpa profil pedagang langsung diarahkan ke pendaftaran (H08). App Pembeli menyediakan tautan "Jualan di KAKI LIMA" ke Play Store app Pedagang |
| AT-02 | Nomor HP dinormalisasi ke E.164: `0812…`, `62812…`, `+62812…`, `812…` → `+62812…`. Hanya nomor seluler Indonesia yang diterima di rilis 1: diawali `+628`, **9–12 digit setelah `+62`** (= 10–13 digit dalam format lokal dengan `0` di depan, mis. `0812-3456-7890` = 12 digit lokal) *(v1.5, D-09: koreksi angka sebelumnya)* |
| AT-03 | Kode OTP 6 digit, berlaku 5 menit, sekali pakai; kode baru membatalkan kode lama. Disimpan dalam bentuk hash. Batas permintaan & salah di §5.4 |
| AT-04 | Pengguna baru cukup mengisi **nama** setelah OTP (1 isian). Pedagang jalur A tidak ditanya apa pun karena nama sudah diisi Admin |
| AT-05 | Admin mendaftarkan nomor yang sudah punya akun pembeli → profil pedagang ditautkan ke akun itu (tidak membuat akun baru). Bila nomor sudah punya profil pedagang → ditolak dengan pesan berisi status profil yang ada dan tautan ke detailnya |
| AT-06 | Data pendaftaran mandiri boleh diubah selama `MENUNGGU_VERIFIKASI` (status tetap, urutan antrian tetap) dan saat `DITOLAK` (mengirim ulang mengubah status ke `MENUNGGU_VERIFIKASI`). Tidak bisa diubah pedagang sendiri lewat endpoint registrasi saat `TERVERIFIKASI` / `NONAKTIF` (perubahan data lapak lewat PLAN-02) |
| AT-07 | Pedagang `NONAKTIF` tetap bisa login, melihat & menyelesaikan pesanan aktif (BR-AKN-02), dan memakai app Pembeli; tidak bisa Mulai Jualan dan tidak tampil ke pembeli. Layar pedagang menampilkan alasan + tombol WhatsApp Admin |
| AT-08 | **Akun** yang dinonaktifkan Admin (`users.deactivated_at` terisi, berlaku untuk pembeli maupun pedagang, mis. penipuan) tidak bisa login; semua token dicabut. Ini atribut akun, **bukan** status baru di STATUS_FLOW |
| AT-09 | Kategori yang sudah dipakai lapak tidak dapat dihapus, hanya dinonaktifkan. Kategori nonaktif tidak muncul di pilihan baru; lapak yang memakainya tetap tampil sampai kategorinya diganti Admin |
| AT-10 | Agar perubahan parameter hanya berlaku untuk transaksi baru, setiap plan berikutnya wajib **menyimpan tenggat/nilai hasil perhitungan pada saat transaksi dibuat** (mis. `orders.response_deadline_at`), bukan membaca ulang parameter saat timer berjalan. Parameter perilaku aplikasi (interval lokasi, radius peta) berlaku segera setelah aplikasi memuat ulang konfigurasi |
| AT-11 | Foto KTP disimpan di penyimpanan **privat**, hanya dapat dilihat Admin lewat URL bertanda tangan berumur pendek; setiap akses dicatat di audit. Pedagang jalur A tidak wajib foto KTP (BP-01) |
| AT-12 | Satu lapak = **satu kategori utama** di rilis 1 (dipakai filter pencarian). Kategori per produk opsional (PLAN-02) |
| AT-13 | Tipe lapak: `KELILING`, `MANGKAL`, atau `KEDUANYA` (glosarium: "atau keduanya"). Sejak v1.2 tipe lapak hanya menentukan **mode awal sesi pertama** dan label profil; selama berjualan semua pedagang boleh berganti mode (BR-LOK-07, BR-LOK-09; Keduanya → Mangkal) |
| AT-14 | Titik mangkal di form jalur A **opsional**. Bila kosong, PLAN-02 memakai lembar "Jualan di sini?" saat Mulai Jualan (BR-LOK-09, PR-05) |
| AT-15 | *(v1.2, K-11)* Zona waktu lapak (`seller_profiles.timezone`) diisi otomatis: jalur A dari titik mangkal utama (bila kosong: `Asia/Jakarta`); jalur B dari header `X-Timezone` HP saat mendaftar (bila bukan salah satu dari tiga zona Indonesia: `Asia/Jakarta`). PLAN-02 memperbaruinya dari posisi pertama saat Mulai Jualan **selama `timezone_source` ≠ `ADMIN`**. Penentuan zona dari koordinat memakai batas provinsi (WIB: Sumatra, Jawa, Kalimantan Barat & Tengah; WITA: Bali, NTB, NTT, Kalimantan Selatan/Timur/Utara, Sulawesi; WIT: Maluku, Papua) lewat data batas wilayah/zona; Admin dapat mengoreksi di W04/W05 |
| AT-16 | *(v1.2, T6)* `seller_profiles.show_contact` default **true**: nomor pedagang dapat dihubungi dari Detail Lapak; pedagang mematikannya di Pengaturan Lapak (PLAN-02) |
| AT-17 | *(v1.2)* `seller_profiles.delivery_available_now` (sakelar "Bisa antar sekarang") disiapkan di PLAN-01, dipakai PLAN-02/04; nilai disalin dari `delivery_enabled` setiap Mulai Jualan |
| AT-18 | *(v1.3, K-15)* **Ganti nomor HP lewat Admin:** di W07 Admin mengisi nomor baru (harus belum dipakai akun lain) → disimpan sebagai `pending_phone` berlaku 24 jam. Pengguna lalu masuk di app dengan **nomor baru + OTP**; bila OTP benar dan nomor cocok dengan `pending_phone`, akun lama terbuka, `phone` diganti, semua token lama dicabut, tercatat audit. Admin tidak pernah melihat kode OTP |
| AT-20 | *(v1.4, M-07)* **Tamu (app Pembeli tanpa login)** boleh: melihat Beranda/peta, daftar & Detail Lapak, katalog, kategori, mencari, memilih wilayah. **Wajib login (gerbang H02)**: memesan / checkout, Open PO, request barang, melihat Pesanan & Notifikasi, menu Akun, melaporkan masalah, dan (DIPUTUSKAN 2026-12-25, T-01-h) **tombol telepon/WA pedagang**. Setelah login berhasil, app kembali ke layar & aksi yang diminta (keranjang tetap tersimpan lokal). Tamu tidak punya token, tidak mendaftarkan token FCM, tidak menerima push. App Pedagang **selalu** wajib login |
| AT-21 | *(v1.4, M-01)* Izin notifikasi ditolak di app Pedagang **tidak menghalangi** pedagang melanjutkan; Beranda pedagang menampilkan **pengingat tetap** (kartu kecil "Nyalakan notifikasi agar pesanan berbunyi" + tombol ke pengaturan) sampai izin diberikan. App Pembeli: ditolak = lanjut tanpa pengingat tetap |
| AT-22 | *(v1.4, M-02)* Akun jalur A pada login pertama di app Pedagang melihat **kartu sambutan "Lapak Anda sudah siap"** di Beranda **sekali** (hilang setelah ditutup / ketuk aksi). Penanda disimpan di server (`tbm_seller_profiles.welcome_seen_at`) agar tidak muncul lagi setelah ganti HP |
| AT-23 | *(v1.4, M-04)* Foto lapak dan foto KTP (H08, W04/W05) boleh dari **kamera atau galeri**. Server tetap memvalidasi jenis & ukuran, mengompres, dan membuang metadata EXIF (lokasi) sebelum disimpan |
| AT-24 | *(v1.4, M-14)* Jalur A: Admin **boleh** (opsional) mengunggah foto KTP di W04/W05 setelah pedagang menyetujui secara lisan; disimpan privat seperti AT-11. Bila tidak ada, W05 menampilkan **"Tidak ada foto KTP"** |
| AT-25 | *(v1.4, M-12)* Setujui di W06 = **1 klik**, lalu muncul toast **"Disetujui · Batalkan" selama 5 detik**. Permintaan V3 baru dikirim ke server setelah 5 detik berlalu (Batalkan = tidak ada yang dikirim, tidak ada push, tidak ada riwayat). Bila Admin pindah halaman/menutup tab sebelum 5 detik, portal mengirim V3 seketika. Tolak tetap lewat dialog alasan |
| AT-26 | *(v1.4, M-16)* Ganti kata sandi Admin (W12) atau reset sandi oleh SUPER_ADMIN (W11) **mengeluarkan semua sesi lain** akun Admin itu (sesi saat ini tetap untuk W12; untuk reset, semua sesi akun target dicabut). Tercatat `tbh_audit_logs` |
| AT-27 | *(v1.4, M-03, M-11)* Menu & tab milik plan berikutnya **disembunyikan**, tidak ditampilkan "segera hadir": app Pedagang tanpa tab Pesanan/Dagangan di PLAN-01; app Pembeli tanpa tab Pesanan sampai PLAN-04; portal hanya menampilkan menu PLAN-01 (Verifikasi menjadi menu tersendiri dengan badge, M-10). Tiap plan menambah menunya sendiri |
| AT-28 | *(v1.4, M-08)* Izin lokasi ditolak di app Pembeli → pembeli memilih wilayah dengan **mengetik nama kelurahan/daerah** (H15); titik pusat wilayah dipakai sebagai pusat peta & pencarian. Pilihan disimpan lokal dan bisa diganti dari Beranda. Tidak ada notifikasi sambutan untuk pembeli (M-09) |
| AT-19 | *(v1.3, K-12)* Token HP berlaku 180 hari (`expires_in`). Agar pedagang tidak dipaksa login ulang (PR-05), app memanggil **E18 perpanjang token** saat dibuka bila sisa masa berlaku < 30 hari; token lama dicabut setelah token baru terbit. Token yang 180 hari tidak dipakai otomatis kedaluwarsa |

---

## 4. Alur proses & status

### 4.1 Status verifikasi pedagang (`seller_profiles.verification_status`)

Memakai **STATUS_FLOW §4 tanpa perubahan**: `MENUNGGU_VERIFIKASI`, `TERVERIFIKASI`, `DITOLAK`, `NONAKTIF`. Kode transisi di bawah hanya penomoran rujukan untuk API & uji (tidak menambah status).

| # | Dari | Ke | Pelaku | Syarat | Efek sistem |
|---|---|---|---|---|---|
| V1 | — | TERVERIFIKASI | Admin | Jalur A; nomor belum punya profil pedagang | Buat/tautkan akun; `verified_at`, `verified_by`; kirim tautan unduh (§8.1) |
| V2 | — | MENUNGGU_VERIFIKASI | Pedagang | Jalur B; akun belum punya profil pedagang; isian lengkap | `submitted_at`; badge antrian Admin bertambah |
| V3 | MENUNGGU_VERIFIKASI | TERVERIFIKASI | Admin | — | Push `VERIFIKASI_DISETUJUI` |
| V4 | MENUNGGU_VERIFIKASI | DITOLAK | Admin | Alasan dipilih dari daftar (+ catatan opsional) | Push `VERIFIKASI_DITOLAK` dengan alasan |
| V5 | DITOLAK | MENUNGGU_VERIFIKASI | Pedagang | Kirim ulang data perbaikan | `submitted_at` diperbarui; masuk antrian lagi |
| V6 | TERVERIFIKASI | NONAKTIF | Admin | Alasan dipilih dari daftar | `selling_status = OFFLINE`; cabut dari pencarian; push `PEDAGANG_DINONAKTIFKAN` |
| V7 | NONAKTIF | TERVERIFIKASI | Admin | — | Push `PEDAGANG_DIAKTIFKAN` |

Transisi di luar tabel ditolak (API: HTTP 409 `TRANSISI_TIDAK_SAH`; portal: tombol tidak ditampilkan). Setiap transisi ditulis ke `seller_verification_histories`.

### 4.2 Alur login (aplikasi)

```mermaid
flowchart TB
    subgraph PG["Pengguna"]
        A1["Ketik nomor HP, tekan Kirim Kode"]
        A2["Kode terisi otomatis / ketik 6 digit"]
        A3["Isi nama (hanya akun baru)"]
    end
    subgraph SY["Sistem"]
        S1{"Nomor valid & belum melewati batas?"}
        S2["Kirim OTP lewat WhatsApp / SMS"]
        S3{"Kode benar & belum kedaluwarsa?"}
        S4{"Akun dinonaktifkan?"}
        S5["Buat akun bila belum ada; terbitkan token ber-scope sesuai app (pembeli / pedagang)"]
        S7{"Login dari app mana?"}
        S6{"Punya profil pedagang?"}
        E1((("Beranda Pedagang")))
        E3((("Daftar jadi pedagang (H08)")))
        E2((("Beranda Pembeli")))
        E0((("Pesan: akun dinonaktifkan, hubungi Admin")))
    end
    A1 --> S1
    S1 -->|Tidak| A1
    S1 -->|Ya| S2 --> A2 --> S3
    S3 -->|Tidak| A2
    S3 -->|Ya| S4
    S4 -->|Ya| E0
    S4 -->|Tidak| S5 --> A3 --> S7
    S7 -->|App Pembeli| E2
    S7 -->|App Pedagang| S6
    S6 -->|Ya| E1
    S6 -->|Tidak| E3
```

*(v1.4, AT-20)* Di app Pembeli alur di atas **tidak** dimulai saat app dibuka: app langsung ke Beranda sebagai tamu, dan alur login dipicu oleh gerbang aksi.

```mermaid
flowchart LR
    G1["Buka app Pembeli"] --> G2{"Sudah login?"}
    G2 -->|Ya| G4["Beranda (akun)"]
    G2 -->|Tidak| G3["Beranda sebagai tamu"]
    G3 --> G5{"Aksi butuh akun? (pesan, Pesanan, Akun, kontak, dll.)"}
    G5 -->|Tidak| G3
    G5 -->|Ya| G6["Lembar: Masuk dulu untuk lanjut"]
    G6 --> G7["Alur login di atas (H02-H04)"]
    G7 --> G8["Kembali ke aksi yang diminta"]
```

Alur registrasi jalur A & B mengikuti [BP-01](../bpmn/BP-01-registrasi-pedagang.md) tanpa perubahan.

---

## 5. Model data konseptual (usulan untuk kl-db)

Bukan migration. Tipe bersifat usulan; kl-db bebas menyesuaikan selama makna kolom tetap. *(v1.3)* Database **PostgreSQL 16** (`kakilima`). Judul entitas di §5.2 memakai **nama tabel fisik berprefiks**; rujukan lama tanpa prefiks di bagian lain dokumen (mis. `users.phone`) berarti tabel yang sama.

### 5.0 Pemetaan nama tabel & tipe (v1.3)

| Konseptual | Tabel fisik | Golongan |
|---|---|---|
| users | `tbm_users` | master |
| admins | `tbm_admins` | master |
| seller_profiles | `tbm_seller_profiles` | master |
| seller_spots | `tbm_seller_spots` | master |
| categories | `tbm_categories` | master |
| reason_options | `tbm_reason_options` | master |
| areas *(v1.4)* | `tbm_areas` | master |
| system_parameters | `tbs_settings` | sistem |
| system_parameter_histories | `tbh_setting_histories` | riwayat |
| otp_codes | `tbs_otp_codes` | sistem |
| personal_access_tokens | `tbs_personal_access_tokens` (bila nama bisa diatur) | sistem |
| device_tokens | `tbs_device_tokens` | sistem |
| notifications | `tbr_notifications` | transaksi |
| seller_verification_histories | `tbh_seller_verification_histories` | riwayat |
| message_logs | `tbh_message_logs` | riwayat |
| audit_logs | `tbh_audit_logs` | riwayat |
| Tabel framework: sesi Admin, antrian, cache/lock | *(v1.5, D-08, sesuai implementasi)* `tbs_sessions`, `tbs_cache`, `tbs_cache_locks`, `tbs_jobs`, `tbs_failed_jobs` — nama diatur lewat variabel env (lihat `.env.example`; **wajib ada juga di `.env` server**, D03) | sistem |
| Tabel framework yang namanya **dikunci** (pengecualian prefiks) | `migrations`, `job_batches`, `job_batch_jobs` — nama bawaan Laravel Rust 0.5.0 | sistem |

**Bila framework mengunci nama tabel** (mis. tabel token, antrian, atau migrasi Laravel Rust 0.5.0), kl-db memakai nama bawaan dan mencatat pengecualian itu di header migrasi dan di bagian ini. View (bila dibutuhkan, mis. ringkasan dashboard) berprefiks `v_`. Tabel plan berikutnya mengikuti pola yang sama (mis. `tbr_orders`, `tbh_order_status_histories`, `tbr_selling_sessions`).

| Tipe di tabel §5.2 | Tipe PostgreSQL |
|---|---|
| `bigint PK` | `bigint generated always as identity primary key` |
| `uuid` | `uuid` (dibuat aplikasi) |
| `varchar(n)` | `varchar(n)` (atau `text` + CHECK panjang) |
| `enum …` | `varchar(n)` + `CHECK (kolom IN (...))` — **bukan** tipe ENUM PostgreSQL agar menambah nilai cukup ubah CHECK |
| `bool` | `boolean` |
| `timestamp` (semua waktu kejadian) | `timestamptz` (disimpan UTC) |
| `time` (jam dinding lapak) | `time without time zone` + zona dari `tbm_seller_profiles.timezone` |
| `json` | `jsonb` |
| `decimal(10,7)` koordinat | `numeric(10,7)` |
| uang | `numeric(12,0)` Rupiah (tanpa desimal), CHECK ≥ 0 |
| `tinyint` / `smallint` | `smallint` |
| `char(64) ascii` | `char(64)` |
| soft delete | `deleted_at timestamptz null` + index parsial `WHERE deleted_at IS NULL` untuk unik |

### 5.1 Konvensi

| Hal | Konvensi |
|---|---|
| Waktu *(v1.2, K-11; v1.3 PostgreSQL)* | Kejadian disimpan UTC (`timestamptz`; sesi DB `TimeZone = 'UTC'`). Jam dinding milik lapak (jadwal mangkal, jam serah terima) disimpan sebagai `time` lokal + `seller_profiles.timezone`; tenggat hasil perhitungan disimpan UTC saat transaksi dibuat. API mengirim ISO 8601 **dengan offset**: objek milik lapak memakai offset zona lapak (mis. `2026-11-20T20:00:00+08:00`) dan menyertakan `timezone` + `timezone_label`; objek lain memakai zona dari header `X-Timezone` (default `Asia/Jakarta`). Server menerima offset apa pun |
| Zona waktu | IANA: `Asia/Jakarta` (WIB, +07:00), `Asia/Makassar` (WITA, +08:00), `Asia/Jayapura` (WIT, +09:00). Ketiganya tanpa musim panas |
| Uang | `numeric(12,0)` Rupiah (tanpa desimal); di API & Rust berupa bilangan bulat |
| Koordinat | `lat` `numeric(10,7)`, `lng` `numeric(10,7)`. Tanpa PostGIS di rilis 1: jarak dihitung haversine dengan saringan awal bounding box (index `(lat, lng)`); rancangan siap ditambah kolom `geography(Point)` + index GiST bila PostGIS dipasang nanti |
| Enum | Teks kode sesuai STATUS_FLOW (mis. `MENUNGGU_VERIFIKASI`), disimpan `varchar` + CHECK |
| Hapus | Soft delete (`deleted_at`) untuk data yang dirujuk riwayat (users, seller_profiles, categories) |
| Encoding | Database `UTF8`; kolom token/hash hanya karakter ASCII |
| Nama | Tabel & kolom `snake_case` bahasa Inggris dengan prefiks §5.0; struct/field Rust `snake_case`; Dart `camelCase` (hasil generate OpenAPI) |

### 5.2 Entitas

**`tbm_users`** (`users`) — akun aplikasi; satu nomor HP = satu akun, dipakai di app Pembeli dan app Pedagang (K-16)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| phone | varchar(16) | E.164, **unique** |
| pending_phone | varchar(16) null | *(v1.3, AT-18)* nomor baru yang diisi Admin, menunggu dibuktikan dengan OTP |
| pending_phone_expires_at | timestamptz null | 24 jam setelah diisi; lewat = dibuang |
| pending_phone_set_by_admin_id | bigint null FK tbm_admins | |
| name | varchar(60) null | null sampai diisi (akun baru) |
| phone_verified_at | timestamp null | diisi saat OTP pertama berhasil (jalur A: null sampai pedagang login) |
| last_login_at | timestamp null | |
| deactivated_at | timestamp null | AT-08 |
| deactivated_reason_code | varchar(40) null | dari `reason_options` grup `AKUN_NONAKTIF` |
| deactivated_note | varchar(255) null | |
| deactivated_by_admin_id | bigint null FK admins | |
| created_by_admin_id | bigint null FK admins | terisi bila dibuat lewat jalur A |
| timestamps, deleted_at | | |

Index: `unique(phone)`, `unique(pending_phone) WHERE pending_phone IS NOT NULL`, `index(deactivated_at)`. Kolom `order_blocked_until` dkk. ditambahkan PLAN-07.

**`tbm_admins`** (`admins`) — akun portal (terpisah dari `users`)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| name | varchar(60) | |
| email | varchar(120) | **unique** |
| password | varchar(255) | hash Argon2id/bcrypt (bawaan framework) |
| role | enum `SUPER_ADMIN`, `ADMIN` | §6.1 |
| is_active | bool default true | |
| must_change_password | bool default true | wajib ganti saat login pertama |
| last_login_at | timestamp null | |
| timezone | varchar(32) default `Asia/Jakarta` | *(v1.2)* zona untuk angka agregat dashboard (BR-WKT-05); diubah di W12 |
| timestamps | | sesi Admin disimpan di tabel sesi framework (§5.0), bukan kolom di sini. *(v1.4, AT-26)* Tabel sesi harus dapat dicari per `admin_id` agar "keluarkan sesi lain" bisa dijalankan; bila tabel bawaan tidak menyimpan id pengguna, pakai kolom `password_changed_at` di sini dan tolak sesi yang dibuat sebelum waktu itu |
| password_changed_at | timestamptz null | *(v1.4)* lihat catatan di atas |

**`tbs_otp_codes`** (`otp_codes`)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| phone | varchar(16) | |
| purpose | varchar(20) default `LOGIN` | *(v1.3)* `LOGIN`, `GANTI_NOMOR` (AT-18) |
| app | varchar(10) | *(v1.3)* `CUSTOMER` / `MERCHANT` — app yang meminta |
| code_hash | char(64) | HMAC-SHA256 dengan kunci aplikasi (`APP_KEY` di `.env`) atas phone + purpose + app + kode *(v1.5, D-14)* |
| channel | enum `WHATSAPP`, `SMS`, `LOG` | `LOG` hanya dev |
| expires_at | timestamp | |
| attempts | tinyint default 0 | salah per kode |
| consumed_at | timestamp null | |
| ip_address | varchar(45) | |
| created_at | timestamp | |

Index: `index(phone, created_at)`, `index(ip_address, created_at)`. Data > 30 hari dihapus terjadwal.

**`tbs_personal_access_tokens`** (`personal_access_tokens`) — *(v1.3)* tabel bawaan Personal Access Token Laravel Rust (dibuat lewat `PersonalAccessToken::create`); token disimpan **ter-hash**, nilai polos hanya dikirim sekali di respons E02. Bila nama tabel dikunci framework, pakai nama bawaan (§5.0). Isi minimal yang dibutuhkan plan ini (kl-db cek kolom bawaan; tambahkan bila belum ada):

| Kolom | Catatan |
|---|---|
| tokenable (user id) | pemilik `tbm_users` |
| name | = `device_name` |
| abilities / scope | `["pembeli"]` untuk app Pembeli, `["pedagang"]` untuk app Pedagang (AT-01) |
| last_used_at | dipakai AT-19 (token tak terpakai 180 hari) |
| expires_at | 180 hari sejak dibuat/diperbarui (K-12, AT-19) |
| device_token_id | null; tautan ke `tbs_device_tokens` agar logout per perangkat ikut mencabut push (bila kolom tambahan tidak bisa, simpan relasi di `tbs_device_tokens.access_token_id`) |

**`tbm_seller_profiles`** (`seller_profiles`) — profil lapak (1:1 dengan users)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| user_id | bigint FK users | **unique** |
| business_name | varchar(60) | nama usaha, mis. "Bakso Pak Darto" |
| category_id | bigint FK categories | AT-12 |
| seller_type | enum `KELILING`, `MANGKAL`, `KEDUANYA` | AT-13 |
| stall_photo_path | varchar(255) | wajib |
| ktp_photo_path | varchar(255) null | wajib untuk `MANDIRI`; disk privat (AT-11) |
| registration_channel | enum `ADMIN`, `MANDIRI` | BR-AKN-01 |
| verification_status | enum STATUS_FLOW §4 | |
| submitted_at | timestamp null | waktu (ulang) diajukan; urutan antrian |
| verified_at | timestamp null | |
| verified_by_admin_id | bigint null FK admins | |
| status_reason_code | varchar(40) null | alasan tolak / nonaktif terakhir |
| status_note | varchar(255) null | catatan Admin terakhir |
| selling_status | enum `OFFLINE`, `BERJUALAN`, `ISTIRAHAT` default `OFFLINE` | STATUS_FLOW §3; dipakai PLAN-02 |
| delivery_enabled | bool default false | melayani antar |
| delivery_fee | numeric(12,0) default 0, CHECK ≥ 0 | BR-PSN-04 (boleh 0) |
| delivery_radius_km | decimal(4,1) null | null = pakai `pesanan.radius_antar_default_km` |
| delivery_available_now | bool default false | *(v1.2)* sakelar "Bisa antar sekarang" (AT-17, BR-PSN-03) |
| show_contact | bool default true | *(v1.2)* tombol telepon/WA di Detail Lapak (AT-16, BR-AKN-03) |
| welcome_seen_at | timestamptz null | *(v1.4, AT-22)* kartu "Lapak Anda sudah siap" sudah ditutup; hanya relevan untuk jalur A |
| timezone | enum `Asia/Jakarta`, `Asia/Makassar`, `Asia/Jayapura` default `Asia/Jakarta` | *(v1.2)* zona waktu lapak (AT-15, BR-WKT-01) |
| timezone_source | enum `OTOMATIS`, `ADMIN` default `OTOMATIS` | `ADMIN` = dikoreksi Admin, tidak ditimpa pengisian otomatis |
| created_by_admin_id | bigint null FK admins | jalur A |
| timestamps, deleted_at | | |

Index: `unique(user_id)`, `index(verification_status, submitted_at)`, `index(category_id)`, `index(selling_status)`, `index(timezone)`.

**`tbm_seller_spots`** (`seller_spots`) — tempat mangkal tersimpan (PLAN-01: titik utama diisi Admin; PLAN-02 menambah tempat dari lembar "Mangkal di sini?" / "Jualan di sini?" dan tabel jadwal)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| seller_profile_id | bigint FK | |
| name | varchar(60) | nama tempat, mis. "Depan SDN 3"; terisi otomatis dari alamat, bila dikosongkan = alamat (BR-LOK-11) |
| address | varchar(255) null | alamat hasil reverse geocode / isian Admin |
| landmark | varchar(120) null | patokan, opsional |
| photo_path | varchar(255) null | foto tempat, opsional |
| lat, lng | decimal(10,7) | |
| is_primary | bool | |
| source | enum `ADMIN`, `PEDAGANG` | |
| last_used_at | timestamp null | dipakai pemilihan otomatis & "Biasanya di sini" |
| created_by_admin_id | bigint null | |
| timestamps, deleted_at | | |

Index: `index(seller_profile_id)`, `index(lat, lng)` (saringan bounding box, tanpa PostGIS). Kolom sesi (`selling_mode`, `current_spot_id`, posisi terakhir, waktu keluar radius) dan tabel sesi/jadwal diusulkan di PLAN-02 (lihat ROADMAP §1.3).

**`tbh_seller_verification_histories`** (`seller_verification_histories`)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| seller_profile_id | bigint FK | |
| from_status | varchar(30) null | null untuk V1/V2 |
| to_status | varchar(30) | |
| transition_code | varchar(4) | V1..V7 |
| actor_type | enum `ADMIN`, `PEDAGANG`, `SISTEM` | |
| actor_id | bigint null | |
| reason_code | varchar(40) null | |
| note | varchar(255) null | |
| created_at | timestamp | |

Index: `index(seller_profile_id, created_at)`.

**`tbm_categories`** (`categories`)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| name | varchar(40) | unique |
| slug | varchar(40) | unique |
| icon_path | varchar(255) null | ikon PNG/SVG; ada ikon cadangan |
| sort_order | smallint | |
| is_active | bool default true | AT-09 |
| timestamps, deleted_at | | |

**`tbm_reason_options`** (`reason_options`) — daftar alasan pilihan (dipakai ulang plan lain: tolak pesanan, batal, laporan)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| group | varchar(30) | `VERIFIKASI_TOLAK`, `PEDAGANG_NONAKTIF`, `AKUN_NONAKTIF` (PLAN-01). `group` adalah kata kunci SQL — kl-db boleh menamai `reason_group` |
| code | varchar(40) | |
| label | varchar(100) | teks bahasa sehari-hari |
| sort_order | smallint | |
| is_active | bool | |

Index: `unique(group, code)`.

**`tbm_areas`** (`areas`) — *(v1.4, AT-28)* daftar wilayah untuk H15 (pilih wilayah saat izin lokasi ditolak)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| code | varchar(13) | kode wilayah resmi Kemendagri, **unique** |
| level | varchar(12) | *(v1.5, D-01, sesuai implementasi)* `PROVINSI`, `KABKOTA`, `KECAMATAN`, `KELURAHAN` — **keempat tingkat** disimpan |
| parent_code | varchar(13) null | kode induk (null untuk provinsi) |
| name | varchar(80) | mis. "Sukajadi" |
| district_name, city_name, province_name | varchar(80) | untuk tampilan "Sukajadi, Kec. Sukajadi, Kota Bandung" |
| lat, lng | numeric(10,7) **null** | titik pusat. *(v1.5)* Data impor hanya punya titik pusat kecamatan/kab-kota/provinsi; baris kelurahan **tanpa koordinat** → koordinat yang dipakai = titik pusat induk terdekat yang punya koordinat (kecamatan, lalu kab/kota) |
| timezone | varchar(32) | dari provinsi (dipakai juga AT-15) |
| search_text | text | nama + induk, huruf kecil tanpa tanda baca; index trigram (`pg_trgm`) atau `ILIKE` prefiks |

Sumber data *(v1.5, D-04)*: kode wilayah resmi Kemendagri (T-01-g). Nomor Kepmendagri yang dicatat adalah **yang tertera di file data yang benar-benar diimpor** (300.2.2-2138/2025); perbedaan dengan README repo sumber (300.2.2-2430/2025) dicatat di header seeder dan dicek ulang ke publikasi resmi Kemendagri oleh kl-db sebelum rilis — tidak memengaruhi isi kode wilayah yang dipakai. Seeder menyimpan nama & versi sumber. Tabel ini juga bisa dipakai menggantikan "data batas zona/provinsi" AT-15. Bila `pg_trgm` belum terpasang di server, cukup pencarian prefiks.

**Teks bebas daerah (v1.5, D-02, D-23):** pedagang → `tbm_seller_spots.custom_area_name` varchar(80) null + `area_code` null (FK logis ke `tbm_areas.code`), dipakai bila nama tempat tidak ada di daftar resmi. Pembeli → **hanya disimpan di HP** (pembeli bisa tamu, tidak ada akun untuk menyimpan): label teks bebas opsional di samping daerah resmi yang tetap dipilih (pusat peta selalu dari daerah resmi). Server tidak menyimpan daerah pilihan pembeli.

**`tbs_settings`** (`system_parameters`)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| code | varchar(60) | **unique**, mis. `pesanan.batas_respons_menit` |
| group | varchar(20) | `lokasi`, `sesi`, `pesanan`, `po`, `request`, `cari`, `amn`, `otp`, `kontak` *(v1.3: K-03/K-13 diputuskan)* |
| label | varchar(100) | teks untuk layar Admin |
| description | varchar(255) | |
| value_type | enum `INT`, `DECIMAL`, `MONEY`, `PERCENT`, `DAY_TIME`, `TIME`, `TEXT` | `DAY_TIME` = `{"days_before":1,"time":"20:00"}`; `TIME` = `"06:00"`. Keduanya **jam setempat zona lapak**, bukan UTC (BR-WKT-02) |
| value | jsonb | nilai berlaku |
| default_value | jsonb | nilai awal tabel 5.1 |
| min_value, max_value | jsonb null | rentang §6.6 |
| step | numeric null | |
| unit | varchar(20) | `detik`, `menit`, `jam`, `hari`, `meter`, `km`, `Rp`, `%`, `kali` |
| is_public | bool | dikirim ke aplikasi lewat `/app-config` |
| updated_by_admin_id | bigint null | |
| timestamps | | |

**`tbh_setting_histories`** (`system_parameter_histories`)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| setting_id | bigint FK tbs_settings | |
| old_value, new_value | jsonb | |
| reason | varchar(255) | wajib diisi Admin |
| admin_id | bigint FK admins | |
| created_at | timestamp | |

Index: `index(setting_id, created_at)`. Tidak boleh diubah/dihapus (append-only).

**`tbs_device_tokens`** (`device_tokens`) — token FCM per app per perangkat

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| user_id | bigint FK tbm_users | |
| app | varchar(10) | *(v1.3)* `CUSTOMER` / `MERCHANT`; push dikirim ke token app yang sesuai penerima (§7.3) |
| access_token_id | bigint null | token login yang mendaftarkan; dicabut bersama saat logout perangkat |
| token | varchar(512) | **unique** — token pindah ke akun yang terakhir login di app itu pada perangkat itu |
| platform | enum `ANDROID`, `IOS` | `IOS` untuk rilis 2 |
| app_version | varchar(20) | |
| device_name | varchar(60) null | |
| last_seen_at | timestamp | token tidak terlihat > 60 hari dihapus |
| timestamps | | |

Index: `unique(token)`, `index(user_id, app)`.

**`tbr_notifications`** (`notifications`) — kotak notifikasi UR-NTF-02 *(v1.3: tabel milik aplikasi, tidak bergantung fitur notifikasi framework)*: `id` uuid, `user_id` FK tbm_users, `app` varchar(10) (`CUSTOMER`/`MERCHANT` — kotak notifikasi tiap app hanya menampilkan miliknya), `kind` varchar(40), `title`, `body`, `target` jsonb (layar tujuan), `read_at` timestamptz null, `created_at` timestamptz. Index `(user_id, app, read_at)`.

**`tbh_message_logs`** (`message_logs`) — catatan pesan keluar SMS/WhatsApp (biaya & penelusuran)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| phone | varchar(16) | |
| user_id | bigint null | |
| purpose | enum `OTP` | *(v1.2)* tautan aplikasi dikirim manual lewat wa.me (K-02), tidak lewat penyedia sehingga tidak dicatat di sini — cukup `audit_logs` |
| channel | enum `WHATSAPP`, `SMS`, `LOG` | |
| provider | varchar(30) | |
| provider_message_id | varchar(100) null | |
| status | enum `DIKIRIM`, `GAGAL`, `TERKIRIM` | |
| error | varchar(255) null | **tidak** menyimpan isi kode OTP |
| created_at, updated_at | timestamptz | *(v1.5, D-06)* `updated_at` berubah saat status diperbarui callback penyedia |

**`tbh_audit_logs`** (`audit_logs`) — siapa mengubah apa (UR-ADM-03 "oleh Admin", NFR-08)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| actor_type | enum `ADMIN`, `USER`, `SISTEM` | |
| actor_id | bigint null | |
| action | varchar(60) | mis. `seller.create`, `seller.update`, `seller.ktp_view`, `category.update`, `admin.create` |
| subject_type, subject_id | | |
| changes | jsonb null | `{field: [lama, baru]}` |
| ip_address | varchar(45) | |
| created_at | timestamp | |

Index: `index(subject_type, subject_id)`, `index(actor_type, actor_id, created_at)`.

### 5.3 Relasi

```mermaid
erDiagram
    tbm_users ||--o| tbm_seller_profiles : "punya (bila pedagang)"
    tbm_users ||--o{ tbs_personal_access_tokens : "token per app per perangkat"
    tbm_users ||--o{ tbs_device_tokens : ""
    tbm_users ||--o{ tbr_notifications : ""
    tbm_seller_profiles }o--|| tbm_categories : "kategori utama"
    tbm_seller_profiles ||--o{ tbm_seller_spots : "titik mangkal"
    tbm_seller_profiles ||--o{ tbh_seller_verification_histories : ""
    tbm_admins ||--o{ tbh_seller_verification_histories : "pelaku"
    tbm_admins ||--o{ tbh_setting_histories : "pelaku"
    tbs_settings ||--o{ tbh_setting_histories : ""
```

### 5.4 Batas OTP & rate limit

| Batas | Nilai awal | Kunci | Respons |
|---|---|---|---|
| Masa berlaku kode | 5 menit | — | 410 `OTP_KEDALUWARSA` |
| Jeda kirim ulang | 60 detik | nomor | 429 `OTP_TUNGGU` + `retry_after` |
| Maks kirim per jam | 5 | nomor | 429 `OTP_BATAS_KIRIM` |
| Maks kirim per hari | 10 | nomor | 429 `OTP_BATAS_KIRIM` |
| Maks kirim per jam | 20 | IP | 429 `TERLALU_BANYAK_PERMINTAAN` |
| Maks salah per kode | 5 → kode hangus | kode | 422 `OTP_SALAH` lalu 410 `OTP_KEDALUWARSA` |
| Maks salah per jam | 10 → nomor dikunci `otp.kunci_menit` (30 menit) | nomor | 429 `OTP_TERKUNCI` — *(v1.5, D-05)* angka 10 adalah **konfigurasi teknis** `maks_salah_per_jam` (env), bukan parameter W09 |
| *(v1.5)* E01/E02 per IP | 30 permintaan/menit (batas publik umum) + batas nomor di atas | IP | 429 `TERLALU_BANYAK_PERMINTAAN` |
| API umum (dengan token) | 60 permintaan/menit | token | 429 `TERLALU_BANYAK_PERMINTAAN` |
| API publik (tanpa token) | 30 permintaan/menit | IP | 429 `TERLALU_BANYAK_PERMINTAAN` |
| *(v1.4; v1.5 D-26)* API publik jelajah tamu (E09, E10, E19, pencarian/peta PLAN-03) | 60 permintaan/menit per IP **dan** 30/menit per `X-Install-Id`; 2.000/hari per IP | IP + id instalasi | 429 `TERLALU_BANYAK_PERMINTAAN` (app menampilkan "Coba lagi sebentar") |
| Login portal Admin | 5 gagal / 15 menit | email + IP | Pesan di form |

*(v1.3, K-03 diputuskan)* Nilai berbasis nomor (6 baris pertama + kunci) adalah parameter sistem grup `otp` (§6.5), dapat diubah Admin di W09; batas IP, API umum, dan login Admin tetap konfigurasi teknis (`.env`). Pembatas laju memakai middleware throttle bawaan framework bila ada; bila tidak, dihitung dari `tbs_otp_codes` / tabel cache (tanpa Redis).

---

## 6. Portal Admin (untuk kl-web & kl-uiux-expert)

*(v1.3)* Portal dibangun dengan **Inertia + React + TypeScript + Tailwind (Vite)**, dilayani oleh program Laravel Rust yang sama dengan API (bukan Blade). Route admin dengan prefix `/admin`, guard **sesi cookie** `admin` (email + kata sandi, throttle §5.4, cookie `HttpOnly` + `Secure` + `SameSite=Lax`, proteksi CSRF bawaan). Handler admin mengembalikan respons Inertia (nama halaman + props); halaman React berada di folder resource frontend proyek (`web/kakilima/`), hasil `npm run build` disajikan dari `public/`. Logika bisnis (verifikasi, parameter, audit) memanggil modul service yang sama dengan API. Semua aksi ubah data menulis `tbh_audit_logs`.

**Tampilan (disetujui, R6–R7, R20):** palet yang sama dengan HP ("Gerobak Hangat"), sidebar berupa kartu tetap — hanya daftar menu yang scroll, menu maksimal 3 level — sesuai `doc/uiux/DESIGN_SYSTEM.md` §12 dan mockup `doc/uiux/mockup/10-tema-web-dashboard.html` (token CSS di DESIGN_SYSTEM dipetakan ke konfigurasi Tailwind). Detail dashboard: lihat paragraf "Dashboard W02" di bawah.

### 6.1 Hak akses peran

| Fitur | SUPER_ADMIN | ADMIN |
|---|---|---|
| Dashboard, pedagang, verifikasi, pengguna, kategori | Ya | Ya |
| Pengaturan Sistem: lihat | Ya | Ya |
| Pengaturan Sistem: ubah | Ya | Tidak (K-05 diputuskan) |
| Ganti nomor HP pengguna, keluarkan semua perangkat *(v1.3)* | Ya | Ya |
| Akun Admin (tambah, nonaktif, reset sandi) | Ya | Tidak |

### 6.2 Daftar halaman

| # | Halaman | Path | Isi pokok |
|---|---|---|---|
| W01 | Login | `/admin/login` | Email, kata sandi, "ingat saya". Throttle §5.4. Wajib ganti sandi bila `must_change_password` |
| W02 | Kerangka & Dashboard | `/admin` | Sidebar: Dashboard, Pedagang, **Verifikasi** (menu tersendiri dengan badge jumlah MENUNGGU_VERIFIKASI, M-10), Pengguna, Kategori, Pengaturan Sistem, Akun Admin; *(v1.4, M-11)* menu plan berikutnya (Pesanan, Laporan Masalah, Laporan) **disembunyikan**, tanpa "segera hadir". Kartu: jumlah pedagang TERVERIFIKASI, MENUNGGU_VERIFIKASI (tautan ke antrian), NONAKTIF, jumlah pembeli, pendaftar 7 hari terakhir |
| W03 | Daftar pedagang | `/admin/sellers` | Cari nama/nama usaha/nomor HP; filter status, kategori, tipe, jalur. Kolom: nama usaha, pemilik, HP, kategori, tipe, status (badge STATUS_FLOW §6), tanggal daftar |
| W04 | Daftarkan pedagang | `/admin/sellers/create` | Lihat §6.3 |
| W05 | Detail & ubah pedagang | `/admin/sellers/{id}` | Data lapak, foto lapak, foto KTP (bila ada, klik = dicatat; bila tidak ada tampil **"Tidak ada foto KTP"** + tombol opsional "Unggah foto KTP", AT-24), titik mangkal, opsi antar, **zona waktu lapak** (WIB/WITA/WIT + sumber otomatis/Admin), riwayat verifikasi, jejak audit. Semua waktu di halaman ini tampil dalam zona lapak **dengan label** (BR-WKT-05). Aksi sesuai status: Setujui / Tolak / Nonaktifkan / Aktifkan kembali / **Kirim lewat WhatsApp** (wa.me, §8.1). Ubah data (semua isian W04) tercatat "oleh Admin" |
| W06 | Antrian verifikasi | `/admin/verifications` | Daftar MENUNGGU_VERIFIKASI urut `submitted_at` terlama di atas, tanda "Pengajuan ulang". Klik → layar tinjau: foto KTP & foto lapak berdampingan, data isian, riwayat penolakan sebelumnya; tombol **Setujui** (1 klik + toast "Batalkan" 5 detik, AT-25) dan **Tolak** (pilih alasan dari daftar `VERIFIKASI_TOLAK` + catatan opsional) |
| W07 | Pengguna | `/admin/users`, `/admin/users/{id}` | Cari nomor HP/nama; detail: tanggal daftar, login terakhir, profil pedagang (tautan W05). Aksi: nonaktifkan akun (alasan `AKUN_NONAKTIF`) / aktifkan; *(v1.3)* **Ganti nomor HP** (AT-18: isi nomor baru → status "menunggu masuk dengan nomor baru" sampai 24 jam, bisa dibatalkan; Admin tidak pernah melihat kode OTP); **Keluarkan dari semua HP** (cabut semua token, kedua app). Daftar perangkat login: app (Pembeli/Pedagang), nama HP, terakhir aktif. Rekam jejak & buka blokir ditambah PLAN-04/07 |
| W08 | Kategori | `/admin/categories` | Tabel nama, ikon, urutan (geser), aktif, jumlah lapak. Tambah/ubah (nama wajib unik, ikon PNG/SVG ≤ 200 KB). Hapus hanya bila 0 lapak, selain itu Nonaktifkan (AT-09) |
| W09 | Pengaturan Sistem | `/admin/settings` | Dikelompokkan per grup. Kolom: label, nilai berlaku + satuan, rentang diizinkan, nilai awal, terakhir diubah oleh/kapan. Ubah lewat dialog: nilai baru + **alasan wajib**; validasi rentang & aturan silang (§6.6); konfirmasi "berlaku untuk transaksi baru". Tombol "Kembalikan ke nilai awal" |
| W10 | Riwayat parameter | `/admin/settings/history` | Filter per parameter/admin/tanggal: parameter, lama → baru, alasan, admin, waktu |
| W11 | Akun Admin | `/admin/admins` | SUPER_ADMIN: daftar, tambah (nama, email, peran; sandi sementara ditampilkan sekali), nonaktifkan, reset sandi (mengeluarkan semua sesi akun itu, AT-26). Tidak bisa menonaktifkan diri sendiri / SUPER_ADMIN terakhir |
| W12 | Profil saya | `/admin/profile` | Ubah nama, ganti kata sandi (min 10 karakter; *(v1.4)* setelah berhasil semua sesi lain dikeluarkan dan ditampilkan "Perangkat lain sudah dikeluarkan", AT-26), zona waktu Admin (default WIB) |

**Dashboard W02 (v1.2, R20):** sapaan memakai **nama Admin yang login** ("Selamat pagi, Ayu"); kolom kanan (profil + tiga cincin + aktivitas) **hanya di halaman Dashboard**; tiga cincin: penyelesaian rata-rata, pedagang aktif minggu ini, verifikasi ≤ 24 jam (cincin yang butuh data pesanan tampil "—" sampai PLAN-04); peta mini **statis** + tautan "Buka peta" (isi peta mulai PLAN-02/08). Waktu di daftar memakai label zona.

### 6.3 Form Daftarkan Pedagang (W04)

| Isian | Wajib | Validasi / catatan |
|---|---|---|
| Nomor HP | Ya | *(v1.4, M-13)* **Satu isian saja** (tanpa isian ulang); sebelum simpan, nomor ditampilkan **besar** dalam format `0812-3456-7890` di ringkasan konfirmasi agar Admin memeriksa. AT-02; cek langsung: "Nomor ini sudah terdaftar sebagai pembeli — akan dijadikan pedagang" / "sudah terdaftar sebagai pedagang (status …)" (AT-05) |
| Nama pemilik | Ya | 2–60 karakter |
| Nama usaha | Ya | 2–60 karakter |
| Kategori | Ya | dari kategori aktif |
| Tipe | Ya | Keliling / Mangkal / Keliling & Mangkal |
| Foto lapak | Ya | JPG/PNG ≤ 5 MB, dikompres; bisa dari kamera laptop/HP atau file |
| Foto KTP *(v1.4, M-14)* | Tidak | Opsional untuk jalur A (AT-24); privat; diunggah hanya dengan persetujuan pedagang |
| Titik mangkal utama | Tidak | pilih di peta + nama tempat (AT-14) |
| Melayani antar | Tidak (default mati) | bila nyala: ongkir (Rp, ≥ 0, default 0), radius km (default parameter) |
| Zona waktu lapak *(v1.2)* | Ya (terisi otomatis) | Pilihan WIB / WITA / WIT; terisi otomatis dari titik mangkal (default WIB bila titik kosong); bila diubah manual → `timezone_source = ADMIN` |
| Tampilkan tombol telepon/WA di Detail Lapak *(v1.2)* | Default nyala | AT-16 |

Setelah simpan → halaman sukses: ringkasan dan satu tombol utama **Kirim lewat WhatsApp** (membuka `wa.me` ke nomor pedagang dengan pesan §8.1 sudah terisi; Admin menekan kirim sendiri di WhatsApp-nya), tombol **Isi katalog** (aktif setelah PLAN-02). **Tanpa QR code dan tanpa pengiriman otomatis** (K-02).

### 6.4 Alasan default (seed `reason_options`)

| Grup | Kode | Label |
|---|---|---|
| VERIFIKASI_TOLAK | FOTO_LAPAK_TIDAK_JELAS | Foto lapak kurang jelas |
| VERIFIKASI_TOLAK | FOTO_KTP_TIDAK_JELAS | Foto KTP kurang jelas |
| VERIFIKASI_TOLAK | DATA_TIDAK_SESUAI_KTP | Nama tidak sama dengan KTP |
| VERIFIKASI_TOLAK | KATEGORI_TIDAK_SESUAI | Kategori dagangan kurang tepat |
| VERIFIKASI_TOLAK | BUKAN_PEDAGANG | Bukan usaha pedagang kaki lima |
| VERIFIKASI_TOLAK | TIDAK_DAPAT_DIHUBUNGI | Admin tidak bisa menghubungi nomor ini |
| VERIFIKASI_TOLAK | LAINNYA | Lainnya (lihat catatan) |
| PEDAGANG_NONAKTIF | PERMINTAAN_PEDAGANG | Atas permintaan pedagang |
| PEDAGANG_NONAKTIF | MELANGGAR_ATURAN | Melanggar aturan |
| PEDAGANG_NONAKTIF | BANYAK_LAPORAN | Banyak laporan dari pembeli |
| PEDAGANG_NONAKTIF | LAINNYA | Lainnya (lihat catatan) |
| AKUN_NONAKTIF | PENIPUAN | Terindikasi penipuan |
| AKUN_NONAKTIF | PERMINTAAN_PENGGUNA | Atas permintaan pengguna |
| AKUN_NONAKTIF | LAINNYA | Lainnya (lihat catatan) |
| PESANAN_TOLAK *(v1.2, dipakai PLAN-04)* | TIDAK_BISA_ANTAR | Tidak bisa antar, bisa diambil — **hanya muncul untuk pesanan LANGSUNG Diantar**; memicu tawaran ambil sendiri (BR-PSN-11) |
| PESANAN_TOLAK | BARANG_HABIS | Barangnya habis *(usulan, dikonfirmasi PLAN-04)* |
| PESANAN_TOLAK | SEDANG_RAMAI | Sedang ramai, tidak sempat *(usulan)* |
| PESANAN_TOLAK | MAU_TUTUP | Sudah mau tutup *(usulan)* |
| PESANAN_TOLAK | LAINNYA | Lainnya *(usulan)* |

Kolom tambahan `tbm_reason_options.applies_to` varchar(20) null (mis. `ANTAR`; null = semua) agar daftar alasan dapat disaring per metode; `TIDAK_BISA_ANTAR` = `ANTAR`.

### 6.5 Parameter sistem: nilai awal & rentang yang diizinkan

Nilai awal = tabel 5.1 USER_REQUIREMENTS. Rentang = rekomendasi analis, **diputuskan 2026-12-25 (K-14)**. **Publik** = dikirim ke aplikasi lewat `/app-config`.

| Kode | Tipe | Nilai awal | Min | Maks | Step | Publik |
|---|---|---|---|---|---|---|
| `lokasi.interval_kirim_detik` | INT detik | 30 | 15 | 120 | 5 | Ya |
| `lokasi.jarak_kirim_meter` | INT meter | 50 | 20 | 500 | 10 | Ya |
| `lokasi.sembunyi_menit` | INT menit | 10 | 3 | 30 | 1 | Tidak |
| `lokasi.mangkal_radius_m` *(v1.2)* | INT meter | 150 | **100** (ditetapkan pengguna) | 500 | 10 | Ya (radius geofence di HP) |
| `lokasi.pindah_sembunyi_menit` *(v1.2, disetujui)* | INT menit | 5 | 2 | 30 | 1 | Tidak (dihitung server) |
| `sesi.auto_selesai_menit` | INT menit | 60 | 30 | 240 | 5 | Tidak |
| `sesi.mangkal_maks_jam` *(v1.2, disetujui)* | INT jam | 12 | 4 | 18 | 1 | Tidak |
| `pesanan.batas_respons_menit` | INT menit | 5 | 2 | 30 | 1 | Tidak |
| `pesanan.radius_antar_default_km` | DECIMAL km | 2 | 0,5 | 10 | 0,5 | Ya |
| `pesanan.tunggu_ambil_menit` | INT menit | 30 | 10 | 120 | 5 | Tidak |
| `pesanan.maks_menunggu_per_pembeli` | INT kali | 3 | 1 | 10 | 1 | Tidak |
| `pesanan.tawaran_ambil_menit` *(v1.2; disetujui T12, v1.3)* | INT menit | 15 | 5 | 60 | 5 | Tidak |
| `po.batas_pesan_default` *(rentang dikoreksi KP-1, diputuskan 31 Des 2026)* | DAY_TIME (jam lapak) | H-1 20:00 | H-1 23:30 | H-3 06:00 | 30 menit | Tidak |
| `po.maks_hari_kedepan` | INT hari | 7 | 1 | 30 | 1 | Tidak |
| `po.batas_respons_jam` | INT jam | 12 | 1 | 24 | 1 | Tidak |
| `po.batas_respons_sebelum_jam` | INT jam | 3 | 1 | 12 | 1 | Tidak |
| `po.pengingat_pembeli` *(rentang dikoreksi KP-1, diputuskan 31 Des 2026)* | DAY_TIME (jam lapak) | H-1 17:00 | H-1 23:00 | H-3 06:00 | 30 menit | Tidak |
| `po.pengingat_pedagang` *(v1.2; disetujui T12, v1.3)* | TIME (jam lapak, hari H) | 06:00 | 04:00 | 10:00 | 30 menit | Tidak |
| `po.tanya_selesai_jam` | INT jam | 2 | 1 | 12 | 1 | Tidak |
| `request.batas_respons_jam` | INT jam | 24 | 1 | 72 | 1 | Tidak |
| `request.batas_konfirmasi_jam` | INT jam | 24 | 1 | 72 | 1 | Tidak |
| `request.maks_aktif_per_pedagang` | INT kali | 3 | 1 | 10 | 1 | Tidak |
| `cari.radius_default_km` | DECIMAL km | 3 | 1 | 10 | 0,5 | Ya |
| `amn.po_maks_aktif_pembeli_baru` | INT kali | 1 | 1 | 5 | 1 | Tidak |
| `amn.po_maks_nilai_pembeli_baru` | MONEY Rp | 100.000 | 20.000 | 1.000.000 | 5.000 | Tidak |
| `amn.blokir_tidak_datang` | INT kali | 2 | 0 (= mati) | 10 | 1 | Tidak |
| `amn.periode_hitung_hari` | INT hari | 30 | 7 | 90 | 1 | Tidak |
| `amn.lama_blokir_hari` | INT hari | 7 | 1 | 30 | 1 | Tidak |
| `amn.batas_sanggah_jam` | INT jam | 24 | 6 | 72 | 1 | Tidak |
| `amn.tinjau_penyelesaian_persen` | PERCENT | 70 | 50 | 95 | 5 | Tidak |
| `amn.tinjau_min_pesanan` | INT kali | 10 | 5 | 100 | 1 | Tidak |
| `amn.tampil_penyelesaian_min_pesanan` *(v1.2, T5 disetujui; rentang K-14)* | INT kali | 10 | 1 | 50 | 1 | Tidak (server mengirim angka atau "Pedagang baru") |

**Parameter grup `otp` & `kontak` (v1.3 — K-03 & K-13 diputuskan, ikut di-seed):**

| Kode | Tipe | Nilai awal | Min | Maks | Publik |
|---|---|---|---|---|---|
| `otp.berlaku_menit` | INT menit | 5 | 2 | 10 | Tidak |
| `otp.jeda_kirim_ulang_detik` | INT detik | 60 | 30 | 300 | Tidak |
| `otp.maks_kirim_per_jam` | INT kali | 5 | 3 | 10 | Tidak |
| `otp.maks_kirim_per_hari` | INT kali | 10 | 5 | 20 | Tidak |
| `otp.maks_salah_per_kode` | INT kali | 5 | 3 | 10 | Tidak |
| `otp.kunci_menit` | INT menit | 30 | 15 | 120 | Tidak |
| `kontak.wa_admin` | TEXT | (diisi saat deploy dari `.env`, bukan ditulis di dokumen) | nomor E.164 valid | | Ya |

Jumlah parameter seed: **39** (26 awal + 3 dari v1.1 + 3 dari v1.2 + 7 grup `otp`/`kontak` v1.3). Semua nilai & rentang berstatus diputuskan (T12 disetujui 2026-12-25).

### 6.5.1 Label sehari-hari W09 (v1.4, M-15) — isi kolom `label` seed

Diselaraskan dengan mockup `doc/uiux/mockup/22-plan01-admin.html` (W09). Jumlah per grup di mockup (Lokasi 5, Pesanan 5, Open PO 7, Sesi jualan 2, Request barang 3, Pencarian 1, Keamanan & kepercayaan 9, Kode masuk 6, Kontak 1 = **39**) **sudah cocok** dengan §6.5. Kolom "Mockup" = label yang sudah ada di mockup; tanda **(ubah)** = analis mengusulkan teks lain agar artinya tidak keliru — kl-uiux-expert menyesuaikan mockup.

| Kode | Label W09 | Mockup |
|---|---|---|
| `lokasi.interval_kirim_detik` | Kirim lokasi pedagang setiap | sama |
| `lokasi.jarak_kirim_meter` | Kirim lokasi bila berpindah sejauh | **(ubah)** dari "Kirim lokasi bila berpindah" — tambah "sejauh" agar jelas angkanya jarak |
| `lokasi.sembunyi_menit` | Sembunyikan pin bila lokasi tidak baru | sama |
| `lokasi.mangkal_radius_m` | Radius titik mangkal | sama |
| `lokasi.pindah_sembunyi_menit` | Sembunyikan bila keluar titik mangkal tanpa jawaban | **(ubah)** dari "Sembunyikan bila keluar titik mangkal" — yang dihitung adalah lama tidak menjawab "Anda pindah tempat?" |
| `sesi.auto_selesai_menit` | Akhiri sesi otomatis bila tidak ada kabar | baru |
| `sesi.mangkal_maks_jam` | Lama maksimal mangkal tanpa jadwal | baru |
| `pesanan.batas_respons_menit` | Batas waktu pedagang merespons pesanan | sama (W10 memakai versi pendek "Batas waktu pedagang merespons" — samakan) |
| `pesanan.radius_antar_default_km` | Radius antar bawaan | sama |
| `pesanan.tunggu_ambil_menit` | Tunggu pembeli datang sebelum "Tidak Datang" | **(ubah)** dari "Batas tunggu pesanan diambil" — angka ini menentukan kapan tombol *Tidak Datang* aktif |
| `pesanan.maks_menunggu_per_pembeli` | Pesanan menunggu konfirmasi per pembeli (maks.) | **(ubah)** tambah "konfirmasi … (maks.)" |
| `pesanan.tawaran_ambil_menit` | Batas tawaran ambil sendiri | sama |
| `po.batas_pesan_default` | Batas pesan Open PO bawaan | sama |
| `po.maks_hari_kedepan` | Open PO paling jauh berapa hari ke depan | baru |
| `po.batas_respons_jam` | Batas waktu pedagang merespons Open PO | baru |
| `po.batas_respons_sebelum_jam` | …atau paling lambat sebelum jam serah terima | baru |
| `po.pengingat_pembeli` | Pengingat pembeli | sama |
| `po.pengingat_pedagang` | Pengingat pedagang (hari H) | sama |
| `po.tanya_selesai_jam` | Tanya pedagang bila Open PO belum selesai setelah | baru |
| `request.batas_respons_jam` | Batas waktu pedagang menjawab request | baru |
| `request.batas_konfirmasi_jam` | Batas waktu pembeli menyetujui tawaran | baru |
| `request.maks_aktif_per_pedagang` | Request aktif per pembeli ke satu pedagang (maks.) | baru |
| `cari.radius_default_km` | Radius awal peta pembeli | baru |
| `amn.po_maks_aktif_pembeli_baru` | Open PO aktif untuk pembeli baru (maks.) | baru |
| `amn.po_maks_nilai_pembeli_baru` | Nilai Open PO aktif pembeli baru (maks.) | baru |
| `amn.blokir_tidak_datang` | Blokir otomatis setelah "Tidak Datang" sebanyak (0 = mati) | baru |
| `amn.periode_hitung_hari` | Periode hitung "Tidak Datang" | baru |
| `amn.lama_blokir_hari` | Lama blokir otomatis | baru |
| `amn.batas_sanggah_jam` | Batas waktu pembeli menyanggah "Tidak Datang" | baru |
| `amn.tinjau_penyelesaian_persen` | Tinjau pedagang bila penyelesaian di bawah | baru |
| `amn.tinjau_min_pesanan` | …dengan minimal pesanan diterima | baru |
| `amn.tampil_penyelesaian_min_pesanan` | Tampilkan "% selesai" setelah pesanan diterima sebanyak | baru |
| `otp.berlaku_menit` | Kode masuk berlaku selama | baru |
| `otp.jeda_kirim_ulang_detik` | Jeda minta kode lagi | baru |
| `otp.maks_kirim_per_jam` | Minta kode per jam (maks.) | baru |
| `otp.maks_kirim_per_hari` | Minta kode per hari (maks.) | baru |
| `otp.maks_salah_per_kode` | Salah kode sebelum kode hangus | baru |
| `otp.kunci_menit` | Kunci nomor setelah terlalu sering salah, selama | baru |
| `kontak.wa_admin` | Nomor WhatsApp Admin | sama (W10 menampilkan sebagian, mis. `•••• 1111`) |

Catatan mockup lain: nama grup "Keamanan & kepercayaan" dan "Kode masuk (OTP)" dipakai sebagai label grup `amn` dan `otp`.

### 6.6 Aturan silang antar-parameter (ditolak bila dilanggar)

| # | Aturan | Pesan |
|---|---|---|
| X1 | `lokasi.sembunyi_menit` × 60 ≥ 3 × `lokasi.interval_kirim_detik` | "Batas sembunyi terlalu pendek dibanding interval kirim lokasi." |
| X2 | `sesi.auto_selesai_menit` > `lokasi.sembunyi_menit` | "Auto selesai sesi harus lebih lama dari batas sembunyi lokasi." |
| X3 | `po.pengingat_pembeli` paling lambat 1 jam **sebelum** `po.batas_pesan_default` | "Pengingat pembeli harus sebelum batas pemesanan Open PO." |
| X4 | `po.batas_respons_sebelum_jam` < `po.batas_respons_jam` | "Batas respons sebelum serah terima harus lebih kecil dari batas respons Open PO." |
| X5 | `lokasi.mangkal_radius_m` ≥ 100 (batas bawah keras, tidak bisa diturunkan lewat rentang) | "Radius mangkal minimal 100 m agar pedagang tidak terlalu sering ditanya pindah tempat (akurasi GPS HP)." |

Layar W09 menampilkan parameter berbentuk jam dengan keterangan "jam setempat masing-masing lapak (WIB/WITA/WIT)".

---

## 7. Kontrak API `/api/v1` (usulan untuk kl-api)

*(v1.3, spec-first)* Bagian ini adalah **masukan** untuk `web/kakilima/openapi/openapi.yaml` yang ditulis tangan oleh kl-api **sebelum** handler dibuat. Setelah spec ada, spec menjadi sumber kebenaran kontrak; perubahan kontrak diubah di spec lebih dulu, lalu bagian ini diperbarui. Klien TypeScript (portal, bila perlu) dan Dart (`kakilima_core`) di-generate dari spec; kl-qa menguji API terhadap spec (U81–U83).

### 7.1 Konvensi umum

| Hal | Ketentuan |
|---|---|
| Header | `Accept: application/json`, `Authorization: Bearer <token>` (kecuali publik), `X-App-Version: 1.0.0`, `X-App-Platform: android`, `X-Timezone: Asia/Makassar` *(v1.2: zona HP, IANA)*, `X-App-Id: CUSTOMER\|MERCHANT`, `X-Install-Id: <uuid>` *(v1.4, §7.1a)* |
| Waktu *(v1.2, K-11)* | Semua timestamp ISO 8601 **dengan offset**. Objek milik lapak (lapak, jadwal, pesanan, Open PO, sesi) memakai offset zona lapak dan menyertakan `"timezone": "Asia/Makassar", "timezone_label": "WITA"`. Objek milik pengguna saja (notifikasi, profil) memakai zona `X-Timezone`. Aplikasi menampilkan label zona bila zona objek ≠ zona HP (BR-WKT-04) |
| Sukses | `{"data": …}`; daftar: `{"data": [...], "meta": {"page":1,"per_page":20,"total":53}}` |
| Error | `{"message": "<pesan Bahasa Indonesia untuk ditampilkan>", "code": "<KODE>", "errors": {"field": ["pesan"]}}` (`errors` hanya untuk 422) |
| Label status | Respons menyertakan kode dan label STATUS_FLOW §6 (`verification_status` + `verification_label`) agar web & app sama |
| Versi minimum | Bila `X-App-Version` < versi minimum → 426 `PERLU_PEMBARUAN`. *(v1.5, D-21)* E10 dikecualikan (app lama harus bisa membaca `min_version`). Untuk endpoint lain, header **tidak ada atau tidak bisa dibaca** (bukan format `angka.angka.angka`) diperlakukan sebagai di bawah minimum → 426. Portal Admin (sesi cookie) tidak memakai header ini |
| Konflik `app` *(v1.5, D-22)* | Pada permintaan bertoken, **scope token yang menentukan app**; `X-App-Id` diabaikan. Field `app` di body yang bertentangan dengan scope → 422 (E11). Tanpa token (E01, E02, E10) app diambil dari body/`X-App-Id` |

**Kode error umum**

| HTTP | Kode | Pesan |
|---|---|---|
| 401 | `BELUM_MASUK` | Sesi Anda sudah berakhir. Silakan masuk lagi. |
| 403 | `AKUN_DINONAKTIFKAN` | Akun Anda dinonaktifkan. Hubungi Admin KAKI LIMA. |
| 403 | `TIDAK_DIIZINKAN` | Anda tidak punya akses untuk aksi ini. |
| 404 | `TIDAK_DITEMUKAN` | Data tidak ditemukan. |
| 409 | `TRANSISI_TIDAK_SAH` | Status tidak bisa diubah dari kondisi sekarang. |
| 413 | `FILE_TERLALU_BESAR` | Ukuran foto maksimal 5 MB. |
| 422 | `DATA_TIDAK_VALID` | Periksa kembali isian Anda. |
| 426 | `PERLU_PEMBARUAN` | Ada versi baru aplikasi. Perbarui dulu untuk melanjutkan. |
| 429 | `TERLALU_BANYAK_PERMINTAAN` | Terlalu banyak permintaan. Coba lagi sebentar lagi. |
| 500 | `KESALAHAN_SERVER` | Maaf, terjadi gangguan. Coba lagi. |

### 7.1a Akses tamu & endpoint publik (v1.4, M-07)

| Hal | Ketentuan |
|---|---|
| Siapa tamu | App Pembeli tanpa token. App mengirim header `X-Install-Id` (UUID acak dibuat saat instal, disimpan lokal; **bukan** id perangkat/IMEI/iklan) untuk rate limit & cache, tidak dipakai melacak pengguna |
| Endpoint publik PLAN-01 | E01, E02 (login), E09 kategori, E10 konfigurasi, E19 cari wilayah |
| Endpoint publik plan berikutnya (aturan untuk PLAN-03) | Pencarian pedagang sekitar, Detail Lapak, katalog, titik mangkal & jadwal — **tanpa token**, method GET saja. Endpoint yang mengubah data, pesanan, Open PO, request, laporan, notifikasi, profil: **wajib token** scope `pembeli` (401 `BELUM_MASUK` → app membuka gerbang login, AT-20) |
| Rate limit publik | §5.4 baris "API publik jelajah tamu"; respons cache singkat (10–15 detik) per sel peta untuk menahan beban |
| Privasi lokasi pedagang untuk tamu (aturan PLAN-03, usulan analis) | (1) Posisi hanya untuk pedagang **BERJUALAN** dengan lokasi terkini (BR-LOK-02/08); di luar sesi hanya titik mangkal tersimpan. (2) Tidak ada riwayat jejak/rute pedagang di API publik. (3) Maks. 50 pedagang per permintaan, radius maks. = `cari.radius_default_km` × 2. (4) Tamu **tidak** berlangganan WebSocket; posisi diperbarui lewat polling 10–15 detik. (5) Nomor HP pedagang **tidak** dikirim ke tamu; tombol telepon/WA meminta login (T-01-h). (6) Ketelitian koordinat sama dengan pengguna login (pedagang memang ingin ditemukan; mengaburkan posisi merusak fitur utama) |
| Pembeli login vs tamu | Data sama, kecuali nomor kontak pedagang dan fitur transaksi |
| Push | Tamu tidak mendaftarkan token FCM (E11 wajib token) dan tidak menerima notifikasi |

### 7.2 Daftar endpoint

| # | Method | Path | Akses |
|---|---|---|---|
| E01 | POST | `/api/v1/auth/otp/request` | Publik |
| E02 | POST | `/api/v1/auth/otp/verify` | Publik |
| E03 | POST | `/api/v1/auth/logout` | Login |
| E04 | GET | `/api/v1/me` | Login |
| E05 | PATCH | `/api/v1/me` | Login |
| E06 | GET | `/api/v1/seller/registration` | Login, scope `pedagang` |
| E07 | POST | `/api/v1/seller/registration` | Login, scope `pedagang`, belum punya profil pedagang |
| E08 | POST | `/api/v1/seller/registration/update` | Login, scope `pedagang`, profil MENUNGGU_VERIFIKASI / DITOLAK |
| E09 | GET | `/api/v1/categories` | Publik |
| E10 | GET | `/api/v1/app-config` | Publik |
| E11 | POST | `/api/v1/devices` | Login |
| E12 | POST | `/api/v1/devices/remove` *(v1.5, D-24: menggantikan `DELETE /devices` dengan body)* | Login |
| E13 | GET | `/api/v1/notifications` | Login |
| E14 | POST | `/api/v1/notifications/{id}/read` | Login |
| E15 | POST | `/api/v1/notifications/read-all` | Login |
| E16 | GET | `/api/v1/reason-options?group=…` | Login (dipakai plan berikutnya; di PLAN-01 tidak dipakai app) |
| E17 *(v1.3)* | POST | `/api/v1/auth/logout-all` | Login — cabut semua token akun ini di **kedua** app |
| E18 *(v1.3)* | POST | `/api/v1/auth/token/refresh` | Login — perpanjang token (AT-19) |
| E19 *(v1.4)* | GET | `/api/v1/areas?q=suka` | Publik (tamu) — cari wilayah untuk H15 (AT-28) |
| E20 *(v1.4)* | POST | `/api/v1/seller/welcome/seen` | Login, scope `pedagang` — tandai kartu sambutan sudah dilihat (AT-22) |

**Scope token (v1.3, AT-01):** E01–E05, E09–E18 boleh dipanggil dengan scope `pembeli` maupun `pedagang`; endpoint `/api/v1/seller/*` (E06–E08 dan semua endpoint pedagang plan berikutnya) hanya scope `pedagang`; endpoint belanja pembeli plan berikutnya hanya scope `pembeli`. Scope salah → 403 `TIDAK_DIIZINKAN`. Scope dicek di middleware (ability token bawaan), bukan di tiap handler.

### E01 Minta kode OTP

`POST /api/v1/auth/otp/request` — tidak mengungkap apakah nomor sudah terdaftar (mencegah pengintaian nomor).

Request
```json
{ "phone": "0812-3456-7890", "app": "MERCHANT" }
```
*(v1.3)* `app` (`CUSTOMER`/`MERCHANT`) wajib — dipakai memilih `app_hash` SMS dan dicatat di `tbs_otp_codes.app`; kode tetap berlaku untuk nomor itu (E02 harus mengirim `app` yang sama).
Respons 200
```json
{
  "data": {
    "phone": "+6281234567890",
    "channel": "WHATSAPP",
    "expires_in": 300,
    "resend_in": 60,
    "code_length": 6
  }
}
```

| HTTP | Kode | Pesan |
|---|---|---|
| 422 | `NOMOR_TIDAK_VALID` | Nomor HP tidak valid. Contoh: 0812 3456 7890. |
| 429 | `OTP_TUNGGU` | Tunggu {n} detik sebelum minta kode lagi. (+ `retry_after`) |
| 429 | `OTP_BATAS_KIRIM` | Terlalu sering minta kode. Coba lagi {waktu}. |
| 429 | `OTP_TERKUNCI` | Terlalu banyak kode salah. Coba lagi dalam {n} menit. |
| 429 | `TERLALU_BANYAK_PERMINTAAN` | (umum, batas IP) |
| 503 | `OTP_GAGAL_KIRIM` | Kode belum bisa dikirim. Coba lagi beberapa saat. |

Catatan (K-01 disetujui: WhatsApp + cadangan SMS): kode dikirim lewat WhatsApp; bila pengiriman WhatsApp gagal/ditolak penyedia (mis. nomor tidak punya WhatsApp), server otomatis mencoba SMS dan `channel` menunjukkan saluran yang berhasil. Opsional `"channel": "SMS"` di request untuk tombol "Kirim lewat SMS saja".

### E02 Verifikasi kode OTP

Request
```json
{ "phone": "+6281234567890", "code": "482913", "device_name": "Redmi 9A", "app": "MERCHANT" }
```
`app` wajib: `CUSTOMER` (app Pembeli) atau `MERCHANT` (app Pedagang); menentukan scope token. *(v1.3)*

Respons 200
```json
{
  "data": {
    "token": "15|q8Zk…",
    "token_type": "Bearer",
    "scope": "pedagang",
    "expires_at": "2027-06-23T10:00:00+07:00",
    "is_new_user": false,
    "user": { "…": "sama dengan E04" }
  }
}
```
Perilaku: OTP dibuat & dicek oleh backend sendiri (bukan layanan pihak ketiga); setelah cocok, server membuat Personal Access Token bawaan (`PersonalAccessToken::create`) dengan scope sesuai `app`, `expires_at` +180 hari (K-12). Nilai token polos hanya muncul di respons ini. Akun dibuat bila belum ada (`is_new_user: true`, `name: null` → app menampilkan layar isi nama); login di app Pedagang tanpa profil pedagang tetap berhasil, `user.seller = null` → app membuka H08. `phone_verified_at` & `last_login_at` diisi. Kode ditandai terpakai. Bila `phone` cocok dengan `pending_phone` aktif suatu akun (AT-18), nomor akun itu diganti, semua token lama dicabut, lalu token baru dibuat.

| HTTP | Kode | Pesan |
|---|---|---|
| 422 | `OTP_SALAH` | Kode salah. Sisa {n} kali percobaan. |
| 410 | `OTP_KEDALUWARSA` | Kode sudah tidak berlaku. Minta kode baru. |
| 429 | `OTP_TERKUNCI` | Terlalu banyak kode salah. Coba lagi dalam {n} menit. |
| 403 | `AKUN_DINONAKTIFKAN` | Akun Anda dinonaktifkan. Hubungi Admin KAKI LIMA. |
| 422 | `DATA_TIDAK_VALID` | `errors.app`: "Aplikasi tidak dikenal." |

### E03 Keluar

Request (opsional) `{ "fcm_token": "dXk…" }` → Personal Access Token yang dipakai saat ini dicabut (hanya app & perangkat ini), token FCM (bila dikirim, atau yang tertaut `access_token_id`) dihapus. Respons 204.

### E17 Keluar dari semua HP *(v1.3)*

Request kosong → semua token akun dicabut (kedua app, semua perangkat), semua `tbs_device_tokens` akun dihapus. Respons 204. Aksi yang sama tersedia untuk Admin di W07 (tercatat `tbh_audit_logs`). Di app: menu Akun → "Keluar dari semua HP" dengan konfirmasi.

### E18 Perpanjang token *(v1.3, AT-19)*

Dipanggil app saat dibuka bila `expires_at` < 30 hari lagi. Server membuat token baru (scope sama, +180 hari) dan mencabut token lama dalam transaksi yang sama.

Respons 200 `{ "data": { "token": "16|…", "token_type": "Bearer", "scope": "pedagang", "expires_at": "…" } }`. 401 `BELUM_MASUK` bila token sudah kedaluwarsa/dicabut (app kembali ke H02).

### E04 Profil saya

Respons 200
```json
{
  "data": {
    "id": 1201,
    "name": "Darto",
    "phone": "+6281234567890",
    "roles": ["PEMBELI", "PEDAGANG"],
    "token_scope": "pedagang",
    "token_expires_at": "2027-06-23T10:00:00+07:00",
    "seller": {
      "id": 55,
      "business_name": "Bakso Pak Darto",
      "category": { "id": 1, "name": "Bakso & Mie Ayam" },
      "seller_type": "KELILING",
      "seller_type_label": "Keliling",
      "registration_channel": "ADMIN",
      "verification_status": "TERVERIFIKASI",
      "verification_label": "Terverifikasi",
      "status_reason": null,
      "selling_status": "OFFLINE",
      "can_start_selling": true,
      "stall_photo_url": "https://…/stall/55.jpg",
      "timezone": "Asia/Makassar",
      "timezone_label": "WITA",
      "show_contact": true,
      "delivery_enabled": true,
      "delivery_available_now": false
    },
    "unread_notifications": 2
  }
}
```
*(v1.3)* `default_mode` dihapus (tidak ada pindah mode; app ditentukan oleh app yang dipasang). `unread_notifications` hanya menghitung notifikasi app sesuai scope token. `seller` = `null` bila belum pedagang. Untuk DITOLAK / NONAKTIF: `"status_reason": {"code": "FOTO_KTP_TIDAK_JELAS", "label": "Foto KTP kurang jelas", "note": "Foto buram, ulangi di tempat terang"}`. `can_start_selling` = `verification_status == TERVERIFIKASI`.

### E05 Ubah profil

Request `{ "name": "Darto" }` → 200 berisi data E04.

| HTTP | Kode | Pesan |
|---|---|---|
| 422 | `DATA_TIDAK_VALID` | `errors.name`: "Nama wajib diisi, 2–60 huruf." |

Nomor HP tidak dapat diubah sendiri di rilis 1; ganti nomor lewat Admin (K-15 diputuskan, AT-18).

### E06 Lihat data pendaftaran pedagang

Respons 200: `business_name`, `category`, `seller_type`, `stall_photo_url`, `has_ktp_photo` (true/false, foto KTP **tidak** dikembalikan), `verification_status`, `verification_label`, `status_reason`, `submitted_at`. 404 `TIDAK_DITEMUKAN` bila belum pernah mendaftar.

### E07 Daftar sendiri sebagai pedagang (jalur B, V2)

`multipart/form-data`

| Field | Wajib | Validasi |
|---|---|---|
| business_name | Ya | 2–60 karakter |
| category_id | Ya | kategori aktif |
| seller_type | Ya | `KELILING` / `MANGKAL` / `KEDUANYA` |
| stall_photo | Ya | jpg/png/webp ≤ 5 MB |
| ktp_photo | Ya | jpg/png/webp ≤ 5 MB |
| consent | Ya | `true` — persetujuan penggunaan data KTP untuk verifikasi |

Respons 201
```json
{
  "data": {
    "seller_id": 77,
    "verification_status": "MENUNGGU_VERIFIKASI",
    "verification_label": "Menunggu Verifikasi",
    "message": "Pendaftaran terkirim. Admin akan memeriksa dalam 1×24 jam."
  }
}
```

| HTTP | Kode | Pesan |
|---|---|---|
| 409 | `SUDAH_TERDAFTAR_PEDAGANG` | Nomor ini sudah terdaftar sebagai pedagang. |
| 422 | `DATA_TIDAK_VALID` | `errors.stall_photo`: "Foto lapak wajib diisi." · `errors.ktp_photo`: "Foto KTP wajib diisi." · `errors.category_id`: "Pilih jenis dagangan." · `errors.consent`: "Setujui penggunaan data untuk melanjutkan." |
| 413 | `FILE_TERLALU_BESAR` | Ukuran foto maksimal 5 MB. |
| 403 | `NAMA_BELUM_DIISI` | Isi nama Anda terlebih dahulu. |

Catatan: "1×24 jam" diambil dari target layanan Admin (K-10), bukan parameter sistem. *(v1.2)* `seller_profiles.timezone` diisi dari header `X-Timezone` bila salah satu dari tiga zona Indonesia, selain itu `Asia/Jakarta` (AT-15); pedagang tidak ditanya.

### E08 Perbaiki / ajukan ulang (V5)

`POST` multipart (agar upload file mudah di Android). Field sama dengan E07, semua opsional (yang tidak dikirim tetap). Bila status DITOLAK → menjadi MENUNGGU_VERIFIKASI (V5). Bila MENUNGGU_VERIFIKASI → data diperbarui, status tetap (AT-06). Respons 200 seperti E07.

| HTTP | Kode | Pesan |
|---|---|---|
| 404 | `TIDAK_DITEMUKAN` | Anda belum mendaftar sebagai pedagang. |
| 409 | `TRANSISI_TIDAK_SAH` | Data lapak yang sudah disetujui diubah lewat menu Pengaturan Lapak. |
| 422 / 413 | | sama dengan E07 |

### E09 Daftar kategori

Respons 200 (hanya aktif, urut `sort_order`; boleh di-cache 1 jam dengan `ETag`)
```json
{
  "data": [
    { "id": 1, "name": "Bakso & Mie Ayam", "slug": "bakso-mie-ayam", "icon_url": "https://…/icons/bakso.png" },
    { "id": 9, "name": "Sayur & Bumbu Dapur", "slug": "sayur", "icon_url": "https://…/icons/sayur.png" }
  ]
}
```

### E10 Konfigurasi aplikasi

Dibaca saat aplikasi dibuka dan saat kembali ke depan bila > 1 jam sejak terakhir. Hanya parameter `is_public`.

Respons 200
```json
{
  "data": {
    "params": {
      "lokasi.interval_kirim_detik": 30,
      "lokasi.jarak_kirim_meter": 50,
      "pesanan.radius_antar_default_km": 2.0,
      "cari.radius_default_km": 3.0,
      "lokasi.mangkal_radius_m": 150
    },
    "app": {
      "min_version": "1.0.0",
      "latest_version": "1.0.0",
      "play_store_url": "https://play.google.com/store/apps/details?id=id.kakilima.customer",
      "other_app_store_url": "https://play.google.com/store/apps/details?id=id.kakilima.merchant",
      "support_whatsapp": "+62811…"
    },
    "server_time": "2026-11-17T09:30:00+07:00",
    "updated_at": "2026-11-17T08:00:00+07:00",
    "timezones": [
      { "id": "Asia/Jakarta", "label": "WIB", "offset": "+07:00" },
      { "id": "Asia/Makassar", "label": "WITA", "offset": "+08:00" },
      { "id": "Asia/Jayapura", "label": "WIT", "offset": "+09:00" }
    ]
  }
}
```
*(v1.3)* E10 menerima header `X-App-Id: CUSTOMER|MERCHANT` (publik, tanpa token): `min_version`/`latest_version`/`play_store_url` milik app itu, `other_app_store_url` = app satunya (tautan "Jualan di KAKI LIMA" / "Belanja di KAKI LIMA"). Nomor bantuan diambil dari `kontak.wa_admin`. Prinsip: tenggat yang terlihat pengguna (sisa waktu respons, dsb.) **selalu** dikirim server sebagai timestamp pada objek transaksinya, bukan dihitung app dari parameter. `server_time` memakai offset zona `X-Timezone`; `timezones` adalah daftar zona yang dikenal (untuk label).

### E11 Daftarkan token FCM

Dipanggil setelah login, saat token diperbarui FCM (`onTokenRefresh`), dan saat aplikasi dibuka (memperbarui `last_seen_at`).

Request
```json
{ "fcm_token": "dXk…", "platform": "ANDROID", "app": "MERCHANT", "app_version": "1.0.0", "device_name": "Redmi 9A" }
```
Respons 200 `{ "data": { "registered": true } }`. Upsert berdasar `token`; bila token milik akun lain → dipindah ke akun ini. *(v1.3)* `app` harus sama dengan scope token (`MERCHANT` ↔ `pedagang`, `CUSTOMER` ↔ `pembeli`), selain itu 422; `access_token_id` diisi token yang dipakai. Satu HP yang memasang kedua app punya dua token FCM berbeda — masing-masing tercatat terpisah.

| HTTP | Kode | Pesan |
|---|---|---|
| 422 | `DATA_TIDAK_VALID` | `errors.fcm_token`: "Token perangkat tidak valid." |

### E12 Hapus token FCM

`POST /api/v1/devices/remove` *(v1.5, D-24)* — request `{ "fcm_token": "dXk…" }` → 204 (idempoten, 204 juga bila tidak ada). Alasan ganti dari `DELETE` + body: body pada DELETE tidak punya arti baku dan bisa dibuang proxy/klien.

### E13 Daftar notifikasi

`GET /api/v1/notifications?page=1` — *(v1.3)* parameter `mode` dihapus; server hanya mengembalikan notifikasi untuk app sesuai scope token (`tbr_notifications.app`). Field `mode` di respons diganti `app`.

Respons 200
```json
{
  "data": [
    {
      "id": "9b1c…",
      "kind": "VERIFIKASI_DISETUJUI",
      "app": "MERCHANT",
      "title": "Lapak disetujui",
      "body": "Selamat! Bakso Pak Darto sudah disetujui. Tekan Mulai Jualan untuk mulai.",
      "target": { "screen": "SELLER_HOME", "id": null },
      "read_at": null,
      "created_at": "2026-11-17T10:02:00+07:00"
    }
  ],
  "meta": { "page": 1, "per_page": 20, "total": 3, "unread": 1 }
}
```

### E14 / E15 Tandai dibaca

E14 → 204; 404 `TIDAK_DITEMUKAN` bila bukan milik pengguna. E15 → 204.

### E19 Cari wilayah *(v1.4)*

`GET /api/v1/areas?q=sukajadi&limit=10` — minimal 3 huruf; `limit` default 10, **maks. 20**; tanpa token; rate limit jelajah tamu. *(v1.5, D-23)* Mencari tingkat **KELURAHAN dan KECAMATAN** (field `level` di respons; kelurahan diurutkan lebih dulu); `lat`/`lng` = titik pusat sendiri atau induk terdekat (D-01). Setiap item membawa `code`. Teks bebas pembeli tidak dikirim ke server (D-02).

Respons 200
```json
{
  "data": [
    { "id": 30211, "code": "32.73.10.1001", "level": "KELURAHAN", "name": "Sukajadi", "label": "Sukajadi, Kec. Sukajadi, Kota Bandung", "lat": -6.8899, "lng": 107.5938, "timezone": "Asia/Jakarta" }
  ]
}
```

| HTTP | Kode | Pesan |
|---|---|---|
| 422 | `DATA_TIDAK_VALID` | `errors.q`: "Ketik minimal 3 huruf nama daerah." |
| 429 | `TERLALU_BANYAK_PERMINTAAN` | (umum) |

Daftar kosong → app menampilkan "Daerah tidak ditemukan. Coba nama kelurahan atau kecamatan."

### E20 Kartu sambutan dilihat *(v1.4)*

Request kosong → 204; mengisi `welcome_seen_at` (idempoten). E04 menambah `seller.show_welcome: true` bila `registration_channel = ADMIN` dan `welcome_seen_at` kosong.

### E16 Daftar alasan

`GET /api/v1/reason-options?group=…` → `[{ "code": "…", "label": "…" }]`. Disiapkan untuk PLAN-04 dst. (tolak/batal pesanan).

### 7.3 Payload push FCM (standar untuk semua plan)

```json
{
  "notification": { "title": "Lapak disetujui", "body": "Selamat! Bakso Pak Darto sudah disetujui." },
  "data": { "kind": "VERIFIKASI_DISETUJUI", "notification_id": "9b1c…", "screen": "SELLER_HOME", "id": "" },
  "android": { "notification": { "channel_id": "kl_umum" }, "priority": "high" }
}
```

Setiap push juga disimpan ke `tbr_notifications` (E13). *(v1.3)* Setiap notifikasi punya app tujuan (`CUSTOMER`/`MERCHANT`, kolom "App" §8.3); push hanya dikirim ke `tbs_device_tokens` milik penerima **dengan app yang sama**. Pengiriman push dilakukan job antrian (driver database), bukan di dalam request. Untuk tampilan yang sedang terbuka (status pesanan, lokasi live — plan berikutnya) server juga menyiarkan event lewat Reverb; push FCM tetap jalan untuk app di latar.

**Dua jenis pesan FCM (v1.1):**

| Jenis | Dipakai untuk | Bentuk FCM | Alasan |
|---|---|---|---|
| Biasa | Verifikasi, status pesanan, pengingat, dll. | `notification` + `data`, `priority: high`, kanal `kl_umum` | Ditampilkan sistem walau app tertutup |
| **Mendesak** | Pesanan baru (PLAN-04), Open PO/request baru bila diputuskan sama | **Hanya `data`** (`"urgent": "1"`), `android.priority: "high"`, `ttl` = sisa `pesanan.batas_respons_menit` | App sendiri yang membangun notifikasi dengan full-screen intent di kanal `kl_pesanan_baru`; pesan `notification` biasa tidak bisa membuka layar penuh saat app di latar |

Contoh pesan mendesak (dipakai PLAN-04):
```json
{
  "data": { "kind": "PESANAN_BARU", "urgent": "1", "notification_id": "…", "screen": "ORDER_INCOMING", "id": "8812", "deadline_at": "2026-11-20T10:05:00+07:00" },
  "android": { "priority": "high", "ttl": "300s" }
}
```

**Kanal notifikasi Android (dibuat app sejak PLAN-01, nama tampil Bahasa Indonesia).** *(v1.3)* `kl_pesanan_baru`, `kl_lokasi`, `kl_sesi` **hanya di app Pedagang**; `kl_umum` di kedua app (app Pembeli memakai `kl_umum` untuk status pesanan).

| Kanal | Nama tampil | Kepentingan | Perilaku | Mulai dipakai |
|---|---|---|---|---|
| `kl_pesanan_baru` | Pesanan baru | `IMPORTANCE_HIGH` (maks) | Nada khusus keras **berulang sampai dibuka** (`FLAG_INSISTENT`), getar panjang berulang, tampil di layar kunci (`VISIBILITY_PUBLIC`), **full-screen intent** ke layar pesanan baru; bila izin layar penuh tidak ada → heads-up berbunyi berulang | PLAN-04 (UR-PSN-05, UR-NTF-03) |
| `kl_lokasi` | Lokasi jualan | `IMPORTANCE_HIGH` | Heads-up "Anda pindah tempat?" dengan **3 tombol aksi berbobot sama** [Mangkal di Sini] [Keliling] [Berhenti Jualan], suara standar | PLAN-02 (UR-LOK-08, UR-NTF-04) |
| `kl_sesi` | Sedang berjualan | `IMPORTANCE_LOW` | Notifikasi permanen foreground service mode Keliling, tanpa suara | PLAN-02 (NFR-03) |
| `kl_umum` | Info umum | `IMPORTANCE_DEFAULT` | Suara standar | PLAN-01 |

**Izin Android yang disiapkan (manifest & layar penjelasan), diminta saat dibutuhkan:**

| Izin | Kapan diminta | Plan |
|---|---|---|
| `POST_NOTIFICATIONS` (Android 13+) | Setelah login (H05) — kedua app | PLAN-01 |
| `USE_FULL_SCREEN_INTENT` (Android 14+: harus diizinkan pengguna lewat pengaturan) | Saat pertama login di app Pedagang (H14) — hanya app Pedagang | PLAN-01 (layar), PLAN-04 (dipakai) |
| Pengecualian optimasi baterai / autostart (Xiaomi, Oppo, Vivo, dsb.) | Panduan bergambar di H14 | PLAN-01 (layar) |
| `ACCESS_FINE_LOCATION`, `FOREGROUND_SERVICE_LOCATION` | Mulai Jualan pertama (app Pedagang) | PLAN-02 |
| `ACCESS_BACKGROUND_LOCATION` ("Izinkan sepanjang waktu") | Sekali saat pertama memilih Mangkal, dengan penjelasan menonjol (BR-LOK-10) — **hanya app Pedagang**; app Pembeli cukup lokasi saat dipakai (PLAN-03) | PLAN-02 |

---

## 8. Notifikasi

### 8.1 Tautan aplikasi lewat WhatsApp Admin (jalur A) — diputuskan K-02 (v1.2)

| Hal | Ketentuan |
|---|---|
| Pemicu | Halaman sukses W04 setelah V1 berhasil, atau tombol **Kirim lewat WhatsApp** di W05 kapan saja (mis. pedagang ganti HP) |
| Cara | Tombol membuka `https://wa.me/<nomor E.164 tanpa +>?text=<pesan URL-encoded>` di tab baru / aplikasi WhatsApp Admin. **Admin menekan kirim sendiri.** Sistem tidak mengirim apa pun secara otomatis; **tidak ada QR code** di rilis 1 |
| Isi pesan (template) | "Halo Pak/Bu {nama}, lapak *{nama_usaha}* sudah terdaftar di KAKI LIMA.<br>1. Pasang aplikasinya: {play_store_url}<br>2. Buka aplikasi, ketik nomor HP ini: {nomor_hp_lokal}<br>3. Masukkan kode 6 angka yang dikirim lewat WhatsApp (atau SMS).<br>Jangan berikan kode itu kepada siapa pun, termasuk Admin.<br>Butuh bantuan? WhatsApp Admin {kontak}." |
| Variabel | `{nama}` nama pemilik, `{nama_usaha}`, `{play_store_url}` = tautan Play Store **app Pedagang** (`id.kakilima.merchant`, dari `.env`), `{nomor_hp_lokal}` format `0812-3456-7890`, `{kontak}` (`kontak.wa_admin`, K-13 diputuskan) |
| Pencatatan | Klik tombol dicatat di `tbh_audit_logs` (`seller.whatsapp_link_opened`, admin, waktu). Tidak ada `message_logs` karena tidak lewat penyedia |
| Catatan | Tidak berisi kode OTP atau kata sandi. Panjang pesan ≤ 1.000 karakter agar URL wa.me aman di semua browser |
| `kontak.wa_admin` kosong *(2026-12-31, perbaikan BUG-005, sudah diimplementasi)* | Baris terakhir pesan menjadi **"Butuh bantuan? Balas pesan ini."** (bukan "WhatsApp Admin -."), karena pesan memang dikirim dari WhatsApp Admin sendiri |

### 8.2 OTP

| Saluran | Isi |
|---|---|
| WhatsApp (template autentikasi) | "{kode} adalah kode masuk KAKI LIMA. Jangan berikan kode ini kepada siapa pun, termasuk Admin." + tombol salin / isi otomatis |
| SMS | "<#> {kode} kode masuk KAKI LIMA. Jangan berikan kepada siapa pun. {app_hash}" (format SMS Retriever Android agar terisi otomatis). *(v1.3)* `app_hash` berbeda per app (dihitung dari package + kunci tanda tangan); server memilih hash sesuai `app` di E01 (field `app` ditambahkan ke request E01, wajib) |

### 8.3 Push & kotak notifikasi (PLAN-01)

| Kode `kind` | Pemicu | Penerima | App | Judul / isi | Tujuan ketuk |
|---|---|---|---|---|---|
| `VERIFIKASI_DISETUJUI` | V3 | Pedagang | MERCHANT | Lapak disetujui / "Selamat! {nama_usaha} sudah disetujui. Tekan Mulai Jualan untuk mulai." | Beranda pedagang |
| `VERIFIKASI_DITOLAK` | V4 | Pedagang | MERCHANT | Pendaftaran perlu diperbaiki / "{alasan}. Ketuk untuk memperbaiki." | Layar status pendaftaran |
| `PEDAGANG_DINONAKTIFKAN` | V6 | Pedagang | MERCHANT | Lapak dinonaktifkan / "Lapak Anda dinonaktifkan Admin: {alasan}. Hubungi Admin untuk info." | Beranda pedagang |
| `PEDAGANG_DIAKTIFKAN` | V7 | Pedagang | MERCHANT | Lapak aktif lagi / "Lapak Anda sudah bisa berjualan lagi." | Beranda pedagang |
| — *(v1.4, M-09)* | Akun pembeli baru | — | — | **Tidak ada** notifikasi sambutan untuk pembeli | — |
| (portal) | V2, V5 | Admin | — | Badge angka di menu Verifikasi + kartu dashboard (tanpa push/email di rilis 1, K-10) | W06 |

Akun yang dinonaktifkan (AT-08) tidak menerima push; token login (kedua app) dicabut dan token FCM dihapus. Bila pedagang belum memasang app Pedagang (tidak ada token `MERCHANT`), notifikasi tetap tersimpan di kotak notifikasi app Pedagang dan terlihat saat pertama login.

---

## 9. Layar aplikasi HP (untuk kl-uiux-expert)

Mengikuti PR-01..05: satu pertanyaan per layar untuk pedagang, tombol besar, ikon + teks sehari-hari.

*(v1.3)* Ada **dua app Flutter**: app Pembeli (`id.kakilima.customer`, repo `kakilima-mob-cust`) dan app Pedagang (`id.kakilima.merchant`, repo `kakilima-mob-merchan`). Layar bersama (login, OTP, nama, izin notifikasi, notifikasi, akun, layar error) dibangun **sekali** di paket `kakilima_core` (repo `kakilima-mob-core`, dependensi git) bersama tema, model, klien API hasil generate OpenAPI, dan penyimpanan token; tiap app hanya memasang layar miliknya. Kolom **App**: P = app Pembeli, D = app Pedagang, P+D = keduanya (dari `kakilima_core`).

*(v1.4)* Identitas app: nama tampil **"KAKI LIMA"** (Pembeli, ikon dominan oranye) dan **"KAKI LIMA Pedagang"** (ikon dominan cokelat), M-05; flavor `dev` menambah " Dev" pada nama. Font dibundel di `kakilima_core`. Tidak ada tab/menu "segera hadir" (AT-27). Mockup acuan: `doc/uiux/mockup/20-plan01-app-pedagang.html`, `21-plan01-app-pembeli.html`, `22-plan01-admin.html`.

| # | Layar | App | Isian / elemen minimal | Catatan |
|---|---|---|---|---|
| H01 | Pembuka (splash) | P+D | Logo; cek `/app-config` (header `X-App-Id`) & versi; perpanjang token bila perlu (E18) | 426 → H13 |
| H02 | Masuk | P+D | **1 isian**: nomor HP (keyboard angka, contoh `0812…`), tombol besar "Kirim Kode" | Teks kecil: syarat & kebijakan privasi. App Pedagang: judul "Masuk untuk berjualan" |
| H03 | Kode OTP | P+D | 6 kotak, isi otomatis (SMS Retriever / WhatsApp), hitung mundur kirim ulang, "Ganti nomor", "Kirim lewat SMS" | Pesan error di bawah kotak |
| H04 | Nama Anda | P+D | **1 isian**: nama | Hanya akun baru (nama sama di kedua app) |
| H05 | Izin notifikasi | P+D | Penjelasan 1 kalimat + gambar, tombol "Izinkan" | Android 13+ (`POST_NOTIFICATIONS`). App Pedagang: ditampilkan setelah login; **ditolak tetap lanjut** + pengingat tetap di H07 (AT-21, M-01). App Pembeli: ditampilkan setelah login (bukan saat tamu) |
| H06 | Beranda pembeli (kerangka) | P | Tempat peta (PLAN-03). *(v1.4)* Dibuka **tanpa login** (tamu, AT-20). Menu bawah PLAN-01: **Beranda, Notifikasi, Akun** (tab Pesanan disembunyikan sampai PLAN-04, AT-27); untuk tamu, Notifikasi & Akun membuka lembar "Masuk dulu" | Baris wilayah di atas peta ("Sekitar Sukajadi · Ganti") bila lokasi dipilih manual |
| H06·L *(v1.4, M-06)* | Izin lokasi (app Pembeli) | P | Penjelasan 1 kalimat ("Untuk menampilkan pedagang di sekitar Anda") + gambar, tombol "Izinkan lokasi", tautan "Pilih daerah sendiri" | Diminta saat pertama membuka Beranda (lokasi saat dipakai saja, bukan latar). Ditolak → H15 |
| H15 *(v1.4, M-08)* | Pilih daerah | P | **1 isian**: ketik nama kelurahan/daerah (≥ 3 huruf) → daftar hasil E19 → ketuk satu | Pilihan disimpan lokal; bisa diganti dari H06; tombol "Pakai lokasi saya" bila izin kemudian diberikan |
| H07 | Beranda pedagang (kerangka) | D | Nama lapak, badge status verifikasi, tempat tombol besar Mulai Jualan (PLAN-02; aktif hanya TERVERIFIKASI). *(v1.4)* Kartu sambutan **"Lapak Anda sudah siap"** sekali untuk jalur A (AT-22, E20); pengingat tetap bila izin notifikasi mati (AT-21). Menu bawah PLAN-01: **Beranda, Notifikasi, Akun** (tab Pesanan & Dagangan disembunyikan, M-03) | Untuk NONAKTIF: alasan + tombol WhatsApp Admin |
| H08 | Daftar jadi pedagang — langkah 1..5 | D | Satu layar per isian: (1) nama usaha, (2) jenis dagangan = grid ikon kategori, (3) Keliling / Mangkal / Keliling & Mangkal = 3 kartu besar bergambar (label baku D-20), (4) foto lapak, (5) foto KTP (bingkai panduan saat kamera) — *(v1.4, M-04)* keduanya bisa **"Ambil foto" atau "Pilih dari galeri"** + centang persetujuan. Ringkasan → "Kirim" | *(v1.3)* Muncul otomatis setelah login di app Pedagang bila belum punya profil. Di app Pembeli, menu Akun "Jualan di KAKI LIMA" membuka Play Store app Pedagang (`other_app_store_url`). Draf disimpan lokal bila keluar di tengah |
| H09 | Status pendaftaran | D | Menunggu: ilustrasi + "Admin sedang memeriksa" + tombol WhatsApp Admin + "Ubah data". Ditolak: alasan + catatan + tombol "Perbaiki" (membuka H08 dengan data terisi, langsung ke langkah yang bermasalah bila alasannya foto) | |
| H10 | Notifikasi | P+D | Daftar, belum dibaca tebal, ketuk → tujuan; "Tandai semua dibaca" | Tiap app hanya menampilkan notifikasinya sendiri (E13) |
| H11 | Akun saya | P+D | Nama (ubah), nomor HP (hanya tampil; teks "Ganti nomor? Hubungi Admin" + tombol WhatsApp Admin, AT-18), tautan ke app satunya ("Jualan di KAKI LIMA" di app Pembeli / "Belanja di KAKI LIMA" di app Pedagang; buka app bila terpasang, selain itu Play Store), Bantuan (WhatsApp Admin), versi, Keluar, "Keluar dari semua HP" (E17) | *(v1.3)* tidak ada "Pindah mode" |
| H12 | Akun dinonaktifkan | P+D | Pesan + tombol WhatsApp Admin | Dari 403 `AKUN_DINONAKTIFKAN` |
| H13 | Perlu pembaruan | P+D | Pesan + tombol "Perbarui" (Play Store app itu) | Dari 426 |
| H14 | Siapkan HP untuk pesanan *(v1.1)* | D | Hanya app Pedagang, sekali setelah login pertama: (1) "Izinkan pesanan tampil layar penuh" → buka pengaturan `USE_FULL_SCREEN_INTENT` (Android 14+); (2) panduan bergambar matikan optimasi baterai / nyalakan autostart sesuai merek HP; tombol "Coba bunyi pesanan" | Bisa dilewati ("Nanti saja"); Beranda pedagang menampilkan pengingat kecil selama belum lengkap (PR-05). Tampilan mengikuti DESIGN_SYSTEM v2.2 |

---

## 10. Seed data master (untuk kl-db)

### 10.1 Kategori awal

| Urut | Nama | Slug |
|---|---|---|
| 1 | Bakso & Mie Ayam | bakso-mie-ayam |
| 2 | Sate | sate |
| 3 | Nasi Goreng & Mie Goreng | nasi-goreng |
| 4 | Nasi & Lauk (uduk, pecel, rames) | nasi-lauk |
| 5 | Soto & Sop | soto-sop |
| 6 | Bubur | bubur |
| 7 | Siomay, Batagor & Cilok | siomay-batagor |
| 8 | Gorengan | gorengan |
| 9 | Martabak & Terang Bulan | martabak |
| 10 | Roti & Kue | roti-kue |
| 11 | Jajanan Pasar | jajanan-pasar |
| 12 | Seblak & Jajanan Pedas | seblak |
| 13 | Rujak, Asinan & Buah Potong | rujak-buah |
| 14 | Es & Minuman | es-minuman |
| 15 | Kopi Keliling | kopi |
| 16 | Jamu | jamu |
| 17 | Sayur & Bumbu Dapur | sayur |
| 18 | Ikan, Ayam & Daging | ikan-daging |
| 19 | Buah | buah |
| 20 | Lainnya | lainnya |

Ikon: kl-uiux-expert menyiapkan 20 ikon sederhana (lihat `doc/uiux/`); sebelum siap memakai ikon cadangan.

### 10.2 Admin awal

| Isian | Sumber |
|---|---|
| Nama, email | `.env`: `ADMIN_SEED_NAME`, `ADMIN_SEED_EMAIL` |
| Kata sandi sementara | `.env`: `ADMIN_SEED_PASSWORD` (tidak di-commit; seeder menolak jalan bila kosong; nilainya **tidak pernah** ditulis di dokumen, tiket, atau chat) |
| Peran | `SUPER_ADMIN`, `must_change_password = true` |

*(v1.3)* Seeder ditulis sebagai seeder Laravel Rust dan dijalankan dengan perintah seed CLI `laravel` (lihat dokumentasi resmi 0.5.0; pastikan `laravel --version` menampilkan "Laravel CLI", bukan installer PHP). Urutan: kategori → alasan → parameter → admin awal.

### 10.3 Parameter sistem

**39 parameter** (§6.5): 32 parameter tabel 5.1 USER_REQUIREMENTS v1.4 (semua berstatus disetujui, termasuk `pesanan.tawaran_ambil_menit` 15 dan `po.pengingat_pedagang` 06.00 — T12) + 7 parameter grup `otp`/`kontak` (K-03, K-13). Nilai awal `kontak.wa_admin` dibaca dari `.env` saat seed. Isi: nilai awal, rentang, step, satuan, label (**teks §6.5.1**), `is_public`. Seeder bersifat **idempoten**: menambah parameter yang belum ada, **tidak** menimpa nilai yang sudah diubah Admin.

### 10.4 Alasan

Isi §6.4 (idempoten berdasar `group` + `code`), termasuk grup `PESANAN_TOLAK` dengan `TIDAK_BISA_ANTAR` "Tidak bisa antar, bisa diambil" (v1.2).

### 10.5 Data uji (hanya lingkungan dev/staging)

5 pembeli, 6 pedagang (2 jalur A TERVERIFIKASI, 1 MENUNGGU_VERIFIKASI, 1 DITOLAK, 1 NONAKTIF, 1 KEDUANYA), nomor uji dengan OTP tetap (driver `LOG`, nilai kode di `.env` dev, ditolak di produksi). *(v1.3)* Seeder data uji tidak boleh terdaftar di perintah seed produksi.

---

## 11. Analisis dampak & risiko

### 11.1 Dampak terhadap kode & dokumen yang ada

`web/` dan `mobile/` belum berisi kode aplikasi (proyek baru), jadi tidak ada kode yang harus diubah. Dampak dokumen:

| Dokumen | Dampak |
|---|---|
| `doc/bpmn/STATUS_FLOW.md` | Tidak menambah status. Kode transisi V1..V7 hanya di plan ini. v1.3: catatan nama tabel fisik riwayat (`tbh_*`) |
| `doc/bpmn/BP-01` | Tidak berubah alurnya; v1.3: catatan jalur B dilakukan di app Pedagang |
| `doc/bpmn/BP-04`, `BP-05` *(v1.4)* | BP-04: pembeli boleh mencari sebagai tamu; BP-05: gerbang login sebelum checkout. STATUS_FLOW **tidak berubah** (tamu bukan status; pesanan hanya dibuat oleh akun login) |
| `USER_REQUIREMENTS.md` v1.4 | Ruang lingkup dua app + stack, Q16–Q20, parameter `otp.*`/`kontak.wa_admin`, T12/T13 selesai |
| `doc/arsitektur/arsitektur-kakilima.html` | Acuan stack (disetujui 2026-12-25); tidak diubah oleh plan ini |
| `CLAUDE.md` & `.claude/agents/*` | **Perlu diperbarui** (masih menyebut PHP/Laravel 11, Blade, Sanctum, MySQL, satu app) — di luar wilayah tulis analis; usulan teks diserahkan ke koordinator |
| `doc/project-plan/USER_STORY.md` | Baris "Web (Admin) → PHP" sudah tidak sesuai; dokumen sumber pemilik produk, tidak diubah analis |
| `doc/uiux/DESIGN_SYSTEM.md` v2.2 | Tetap acuan tampilan portal & HP (tabel padanan Flutter/CSS tetap berlaku; CSS dipetakan ke Tailwind). Mockup yang menampilkan "Pindah mode" perlu diselaraskan kl-uiux-expert (H11) |
| `.env.example` | Variabel baru (§13.2) — tugas kl-devops |
| `web/kakilima/openapi/openapi.yaml` | Dibuat kl-api dari §7 sebelum implementasi (spec-first) |
| Plan berikutnya | Wajib memakai: `tbm_seller_profiles.selling_status` & kolom antar (PLAN-02), `tbm_reason_options` untuk alasan tolak/batal (PLAN-04), envelope & kode error §7.1, scope token per app, kanal `kl_pesanan_baru` (app Pedagang), AT-10 (simpan tenggat saat transaksi dibuat), prefiks tabel §5.0 |

### 11.2 Risiko

| # | Risiko | Dampak | Mitigasi |
|---|---|---|---|
| RK-1 | Penyalahgunaan OTP (SMS pumping / spam nomor) membengkakkan biaya | Tinggi | Batas per nomor & IP (§5.4), hanya nomor `+628`, pantau `message_logs` harian, alarm biaya di penyedia; Play Integrity rilis 2 |
| RK-2 | OTP tidak sampai (operator / WhatsApp tidak terpasang) | Tinggi — pengguna tidak bisa masuk | WhatsApp utama + SMS cadangan, tombol "Kirim lewat SMS", Admin bisa membantu via telepon (tanpa melihat kode) |
| RK-3 | Persetujuan template WhatsApp Business butuh waktu | Sedang — menunda rilis | Ajukan template sejak awal PLAN-01; driver SMS / `LOG` tetap jalan |
| RK-4 | Kebocoran foto KTP (data pribadi, UU PDP No. 27/2022) | Tinggi | Disk privat, URL bertanda tangan ≤ 5 menit, audit setiap akses, persetujuan eksplisit, retensi (K-08) |
| RK-5 | Admin salah ketik nomor HP pedagang jalur A | Sedang — pedagang tidak bisa masuk | *(v1.4)* Nomor ditampilkan besar di ringkasan sebelum simpan (tanpa isian ulang, M-13), kirim tautan lewat WA (langsung terlihat salah bila tidak terkirim), Admin bisa ubah nomor selama `phone_verified_at` masih kosong |
| RK-6 | Pedagang awam tidak mengizinkan notifikasi → pesanan tidak berbunyi (PLAN-04) | Tinggi | Layar izin H05 ditampilkan di app Pedagang; bila ditolak pedagang tetap lanjut (M-01) tetapi Beranda menampilkan **pengingat tetap** sampai izin diberikan (AT-21); Admin dapat melihat status izin notifikasi per pedagang (usulan PLAN-02) |
| RK-7 | Satu kategori per lapak terlalu sempit | Rendah | Kategori produk opsional (PLAN-02); evaluasi setelah pilot (K-06) |
| RK-8 | Perubahan parameter berdampak ke transaksi berjalan | Sedang | AT-10 + uji regresi di setiap plan |
| RK-9 | Token login dicuri dari HP yang dipinjamkan | Sedang | Token disimpan ter-hash, kedaluwarsa 180 hari; cabut semua token saat akun dinonaktifkan; pengguna (E17) & Admin (W07) bisa "keluarkan semua HP" (K-12) |
| RK-10 | Kebijakan Google Play membatasi `USE_FULL_SCREEN_INTENT` (Android 14+ hanya otomatis untuk aplikasi telepon/alarm) → layar penuh pesanan baru tidak muncul | Tinggi | Cadangan heads-up berbunyi berulang di kanal `kl_pesanan_baru`; layar H14 mengarahkan pedagang memberi izin; deklarasi penggunaan di Play Console; layar penuh selalu muncul bila app sedang terbuka |
| RK-11 | HP kelas bawah (Xiaomi/Oppo/Vivo) mematikan app di latar → pesan FCM mendesak terlambat/hilang | Tinggi | Pesan data prioritas tinggi, panduan autostart/baterai di H14, uji U68c; antrian Beranda tetap menampilkan pesanan saat app dibuka |
| RK-13 | *(v1.2)* Zona waktu lapak salah terisi (titik dekat batas provinsi, posisi GPS pertama keliru) → batas Open PO / pengingat meleset 1–2 jam | Sedang | Penentuan zona berbasis provinsi, Admin dapat mengoreksi (W05) dan koreksi mengunci nilai; label zona selalu tampil di portal; uji U72–U75 |
| RK-14 | *(v1.2; v1.3 stack baru)* Kesalahan konversi waktu (server/DB memakai zona default, app memakai jam HP) | Tinggi | Kolom `timestamptz`, sesi PostgreSQL `TimeZone=UTC`, proses Rust `APP_TIMEZONE=UTC`; satu modul konversi zona di backend (basis data IANA); API selalu dengan offset; uji lintas zona di setiap plan (terutama PLAN-05 Open PO) |
| RK-15 | *(v1.2)* wa.me manual bergantung pada Admin; pedagang bisa tidak menerima tautan bila Admin lupa menekan kirim | Rendah | Tombol utama di halaman sukses W04, bisa diulang dari W05; pedagang yang didatangi langsung bisa dibantu memasang di tempat |
| RK-12 | Izin lokasi latar (geofence Mangkal, PLAN-02) memerlukan deklarasi Play Console + video + penjelasan menonjol; peninjauan bisa ditolak/tertunda | Tinggi — menunda rilis | Siapkan deklarasi sejak PLAN-02; BR-LOK-10 memastikan aplikasi tetap berfungsi tanpa izin latar. *(v1.3)* Izin latar hanya di app Pedagang, sehingga peninjauan app Pembeli tidak ikut tertahan |
| RK-16 | *(v1.3)* Framework Laravel Rust masih beta 0.x: API bisa berubah, dokumentasi terbatas, bug belum ketahuan, sumber informasi pihak ketiga bisa keliru | Tinggi — bisa memperlambat semua plan | Kunci versi **0.5.0** (`Cargo.lock` di-commit); baca dokumentasi resmi dari **tag versi yang dipakai** (tag `v0.5.0`, repo `laravel/rust-framework`, folder `docs`; bukan cabang `0.x`) sebelum menulis kode; logika bisnis di modul service yang **tidak bergantung framework** sehingga bisa dipindah; **cadangan: Axum murni** dengan struktur lapisan yang sama; naik ke 1.0 hanya lewat panduan upgrade resmi dan uji regresi penuh (U01–U90); ukuran PLAN-01 dinaikkan ke L |
| RK-17 | *(v1.3)* WebSocket Reverb bawaan: operasi produksi terdokumentasi untuk Laravel Cloud; self-host di server sendiri belum terbukti (proxy Nginx `Upgrade`, batas koneksi, RAM) | Sedang — fitur live (lokasi pedagang, status pesanan) PLAN-02/03/04 | Uji coba self-host di server dev sebelum PLAN-02 dikerjakan (U89); cadangan **polling 10–15 detik** dengan endpoint REST yang sama; app tidak bergantung WebSocket untuk kebenaran data (WebSocket hanya mempercepat tampilan) |
| RK-18 | *(v1.3)* OpenAPI ditulis tangan → bisa berbeda dari implementasi; klien Dart/TS hasil generate menjadi salah | Sedang | Spec-first: ubah spec dulu, baru kode; kl-qa menjalankan uji kontrak API terhadap spec di setiap plan (U81–U83); klien di-generate ulang dari spec, tidak diedit manual; versi spec ditandai di `info.version` |
| RK-19 | *(v1.3)* Nama perintah `laravel` bentrok dengan Laravel Installer PHP (Herd) di laptop pengembang → perintah migrasi salah jalan | Rendah | Cek `laravel --version` harus menampilkan "Laravel CLI" sebelum migrate/seed; atur urutan PATH; dicatat di panduan agent |
| RK-21 | *(v1.3)* **Server dev pernah dibobol** (malware lewat database terbuka, 18–21 Des 2026); sisa malware/backdoor bisa tertinggal sampai server dibangun ulang; kredensial bisa bocor | **Sangat tinggi** — data akun & foto KTP pengguna | Deploy ditahan sampai server bersih (D00); dev & uji di laptop; akun DB `kakilima_app` hak minimal, `pg_hba` lokal + VPN saja, scram-sha-256; port DB tidak pernah dibuka; hardening D19–D28; tidak memakai data uji asli di server sebelum bersih; rotasi semua rahasia KAKI LIMA saat deploy pertama ke server yang bersih |
| RK-22 | *(v1.4, M-07)* Mode tamu: endpoint publik bisa di-scrape (daftar & posisi pedagang dikumpulkan pihak lain) atau dibanjiri permintaan | Sedang | Rate limit IP + `X-Install-Id` (§5.4), batas 50 hasil & radius, cache 10–15 detik, tanpa riwayat posisi, tanpa nomor HP untuk tamu, tanpa WebSocket untuk tamu (§7.1a); pantau lonjakan per IP (D12) |
| RK-20 | *(v1.3)* RAM server dev terbatas (± 870 MB bebas, dipakai bersama 3 aplikasi lain) | Sedang | Satu biner (web + WebSocket) + satu worker; build di laptop/CI, bukan di server; batasi pool koneksi PostgreSQL; pantau memori setelah deploy (D17) |

---

## 12. Keputusan pemilik produk

*(v1.3)* Semua keputusan K-01..K-16 sudah **diputuskan**. K-03..K-10 dan K-12..K-16 diputuskan 2026-12-25 **sesuai rekomendasi analis** (kolom kanan); kolom "Diterapkan di" menunjukkan bagian yang sudah memakai keputusan itu. Pertanyaan yang masih terbuka untuk plan ini ada di §12.1.

| # | Pertanyaan | Pilihan | Keputusan / rekomendasi yang diambil |
|---|---|---|---|
| K-01 | Penyedia & saluran OTP — **DISETUJUI (a) WhatsApp + cadangan SMS** | (a) WhatsApp resmi (Meta Cloud API / BSP lokal) + cadangan SMS; (b) SMS saja via penyedia lokal; (c) Firebase Phone Auth | **(a)**: hampir semua pedagang & pembeli memakai WhatsApp, umumnya lebih andal dan biaya per pesan bersaing; SMS sebagai cadangan. Kode dibuat & diverifikasi backend (driver `OtpSender`: `whatsapp`, `sms`, `log`) agar penyedia mudah diganti. (c) praktis tetapi mengikat verifikasi ke klien Firebase dan kurang fleksibel. Bandingkan harga terkini sebelum memilih |
| K-02 | Pengiriman tautan aplikasi ke pedagang jalur A — **DIPUTUSKAN (2026-11-20): tombol wa.me manual saja** | (a) Manual: tombol wa.me + QR; (b) otomatis via template WA/SMS | Keputusan pengguna: setelah Admin menyimpan, tombol "Kirim lewat WhatsApp" membuka wa.me dengan pesan terisi; Admin menekan kirim sendiri. **Tanpa QR code, tanpa pengiriman otomatis** di rilis 1. Diterapkan di §6.3, §8.1, U21, U26, U27 |
| K-03 | Batas OTP sebagai parameter sistem — **DIPUTUSKAN (2026-12-25)** | | **Parameter sistem grup `otp`** dengan rentang ketat; batas IP tetap konfigurasi. Diterapkan di §5.4, §6.5, §10.3, U47 |
| K-04 | Keamanan login Admin — **DIPUTUSKAN (2026-12-25)** | email + sandi; + 2FA | Email + sandi + throttle (sesi cookie) di rilis 1; 2FA rilis 2. Diterapkan di §0, §6, W01, U56–U58 |
| K-05 | Siapa boleh mengubah Pengaturan Sistem — **DIPUTUSKAN (2026-12-25)** | Semua Admin / hanya SUPER_ADMIN | **Hanya SUPER_ADMIN**; ADMIN hanya melihat. Diterapkan di §6.1, U52 |
| K-06 | Satu kategori per lapak? — **DIPUTUSKAN (2026-12-25)** | Satu / banyak | **Satu** kategori utama (AT-12) |
| K-07 | Tipe "Keliling & Mangkal" (KEDUANYA) — **DIPUTUSKAN (2026-12-25)** | Ada / tidak | **Ada**. Tipe lapak hanya menentukan mode awal & label profil; Keduanya → mode awal Mangkal (BR-LOK-07, BR-LOK-09) |
| K-08 | Retensi foto KTP — **DIPUTUSKAN (2026-12-25)** | Simpan selama akun ada / hapus setelah disetujui / hapus N hari setelah akun ditutup | Simpan privat selama akun aktif, hapus 30 hari setelah akun ditutup, atau 90 hari setelah pendaftaran ditolak & tidak diajukan ulang (tugas terjadwal, D06) |
| K-09 | Pedagang boleh mengubah data saat masih MENUNGGU_VERIFIKASI? — **DIPUTUSKAN (2026-12-25)** | Ya / tidak | **Ya** (AT-06, PR-05) |
| K-10 | Pemberitahuan pendaftar baru ke Admin & target waktu verifikasi — **DIPUTUSKAN (2026-12-25)** | Badge portal / + email / + grup WA | Badge + dashboard di rilis 1; target verifikasi **1×24 jam** ditampilkan ke pedagang |
| K-11 | Zona waktu — **DIPUTUSKAN (2026-11-20): menyesuaikan lapak (WIB/WITA/WIT)** | WIB tetap (NFR-09) / ikut lokasi | Keputusan pengguna: disimpan UTC; lapak punya zona IANA terisi otomatis dari lokasi, bisa dikoreksi Admin; jam Open PO, pengingat, rekap, jadwal mangkal, auto-selesai, laporan harian ikut zona lapak; label zona untuk pembeli beda zona & di portal. Diterapkan di AT-15, §5.1, §5.2, §6.3, §6.5, §7.1, E04, E10, U72–U80, RK-13/14 (USER_REQUIREMENTS BR-WKT) |
| K-12 | Masa berlaku login di HP — **DIPUTUSKAN (2026-12-25)** | Tidak kedaluwarsa / kedaluwarsa N hari tidak aktif | Tidak dipaksa login ulang (PR-05): token `expires_in` **180 hari**, diperpanjang otomatis oleh app (E18) selama dipakai, sehingga praktis hanya kedaluwarsa bila 180 hari tidak dipakai; cabut per perangkat (E03) atau semua (E17, W07). Diterapkan di AT-19, §5.2, §7, U86a–U86c |
| K-13 | Nomor WhatsApp bantuan Admin lewat Pengaturan Sistem — **DIPUTUSKAN (2026-12-25)** | Parameter `kontak.wa_admin` / `.env` | **Parameter** (Admin bisa ganti tanpa deploy; nilai awal dari `.env`). Diterapkan di §6.5, §8.1, E10 |
| K-14 | Rentang nilai parameter §6.5 dan aturan silang §6.6 — **DIPUTUSKAN (2026-12-25)** | | Semua rentang & aturan silang usulan analis disetujui; nilai `pesanan.tawaran_ambil_menit` 15 (5–60) dan `po.pengingat_pedagang` 06.00 (04.00–10.00) disetujui (T12) |
| K-15 | Ganti nomor HP pengguna — **DIPUTUSKAN (2026-12-25)** | Tidak di rilis 1 / lewat Admin / mandiri dengan OTP ganda | **Lewat Admin** (W07) dengan bukti OTP ke nomor baru, **masuk ruang lingkup PLAN-01**. Diterapkan di AT-18, `tbm_users.pending_phone*`, W07, E02, H11, U87–U88 |
| K-16 | Satu akun boleh menjadi pembeli sekaligus pedagang (AT-01)? — **DIPUTUSKAN (2026-12-25)** | Ya / akun terpisah | **Ya**: satu nomor HP = satu akun; akun yang sama bisa login di app Pembeli **dan** app Pedagang (token & scope terpisah per app). Diterapkan di AT-01, L2, §4.2, E02, U84–U86, U88a–U88b |

### 12.2 Keputusan review mockup & mobile (DIPUTUSKAN 2026-12-25, v1.4)

Sumber: review mockup `20-plan01-app-pedagang.html`, `21-plan01-app-pembeli.html`, `22-plan01-admin.html` — semua disetujui pengguna ("ikut saran").

| # | Keputusan | Alasan | Diterapkan di |
|---|---|---|---|
| M-01 | Izin notifikasi ditolak → pedagang tetap lanjut; pengingat tetap di Beranda | Tidak memblokir pedagang awam (PR-05), tetapi risiko pesanan tak berbunyi tetap terlihat | AT-21, H05, H07, RK-6, U98 |
| M-02 | Kartu "Lapak Anda sudah siap" sekali untuk jalur A | Pedagang yang didaftarkan Admin langsung paham lapaknya aktif | AT-22, E20, H07, U99 |
| M-03 | Tab Pesanan/Dagangan disembunyikan di PLAN-01 | Tidak ada tombol mati; tidak membingungkan | AT-27, H06, H07 |
| M-04 | Foto lapak & KTP dari kamera atau galeri | Memudahkan pedagang yang sudah punya foto | AT-23, H08, U100 |
| M-05 | Ikon app Pedagang cokelat, app Pembeli oranye | Dua app mudah dibedakan di layar HP | §9, §0 |
| M-06 | Layar izin lokasi H06·L masuk PLAN-01 | Peta pembeli butuh lokasi sejak pertama dibuka | H06·L, L13 |
| M-07 | **Pembeli boleh melihat Beranda/peta tanpa login (tamu)**; login hanya untuk aksi yang butuh akun | Menurunkan hambatan pertama kali; pembeli melihat manfaat sebelum diminta nomor HP | L12, AT-20, §4.2, §7.1a, §5.4, RK-22, U101–U104; BP-04, BP-05, USER_REQUIREMENTS BR-AKN-07 |
| M-08 | Lokasi ditolak → pilih daerah dengan mengetik nama kelurahan/daerah | Peta tetap berguna tanpa izin lokasi | AT-28, H15, E19, `tbm_areas`, U105 |
| M-09 | Tidak ada notifikasi sambutan untuk pembeli | Tidak mengganggu | §8.3 |
| M-10 | Verifikasi menjadi menu tersendiri dengan badge | Antrian verifikasi pekerjaan harian Admin | W02 |
| M-11 | Menu plan berikutnya disembunyikan | Sama dengan M-03 | AT-27, W02 |
| M-12 | Setujui di W06 = 1 klik + toast Batalkan 5 detik | Cepat, tetap bisa membatalkan salah klik tanpa push terkirim | AT-25, W06, U106 |
| M-13 | W04 tanpa isian HP kedua; nomor ditampilkan besar sebelum simpan | Lebih cepat; pemeriksaan visual cukup | §6.3, RK-5 |
| M-14 | Admin boleh unggah KTP jalur A (opsional); W05 "Tidak ada foto KTP" | Admin bisa melengkapi data bila pedagang bersedia | AT-24, §6.3, W05 |
| M-15 | Label sehari-hari 39 parameter W09 | Admin bukan orang teknis | §6.5.1, §10.3 |
| M-16 | Ganti kata sandi Admin mengeluarkan sesi lain | Sandi bocor tidak bisa dipakai lagi di perangkat lain | AT-26, W11, W12, U107 |
| M-17 | Flutter **3.50.4 / Dart 3.14.4**, `compileSdk 36`, flavor `dev`/`prod` (`.dev`), font dibundel, klien `dart-dio` dari openapi-generator; label "KAKI LIMA Pedagang" | Versi stabil terbaru; dev & prod bisa terpasang bersamaan di satu HP; tampilan sama tanpa internet | §0, D09, D14, D29, U108 |
| M-18 | Server lama hanya untuk **uji coba internal** (data dummy, rahasia uji); production/pilot hanya di server bersih | Server belum dibangun ulang setelah insiden | §0.1, D00, RK-21, T-01-f |

### 12.3 Keputusan teknis atas temuan implementasi (v1.5, 2026-12-28)

Sumber: temuan kl-db (skema), kl-api (OpenAPI 0.2.0 `web/kakilima/openapi/openapi.yaml`, `web/kakilima/src/domain/`). Kolom **Kontrak?** = Ya bila kl-api harus mengubah spec. "Sesuai implementasi" = dokumen mengikuti yang sudah dibuat.

| # | Temuan | Keputusan | Kontrak? |
|---|---|---|---|
| D-01 | `tbm_areas` 4 tingkat + `parent_code`; kelurahan tanpa koordinat | Sesuai implementasi. Koordinat kelurahan = titik pusat induk terdekat yang punya koordinat (§5.2) | Tidak |
| D-02 | Letak teks bebas daerah | Pedagang: `tbm_seller_spots.custom_area_name` + `area_code` opsional (sesuai implementasi). Pembeli: **hanya di HP**, sebagai label di samping daerah resmi yang tetap dipilih; server tidak menyimpannya | Tidak |
| D-03 | `unique(phone)` parsial `WHERE deleted_at IS NULL` (juga `user_id` profil, nama/slug kategori) | Sesuai implementasi. Akibat: nomor milik akun yang dihapus permanen-lunak bisa mendaftar lagi sebagai akun baru. Rilis 1 tidak punya hapus akun mandiri, jadi hanya terjadi lewat tindakan teknis; `pending_phone` (AT-18) wajib dicek terhadap akun aktif saja | Tidak |
| D-04 | Nomor Kepmendagri berbeda (data vs README) | Catat nomor yang tertera di file data yang diimpor (300.2.2-2138/2025) + catatan perbedaan; kl-db cek ke publikasi resmi sebelum rilis. Bukan penghambat | Tidak |
| D-05 / D-10 | "10 salah per jam → kunci" tanpa kode parameter | **Konfigurasi teknis** `maks_salah_per_jam` (env, default 10), bukan parameter W09: pengaman brute force tidak boleh bisa dilonggarkan dari layar. Lama kunci tetap memakai parameter `otp.kunci_menit`. Jumlah parameter tetap **39**. K-03 diperjelas: "batas per nomor yang bisa diubah Admin = 6 parameter `otp.*`" | Tidak |
| D-06 | Detail parameter | `otp.*` step = 1. `DAY_TIME`/`TIME`: `unit` null, `step` dalam **menit** (30). `description` boleh null. `tbh_message_logs` mendapat `updated_at` (status diperbarui callback penyedia) | Tidak |
| D-07 | AT-26: framework sudah mengeluarkan sesi lain saat hash sandi berubah | Pakai perilaku bawaan; `password_changed_at` tetap disimpan untuk audit & cadangan bila perilaku bawaan berubah di versi framework berikutnya | Tidak |
| D-08 | Tabel framework diberi prefiks lewat env; pengecualian `migrations`, `job_batches`, `job_batch_jobs` | Sesuai implementasi; §5.0 dan D03 diperbarui | Tidak |
| D-09 | AT-02 angka digit | Koreksi: **9–12 digit setelah `+62`** (10–13 digit lokal dengan `0`), sesuai implementasi | Tidak |
| D-11 | Batas harian OTP: hari kalender atau bergulir? | **Bergulir 24 jam** (sesuai implementasi; tidak bergantung zona) | Tidak |
| D-12 | Pengiriman gagal ikut dihitung batas jam/hari? | **Tidak**, hanya pengiriman yang diterima penyedia (sesuai implementasi; konsisten dengan U71c). Pengaman biaya: batas per IP + jeda kirim ulang tetap berlaku untuk setiap percobaan | Tidak |
| D-13 | Kode diminta di satu app, dimasukkan di app lain | Diperlakukan sebagai **kode salah** (menambah hitungan salah), sesuai implementasi | Tidak |
| D-14 | HMAC kode juga mengikat nomor + tujuan | Disetujui (lebih aman); §5.2 `code_hash` = HMAC(kunci app, phone + purpose + app + kode) | Tidak |
| D-15 | Teks `OTP_BATAS_KIRIM` dan percobaan terakhir | Baku: `OTP_BATAS_KIRIM` → "Terlalu sering minta kode. Coba lagi pukul {HH.mm} {WIB/WITA/WIT}." (jam = saat kuota bergulir terbuka lagi, zona dari `X-Timezone`) + `retry_after` detik. Percobaan terakhir (`OTP_SALAH`, sisa 1) → "Kode salah. Tinggal 1 kali percobaan lagi." | Ya (teks contoh) |
| D-16 | Cara cek rentang `DAY_TIME` | Ubah nilai menjadi satu angka **"menit sebelum pukul 00.00 hari H"** = `hari_sebelum × 1440 − menit_jam`, lalu bandingkan min–maks pada angka itu (bukan hari & jam terpisah; cek terpisah bisa meloloskan/menolak nilai yang salah). Temuan: rentang di §6.5 untuk `po.batas_pesan_default` dan `po.pengingat_pembeli` **terbalik** (nilai awal H-1 20.00 berada di luar "H-1 06.00 – H-3 23.30") → **DIPUTUSKAN pemilik 31 Des 2026 (KP-1, KPT-120): ikut usulan.** Usulan: batas pesan **H-1 23.30 s.d. H-3 06.00**, pengingat pembeli **H-1 23.00 s.d. H-3 06.00** (X3 tetap) | Tidak (hanya nilai seed) |
| D-17 | Step dihitung dari nilai minimum | Disetujui: nilai sah = min + k × step (≤ maks) | Tidak |
| D-18 | `kontak.wa_admin` hanya nomor seluler Indonesia | Disetujui untuk rilis 1 (sama dengan AT-02; wa.me & tombol WhatsApp di app mengandaikan nomor seluler). Bila nanti memakai WhatsApp Business nomor kantor, aturan dilonggarkan lewat perubahan validasi | Tidak |
| D-19 | `kontak.wa_admin` dikirim sebagai `app.support_whatsapp` di E10, bukan di `params` | Sesuai implementasi & contoh E10; `params` tidak memuat `kontak.*` | Tidak |
| D-20 | Label `KEDUANYA` | **"Keliling & Mangkal"** di semua tempat (portal, app, API `seller_type_label`); H08 & mockup disesuaikan kl-uiux-expert | Tidak |
| D-21 | `X-App-Version` tidak ada / rusak | 426 untuk semua endpoint kecuali E10 (§7.1) | Ya (catat di spec) |
| D-22 | Konflik `X-App-Id` vs body `app` vs scope token | Scope token menentukan (sesuai implementasi); detail §7.1 | Ya (catat di spec) |
| D-23 | E19 teks bebas & tingkat | E19 mencari **KELURAHAN + KECAMATAN** (spec 0.2.0 hanya KELURAHAN → diubah), `level` & `code` di respons, `limit` maks. 20; teks bebas pembeli hanya di HP (D-02) | **Ya** |
| D-24 | Tambahan kontrak di luar §7 | **Dikonfirmasi:** E19 `code` + `limit` maks 20; E06 `seller_id`, `registration_channel`, `timezone`, `timezone_label`; E16 filter `applies_to`; E09 `ETag` / 304; `retry_after` di ErrorResponse (untuk 429); E08 `consent` wajib bila `ktp_photo` dikirim ulang; E14 404 untuk notifikasi milik app lain; E13 tetap 20 per halaman. **Diubah:** E12 `DELETE /devices` + body → **`POST /api/v1/devices/remove`** | **Ya** (E12) |
| D-25 | Batas IP E02 | Batas publik umum 30/menit per IP (sesuai implementasi), dicatat di §5.4 | Tidak |
| D-26 | Batas E09/E10/E19 | Ketiganya memakai **batas jelajah tamu** (IP 60/menit + `X-Install-Id` 30/menit), bukan 30/menit per IP, karena E10 dipanggil setiap app dibuka dan banyak pengguna seluler berbagi satu IP operator (CGNAT). Nilai IP dapat dinaikkan lewat config bila 429 sering muncul di uji coba | Tidak (perilaku) |
| D-27 | Masa token: K-12 vs config | Config `TokenPolicy` (default 180 hari / perpanjang bila sisa < 30 hari) sesuai implementasi; nilai default = keputusan K-12, mengubahnya butuh keputusan pemilik | Tidak |
| D-28 | Bentuk `params` E10 (kunci bertitik → nama Dart jelek) | `params` = **map `string → nilai`** dengan kunci kode bertitik (`additionalProperties`, nilai number / string / object untuk DAY_TIME), **tanpa** properti per kunci di spec. `kakilima_core` menyediakan konstanta kode & pembaca bertipe (mis. `config.intParam(ParamCode.lokasiIntervalKirimDetik)`). Tidak ada objek bertipe tambahan agar satu sumber nilai saja; parameter baru tidak memerlukan perubahan spec | **Ya** |

**Ringkasan perubahan kontrak untuk kl-api (spec 0.2.0 → 0.3.0):** E12 path/method (D-24), E19 tingkat KECAMATAN + `level` (D-23), skema `params` E10 sebagai map (D-28), aturan header versi & app (D-21, D-22), teks contoh pesan OTP (D-15). Tambahan D-24 lain dikonfirmasi apa adanya.

**Keputusan pemilik (v1.5) — KP-1 DIPUTUSKAN 31 Des 2026 (KPT-120), ikut rekomendasi:**

| # | Pertanyaan | Rekomendasi analis |
|---|---|---|
| KP-1 | Rentang `po.batas_pesan_default` dan `po.pengingat_pembeli` di §6.5 tertulis terbalik (nilai awal berada di luar rentang). Setujui koreksi? | Batas pesan: H-1 23.30 (paling dekat hari H) s.d. H-3 06.00 (paling jauh); pengingat pembeli: H-1 23.00 s.d. H-3 06.00; nilai awal tetap H-1 20.00 dan H-1 17.00. Tidak memengaruhi PLAN-01 selain seed; wajib sebelum PLAN-05 |

### 12.1 Masih terbuka (v1.3)

| # | Pertanyaan | Asumsi sementara analis |
|---|---|---|
| T-01-a | **Selesai (v1.5, D-08):** dikunci = `migrations`, `job_batches`, `job_batch_jobs`; lainnya berprefiks lewat env. Pertanyaan asal: Nama tabel yang dikunci framework Laravel Rust 0.5.0 (token, antrian, migrasi, sesi) — bisa diberi prefiks atau tidak? | kl-db memeriksa dokumentasi resmi; bila terkunci, pakai nama bawaan dan dicatat di §5.0 |
| T-01-b | Reverb bisa di-self-host di server dev? (RK-17) | Belum dipakai di PLAN-01; diuji (U89) setelah deploy dibuka, sebelum PLAN-02 memakai fitur live; bila belum bisa diuji, PLAN-02 mulai dengan polling |
| T-01-c | Wilayah pilot (RM-4) | Default zona `Asia/Jakarta` tetap; tidak memengaruhi PLAN-01 |
| T-01-d | Port PostgreSQL server dev terbuka ke publik (S5) | **Selesai** — ditutup pemilik 21 Des 2026 |
| T-01-f | Server dev: bangun server bersih baru, rebuild server lama, atau dinyatakan bersih setelah pemeriksaan? | **Sebagian DIPUTUSKAN 2026-12-25:** server lama untuk uji coba internal saja; production menunggu server bersih (waktu rebuild masih terbuka) — lihat D00 |
| T-01-e | Nama scope token `pembeli` / `pedagang` dan nilai `app` `CUSTOMER` / `MERCHANT` | Interpretasi analis; boleh diganti kl-api asalkan dicatat di OpenAPI |
| T-01-g | *(v1.4)* Sumber data wilayah untuk H15/E19 (`tbm_areas`): data administratif resmi mana dan lisensinya? | **DIPUTUSKAN 2026-12-25:** pakai **kode wilayah resmi Kemendagri** (provinsi → kelurahan/desa; lisensi & sumber titik pusat dicek kl-db sebelum seed). **Bila daerah tidak ditemukan**, H15 menyediakan **isian teks bebas opsional** (nama daerah sendiri). Usulan pelaksanaan: teks bebas disimpan sebagai label (`custom_area_name`), titik peta diambil dari kecamatan/kota yang tetap dipilih dari daftar resmi — dirinci kl-system-analyst saat PLAN-03 |
| T-01-h | *(v1.4)* Tamu boleh melihat/menekan tombol telepon/WA pedagang tanpa login? | **DIPUTUSKAN 2026-12-25: Tidak.** Tombol tampil, ketuk → "Masuk dulu" — mengurangi pengumpulan nomor pedagang dan panggilan iseng; diterapkan kl-uiux-expert & PLAN-03 |
| T-01-i | *(v1.4)* Nama tampil app Pembeli | **DIPUTUSKAN** (keputusan stack 2026-12-25): app Pembeli `id.kakilima.customer` tampil **"KAKI LIMA"**; app Pedagang `id.kakilima.merchant` tampil "KAKI LIMA Pedagang" |

---

## 13. Checklist

### 13.1 Checklist uji (untuk kl-qa)

**Login & OTP (aplikasi)**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U01 | Minta OTP dengan `0812-3456-7890`, `+6281234567890`, `6281234567890` | Ketiganya dinormalisasi ke `+6281234567890`, kode terkirim |
| U02 | (–) Minta OTP dengan `021555123`, `+6591234567`, huruf, kosong | 422 `NOMOR_TIDAK_VALID` |
| U03 | (–) Minta OTP dua kali dalam < 60 detik | Kedua: 429 `OTP_TUNGGU` dengan `retry_after` |
| U04 | (–) Minta OTP ke-6 dalam 1 jam / ke-11 dalam 1 hari | 429 `OTP_BATAS_KIRIM` |
| U05 | (–) 21 permintaan dari satu IP ke nomor berbeda dalam 1 jam | 429 `TERLALU_BANYAK_PERMINTAAN` |
| U06 | Verifikasi kode benar untuk nomor baru | `is_new_user: true`, token terbit, layar isi nama |
| U07 | Verifikasi kode benar untuk pedagang jalur A (belum pernah login) | `is_new_user: false`, langsung beranda pedagang, `phone_verified_at` terisi |
| U08 | (–) Kode salah 1–4 kali | 422 `OTP_SALAH` dengan sisa percobaan berkurang |
| U09 | (–) Kode salah ke-5 lalu kode benar | Kode hangus: 410 `OTP_KEDALUWARSA` |
| U10 | (–) Kode benar setelah 5 menit | 410 `OTP_KEDALUWARSA` |
| U11 | (–) Memakai kode lama setelah minta kode baru | 410 / 422, kode lama tidak berlaku |
| U12 | (–) Memakai kode yang sudah dipakai | 410 `OTP_KEDALUWARSA` |
| U13 | (–) 10 kode salah dalam 1 jam pada nomor yang sama | 429 `OTP_TERKUNCI` 30 menit, termasuk untuk minta kode |
| U14 | (–) Login akun yang dinonaktifkan Admin | 403 `AKUN_DINONAKTIFKAN`, layar H12 |
| U15 | (–) Panggil E04 tanpa token / token dicabut | 401 `BELUM_MASUK` |
| U16 | Keluar (E03) di app Pedagang lalu panggil E04 dengan token lama | 401; token FCM app itu terhapus; token app Pembeli di HP yang sama **tetap** aktif |
| U17 | (–) `X-App-Version` di bawah `min_version` | 426 `PERLU_PEMBARUAN`, layar H13 |
| U18 | (Batas) Nama 1 karakter / 61 karakter / 2 / 60 karakter | 1 & 61 ditolak 422; 2 & 60 diterima |
| U19 | Satu nomor login di dua HP | Dua token aktif, dua token FCM terdaftar, push sampai ke keduanya |
| U20 | Kode OTP tidak muncul di log aplikasi / `tbh_message_logs` produksi | Tidak ada kode tersimpan dalam bentuk asli |
| U20a | *(v1.3)* Token login di DB | `tbs_personal_access_tokens` hanya berisi hash; token polos tidak ada di DB maupun log |

**Registrasi pedagang jalur A (portal)**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U21 | Admin mendaftarkan nomor baru dengan isian wajib saja | Akun + profil TERVERIFIKASI, riwayat V1 "oleh Admin", halaman sukses dengan tombol **Kirim lewat WhatsApp**; **tidak ada QR code**; tidak ada pesan yang terkirim otomatis (cek `message_logs` kosong untuk nomor itu) |
| U22 | Admin mendaftarkan nomor yang sudah akun pembeli | Profil ditautkan ke akun yang sama (AT-05), tidak ada akun ganda |
| U23 | (–) Admin mendaftarkan nomor yang sudah pedagang | Ditolak dengan status profil yang ada + tautan detail |
| U24 | (–) Tanpa foto lapak / foto > 5 MB / bukan gambar | Ditolak dengan pesan per isian |
| U25 | Melayani antar nyala tanpa isi ongkir & radius | Ongkir 0, radius null (pakai parameter) |
| U26 | Tombol "Kirim lewat WhatsApp" (W04 sukses & W05) | Membuka `wa.me/62…` ke nomor pedagang dengan teks §8.1: nama, nama usaha, tautan Play Store, nomor HP lokal, langkah masuk OTP, kontak Admin; huruf/baris baru ter-encode benar; klik tercatat di `audit_logs` |
| U27 | (–) Nama usaha berisi karakter khusus (`&`, `#`, emoji, tanda kutip) | URL wa.me tetap valid, teks tampil utuh di WhatsApp |

**Registrasi pedagang jalur B & verifikasi**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U28 | Pengguna login di app Pedagang tanpa profil → H08 lengkap, kirim | 201, MENUNGGU_VERIFIKASI, muncul di W06, badge bertambah |
| U29 | (–) Kirim tanpa foto KTP / tanpa persetujuan / kategori nonaktif | 422 dengan pesan per isian |
| U30 | (–) Kirim E07 kedua kali | 409 `SUDAH_TERDAFTAR_PEDAGANG` |
| U31 | (–) E07 sebelum nama diisi | 403 `NAMA_BELUM_DIISI` |
| U32 | Ubah data saat MENUNGGU_VERIFIKASI (E08) | Data berubah, status & urutan antrian tetap |
| U33 | Admin Setujui (V3) | TERVERIFIKASI, push `VERIFIKASI_DISETUJUI`, `can_start_selling: true` |
| U34 | Admin Tolak tanpa memilih alasan | Ditolak form, wajib alasan |
| U35 | Admin Tolak dengan alasan (V4) | DITOLAK, push berisi alasan, H09 menampilkan alasan & catatan |
| U36 | Pedagang memperbaiki & kirim ulang (V5) | MENUNGGU_VERIFIKASI, tanda "Pengajuan ulang" di W06, riwayat lengkap |
| U37 | Admin Nonaktifkan (V6) lalu Aktifkan (V7) | Status & push sesuai; `selling_status = OFFLINE`; pedagang NONAKTIF tetap bisa login & berbelanja di app Pembeli (AT-07) |
| U38 | (–) E08 saat TERVERIFIKASI / NONAKTIF | 409 `TRANSISI_TIDAK_SAH` |
| U39 | (–) Transisi tidak sah lewat portal (mis. setujui pedagang NONAKTIF dengan memanipulasi request) | Ditolak, status tidak berubah |
| U40 | (–) Pedagang A membuka foto KTP / data pendaftaran pedagang B | 403 / 404; E06 tidak pernah mengembalikan foto KTP |
| U41 | Admin melihat foto KTP | URL bertanda tangan kedaluwarsa ≤ 5 menit; tercatat `seller.ktp_view` |
| U42 | Dua Admin menyetujui/menolak pendaftar yang sama bersamaan | Hanya satu berhasil, yang lain mendapat pesan "status sudah berubah" |

**Kategori**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U43 | Tambah, ubah, urutkan kategori | Tercermin di E09 (setelah cache habis / ETag berubah) |
| U44 | (–) Nama kategori duplikat | Ditolak |
| U45 | (–) Hapus kategori yang dipakai lapak | Ditolak, ditawarkan Nonaktifkan |
| U46 | Nonaktifkan kategori | Tidak muncul di E09 & form; lapak lama tetap menampilkan kategorinya |

**Parameter sistem**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U47 | Seeder: 39 parameter (§6.5, termasuk `otp.*` & `kontak.wa_admin`) | Semua ada, nilai & satuan benar; `lokasi.mangkal_radius_m` = 150, `amn.tampil_penyelesaian_min_pesanan` = 10, `pesanan.tawaran_ambil_menit` = 15, `po.pengingat_pedagang` = 06:00 |
| U47a | (Batas) `lokasi.mangkal_radius_m` = 99 / 100 / 500 / 501 | 99 & 501 ditolak, 100 & 500 diterima |
| U48 | Ubah `pesanan.batas_respons_menit` 5 → 7 dengan alasan | Tersimpan, riwayat berisi lama/baru/admin/waktu/alasan |
| U49 | (Batas) Nilai = min dan = maks | Diterima |
| U50 | (–) Nilai min−1 / maks+1 / bukan angka / tanpa alasan | Ditolak dengan pesan berisi rentang diizinkan |
| U51 | (–) Melanggar aturan silang X1..X5 | Ditolak dengan pesan §6.6 |
| U52 | (–) ADMIN (bukan SUPER_ADMIN) mencoba mengubah | 403 / tombol tidak tampil (K-05) |
| U53 | Ubah parameter publik | E10 mengembalikan nilai baru dan `updated_at` baru |
| U54 | Seeder dijalankan ulang setelah Admin mengubah nilai | Nilai Admin tidak tertimpa |
| U55 | `amn.blokir_tidak_datang = 0` | Diterima (arti: blokir otomatis mati) |

**Portal Admin umum**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U56 | Login admin seed, wajib ganti sandi | Diarahkan ke ganti sandi sebelum halaman lain |
| U57 | (–) 6 kali sandi salah dalam 15 menit | Login dikunci sementara |
| U58 | (–) Akses `/admin/*` tanpa login / dengan admin nonaktif | Diarahkan ke login |
| U59 | (–) SUPER_ADMIN menonaktifkan dirinya / SUPER_ADMIN terakhir | Ditolak |
| U60 | Dashboard menampilkan angka TERVERIFIKASI / MENUNGGU / NONAKTIF / pembeli | Sesuai data |
| U61 | Setiap ubah data pedagang oleh Admin | Tercatat di `tbh_audit_logs` dan tampil di W05 "oleh Admin" |
| U61a | *(v1.3)* (–) Kirim form portal tanpa token CSRF / cookie sesi dari domain lain | Ditolak (419/403) |
| U62 | Nonaktifkan akun pengguna (AT-08) | Semua token dicabut, push berhenti, login ditolak |

**FCM & notifikasi**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U63 | Login → E11 | Token terdaftar dengan versi app |
| U64 | Token FCM yang sama dipakai akun lain (ganti akun di HP sama) | Token pindah ke akun baru; akun lama tidak menerima push di HP itu |
| U65 | (–) E11 dengan token kosong | 422 |
| U66 | Push V3/V4/V6/V7 | Sampai di HP (app tertutup & terbuka), tersimpan di E13, ketuk membuka layar tujuan |
| U67 | E14/E15 | `unread` berkurang; (–) tandai notifikasi milik orang lain → 404 |
| U68 | Kanal terdaftar di pengaturan Android | App Pedagang: `kl_pesanan_baru`, `kl_lokasi`, `kl_sesi`, `kl_umum`; app Pembeli: hanya `kl_umum`; nama Indonesia dan tingkat kepentingan sesuai §7.3 |
| U68a | Kirim pesan uji jenis **mendesak** (data-only) ke HP pedagang dengan layar terkunci / app tertutup, izin layar penuh diberikan | Layar penuh muncul, bunyi berulang sampai dibuka, getar |
| U68b | (–) Sama seperti U68a tetapi izin layar penuh ditolak (Android 14+) | Heads-up berbunyi berulang tetap muncul; Beranda pedagang menampilkan pengingat H14 |
| U68c | H14 di HP Xiaomi/Oppo kelas bawah | Panduan sesuai merek tampil; pesan mendesak tetap diterima setelah app di-swipe dari daftar terbaru |

**OTP lewat WhatsApp + cadangan SMS (K-01)**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U71a | Minta OTP untuk nomor yang punya WhatsApp | `channel: WHATSAPP`, kode diterima di WhatsApp |
| U71b | (–) Nomor tanpa WhatsApp / penyedia WA menolak | Otomatis lewat SMS, `channel: SMS`, kode terisi otomatis (SMS Retriever) |
| U71c | (–) WA dan SMS sama-sama gagal | 503 `OTP_GAGAL_KIRIM`, jeda kirim ulang tidak dihitung |
| U71d | Tombol "Kirim lewat SMS" | Kode dikirim lewat SMS walau nomor punya WhatsApp |

**Zona waktu lapak (K-11, lintas zona)**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U72 | Admin daftarkan pedagang dengan titik mangkal di Denpasar | `timezone = Asia/Makassar`, `timezone_source = OTOMATIS`, W05 menampilkan "WITA" |
| U73 | Titik mangkal di Jayapura / di Medan | `Asia/Jayapura` (WIT) / `Asia/Jakarta` (WIB) |
| U74 | (Batas) Titik dekat batas zona: Banyuwangi (WIB) vs Gilimanuk (WITA); Kalimantan Tengah (WIB) vs Kalimantan Selatan (WITA) | Zona sesuai provinsi titik |
| U75 | Admin mengoreksi zona WITA → WIB | `timezone_source = ADMIN`, tercatat audit; pengisian otomatis berikutnya (PLAN-02) tidak menimpa |
| U76 | Jalur B: daftar dari HP dengan `X-Timezone: Asia/Jayapura` | Lapak `Asia/Jayapura`; header tidak dikenal (mis. `Europe/London`) → `Asia/Jakarta` |
| U77 | E04 untuk pedagang WITA | Berisi `timezone: Asia/Makassar`, `timezone_label: WITA` |
| U78 | Timestamp di respons API | Selalu ISO 8601 dengan offset; objek lapak WITA memakai `+08:00`; objek pengguna memakai offset `X-Timezone` |
| U79 | Portal: Admin (zona WIB) membuka detail pedagang WIT | Semua waktu ditampilkan dalam WIT dengan label "WIT"; kartu angka "hari ini" di dashboard memakai WIB (zona Admin) |
| U80 | Database | Semua kolom waktu bertipe `timestamptz` dan berisi UTC (cek langsung di PostgreSQL dengan `SHOW TimeZone` = UTC pada koneksi aplikasi) |

**Dua app & token (v1.3, K-12, K-15, K-16)**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U84 | Login di app Pembeli lalu panggil E07 | 403 `TIDAK_DIIZINKAN` (scope `pembeli`) |
| U85 | Satu nomor login di app Pembeli **dan** app Pedagang di HP yang sama | Satu akun (`tbm_users` tidak ganda), dua token dengan scope berbeda, dua token FCM dengan `app` berbeda; push verifikasi hanya muncul di app Pedagang; E13 di tiap app hanya berisi notifikasinya |
| U86 | E11 dengan `app: CUSTOMER` memakai token scope `pedagang` | 422 |
| U86a | Token `expires_at` < 30 hari, app dibuka | E18 dipanggil, token baru +180 hari, token lama 401 |
| U86b | (Batas) Token kedaluwarsa (ubah `expires_at` di staging) | 401 `BELUM_MASUK`, app ke H02 tanpa crash |
| U86c | E17 dari app Pembeli | Semua token kedua app dicabut; app Pedagang di HP lain mendapat 401 pada permintaan berikutnya |
| U87 | Admin isi nomor baru (W07), pengguna login dengan nomor baru + OTP dalam 24 jam | Nomor akun berganti, riwayat & profil pedagang tetap, token lama dicabut, tercatat `tbh_audit_logs`; Admin tidak melihat kode |
| U88 | (–) Nomor baru sudah dipakai akun lain / login setelah 24 jam / Admin membatalkan | Ditolak saat diisi / `pending_phone` dibuang → login dengan nomor itu membuat akun baru seperti biasa (perilaku E02 normal) |
| U88a | Pengguna jalur A login pertama di app Pedagang | Langsung H07 (profil ada), H14 tampil sekali |
| U88b | Pengguna tanpa profil login di app Pedagang | Diarahkan ke H08; di app Pembeli tautan "Jualan di KAKI LIMA" membuka Play Store app Pedagang |

**Backend, kontrak API & infrastruktur (v1.3)**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U81 | `cargo build --release`, `cargo test`, `cargo clippy -- -D warnings` | Semua lulus tanpa peringatan; versi `laravel-rust` di `Cargo.lock` = 0.5.0 |
| U82 | Uji kontrak: setiap endpoint E01–E18 dipanggil dan respons divalidasi terhadap `openapi.yaml` (status, skema, kode error) | 0 perbedaan; endpoint yang tidak ada di spec = gagal |
| U83 | Klien Dart (`kakilima_core`) & TS di-generate ulang dari spec | Kompilasi lulus (`flutter analyze`, `npm run build`), tidak ada edit manual di kode hasil generate |
| U83a | `flutter test` & `flutter analyze` di tiga repo mobile | Lulus |
| U83b | Portal: `npm run build` lalu buka W01–W12 | Halaman Inertia/React tampil, navigasi tanpa muat ulang penuh, aset dari `public/` |
| U89 | *(persiapan PLAN-02)* Uji coba Reverb self-host di server dev: koneksi WebSocket lewat Nginx (TLS), 50 koneksi serentak | Tersambung & stabil, RAM tambahan tercatat; bila gagal → keputusan pakai polling (RK-17) |
| U90 | Job antrian (driver database): push FCM & kompres foto jalan lewat `kakilima-worker`; worker dimatikan lalu dinyalakan | Job tertunda dikerjakan setelah worker hidup; tidak ada job hilang |
| U90a | Scheduler: cron `schedule:run` tiap menit | Tugas bersih-bersih (`tbs_otp_codes` > 30 hari, token FCM basi, token kedaluwarsa, `pending_phone` lewat, retensi KTP K-08) berjalan sesuai jadwal |
| U90b | Cari koordinat (haversine + bounding box) pada 1.000 titik dummy | Hasil sama dengan perhitungan referensi (selisih < 1 m), memakai index `(lat, lng)` (`EXPLAIN`) |

**Keamanan dasar (v1.3, pasca-insiden server dev)** — dijalankan di laptop untuk butir aplikasi, dan di server setelah deploy dibuka (dengan izin pengguna, perintah baca saja)

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U91 | Atribut role DB aplikasi (`kakilima_app`) | Bukan superuser, tanpa CREATEDB/CREATEROLE, bukan anggota `pg_execute_server_program` / `pg_read_server_files` / `pg_write_server_files`; `CONNECT` ke `kakilima` dicabut dari PUBLIC; aplikasi tidak pernah tersambung dengan superuser |
| U92 | Port database dari internet (pindai port dari luar jaringan server) | Port 5432 tertutup; hanya 22, 80, 443, dan UDP VPN yang terbuka |
| U93 | Repo `kakilima` & tiga repo mobile | Tidak ada `.env` (selain `.env.example` tanpa nilai rahasia), `google-services.json`, keystore, atau file service account ter-commit; pemindaian rahasia (mis. pola kunci/password) di riwayat git bersih |
| U94 | Setiap endpoint "Login" di §7.2 dipanggil tanpa token / token salah / token kedaluwarsa; setiap halaman `/admin/*` tanpa sesi | 401 `BELUM_MASUK` / dialihkan ke login; tidak ada data bocor |
| U95 | Rate limit OTP aktif di lingkungan uji (ulang U03–U05, U13) & login portal (U57) | Semua batas bekerja; respons 429 sesuai §5.4 |
| U96 | Layanan `kakilima-web` / `kakilima-worker` di server | Berjalan sebagai user `kakilima` (bukan root, tanpa shell login); opsi hardening systemd aktif (`systemd-analyze security` skor wajar); `.env` mode 600 milik `kakilima`; tidak ada file `.env.bak*` berisi rahasia milik KAKI LIMA |
| U97 | Log aplikasi & Nginx | Tidak memuat token, password, kode OTP, atau isi `.env` |

**Keputusan mockup & tamu (v1.4)**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U98 | App Pedagang: tolak izin notifikasi di H05 | Masuk ke H07; pengingat tetap tampil; setelah izin dinyalakan di pengaturan HP, pengingat hilang saat app dibuka lagi |
| U99 | Pedagang jalur A login pertama; tutup kartu sambutan; login di HP lain | Kartu tampil sekali; tidak tampil lagi di HP lain (E20); pedagang jalur B tidak pernah melihatnya |
| U100 | H08 pilih foto dari galeri (JPG 4 MB dengan lokasi EXIF) / file 6 MB / file PDF | Diterima & EXIF dibuang / 413 / 422 |
| U101 | App Pembeli dibuka pertama kali tanpa login | Langsung H06·L lalu Beranda; tidak ada layar login; E09, E10, E19 berhasil tanpa token |
| U102 | Tamu mengetuk Notifikasi / Akun / (PLAN-03+) tombol pesan atau telepon | Lembar "Masuk dulu"; setelah login kembali ke aksi yang sama |
| U103 | (–) Tamu memanggil endpoint wajib token (E04, E11, E13) | 401 `BELUM_MASUK`; tidak ada data pribadi |
| U104 | (Batas) Tamu 61 permintaan E19 dalam 1 menit dari satu IP / 31 dari satu `X-Install-Id` | Permintaan ke-61 / ke-31 → 429 |
| U105 | Tolak izin lokasi → H15 ketik "suk" / "sukajadi" / "zzzz" / "su" | Daftar wilayah / hasil tepat / "Daerah tidak ditemukan" / 422 minimal 3 huruf; pilihan tersimpan setelah app ditutup |
| U106 | W06 Setujui lalu Batalkan dalam 5 detik / biarkan 5 detik / tutup tab di detik ke-2 | Tidak berubah & tanpa push / V3 + push / V3 terkirim (tidak hilang) |
| U107 | Admin login di 2 browser, ganti sandi di browser A; SUPER_ADMIN reset sandi Admin B | Browser lain dikeluarkan pada permintaan berikutnya; semua sesi Admin B dikeluarkan; tercatat audit |
| U108 | Build `dev` & `prod` kedua app (Flutter 3.50.4, compileSdk 36) dipasang di satu HP | Empat app terpasang berdampingan, nama "… Dev" pada flavor dev, flavor dev menunjuk API uji; font tampil benar tanpa internet; klien `dart-dio` hasil generate lulus `flutter analyze` |
| U109 | W04: isi nomor lalu simpan | Ringkasan menampilkan nomor besar `0812-3456-7890` sebelum konfirmasi; tidak ada isian nomor kedua |
| U110 | W05 pedagang jalur A tanpa KTP; Admin unggah KTP | "Tidak ada foto KTP" → foto tersimpan privat, tercatat audit; pedagang tidak bisa melihatnya lewat E06 |
| U111 | Menu & tab | App Pedagang: Beranda, Notifikasi, Akun saja; app Pembeli: Beranda, Notifikasi, Akun; portal tanpa menu plan berikutnya; badge Verifikasi = jumlah MENUNGGU_VERIFIKASI |

**Kegunaan (NFR-11, awal)**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U69 | Pedagang jalur A (orang awam) login pertama tanpa bantuan | Selesai ≤ 2 menit, tanpa mengetik selain nomor HP (kode terisi otomatis) |
| U70 | Pedagang jalur B menyelesaikan H08 | Selesai ≤ 5 menit, tanpa pertanyaan istilah teknis |
| U71 | Aplikasi di HP Android 8, RAM 2 GB | Layar PLAN-01 lancar, foto dikompres sebelum upload |

### 13.2 Checklist deploy (untuk kl-devops)

> **Prasyarat D00 — DIPUTUSKAN 2026-12-25 (pemilik):** server lama **boleh untuk uji coba internal** (data dummy, rahasia khusus uji yang dibuang/diganti saat pindah), **tidak untuk production/pilot**. Production/pilot hanya di server bersih (baru atau dibangun ulang). Pemeriksaan baca-saja 2026-12-25 tidak menemukan tanda backdoor aktif; sebelum deploy uji coba wajib (dengan izin pemilik): pasang update keamanan + reboot, nyalakan lagi update otomatis, pasang fail2ban, batasi `listen_addresses` PostgreSQL ke localhost + VPN. Pengembangan harian tetap di laptop (PostgreSQL 16 di Docker Desktop, bind `127.0.0.1`).

*(v1.3)* Server dev: Ubuntu 22.04, Nginx, PostgreSQL 16, dipakai bersama **3 aplikasi lain** (PHP 8.2) dengan RAM bebas ± 870 MB. **Tanpa Docker** di server (Docker Desktop hanya untuk dev lokal). **Setiap langkah yang mengubah server meminta konfirmasi pemilik dulu** dan tidak boleh mengganggu aplikasi lain (konfigurasi Nginx terpisah per site, tidak me-restart layanan bersama tanpa izin). Tidak ada kredensial di dokumen ini; semua nilai rahasia hanya di `.env` server / secret CI.

| # | Item |
|---|---|
| D01 | Migration Laravel Rust (perintah migrate CLI `laravel`, cek `laravel --version` = "Laravel CLI"): `tbm_users`, `tbm_admins`, `tbs_otp_codes`, `tbs_personal_access_tokens`, `tbm_categories`, `tbm_seller_profiles`, `tbm_seller_spots`, `tbh_seller_verification_histories`, `tbm_reason_options`, `tbs_settings`, `tbh_setting_histories`, `tbs_device_tokens`, `tbr_notifications`, `tbh_message_logs`, `tbh_audit_logs` + tabel framework (sesi, antrian, migrasi; prefiks bila bisa, §5.0) |
| D02 | Seeder produksi (idempoten): kategori, alasan, 39 parameter, admin awal. **Data uji hanya dev/staging** |
| D03 | *(v1.5, D-08, D-27, D-05)* Variabel yang **wajib ikut ke `.env` server**: nama tabel framework (sesi, cache, cache lock, jobs, failed jobs → `tbs_*`; nama variabel persis mengikuti `.env.example` yang dibuat kl-db), kebijakan token (masa berlaku default 180 hari, ambang perpanjang 30 hari — mengubahnya = keputusan pemilik, K-12), `maks_salah_per_jam` OTP (default 10). Selain itu: `.env` / `.env.example` (contoh **tanpa nilai rahasia**): `APP_ENV`, `APP_KEY`, `APP_URL`, `APP_TIMEZONE=UTC`, DSN PostgreSQL (host lokal, port, database `kakilima`, user `kakilima_app`, sandi — **hanya di `.env` server**; di laptop menunjuk ke container Docker lokal), `APP_DEFAULT_SELLER_TIMEZONE=Asia/Jakarta`, data batas zona/provinsi (K-11), masa token 180 hari (K-12), `OTP_DRIVER` (`log`/`whatsapp`/`sms`), kredensial penyedia OTP & SMS (`OTP_WA_*`, `OTP_SMS_*`), `OTP_TEST_NUMBERS` (kosong di produksi), `FCM_PROJECT_ID` + path file service account (di luar repo), `APP_PLAY_STORE_URL_CUSTOMER`, `APP_PLAY_STORE_URL_MERCHANT`, `APP_MIN_VERSION_CUSTOMER/MERCHANT`, `SMS_APP_HASH_CUSTOMER/MERCHANT`, `ADMIN_SEED_NAME/EMAIL/PASSWORD`, `KONTAK_WA_ADMIN` (nilai awal seed), `QUEUE_CONNECTION=database`, konfigurasi Reverb (app id/key/secret), disk file publik & privat, `RATE_LIMIT_*` |
| D04 | Database (S3, diperbarui pasca-insiden): database `kakilima` + role **`kakilima_app`** (konvensi `<app>_app`; **bukan** `kakilima`): `NOSUPERUSER NOCREATEDB NOCREATEROLE`, bukan anggota `pg_execute_server_program` / `pg_read_server_files` / `pg_write_server_files`; hanya pemilik schema aplikasinya; `REVOKE CONNECT ON DATABASE kakilima FROM PUBLIC`, lalu `GRANT CONNECT` hanya ke `kakilima_app`. Password acak ≥ 24 karakter dibuat saat deploy, disimpan **hanya** di `.env` server & catatan pribadi pemilik. `pg_hba`: `kakilima_app` → database `kakilima` hanya dari koneksi lokal dan jaringan VPN, metode `scram-sha-256`. Aplikasi tidak pernah memakai superuser. **Tanpa PostGIS** (S2). Dijalankan sekali pada deploy pertama oleh pemilik / dengan konfirmasi |
| D05 | Struktur `/var/www/kakilima/`: biner hasil build, `public/` (aset Vite portal + file publik), `resources/views/` (kerangka HTML Inertia), `storage/` (privat KTP terpisah dari publik, tidak bisa diakses lewat URL langsung), `.env` (izin baca hanya user layanan) |
| D06 | systemd: `kakilima-web.service` (HTTP + API + WebSocket, dengarkan `127.0.0.1:8000`) dan `kakilima-worker.service` (antrian database: OTP, push FCM, kompres foto), `Restart=on-failure`, batas memori; cron tiap menit `schedule:run` (bersih-bersih `tbs_otp_codes` > 30 hari, token FCM basi > 60 hari, token kedaluwarsa, `pending_phone` lewat, retensi KTP K-08) |
| D07 | Nginx: server block baru `kakilima.<ip>.sslip.io` (S4) → proxy ke `127.0.0.1:8000`, header `Upgrade`/`Connection` untuk WebSocket, `client_max_body_size 6m`; sertifikat Certbot untuk domain itu saja; uji `nginx -t` sebelum reload agar 3 site lain tidak terganggu |
| D08 | Template WhatsApp **autentikasi (OTP)** diajukan & disetujui di penyedia WhatsApp resmi; penyedia SMS cadangan aktif dengan sender ID terdaftar (K-01). Tidak perlu template tautan aplikasi (K-02: wa.me manual) |
| D09 | Firebase: aplikasi Android untuk **empat** package — `id.kakilima.customer`, `id.kakilima.merchant` (prod) dan `…customer.dev`, `…merchant.dev` (dev; disarankan project Firebase terpisah untuk dev). `google-services.json` per flavor di luar repo / secret CI; hash SMS Retriever per package & keystore (`SMS_APP_HASH_*` per flavor) |
| D10 | HTTPS wajib untuk API, portal, dan WebSocket (`wss`); cookie sesi admin `Secure`, `HttpOnly`, `SameSite=Lax` |
| D11 | Admin awal login & mengganti sandi; periksa `kontak.wa_admin` |
| D12 | Pemantauan: alarm jumlah OTP per jam & biaya penyedia (RK-1), log error 5xx (journald), pemakaian RAM setelah deploy (RK-20) |
| D13 | Rollback: simpan biner rilis sebelumnya di `/var/www/kakilima/releases/` dan ganti symlink + restart layanan; migration PLAN-01 dapat di-rollback di staging; di produksi rollback data = restore backup `pg_dump` |
| D14 | Play Console: **dua** listing app (hanya flavor `prod`; flavor `dev` dibagikan sebagai APK internal / internal testing); deklarasi `USE_FULL_SCREEN_INTENT` & (PLAN-02) lokasi latar hanya untuk app Pedagang (RK-10, RK-12) |
| D15 | Build: `cargo build --release` (target Linux x86_64) dan `npm run build` di laptop / CI; server **hanya menerima hasil build** (biner + `public/` + `resources/views/`), tidak memasang toolchain Rust/Node |
| D16 | Repo & git (branch `main`): repo `kakilima` (root proyek, backend di `web/kakilima/`); `mobile/kakilima-mob-cust/`, `mobile/kakilima-mob-merchan/`, `mobile/kakilima-mob-core/` repo terpisah dan masuk `.gitignore` repo `kakilima`; `doc/file-requirement/` dan semua `.env*` (kecuali `.env.example`) **tidak** di-commit; `Cargo.lock` di-commit (kunci 0.5.0) |
| D17 | Uji pasca-deploy: `/api/v1/app-config` 200 lewat HTTPS, login portal, satu job antrian selesai, cron tercatat jalan, 3 aplikasi lain tetap normal, uji keamanan U91–U97 lulus |
| D18 | S5 **selesai** (pemilik, 21 Des 2026): port database tertutup dari internet. Aturan tetap: port database **tidak pernah** dibuka ke internet; akses administrasi DB hanya lewat VPN WireGuard atau SSH tunnel |
| D19 | User sistem khusus `kakilima` (bukan root, shell `nologin`, tanpa sudo); biner & file milik root, hanya `storage/` dapat ditulis `kakilima` |
| D20 | Hardening systemd kedua layanan: `User=kakilima`, `NoNewPrivileges=yes`, `ProtectSystem=strict`, `ProtectHome=yes`, `PrivateTmp=yes`, `ReadWritePaths=` hanya `storage/`, (disarankan) `CapabilityBoundingSet=` kosong, `RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX` |
| D21 | `.env` mode `600` milik `kakilima`; **tidak ada** salinan `.env.bak*` berisi password di server; file `.env.bak-*` milik aplikasi lain tidak dibaca |
| D22 | Firewall (UFW/nftables) hanya 22/tcp, 80/tcp, 443/tcp, 51820/udp (VPN) — **diperiksa bersama pemilik**, karena berlaku juga untuk 3 aplikasi lain |
| D23 | SSH key-only (`PasswordAuthentication no`, `PermitRootLogin no`) dan fail2ban aktif — tingkat server, koordinasi pemilik |
| D24 | Update keamanan otomatis (`unattended-upgrades`); PostgreSQL 16 di-patch ke versi minor terbaru |
| D25 | Backup `pg_dump` database `kakilima` **terenkripsi** (mis. age/gpg), kunci tidak disimpan di server yang sama, uji restore |
| D26 | Log (journald, Nginx) hanya dapat dibaca root/adm; aplikasi tidak menulis token, password, kode OTP, atau isi `.env` ke log (U97) |
| D27 | Aturan akses agent & manusia: setiap akses server dengan izin pengguna; perintah baca saja kecuali disetujui; kredensial tidak disalin/ditampilkan/disimpan ke repo, dokumen, atau log |
| D29 | *(v1.4)* Toolchain mobile di laptop/CI: Flutter 3.50.4 / Dart 3.14.4, Android SDK platform 36 + build-tools terkait, JDK sesuai syarat Android Gradle Plugin; openapi-generator (generator `dart-dio`) dengan versi dikunci; keystore rilis & `key.properties` di luar repo |
| D30 | *(v1.4)* Data wilayah `tbm_areas` (T-01-g) di-seed sebagai seeder terpisah (besar), idempoten berdasar `code`; ekstensi `pg_trgm` hanya bila disetujui pemilik server |
| D28 | Saat deploy pertama ke server bersih: buat **semua rahasia KAKI LIMA baru** (`APP_KEY`, password DB, kunci Reverb, sandi admin seed); jangan memakai ulang nilai dari laptop atau server lama |

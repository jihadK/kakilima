# KAKI LIMA — Peta Rilis (Roadmap)

| | |
|---|---|
| Versi | 1.6 (**v1.6 (2027-01-02): PLAN-04 dipecah 04a/04b (KPT-174), PLAN-04/07 Disetujui (KPT-174..206), M3 = MVP versi 1 (KPT-173), token lewat Laravel Rust 0.7.0 (KPT-172), urutan kerja menuju M3 — §1, §1.1, §1.2, §2.2** · v1.5: PLAN-02 dipecah 02a/02b (KPT-135), status PLAN-02a/02b/03 — §1, §1.1 · v1.4: mode tamu pembeli, keputusan mockup PLAN-01, versi mobile — §1.5 · v1.1: urutan RM-1 disetujui, dampak review mockup · v1.2: dampak K-01, K-02, K-11 zona waktu, T1–T10, tawaran ambil sendiri — §1.4 · **v1.3: stack teknis baru + dua app, RM-2/RM-3 diputuskan, T12/T13 disetujui — §1.5**) |
| Tanggal | 2027-01-02 (v1.5: 2027-01-01, v1.4: 2026-12-25) |
| Acuan | [Arsitektur](../arsitektur/arsitektur-kakilima.html) (disetujui 2026-12-25) · [USER_REQUIREMENTS.md](USER_REQUIREMENTS.md) v1.4 · [DESIGN_SYSTEM.md](../uiux/DESIGN_SYSTEM.md) v2.2 · [STATUS_FLOW.md](../bpmn/STATUS_FLOW.md) · [doc/bpmn/](../bpmn/README.md) |
| Pemilik | kl-system-analyst (isi), kl-tech-writer (pembaruan status) |

Rilis 1 = **dua aplikasi Android** (app Pembeli `id.kakilima.customer` dan app Pedagang `id.kakilima.merchant`, satu akun bisa dipakai di keduanya) dan portal web Admin, pembayaran COD tanpa DP, tanpa komisi, tanpa chat (telepon/WhatsApp). Stack: backend Laravel Rust (naik dari 0.5.0 ke **0.7.0** untuk Personal Access Token resmi, KPT-172; API + portal Inertia/React + WebSocket + worker dalam satu program), PostgreSQL 16 dengan prefiks tabel, OpenAPI spec-first, Flutter + paket bersama `kakilima_core` (lihat PLAN-01 §0). Semua angka batas memakai parameter sistem (tabel 5.1) yang dapat diubah Admin. Setiap plan wajib mengikuti prinsip kesederhanaan pedagang PR-01..05.

**Ukuran:** S = ≤ 1 minggu · M = 1–2 minggu · L = 2–4 minggu (perkiraan kasar untuk tim kecil: 1 backend, 1 mobile, 1 web; sudah termasuk uji).

---

## 1. Daftar plan rilis 1

| Plan | Judul | Tujuan | Proses | Ketergantungan | Ukuran | Status |
|---|---|---|---|---|---|---|
| [PLAN-01](PLAN-01-fondasi.md) | Fondasi | Kerangka backend Laravel Rust + PostgreSQL + OpenAPI, kerangka dua app + `kakilima_core`, akun & login nomor HP + OTP (token per app), peran pembeli/pedagang/admin, registrasi pedagang dua jalur + verifikasi, ganti nomor lewat Admin, kategori, parameter sistem + riwayat, login & kerangka portal admin (Inertia/React), token FCM & kotak notifikasi, deploy dev pertama | BP-01, sebagian BP-09 | — | L (risiko naik: framework 0.x) | Sebagian besar selesai: backend, portal Admin, endpoint publik, layar tamu; menunggu token login (E02/E03/E17/E18) **lewat upgrade Laravel Rust 0.7.0** (KPT-172, menggantikan batas tunggu KPT-119), OTP WhatsApp/SMS, FCM, deploy uji coba |
| [PLAN-02a](PLAN-02-lapak.md) | Katalog, tempat & menu Dagangan | Pedagang (atau Admin atas namanya) mengelola katalog + Tersedia/Habis + foto (foto boleh menyusul, KPT-136), hitung stok (pengaturan), tempat mangkal + jadwal (maks. 10 tempat aktif, jadwal boleh lewat tengah malam), Pengaturan Lapak (antar, ongkir, radius, tombol telepon/WA, ganti foto lapak + salinan foto publik KPT-158), menu Dagangan & baris ringkas Beranda, portal Admin W13–W15, sembunyikan produk | BP-02, sebagian BP-09 (pendampingan) | PLAN-01 | M | **Disetujui — implementasi dimulai (pra-token)** (KPT-135..150, 2027-01-01) |
| [PLAN-02b](PLAN-02-lapak.md) | Sesi & lokasi | Mulai Jualan / Istirahat–Lanjut / Berhenti Jualan, **mode Keliling \| Mangkal selama sesi**, "Jualan di sini?" / "Mangkal di sini?", kirim lokasi keliling, geofence + "Anda pindah tempat?", sembunyikan lokasi usang, auto selesai sesi + pengingat, zona dari posisi pertama, "Bisa antar sekarang", kartu sesi Beranda, notifikasi `kl_lokasi`/`kl_sesi`, Admin hentikan sesi | BP-03, sebagian BP-09 | PLAN-01; endpoint `/seller/*` aktif setelah token login (Laravel Rust 0.7.0, KPT-172) | L | **Disetujui — implementasi dimulai (pra-token)** (KPT-135..150, 2027-01-01) |
| [PLAN-03](PLAN-03-cari.md) | Cari | Pembeli melihat peta & daftar pedagang di sekitar (hanya lokasi terkini), cari kata kunci + filter, lihat profil, katalog, titik mangkal & jadwal, navigasi | BP-04 | Tahap A: PLAN-01 · Tahap B: PLAN-02a + PLAN-02b · Tahap C: **token via Laravel Rust 0.7.0** (KPT-172) | M | **Tahap A selesai** (commit 1e64e9b, spec 0.4.0 E30/E31); **Tahap B menunggu data PLAN-02**; **Tahap C menunggu token via Laravel Rust 0.7.0** (KPT-172) |
| [PLAN-04a](PLAN-04-pesanan.md) | Inti pesanan | Keranjang, checkout ambil/antar (alamat + patokan disalin ke pesanan; *Diantar* hanya bila "Bisa antar sekarang" & dalam radius), **layar penuh pesanan baru** + bunyi & getar + rekam jejak pembeli, satu antrian pesanan di Beranda, Lihat Rute, status pengerjaan ketukan minimal, serah terima, batal (pedagang juga dari Siap Diambil / Sedang Diantar, KPT-178), kedaluwarsa, telepon/WA, tingkat penyelesaian, pengirim FCM + mode polling uji lokal, portal **W16/W17 lihat pesanan** (ditarik dari PLAN-08, KPT-184) | BP-05, SP-01 | PLAN-02a, PLAN-02b, PLAN-03; token (KPT-172) | L | **Disetujui** (KPT-174..190, 2027-01-02) — belum mulai implementasi |
| [PLAN-04b](PLAN-04-pesanan.md) | Pelengkap pesanan | Tawaran "Tidak bisa antar, bisa diambil" → pesanan pengganti satu ketukan, potong/kembalikan stok (dipotong pertama bila terlambat), posisi pedagang saat Sedang Diantar + jeda geofence (dipotong kedua), pengingat "Pesanan ini sudah selesai?", tolak "Barangnya habis" + tandai Habis, alamat terakhir di HP | BP-05, SP-01 | PLAN-04a; dikerjakan setelah PLAN-07 (§1.1) | M | **Disetujui** (KPT-174..190, 2027-01-02) — belum mulai implementasi |
| PLAN-05 | Open PO | Pengaturan Terima Open PO, buat Open PO untuk tanggal lain, terima/tolak, daftar per tanggal, pengingat, rekap belanja (offline + bagikan WA), tanya selesai, batas pembeli baru | BP-06 | PLAN-04a + 04b, PLAN-07 | L | Belum mulai |
| PLAN-06 | Request barang | Ajukan request, Sanggup/Tolak dengan harga, Setuju/Tidak Jadi, kedaluwarsa, menjadi pesanan REQUEST, tambah ke katalog | BP-07 | PLAN-04, PLAN-05 (jalur TERJADWAL & rekap) | M | Belum mulai |
| [PLAN-07](PLAN-07-anti-fiktif.md) | Anti pesanan fiktif & laporan masalah | Blokir otomatis pembeli (amn.*), blokir oleh pedagang, sanggah Tidak Datang, Laporkan Masalah, laporan pembeli oleh pedagang, penanganan laporan & buka blokir di portal, tinjauan pedagang dengan penyelesaian rendah | BP-10 | PLAN-04a; token (KPT-172) | M | **Disetujui** (KPT-191..206, 2027-01-02) — belum mulai implementasi |
| PLAN-08 | Laporan & dashboard Admin | Laporan pedagang (barang terlaris, Tersedia/Habis, ringkasan omzet), dashboard Admin lengkap, cari pesanan/Open PO/request lintas jenis (daftar & detail pesanan dasar W16/W17 sudah di PLAN-04a, KPT-184), peta sebaran, laporan & export Excel | BP-08, BP-09 | PLAN-04..07 | M | Belum mulai |

### 1.1 Urutan pengerjaan (disetujui pemilik produk, RM-1)

Nomor plan **tidak berubah**; urutan pengerjaan yang berlaku:

```
PLAN-01 → PLAN-02 (02a ∥ 02b) → PLAN-03 → PLAN-04a → PLAN-07 → PLAN-04b → PLAN-05 → PLAN-06 → PLAN-08
```

**Urutan kerja menuju M3 = MVP versi 1 (2027-01-02, KPT-172/173/174):**

```
token (upgrade Laravel Rust 0.5.0 → 0.7.0, KPT-172)
  → endpoint pedagang PLAN-02a/02b aktif + PLAN-03 Tahap B
  → PLAN-04a Inti pesanan
  → PLAN-07 Anti pesanan fiktif
  → PLAN-04b Pelengkap pesanan
  → M3 (MVP versi 1)
```

| Langkah | Isi | Catatan |
|---|---|---|
| 1. Token | Upgrade 0.5.0 → 0.7.0 lewat panduan resmi `docs/upgrade.md` (0.6.0 & 0.7.0) + uji regresi penuh; aktifkan E02/E03/E17/E18 dengan Personal Access Token resmi | Batas tunggu 11 Jan 2027 & token buatan sendiri (KPT-119) tidak berlaku lagi. PLAN-03 Tahap C ikut terbuka |
| 2. Endpoint pedagang + Tahap B | Endpoint `/seller/*` PLAN-02a/02b aktif di app Pedagang; PLAN-03 Tahap B memakai data katalog, jadwal, dan sesi live | Tonggak M2 |
| 3. PLAN-04a | Pesanan inti ujung-ke-ujung, uji lokal PLAN-04 §11 (polling, OTP log, `adb reverse`) | — |
| 4. PLAN-07 | Sanggah, blokir, laporan, portal W20–W23 | Portal & domain boleh dikerjakan lebih awal (pra-token) |
| 5. PLAN-04b | Tawaran ambil sendiri, stok, posisi saat diantar, pengingat selesai, tandai Habis, alamat terakhir | Bila terlambat, potong berurutan: hitung stok → posisi saat diantar → alamat terakhir (KPT-190, KPT-181) |

Pekerjaan pra-token (mockup, spec, migration, domain, job, portal Admin, UI data palsu, purwarupa layar penuh di HP) boleh berjalan paralel dengan langkah 1 (pola KPT-150).

*(2027-01-01, KPT-135)* PLAN-02 dipecah menjadi **PLAN-02a** Katalog, tempat & menu Dagangan (M) dan **PLAN-02b** Sesi & lokasi (L) dalam satu dokumen [PLAN-02-lapak.md](PLAN-02-lapak.md) (bagian bertanda [02a] / [02b], §0.3), dengan status terpisah di tabel §1. Keduanya boleh berjalan paralel; **02b tidak menunggu 02a selesai** karena jalur kritis M2 ada di 02b. Sebelum token login, pekerjaan dibatasi pada migration, domain, job, portal Admin, UI app dengan data palsu, dan purwarupa lokasi di HP, tanpa jalan pintas login di server (KPT-150). PLAN-03 Tahap A sudah berjalan paralel (KPT-133); Tahap B memakai data 02a (katalog, jadwal) dan 02b (sesi live).

| Usulan | Alasan |
|---|---|
| PLAN-07 dikerjakan **sebelum** PLAN-05 | (1) Transisi O16 (GAGAL) di PLAN-04 sudah menjanjikan tombol sanggah dan hitungan *tidak datang*; tanpa PLAN-07 efek ini setengah jadi. (2) Pemeriksaan blokir (global & oleh pedagang) adalah syarat O1, O2, dan R1 — bila sudah ada, PLAN-05 dan PLAN-06 cukup memanggilnya, bukan menambal belakangan. (3) Open PO lebih rawan pesanan fiktif (pedagang belanja bahan di muka), sehingga perlindungan sebaiknya sudah aktif saat Open PO dirilis ke pilot |
| Pilot lapangan setelah PLAN-04 + PLAN-07 | NFR-11 mewajibkan uji dengan ≥ 5 pedagang sungguhan. Pesanan langsung adalah alur harian paling sering; masukan pilot dapat memperbaiki desain sebelum Open PO & request dibangun |
| PLAN-02 dan PLAN-03 boleh paralel sebagian | API publik pencarian (PLAN-03) bergantung pada tabel lapak/lokasi PLAN-02, tetapi layar pembeli dan mockup dapat dikerjakan bersamaan setelah kontrak API PLAN-02 selesai |
| Bagian laporan pedagang (UR-LAP-01/02) di PLAN-08 boleh ditarik lebih awal | Hanya butuh pesanan SELESAI dari PLAN-04; bisa dikerjakan tim mobile saat backend mengerjakan PLAN-05 |

Catatan: PLAN-04 tetap mencatat tanda *Tidak Datang* (O16); tombol sanggah dan hitungan blokir aktif saat PLAN-07 selesai, sebelum PLAN-05 dimulai.

### 1.2 Tonggak (milestone)

| Tonggak | Isi | Kriteria |
|---|---|---|
| M1 Fondasi siap | PLAN-01 | Admin bisa mendaftarkan pedagang & memverifikasi pendaftar mandiri; pengguna bisa login OTP di APK debug **kedua app**; uji kontrak API terhadap OpenAPI lulus; uji keamanan dasar lulus. **Deploy ke server dev (`kakilima.<ip>.sslip.io`) dan uji Reverb self-host memakai server lama untuk uji coba internal** (RM-8: data dummy, rahasia uji); production menunggu server bersih |
| M2 Pedagang bisa jualan | PLAN-02a + PLAN-02b + PLAN-03 | Pedagang tampil di peta pembeli saat Mulai Jualan, hilang saat lokasi usang |
| M3 Pilot internal — **MVP versi 1** (KPT-173) | PLAN-01, PLAN-02a/02b, PLAN-03, **PLAN-04a + PLAN-07 + PLAN-04b** | **MVP versi 1:** alur cari → pesan → terima → selesai, sanggah & blokir, bisa dicoba lengkap di laptop (server lokal + dua APK, PLAN-04 §11). Setelah itu uji NFR-11 dengan ≥ 5 pedagang sungguhan (hanya di server bersih, RM-8); catat bug & masukan. Open PO (PLAN-05), Request (PLAN-06), Laporan (PLAN-08) setelah M3 |
| M4 Fitur lengkap | PLAN-05 + PLAN-06 | Semua UR prioritas M tercakup |
| M5 Rilis 1 (Play Store) | PLAN-08 + regresi + panduan pengguna | Checklist uji semua plan lulus; tidak ada bug kritis terbuka |

### 1.3 Dampak keputusan review mockup (USER_REQUIREMENTS v1.2, R6–R18) ke plan

Usulan untuk diperinci di plan masing-masing; nama endpoint/kolom bersifat sementara.

| Plan | Dampak | Rincian usulan |
|---|---|---|
| PLAN-01 | **Sudah diperbarui** (v1.1) | Seed 3 parameter baru + rentang; kolom `seller_spots` `address`, `landmark`, `photo_path`, `source`, `last_used_at`; pesan FCM **mendesak** (data-only, prioritas tinggi) + kanal `kl_pesanan_baru` (full-screen intent, bunyi berulang), `kl_lokasi`, `kl_sesi`; layar H14 izin layar penuh & baterai; tampilan portal mengikuti DESIGN_SYSTEM §12 |
| PLAN-02 | **Besar** — ukuran tetap L tetapi berisiko melebihi; bila perlu dipecah PLAN-02a Katalog & menu Dagangan / PLAN-02b Sesi & lokasi — **sudah dipecah 2027-01-01 (KPT-135)** | **Data:** `seller_profiles.selling_mode` (`KELILING`/`MANGKAL`/null), `current_spot_id`, `last_lat`, `last_lng`, `last_location_at`, `left_spot_at` (waktu keluar radius, null bila sudah dijawab), `last_selling_mode`; tabel `selling_sessions` (mulai, berakhir, alasan berakhir) dan `selling_session_events` (ganti mode, keluar radius, jawaban, posisi — bukti BR-AMN-09); `seller_spot_schedules`. **API:** `POST /api/v1/seller/session/start` (kirim posisi; balikan tempat terpilih atau `needs_confirmation: JUALAN_DI_SINI` + alamat terdeteksi), `POST /seller/session/mode` (`{mode, spot_id?, new_spot?}`), `POST /seller/session/left-spot` (geofence keluar), `POST /seller/session/move-answer` (`MANGKAL_DI_SINI`/`KELILING`/`BERHENTI`), `POST /seller/session/location`, `POST /seller/session/break`, `/resume`, `/stop`, `POST /seller/spots` (multipart: nama, patokan, foto opsional), reverse geocode untuk nama tempat otomatis. **Sistem:** job penyembunyian `lokasi.pindah_sembunyi_menit`, auto selesai `sesi.mangkal_maks_jam`. **App:** kontrol segmen, kartu sesi + versi ringkas saat digulir, lembar "Mangkal di sini?" / "Jualan di sini?", geofence Android, izin lokasi latar + penjelasan, notifikasi `kl_lokasi` dengan 3 aksi, menu bawah **Dagangan** + baris ringkas di Beranda. **Admin:** form tempat mangkal (nama, alamat, patokan, foto, jadwal). **Devops:** deklarasi lokasi latar Play Console |
| PLAN-03 | Sedang | Pin mengikuti `selling_mode` saat ini (bentuk pin DESIGN_SYSTEM §12.4); aturan tersembunyi BR-LOK-08 (`left_spot_at` + parameter) selain BR-LOK-02; "Biasanya di sini" (nama tempat, patokan, foto, jadwal) di Detail Lapak; filter keliling/mangkal: mode saat ini bila berjualan, tipe lapak bila tidak (tafsiran, konfirmasi di PLAN-03 — **dikonfirmasi KPT-123**); T5–T7 (penyelesaian ≥ 10 pesanan, tombol telepon di Detail Lapak, ilustrasi kategori) harus dijawab sebelum PLAN-03 — **T5–T7 sudah diputuskan 2026-11-20 (R22)** |
| PLAN-04 | Sedang–besar | **Data:** `orders.delivery_address`, `delivery_landmark`, `delivery_note`, `delivery_lat`, `delivery_lng`, `delivery_distance_m` (salinan saat dibuat, BR-PSN-09). **API:** `GET /api/v1/seller/orders/queue` (satu antrian: MENUNGGU_KONFIRMASI urut `response_deadline_at`, lalu DIPROSES urut terlama; tiap item membawa `next_actions`), payload pesanan baru berisi rekam jejak, isi, total, metode, alamat + patokan, `deadline_at`. **Push:** pesan mendesak data-only ke kanal `kl_pesanan_baru`. **App:** layar penuh pesanan baru (boleh ditutup X, BR-PSN-10), kartu Diantar (jarak, alamat 2 baris, patokan, Lihat Rute = intent Google Maps ke `delivery_lat/lng`), tautan "Batalkan pesanan" di kartu Sedang Disiapkan. **Uji:** HP terkunci, app tertutup, izin layar penuh ditolak |
| PLAN-05 / 06 | Kecil | Open PO & pesanan REQUEST *Diantar* memakai kolom salinan alamat yang sama; putuskan apakah Open PO/request baru juga memakai pesan mendesak (usulan: tidak, cukup `kl_umum` karena batas respons berjam-jam) |
| PLAN-07 | Tidak ada | Riwayat `selling_session_events` (posisi saat keluar radius/menjawab) tersedia sebagai bukti tambahan untuk Admin |
| PLAN-08 | Sedang | Dashboard web sesuai mockup `10-tema-web-dashboard.html` (T1–T4 sudah dijawab, lihat §1.4); peta sebaran memakai pin Keliling/Mangkal |

### 1.4 Dampak keputusan 2026-11-20 (USER_REQUIREMENTS v1.3: Q13–Q15, R20–R24)

| Plan | Dampak | Rincian usulan |
|---|---|---|
| PLAN-01 | **Sudah diperbarui** (v1.2) | OTP WhatsApp + cadangan SMS; tautan aplikasi wa.me manual (tanpa QR/otomatis); kolom `seller_profiles.timezone`, `timezone_source`, `show_contact`, `delivery_available_now`, `admins.timezone`; API ISO 8601 dengan offset + header `X-Timezone`; seed 32 parameter dan alasan `PESANAN_TOLAK` (`TIDAK_BISA_ANTAR`); dashboard W02 sesuai T1–T4; uji lintas zona U72–U80 |
| PLAN-02 | Sedang | **Zona waktu:** isi `timezone` dari posisi pertama Mulai Jualan bila `timezone_source` ≠ `ADMIN`; jadwal mangkal (manual saja, T10) disimpan jam lokal lapak; auto-selesai berbasis jadwal dihitung di zona lapak. **Sakelar "Bisa antar sekarang"** di kartu sesi (hanya bila melayani antar; reset ke `delivery_enabled` tiap Mulai Jualan) — endpoint usulan `POST /api/v1/seller/session/delivery {available: bool}`. **Pengaturan Lapak:** sakelar "Tampilkan tombol telepon/WA" (`show_contact`). Admin: koreksi zona di form lapak |
| PLAN-03 | Kecil–sedang | Detail Lapak: tombol telepon/WA bila `show_contact`; "Pedagang baru" sampai ≥ `amn.tampil_penyelesaian_min_pesanan` pesanan diterima; satu ilustrasi gerobak umum (T7); jam jadwal "Biasanya di sini" dengan label zona bila zona pembeli berbeda; pilihan *Diantar* & filter "bisa diantar" memakai `delivery_enabled && delivery_available_now` + radius |
| PLAN-04 | **Sedang–besar** | **Data:** `orders.replaces_order_id` (FK orders, unik — satu pengganti per pesanan asal), `pickup_offer_expires_at`, `pickup_offer_declined_at`; `reject_reason_code`. **API:** `POST /api/v1/orders/{id}/pickup-instead` (pembeli; buat pesanan pengganti lewat O1; balikan pesanan baru atau 409 `TAWARAN_BERAKHIR` / 422 `BARANG_BERUBAH` + ringkasan), `POST /orders/{id}/pickup-offer/decline`; tolak pesanan dengan `reason_code = TIDAK_BISA_ANTAR` hanya bila LANGSUNG + ANTAR. **Push:** `PESANAN_TIDAK_BISA_ANTAR` ke pembeli dengan aksi [Ambil Sendiri] [Tidak jadi]. **Aturan:** validasi ulang O1, tanpa ongkir, dihitung satu pesanan untuk batas per pembeli, tidak masuk hitungan penyelesaian. **Zona:** batas hari & label zona di riwayat pesanan. **Uji:** tawaran lewat 15 menit, pedagang berhenti/istirahat sebelum pembeli menjawab, barang habis/harga berubah, ketuk dua kali (idempoten) |
| PLAN-05 | **Sedang (zona waktu paling berdampak di sini)** | Tanggal "besok"/hari H, batas pesan H-1 20.00, pengingat pembeli 17.00, rekap belanja, pengingat pedagang `po.pengingat_pedagang`, jam serah terima — semuanya dihitung di **zona lapak** lalu disimpan UTC per Open PO saat dibuat. Penjadwal (scheduler) berjalan per menit dan memilih lapak berdasarkan jam lokal masing-masing zona (bukan satu cron 20.00 WIB). Pembeli beda zona melihat label ("Pesan sebelum 20.00 WITA"). Uji lintas zona: pembeli WIB memesan ke lapak WITA/WIT, pergantian tanggal tengah malam di zona berbeda |
| PLAN-06 | Kecil | Waktu yang diinginkan pembeli pada request dibaca dalam zona lapak dengan label; tawaran ambil sendiri tidak berlaku untuk REQUEST (tafsiran, T13) |
| PLAN-07 | Kecil | Waktu di laporan masalah tampil dengan label zona lapak terkait |
| PLAN-08 | Sedang | Dashboard: sapaan nama login, kolom kanan hanya di Dashboard, tiga cincin, peta mini statis + "Buka peta" (T1–T4); laporan harian pedagang berbatas hari zona lapak; agregat Admin memakai zona Admin |

Catatan v1.3: T13 disetujui — tawaran ambil sendiri **hanya** untuk pesanan LANGSUNG (bukan Open PO / REQUEST); T12 disetujui — `pesanan.tawaran_ambil_menit` 15 (5–60), `po.pengingat_pedagang` 06.00 (04.00–10.00).

### 1.5 Dampak keputusan 2026-12-25 (stack teknis & dua app; USER_REQUIREMENTS v1.4 Q16–Q20)

Berlaku untuk **semua** plan: tabel baru memakai prefiks (`tbm_` master, `tbr_` transaksi, `tbh_` riwayat, `tbs_` sistem, `v_` view) dan tipe PostgreSQL (`timestamptz`, `numeric`, `jsonb`); kontrak API ditulis dulu di `web/kakilima/openapi/openapi.yaml` lalu klien Dart/TS di-generate; logika bisnis di modul service yang tidak bergantung framework (cadangan Axum murni); tenggat & pengingat memakai antrian database + cron `schedule:run` tiap menit (tanpa Redis); kl-qa menambah uji kontrak API terhadap spec di setiap plan.

| Plan | Dampak | Rincian |
|---|---|---|
| PLAN-01 | **Sudah diperbarui** (v1.4) | v1.4: keputusan mockup M-01..M-18 (§12.2), mode tamu & endpoint publik (§7.1a), layar izin lokasi + pilih daerah (H06·L, H15, E19, `tbm_areas`), label 39 parameter (§6.5.1), Flutter 3.50.4 / compileSdk 36 / flavor dev-prod. v1.3: §0.1 insiden server; server lama hanya uji coba internal, production di server bersih (RM-8); dev lokal Docker; akun DB `kakilima_app`; hardening D19–D28; uji keamanan U91–U97; §0 stack; §5 nama tabel fisik & tipe PostgreSQL; token bawaan per app (scope `pembeli`/`pedagang`, 180 hari, E17 keluar semua HP, E18 perpanjang); ganti nomor lewat Admin (AT-18); portal Inertia/React; layar per app (§9); 39 parameter; uji U81–U90; deploy tanpa Docker (systemd, Nginx, sslip.io); risiko RK-16..20 |
| PLAN-02 | Sedang | Semua layar & endpoint pedagang hanya di **app Pedagang** (scope `pedagang`); geofence, foreground service, izin lokasi latar hanya app Pedagang. Lokasi keliling live ke pembeli: siarkan lewat **Reverb** bila uji self-host (PLAN-01 U89) lulus, selain itu polling 10–15 detik. Job sembunyi lokasi & auto-selesai sesi lewat scheduler. Admin: form tempat mangkal & katalog di portal React. Tabel usulan: `tbr_selling_sessions`, `tbh_selling_session_events`, `tbm_seller_spot_schedules`, `tbm_products` |
| PLAN-03 | Sedang | *(v1.4, M-07)* **Endpoint jelajah publik untuk tamu** (pencarian sekitar, Detail Lapak, katalog, titik mangkal — GET tanpa token) mengikuti PLAN-01 §7.1a: rate limit IP + `X-Install-Id`, maks. 50 hasil, cache 10–15 detik, tanpa riwayat posisi, tanpa nomor HP untuk tamu, tamu memakai polling (bukan WebSocket); konfirmasi T-01-h (kontak perlu login). Pusat peta dari lokasi HP atau daerah pilihan (`tbm_areas`, E19). Pencarian radius **haversine + bounding box** di PostgreSQL (tanpa PostGIS, NFR-02 ≤ 2 detik diuji dengan data dummy); layar hanya di app Pembeli; pin bergerak live lewat Reverb/polling (sama dengan PLAN-02) |
| PLAN-04 | Sedang–besar | *(v1.4)* Keranjang tamu disimpan lokal; **gerbang login** saat checkout lalu kembali ke ringkasan (BP-05); tab Pesanan baru muncul di kedua app pada plan ini (PLAN-01 AT-27). Pesanan baru = push mendesak ke app Pedagang saja; status pesanan ke pembeli lewat FCM (`kl_umum` app Pembeli) + Reverb untuk layar yang sedang terbuka; tenggat 5 menit & tawaran 15 menit sebagai job terjadwal yang idempoten. Tabel `tbr_orders`, `tbr_order_items`, `tbh_order_status_histories` |
| PLAN-05 | Sedang | Pengingat Open PO (pembeli H-1, pedagang 06.00 hari H) & batas pesan dihitung per zona lapak oleh scheduler tiap menit |
| PLAN-06 / 07 | Kecil | Prefiks tabel, scope app, uji kontrak |
| PLAN-08 | Sedang | Dashboard & laporan di portal React; **export Excel pindah ke rilis 2** (RM-3); view laporan berprefiks `v_` |

---

## 2. Cakupan kebutuhan → plan

Kolom **Plan** = plan yang menyelesaikan kebutuhan itu. Bila sebagian dikerjakan di plan lain, ditulis di kolom catatan. "PLAN-02" di tabel ini mencakup PLAN-02a dan PLAN-02b; pembagian per kebutuhan ada di [PLAN-02 §1](PLAN-02-lapak.md) (katalog, tempat, Pengaturan Lapak = 02a; sesi, lokasi, geofence, "Bisa antar sekarang" = 02b). Demikian pula "PLAN-04" mencakup PLAN-04a dan PLAN-04b; pembagian per kebutuhan ada di [PLAN-04 §1](PLAN-04-pesanan.md) (UR-PSN-08, UR-PSN-14, UR-KAT-03, UR-AKN-06 = 04b; selebihnya 04a).

### 2.1 Kebutuhan prioritas M (wajib rilis 1)

| UR | Ringkas | Plan | Catatan |
|---|---|---|---|
| UR-AKN-01 | Login nomor HP + OTP, satu nomor satu akun | PLAN-01 | |
| UR-AKN-02 | Didaftarkan Admin, langsung TERVERIFIKASI, kirim tautan | PLAN-01 | Isian katalog awal oleh Admin di PLAN-02 |
| UR-AKN-03 | Daftar sendiri, MENUNGGU_VERIFIKASI | PLAN-01 | |
| UR-AKN-04 | Setujui/tolak/nonaktifkan/aktifkan pedagang | PLAN-01 | Efek "hentikan sesi berjualan" dilengkapi PLAN-02 |
| UR-AKN-05 | Perbaiki & ajukan ulang | PLAN-01 | |
| UR-KAT-01 | Tambah/ubah/hapus produk | PLAN-02 | |
| UR-KAT-02 | Geser Tersedia/Habis | PLAN-02 | |
| UR-KAT-04 | Produk Habis abu-abu, tidak bisa dipesan langsung | PLAN-02 | Validasi saat pesan di PLAN-04 |
| UR-KAT-05 | Terima Open PO + pengaturan lanjutan | PLAN-05 | Tombol di Pengaturan Lapak |
| UR-KAT-06 | Pembeli melihat katalog | PLAN-03 | |
| UR-KAT-07 | Master kategori; sembunyikan produk melanggar | PLAN-01 (kategori) | Sembunyikan produk di PLAN-02 |
| UR-LOK-01 | Tombol Mulai / Berhenti Jualan | PLAN-02 | Label v1.2 |
| UR-LOK-02 | Kirim GPS otomatis keliling | PLAN-02 | |
| UR-LOK-03 | Tempat mangkal dari GPS, "Mangkal di sini?", "Jualan di sini?", jadwal | PLAN-02 | Titik mangkal utama sudah bisa diisi Admin di PLAN-01 |
| UR-LOK-05 | Sembunyikan lokasi usang, auto selesai sesi | PLAN-02 | Filter tampil di PLAN-03 |
| UR-LOK-07 | Ganti mode Keliling \| Mangkal selama sesi | PLAN-02 | Baru v1.2 |
| UR-LOK-08 | Geofence + "Anda pindah tempat?" | PLAN-02 | Baru v1.2; filter tampil di PLAN-03 |
| UR-LOK-09 | Izin lokasi latar sekali | PLAN-02 | Baru v1.2 |
| UR-CARI-01 | Peta pedagang sekitar | PLAN-03 | |
| UR-CARI-02 | Pin/kartu: nama, kategori, jarak, status, tingkat penyelesaian | PLAN-03 | Angka penyelesaian dihitung PLAN-04; sebelum itu tampil "Pedagang baru" |
| UR-CARI-03 | Kata kunci + filter | PLAN-03 | |
| UR-CARI-04 | Peta & daftar urut jarak | PLAN-03 | |
| UR-CARI-05 | Titik mangkal & jadwal saat tidak berjualan | PLAN-03 | |
| UR-CARI-08 | Telepon/WA di Detail Lapak, bisa dimatikan pedagang | PLAN-03 | Baru v1.3; sakelar di Pengaturan Lapak PLAN-02 |
| UR-PSN-01 | Keranjang satu pedagang | PLAN-04 | |
| UR-PSN-02 | Pilih ambil/antar | PLAN-04 | |
| UR-PSN-03 | Titik antar | PLAN-04 | |
| UR-PSN-04 | Ringkasan + COD | PLAN-04 | |
| UR-PSN-05 | Bunyi + rekam jejak + Terima/Tolak | PLAN-04 | |
| UR-PSN-06 | Status pengerjaan ketukan minimal | PLAN-04 | |
| UR-PSN-07 | Status & riwayat real-time | PLAN-04 | |
| UR-PSN-09 | Batal hanya saat menunggu | PLAN-04 | |
| UR-PSN-10 | Tidak Datang (GAGAL) | PLAN-04 | Sanggah di PLAN-07 |
| UR-PSN-11 | Telepon/WA dari pesanan aktif | PLAN-04 | |
| UR-PSN-12 | Satu antrian pesanan di Beranda, tautan Batalkan pesanan | PLAN-04 | Baru v1.2; kerangka Beranda di PLAN-02 |
| UR-PSN-13 | Kartu Diantar: jarak, alamat, patokan, Lihat Rute | PLAN-04 | Baru v1.2 |
| UR-PSN-14 | Tawaran "Tidak bisa antar, bisa diambil" → pesanan pengganti | PLAN-04 | Baru v1.3 |
| UR-PSN-15 | Sakelar "Bisa antar sekarang" | PLAN-02 (sakelar) | Baru v1.3; penyaringan *Diantar* di PLAN-03/04 |
| UR-PO-01..10 | Seluruh Open PO | PLAN-05 | |
| UR-REQ-01..04, 06 | Request barang | PLAN-06 | |
| UR-LAP-01 | Daftar produk + Tersedia/Habis | PLAN-08 | Data dari PLAN-02 |
| UR-LAP-02 | Barang terlaris | PLAN-08 | |
| UR-NTF-01 | Push untuk semua kejadian | PLAN-01 (infrastruktur FCM, token, notifikasi verifikasi) | Tiap plan menambah jenis notifikasinya |
| UR-NTF-02 | Daftar notifikasi di aplikasi | PLAN-01 | |
| UR-NTF-03 | Bunyi keras berulang + layar penuh pesanan baru | PLAN-04 | Kanal, jenis pesan mendesak, & layar izin H14 disiapkan PLAN-01 |
| UR-NTF-04 | Notifikasi "Anda pindah tempat?" dengan 3 aksi | PLAN-02 | Baru v1.2; kanal `kl_lokasi` disiapkan PLAN-01 |
| UR-AMN-01 | Rekam jejak pembeli | PLAN-04 | Dipakai juga PLAN-05/06 |
| UR-AMN-02 | Blokir otomatis pembeli | PLAN-07 | |
| UR-AMN-03 | Pedagang blokir pembeli | PLAN-07 | |
| UR-AMN-04 | Batas Open PO pembeli baru | PLAN-05 | Syarat O2 |
| UR-AMN-05 | Tingkat penyelesaian pedagang | PLAN-04 | Tampil di PLAN-03 |
| UR-AMN-06 | Laporkan Masalah | PLAN-07 | |
| UR-AMN-07 | Sanggah Tidak Datang | PLAN-07 | |
| UR-AMN-09 | Admin menangani laporan | PLAN-07 | |
| UR-ADM-01 | Login admin, kelola akun admin | PLAN-01 | |
| UR-ADM-02 | Dashboard | PLAN-08 | Kerangka + angka pedagang/verifikasi di PLAN-01; tiap plan menambah kartu |
| UR-ADM-03 | Daftarkan & dampingi pedagang | PLAN-01 (daftarkan) | Dampingi katalog, titik mangkal + jadwal, pengaturan lapak di PLAN-02 |
| UR-ADM-04 | Antrian verifikasi | PLAN-01 | |
| UR-ADM-05 | Kelola pengguna | PLAN-01 (cari, detail, nonaktif/aktif) | Rekam jejak di PLAN-04, buka blokir di PLAN-07 |
| UR-ADM-06 | Kelola kategori | PLAN-01 | |
| UR-ADM-07 | Lihat pesanan/PO/request, tangani laporan | PLAN-04a (W16/W17 lihat pesanan, KPT-184) + PLAN-08 (cari lintas Open PO/request) | Tangani laporan di PLAN-07; Admin tidak mengubah status pesanan di rilis 1 |
| UR-ADM-09 | Pengaturan Sistem + riwayat | PLAN-01 | |

**Hasil pemeriksaan:** seluruh 75 kebutuhan prioritas M v1.3 (AKN 5, KAT 6, LOK 7, CARI 6, PSN 14, PO 10, REQ 5, LAP 2, NTF 4, AMN 8, ADM 8) sudah memiliki plan. Aturan zona waktu (BR-WKT) bersifat lintas plan: PLAN-01 (model & API), PLAN-02 (pengisian otomatis, jadwal), PLAN-05 (Open PO), PLAN-08 (laporan). Tidak ada UR-M yang tidak tercakup.

### 2.2 Kebutuhan prioritas S / C

| UR | Prio | Rencana | Catatan |
|---|---|---|---|
| UR-AKN-06 Alamat favorit | S | PLAN-04b | Rilis 1 cukup **alamat terakhir disimpan di HP**, tanpa tabel server (KPT-182); kandidat potong **ketiga** |
| UR-KAT-03 Hitung stok (default mati) | C | PLAN-02 (pengaturan) + PLAN-04b (potong/kembalikan) | **Tetap rilis 1 (RM-2 diputuskan 2026-12-25, dikonfirmasi KPT-190)**; fitur **pertama** yang dipotong bila jadwal terlambat. Efeknya sudah ada di STATUS_FLOW O5/O12/O16 |
| UR-LOK-04 "Saya di sini sekarang" | S | PLAN-02 | Murah, memakai endpoint lokasi yang sama |
| UR-LOK-06 Istirahat | S | PLAN-02 | Status ISTIRAHAT sudah ada di STATUS_FLOW §3, jadi dikerjakan |
| UR-CARI-06 Favorit pedagang + notifikasi | C | **Rilis 2** | |
| UR-CARI-07 Navigasi Google Maps | S | PLAN-03 | Cukup membuka intent Google Maps |
| UR-PSN-08 Posisi pedagang saat Sedang Diantar | S | PLAN-04b | Efek O14 di STATUS_FLOW; + jeda geofence Mangkal saat mengantar; kandidat potong **kedua** (KPT-181) |
| UR-REQ-05 Tambah ke katalog saat Sanggup | S | PLAN-06 | Satu centang |
| UR-LAP-03 Ringkasan omzet | S | PLAN-08 | |
| UR-AMN-08 Pedagang melaporkan pembeli | S | PLAN-07 | Jenis `PEMBELI_ISENG` sudah ada di STATUS_FLOW §5 |
| UR-ADM-08 Peta sebaran | S | PLAN-08 | |
| UR-ADM-10 Laporan + export Excel | S | PLAN-08 (laporan di layar) | **Export Excel → rilis 2** (RM-3 diputuskan 2026-12-25) |

### 2.3 Kebutuhan non-fungsional

| NFR | Plan utama |
|---|---|
| NFR-01, 03 (lokasi, baterai) | PLAN-02 |
| NFR-02 (pencarian ≤ 2 dtk) | PLAN-03 |
| NFR-04 (aksi diulang otomatis) | PLAN-04 (pola dipakai ulang plan berikutnya) |
| NFR-05, 07, 09, 10 | PLAN-01 (ditetapkan sebagai standar: dua app Android, token bawaan per app, zona waktu, PostgreSQL/OpenAPI), berlaku semua plan |
| NFR-06 (privasi nomor & posisi) | PLAN-04 |
| NFR-08 (audit trail) | PLAN-01 (tabel audit & riwayat verifikasi), PLAN-04 (riwayat status pesanan) |
| NFR-11 (uji 5 pedagang sungguhan) | Tonggak M3 dan M5 |

---

## 3. Rilis 2 (di luar rilis 1)

| Item | Sumber keputusan |
|---|---|
| Rating & ulasan | Q9 |
| Multi-gerobak & karyawan dalam satu akun | Q7 |
| Aplikasi iOS | Q11, NFR-05 |
| Favorit pedagang + notifikasi saat mulai berjualan di dekat (UR-CARI-06) | Prioritas C |
| Ilustrasi per kategori | T7 (R22) |
| Usulan jadwal mangkal otomatis dari riwayat | T10 (R21) |
| Pengiriman otomatis tautan aplikasi / QR code (bila dibutuhkan) | K-02 (Q14) — tidak di rilis 1 |
| Export Excel laporan Admin (UR-ADM-10, bagian export) | **RM-3 (diputuskan 2026-12-25)** |
| Kandidat bila rilis 1 kekurangan waktu (urutan potong PLAN-04b): hitung stok (UR-KAT-03, **dipotong pertama**, RM-2/KPT-190), posisi pedagang saat diantar (UR-PSN-08, kedua, KPT-181), alamat terakhir (UR-AKN-06, ketiga) | RM-2, KPT-181, KPT-190 |
| Verifikasi dua langkah (2FA) login Admin | K-04 (diputuskan 2026-12-25) |
| Kandidat teknis: Play Integrity untuk mencegah penyalahgunaan OTP; PostGIS bila pencarian haversine tidak lagi cukup cepat; naik ke Laravel Rust 1.0 lewat panduan upgrade resmi | Usulan analis (PLAN-01 RK-1, RK-16) |
| Website publik (bila dibutuhkan) dengan Next.js | Arsitektur 2026-12-25 |

**Tetap di luar lingkup (belum dijadwalkan):** pembayaran online / dompet digital / DP, komisi platform, chat di aplikasi, promo/voucher, kurir pihak ketiga.

---

## 4. Pertanyaan terbuka untuk pemilik produk

| # | Pertanyaan | Rekomendasi analis |
|---|---|---|
| RM-1 | Setujui urutan pengerjaan usulan (PLAN-07 sebelum PLAN-05)? | **Disetujui** — urutan 01 → 02 → 03 → 04 → 07 → 05 → 06 → 08 |
| RM-2 | Hitung stok (UR-KAT-03, prioritas C) tetap rilis 1? | **Diputuskan (2026-12-25): tetap rilis 1**, fitur pertama yang dipotong bila terlambat |
| RM-3 | Export Excel (UR-ADM-10) rilis 1? | **Diputuskan (2026-12-25): rilis 2**; laporan di layar tetap rilis 1 |
| RM-4 | Wilayah pilot (kota/kecamatan) dan siapa 5 pedagang uji NFR-11? | **Masih terbuka — diputuskan nanti** (paling lambat sebelum M3). Rekomendasi: satu kecamatan padat pedagang, agar peta pembeli tidak kosong saat diuji |
| RM-5 | Pertanyaan review mockup T1–T13 | **Selesai.** T1–T10 (2026-11-20, R20–R22); T12 & T13 disetujui 2026-12-25 |
| RM-6 | *(v1.3)* Self-host Reverb di server dev | Terbuka — diuji di PLAN-01 (U89) di server lama sebagai uji coba internal (RM-8); hasil diulang di server bersih sebelum pilot; bila gagal, PLAN-02 mulai dengan polling |
| RM-7 | *(v1.3)* Port PostgreSQL server dev terbuka (S5) | **Selesai** — ditutup pemilik 21 Des 2026 setelah insiden |
| RM-8 | *(v1.3)* **Server dev dibobol 18–21 Des 2026** (malware lewat database yang terbuka). Bangun server bersih baru, rebuild server lama, atau nyatakan bersih setelah pemeriksaan? | **Sebagian diputuskan 2026-12-25:** server lama boleh untuk **uji coba internal** (data dummy, rahasia uji), **tidak untuk production/pilot**; production menunggu server bersih (masih terbuka: kapan rebuild/server baru). Pemeriksaan baca-saja 2026-12-25: tidak ada tanda backdoor aktif; perlu update + reboot, fail2ban, batasi listen PostgreSQL sebelum uji coba. Pengembangan berjalan di laptop. Saat dibuka: akun DB `kakilima_app` hak minimal, akses DB hanya lokal/VPN, hardening PLAN-01 D19–D28, rahasia baru (PLAN-01 §0.1, RK-21). Rekomendasi analis: server bersih baru, karena sisa backdoor sulit dipastikan hilang |

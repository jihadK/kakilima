# PLAN-04 Pesanan langsung

| | |
|---|---|
| Status | **Disetujui** (2027-01-02, KPT-174..190 — semua rekomendasi KP4-01..16 termasuk KP4-04b). **PLAN-04a** dan **PLAN-04b** berstatus terpisah di [ROADMAP](ROADMAP.md). Belum mulai implementasi |
| Versi | **1.1 (2027-01-02)** |
| Riwayat | 1.0 (2027-01-02): draf awal · **1.1 (2027-01-02): keputusan KPT-174..190 diterapkan (cabang alternatif dihapus, §13 diputuskan); O12 diperluas ke SIAP_DIAMBIL / SEDANG_DIANTAR (KPT-178, STATUS_FLOW v1.5); token login lewat Laravel Rust 0.7.0 (KPT-172); urutan kerja menuju MVP versi 1 = M3 (KPT-173)** |
| Ukuran | **L, berisiko L+** (perkiraan 4–5 minggu tim kecil). Dipecah **PLAN-04a Inti pesanan (L)** + **PLAN-04b Pelengkap pesanan (M)** dalam satu dokumen (§0.3, KPT-174) |
| Ketergantungan | PLAN-01 (tabel `tbr_notifications`, `tbs_device_tokens`, `tbm_reason_options` grup `PESANAN_TOLAK`, kanal `kl_pesanan_baru`, layar izin H14, parameter `pesanan.*`, `amn.tampil_penyelesaian_min_pesanan`); **PLAN-02a** (katalog `tbm_products`, `delivery_*`, `show_contact`); **PLAN-02b** (`selling_status`, `tbr_seller_live_positions`, "Bisa antar sekarang", E21); **PLAN-03** (E31 Detail Lapak, H32/H33, AT3-02 presence, C3-06); **token login kedua app** — Personal Access Token resmi setelah naik ke **Laravel Rust 0.7.0** (KPT-172, menjalankan KPT-119) — untuk semua endpoint pesanan |
| Dipakai oleh | **PLAN-07** (tanda *Tidak Datang*, riwayat status berposisi, rekam jejak, pemeriksaan blokir — antarmuka C4-01..C4-05, §5.5), PLAN-05 & PLAN-06 (tabel pesanan yang sama, jenis `OPEN_PO` / `REQUEST`), PLAN-08 (laporan penjualan, barang laris) |
| Acuan | [USER_REQUIREMENTS.md](USER_REQUIREMENTS.md) v1.4 (PR-01..05, UR-PSN-01..15, UR-NTF-01/03, UR-AMN-01/05, BR-PSN-01..11, BR-STK-02/03, BR-AMN-01/06/08/09, NFR-04/06/08/12) · [USER_STORY.md](USER_STORY.md) P6, P7, D3 · [ROADMAP.md](ROADMAP.md) §1.1–1.5 · [PLAN-01](PLAN-01-fondasi.md) v1.5 (§6.4, §7.1, §7.3, §8.3, AT-10, AT-27, RK-10) · [PLAN-02](PLAN-02-lapak.md) v1.1 · [PLAN-03](PLAN-03-cari.md) v1.2 · [BP-05](../bpmn/BP-05-pesanan-langsung.md) v1.3 · [SP-01](../bpmn/SP-01-serah-terima.md) · [BP-03](../bpmn/BP-03-sesi-berjualan.md) (Y7) · [STATUS_FLOW](../bpmn/STATUS_FLOW.md) v1.5 §1, §6 · [DECISION_LOG](../update-logs/DECISION_LOG.md) KPT-002, 006, 008, 010, 011, 013, 016, 024, 025, 039–042, 097–101, 102, 119, 122, 125, 127, 129, 132, 150, 162, **172–190** · `web/kakilima/openapi/openapi.yaml` 0.5.2 |
| Pelaksana | kl-uiux-expert → kl-api (spec dulu) → kl-db → kl-api → kl-web (portal) / kl-mobile (dua app + `kakilima_core`) → kl-qa → kl-tech-writer → kl-devops |

**Penomoran (tidak bentrok):** endpoint **E60–E79** (E60–E66 app Pembeli, E70–E76 app Pedagang; E67–E69 dan E77–E79 cadangan) — spec 0.5.2 memakai E01–E20, E21–E29, E30–E33, E40–E51b. Layar HP **H40–H59** (PLAN-01 H01–H15, PLAN-02 H16–H29, PLAN-03 H30–H39). Portal **W16–W17** (PLAN-01 W01–W12, PLAN-02 W13–W15). Aturan **AT4-xx**, uji **U4-xx**, deploy **D4-xx**, risiko **RK4-xx**, tugas terjadwal **J4-xx**, data uji **DU4-xx**, keputusan pemilik **KP4-xx**, antarmuka untuk plan lain **C4-xx**. PLAN-07 memakai E80+, H60+, W20+.

---

## 0. Ringkasan & ketergantungan (baca dulu)

### 0.1 Isi singkat

Pembeli mengisi **keranjang dari satu lapak** (boleh sebagai tamu; login diminta saat checkout), memilih **Ambil sendiri** atau **Diantar** (hanya bila lapak melayani antar, "Bisa antar sekarang" menyala, dan titik antar dalam radius), melihat ringkasan (item, ongkir, total, **bayar tunai di tempat**), lalu mengirim. HP pedagang langsung menampilkan **layar penuh + bunyi keras berulang + getar** berisi rekam jejak pembeli, isi, total, cara terima, alamat bila diantar, dan hitung mundur 5 menit; pedagang menekan **Terima** atau **Tolak** (alasan dipilih, tanpa mengetik) dengan satu ketukan. Setelah Terima pesanan otomatis **Sedang Disiapkan**; pedagang cukup menekan tombol langkah berikutnya di **satu antrian Beranda**: *Siap Diambil* / *Antar Sekarang* → *Selesai* (atau langsung *Selesai*), atau *Tidak Datang* / *Tidak Ditemui*. Pesanan *Diantar* yang tidak sanggup diantar ditolak dengan "Tidak bisa antar, bisa diambil" dan pembeli mendapat tawaran **[Ambil Sendiri] [Tidak jadi]** yang membuat pesanan pengganti satu ketukan. Pembeli bisa membatalkan hanya selama menunggu; setelah itu lewat telepon/WA ke pedagang. Pesanan tanpa jawaban menjadi *Tidak Direspons* tanpa menghukum pedagang. Tingkat penyelesaian pedagang mulai dihitung. **Tidak ada status baru.**

### 0.2 Apa yang sudah ada vs yang dibuat plan ini

| Data / fitur | Sudah ada | Dibuat PLAN-04 |
|---|---|---|
| Katalog, Tersedia/Habis, hitung stok (pengaturan), harga `numeric(12,0)` | PLAN-02a (`tbm_products`) | Validasi saat pesan; potong/kembalikan stok (O5/O12/O16) |
| `selling_status`, posisi live, `delivery_enabled/fee/radius_km`, `delivery_available_now` | PLAN-02 | Dipakai untuk syarat O1 & jarak |
| Presence LIVE / USUAL (AT3-02) | PLAN-03 (`services/browse.rs`) | Dipakai sebagai syarat "bisa dipesan" (AT4-03) |
| Alasan `PESANAN_TOLAK` (5 kode, `applies_to`) | PLAN-01 seed (`database/seeders/reason_options.rs`) | Grup baru `PESANAN_BATAL` (§5.3) |
| Parameter `pesanan.batas_respons_menit`, `tunggu_ambil_menit`, `maks_menunggu_per_pembeli`, `tawaran_ambil_menit`, `radius_antar_default_km`, `amn.tampil_penyelesaian_min_pesanan`, `amn.batas_sanggah_jam` | PLAN-01 (39 parameter) | Dipakai; **1 parameter baru** `pesanan.tanya_selesai_menit` (KPT-180) → 40 parameter |
| Kotak notifikasi `tbr_notifications`, token FCM `tbs_device_tokens`, kanal `kl_pesanan_baru` | PLAN-01 (tabel & kanal; **pengirim FCM belum ada di kode**) | Jenis notifikasi pesanan + pesan mendesak + pengirim FCM (driver `fcm` / `log`) |
| Tabel pesanan | Tidak | `tbr_orders`, `tbr_order_items`, `tbh_order_status_histories`, `tbr_order_courier_positions` |
| Tab **Pesanan** di kedua app | Disembunyikan (AT-27) | Muncul di plan ini |
| Token login app (E02/E03/E17/E18) | **Belum di kode** — datang lewat upgrade Laravel Rust 0.5.0 → **0.7.0** yang memuat Personal Access Token resmi (KPT-172) | — |

### 0.3 Evaluasi ukuran & pemecahan (KPT-174)

Perkiraan analis: mesin status + 14 endpoint + job + pengirim FCM + layar penuh Android (paling berisiko, RK-10) + ± 14 layar di dua app + portal + tingkat penyelesaian ≈ 4–5 minggu → melewati batas L (2–4 minggu).

| Paket | Isi | Ukuran | Membuka |
|---|---|---|---|
| **PLAN-04a Inti pesanan** | Keranjang + checkout Ambil/Antar (salinan alamat), O1/O5/O7/O8/O9/O12–O16, layar penuh + bunyi + getar, antrian Beranda, detail & riwayat pesanan kedua app, telepon/WA dari pesanan aktif, rekam jejak pembeli, tingkat penyelesaian (C3-06), pengirim FCM + mode polling dev, portal W16/W17 | L | **MVP versi 1 / M3** (bersama PLAN-07, KPT-173) |
| **PLAN-04b Pelengkap pesanan** | Tawaran "Tidak bisa antar, bisa diambil" + pesanan pengganti (UR-PSN-14), potong/kembalikan stok (UR-KAT-03), posisi pedagang saat *Sedang Diantar* (UR-PSN-08) + jeda geofence (KPT-181), pengingat "Pesanan ini sudah selesai?" (KPT-180), tolak "Barangnya habis" + tandai Habis (KPT-183), alamat terakhir (UR-AKN-06, KPT-182) | M | Bagian dari MVP versi 1 (KPT-173); dikerjakan **setelah PLAN-07** (urutan §0.5) |

Bila jadwal terlambat, urutan pemotongan: (1) hitung stok (RM-2, KPT-013, dikonfirmasi KPT-190), (2) posisi pedagang saat diantar (UR-PSN-08, prioritas S, KPT-181), (3) alamat terakhir (UR-AKN-06, S). Tawaran ambil sendiri (UR-PSN-14) berprioritas M dan **tidak** dipotong.

### 0.4 Yang bisa dikerjakan sebelum token aktif (KPT-172; pola KPT-150)

Token login kini datang lewat **upgrade Laravel Rust 0.5.0 → 0.7.0** (Personal Access Token resmi, `docs/api-authentication.md`; upgrade mengikuti `docs/upgrade.md` bagian 0.6.0 & 0.7.0 + uji regresi penuh, KPT-172). Batas tunggu 11 Jan 2027 dan opsi token buatan sendiri (KPT-119) tidak berlaku lagi. Selama upgrade berjalan, bagian di bawah tetap bisa dikerjakan. *Catatan penamaan:* "spec 0.6.0" di plan ini adalah versi kontrak `openapi.yaml`, **bukan** versi framework.

| Bagian | Bisa sekarang? | Catatan |
|---|---|---|
| Keputusan §13 (KP4) | **Selesai** (KPT-174..190) | Pemilik |
| Mockup H40–H58, W16–W17 | Ya | kl-uiux-expert |
| Spec `openapi.yaml` E60–E76 (versi minor berikutnya, 0.6.0) | Ya | kl-api |
| Migration §5 + seed `PESANAN_BATAL` | Ya | kl-db |
| **Modul domain** `domain/order.rs` (mesin status O1–O16 bagian LANGSUNG, `next_actions`, hitung total, syarat antar, tenggat, tawaran, tingkat penyelesaian) + uji unit menyeluruh | **Ya, paling awal** | Tidak bergantung framework (KPT-035) |
| Service + handler E60–E76 + uji fitur | Kode & uji ya, **aktif tidak** | Uji memakai penyuntikan pengguna khusus `cfg(test)`; **tidak ada** jalan pintas login di server (KPT-150) |
| Job J4-01..J4-05 + uji langsung | Ya | Data dari perintah dev `pesanan:simulasi` (DU4-3) |
| Tingkat penyelesaian di E30/E31 (C3-06) | **Ya** | Endpoint publik, tanpa token; diuji dengan pesanan hasil `pesanan:simulasi` |
| Portal W16/W17 + kartu W02/W05/W07 | **Ya** | Sesi cookie Admin |
| Pengirim FCM (HTTP v1) + driver `log` | Ya | Uji ke token perangkat uji yang dicatat app dev secara lokal (bukan lewat E11) |
| **Purwarupa layar penuh di HP sungguhan** (notifikasi lokal `kl_pesanan_baru` dipicu tombol dev: HP terkunci, app ditutup, Android 14 izin layar penuh, Xiaomi/Oppo/Vivo, mode senyap) | **Ya, paling dianjurkan** | Risiko terbesar plan ini (RK4-01, RK-10 PLAN-01) — temukan lebih awal |
| UI kedua app dengan data palsu di lapisan repository | Ya | Tidak mengedit klien hasil generate |
| Pesanan dari app sungguhan ujung-ke-ujung | **Tidak** | Menunggu upgrade Laravel Rust 0.7.0 + E02/E03/E17/E18 aktif (KPT-172) |

### 0.5 Urutan kerja

**Urutan menuju MVP versi 1 = tonggak M3** (KPT-173, [ROADMAP §1.1](ROADMAP.md)): **token** (upgrade 0.7.0, KPT-172) → **endpoint pedagang PLAN-02a/02b aktif + PLAN-03 Tahap B** → **PLAN-04a** → **PLAN-07** → **PLAN-04b**. Pekerjaan pra-token §0.4 boleh berjalan paralel dengan upgrade.

```mermaid
flowchart LR
    K["KPT-174..190 (selesai)"] --> SPEC["kl-api: spec 0.6.0 E60-E76"]
    K --> UX["kl-uiux: mockup H40-H58, W16-W17"]
    SPEC --> DB["kl-db: migration §5"]
    DB --> DOM["kl-api: domain/order.rs + uji"]
    DOM --> JOB["J4-01..05 + pesanan:simulasi (dev)"]
    JOB --> WEB["kl-web: W16/W17, kartu W02/W05/W07"]
    JOB --> C36["E30/E31 completion nyata (C3-06)"]
    UX --> MOB["kl-mobile: UI data palsu"]
    UX --> FSI["Purwarupa layar penuh di HP"]
    TOK["Upgrade Laravel Rust 0.7.0 + token (KPT-172)"] --> P2["Endpoint pedagang 02a/02b + PLAN-03 Tahap B"]
    P2 --> API["Aktifkan E60-E76 (04a)"]
    MOB --> API
    FSI --> API
    API --> LOC["Uji lokal ujung-ke-ujung (§11)"]
    LOC --> P7["PLAN-07"]
    P7 --> B["PLAN-04b"]
    B --> M3(("M3 = MVP versi 1"))
```

---

## 1. Latar & referensi

Pesanan langsung adalah alur harian paling sering dan inti pilot M3. Tantangan utamanya di sisi pedagang: **tidak boleh ada pesanan yang terlewat** (bunyi keras, layar penuh) dan **setiap langkah cukup satu ketukan** (PR-01, PR-04), tanpa menghukum pedagang yang lupa menjawab (PR-05). Di sisi pembeli: tahu pasti pesanan diterima atau tidak, tanpa membayar di muka (COD, KPT-002).

| Kode | Isi | Bagian | Paket |
|---|---|---|---|
| P6 | Memesan untuk diambil sendiri atau diantar | §3, E60–E61, H40–H43 | 04a |
| P7 | Melihat status & riwayat pesanan | E62–E63, H45–H46 | 04a |
| D3 | Menerima pesanan, memproses, menyerahkan | E70–E76, H50–H57 | 04a |
| UR-PSN-01..07, 09..13 | Keranjang, checkout, alamat, ringkasan COD, layar penuh, status ketukan minimal, real-time, batal, Tidak Datang, telepon/WA, antrian, kartu Diantar | §3 | 04a |
| UR-PSN-08 (S) | Posisi pedagang saat Sedang Diantar | AT4-40..42 | 04b |
| UR-PSN-14 | Tawaran ambil sendiri | AT4-30..35 | 04b |
| UR-PSN-15 | "Bisa antar sekarang" (sakelar di PLAN-02b) | AT4-11 | — |
| UR-KAT-03 (C), BR-STK-02 | Potong/kembalikan stok | AT4-50..53 | 04b |
| UR-AKN-06 (S) | Alamat favorit → "alamat terakhir" di HP (KPT-182) | AT4-14 | 04b |
| UR-NTF-01, 03 | Push pesanan; layar penuh berbunyi | §8 | 04a |
| UR-AMN-01, 05 | Rekam jejak pembeli; tingkat penyelesaian | AT4-60..66 | 04a |
| BR-PSN-01..11, BR-STK-03, BR-AMN-06, 08, 09 | | §3 | |
| NFR-04 (aksi diulang), NFR-06 (privasi), NFR-08 (audit), NFR-12 (izin layar penuh) | | AT4-70..75 | |
| BP-05, SP-01, BP-03 Y7 | | §4 | |

---

## 2. Ruang lingkup

### 2.1 Masuk lingkup

| # | Item | Paket |
|---|---|---|
| L1 | Keranjang satu lapak, disimpan di HP (juga untuk tamu); tombol tambah di H32/H33; ganti lapak → konfirmasi kosongkan | 04a |
| L2 | Checkout: gerbang login (tamu → masuk → kembali ke ringkasan), pilih Ambil/Antar, titik antar (pin + alamat + patokan + catatan), ringkasan + COD, kirim idempoten | 04a |
| L3 | Layar penuh pesanan baru + bunyi berulang + getar (pesan FCM mendesak, kanal `kl_pesanan_baru`), boleh ditutup X; cadangan heads-up berbunyi | 04a |
| L4 | Satu antrian pesanan di Beranda pedagang (H07) dengan tombol langkah berikutnya; kartu Ambil (1 baris) / Diantar (jarak, alamat 2 baris, patokan, Lihat Rute) | 04a |
| L5 | Terima / Tolak (alasan), Siap Diambil, Antar Sekarang, Selesai, Tidak Datang / Tidak Ditemui (posisi dicatat), Batalkan pesanan (alasan) | 04a |
| L6 | Batal oleh pembeli selama menunggu; kedaluwarsa otomatis | 04a |
| L7 | Status & riwayat pesanan pembeli (push + polling saat layar terbuka); riwayat pesanan pedagang (tab Pesanan) | 04a |
| L8 | Telepon/WA lawan transaksi dari pesanan aktif | 04a |
| L9 | Rekam jejak pembeli di layar pesanan; tingkat penyelesaian pedagang (E30/E31, W05) | 04a |
| L10 | Pengingat saat Berhenti Jualan dengan pesanan aktif (BP-03 Y7) | 04a |
| L11 | Portal W16 daftar pesanan & W17 detail (hanya lihat) + kartu dashboard (KPT-184) | 04a |
| L12 | Pengirim FCM (driver `fcm`) + driver `log` dan **mode polling** untuk uji lokal (§11, KPT-188) | 04a |
| L13 | Tawaran ambil sendiri + pesanan pengganti | 04b |
| L14 | Potong/kembalikan stok bila hitung stok menyala | 04b |
| L15 | Posisi pedagang di peta pembeli saat Sedang Diantar; geofence Mangkal dijeda selama mengantar (KPT-181) | 04b |
| L16 | Pengingat "Pesanan ini sudah selesai?" (KPT-180) | 04b |
| L17 | Tolak "Barangnya habis" + centang tandai Habis (KPT-183) | 04b |
| L18 | Alamat antar terakhir disimpan di HP (KPT-182) | 04b |

### 2.2 Di luar lingkup

| Item | Plan |
|---|---|
| Sanggah *Tidak Datang*, hitungan & blokir otomatis, blokir oleh pedagang, Laporkan Masalah, laporan pembeli | PLAN-07 (PLAN-04 hanya mencatat GAGAL + batas sanggah, C4-01) |
| Open PO, pesanan REQUEST | PLAN-05, PLAN-06 (kolom `order_type` disiapkan) |
| Laporan barang laris, omzet | PLAN-08 (data dari PLAN-04) |
| Cari pesanan lintas lapak + export | PLAN-08 (W16 di sini hanya daftar & saring dasar) |
| Admin mengubah status pesanan | Tidak di rilis 1 (KPT-184) |
| Pembayaran online, DP, komisi, voucher | Di luar lingkup (KPT-002, KPT-005) |
| Chat | Tidak (KPT-008) |
| Catatan per item ("tidak pedas"), varian/ukuran produk | Rilis 2 (cukup catatan pesanan, KPT-189) |
| Rating & ulasan | Rilis 2 |
| Kurir pihak ketiga | Di luar lingkup |

---

## 3. Aturan bisnis yang berlaku

### 3.1 Aturan dari USER_REQUIREMENTS & keputusan sebelumnya

| ID | Ringkas | Penerapan |
|---|---|---|
| BR-PSN-01 | Pesanan langsung hanya ke lapak BERJUALAN | AT4-03 |
| BR-PSN-02 | Respons 5 menit, lalu kedaluwarsa tanpa hukuman | AT4-20, J4-01 |
| BR-PSN-03, KPT-125 | *Diantar* hanya bila melayani antar + "Bisa antar sekarang" + dalam radius | AT4-11 |
| BR-PSN-04, KPT-006 | Ongkir tetap per pesanan, boleh Rp0 | AT4-12 |
| BR-PSN-05 | Pembeli batal hanya saat menunggu | AT4-24 |
| BR-PSN-06 | *Tidak Datang* aktif `tunggu_ambil_menit` setelah Siap Diambil; *Tidak Ditemui* saat Sedang Diantar + posisi | AT4-27 |
| BR-PSN-07 | Maks. 3 pesanan menunggu per pembeli | AT4-05 |
| BR-PSN-08 | Selesai langsung dari Sedang Disiapkan | AT4-26 |
| BR-PSN-09 | Salinan alamat, patokan, catatan, koordinat, jarak | AT4-13 |
| BR-PSN-10 | Tutup layar penuh tidak mengubah status | AT4-22 |
| BR-PSN-11, KPT-024/025 | Tawaran ambil sendiri, hanya LANGSUNG | AT4-30..35 |
| BR-STK-02/03 | Potong saat diterima, kembali saat batal/gagal; Habis tidak bisa dipesan langsung | AT4-04, AT4-50..53 |
| BR-AMN-01 | Hanya akun login OTP memesan | AT4-01 |
| BR-AMN-06, KPT-022 | Tingkat penyelesaian; "Pedagang baru" < 10 | AT4-63..66 |
| BR-AMN-08, KPT-002 | COD | AT4-15 |
| BR-AMN-09, NFR-08 | Riwayat status + posisi pedagang | AT4-70 |
| KPT-011 | Hanya pedagang menandai Selesai | AT4-26 |
| KPT-016 | Terima → otomatis Sedang Disiapkan | AT4-21 |
| KPT-097..101 | Antrian tunggal, layar penuh, kartu Diantar, tautan Batalkan kecil | §9 |
| KPT-122 | Lapak tersembunyi = tidak berjualan bagi pembeli | AT4-03 |
| KPT-127 | Angka stok tidak ditampilkan ke pembeli | AT4-52 |
| KPT-132 | Lokasi pembeli untuk cari dibulatkan | Tidak berlaku untuk **titik antar** (harus persis, AT4-13) |
| KPT-039 | Tenggat lewat cron tiap menit + antrian database | §8.1 |
| PLAN-01 AT-10 | Tenggat disimpan saat transaksi dibuat | AT4-20, 27, 31 |
| PLAN-01 AT-27 | Fitur plan berikutnya disembunyikan | AT4-80 |

### 3.2 Aturan turunan — pemesanan (O1)

| ID | Aturan | Paket |
|---|---|---|
| AT4-01 | **Siapa boleh memesan:** token scope `pembeli`, akun tidak dinonaktifkan. Tamu mengisi keranjang di HP; ketuk *Pesan* → lembar "Masuk dulu" (H02·S) → kembali ke H43 dengan keranjang utuh (BP-05 gerbang login). **Pembeli tidak bisa memesan di lapaknya sendiri** (pemilik akun = pemilik lapak) → 422 "Tidak bisa memesan di lapak sendiri." | 04a |
| AT4-02 | **Satu keranjang = satu lapak** (UR-PSN-01). Keranjang hanya di HP (tidak di server). Menambah produk lapak lain → dialog "Kosongkan keranjang {lapak A}?" [Kosongkan & tambah] [Batal]. Batas (konfigurasi teknis, KPT-186): maks. **20 jenis** produk, jumlah **1–99** per produk, total barang maks. **Rp1.000.000** | 04a |
| AT4-03 | **Lapak bisa dipesan** bila: TERVERIFIKASI, akun pemilik aktif (AT3-01), `selling_status = BERJUALAN` (bukan ISTIRAHAT), **dan presence `LIVE`** (AT3-02: tidak tersembunyi BR-LOK-02/08). Lapak yang tersembunyi diperlakukan seperti tidak berjualan (KPT-122, **KPT-175**). Tidak memenuhi → 409 `LAPAK_TIDAK_MENERIMA` "Pedagang sedang tidak menerima pesanan." + app menawarkan kembali ke Detail Lapak. (Tawaran Open PO di BP-05 E0 aktif setelah PLAN-05, AT-27) | 04a |
| AT4-04 | **Produk bisa dipesan** bila milik lapak itu, tidak dihapus, tidak disembunyikan Admin, `is_available = true`; bila hitung stok menyala: jumlah ≤ `stock_qty` (04b). Harga = harga katalog **saat dibuat** (disalin, AT2-07) | 04a/04b |
| AT4-05 | **Batas menunggu:** jumlah pesanan pembeli berstatus MENUNGGU_KONFIRMASI (semua lapak) < `pesanan.maks_menunggu_per_pembeli` (3). Pesanan pengganti tidak menambah hitungan (menggantikan asalnya yang sudah DITOLAK, BR-PSN-11e). Lebih → 409 `BATAS_PESANAN_MENUNGGU` "Anda masih punya 3 pesanan menunggu jawaban. Tunggu jawabannya dulu." | 04a |
| AT4-06 | **Pemeriksaan blokir** (global & oleh pedagang, BR-AMN-03/04) dipanggil di O1 lewat antarmuka C4-03; di PLAN-04 selalu "tidak diblokir", diisi PLAN-07 | 04a |
| AT4-07 | **Ringkasan dulu, kirim kemudian.** App memanggil **E60 pratinjau** setiap membuka H43 / mengubah cara terima atau titik antar; server menghitung ulang semua syarat + total. E61 membawa `expected_total`; bila harga, ketersediaan, atau ongkir berubah sejak pratinjau → 422 `BARANG_BERUBAH` + ringkasan terbaru (pembeli menekan Kirim lagi). Tidak ada harga yang berubah diam-diam | 04a |
| AT4-08 | **Idempoten (NFR-04):** E61 wajib `client_request_id` (UUID dibuat app per ringkasan). Permintaan ulang dengan id sama dari pembeli sama → 200 pesanan yang sudah dibuat (tanpa pesanan ganda, tanpa push ganda) | 04a |
| AT4-09 | **Batas laju** E61: 60/menit per token (umum) + **20 pesanan per jam per pembeli** (konfigurasi teknis) → 429 | 04a |

### 3.3 Aturan turunan — cara terima, alamat, ongkir, pembayaran

| ID | Aturan | Paket |
|---|---|---|
| AT4-10 | **Ambil sendiri** selalu tersedia bila AT4-03 terpenuhi. Pesanan menyimpan `pickup_distance_m` (jarak pembeli → posisi lapak saat pesan, dari lokasi HP bila diizinkan) untuk kartu "Ambil sendiri · 180 m"; kosong bila lokasi HP tidak ada | 04a |
| AT4-11 | ***Diantar*** **tampil dan diterima** hanya bila `delivery_enabled` **dan** `delivery_available_now` **dan** `selling_status = BERJUALAN` **dan** jarak titik antar ke posisi lapak saat ini (Keliling: posisi live terakhir; Mangkal: koordinat tempat) ≤ `delivery_radius_km` (null → `pesanan.radius_antar_default_km`). Jarak dihitung haversine di server dengan **titik antar persis**. E60 mengembalikan `delivery.available` + alasan; app **tidak menampilkan** pilihan Diantar bila tidak tersedia (BR-PSN-03), dan bila titik antar yang dipilih di luar radius menampilkan "Titik ini di luar jangkauan antar ({x} km). Pilih Ambil sendiri atau titik lain." Lolos pratinjau tetapi gagal saat kirim → 422 `ANTAR_TIDAK_TERSEDIA` | 04a |
| AT4-12 | **Ongkir** = `delivery_fee` lapak **saat dibuat** (disalin), hanya untuk ANTAR; Ambil = Rp0. Total = Σ (harga × jumlah) + ongkir | 04a |
| AT4-13 | **Titik antar** (UR-PSN-03, BR-PSN-09): pin di peta (awal = lokasi HP), **alamat** wajib 5–200 huruf (terisi dari geocoder HP, boleh diubah), **patokan** opsional ≤ 100, **catatan antar** opsional ≤ 200. Semua + koordinat + `delivery_distance_m` **disalin ke pesanan**; hanya terlihat pedagang pesanan itu & Admin (NFR-06). Koordinat titik antar **tidak dibulatkan** | 04a |
| AT4-14 | **Alamat terakhir** (KPT-182): setelah pesanan Diantar terkirim, app menyimpan alamat + patokan + pin terakhir **hanya di HP** dan menawarkannya di checkout berikutnya ("Pakai alamat terakhir"). Tanpa tabel alamat di server di rilis 1 | 04b |
| AT4-15 | **Pembayaran tunai/transfer langsung saat serah terima (COD)**; `payment_method = COD` satu-satunya nilai. Ringkasan menulis "Bayar ke pedagang saat barang diterima". Tidak ada pembayaran online (KPT-002) | 04a |
| AT4-16 | **Catatan pesanan** (KPT-189): satu isian opsional ≤ 200 huruf untuk pedagang ("Sambal dipisah"), untuk Ambil maupun Antar; tampil di layar penuh & kartu (1 baris) | 04a |

### 3.4 Aturan turunan — respons & pengerjaan pedagang

| ID | Aturan | Paket |
|---|---|---|
| AT4-20 | **Tenggat respons** `response_deadline_at = created_at + pesanan.batas_respons_menit` **disimpan** (AT-10). J4-01 tiap menit memindahkan yang lewat ke KEDALUWARSA (O9). **Pemeriksaan malas:** setiap baca/tulis pesanan yang `now ≥ response_deadline_at` dan masih MENUNGGU diperlakukan KEDALUWARSA saat itu juga (transisi dijalankan dalam transaksi yang sama), sehingga Terima setelah tenggat → 409 `PESANAN_KEDALUWARSA` "Waktu menjawab sudah habis." walau job belum jalan. Kedaluwarsa tidak memengaruhi tingkat penyelesaian (BR-PSN-02) | 04a |
| AT4-21 | **Terima (O5)** satu ketukan, tanpa dialog. → DIPROSES ("Sedang Disiapkan"), `accepted_at`, potong stok bila hitung stok (AT4-50). Boleh juga saat pedagang ISTIRAHAT/OFFLINE selama tenggat belum lewat (**KPT-176**; STATUS_FLOW v1.5 catatan O5) | 04a |
| AT4-22 | **Layar penuh ditutup X** (BR-PSN-10): tidak mengubah status; bunyi berhenti; hitung mundur tetap; kartu tetap di antrian. App memanggil E76 `seen` saat layar penuh/kartu pertama kali tampil (bukti "sudah dilihat", menghentikan dering di HP lain pedagang yang sama) | 04a |
| AT4-23 | **Tolak (O7):** lembar alasan satu ketukan dari grup `PESANAN_TOLAK` (E16, `applies_to` disaring: `TIDAK_BISA_ANTAR` hanya untuk ANTAR). Tanpa isian teks. Tidak memengaruhi tingkat penyelesaian | 04a |
| AT4-24 | **Batal oleh pembeli (O8)** hanya saat MENUNGGU; satu dialog konfirmasi, tanpa alasan wajib. Setelah diterima, halaman pesanan pembeli menampilkan "Pesanan sudah diterima pedagang. Untuk membatalkan, hubungi pedagang." + tombol Telepon/WA (BR-PSN-05). Batal bersamaan dengan Terima: yang tercatat lebih dulu menang; yang kalah mendapat 409 `TRANSISI_TIDAK_SAH` + status terbaru | 04a |
| AT4-25 | **Siap Diambil (O13)** hanya AMBIL; **Antar Sekarang (O14)** hanya ANTAR. Tombol yang tampil hanya yang sesuai metode (`next_actions`) | 04a |
| AT4-26 | **Selesai (O15)** dari DIPROSES / SIAP_DIAMBIL / SEDANG_DIANTAR, satu ketukan tanpa dialog (BR-PSN-08). Hanya pedagang (KPT-011). Tombol *Batal* (undo) 5 detik di app sebelum perintah dikirim, karena Selesai tidak bisa dibalik | 04a |
| AT4-27 | ***Tidak Datang*** **(O16, AMBIL)** aktif bila `now ≥ no_show_allowed_at` (= `ready_at + pesanan.tunggu_ambil_menit`, disimpan saat O13); sebelumnya tombol tampil abu-abu "Bisa ditekan pukul {HH.mm}" dan API 409 `BELUM_WAKTUNYA`. ***Tidak Ditemui*** **(O16, ANTAR)** aktif sejak SEDANG_DIANTAR. Keduanya satu dialog konfirmasi ("Pembeli tidak datang? Pesanan akan ditandai gagal."), mengirim posisi HP; posisi tidak ada (GPS mati) **tetap boleh** dan ditandai "tanpa posisi" untuk Admin (PR-05). Efek: GAGAL, kembalikan stok (04b), `no_show_dispute_until = now + amn.batas_sanggah_jam` (C4-01) | 04a |
| AT4-28 | **Batalkan pesanan oleh pedagang (O12)** dari **DIPROSES, SIAP_DIAMBIL, atau SEDANG_DIANTAR** (**KPT-178**, STATUS_FLOW v1.5 — perluasan transisi, bukan status baru; mis. pembeli menelepon minta batal setelah pesanan disiapkan / dalam perjalanan): tautan kecil "Batalkan pesanan" di kartu/detail ketiga status itu → lembar alasan grup `PESANAN_BATAL` (§5.3) satu ketukan. `PERMINTAAN_PEMBELI` ("Pembeli minta batal") tidak menurunkan tingkat penyelesaian; alasan lain menurunkan. Efek sama dari ketiga status: kembalikan stok (04b), hapus posisi antar bila ada (AT4-40), push ke pembeli | 04a |
| AT4-29 | **Transisi sah & idempoten:** semua perintah pedagang lewat E73 `action`; hanya aksi di `next_actions` yang diterima, selain itu 409 `TRANSISI_TIDAK_SAH` + pesanan terbaru. Aksi yang tujuan-nya sudah tercapai (ketuk ganda, aksi diulang otomatis) → 200 keadaan sekarang (NFR-04). Kunci baris (`SELECT … FOR UPDATE`) per pesanan | 04a |

### 3.5 Aturan turunan — tawaran ambil sendiri [04b]

| ID | Aturan |
|---|---|
| AT4-30 | Hanya pesanan LANGSUNG + ANTAR yang ditolak `TIDAK_BISA_ANTAR` (T13, KPT-025). Pesanan asal tetap DITOLAK; `pickup_offer_expires_at = rejected_at + pesanan.tawaran_ambil_menit` disimpan (AT-10) |
| AT4-31 | **Tawaran berlaku** bila `now < pickup_offer_expires_at` **dan** lapak masih memenuhi AT4-03 (BERJUALAN & LIVE) **dan** belum ditolak pembeli **dan** belum punya pengganti. Dihitung saat dibaca; **tanpa job**, tanpa push saat gugur (pembeli yang mengetuk setelah gugur mendapat "Tawaran sudah berakhir" — BP-05 E3) |
| AT4-32 | **Ambil Sendiri (E65)**: membuat pesanan baru lewat O1 (barang & jumlah sama, AMBIL, ongkir 0, catatan sama, `replaces_order_id`), semua syarat O1 diperiksa ulang kecuali AT4-05 (tidak menambah hitungan). Semua tersedia & harga sama → langsung terkirim (1 ketukan); ada yang habis/berubah harga → 422 `BARANG_BERUBAH` + ringkasan terbaru (barang habis dibuang, harga baru) → pembeli membuka H43 dan menekan Kirim |
| AT4-33 | Satu pesanan asal maks. satu pengganti (indeks unik `replaces_order_id`); E65 diulang → 200 pesanan pengganti yang sama (idempoten) |
| AT4-34 | **Tidak jadi (E66)** mengisi `pickup_offer_declined_at`, tanpa perubahan status, tanpa push ke pedagang |
| AT4-35 | Pesanan pengganti tampil di pedagang sebagai pesanan baru biasa (layar penuh) dengan keterangan "Pengganti pesanan diantar tadi"; tidak masuk hitungan penyelesaian secara khusus (dihitung seperti pesanan biasa bila diterima) |

### 3.6 Aturan turunan — posisi saat diantar [04b]

| ID | Aturan |
|---|---|
| AT4-40 | Saat SEDANG_DIANTAR, app Pedagang mengirim posisi lewat **E74** tiap `lokasi.interval_kirim_detik` (atau ≥ `lokasi.jarak_kirim_meter`), memakai foreground service `kl_sesi` yang sama (teks "Sedang mengantar pesanan"). Hanya titik terakhir disimpan (`tbr_order_courier_positions`, satu baris per pesanan), dihapus saat pesanan final. Tanpa riwayat jejak (NFR-06) |
| AT4-41 | Pembeli pemilik pesanan melihat posisi itu di H46 (polling 15 dtk saat layar terbuka, AT4-72); titik > 5 menit tidak ditampilkan ("Posisi pedagang belum tersedia"), tanpa penanda usang (R3) |
| AT4-42 | **Mode Mangkal saat mengantar (KPT-181):** selama ada pesanan SEDANG_DIANTAR, geofence keluar **tidak** memicu "Anda pindah tempat?" dan tidak mengisi `left_spot_at`; pin lapak tetap di tempat mangkal bagi pembeli lain. Setelah pesanan antar terakhir final, pemeriksaan geofence normal dilanjutkan setelah jeda 10 menit (konfigurasi teknis) agar pedagang sempat kembali. E24 menolak `GEOFENCE_KELUAR` selama jeda itu tanpa error (`accepted: false`) |

### 3.7 Aturan turunan — stok [04b] (fitur pertama yang dipotong, KPT-013)

| ID | Aturan |
|---|---|
| AT4-50 | **Potong saat O5** untuk produk `track_stock = true`: dalam satu transaksi dengan kunci baris produk; stok kurang dari jumlah → 409 `STOK_TIDAK_CUKUP` "Stok {produk} tinggal {n}. Tolak dengan alasan Barangnya habis, atau ubah stok dulu." (pedagang melihat angka, KPT-127 hanya membatasi pembeli). Stok menjadi 0 → produk otomatis Habis (AT2-06). `stock_deducted = true` di baris item |
| AT4-51 | **Kembalikan** saat O12 dan O16 untuk item `stock_deducted`; stok > 0 lagi → Tersedia otomatis **hanya bila** produk Habis karena stok 0 (bukan digeser Habis manual) — kl-db menambah penanda `auto_unavailable_at` atau setara pada produk |
| AT4-52 | Pembeli tidak pernah melihat angka stok. Pesan melebihi stok (pratinjau/kirim) → 422 `errors.items` "Jumlah {produk} melebihi yang tersedia. Kurangi jumlahnya." tanpa angka |
| AT4-53 | Pesanan yang tidak diterima (DITOLAK, DIBATALKAN O8, KEDALUWARSA) tidak pernah menyentuh stok |
| AT4-54 | **Tolak "Barangnya habis" (KPT-183):** lembar tolak menampilkan daftar produk pesanan dengan centang "Tandai Habis juga" (default tercentang semua); satu ketukan Tolak menjalankan O7 + E43 untuk produk tercentang |

### 3.8 Aturan turunan — rekam jejak & tingkat penyelesaian

| ID | Aturan |
|---|---|
| AT4-60 | **Rekam jejak pembeli** (UR-AMN-01) tampil di layar penuh, kartu antrian, dan detail: **nama** pembeli, "Pembeli baru" bila belum punya pesanan SELESAI, selain itu "{n} pesanan selesai"; "{m}× tidak datang" (tanda berlaku 30 hari; di PLAN-04 = GAGAL yang sudah lewat `no_show_dispute_until`, PLAN-07 menyempurnakan lewat C4-02); "Sudah {k}× belanja di lapak Anda" bila k ≥ 1; "Bergabung {bulan tahun}" |
| AT4-61 | Rekam jejak **disalin** ke pesanan saat dibuat (`buyer_record` jsonb) sebagai bukti BR-AMN-09; layar pedagang memakai salinan itu (tidak berubah selama pesanan berjalan) |
| AT4-62 | **Privasi (NFR-06, KPT-179):** nomor HP lawan transaksi hanya keluar di detail pesanan **aktif** (MENUNGGU_KONFIRMASI, DIPROSES, SIAP_DIAMBIL, SEDANG_DIANTAR) sebagai `contact` (telepon + tautan WA "Halo, saya {nama} soal pesanan {kode} di KAKI LIMA."). Setelah final `contact = null`. Kontak di pesanan aktif **selalu ada** walau `show_contact = false` (BR-AKN-03) |
| AT4-63 | **Tingkat penyelesaian** (BR-AMN-06, **KPT-177**): pembilang = pesanan **diterima** (O5) yang berakhir SELESAI; penyebut = pesanan diterima yang sudah **final** dalam 30 hari terakhir (menurut waktu final, zona lapak), **tidak termasuk**: (a) DIBATALKAN O12 alasan `PERMINTAAN_PEMBELI`; (b) GAGAL karena pembeli tidak datang, **kecuali** tandanya dihapus Admin setelah sanggah (PLAN-07) — saat itu dihitung sebagai kegagalan pedagang. Pesanan yang masih berjalan tidak dihitung. DITOLAK, KEDALUWARSA, DIBATALKAN O8 tidak pernah dihitung |
| AT4-64 | **Ambang tampil:** jumlah pesanan diterima **sepanjang waktu** < `amn.tampil_penyelesaian_min_pesanan` → "Pedagang baru". Bila penyebut 30 hari < ambang tetapi total sudah cukup → persen dari **ambang-terakhir** pesanan diterima yang final (BR-AMN-06 kalimat terakhir). Persen dibulatkan ke bawah ke bilangan bulat |
| AT4-65 | **Penyimpanan (C3-06):** kolom ringkasan di `tbm_seller_profiles` (§5.2) diperbarui dalam transaksi setiap pesanan final + J4-03 harian (jendela 30 hari bergeser). E30/E31 membaca kolom itu (tanpa menghitung dari pesanan per permintaan) |
| AT4-66 | E30/E31 `completion` kini terisi: `{is_new:false, percent:95, orders:40, label:"95% pesanan selesai"}`; `orders` = penyebut yang dipakai. Perubahan perilaku, bukan bentuk (spec 0.4.0 field sudah ada) |

### 3.9 Aturan turunan — teknis lintas bagian

| ID | Aturan |
|---|---|
| AT4-70 | **Riwayat status** (NFR-08, BR-AMN-09): setiap transisi menulis `tbh_order_status_histories` (dari, ke, kode transisi O1..O16, pelaku PEMBELI/PEDAGANG/SISTEM, alasan, posisi pedagang + akurasi bila pelaku pedagang dan HP mengirimnya, waktu). Append-only. E73 menerima `lat/lng/accuracy_m` opsional di semua aksi; app Pedagang selalu mengirim bila izin lokasi ada |
| AT4-71 | **Zona waktu:** objek pesanan memakai offset **zona lapak** + `timezone`/`timezone_label`; app Pembeli menampilkan label zona bila beda dengan HP (BR-WKT-04). Pengelompokan "Hari ini / Kemarin" di riwayat pedagang = hari zona lapak; di pembeli = zona HP |
| AT4-72 | **Real-time** (UR-PSN-07): sumber kebenaran = REST. Push (FCM) saat app di latar. Saat layar terbuka: **polling** — pedagang E70 tiap 10 dtk selama Beranda terbuka & sesi aktif atau ada pesanan aktif; pembeli E63 tiap 10 dtk selama H44/H46 terbuka dan pesanan belum final. Reverb tidak wajib di rilis 1 (pola KPT-129); bila U89 lulus, siaran `order.updated` hanya mempercepat (KPT-040) |
| AT4-73 | **Kode pesanan** pendek untuk telepon/Admin, mis. `KL-7F3K2A` (6 karakter acak, tanpa huruf mirip 0/O/1/I), unik; id angka tetap dipakai di API |
| AT4-74 | **Nonaktif:** pedagang dinonaktifkan (V6) atau akun dinonaktifkan (AT-08) saat ada pesanan — pesanan aktif tetap bisa diselesaikan (BR-AKN-02); pesanan MENUNGGU dibiarkan sampai dijawab/kedaluwarsa. Akun pembeli dinonaktifkan: pesanannya tetap berjalan di sisi pedagang; `contact` pembeli tetap ada selama aktif |
| AT4-75 | **Berhenti Jualan dengan pesanan aktif** (BP-03 Y7): ketuk Berhenti → bila E21 `orders.active_count > 0`, lembar H58 "Masih ada {n} pesanan belum selesai" [Lihat pesanan] [Tetap Berhenti]; tanpa pesanan aktif tetap 1 ketukan tanpa dialog (KPT-162). Berhenti tidak mengubah pesanan apa pun |
| AT4-76 | **Pengingat "Pesanan ini sudah selesai?"** (KPT-180, 04b): pesanan LANGSUNG masih DIPROSES/SIAP_DIAMBIL/SEDANG_DIANTAR `pesanan.tanya_selesai_menit` setelah `accepted_at` → push `PESANAN_TANYA_SELESAI` [Sudah Selesai] [Tidak Datang] (Tidak Datang hanya bila AT4-27 terpenuhi). Sekali per pesanan. Tanpa perubahan status otomatis (Q12, PR-05; pola BR-PO-09) |
| AT4-80 | **AT-27:** tombol Open PO, request barang, Laporkan Masalah, sanggah, dan Blokir pembeli **tidak ditampilkan** sampai plan pemiliknya selesai |

### 3.10 Angka yang dipakai

| Parameter | Nilai awal | Dipakai | Dibaca |
|---|---|---|---|
| `pesanan.batas_respons_menit` | 5 | AT4-20 | Saat O1, disimpan |
| `pesanan.tunggu_ambil_menit` | 30 | AT4-27 | Saat O13, disimpan |
| `pesanan.maks_menunggu_per_pembeli` | 3 | AT4-05 | Saat O1 |
| `pesanan.tawaran_ambil_menit` | 15 | AT4-30 | Saat O7, disimpan |
| `pesanan.radius_antar_default_km` | 2 | AT4-11 | Saat pratinjau/O1 |
| `amn.tampil_penyelesaian_min_pesanan` | 10 | AT4-64 | Saat hitung |
| `amn.batas_sanggah_jam` | 24 | AT4-27 (simpan batas sanggah) | Saat O16, disimpan |
| **`pesanan.tanya_selesai_menit`** *(baru, KPT-180 — parameter ke-40)* | 120 (30–360, step 30) | AT4-76 | Saat O5, disimpan sebagai `finish_prompt_at` |

Konfigurasi teknis (`.env`, bukan W09): maks. 20 jenis / jumlah 99 / total Rp1.000.000 (KPT-186), 20 pesanan per jam per pembeli, polling 10 dtk, jeda geofence setelah antar 10 mnt, undo Selesai 5 dtk (app), retensi alamat & posisi 90 hari (KPT-187).

---

## 4. Alur proses & status

### 4.1 Status — tidak ada status baru

PLAN-04 memakai STATUS_FLOW §1 (v1.5) untuk `order_type = LANGSUNG`: transisi **O1, O5, O7, O8, O9, O12, O13, O14, O15, O16**; O12 kini juga dari SIAP_DIAMBIL / SEDANG_DIANTAR (KPT-178). Yang ditambah plan ini hanya **atribut** (bukan status): `response_deadline_at`, `no_show_allowed_at`, `no_show_dispute_until`, `pickup_offer_expires_at`, `pickup_offer_declined_at`, `replaces_order_id`/`replaced_by_order_id` (sudah disebut STATUS_FLOW §1 catatan v1.3), `finish_prompt_at`, `seen_by_seller_at`. Label & warna: STATUS_FLOW §6.

```mermaid
stateDiagram-v2
    [*] --> MENUNGGU_KONFIRMASI : O1 Pembeli kirim (juga pesanan pengganti)
    MENUNGGU_KONFIRMASI --> DIPROSES : O5 Terima
    MENUNGGU_KONFIRMASI --> DITOLAK : O7 Tolak + alasan
    MENUNGGU_KONFIRMASI --> DIBATALKAN : O8 Pembeli batal
    MENUNGGU_KONFIRMASI --> KEDALUWARSA : O9 tenggat 5 menit
    DIPROSES --> SIAP_DIAMBIL : O13 Siap Diambil (AMBIL)
    DIPROSES --> SEDANG_DIANTAR : O14 Antar Sekarang (ANTAR)
    DIPROSES --> SELESAI : O15 langsung Selesai
    DIPROSES --> DIBATALKAN : O12 Batalkan + alasan
    SIAP_DIAMBIL --> DIBATALKAN : O12 (KPT-178)
    SEDANG_DIANTAR --> DIBATALKAN : O12 (KPT-178)
    SIAP_DIAMBIL --> SELESAI : O15
    SEDANG_DIANTAR --> SELESAI : O15
    SIAP_DIAMBIL --> GAGAL : O16 Tidak Datang (setelah 30 menit)
    SEDANG_DIANTAR --> GAGAL : O16 Tidak Ditemui (+ posisi)
```

| # | Pemicu PLAN-04 | `action` / endpoint | Efek tambahan plan ini |
|---|---|---|---|
| O1 | Pembeli | E61; E65 (pengganti) | `response_deadline_at`, salinan item/alamat/ongkir/rekam jejak, push mendesak |
| O5 | Pedagang | E73 `ACCEPT` | `accepted_at`, potong stok, `finish_prompt_at`, push pembeli |
| O7 | Pedagang | E73 `REJECT` + `reason_code` (+ `mark_unavailable_product_ids`) | Tawaran (AT4-30), tandai Habis (AT4-54) |
| O8 | Pembeli | E64 | Data-message penutup dering ke pedagang (§8) |
| O9 | Sistem | J4-01 / pemeriksaan malas | Push ke pembeli & kotak notifikasi pedagang |
| O12 | Pedagang | E73 `CANCEL` + `reason_code` (dari DIPROSES / SIAP_DIAMBIL / SEDANG_DIANTAR) | Kembalikan stok; hapus posisi antar bila ada |
| O13 | Pedagang | E73 `READY` | `ready_at`, `no_show_allowed_at` |
| O14 | Pedagang | E73 `DELIVER` | Mulai kirim posisi E74 (04b), jeda geofence |
| O15 | Pedagang | E73 `COMPLETE` | Hapus posisi antar; perbarui penyelesaian |
| O16 | Pedagang | E73 `NO_SHOW` | `no_show_dispute_until`; kembalikan stok |

### 4.2 Hal yang menyentuh STATUS_FLOW — **diputuskan, diterapkan di STATUS_FLOW v1.5**

Tidak ada status baru. Empat butir di bawah mengubah/menjelaskan **tafsiran** STATUS_FLOW §1; semuanya sudah diputuskan (2027-01-02) dan ditulis di [STATUS_FLOW v1.5](../bpmn/STATUS_FLOW.md).

| # | Keputusan | KPT | Diterapkan di STATUS_FLOW v1.5 |
|---|---|---|---|
| SF4-1 | O5 boleh saat pedagang ISTIRAHAT/OFFLINE selama tenggat belum lewat (syarat O5 memang tidak menyebut BERJUALAN); Istirahat/Berhenti hanya menahan pesanan **baru** | KPT-176 | Catatan O5, S2, S4 |
| SF4-2 | O12 diperluas ke **SIAP_DIAMBIL** dan **SEDANG_DIANTAR** (pembeli menelepon minta batal setelah disiapkan/dalam perjalanan), agar pembeli yang jujur memberi tahu tidak ditandai *Tidak Datang*. Perluasan transisi, bukan status baru | KPT-178 | Diagram §1 + baris O12 "DIPROSES / SIAP_DIAMBIL / SEDANG_DIANTAR" |
| SF4-3 | Efek O16 pada tingkat penyelesaian: GAGAL karena pembeli tidak datang tidak dihitung, kecuali tandanya dihapus Admin | KPT-177 | Catatan O16; BR-AMN-06 di USER_REQUIREMENTS |
| SF4-4 | O9 dijalankan juga oleh pemeriksaan malas (bukan hanya timer) | — (teknis, AT4-20) | Catatan O9 |

### 4.3 Pemesanan (pembeli → pedagang)

```mermaid
sequenceDiagram
    participant P as App Pembeli
    participant S as API /api/v1
    participant DB as PostgreSQL
    participant Q as Antrian (DB) + FCM
    participant D as App Pedagang
    P->>P: keranjang lokal (tamu boleh)
    P->>P: Pesan → gerbang login bila tamu → kembali ke ringkasan
    P->>S: E60 POST /orders/preview {seller_id, items, method, delivery?}
    S->>DB: AT4-03/04/05/11, hitung total, ongkir
    S-->>P: ringkasan + delivery.available + expected_total
    P->>S: E61 POST /orders {..., client_request_id, expected_total}
    S->>DB: ulang semua syarat, kunci, buat pesanan + item + riwayat O1
    S->>Q: job push mendesak PESANAN_BARU (ttl = sisa tenggat)
    S-->>P: 201 pesanan MENUNGGU_KONFIRMASI + deadline
    Q-->>D: FCM data-only prioritas tinggi
    D->>D: notifikasi kl_pesanan_baru + full-screen intent + bunyi berulang
    D->>S: E76 seen (hentikan dering di HP lain)
    D->>S: E73 ACCEPT / REJECT
    S->>Q: push ke pembeli (kl_umum)
    loop H44 terbuka
        P->>S: E63 GET /orders/{id} tiap 10 dtk
    end
```

### 4.4 Serah terima (SP-01)

SP-01 berlaku dengan catatan PLAN-04: pengingat "Sudah selesai?" SP-01 (TMQ) untuk Open PO; untuk pesanan langsung dipakai AT4-76 (KPT-180). Pedagang boleh **Batalkan pesanan** dari Siap Diambil / Sedang Diantar (O12, KPT-178). Sanggah (C2 → BP-10) aktif di PLAN-07; sebelum itu notifikasi *Tidak Datang* tanpa tombol sanggah (AT-27).

### 4.5 BPMN

BP-05 v1.3 dan SP-01 tetap berlaku; alur utama tidak berubah. Catatan keputusan **sudah ditambahkan (2027-01-02)**: ke [BP-05](../bpmn/BP-05-pesanan-langsung.md) — lapak tersembunyi = tidak bisa dipesan (KPT-175), pratinjau sebelum kirim + `BARANG_BERUBAH` (AT4-07), Terima saat Istirahat/Berhenti (KPT-176), tolak "Barangnya habis" + tandai Habis (KPT-183), pengingat "Sudah selesai?" (KPT-180), Batalkan dari Siap Diambil / Sedang Diantar (KPT-178); ke [SP-01](../bpmn/SP-01-serah-terima.md) — O12 dari SIAP_DIAMBIL/SEDANG_DIANTAR (KPT-178) dan pengingat AT4-76; ke [BP-03](../bpmn/BP-03-sesi-berjualan.md) — H58 (AT4-75) dan jeda geofence saat mengantar (AT4-42, KPT-181).

---

## 5. Model data (usulan untuk kl-db)

Bukan migration. Tipe mengikuti PLAN-01 §5.0 / KPT-052: `timestamptz` UTC, uang `numeric(12,0)`, koordinat `numeric(10,7)`, enum = `varchar` + CHECK. Tanpa PostGIS, tanpa superuser. Nama tabel mengikuti ROADMAP §1.5.

### 5.1 Tabel baru

**`tbr_orders`** — satu baris per pesanan (dipakai juga PLAN-05/06)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| code | varchar(12) unik | AT4-73 |
| order_type | varchar(10) | CHECK `LANGSUNG`,`OPEN_PO`,`REQUEST`; PLAN-04 hanya `LANGSUNG` |
| method | varchar(10) | CHECK `AMBIL`,`ANTAR` |
| status | varchar(20) | CHECK 10 status STATUS_FLOW §1 (semua, agar PLAN-05/06 tidak mengubah CHECK) |
| buyer_user_id | bigint FK `tbm_users` | |
| seller_profile_id | bigint FK `tbm_seller_profiles` | |
| selling_session_id | bigint null FK `tbr_selling_sessions` | sesi saat dipesan (bukti, PLAN-07) |
| client_request_id | uuid | unik bersama `buyer_user_id` (AT4-08) |
| items_total, delivery_fee, grand_total | numeric(12,0) | CHECK ≥ 0; `grand_total = items_total + delivery_fee` |
| payment_method | varchar(10) default `COD` | CHECK `COD` |
| buyer_note | varchar(200) null | AT4-16 |
| delivery_address | varchar(200) null | wajib bila ANTAR (CHECK) |
| delivery_landmark | varchar(100) null | |
| delivery_note | varchar(200) null | |
| delivery_lat, delivery_lng | numeric(10,7) null | wajib bila ANTAR |
| delivery_distance_m | integer null | |
| pickup_distance_m | integer null | AT4-10 |
| seller_lat, seller_lng | numeric(10,7) null | posisi lapak saat dipesan (bukti) |
| timezone | varchar(32) | zona lapak saat dibuat |
| buyer_record | jsonb | salinan rekam jejak AT4-61 |
| response_deadline_at | timestamptz | AT4-20 |
| seen_by_seller_at | timestamptz null | AT4-22 |
| accepted_at, ready_at, delivering_at, finished_at | timestamptz null | `finished_at` = waktu masuk status final |
| no_show_allowed_at | timestamptz null | AT4-27 |
| no_show_dispute_until | timestamptz null | C4-01 (dipakai PLAN-07) |
| finish_prompt_at, finish_prompted_at | timestamptz null | AT4-76 |
| reject_reason_code | varchar(40) null | grup `PESANAN_TOLAK` |
| cancel_reason_code | varchar(40) null | grup `PESANAN_BATAL` (O12) |
| cancelled_by_type | varchar(10) null | CHECK `PEMBELI`,`PEDAGANG` |
| replaces_order_id | bigint null FK `tbr_orders` | **unik** bila tidak null (AT4-33) |
| replaced_by_order_id | bigint null FK `tbr_orders` | salinan untuk baca cepat (STATUS_FLOW §1) |
| pickup_offer_expires_at, pickup_offer_declined_at | timestamptz null | AT4-30/34 |
| counts_for_completion | boolean null | diisi saat final menurut AT4-63; diubah PLAN-07 saat tanda dihapus |
| created_at, updated_at | timestamptz | |

Index: unik `(buyer_user_id, client_request_id)`; unik parsial `(replaces_order_id) WHERE replaces_order_id IS NOT NULL`; parsial `(seller_profile_id, status) WHERE status IN ('MENUNGGU_KONFIRMASI','DIPROSES','SIAP_DIAMBIL','SEDANG_DIANTAR','TERJADWAL')` (antrian E70); parsial `(response_deadline_at) WHERE status = 'MENUNGGU_KONFIRMASI'` (J4-01); `(buyer_user_id, created_at DESC)` (E62); `(seller_profile_id, finished_at)` (penyelesaian, riwayat); parsial `(buyer_user_id) WHERE status = 'MENUNGGU_KONFIRMASI'` (AT4-05); parsial `(finish_prompt_at) WHERE finish_prompted_at IS NULL` (J4-02).

**`tbr_order_items`**

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| order_id | bigint FK | |
| product_id | bigint null FK `tbm_products` | null untuk item request (PLAN-06); produk dihapus lunak tetap bisa dirujuk |
| item_kind | varchar(10) default `KATALOG` | CHECK `KATALOG`,`REQUEST` |
| product_name | varchar(60) | salinan |
| unit | varchar(20) null | salinan |
| unit_price | numeric(12,0) | salinan, CHECK ≥ 0 |
| quantity | smallint | CHECK 1–99 |
| line_total | numeric(12,0) | |
| stock_deducted | boolean default false | AT4-50/51 |
| sort_order | smallint | |

Index `(order_id)`; `(product_id)` untuk barang laris PLAN-08.

**`tbh_order_status_histories`** (append-only, AT4-70)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| order_id | bigint FK | |
| transition | varchar(4) | `O1`..`O16` |
| from_status | varchar(20) null | |
| to_status | varchar(20) | |
| actor_type | varchar(10) | CHECK `PEMBELI`,`PEDAGANG`,`SISTEM`,`ADMIN` (`ADMIN` disiapkan untuk PLAN-07, tanpa transisi Admin di PLAN-04) |
| actor_id | bigint null | |
| reason_code | varchar(40) null | |
| lat, lng | numeric(10,7) null | posisi pedagang (BR-AMN-09) |
| accuracy_m | smallint null | |
| created_at | timestamptz | |

Index `(order_id, created_at)`.

**`tbr_order_courier_positions`** [04b] — satu baris per pesanan SEDANG_DIANTAR: `order_id` PK FK, `lat`, `lng` numeric(10,7), `accuracy_m`, `recorded_at`, `updated_at`; dihapus saat final (AT4-40). Tanpa index lain, `fillfactor` ± 70 (pola `tbr_seller_live_positions`).

### 5.2 Kolom baru di tabel yang ada

| Tabel | Kolom | Catatan |
|---|---|---|
| `tbm_seller_profiles` | `completion_accepted_total` integer default 0, `completion_window_final` integer default 0, `completion_window_done` integer default 0, `completion_percent` smallint null, `completion_computed_at` timestamptz null | AT4-63..65, C3-06 |
| `tbm_products` | `auto_unavailable_at` timestamptz null | AT4-51 (Habis karena stok 0) [04b] |

### 5.3 Data master

Seed `tbm_reason_options` grup baru **`PESANAN_BATAL`** (pedagang, O12; label final, KPT-185): `PERMINTAAN_PEMBELI` "Pembeli minta batal" (tidak menurunkan penyelesaian), `BAHAN_HABIS` "Bahan/barang habis", `TIDAK_SEMPAT` "Tidak sempat membuat", `TIDAK_BISA_ANTAR` "Tidak bisa mengantar" (`applies_to = ANTAR`), `LAINNYA` "Lainnya". Grup `PESANAN_TOLAK` yang sudah ada dikonfirmasi apa adanya (PLAN-01 §6.4 → final, KPT-185).

**Parameter baru (KPT-180):** `pesanan.tanya_selesai_menit` INT menit, awal 120, 30–360 step 30, tidak publik → total 40 parameter; `params.rs` CATALOG + seed + label W09 ("Tanya pedagang apakah pesanan sudah selesai setelah … menit").

### 5.4 Relasi

```mermaid
erDiagram
    tbm_users ||--o{ tbr_orders : "pembeli"
    tbm_seller_profiles ||--o{ tbr_orders : "lapak"
    tbr_selling_sessions |o--o{ tbr_orders : "sesi saat dipesan"
    tbr_orders ||--|{ tbr_order_items : "isi"
    tbm_products |o--o{ tbr_order_items : "produk (salinan)"
    tbr_orders ||--o{ tbh_order_status_histories : "riwayat"
    tbr_orders ||--o| tbr_order_courier_positions : "posisi antar"
    tbr_orders |o--o| tbr_orders : "replaces_order_id"
```

### 5.5 Antarmuka untuk plan lain (wajib dipenuhi; nama bebas, makna tetap)

| # | Untuk | Isi |
|---|---|---|
| C4-01 | PLAN-07 | `tbr_orders.no_show_dispute_until` terisi pada O16; `counts_for_completion` dapat diubah oleh keputusan Admin; riwayat status berposisi lengkap |
| C4-02 | PLAN-07 | Fungsi domain "rekam jejak pembeli" (`buyer_record`) satu tempat, agar PLAN-07 cukup mengganti cara hitung tanda *tidak datang* |
| C4-03 | PLAN-07, 05, 06 | Satu fungsi service "boleh memesan ke lapak ini?" (`ensure_buyer_may_order(buyer, seller)`) yang dipanggil O1 (dan nanti O2, R1); PLAN-04 mengembalikan selalu boleh |
| C4-04 | PLAN-03 | C3-06 dipenuhi kolom §5.2 |
| C4-05 | PLAN-08 | `tbr_order_items` + `finished_at` + `timezone` cukup untuk barang laris & omzet per hari zona lapak |

### 5.6 Domain (modul service, tidak bergantung framework)

| Modul usulan | Isi |
|---|---|
| `domain/order.rs` | `OrderStatus` (10), `OrderAction`, tabel transisi O1–O16 (LANGSUNG), `next_actions(status, method, now, no_show_allowed_at)`, syarat O1 (AT4-03..05, 11), total & ongkir, tenggat, tawaran berlaku (AT4-31), kode pesanan |
| `domain/completion.rs` | AT4-63..64 (pembilang/penyebut, ambang, persen) |
| `domain/buyer_record.rs` | AT4-60 (C4-02) |
| `domain/geo.rs` (pakai) | `distance_m` untuk radius antar |
| `services/orders.rs`, `services/order_push.rs`, `services/push.rs` (driver `fcm`/`log`) | Transaksi, kunci baris, antrian push |

---

## 6. Portal Admin (untuk kl-web & kl-uiux-expert)

Sesi cookie Admin; semua Admin boleh melihat; **tidak ada aksi ubah pesanan** (KPT-184; W16/W17 ditarik dari PLAN-08). Waktu dalam zona lapak berlabel. Menu baru **Pesanan** (AT-27/KPT-111: muncul di plan ini).

| # | Halaman | Path | Isi | Paket |
|---|---|---|---|---|
| W16 | Daftar pesanan | `/admin/orders` | Tabel: kode, waktu, lapak, pembeli, cara terima, total, badge status (STATUS_FLOW §6). Saring: tanggal (hari ini default), status, lapak, nomor HP pembeli, kode. 50 per halaman. Tanpa export (rilis 2) | 04a |
| W17 | Detail pesanan | `/admin/orders/{order}` | Isi & total, cara terima, **alamat antar + peta titik antar** (W04 komponen peta), catatan, rekam jejak saat dipesan (`buyer_record`), **linimasa riwayat status** (pelaku, alasan, waktu, posisi pedagang + jarak ke titik antar/lapak), pesanan asal/pengganti, tombol WhatsApp pembeli & pedagang (wa.me, dicatat audit). Akses dicatat `tbh_audit_logs` (`order.view`, data pribadi) | 04a |
| W02 *(diubah)* | Dashboard | `/admin` | Kartu "Pesanan hari ini" per status (UR-ADM-02) + "Menunggu sekarang" | 04a |
| W05 *(diubah)* | Detail pedagang | `/admin/sellers/{seller}` | Kartu **Penyelesaian** (persen, penyebut, "Pedagang baru") + 10 pesanan terakhir (→ W17) | 04a |
| W07 *(diubah)* | Detail pengguna | `/admin/users/{user}` | **Rekam jejak pembeli** (selesai, tidak datang 30 hari, total pesanan) + 10 pesanan terakhir | 04a |

---

## 7. Kontrak API (untuk kl-api — tulis di `openapi.yaml` dulu, versi spec 0.6.0)

### 7.1 Konvensi

| Hal | Ketentuan |
|---|---|
| Tag baru | `Pesanan` (app Pembeli) dan `Pesanan Lapak` (app Pedagang) |
| Akses | E60–E66 Bearer scope `pembeli`; E70–E76 scope `pedagang`; scope salah → 403 `TIDAK_DIIZINKAN`. **Semua butuh token** (Personal Access Token resmi Laravel Rust 0.7.0, KPT-172) |
| Kepemilikan | Pesanan milik orang/lapak lain → 404 `TIDAK_DITEMUKAN` |
| Waktu | Offset zona lapak + `timezone` + `timezone_label` |
| Cache | Semua `Cache-Control: no-store` |
| Idempoten | E61 `client_request_id`; E64–E66, E73, E76 aman diulang (AT4-29) |
| Objek pesanan | Satu skema `Order` untuk kedua app dengan field per pihak: pembeli mendapat `seller` + `contact` (nomor pedagang bila aktif); pedagang mendapat `buyer` (nama + `buyer_record`) + `contact` (nomor pembeli bila aktif) + alamat antar lengkap + `next_actions` |
| Kode error baru | 409 `LAPAK_TIDAK_MENERIMA`, 409 `BATAS_PESANAN_MENUNGGU`, 409 `PESANAN_KEDALUWARSA`, 409 `BELUM_WAKTUNYA`, 409 `TAWARAN_BERAKHIR`, 409 `STOK_TIDAK_CUKUP` (pedagang), 422 `BARANG_BERUBAH` (+ `data` ringkasan terbaru), 422 `ANTAR_TIDAK_TERSEDIA`. Dipakai ulang: 409 `TRANSISI_TIDAK_SAH`, 422 `DATA_TIDAK_VALID`, 404, 429 |

### 7.2 Daftar endpoint

| # | Method | Path | Isi | Paket |
|---|---|---|---|---|
| E60 | POST | `/api/v1/orders/preview` | Pratinjau ringkasan + ketersediaan Antar (tanpa menyimpan) | 04a |
| E61 | POST | `/api/v1/orders` | Buat pesanan (O1) | 04a |
| E62 | GET | `/api/v1/orders` | Daftar pesanan saya (`?state=active\|history&page=`) | 04a |
| E63 | GET | `/api/v1/orders/{id}` | Detail (polling) | 04a |
| E64 | POST | `/api/v1/orders/{id}/cancel` | Batal (O8) | 04a |
| E65 | POST | `/api/v1/orders/{id}/pickup-instead` | Ambil Sendiri → pesanan pengganti | 04b |
| E66 | POST | `/api/v1/orders/{id}/pickup-offer/decline` | Tidak jadi | 04b |
| E70 | GET | `/api/v1/seller/orders/queue` | Satu antrian Beranda (polling) | 04a |
| E71 | GET | `/api/v1/seller/orders` | Riwayat (`?date=YYYY-MM-DD&page=`, hari zona lapak) | 04a |
| E72 | GET | `/api/v1/seller/orders/{id}` | Detail | 04a |
| E73 | POST | `/api/v1/seller/orders/{id}/transitions` | Perintah `ACCEPT` / `REJECT` / `READY` / `DELIVER` / `COMPLETE` / `NO_SHOW` / `CANCEL` | 04a |
| E74 | POST | `/api/v1/seller/orders/{id}/courier-location` | Posisi saat mengantar | 04b |
| E75 | GET | `/api/v1/seller/orders/{id}/incoming` | Data ringkas layar penuh (dipanggil handler FCM latar; sama dengan E72 tapi ringan) | 04a |
| E76 | POST | `/api/v1/seller/orders/{id}/seen` | Tandai dilihat (AT4-22) | 04a |

E67–E69, E77–E79 cadangan.

### E60 Pratinjau / E61 Buat pesanan

Request (E61 = E60 + `client_request_id`, `expected_total`)
```json
{
  "seller_id": 55,
  "method": "ANTAR",
  "items": [ { "product_id": 901, "quantity": 2 }, { "product_id": 903, "quantity": 1 } ],
  "buyer_note": "Sambal dipisah",
  "delivery": { "lat": -6.8911, "lng": 107.5950, "address": "Jl. Sukajadi Gg. Mawar No. 3", "landmark": "Pagar hijau", "note": "Telepon kalau sudah di gang" },
  "buyer_position": { "lat": -6.8911, "lng": 107.5950 },
  "client_request_id": "3f1a6c2e-…",
  "expected_total": 40000
}
```
`delivery` wajib bila `ANTAR`, diabaikan bila `AMBIL`. `buyer_position` opsional (untuk `pickup_distance_m`).

Respons E60 200
```json
{
  "data": {
    "seller": { "id": 55, "business_name": "Bakso Pak Darto", "selling_status": "BERJUALAN" },
    "items": [ { "product_id": 901, "name": "Bakso urat", "unit": "mangkuk", "unit_price": 15000, "quantity": 2, "line_total": 30000, "available": true } ],
    "removed_items": [],
    "items_total": 35000,
    "delivery": { "available": true, "reason": null, "fee": 5000, "distance_m": 820, "distance_label": "820 m", "radius_km": 2.0 },
    "grand_total": 40000,
    "grand_total_label": "Rp40.000",
    "payment_method": "COD",
    "payment_label": "Bayar ke pedagang saat barang diterima",
    "can_submit": true,
    "blocking_reason": null
  }
}
```
`delivery.reason`: `TIDAK_MELAYANI`, `SEDANG_TIDAK_BISA`, `DI_LUAR_RADIUS`, `ISTIRAHAT`, null. `blocking_reason` (E60 tidak pernah error karena syarat bisnis; ia melapor): `LAPAK_TIDAK_MENERIMA`, `BATAS_PESANAN_MENUNGGU`, `KOSONG` (semua barang habis), `LAPAK_SENDIRI`, (PLAN-07) `DIBLOKIR`.

Respons E61 201 (atau 200 bila `client_request_id` sudah dipakai) = objek `Order` (E63).

| HTTP | Kode | Pesan |
|---|---|---|
| 409 | `LAPAK_TIDAK_MENERIMA` | Pedagang sedang tidak menerima pesanan. |
| 409 | `BATAS_PESANAN_MENUNGGU` | Anda masih punya 3 pesanan menunggu jawaban. Tunggu jawabannya dulu. |
| 422 | `BARANG_BERUBAH` | Ada perubahan harga atau barang habis. Periksa ringkasan lagi. (+ `data` = ringkasan E60) |
| 422 | `ANTAR_TIDAK_TERSEDIA` | Pedagang sedang tidak bisa mengantar ke titik ini. |
| 422 | `DATA_TIDAK_VALID` | `errors.items` "Pilih minimal 1 barang." / "Maksimal 20 jenis barang." / "Jumlah 1–99." / "Jumlah {produk} melebihi yang tersedia. Kurangi jumlahnya." / "Total belanja maksimal Rp1.000.000." · `errors.delivery.address` "Alamat 5–200 huruf." · `errors.delivery.lat` "Lokasi di luar jangkauan layanan." · `errors.buyer_note` "Catatan maksimal 200 huruf." · `errors.seller_id` "Tidak bisa memesan di lapak sendiri." |
| 404 | `TIDAK_DITEMUKAN` | Lapak tidak ditemukan (AT3-01) |
| 429 | `TERLALU_BANYAK_PERMINTAAN` | + `retry_after` (AT4-09) |

### E63 / E72 Objek `Order`

```json
{
  "data": {
    "id": 8812,
    "code": "KL-7F3K2A",
    "order_type": "LANGSUNG",
    "method": "ANTAR",
    "method_label": "Diantar",
    "status": "MENUNGGU_KONFIRMASI",
    "status_label": "Menunggu Konfirmasi",
    "created_at": "2027-01-10T16:02:00+07:00",
    "response_deadline_at": "2027-01-10T16:07:00+07:00",
    "items": [ { "name": "Bakso urat", "unit": "mangkuk", "unit_price": 15000, "quantity": 2, "line_total": 30000 } ],
    "items_total": 35000, "delivery_fee": 5000, "grand_total": 40000, "grand_total_label": "Rp40.000",
    "payment_method": "COD",
    "buyer_note": "Sambal dipisah",
    "delivery": { "address": "Jl. Sukajadi Gg. Mawar No. 3", "landmark": "Pagar hijau", "note": "Telepon kalau sudah di gang", "lat": -6.8911, "lng": 107.5950, "distance_m": 820, "distance_label": "820 m" },
    "pickup_distance_label": null,
    "seller": { "id": 55, "business_name": "Bakso Pak Darto", "position": { "lat": -6.8899, "lng": 107.5938 } },
    "buyer": { "name": "Rina", "record": { "is_new": false, "completed": 12, "no_show_30d": 0, "with_this_seller": 3, "joined_label": "Bergabung Nov 2026", "label": "12 pesanan selesai · belanja ke-4 di lapak Anda" } },
    "contact": { "phone_display": "0812-3456-7890", "phone": "+6281234567890", "whatsapp_url": "https://wa.me/6281234567890?text=…" },
    "courier_position": null,
    "next_actions": [ { "action": "ACCEPT", "label": "Terima", "enabled": true }, { "action": "REJECT", "label": "Tolak", "enabled": true } ],
    "no_show_allowed_at": null,
    "pickup_offer": null,
    "replaces_order_id": null,
    "replaced_by_order_id": null,
    "history": [ { "status": "MENUNGGU_KONFIRMASI", "label": "Pesanan dikirim", "at": "2027-01-10T16:02:00+07:00" } ],
    "timezone": "Asia/Jakarta", "timezone_label": "WIB"
  },
  "meta": { "server_time": "2027-01-10T16:03:10+07:00", "poll_after_s": 10 }
}
```
Perbedaan per app: E63 (pembeli) **tanpa** `buyer.record`, `delivery.note` terlihat (miliknya), `next_actions` berisi aksi pembeli (`CANCEL` saat menunggu; `PICKUP_INSTEAD`/`DECLINE_OFFER` saat tawaran berlaku), `contact` = nomor pedagang, `seller.position` hanya saat presence LIVE. E72 (pedagang) berisi `buyer.record`, `contact` = nomor pembeli, `seller` dihilangkan. `history` pembeli tanpa posisi; `history` pedagang juga tanpa posisi (posisi hanya untuk Admin). `pickup_offer` = `{ "expires_at", "valid": true, "pickup_distance_label": "± 800 m" }` bila AT4-31 berlaku. `courier_position` (04b) = `{lat,lng}` saat SEDANG_DIANTAR & titik ≤ 5 menit.

### E62 Daftar pesanan pembeli

`?state=active` (MENUNGGU..SEDANG_DIANTAR, terbaru dulu, tanpa paginasi, maks. 20) / `?state=history&page=1` (final, 20 per halaman). Item ringkas: `id, code, seller.business_name, status, status_label, method, grand_total_label, created_at, has_pickup_offer`.

### E64 Batal (pembeli)

Body kosong. 200 `Order` DIBATALKAN. 409 `TRANSISI_TIDAK_SAH` bila sudah diterima/final (+ `data` pesanan terbaru; app menampilkan "Pesanan sudah diterima pedagang…").

### E65 / E66 Tawaran ambil sendiri [04b]

E65 body `{ "client_request_id": "…" }` → 201 `Order` pengganti (MENUNGGU_KONFIRMASI) / 200 bila sudah ada pengganti; 409 `TAWARAN_BERAKHIR` "Tawaran sudah berakhir."; 422 `BARANG_BERUBAH` + ringkasan (app membuka H43 ber-`method: AMBIL`); 409 `LAPAK_TIDAK_MENERIMA`. E66 → 204 (idempoten).

### E70 Antrian pedagang

```json
{
  "data": [
    { "id": 8812, "code": "KL-7F3K2A", "status": "MENUNGGU_KONFIRMASI", "method": "ANTAR",
      "summary": "2 Bakso urat, 1 Es teh", "grand_total_label": "Rp40.000",
      "buyer": { "name": "Rina", "record_label": "12 pesanan selesai" },
      "method_line": "Diantar · 820 m", "address_lines": "Jl. Sukajadi Gg. Mawar No. 3", "landmark": "Pagar hijau",
      "delivery_lat": -6.8911, "delivery_lng": 107.5950,
      "response_deadline_at": "2027-01-10T16:07:00+07:00", "seconds_left": 236,
      "is_replacement": false, "seen": true,
      "next_actions": [ { "action": "ACCEPT", "label": "Terima", "enabled": true }, { "action": "REJECT", "label": "Tolak", "enabled": true } ] }
  ],
  "meta": { "pending_count": 1, "active_count": 3, "server_time": "…", "poll_after_s": 10 }
}
```
Urut: MENUNGGU_KONFIRMASI `response_deadline_at` naik, lalu DIPROSES/SIAP_DIAMBIL/SEDANG_DIANTAR `accepted_at` naik (terlama dulu, UR-PSN-12). Tanpa paginasi (maks. 50). Pemeriksaan malas AT4-20 dijalankan sebelum membaca.

### E73 Perintah pedagang

Request `{ "action": "REJECT", "reason_code": "BARANG_HABIS", "mark_unavailable_product_ids": [901], "lat": -6.8899, "lng": 107.5938, "accuracy_m": 12 }`.

| `action` | Wajib | Catatan |
|---|---|---|
| `ACCEPT` | — | 409 `PESANAN_KEDALUWARSA`, 409 `STOK_TIDAK_CUKUP` (04b) |
| `REJECT` | `reason_code` (`PESANAN_TOLAK`, sesuai metode) | `TIDAK_BISA_ANTAR` hanya ANTAR → selain itu 422; `mark_unavailable_product_ids` (04b) |
| `READY` / `DELIVER` | — | metode salah → 409 `TRANSISI_TIDAK_SAH` |
| `COMPLETE` | — | |
| `NO_SHOW` | — (`lat/lng` dianjurkan) | AMBIL sebelum `no_show_allowed_at` → 409 `BELUM_WAKTUNYA` "Tombol Tidak Datang bisa ditekan pukul {HH.mm}." |
| `CANCEL` | `reason_code` (`PESANAN_BATAL`) | dari DIPROSES, SIAP_DIAMBIL, atau SEDANG_DIANTAR (KPT-178); `next_actions` memuat `CANCEL` di ketiga status |

Respons 200 = `Order` terbaru. 409 `TRANSISI_TIDAK_SAH` + `data` pesanan terbaru; 422 `errors.reason_code` "Pilih alasan."

### E74–E76

| # | Request | Respons |
|---|---|---|
| E74 [04b] | `{lat, lng, accuracy_m, recorded_at}` | 200 `{accepted}`; 409 `TRANSISI_TIDAK_SAH` bila bukan SEDANG_DIANTAR (app berhenti kirim). Batas 12/menit per token |
| E75 | — | 200 ringkas: `code, status, summary, items, grand_total_label, method_line, address_lines, landmark, buyer_note, buyer.name, buyer.record_label, response_deadline_at, seconds_left, is_replacement` |
| E76 | — | 204 (idempoten); mengisi `seen_by_seller_at` sekali + kirim data-message penutup dering ke HP lain pedagang |

### 7.3 Perubahan endpoint yang sudah ada

| Endpoint | Perubahan |
|---|---|
| E21 `/seller/home` | Tambah `orders: { pending_count, active_count }` (AT4-75, H07) |
| E24 `/seller/session/location` | Selama AT4-42 aktif, `GEOFENCE_KELUAR` → `accepted: false` tanpa `left_spot_at` (perilaku) [04b] |
| E30/E31 | `completion` terisi nyata (AT4-66) — perilaku |
| E13 `/notifications` | Jenis `kind` baru (§8); `target.screen` baru `ORDER_DETAIL`, `SELLER_ORDER`, `ORDER_INCOMING` |
| E16 `/reason-options` | Grup `PESANAN_BATAL`; `PESANAN_TOLAK` dipakai app (saring `applies_to`) |
| E04 `/me` | Tidak berubah di PLAN-04 (blokir ditambah PLAN-07) |

---

## 8. Notifikasi

Mengikuti PLAN-01 §7.3: setiap push disimpan di `tbr_notifications` (app tujuan), dikirim job antrian ke `tbs_device_tokens` app yang sama. **Pesan mendesak** = data-only prioritas tinggi, app yang membangun notifikasi di kanal `kl_pesanan_baru` (full-screen intent, `FLAG_INSISTENT`, getar berulang, layar kunci publik). App Pembeli hanya `kl_umum`.

| Kode `kind` | Pemicu | Penerima / App | Kanal & jenis | Judul / isi | Aksi / tujuan | Paket |
|---|---|---|---|---|---|---|
| `PESANAN_BARU` | O1 | Pedagang / MERCHANT | `kl_pesanan_baru`, **mendesak**, `ttl` = sisa tenggat | (dibangun app) "Pesanan baru · Rp40.000" / "Rina · Diantar 820 m · sisa 5:00" | Layar penuh H50 | 04a |
| `PESANAN_DITUTUP` *(data senyap, tidak disimpan di kotak notifikasi)* | O5/O7/O8/O9 atau E76 di HP lain | Pedagang / MERCHANT | data-only | — | App membatalkan notifikasi & menghentikan bunyi untuk pesanan itu | 04a |
| `PESANAN_DIBATALKAN_PEMBELI` | O8 | Pedagang | `kl_umum` | "Pesanan dibatalkan pembeli" / "{kode} dari {nama}." | Beranda | 04a |
| `PESANAN_TIDAK_DIJAWAB` | O9 | Pedagang | `kl_umum` | "Pesanan tidak sempat dijawab" / "{nama}, Rp40.000. Tidak apa-apa, pembeli sudah diberi tahu." (PR-05) | Riwayat | 04a |
| `PESANAN_DITERIMA` | O5 | Pembeli / CUSTOMER | `kl_umum` | "Pesanan diterima" / "{lapak} sedang menyiapkan pesanan Anda." | H46 | 04a |
| `PESANAN_DITOLAK` | O7 (alasan ≠ `TIDAK_BISA_ANTAR`) | Pembeli | `kl_umum` | "Pesanan ditolak" / "{lapak}: {alasan}. Coba pedagang lain di sekitar Anda." | H46 | 04a |
| `PESANAN_TIDAK_BISA_ANTAR` | O7 `TIDAK_BISA_ANTAR` | Pembeli | `kl_umum` + 2 aksi | "{lapak} tidak bisa mengantar sekarang" / "Pesanan bisa diambil di lapak ({jarak}). Berlaku sampai {HH.mm}." | [Ambil Sendiri] → E65 · [Tidak jadi] → E66 | 04b (04a: tanpa aksi, isi seperti `PESANAN_DITOLAK`) |
| `PESANAN_KEDALUWARSA` | O9 | Pembeli | `kl_umum` | "Pedagang belum menjawab" / "Pesanan Anda ke {lapak} dibatalkan otomatis. Coba lagi atau pilih pedagang lain." | H46 | 04a |
| `PESANAN_SIAP_DIAMBIL` | O13 | Pembeli | `kl_umum` | "Pesanan siap diambil" / "Ambil di {lapak} · {tempat/jarak}. Bayar di tempat Rp40.000." | H46 (+ Rute) | 04a |
| `PESANAN_DIANTAR` | O14 | Pembeli | `kl_umum` | "Pesanan sedang diantar" / "Siapkan Rp40.000." | H46 | 04a |
| `PESANAN_SELESAI` | O15 | Pembeli | `kl_umum` | "Pesanan selesai" / "Terima kasih sudah belanja di {lapak}." | H46 | 04a |
| `PESANAN_DIBATALKAN_PEDAGANG` | O12 | Pembeli | `kl_umum` | "Pesanan dibatalkan pedagang" / "{lapak}: {alasan}." | H46 | 04a |
| `PESANAN_TIDAK_DATANG` | O16 | Pembeli | `kl_umum` | "Pesanan ditandai tidak diambil" / "{lapak} menandai Anda tidak datang." (tombol sanggah ditambah PLAN-07) | H46 | 04a |
| `PESANAN_TANYA_SELESAI` | J4-02 | Pedagang | `kl_umum` + aksi | "Pesanan ini sudah selesai?" / "{kode} · {nama}." | [Sudah Selesai] → E73 `COMPLETE` · [Tidak Datang] → E73 `NO_SHOW` (bila boleh) | 04b |

**Perilaku app Pedagang saat `PESANAN_BARU`:** (1) handler latar FCM memanggil E75 (token tersimpan) untuk isi terbaru — bila gagal, memakai isi dari data message; (2) bila status bukan MENUNGGU lagi, tidak menampilkan apa pun; (3) membangun notifikasi `kl_pesanan_baru` dengan full-screen intent ke H50 (bila izin layar penuh tidak ada → heads-up berbunyi berulang, RK-10); (4) bunyi berhenti saat H50 dibuka/ditutup, saat `PESANAN_DITUTUP` diterima, atau saat tenggat lewat; (5) beberapa pesanan bersamaan: satu layar penuh dengan penanda "2 pesanan menunggu", bunyi satu kali berulang (bukan bertumpuk); (6) bila app terbuka: H50 langsung tampil; (7) saat menerima pesanan & izin lokasi latar ditolak, app memanggil E24 `APP_DIBUKA` (BR-LOK-10).

### 8.1 Tugas terjadwal (cron `schedule:run` tiap menit, antrian database — KPT-039)

| # | Tugas | Jadwal | Idempoten |
|---|---|---|---|
| J4-01 | `pesanan:kedaluwarsa` — MENUNGGU dengan `response_deadline_at ≤ now` → O9 (SISTEM) + push | Tiap menit | Ya: `UPDATE … WHERE status = 'MENUNGGU_KONFIRMASI'` + kunci baris; yang sudah diproses pemeriksaan malas dilewati |
| J4-02 | `pesanan:tanya-selesai` [04b] — `finish_prompt_at ≤ now`, `finish_prompted_at` kosong, status masih aktif → push, isi `finish_prompted_at` | Tiap menit | Ya |
| J4-03 | `pesanan:hitung-penyelesaian` — hitung ulang kolom §5.2 untuk lapak yang punya pesanan final dalam 31 hari | Harian 17.30 UTC (± 00.30 WIB) | Ya |
| J4-04 | `pesanan:bersih-data-pribadi` — pesanan final > 90 hari: kosongkan `delivery_lat/lng`, `delivery_note`, `seller_lat/lng`, posisi di riwayat status; alamat diringkas ke kelurahan (KPT-187). Dilewati bila PLAN-07 menandai ada laporan terbuka | Harian 19.00 UTC | Ya |
| J4-05 | `pesanan:periksa-yatim` — baris `tbr_order_courier_positions` untuk pesanan final → hapus | Tiap 15 menit | Ya |

---

## 9. Layar (untuk kl-uiux-expert & kl-mobile)

DESIGN_SYSTEM v2.3. Pedagang: satu pertanyaan per layar/lembar, tombol ≥ 56 dp, ikon + teks, tombol utama 64–72 dp. Pembeli: teks 16 px, sentuh ≥ 48 dp. **Menu bawah app Pembeli: Beranda · Pesanan · Notifikasi · Akun. App Pedagang: Beranda · Pesanan · Dagangan · Notifikasi · Akun** (AT-27: tab Pesanan muncul di plan ini).

### 9.1 App Pembeli (P)

| # | Layar | Isi minimal | Paket |
|---|---|---|---|
| H32 *(diubah)* | Detail Lapak | Tiap produk Tersedia: tombol **+** (→ jumlah −/+); produk Habis tanpa tombol; **bar keranjang** bawah "2 barang · Rp35.000 — Lihat keranjang" menggantikan bar Telepon/WA/Rute (kontak & rute pindah ke atas); lapak tidak bisa dipesan (AT4-03): bar abu-abu "Pedagang sedang tidak menerima pesanan" | 04a |
| H33 *(diubah)* | Detail produk | Jumlah −/+ + tombol besar "Tambah ke keranjang" | 04a |
| H40 | Keranjang (lembar bawah) | Daftar item (−/+, hapus), catatan untuk pedagang (opsional), total barang, tombol **Pesan**; dialog ganti lapak (AT4-02) | 04a |
| H41 | Cara terima | Dua kartu besar: **Ambil sendiri** ("Datang ke lapak · 180 m") / **Diantar** ("Ongkir Rp5.000") — Diantar **tidak tampil** bila tidak tersedia (BR-PSN-03); bila hanya Ambil, layar dilewati langsung ke H43 | 04a |
| H42 | Titik antar | Peta + pin tengah (awal lokasi HP / alamat terakhir), alamat (terisi geocoder, bisa diubah), patokan, catatan antar; peringatan di luar radius; "Pakai alamat terakhir" (04b) | 04a |
| H43 | Ringkasan & kirim | Item, ongkir, **total besar**, "Bayar ke pedagang saat barang diterima", cara terima + alamat ringkas; tombol **Kirim Pesanan**; tamu → H02·S lalu kembali; `BARANG_BERUBAH` → sorot yang berubah | 04a |
| H44 | Menunggu jawaban | Ilustrasi, "Menunggu {lapak} menjawab", hitung mundur, tombol **Batalkan**; berubah otomatis saat diterima/ditolak (polling) | 04a |
| H45 | Pesanan (tab) | Bagian "Sedang berjalan" (kartu berstatus) + "Riwayat" (paginasi); kosong: "Belum ada pesanan" + "Cari pedagang" | 04a |
| H46 | Detail pesanan | Badge status + linimasa sederhana, isi, total, cara terima; tombol sesuai status: Batalkan (menunggu), **Telepon / WhatsApp** (aktif), **Rute** ke lapak (Ambil), peta posisi pedagang (Sedang Diantar, 04b); keterangan batal setelah diterima (AT4-24); DITOLAK/KEDALUWARSA: "Cari pedagang lain" | 04a |
| H47 | Lembar tawaran ambil sendiri | "{lapak} tidak bisa mengantar, tapi bisa diambil ({jarak}). Berlaku sampai {HH.mm}" [Ambil Sendiri] (besar) · [Tidak jadi]; dibuka dari notifikasi atau H46 | 04b |
| H02·S *(ada)* | Masuk dulu | Dipakai gerbang checkout | 04a |

### 9.2 App Pedagang (D)

| # | Layar | Isi minimal | Paket |
|---|---|---|---|
| H50 | **Layar penuh pesanan baru** | Latar oranye penuh, judul "Pesanan baru!", **hitung mundur besar**, rekam jejak pembeli (satu baris berikon), isi (maks. 4 baris + "dan 2 lainnya"), **total besar**, cara terima ("Ambil sendiri · 180 m" / "Diantar · 820 m" + alamat 2 baris + patokan), catatan; tombol **Tolak** (kiri, garis) dan **Terima** (kanan, hijau, 72 dp, lebar 60 %); X di pojok "Pesanan tetap ada di Beranda"; "Pengganti pesanan diantar tadi" bila pengganti; tampil di atas layar kunci | 04a |
| H51 = H07 *(diubah)* | Beranda + antrian | Di bawah kartu sesi: **antrian** (UR-PSN-12) — kartu Menunggu (kuning, hitung mundur, [Tolak] [Terima]) lalu kartu aktif (satu tombol langkah berikutnya + tautan kecil "Batalkan pesanan" di Sedang Disiapkan, Siap Diambil, dan Sedang Diantar — KPT-178); kartu Diantar: "Diantar · 1,2 km", alamat 2 baris, "Patokan: …", tombol sekunder **Lihat Rute**; tombol Telepon/WA kecil di kartu; baris kosong "Belum ada pesanan. Pesanan baru akan berbunyi." | 04a |
| H52 | Lembar Tolak | Daftar alasan sebagai tombol besar (satu ketukan langsung menolak); Diantar: "Tidak bisa antar, bisa diambil" paling atas; "Barangnya habis" membuka daftar centang produk (04b) | 04a |
| H53 | Lembar Batalkan pesanan | Alasan `PESANAN_BATAL` sebagai tombol besar + keterangan "Pembeli minta batal tidak mengurangi nilai Anda" | 04a |
| H54 | Detail pesanan | Isi lengkap, rekam jejak, alamat + Lihat Rute, catatan, Telepon/WA, riwayat singkat, tombol langkah berikutnya, tautan kecil "Batalkan pesanan" selama DIPROSES / SIAP_DIAMBIL / SEDANG_DIANTAR (KPT-178) | 04a |
| H55 | Pesanan (tab) | Riwayat per hari zona lapak ("Hari ini · 12 selesai · Rp480.000"), pilih tanggal; kartu ringkas → H54 | 04a |
| H56 | Dialog Tidak Datang / Tidak Ditemui | Satu kalimat + [Batal] [Ya, tidak datang]; tombol abu-abu + jam bila belum waktunya | 04a |
| H57 | Notifikasi "Sudah selesai?" | `kl_umum` dengan 2 aksi; versi kartu di Beranda | 04b |
| H58 | Lembar "Masih ada pesanan" saat Berhenti | AT4-75 | 04a |
| H14 *(ada)* | Izin layar penuh & baterai | Kini dipakai sungguhan; Beranda menampilkan pita kuning "Pesanan baru mungkin tidak berbunyi keras — Perbaiki" bila izin layar penuh/notifikasi/baterai belum diberikan (KPT-102) | 04a |
| H59 | (cadangan) | — | — |

Untuk kl-mobile: file nada `kl_pesanan_baru` dibundel (res/raw), kanal sudah dibuat PLAN-01 (nada kanal tidak bisa diubah setelah dibuat — bila nada berubah, kanal baru `kl_pesanan_baru_v2`); handler FCM latar Flutter yang bisa memanggil API; foreground service Keliling yang sudah ada dipakai ulang untuk mengantar (04b); `USE_FULL_SCREEN_INTENT` + deklarasi Play Console (D4-06).

---

## 10. Data uji (dev/staging saja)

| # | Data |
|---|---|
| DU4-1 | 5 pembeli uji (1 baru, 1 dengan 12 selesai, 1 dengan 2 GAGAL, 1 akun dinonaktifkan, 1 yang juga pemilik lapak) + 4 lapak (Keliling antar radius 2 km ongkir Rp5.000; Mangkal tanpa antar; lapak hitung stok dengan produk stok 2; lapak WITA) |
| DU4-2 | Pesanan dalam semua 10 status, termasuk pesanan asal `TIDAK_BISA_ANTAR` + pengganti, GAGAL dalam masa sanggah, pesanan > 90 hari (J4-04) |
| DU4-3 | Perintah dev **`pesanan:simulasi`** (ditolak bila `APP_ENV=production`): `--seller=55 --buyer=… --metode=AMBIL\|ANTAR --jumlah=3` membuat pesanan MENUNGGU lewat **service O1 yang sama** (memicu push/notifikasi), agar app Pedagang bisa diuji tanpa app Pembeli; `--jalankan=ACCEPT,READY,COMPLETE` memajukan status lewat service yang sama |
| DU4-4 | Lapak dengan ≥ 10 pesanan diterima (uji ambang penyelesaian) dan lapak dengan 9 |
| DU4-5 | Seeder dev tidak terdaftar di seed produksi |

---

## 11. Pengujian lokal tanpa FCM / WhatsApp (menjalankan MVP di laptop)

Tujuan: pemilik bisa mencoba alur *cari → pesan → terima → selesai* di laptop + 1–2 HP/emulator **tanpa** akun WhatsApp Business, penyedia SMS, atau proyek Firebase, dan **tanpa** melemahkan keamanan (KPT-150: tidak ada jalan pintas login). (**KPT-188**) Inilah cara pemilik mencoba **MVP versi 1** di laptop (KPT-173).

### 11.1 Keadaan kode saat ini (dibaca 2027-01-02, baca saja)

| Bagian | Keadaan | Akibat untuk uji lokal |
|---|---|---|
| `src/domain/otp.rs` | Ada: pembuatan kode 6 angka CSPRNG, hash HMAC, kebijakan `otp.*`, batas kirim/kunci, pesan error | Logika OTP siap dipakai |
| Pengirim OTP (driver `OtpSender`: `whatsapp`/`sms`/`log`, PLAN-01 K-01) | **Belum ada** di `src/`; `src/routes/api.rs` belum memuat E01/E02 (menunggu upgrade Laravel Rust 0.7.0 dengan token resmi, KPT-172). `.env.example` baru berisi `SMS_SENDER=log` bawaan framework dan `OTP_MAKS_SALAH_PER_JAM`; `OTP_DRIVER`, `OTP_TEST_NUMBERS` (PLAN-01 D03, §10.5) **belum** ada | Login dari HP baru bisa setelah E01/E02 + token selesai; saat itu driver `log` + nomor uji wajib ikut dibuat |
| Pengirim push FCM | **Belum ada**; tabel `tbr_notifications` & `tbs_device_tokens` ada | Driver `log` dipakai di laptop (§11.2) |
| Antrian & cron | `QUEUE_CONNECTION=database` (`tbs_jobs`) | Worker + scheduler dijalankan manual di laptop |
| Reverb | Variabel ada, belum dipakai | Tidak dibutuhkan (polling) |

### 11.2 Pengaturan `.env` lokal (contoh tanpa nilai rahasia; nama akhir mengikuti kl-api/kl-devops)

| Variabel | Nilai lokal | Produksi | Pengaman |
|---|---|---|---|
| `APP_ENV` | `local` | `production` | — |
| `OTP_DRIVER` | `log` | `whatsapp` (cadangan `sms`) | Server **menolak menyala** bila `APP_ENV=production` dan `OTP_DRIVER=log` |
| `OTP_TEST_NUMBERS` | 2–5 nomor uji + kode tetap, mis. `081200000001:111111` (nomor fiktif, bukan milik orang) | **kosong** | Menolak menyala bila terisi di produksi; nomor uji tetap melewati batas `otp.*` dan hash yang sama |
| `PUSH_DRIVER` | `log` | `fcm` | `log`: notifikasi **tetap disimpan** di `tbr_notifications` dan job push dicatat ke log aplikasi **hanya** `kind`, id pesanan, app tujuan (tanpa nama, nomor, alamat) |
| `FCM_PROJECT_ID`, path service account | kosong | diisi di server (di luar repo) | — |
| `QUEUE_CONNECTION` | `database` | `database` | — |

Driver OTP `log` menulis **kode** ke log aplikasi lokal (stdout) dalam satu baris bertanda `OTP-DEV` dengan nomor disamarkan (`0812****0001`). Ini sengaja melanggar U20/U97 **hanya di laptop**; uji U4-64 memastikan mustahil di produksi. Admin tetap tidak pernah melihat kode (BR-AKN-05).

### 11.3 Notifikasi tanpa FCM: kotak notifikasi + polling

| Sisi | Perilaku dev (`PUSH_DRIVER=log`) |
|---|---|
| App Pedagang | Saat Beranda terbuka (dan selama foreground service sesi Keliling / mengantar berjalan) app memanggil **E70 tiap 10 detik**. Pesanan MENUNGGU yang **belum pernah dilihat** (`seen: false`) → app membangun sendiri notifikasi lokal `kl_pesanan_baru` + full-screen intent + bunyi berulang — jalur tampilan **sama persis** dengan jalur FCM, hanya pemicunya berbeda. Mode Mangkal tanpa foreground service: hanya saat app terbuka (batasan uji lokal, dicatat) |
| App Pembeli | H44/H46 memanggil **E63 tiap 10 detik**; badge tab Notifikasi dari **E13 `meta.unread` tiap 30 detik** saat app di depan |
| Kotak notifikasi | E13 menampilkan semua notifikasi pesanan seperti produksi (sumber yang sama) |
| Produksi | Polling yang sama **tetap ada** sebagai cadangan saat layar terbuka (AT4-72); FCM untuk app di latar |

Flag app dev: `--dart-define=PUSH_MODE=polling` pada flavor `dev`; flavor `prod` selalu FCM + polling layar terbuka.

### 11.4 Langkah menjalankan di laptop (ringkas, rincian di panduan kl-devops)

1. PostgreSQL 16 di Docker Desktop, port hanya `127.0.0.1` (KPT-053). `laravel migrate` + seeder dev (kategori, area, parameter, DU4-1, `demo_cari`).
2. Jalankan tiga proses: server web (`127.0.0.1:8000`), **worker antrian** (`queue:work`), **scheduler** (`schedule:run` tiap menit — `schedule:work` bila framework menyediakan; dicek ke dokumentasi resmi `docs` cabang `0.x`).
3. **Menghubungkan HP tanpa membuka port ke jaringan:** emulator Android → `http://10.0.2.2:8000`; HP sungguhan lewat kabel USB → `adb reverse tcp:8000 tcp:8000` lalu app memakai `http://127.0.0.1:8000`. **Tidak** mem-bind server ke `0.0.0.0` / IP Wi-Fi (laptop di Wi-Fi umum = terbuka ke orang lain). HTTP tanpa TLS hanya diizinkan di flavor `dev` untuk `127.0.0.1`/`10.0.2.2` (network security config). Server dev lama (sslip.io) hanya setelah izin pemilik dan untuk uji coba internal data dummy (PLAN-01 D00).
4. Masuk di app Pedagang dengan nomor uji pedagang, di app Pembeli dengan nomor uji pembeli (dua HP, atau satu HP + emulator); kode dari baris `OTP-DEV` di log / kode tetap nomor uji.
5. Pedagang tekan **Mulai Jualan** (atau `sesi:simulasi` untuk menyuntik sesi), pembeli mencari, memesan; pedagang mendengar layar penuh (polling), Terima → Siap Diambil → Selesai.
6. Uji cepat tenggat: turunkan `pesanan.batas_respons_menit` / `tunggu_ambil_menit` ke nilai minimum di W09 (SUPER_ADMIN), kembalikan setelah uji. Tanpa app Pembeli: `pesanan:simulasi` (DU4-3).

### 11.5 Batasan yang disadari

| Batasan | Dampak | Kapan hilang |
|---|---|---|
| Tanpa FCM, pesanan tidak berbunyi bila app Pedagang ditutup/di latar tanpa foreground service | Uji layar terkunci/app tertutup (U4-40..43) **tidak** bisa diwakili | Saat FCM dipasang (proyek Firebase + `google-services.json` flavor dev, tidak di-commit) |
| Login butuh token | Uji ujung-ke-ujung menunggu upgrade Laravel Rust 0.7.0 + E02/E03/E17/E18 (KPT-172) | Setelah upgrade 0.7.0 lulus uji regresi |
| Nomor uji fiktif | Tidak menguji pengiriman WhatsApp/SMS | Uji penyedia OTP di server bersih |

---

## 12. Analisis dampak & risiko

### 12.1 Dampak terhadap kode & dokumen

| Lokasi | Dampak | Pemilik |
|---|---|---|
| `web/kakilima/openapi/openapi.yaml` | Tag `Pesanan`, `Pesanan Lapak`; E60–E66, E70–E76; skema `Order`, `OrderPreview`, `OrderItem`, `OrderAction`, `BuyerRecord`, `PickupOffer`, `OrderQueueItem`; kode error §7.1; perubahan E21, E13 `target.screen`; versi 0.6.0 | kl-api |
| `database/migrations/` | §5.1–5.2; seed `PESANAN_BATAL` di `database/seeders/reason_options.rs` (konstanta `REASONS` bertambah); parameter `pesanan.tanya_selesai_menit` di `database/seeders/settings.rs` (KPT-180) | kl-db |
| `src/domain/` | `order.rs` (O12 dari DIPROSES/SIAP_DIAMBIL/SEDANG_DIANTAR, KPT-178), `completion.rs`, `buyer_record.rs` baru; `params.rs` CATALOG (+1, KPT-180); `session.rs` jeda geofence AT4-42 | kl-api |
| `src/services/` | `orders.rs`, `push.rs` (driver `fcm`/`log`, **baru**), `browse.rs` (`completion` dari kolom §5.2 — kini selalu "Pedagang baru"), `selling_sessions.rs` (E21 ringkasan pesanan, E24 jeda) | kl-api |
| `src/routes/api.rs` | Grup bertoken `pembeli` & `pedagang` — **menunggu upgrade Laravel Rust 0.7.0** (KPT-172) | kl-api |
| `Cargo.toml` / `Cargo.lock`, panduan dev | Naik dari 0.5.0 ke 0.7.0 (dikunci 0.7.0) lewat `docs/upgrade.md` 0.6.0 & 0.7.0 + uji regresi penuh (KPT-172) — prasyarat seluruh endpoint bertoken | kl-api, kl-devops |
| `src/console/` | J4-01..05, `pesanan:simulasi` | kl-api |
| Pengirim OTP (E01/E02) | Driver `log` + `OTP_TEST_NUMBERS` + penolakan di produksi (PLAN-01 D03, §10.5) — prasyarat §11 | kl-api |
| `src/http/handlers/admin/`, `src/routes/web.rs`, `resources/js/pages/` | W16, W17 baru; W02, W05, W07 diubah; menu Pesanan | kl-web |
| `.env.example` | `OTP_DRIVER`, `OTP_TEST_NUMBERS`, `PUSH_DRIVER`, `FCM_*`, batas keranjang, polling | kl-devops / kl-api |
| `mobile/kakilima-mob-core` | Generate ulang klien; widget kartu pesanan, badge status, hitung mundur; layanan polling | kl-mobile |
| `mobile/kakilima-mob-cust` | Tab Pesanan, H32/H33 diubah, H40–H47, penyimpanan keranjang & alamat terakhir lokal | kl-mobile |
| `mobile/kakilima-mob-merchan` | Tab Pesanan, H07 antrian, H50–H58, handler FCM latar + full-screen intent, nada kanal, foreground service mengantar, geofence dijeda | kl-mobile |
| PLAN-03 | E30/E31 `completion` nyata (C3-06 dipenuhi); H32 bar bawah berubah (kontak & rute pindah) — SPEC-PLAN-03 H32 diperbarui kl-uiux | kl-uiux, kl-api |
| PLAN-02 | E21 bertambah `orders`; BP-03 Y7 aktif; E24 perilaku jeda (04b) | kl-api |
| `doc/bpmn/STATUS_FLOW.md` | **Sudah diubah ke v1.5** (2027-01-02): SF4-1..4 (§4.2) | kl-system-analyst |
| `doc/bpmn/BP-05`, `SP-01`, `BP-03` | **Catatan §4.5 sudah ditambahkan** (2027-01-02) | kl-system-analyst |
| `USER_REQUIREMENTS.md` | **Sudah diperbarui** (2027-01-02): BR-AMN-06 penyebut (KPT-177), UR-AKN-06 → alamat terakhir di HP (KPT-182), UR-PSN-08 di 04b (KPT-181), parameter ke-40 (KPT-180), §5.1 | kl-system-analyst |
| `ROADMAP.md` | **Sudah diperbarui** (2027-01-02): baris PLAN-04a/04b (KPT-174), W16/W17 pindah dari PLAN-08 (KPT-184), M3 = MVP versi 1 (KPT-173) | kl-system-analyst / kl-tech-writer |
| `CLAUDE.md` | Masih menyebut Laravel Rust "dikunci 0.5.0"; perlu disesuaikan ke 0.7.0 (KPT-172) oleh pemilik / koordinator — di luar wilayah analis | pemilik |
| `doc/uiux/DESIGN_SYSTEM.md` | Layar penuh pesanan, kartu antrian (ada di §6/§11 no. 7, 9 — perinci), badge status pesanan, lembar alasan | kl-uiux-expert |

### 12.2 Risiko

| # | Risiko | Dampak | Mitigasi |
|---|---|---|---|
| RK4-01 | Layar penuh tidak muncul / tidak berbunyi (Android 14 `USE_FULL_SCREEN_INTENT`, Xiaomi/Oppo/Vivo membunuh app, mode senyap, app di-*force stop*) | **Tinggi** — pesanan terlewat, pedagang kecewa | Purwarupa di HP sungguhan selama upgrade token berjalan (§0.4); H14 + pita peringatan; heads-up berbunyi berulang sebagai cadangan; polling saat app terbuka; notifikasi kedaluwarsa tanpa hukuman (PR-05); uji U4-40..47 di ≥ 3 merek. Catat: app yang di-*force stop* memang tidak menerima FCM (batas Android) |
| RK4-02 | Play Console menolak `USE_FULL_SCREEN_INTENT` untuk app non-telepon/alarm | Tinggi | Deklarasi "notifikasi pesanan waktu-nyata" (D4-06); bila ditolak → heads-up insistent (fungsi inti tetap) |
| RK4-03 | Upgrade Laravel Rust 0.5.0 → 0.7.0 (token resmi, KPT-172) memakan waktu atau memunculkan regresi | Sedang | Ikuti `docs/upgrade.md` 0.6.0 & 0.7.0 + uji regresi penuh sebelum endpoint bertoken dibuka; §0.4 (purwarupa, portal, domain, job berjalan paralel); cadangan Axum murni (CLAUDE.md) |
| RK4-04 | Ukuran melebihi L | Sedang | Dipecah 04a/04b (KPT-174); urutan potong §0.3 |
| RK4-05 | Tenggat meleset karena cron per menit / cron mati | Sedang | Pemeriksaan malas AT4-20; J4-01 idempoten; hitung mundur di app dari `response_deadline_at` server |
| RK4-06 | Balapan Terima vs Batal pembeli / dua HP pedagang | Sedang | Kunci baris + transisi sah (AT4-29), `PESANAN_DITUTUP` |
| RK4-07 | Pembeli iseng membanjiri pedagang | Sedang | Maks. 3 menunggu, 20/jam, total Rp1 juta, rekam jejak; PLAN-07 blokir |
| RK4-08 | Kebocoran alamat & nomor | Tinggi | Kontak hanya pesanan aktif, alamat hanya pedagang terkait & Admin (akses dicatat), retensi 90 hari (KPT-187), log tanpa isi |
| RK4-09 | Pedagang lupa Selesai → tingkat penyelesaian tidak terhitung, pesanan menggantung | Sedang | Pesanan yang belum final tidak dihitung (AT4-63), pengingat AT4-76, H58 |
| RK4-10 | Biaya FCM 0 tetapi kuota pesan data prioritas tinggi bisa diturunkan Android bila app sering tidak menampilkan notifikasi | Rendah | Selalu tampilkan notifikasi untuk pesan mendesak (kecuali sudah ditutup) |
| RK4-11 | Titik antar salah (pin digeser asal) | Sedang | Alamat teks + patokan wajib dibaca pedagang; telepon dari pesanan aktif; Lihat Rute |
| RK4-12 | Driver OTP `log` / nomor uji ikut ke server | **Tinggi** | Server menolak menyala di produksi (U4-64, D4-03) |

---

## 13. Keputusan pemilik produk — **DIPUTUSKAN** (2027-01-02)

Pemilik menyetujui seluruh rekomendasi analis KP4-01..KP4-16 termasuk KP4-04b; tercatat di [DECISION_LOG](../update-logs/DECISION_LOG.md) **KPT-174..190**. Pilihan alternatif tidak berlaku lagi. Terkait: KPT-172 (token lewat Laravel Rust 0.7.0) dan KPT-173 (MVP versi 1 = M3).

| # | Keputusan | KPT | Diterapkan di |
|---|---|---|---|
| KP4-01 | PLAN-04 **dipecah** menjadi 04a Inti (L) dan 04b Pelengkap (M), satu dokumen, status terpisah di ROADMAP | KPT-174 | §0.3, ROADMAP |
| KP4-02 | Lapak yang sedang **tersembunyi** (lokasi tidak terkirim > 10 mnt / belum menjawab "pindah tempat?") **tidak bisa dipesan** | KPT-175 | AT4-03, U4-03 |
| KP4-03 | Pesanan yang masih menunggu saat pedagang Istirahat / Berhenti Jualan **tetap bisa diterima** sampai tenggat habis | KPT-176 | AT4-21, SF4-1 |
| KP4-04 | Tingkat penyelesaian: penyebut = pesanan diterima yang sudah final; **GAGAL karena pembeli tidak datang tidak dihitung** (kecuali tanda dihapus Admin); batal "Pembeli minta batal" tidak dihitung | KPT-177 | AT4-63, SF4-3, BR-AMN-06 |
| KP4-04b | Pedagang boleh **Batalkan pesanan** dari Siap Diambil / Sedang Diantar — perluasan O12, bukan status baru | KPT-178 | AT4-28, SF4-2, E73, STATUS_FLOW v1.5 |
| KP4-05 | Nomor HP lawan transaksi terlihat selama pesanan **aktif termasuk Menunggu Konfirmasi**, hilang setelah final | KPT-179 | AT4-62 |
| KP4-06 | Pengingat "Pesanan ini sudah selesai?" 120 menit setelah diterima; parameter baru `pesanan.tanya_selesai_menit` (30–360) → 40 parameter | KPT-180 | AT4-76, J4-02, §5.3 |
| KP4-07 | Posisi pedagang tampil ke pembeli saat Sedang Diantar (UR-PSN-08) + geofence Mangkal dijeda, **di 04b**, kandidat potong kedua setelah hitung stok | KPT-181 | AT4-40..42 |
| KP4-08 | Alamat favorit (UR-AKN-06) di rilis 1 = **"alamat terakhir" di HP**, tanpa tabel server | KPT-182 | AT4-14 |
| KP4-09 | Tolak "Barangnya habis" menawarkan centang **tandai produk Habis sekaligus** (default tercentang) | KPT-183 | AT4-54, H52 |
| KP4-10 | Portal **W16/W17 (hanya lihat)** ditarik dari PLAN-08 ke PLAN-04; Admin **tidak** mengubah status pesanan di rilis 1 | KPT-184 | §6 |
| KP4-11 | Alasan `PESANAN_BATAL`: Pembeli minta batal · Bahan/barang habis · Tidak sempat membuat · Tidak bisa mengantar · Lainnya; `PESANAN_TOLAK` PLAN-01 dikonfirmasi | KPT-185 | §5.3 |
| KP4-12 | Batas keranjang maks. 20 jenis, 1–99 per barang, total ≤ Rp1.000.000 (konfigurasi teknis `.env`) | KPT-186 | AT4-02 |
| KP4-13 | Koordinat & catatan antar serta posisi pedagang di riwayat pesanan **dikosongkan setelah 90 hari** (alamat diringkas ke kelurahan), kecuali ada laporan terbuka | KPT-187 | J4-04 |
| KP4-14 | Uji lokal: polling + kotak notifikasi tanpa FCM, OTP mode log & nomor uji hanya di `APP_ENV=local`, HP lewat `adb reverse` / emulator | KPT-188 | §11 |
| KP4-15 | Satu **catatan pesanan** opsional ≤ 200 huruf (tanpa catatan per barang) | KPT-189 | AT4-16 |
| KP4-16 | Hitung stok tetap di 04b dan tetap fitur pertama yang dipotong (KPT-013 tidak berubah) | KPT-190 | §0.3, AT4-50..53 |

Asumsi teknis (tidak perlu keputusan pemilik, boleh dikoreksi tim): satu endpoint perintah E73 dengan `action`; kode pesanan 6 karakter; polling 10 dtk; 20 pesanan/jam per pembeli; undo Selesai 5 dtk; jeda geofence 10 mnt; penomoran E60–E76, H40–H59, W16–W17; versi spec 0.6.0.

---

## 14. Checklist

### 14.1 Checklist uji (untuk kl-qa)

**Pemesanan & checkout**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U4-01 | Tamu isi keranjang → Pesan → login OTP → kembali | H43 dengan keranjang utuh; belum ada pesanan sebelum Kirim |
| U4-02 | Tambah produk lapak lain | Dialog kosongkan keranjang |
| U4-03 | Pesan ke lapak ISTIRAHAT / OFFLINE / Keliling posisi 11 mnt lalu / Mangkal belum menjawab 6 mnt / NONAKTIF | 409 `LAPAK_TIDAK_MENERIMA` (NONAKTIF: 404) |
| U4-04 | Produk Habis / disembunyikan Admin / dihapus di keranjang | E60 `removed_items` + `BARANG_BERUBAH` pada E61 |
| U4-05 | Harga diubah pedagang antara E60 dan E61 | 422 `BARANG_BERUBAH` + ringkasan baru; tidak ada pesanan |
| U4-06 | Pesanan ke-4 saat 3 masih menunggu (lapak berbeda) | 409 `BATAS_PESANAN_MENUNGGU`; setelah satu dijawab, berhasil |
| U4-07 | E61 dikirim 2× dengan `client_request_id` sama (jaringan putus) | Satu pesanan, satu push; respons kedua 200 pesanan sama |
| U4-08 | Pesan di lapak sendiri | 422 `errors.seller_id` |
| U4-09 | 21 jenis / jumlah 100 / total Rp1.000.100 / catatan 201 huruf | 422 sesuai §7 |
| U4-10 | Ke-21 pesanan dalam 1 jam | 429 |

**Antar**

| # | Skenario | Hasil |
|---|---|---|
| U4-11 | `delivery_enabled` mati / "Bisa antar sekarang" mati / ISTIRAHAT | Pilihan Diantar tidak tampil (`delivery.available false` + alasan) |
| U4-12 | Titik antar 1,99 km / 2,01 km (radius 2) ; radius null → parameter | Diterima / "di luar jangkauan" |
| U4-13 | Pedagang mematikan "Bisa antar sekarang" setelah pratinjau, sebelum kirim | 422 `ANTAR_TIDAK_TERSEDIA` |
| U4-14 | Pembeli mengubah alamat tersimpan setelah pesan | Pesanan tetap memakai salinan |
| U4-15 | Ongkir lapak diubah setelah pesanan dibuat | Pesanan tetap ongkir lama |

**Respons & status pedagang**

| # | Skenario | Hasil |
|---|---|---|
| U4-20 | Terima 4:59 / 5:01 setelah dibuat (job belum jalan) | DIPROSES / 409 `PESANAN_KEDALUWARSA`, status KEDALUWARSA, push ke pembeli |
| U4-21 | Tidak dijawab, J4-01 jalan | KEDALUWARSA, push pembeli + notifikasi pedagang tanpa nada menyalahkan; penyelesaian tidak berubah |
| U4-22 | Tolak tiap alasan; `TIDAK_BISA_ANTAR` pada pesanan AMBIL | DITOLAK + push; 422 |
| U4-23 | Pembeli batal saat menunggu; saat DIPROSES | DIBATALKAN + `PESANAN_DITUTUP` ke pedagang / 409 + keterangan hubungi pedagang |
| U4-24 | Terima & Batal pembeli bersamaan (100 ms) | Satu menang; yang lain 409 + status terbaru; riwayat konsisten |
| U4-25 | Siap Diambil pada ANTAR; Antar Sekarang pada AMBIL | 409 `TRANSISI_TIDAK_SAH` |
| U4-26 | Selesai langsung dari DIPROSES; dari SIAP_DIAMBIL; dari SEDANG_DIANTAR | SELESAI; hitungan penyelesaian naik |
| U4-27 | Tidak Datang 29 mnt / 30 mnt setelah Siap Diambil; ubah `tunggu_ambil_menit` di W09 di antaranya | 409 `BELUM_WAKTUNYA` / GAGAL; batas memakai nilai saat O13 (AT-10) |
| U4-28 | Tidak Ditemui dengan GPS mati | GAGAL, riwayat "tanpa posisi" |
| U4-29 | Batalkan dari DIPROSES alasan Pembeli minta batal / Bahan habis | Penyelesaian tidak turun / turun |
| U4-30 | Batalkan dari SIAP_DIAMBIL / SEDANG_DIANTAR (KPT-178) alasan Pembeli minta batal / lainnya; Batalkan dari SELESAI / GAGAL | DIBATALKAN, stok kembali, posisi antar dihapus, penyelesaian tidak turun / turun; dari status final → 409 `TRANSISI_TIDAK_SAH` |
| U4-31 | Perintah diulang 3× (ketuk ganda / ulang otomatis) | 200 keadaan sama, satu riwayat, satu push |
| U4-32 | Pesanan lapak lain / token `pembeli` di `/seller/orders/*` | 404 / 403 |
| U4-33 | Berhenti Jualan dengan 2 pesanan aktif; tanpa pesanan | H58 / langsung berhenti; pesanan tetap bisa diselesaikan setelah OFFLINE |
| U4-34 | Admin menonaktifkan lapak saat ada pesanan DIPROSES & MENUNGGU | DIPROSES bisa diselesaikan; MENUNGGU kedaluwarsa normal; lapak hilang dari E30 |

**Tawaran ambil sendiri [04b]**

| # | Skenario | Hasil |
|---|---|---|
| U4-35 | Tolak `TIDAK_BISA_ANTAR` → Ambil Sendiri 1 ketukan | Pesanan pengganti AMBIL, ongkir 0, `replaces_order_id`, layar penuh "Pengganti…"; tidak dihitung batas menunggu |
| U4-36 | Ambil Sendiri setelah 15 mnt / setelah pedagang Berhenti / Istirahat | 409 `TAWARAN_BERAKHIR` / `LAPAK_TIDAK_MENERIMA` |
| U4-37 | Satu barang habis di antaranya / harga naik | 422 `BARANG_BERUBAH` → H43 |
| U4-38 | Ambil Sendiri 2× ; Tidak jadi lalu Ambil Sendiri | Satu pengganti / `TAWARAN_BERAKHIR` |
| U4-39 | Penolakan `TIDAK_BISA_ANTAR` | Tidak memengaruhi penyelesaian |

**Notifikasi & layar penuh (HP sungguhan, ≥ 3 merek termasuk Xiaomi/Oppo/Vivo, Android 8 & 14)**

| # | Skenario | Hasil |
|---|---|---|
| U4-40 | HP terkunci, layar mati, app di latar | Layar penuh di atas layar kunci + bunyi berulang + getar ≤ 10 dtk setelah pesanan dibuat |
| U4-41 | App di-*swipe* dari daftar terbaru | Sama dengan U4-40 (FCM prioritas tinggi) |
| U4-42 | Izin layar penuh ditolak (Android 14) | Heads-up berbunyi berulang; pita peringatan di Beranda |
| U4-43 | Mode senyap / Jangan Ganggu | Perilaku dicatat; H14 menjelaskan; tidak crash |
| U4-44 | Tutup X | Bunyi berhenti, status tetap, kartu di antrian, hitung mundur berjalan (BR-PSN-10) |
| U4-45 | Pembeli batal saat HP berbunyi; pesanan kedaluwarsa saat berbunyi | Bunyi berhenti, notifikasi hilang ≤ 10 dtk |
| U4-46 | Dua HP satu akun pedagang; satu membuka | HP lain berhenti berbunyi |
| U4-47 | 3 pesanan masuk dalam 30 dtk | Satu layar penuh "3 pesanan menunggu", satu bunyi |
| U4-48 | Semua `kind` §8 ke app yang benar saja, tersimpan di E13, tujuan ketuk benar | Sesuai |

**Privasi, penyelesaian, zona, data**

| # | Skenario | Hasil |
|---|---|---|
| U4-50 | E63/E72 setelah SELESAI | `contact: null` |
| U4-51 | Pedagang lain / pembeli lain membuka id pesanan | 404 |
| U4-52 | Lapak 9 pesanan diterima / 10 (8 selesai, 1 GAGAL pembeli, 1 batal alasan bahan habis) | "Pedagang baru" / "88% pesanan selesai" (8 ÷ 9, GAGAL tidak dihitung) — sesuai KPT-177 |
| U4-53 | J4-03 setelah 31 hari | Jendela bergeser; E30/E31 ikut ≤ 15 dtk |
| U4-54 | Lapak WITA, pembeli WIB | Waktu pesanan berlabel WITA di app Pembeli; riwayat pedagang per hari WITA |
| U4-55 | J4-04 pada pesanan 91 hari | Koordinat & catatan kosong; alamat diringkas; riwayat posisi kosong |
| U4-56 | Rekam jejak di layar penuh = `buyer_record` tersalin | Sesuai AT4-60 |

**Stok [04b]**

| # | Skenario | Hasil |
|---|---|---|
| U4-57 | Stok 2, pesan 3 | 422 tanpa angka |
| U4-58 | Stok 2, dua pesanan 2 menunggu; Terima keduanya | Pertama berhasil (stok 0, Habis otomatis), kedua 409 `STOK_TIDAK_CUKUP` |
| U4-59 | Batalkan / Tidak Datang setelah potong | Stok kembali; Tersedia otomatis hanya bila Habis karena stok 0 |
| U4-60 | Tolak "Barangnya habis" + centang | DITOLAK + produk Habis |

**Kontrak, keamanan, uji lokal, kegunaan**

| # | Skenario | Hasil |
|---|---|---|
| U4-61 | Uji kontrak E60–E76 (+ perubahan E21, E30/E31) terhadap `openapi.yaml` 0.6.0 | 0 perbedaan; klien Dart & TS di-generate tanpa edit manual |
| U4-62 | Transisi di luar tabel lewat API langsung (mis. SELESAI → DIPROSES) | 409 |
| U4-63 | Log aplikasi & Nginx setelah 20 pesanan | Tanpa nomor HP, alamat, koordinat, token |
| U4-64 | Server dinyalakan dengan `APP_ENV=production` + `OTP_DRIVER=log` / `OTP_TEST_NUMBERS` terisi / `PUSH_DRIVER=log`; `pesanan:simulasi` di produksi | Server menolak menyala (pesan jelas) / perintah ditolak |
| U4-65 | Mode polling (`PUSH_DRIVER=log`): pesanan dari `pesanan:simulasi` saat Beranda terbuka | Layar penuh + bunyi ≤ 10 dtk |
| U4-66 | HP lewat `adb reverse`, server `127.0.0.1:8000` | App terhubung; port 8000 tidak terlihat dari perangkat lain di Wi-Fi |
| U4-67 | Pembeli awam memesan 2 barang untuk diambil | ≤ 1 menit tanpa bantuan |
| U4-68 | Pedagang awam: Terima → Siap Diambil → Selesai | 3 ketukan, tanpa dialog |
| U4-69 | Tab & tombol PLAN berikutnya (Open PO, request, Laporkan, Blokir, sanggah) | Tidak tampil (AT-27) |

### 14.2 Checklist deploy (untuk kl-devops)

Prasyarat tetap PLAN-01 D00: server lama hanya uji coba internal dengan data dummy; **pilot M3 dengan pedagang sungguhan hanya di server bersih** (RM-8).

| # | Item |
|---|---|
| D4-01 | Migration §5.1–5.2 + seed `PESANAN_BATAL` (idempoten) + parameter `pesanan.tanya_selesai_menit` (KPT-180); tanpa PostGIS, tanpa superuser; 04a/04b boleh terpisah |
| D4-02 | `.env` / `.env.example` (tanpa nilai rahasia): `PUSH_DRIVER`, `FCM_PROJECT_ID`, `FCM_CREDENTIALS_PATH` (file di luar repo, mode 600), `ORDER_MAX_LINES=20`, `ORDER_MAX_QTY=99`, `ORDER_MAX_TOTAL=1000000`, `ORDER_RATE_PER_HOUR=20`, `ORDER_POLL_SECONDS=10`, `ORDER_PRIVATE_RETENTION_DAYS=90`, `GEOFENCE_PAUSE_AFTER_DELIVERY_MINUTES=10` (nama akhir mengikuti kl-api) |
| D4-03 | **Pengaman produksi:** `OTP_DRIVER=whatsapp`/`sms`, `OTP_TEST_NUMBERS` kosong, `PUSH_DRIVER=fcm`; server menolak menyala bila tidak (U4-64) |
| D4-04 | Cron `schedule:run` tiap menit + worker antrian aktif; J4-01..05 terdaftar & tercatat jalan; pantau antrian push tidak menumpuk (pesanan baru harus terkirim ≤ 10 dtk) |
| D4-05 | Proyek Firebase: app Android `id.kakilima.merchant` & `id.kakilima.customer` + flavor `.dev`; `google-services.json` **tidak di-commit** (secret CI / lokal); service account server dengan hak kirim FCM saja |
| D4-06 | **Play Console app Pedagang:** deklarasi `USE_FULL_SCREEN_INTENT` (alasan: pesanan masuk waktu-nyata, batas jawab 5 menit) + video; Data Safety: nomor HP & alamat antar dibagikan ke pihak transaksi, tidak dijual |
| D4-07 | Nginx/aplikasi: body E60/E61/E73/E74 tidak dicatat (alamat, koordinat) |
| D4-08 | `pesanan:simulasi` & seeder DU4 hanya dev/staging |
| D4-09 | Panduan lokal §11 ditulis di `deploy/` / README dev: 3 proses, `adb reverse`, emulator `10.0.2.2`, network security config flavor dev, larangan bind `0.0.0.0` |
| D4-10 | Rollback: fitur pesanan diaktifkan hanya setelah app versi pendukung terbit (`APP_MIN_VERSION_*`); migration 04b dapat di-rollback di staging |
| D4-11 | Uji pasca-deploy (server uji coba): pesanan dari HP flavor dev lewat HTTPS, push FCM nyata ke HP terkunci, J4-01 mengubah pesanan uji, 3 aplikasi lain tetap normal |

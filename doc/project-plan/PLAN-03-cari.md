# PLAN-03 Cari

| | |
|---|---|
| Status | **Disetujui** — KP3-01..KP3-14 diputuskan pemilik 2026-12-31 sesuai rekomendasi analis (KPT-121..KPT-134, §12). Belum mulai implementasi |
| Versi | **1.2 (2027-01-01)** |
| Riwayat | 1.2 (2027-01-01): penyesuaian dengan implementasi Tahap A & keputusan PLAN-02 — U3-11 `q` hanya spasi = tanpa kata kunci (200); pesan 422 E30/E31 sesuai kode (§7.4); foto lapak/tempat/produk dari salinan publik PLAN-02 (KPT-158, AT3-20); catatan C3-04 lintas tengah malam (KPT-142) & C3-05 foto boleh kosong (KPT-136). Kontrak spec 0.4.0 tidak berubah · 1.1 (2026-12-31): KP3-01..14 DIPUTUSKAN (KPT-121..134), label "menunggu pemilik" dihapus dari §3.2 dst., KP3-12 mengonfirmasi posisi pedagang keliling tetap persis, rujukan ke [PLAN-02](PLAN-02-lapak.md) untuk antarmuka C3-01..C3-05, catatan BUG-005 · 1.0 (2026-12-31): draf awal |
| Ukuran | M (Tahap A ≈ S; Tahap B menunggu PLAN-02) |
| Ketergantungan | PLAN-01 (selesai sebagian: endpoint publik, batas laju tamu, `tbm_seller_spots`, `tbm_areas`); **[PLAN-02 Lapak](PLAN-02-lapak.md)** (sesi, lokasi live, jadwal, katalog — direncanakan 2026-12-31, memuat C3-01..C3-05 di PLAN-02 §5.4); token login (KPT-119) hanya untuk E33 |
| Acuan | [USER_REQUIREMENTS.md](USER_REQUIREMENTS.md) v1.4 · [USER_STORY.md](USER_STORY.md) · [ROADMAP.md](ROADMAP.md) §1.3–1.5 · [PLAN-01](PLAN-01-fondasi.md) v1.5 (§5, §7.1, §7.1a, §5.4, §12.3) · [BP-04](../bpmn/BP-04-cari-pedagang.md) · [STATUS_FLOW](../bpmn/STATUS_FLOW.md) §3 · [DECISION_LOG](../update-logs/DECISION_LOG.md) KPT-107, 108, 117, 118, 119, *(v1.2)* 136, 142, 158 · [DESIGN_SYSTEM](../uiux/DESIGN_SYSTEM.md) §6, §12.4 · mockup `21-plan01-app-pembeli.html` · `web/kakilima/openapi/openapi.yaml` 0.3.1 |
| Pelaksana | kl-uiux-expert → kl-api (spec dulu) → kl-db → kl-api → kl-mobile (app Pembeli + `kakilima_core`) → kl-qa → kl-tech-writer → kl-devops |

**Penomoran (agar tidak bentrok dengan PLAN-02 yang dikerjakan berdekatan):** endpoint **E30–E39** (E21–E29 dicadangkan untuk PLAN-02), layar HP **H30–H39** (H16–H29 untuk PLAN-02), aturan turunan **AT3-xx**, uji **U3-xx**, deploy **D3-xx**, risiko **RK3-xx**, keputusan pemilik **KP3-xx**, antarmuka data yang diminta dari plan lain **C3-xx**.

---

## 0. Ringkasan & ketergantungan (baca dulu)

### 0.1 Isi singkat

Pembeli (tamu maupun sudah masuk) membuka app Pembeli dan langsung melihat **peta + daftar pedagang di sekitar** (pusat = lokasi HP atau daerah pilihan H15), urut jarak. Pembeli bisa mencari kata kunci ("bakso"), memilih kategori dan filter sederhana, membuka **Detail Lapak** (profil, status, "Biasanya di sini" + jadwal, katalog, tombol telepon/WA, Rute). Tidak ada pemesanan di plan ini (PLAN-04). Empat endpoint baru: tiga publik (GET, tanpa token) dan satu bertoken (kontak pedagang).

### 0.2 Apa yang sudah ada vs yang belum

| Data / fitur yang dibutuhkan | Sudah ada (PLAN-01) | Dibuat oleh |
|---|---|---|
| Profil lapak: nama, kategori, tipe, foto, `show_contact`, `delivery_enabled/fee/radius_km`, `delivery_available_now`, `timezone`, `selling_status` | Ya (`tbm_seller_profiles`, migration 000600) | — |
| Tempat mangkal tersimpan: nama, alamat, patokan, foto, lat/lng, `area_code`, `custom_area_name`, index `(lat, lng)` | Ya (`tbm_seller_spots`, migration 000700; diisi Admin di W04) | — |
| Wilayah resmi + titik pusat (H15/E19) | Ya (`tbm_areas`) | — |
| Endpoint publik + batas laju jelajah tamu (IP 60/menit, `X-Install-Id` 30/menit, 2.000/hari) | Ya (middleware `guest_browse_ip`, `guest_browse_install`) | — |
| Haversine + bounding box | Ya (`src/domain/geo.rs`) | — |
| **Mode jualan, posisi live, waktu posisi, waktu keluar radius, tempat yang sedang dipakai** | Tidak | **PLAN-02** |
| **Jadwal per tempat mangkal** | Tidak | **PLAN-02** |
| **Katalog produk (nama, harga, satuan, foto, Tersedia/Habis, disembunyikan Admin)** | Tidak | **PLAN-02** |
| Sesi berjalan sungguhan (Mulai/Berhenti Jualan) | Tidak (`selling_status` selalu `OFFLINE`) | **PLAN-02** |
| Tingkat penyelesaian | Tidak (belum ada pesanan) | PLAN-04 — sebelum itu semua lapak tampil "Pedagang baru" |
| Terima Open PO | Tidak | PLAN-05 |
| Token login pembeli | Tidak (Laravel Rust 0.5.0 belum punya PAT, **KPT-119**, tunggu s/d 11 Jan 2027) | PLAN-01 (sisa) |

### 0.3 Bagian yang bisa dikerjakan **sebelum** PLAN-02 selesai

| Bagian | Bisa sekarang? | Catatan |
|---|---|---|
| Keputusan pemilik §12 (KP3) | **Selesai** | Diputuskan 2026-12-31 (KPT-121..134) |
| Mockup H06 (isi), H30, H32, H33 + bentuk pin "Biasanya di sini" & Istirahat | **Ya** | kl-uiux-expert; data contoh boleh fiktif |
| Kontrak API E30–E33 di `openapi.yaml` (versi 0.4.0) | **Ya** | Bentuk respons di §7 tidak bergantung nama kolom PLAN-02; field yang datanya belum ada diberi nilai kosong/`null` yang sah |
| **Tahap A backend**: E30 & E31 dengan data PLAN-01 saja — pedagang TERVERIFIKASI yang punya tempat mangkal tersimpan tampil sebagai **"Biasanya di sini"** (presence `USUAL`); kata kunci pada nama lapak & kategori; filter kategori, radius, cara jualan (berdasar tipe lapak) | **Ya** | Memberi hasil nyata: Admin sudah bisa mendaftarkan pedagang + titik mangkal di W04, jadi peta pembeli langsung berisi |
| **Tahap A mobile**: peta, pin, daftar, cari & filter, Detail Lapak, navigasi ke tempat mangkal, H15 teks bebas | **Ya** | Terhadap E30/E31 nyata; bagian live & katalog memakai data palsu (fixture) di lapisan repository app, **bukan** mengedit klien hasil generate |
| Uji kinerja haversine dengan 10.000 lapak dummy (tempat tersimpan) | **Ya** | Membuktikan NFR-02 untuk bagian `USUAL` lebih awal |
| E33 kontak + gerbang "Masuk dulu" | **Spec & mockup ya; implementasi tidak** | Butuh token (KPT-119). Lihat §0.5 |

### 0.4 Bagian yang **harus menunggu**

| Bagian | Menunggu | Alasan |
|---|---|---|
| Pin live (presence `LIVE`), bentuk pin per mode, aturan sembunyi BR-LOK-02 / BR-LOK-08, status Istirahat | PLAN-02 data sesi + API sesi pedagang (C3-01..C3-03) | Tanpa sesi, tidak ada pedagang yang sedang berjualan |
| Filter cara jualan berdasar **mode saat ini**, filter "Bisa diantar" | PLAN-02 (mode & sakelar "Bisa antar sekarang" diisi saat sesi) | Kolom `delivery_available_now` ada, tetapi hanya bermakna saat BERJUALAN |
| Jadwal di "Biasanya di sini" | PLAN-02 `tbm_seller_spot_schedules` (C3-04) | Sebelum itu tampil "Jadwal tidak tetap" |
| E32 katalog, kata kunci pada nama produk | PLAN-02 `tbm_products` (C3-05) | — |
| Pembaruan posisi berkala (polling) di peta | PLAN-02 pengiriman lokasi keliling | — |
| Angka "x% pesanan selesai" | PLAN-04 (C3-06) | Sampai itu semua "Pedagang baru" (BR-AMN-06) |
| Filter "Terima Open PO" | PLAN-05 (C3-07) | Disembunyikan sampai ada (AT-27 pola PLAN-01) |
| E33 kontak, gerbang login | Token login (KPT-119) | — |

### 0.5 Urutan yang diusulkan (paling cepat memberi hasil)

```mermaid
flowchart LR
    K["KP3 diputuskan 2026-12-31"] --> P2["kl-system-analyst menulis PLAN-02<br/>(selesai 2026-12-31, memuat antarmuka C3-01..C3-05)"]
    K --> UX["kl-uiux: mockup PLAN-03"]
    K --> SPEC["kl-api: spec 0.4.0 E30-E33"]
    SPEC --> A["Tahap A: E30/E31 data PLAN-01<br/>+ app Pembeli peta, cari, Detail Lapak"]
    UX --> A
    P2 --> P2I["PLAN-02 diimplementasikan<br/>(sesi, lokasi, jadwal, katalog)"]
    A --> B["Tahap B: LIVE, sembunyi BR-LOK-02/08,<br/>filter mode & antar, E32 katalog, jadwal, polling"]
    P2I --> B
    TOK["Token login (KPT-119, s/d 11 Jan 2027)"] --> C["Tahap C: E33 kontak + gerbang Masuk dulu"]
    B --> M2(("M2 Pedagang bisa jualan"))
    C --> M2
```

Urutan kerja (**DIPUTUSKAN KP3-13, KPT-133**):
1. **PLAN-02 direncanakan sekarang juga, sebelum implementasi PLAN-03 Tahap B.** PLAN-02 berukuran L dan menjadi jalur kritis M2; perencanaannya tidak perlu menunggu PLAN-03. PLAN-02 wajib memenuhi antarmuka data §5.2 (C3-01..C3-05) agar PLAN-03 tidak perlu diubah ulang. *(v1.1: sudah ditulis — [PLAN-02-lapak.md](PLAN-02-lapak.md) §5.4 memetakan C3-01..C3-05.)*
2. **PLAN-03 Tahap A dikerjakan paralel** dengan perencanaan & awal implementasi PLAN-02 (sesuai ROADMAP §1.1 "PLAN-02 dan PLAN-03 boleh paralel sebagian"). Hasilnya: peta pembeli berisi data nyata dari pedagang yang didaftarkan Admin, dan layar pembeli sudah teruji sebelum sesi jualan ada.
3. Tahap B dimulai begitu migration + API sesi PLAN-02 tersedia (tidak perlu menunggu seluruh UI app Pedagang PLAN-02 selesai; data sesi bisa disuntik lewat seeder dev).
4. Tahap C mengikuti token login; bila token resmi tidak terbit sampai 11 Jan 2027, token buatan sendiri (KPT-119) juga membuka Tahap C.

---

## 1. Latar & referensi

Pembeli perlu tahu **siapa berjualan di dekatnya sekarang, menjual apa, dan di mana biasanya mangkal**. PLAN-03 mengisi peta kerangka H06 dari PLAN-01 dan menjadi pintu masuk semua transaksi berikutnya (PLAN-04..06).

| Kode | Isi | Bagian di plan ini |
|---|---|---|
| P1 | Melihat lokasi terkini pedagang yang sedang berjualan & apa yang dijual | §3, §7 E30/E31, H06 |
| P2 | Mencari pedagang sesuai kebutuhan | §3 AT3-06..AT3-09, H30 |
| P3 | Melihat tempat mangkal | §3 AT3-04, AT3-12, H32 |
| P4 | Melihat dagangan: foto, harga, ketersediaan, deskripsi | E32, H32, H33 |
| UR-CARI-01..05, 07, 08 | Peta, kartu, cari & filter, daftar urut jarak, "Biasanya di sini", navigasi, telepon/WA | §3, §7, §9 |
| UR-KAT-04, 06 | Katalog; produk Habis abu-abu | E32, H33 |
| UR-AMN-05 (tampil) | Tingkat penyelesaian di kartu | AT3-14, C3-06 |
| BR-LOK-02, 04, 08 | Visibilitas & posisi live | AT3-01..AT3-03 |
| BR-PSN-03 | Syarat *Diantar* (untuk penanda & filter) | AT3-10 |
| BR-AKN-03, 07; KPT-118 | Kontak pedagang, tamu | AT3-15, AT3-16 |
| BR-WKT-04 | Label zona jam jadwal | AT3-12 |
| NFR-02, 05, 06 | Kinerja, HP kelas bawah, privasi | §5.4, AT3-17..AT3-19 |
| BP-04 | Proses cari pedagang | §4 |

**Catatan T5–T7:** ROADMAP §1.3 mewajibkan T5–T7 dijawab sebelum PLAN-03. Ketiganya **sudah diputuskan 2026-11-20 (R22)**: T5 "x% pesanan selesai" tampil setelah ≥ `amn.tampil_penyelesaian_min_pesanan` (10) pesanan diterima, sebelumnya "Pedagang baru"; T6 tombol telepon/WA tampil di Detail Lapak sebelum ada pesanan, bisa dimatikan pedagang, default tampil; T7 satu ilustrasi gerobak umum di rilis 1. Plan ini memakainya apa adanya (AT3-14, AT3-15, AT3-20). *(v1.1)* Catatan ROADMAP §1.3 baris PLAN-03 sudah diberi keterangan "T5–T7 sudah diputuskan 2026-11-20 (R22)".

**Catatan BUG-005 (v1.1):** perbaikan BUG-005 (varian teks pesan WhatsApp saat `kontak.wa_admin` kosong) **tidak relevan** untuk PLAN-03 — itu pesan tautan aplikasi jalur A di PLAN-01 §8.1 dan dicatat di sana. Teks WhatsApp PLAN-03 (E33, KPT-130) tidak memuat kontak Admin.

---

## 2. Ruang lingkup

### 2.1 Masuk lingkup

| # | Item |
|---|---|
| L1 | Peta + daftar pedagang sekitar di Beranda app Pembeli (H06), pusat = lokasi HP atau daerah H15, radius awal `cari.radius_default_km` |
| L2 | Pin dibedakan **mode saat ini** (Keliling / Mangkal, DESIGN_SYSTEM §12.4) + pin "Biasanya di sini" untuk yang tidak berjualan |
| L3 | Kata kunci (nama lapak, kategori, nama produk) + filter: kategori, radius, cara jualan, bisa diantar. Filter "Terima Open PO" menyusul PLAN-05 |
| L4 | Detail Lapak: profil, status & mode, jarak, tingkat penyelesaian / "Pedagang baru", info antar & ongkir, "Biasanya di sini" (tempat, patokan, foto, jadwal + label zona), katalog |
| L5 | Detail produk (lembar bawah): foto, harga, satuan, deskripsi, Tersedia/Habis |
| L6 | Tombol **Rute** (intent Google Maps) ke posisi live atau tempat mangkal |
| L7 | Tombol **Telepon / WhatsApp** bila `show_contact`; tamu → "Masuk dulu" (KPT-118) |
| L8 | Pembaruan posisi berkala saat layar peta / Detail Lapak terbuka (polling) |
| L9 | H15: isian teks bebas opsional untuk label daerah pembeli (KPT-117, D-02 PLAN-01) |
| L10 | Uji kinerja NFR-02 dengan data dummy |

### 2.2 Di luar lingkup

| Item | Plan |
|---|---|
| Keranjang, tombol "Pesan", pilih Ambil/Antar | PLAN-04 (bar bawah Detail Lapak di PLAN-03 belum punya tombol pesan, AT-27) |
| Open PO & filter "Terima Open PO" | PLAN-05 |
| Tombol request barang di Detail Lapak | PLAN-06 |
| Favorit pedagang + notifikasi | Rilis 2 (UR-CARI-06) |
| Rating & ulasan | Rilis 2 |
| Riwayat jejak/rute pedagang | Tidak pernah di API publik (NFR-06) |
| Peta sebaran di portal Admin | PLAN-08 |
| Pratinjau "lapak saya seperti dilihat pembeli" di app Pedagang | Usulan rilis 2 |
| Pencarian sinonim/salah ketik ("mi" = "mie") | Usulan rilis 2 (pakai `pg_trgm` bila disetujui) |

---

## 3. Aturan bisnis yang berlaku

### 3.1 Aturan dari USER_REQUIREMENTS

| ID | Aturan | Penerapan |
|---|---|---|
| BR-LOK-02 | Keliling tanpa pembaruan > `lokasi.sembunyi_menit` tidak ditampilkan, tanpa penanda usang | AT3-02 |
| BR-LOK-04 | Di luar sesi hanya tempat tersimpan + jadwal; posisi live tidak pernah tampil | AT3-04 |
| BR-LOK-08 | Mangkal keluar radius dan tidak menjawab > `lokasi.pindah_sembunyi_menit` → disembunyikan, tampil lagi saat dijawab | AT3-02 |
| BR-LOK-05, BR-AKN-02 | Hanya TERVERIFIKASI; NONAKTIF tidak tampil | AT3-01 |
| BR-PSN-01, 03 | Pesanan langsung hanya saat BERJUALAN; *Diantar* bila melayani antar + "Bisa antar sekarang" + dalam radius | AT3-10 (penanda & filter saja; validasi pesanan di PLAN-04) |
| BR-STK-01, UR-KAT-04 | Tersedia/Habis; Habis abu-abu, tidak bisa dipesan langsung | E32, H33 |
| BR-AMN-06 | Tingkat penyelesaian, "Pedagang baru" di bawah ambang | AT3-14 |
| BR-AKN-03, BR-AKN-07, NFR-06 | Kontak bisa dimatikan; tamu boleh melihat; tanpa nomor untuk tamu | AT3-15, AT3-16 |
| BR-WKT-04 | Label zona untuk pembeli beda zona | AT3-12 |
| BR-AMN-03 | Pembeli diblokir tetap bisa melihat peta & katalog | Tidak ada pemeriksaan blokir di E30–E32 |

### 3.2 Aturan turunan PLAN-03 (aturan bisnis bertanda KP3 sudah diputuskan pemilik 2026-12-31; sisanya keputusan analis yang dapat dikoreksi tim)

| ID | Aturan |
|---|---|
| AT3-01 | **Lapak yang boleh tampil** di E30–E33: `verification_status = TERVERIFIKASI`, profil tidak dihapus, akun pemilik tidak dinonaktifkan (`tbm_users.deactivated_at IS NULL`, AT-08), kategori boleh nonaktif (AT-09). Selain itu E31–E33 menjawab **404 `TIDAK_DITEMUKAN`** (tidak membedakan "ada tapi disembunyikan") |
| AT3-02 | **Presence** (dihitung, **bukan status** — STATUS_FLOW tidak berubah): `LIVE` bila `selling_status ∈ {BERJUALAN, ISTIRAHAT}` **dan** posisi segar: mode KELILING → `location_at ≥ now − lokasi.sembunyi_menit`; mode MANGKAL → `left_spot_at IS NULL` **atau** `left_spot_at ≥ now − lokasi.pindah_sembunyi_menit`. Selain itu `USUAL` (bila punya tempat tersimpan dalam radius) atau tidak tampil. Parameter dibaca **saat permintaan** (parameter perilaku tampilan, AT-10 kalimat kedua) |
| AT3-03 | **Lapak yang tersembunyi oleh BR-LOK-02/08** diperlakukan sama dengan **Tidak Berjualan** untuk pembeli: pin live hilang; bila punya tempat tersimpan dalam radius tampil sebagai "Biasanya di sini"; Detail Lapak menampilkan "Tidak sedang berjualan". Tidak ada penanda "lokasi usang" *(KP3-02, KPT-122)* |
| AT3-04 | **Lapak tidak berjualan** (OFFLINE atau AT3-03) yang punya tempat mangkal tersimpan tampil di peta & daftar sebagai **"Biasanya di sini"** dengan pin redup, **setelah** semua lapak yang sedang berjualan *(KP3-01, KPT-121)*. Yang tidak punya tempat tersimpan tidak tampil di E30 (tetap bisa dibuka lewat E31 bila id diketahui) |
| AT3-05 | **Satu baris per lapak.** `LIVE` memakai posisi live (Keliling: posisi terakhir; Mangkal: koordinat tempat yang sedang dipakai). `USUAL` memakai **tempat tersimpan terdekat** dengan pusat pencarian (jadwal hari ini didahulukan bila jaraknya sama ±50 m). Detail Lapak menampilkan **semua** tempat tersimpan (maks. 5, urut: jadwal cocok hari ini → utama → `last_used_at` terbaru) |
| AT3-06 | **Pusat & radius.** Pusat = lokasi HP (izin "saat dipakai") atau titik pusat daerah H15. Radius pilihan **1 / 3 / 5 km**, awal `cari.radius_default_km` (3); server membatasi ke maks. **2 × `cari.radius_default_km`** (PLAN-01 §7.1a) tanpa error — nilai yang dipakai dikembalikan di `meta.radius_km` *(KP3-06, KPT-126)* |
| AT3-07 | **Urutan:** `LIVE` lebih dulu, lalu `USUAL`; di dalam tiap kelompok urut jarak naik; jarak sama → `business_name` (UR-CARI-04). Peta dan daftar memakai hasil yang sama |
| AT3-08 | **Batas hasil:** maks. **50** lapak per permintaan (§7.1a). Tanpa paginasi halaman: peta butuh semua pin sekaligus dan data bergerak membuat paginasi offset tidak konsisten. Bila lebih dari 50, `meta.has_more = true` dan app menampilkan "Menampilkan 50 terdekat — perkecil radius atau tambah kata kunci" |
| AT3-09 | **Kata kunci:** 2–40 huruf setelah dirapikan (huruf kecil, spasi ganda → satu, tanpa tanda baca di tepi). Cocok bila terkandung (`ILIKE %q%`) di **nama lapak**, **nama kategori**, atau **nama produk** yang tidak dihapus & tidak disembunyikan Admin (produk: Tahap B). Kata kunci **tidak** dicocokkan ke nama tempat/daerah di rilis 1 (pencarian sudah berpusat lokasi) *(KP3-11, KPT-131)*. Produk yang cocok dikembalikan sebagai `matched_products` (maks. 3 nama) agar pembeli tahu alasannya ("Ada: Bakso urat") |
| AT3-10 | **"Bisa diantar"** (penanda di kartu & filter) = presence `LIVE` **dan** `selling_status = BERJUALAN` (bukan Istirahat) **dan** `delivery_enabled` **dan** `delivery_available_now` **dan** jarak ≤ `delivery_radius_km` (null → `pesanan.radius_antar_default_km`). Lapak `USUAL` tidak pernah "bisa diantar". Jarak memakai pusat yang dibulatkan (AT3-17) sehingga hanya petunjuk; PLAN-04 memvalidasi ulang dengan titik antar sebenarnya *(KP3-05, KPT-125)* |
| AT3-11 | **Filter cara jualan** (Semua / Keliling / Mangkal): `LIVE` disaring berdasar **mode saat ini**; `USUAL` berdasar **tipe lapak** (`KEDUANYA` cocok dengan keduanya) — tafsiran BP-04 v1.2 *(KP3-03, KPT-123)* |
| AT3-12 | **Jadwal "Biasanya di sini"** dikirim dalam jam setempat lapak + `timezone` + `timezone_label`; app menampilkan label zona hanya bila zona HP berbeda (BR-WKT-04). Ringkas per hari ("Sen–Jum 16.00–21.00", hari ini ditebalkan). Tanpa jadwal: **"Jadwal tidak tetap"** |
| AT3-13 | **Istirahat:** tetap tampil (STATUS_FLOW S2) dengan chip "Istirahat" dan teks "Belum menerima pesanan"; pin memakai bentuk mode + tanda istirahat (kl-uiux) |
| AT3-14 | **Tingkat penyelesaian:** bila pesanan diterima sepanjang waktu < `amn.tampil_penyelesaian_min_pesanan` → "Pedagang baru"; selain itu "x% pesanan selesai · dari n pesanan" (BR-AMN-06). Sampai PLAN-04 selesai, semua lapak "Pedagang baru" (`completion.is_new = true`) |
| AT3-15 | **Kontak:** E30–E32 **tidak pernah** memuat nomor HP (siapa pun pemanggilnya), hanya `contact_available` (= `show_contact`). Nomor hanya lewat **E33** (token scope `pembeli`). Tamu mengetuk Telepon/WA → lembar "Masuk dulu" → setelah login kembali ke Detail Lapak dan aksi dilanjutkan (AT-20, KPT-118). `show_contact = false` → tombol tidak tampil. Selama token login belum ada (KPT-119), tombol Telepon/WA **disembunyikan** dan otomatis tampil di Tahap C *(KP3-14, KPT-134)* |
| AT3-16 | **Tamu vs masuk:** E30–E32 memberi respons **identik** untuk tamu dan pembeli yang masuk (token diabaikan), sehingga bisa di-cache bersama. Batas laju memakai **bucket jelajah tamu** yang sama dengan E09/E10/E19 (D-26) untuk semua pemanggil |
| AT3-17 | **Privasi pembeli:** server **membulatkan pusat pencarian ke 3 desimal** (± 110 m) sebelum menghitung & menyimpan cache, dan **tidak menyimpan / mencatat ke log** koordinat pembeli (query string E30/E31 dikecualikan dari log akses Nginx & aplikasi, atau log tanpa query). Jarak ditampilkan dibulatkan: < 1 km kelipatan 50 m ("± 150 m", minimum "< 100 m"), ≥ 1 km satu desimal ("1,2 km") *(KP3-12, KPT-132 — sekaligus mengonfirmasi posisi pedagang keliling dikirim persis, PLAN-01 §7.1a butir 6)* |
| AT3-18 | **Privasi pedagang:** posisi live hanya untuk presence `LIVE`; tidak ada riwayat; ketelitian sama untuk semua pemanggil (PLAN-01 §7.1a butir 6). **Tidak** mengirim waktu posisi terakhir ("diperbarui 2 menit lalu") — konsisten dengan R3 tanpa penanda usang *(KP3-08, KPT-128)* |
| AT3-19 | **Pembaruan:** saat layar peta / Detail Lapak terbuka di depan, app memanggil ulang setiap `meta.refresh_after_s` (15 detik) **hanya bila ada lapak `LIVE` Keliling** di hasil; berhenti saat app di latar. Geser peta tidak memanggil otomatis — muncul tombol **"Cari di area ini"** (menahan beban & batas laju). Rilis 1 memakai polling untuk semua pembeli; Reverb menyusul bila U89 lulus dan dibutuhkan *(KP3-09, KPT-129)* |
| AT3-20 | **Foto:** foto lapak (thumbnail) di kartu; bila tidak ada → satu ilustrasi gerobak umum (T7). Foto produk tidak ada → ilustrasi makanan pengganti (DESIGN_SYSTEM §8). *(v1.2, KPT-158)* Semua foto untuk pembeli adalah **salinan publik yang diperkecil** buatan PLAN-02a (AT2-25..28), terpisah dari folder privat foto KTP & asli foto lapak: E30 `stall_photo_url` = 160 px, E31 `stall_photo_url` = 640 px, E31 `spots[].photo_url` = 640 px, E32 `photo_urls[]` = 640 px (pola sama untuk produk, C3-05). Null / `[]` bila belum ada salinan atau produk belum berfoto (KPT-136) — app memakai ilustrasi |
| AT3-21 | **Stok angka tidak ditampilkan** ke pembeli walau hitung stok menyala; cukup Tersedia/Habis *(KP3-07, KPT-127)* |
| AT3-22 | **Rute:** intent Google Maps (`google.navigation:` / URL `https://www.google.com/maps/dir/?api=1&destination=lat,lng`) ke posisi live (Keliling: posisi saat tombol diketuk, dengan toast "Pedagang keliling bisa berpindah") atau ke tempat mangkal. Tanpa API server. Google Maps tidak terpasang → buka di browser |
| AT3-23 | **Daerah pembeli teks bebas (rincian T-01-g / KPT-117 / D-02):** H15 menambah isian opsional "Nama daerah Anda (boleh dikosongkan)" **setelah** daerah resmi dipilih. Disimpan hanya di HP. Baris Beranda: "Sekitar {teks bebas} · Ganti" bila diisi, selain itu "Sekitar {nama daerah resmi} · Ganti". Pusat peta **selalu** daerah resmi. Untuk tempat mangkal pedagang, label daerah = `custom_area_name` bila ada, selain itu nama kelurahan/kecamatan dari `area_code`, selain itu `address` |
| AT3-24 | **Filter "Terima Open PO"** tidak ditampilkan sampai PLAN-05 (pola AT-27) *(KP3-04, KPT-124)* |
| AT3-25 | **Lapak dinonaktifkan / produk disembunyikan Admin** hilang dari hasil paling lambat setelah masa cache (≤ 15 detik). Detail Lapak yang sedang terbuka mendapat 404 pada pembaruan berikutnya → app menampilkan "Lapak ini sedang tidak tersedia" |

### 3.3 Keputusan visibilitas (ringkas)

```mermaid
flowchart TB
    A{"TERVERIFIKASI, profil & akun aktif?"} -->|Tidak| X["Tidak tampil, E31 = 404"]
    A -->|Ya| B{"selling_status BERJUALAN / ISTIRAHAT?"}
    B -->|Tidak| U
    B -->|Ya| C{"Mode?"}
    C -->|KELILING| D{"Posisi diperbarui dalam lokasi.sembunyi_menit?"}
    C -->|MANGKAL| E{"Belum keluar radius, atau keluar < lokasi.pindah_sembunyi_menit?"}
    D -->|Ya| L["LIVE: pin mode saat ini, posisi live"]
    E -->|Ya| L
    D -->|Tidak| U
    E -->|Tidak| U
    U{"Punya tempat tersimpan dalam radius?"} -->|Ya| S["USUAL: pin redup 'Biasanya di sini'<br/>(AT3-03/04, KPT-121/122)"]
    U -->|Tidak| N["Tidak tampil di E30; E31 tetap bisa dibuka"]
```

---

## 4. Alur proses & status

- **Tidak ada status baru.** `presence` (`LIVE` / `USUAL`) adalah nilai turunan untuk tampilan, sama seperti "visibilitas" di STATUS_FLOW §3; bukan status yang disimpan. STATUS_FLOW tidak perlu diubah.
- BP-04 tetap berlaku. *(v1.1)* Catatan BP-04 sudah diperbarui sesuai KP3 (filter cara jualan, perlakuan lapak tersembunyi, filter Open PO menyusul, kontak lewat login) tanpa mengubah alur.

```mermaid
sequenceDiagram
    participant P as App Pembeli (tamu / masuk)
    participant S as API /api/v1
    participant DB as PostgreSQL
    P->>S: GET /sellers/nearby?lat&lng&radius_km&q&filter (X-Install-Id)
    S->>S: batas laju jelajah tamu, cek versi app
    S->>S: bulatkan pusat 3 desimal, cek cache 15 dtk
    S->>DB: bounding box (live + tempat tersimpan) → haversine → filter → urut → 51 baris
    S-->>P: data[] + meta (has_more, refresh_after_s)
    P->>S: GET /sellers/{id}?lat&lng
    S-->>P: profil, status, tempat & jadwal, antar, contact_available
    P->>S: GET /sellers/{id}/products
    S-->>P: katalog
    alt Ketuk Telepon / WA
        P->>P: tamu → lembar "Masuk dulu" (H02·S), lalu kembali
        P->>S: POST /sellers/{id}/contact (Bearer, scope pembeli)
        S-->>P: phone + whatsapp_url
    end
    loop setiap 15 dtk bila ada LIVE keliling & layar terbuka
        P->>S: GET /sellers/nearby (sama)
    end
```

---

## 5. Model data (usulan untuk kl-db)

### 5.1 Perubahan milik PLAN-03

PLAN-03 **tidak membuat tabel baru**. Usulan kecil:

| # | Objek | Usulan | Tahap |
|---|---|---|---|
| DB3-1 | `tbm_seller_spots` | Index parsial `(lat, lng) WHERE deleted_at IS NULL` menggantikan / melengkapi index `(lat, lng)` yang ada (baris terhapus tidak ikut dipindai). kl-db memutuskan setelah `EXPLAIN` U3-30 | A |
| DB3-2 | Cache hasil | Memakai `tbs_cache` bawaan (driver database, tanpa Redis). Kunci: `cari:v1:{lat3}:{lng3}:{radius}:{q}:{filter}`; TTL 15 detik | A |
| DB3-3 | Data uji kinerja | Seeder **khusus dev** 10.000 lapak TERVERIFIKASI + tempat tersimpan tersebar di satu kota, dan (Tahap B) 2.000 sesi live; tidak terdaftar di seed produksi | A/B |
| DB3-4 | Parameter | **Tidak ada parameter baru.** Batas 50 hasil, TTL cache, interval polling, batas kontak = konfigurasi teknis `.env` (D3-02) | — |

### 5.2 Antarmuka data yang diminta dari plan lain (wajib dipenuhi; nama kolom bebas, makna tetap)

| # | Dari | Kebutuhan PLAN-03 | Catatan untuk perencana PLAN-02 / kl-db |
|---|---|---|---|
| C3-01 | PLAN-02 | Per lapak yang sedang sesi: `selling_mode` (`KELILING`/`MANGKAL`), posisi saat ini (lat, lng), `location_at` (waktu posisi terakhir diterima), `left_spot_at` (null bila tidak keluar radius / sudah dijawab), tempat yang sedang dipakai (`current_spot_id`) | **Usulan kinerja:** simpan posisi live di tabel sempit tersendiri (mis. `tbr_seller_live_locations`, satu baris per sesi aktif, dihapus saat S4) **tanpa** index pada lat/lng, agar pembaruan tiap 30 detik ringan (HOT update) dan pemindaian beberapa ribu baris aktif tetap cepat. Alternatif ROADMAP (kolom di `tbm_seller_profiles` + index) menulis ulang index setiap pembaruan posisi. *(v1.1)* PLAN-02 §5.2 mengusulkan `tbr_seller_live_positions` (satu baris per sesi aktif, tanpa index lat/lng); keputusan akhir kl-db setelah `EXPLAIN` |
| C3-02 | PLAN-02 | `selling_status` benar-benar berubah oleh Mulai/Istirahat/Lanjut/Berhenti + auto selesai + nonaktif Admin | Sudah ada kolomnya |
| C3-03 | PLAN-02 | `delivery_available_now` direset dari `delivery_enabled` setiap Mulai Jualan; `show_contact` bisa diubah di Pengaturan Lapak | Teks sakelar `show_contact` di app Pedagang sebaiknya menjelaskan: "Pembeli yang sudah masuk bisa menelepon / WA Anda dari halaman lapak" |
| C3-04 | PLAN-02 | Jadwal per tempat: hari (1–7), jam mulai, jam selesai (jam lokal lapak), boleh beberapa baris per tempat; tempat bisa dihapus lunak | `tbm_seller_spot_schedules`. *(v1.2, KPT-142)* Jadwal **boleh melewati tengah malam**: `end_time <= start_time` = selesai keesokan hari (mis. Sab 18.00–02.00), lama maks. 24 jam. `day_of_week` = hari **mulai**; ringkasan "Sab 18.00–02.00" tetap per hari mulai; `is_today` / `schedule_today.is_now` dihitung di zona lapak dan baris yang dimulai kemarin dan masih berjalan setelah tengah malam terhitung "sedang berlangsung" (PLAN-02 AT2-13, U2-39) |
| C3-05 | PLAN-02 | Produk: nama, harga (`numeric(12,0)`), satuan, deskripsi, foto (urut), Tersedia/Habis, urutan tampil, `hidden_by_admin_at` (UR-KAT-07), hapus lunak | `tbm_products` (+ tabel foto). Pencarian nama produk cukup `ILIKE` pada kandidat hasil bounding box; index trigram tidak wajib. *(v1.2, KPT-136)* **Foto boleh kosong** (sebelumnya "≥ 1"): E32 `photo_urls: []` dan app memakai ilustrasi makanan (AT3-20). Foto produk = salinan publik 640 px (KPT-158, PLAN-02 AT2-26) |
| C3-06 | PLAN-04 | Per lapak: jumlah pesanan diterima sepanjang waktu & persentase selesai sesuai BR-AMN-06 | Usulan: kolom ringkasan di `tbm_seller_profiles` atau view `v_seller_completion` yang dihitung job, agar E30 tidak menghitung dari tabel pesanan setiap permintaan |
| C3-07 | PLAN-05 | Lapak menerima Open PO (bool) | Untuk filter AT3-24 |

### 5.3 Bentuk query E30 (petunjuk untuk kl-api/kl-db, bukan kode)

1. Pusat dibulatkan 3 desimal; bounding box dari radius (`geo::BoundingBox::around`).
2. Kandidat `LIVE`: baris sesi aktif dalam kotak + syarat AT3-01/AT3-02.
3. Kandidat `USUAL`: `tbm_seller_spots` dalam kotak (index `(lat, lng)`), lapak AT3-01 yang tidak `LIVE`, `DISTINCT ON (seller)` tempat terdekat.
4. Gabung, hitung haversine di SQL, buang yang > radius, terapkan kata kunci & filter, urut AT3-07, `LIMIT 51` (baris ke-51 hanya untuk `has_more`).
5. Ringkasan penyelesaian & `matched_products` diambil untuk ≤ 50 lapak terpilih saja.

### 5.4 Kinerja (NFR-02: radius 5 km ≤ 2 detik pada 10.000 pedagang aktif)

| Hal | Ketentuan |
|---|---|
| Target server | p95 ≤ 300 ms untuk E30 tanpa cache di laptop dev dengan data DB3-3; sisa anggaran 2 detik untuk jaringan seluler & render |
| Saringan awal | Bounding box selalu dipakai sebelum haversine; `EXPLAIN` harus memakai index `(lat, lng)` untuk tempat tersimpan (U3-30) |
| Beban polling | Polling hanya bila ada LIVE keliling, 15 detik, berhenti di latar (AT3-19); cache 15 detik per sel |
| Ambang PostGIS | Bila p95 > 300 ms pada data dummy atau > 800 ms di server dev, catat ke risiko & usulkan PostGIS (ROADMAP §3) — bukan dikerjakan diam-diam |

---

## 6. Portal Admin

Tidak ada halaman baru. Efek tindakan Admin yang sudah ada / PLAN-02 terhadap pencarian:

| Tindakan Admin | Efek di app Pembeli |
|---|---|
| Nonaktifkan pedagang / akun (W05/W07) | Hilang dari E30, E31–E33 → 404, ≤ 15 detik (AT3-25) |
| Ubah titik mangkal, foto, nama usaha, kategori (W05, PLAN-02) | Tampil setelah cache habis |
| Sembunyikan produk (PLAN-02) | Hilang dari E32 & pencocokan kata kunci |
| Ubah `cari.radius_default_km` (W09) | Radius awal & batas maks. (2×) berubah setelah app memuat ulang E10 |

---

## 7. Kontrak API (usulan untuk kl-api — tulis di `openapi.yaml` 0.4.0 dulu)

### 7.1 Konvensi tambahan

| Hal | Ketentuan |
|---|---|
| Tag baru | `Jelajah` — "Cari pedagang, Detail Lapak, katalog (boleh tamu)" |
| Akses | E30–E32: `security: []`, method GET, batas laju jelajah tamu (bucket bersama E09/E10/E19, D-26), cek `X-App-Id`/versi seperti endpoint publik lain (urutan 429 → 422 → 426). E33: Bearer scope `pembeli` |
| Koordinat | `lat` −11..6, `lng` 95..141 (kotak Indonesia); di luar → 422 `DATA_TIDAK_VALID` (`errors.lat` / `errors.lng`: "Lokasi di luar jangkauan layanan.") |
| Cache HTTP | E30–E32: `Cache-Control: public, max-age=10`; E33: `Cache-Control: no-store` |
| Waktu | Objek lapak memakai offset zona lapak + `timezone` + `timezone_label` (PLAN-01 §7.1) |
| Kode error baru | 403 `KONTAK_TIDAK_TERSEDIA` "Pedagang ini tidak menampilkan nomor teleponnya." (E33) |

### 7.2 Daftar endpoint

| # | Method | Path | Akses | Tahap |
|---|---|---|---|---|
| E30 | GET | `/api/v1/sellers/nearby` | Publik (tamu) | A (USUAL), B (LIVE) |
| E31 | GET | `/api/v1/sellers/{id}` | Publik (tamu) | A, B (live, jadwal) |
| E32 | GET | `/api/v1/sellers/{id}/products` | Publik (tamu) | B |
| E33 | POST | `/api/v1/sellers/{id}/contact` | **Login, scope `pembeli` — butuh token (KPT-119)** | C |

### E30 Cari pedagang sekitar

`GET /api/v1/sellers/nearby?lat=-6.8899&lng=107.5938&radius_km=3&q=bakso&category_id=1&mode=KELILING&delivery=true`

| Parameter | Wajib | Validasi |
|---|---|---|
| lat, lng | Ya | desimal, kotak Indonesia |
| radius_km | Tidak | 0,5–(2 × `cari.radius_default_km`); kosong = default; lebih besar = dipotong ke maks. (bukan error) |
| q | Tidak | 2–40 huruf setelah dirapikan; < 2 → 422 `errors.q` "Ketik minimal 2 huruf."; > 40 → "Kata kunci maksimal 40 huruf." *(v1.2)* Kosong atau **hanya spasi** = tanpa kata kunci (200, semua hasil); hanya tanda baca (mis. `!!`) → 422 "Ketik minimal 2 huruf." |
| category_id | Tidak | kategori ada (boleh nonaktif); tidak ada → 422 |
| mode | Tidak | `KELILING` / `MANGKAL` (AT3-11) |
| delivery | Tidak | `true` → hanya AT3-10 |
| open_po | — | **Belum ada** sampai PLAN-05; parameter tak dikenal diabaikan |

Respons 200
```json
{
  "data": [
    {
      "id": 55,
      "business_name": "Bakso Pak Darto",
      "category": { "id": 1, "name": "Bakso & Mie Ayam", "icon_url": "https://…/icons/bakso.png" },
      "seller_type": "KELILING",
      "seller_type_label": "Keliling",
      "stall_photo_url": "https://…/stall/55_thumb.jpg",
      "presence": "LIVE",
      "selling_status": "BERJUALAN",
      "selling_status_label": "Sedang Berjualan",
      "selling_mode": "KELILING",
      "selling_mode_label": "Keliling",
      "position": { "lat": -6.8891234, "lng": 107.5941234 },
      "spot": null,
      "distance_m": 180,
      "distance_label": "± 200 m",
      "delivery_available": true,
      "delivery_fee": 5000,
      "completion": { "is_new": true, "percent": null, "orders": null, "label": "Pedagang baru" },
      "matched_products": ["Bakso urat"],
      "schedule_today": null,
      "timezone": "Asia/Jakarta",
      "timezone_label": "WIB"
    },
    {
      "id": 61,
      "business_name": "Sayur Bu Tini",
      "category": { "id": 17, "name": "Sayur & Bumbu Dapur", "icon_url": "https://…/icons/sayur.png" },
      "seller_type": "MANGKAL",
      "seller_type_label": "Mangkal",
      "stall_photo_url": null,
      "presence": "USUAL",
      "selling_status": "OFFLINE",
      "selling_status_label": "Tidak Berjualan",
      "selling_mode": null,
      "selling_mode_label": null,
      "position": { "lat": -6.8902, "lng": 107.5930 },
      "spot": { "id": 210, "name": "Depan SDN 3", "landmark": "Sebelah warung Bu Ani", "area_label": "Sukajadi" },
      "distance_m": 420,
      "distance_label": "± 400 m",
      "delivery_available": false,
      "delivery_fee": null,
      "completion": { "is_new": true, "percent": null, "orders": null, "label": "Pedagang baru" },
      "matched_products": [],
      "schedule_today": { "label": "Hari ini 06.00–10.00", "is_now": false },
      "timezone": "Asia/Jakarta",
      "timezone_label": "WIB"
    }
  ],
  "meta": {
    "center": { "lat": -6.890, "lng": 107.594 },
    "radius_km": 3.0,
    "radius_max_km": 6.0,
    "count": 2,
    "limit": 50,
    "has_more": false,
    "refresh_after_s": 15,
    "server_time": "2026-12-31T16:05:00+07:00"
  }
}
```

Catatan field: `position` untuk `LIVE` Mangkal = koordinat tempat yang sedang dipakai dan `spot` terisi; `delivery_fee` hanya bila `delivery_available`; `schedule_today` null bila tidak ada jadwal hari ini (atau Tahap A). Saat ISTIRAHAT: `selling_status = ISTIRAHAT`, `delivery_available = false`. **Tidak ada** nomor HP, waktu posisi, atau riwayat posisi.

| HTTP | Kode | Pesan |
|---|---|---|
| 422 | `DATA_TIDAK_VALID` | `errors.lat` / `errors.lng` / `errors.radius_km` / `errors.q` / `errors.category_id` / `errors.mode` / `errors.delivery` — teks persis di §7.4 |
| 426 | `PERLU_PEMBARUAN` | (umum) |
| 429 | `TERLALU_BANYAK_PERMINTAAN` | (umum, + `retry_after`) |

*(v1.2, KPT-158)* `stall_photo_url` di E30 = salinan publik 160 px PLAN-02a (AT3-20); null bila belum ada.

Daftar kosong bukan error: app menampilkan "Belum ada pedagang di sekitar sini" + tombol "Perluas ke 5 km" (bila belum maks.) dan "Hapus filter" bila ada filter (BP-04 T7).

### E31 Detail Lapak

`GET /api/v1/sellers/{id}?lat=-6.8899&lng=107.5938` — `lat`/`lng` opsional (untuk `distance_m` & `delivery.available_here`; dibulatkan AT3-17).

Respons 200
```json
{
  "data": {
    "id": 55,
    "business_name": "Bakso Pak Darto",
    "category": { "id": 1, "name": "Bakso & Mie Ayam", "icon_url": "…" },
    "seller_type": "KEDUANYA",
    "seller_type_label": "Keliling & Mangkal",
    "stall_photo_url": "https://…/stall/55.jpg",
    "presence": "LIVE",
    "selling_status": "BERJUALAN",
    "selling_status_label": "Sedang Berjualan",
    "selling_mode": "MANGKAL",
    "selling_mode_label": "Mangkal",
    "status_text": "Sedang mangkal di Depan SDN 3",
    "position": { "lat": -6.8902, "lng": 107.5930 },
    "distance_m": 420,
    "distance_label": "± 400 m",
    "delivery": {
      "enabled": true,
      "available_now": true,
      "fee": 5000,
      "radius_km": 2.0,
      "available_here": true,
      "label": "Bisa diantar · Ongkir Rp5.000"
    },
    "completion": { "is_new": true, "percent": null, "orders": null, "label": "Pedagang baru" },
    "contact_available": true,
    "spots": [
      {
        "id": 210,
        "name": "Depan SDN 3",
        "address": "Jl. Sukajadi No. 12, Sukajadi, Kota Bandung",
        "landmark": "Sebelah warung Bu Ani",
        "area_label": "Sukajadi",
        "photo_url": "https://…/spots/210.jpg",
        "lat": -6.8902,
        "lng": 107.5930,
        "is_current": true,
        "schedules": [
          { "days": [1, 2, 3, 4, 5], "days_label": "Sen–Jum", "start": "16:00", "end": "21:00" }
        ],
        "schedule_label": "Sen–Jum 16.00–21.00",
        "is_today": true
      }
    ],
    "timezone": "Asia/Jakarta",
    "timezone_label": "WIB"
  }
}
```

`status_text`: "Sedang keliling", "Sedang mangkal di {tempat}", "Istirahat · belum menerima pesanan", "Tidak sedang berjualan". `spots` maks. 5 (AT3-05); kosong → app tidak menampilkan kartu "Biasanya di sini". `schedules` kosong → `schedule_label` "Jadwal tidak tetap". `delivery.available_here` null bila `lat/lng` tidak dikirim.

| HTTP | Kode | Pesan |
|---|---|---|
| 404 | `TIDAK_DITEMUKAN` | Lapak tidak ditemukan. (juga untuk AT3-01 dan id bukan angka) |
| 422 | `DATA_TIDAK_VALID` | `errors.lat` / `errors.lng` (§7.4): hanya satu dari `lat`/`lng` dikirim → yang kosong "Lokasi wajib diisi."; di luar kotak Indonesia → "Lokasi di luar jangkauan layanan." |
| 426, 429 | | umum |

*(v1.2, KPT-158)* `stall_photo_url` (640 px) dan `spots[].photo_url` (640 px) diisi dari salinan publik PLAN-02a; sebelum salinan ada bernilai null (implementasi Tahap A saat ini selalu null).

### E32 Katalog lapak

`GET /api/v1/sellers/{id}/products` — tanpa paginasi, maks. 200 produk; urut: Tersedia dulu, lalu urutan pedagang, lalu nama.

```json
{
  "data": [
    {
      "id": 901,
      "name": "Bakso urat",
      "price": 15000,
      "price_label": "Rp15.000",
      "unit": "mangkuk",
      "description": "Isi 5 butir, kuah sapi",
      "photo_urls": ["https://…/products/901_1.jpg"],
      "is_available": true,
      "availability_label": "Tersedia"
    }
  ],
  "meta": { "count": 1, "available": 1, "unavailable": 0 }
}
```

Tidak memuat angka stok (AT3-21), produk terhapus, atau yang disembunyikan Admin. *(v1.2)* `photo_urls` = salinan publik 640 px urut (KPT-158); `[]` bila produk belum berfoto (KPT-136). 404 seperti E31. Sebelum Tahap B endpoint belum dipasang (route tidak ada → app tidak memanggilnya; bagian katalog disembunyikan).

### E33 Kontak pedagang — **butuh token (KPT-119)**

`POST /api/v1/sellers/{id}/contact` — body kosong. POST dipilih agar tidak di-cache/prefetch dan diperlakukan sebagai aksi.

Respons 200
```json
{
  "data": {
    "phone": "+6281234567890",
    "phone_display": "0812-3456-7890",
    "whatsapp_url": "https://wa.me/6281234567890?text=Halo%20Bakso%20Pak%20Darto%2C%20saya%20lihat%20lapak%20Anda%20di%20KAKI%20LIMA."
  }
}
```
Teks awal WhatsApp "Halo {nama lapak}, saya lihat lapak Anda di KAKI LIMA." (KP3-10, KPT-130). App membuka dialer (`tel:`) atau `whatsapp_url` sesuai tombol; nomor tidak disimpan di HP selain selama aksi. Batas laju khusus: 30/jam dan 100/hari per akun (konfigurasi teknis), di samping 60/menit per token.

| HTTP | Kode | Pesan |
|---|---|---|
| 401 | `BELUM_MASUK` | → app membuka lembar "Masuk dulu" |
| 403 | `TIDAK_DIIZINKAN` | scope `pedagang` |
| 403 | `KONTAK_TIDAK_TERSEDIA` | `show_contact = false` |
| 404 | `TIDAK_DITEMUKAN` | AT3-01 |
| 429 | `TERLALU_BANYAK_PERMINTAAN` | + `retry_after` |

Catatan PLAN-07: bila pedagang memblokir pembeli (BR-AMN-04), usulan E33 → 403 `KONTAK_TIDAK_TERSEDIA` juga; diputuskan di PLAN-07.

### 7.4 Pesan 422 E30/E31 sesuai implementasi Tahap A *(v1.2)*

Diambil dari `src/domain/browse.rs` (`BrowseInputError::message`) dan diuji di `tests/api_browse.rs`. Bentuk respons: `{ "code": "DATA_TIDAK_VALID", "message": "Periksa kembali isian Anda.", "errors": { "<field>": ["<pesan>"] } }`; beberapa field salah dilaporkan sekaligus; respons 422 tanpa header `Cache-Control`.

| Field | Keadaan | Pesan |
|---|---|---|
| `lat` / `lng` | tidak ada / kosong (E30 wajib; E31 bila hanya salah satu dikirim) | Lokasi wajib diisi. |
| `lat` / `lng` | bukan angka | Lokasi tidak valid. |
| `lat` / `lng` | di luar kotak Indonesia (`lat` −11..6, `lng` 95..141) | Lokasi di luar jangkauan layanan. |
| `radius_km` | bukan angka | Radius tidak valid. |
| `radius_km` | < 0,5 | Radius minimal 0,5 km. *(> maks. dipotong, bukan error)* |
| `q` | < 2 huruf setelah dirapikan (termasuk hanya tanda baca) | Ketik minimal 2 huruf. *(kosong / hanya spasi = tanpa kata kunci, bukan error)* |
| `q` | > 40 huruf | Kata kunci maksimal 40 huruf. |
| `category_id` | bukan angka / ≤ 0 / tidak ada / terhapus | Kategori tidak ditemukan. |
| `mode` | selain `KELILING` / `MANGKAL` | Pilih Keliling atau Mangkal. |
| `delivery` | bukan `true` / `false` | Pilihan antar tidak valid. |
| `X-App-Id` | bukan `CUSTOMER` / `MERCHANT` | Aplikasi tidak dikenal. *(aturan umum endpoint publik PLAN-01)* |

---

## 8. Notifikasi

Tidak ada push baru di PLAN-03. Tamu tetap tanpa FCM. (Notifikasi "pedagang favorit mulai berjualan" = rilis 2.)

---

## 9. Layar (untuk kl-uiux-expert & kl-mobile)

Semua di **app Pembeli** (P). Mengikuti DESIGN_SYSTEM v2.2; teks pembeli 16 px; sentuh ≥ 48 dp.

| # | Layar | Isi minimal | Tahap | Catatan |
|---|---|---|---|---|
| H06 *(diubah)* | Beranda peta | Kolom "Cari bakso, sayur…" (→ H30) + tombol Masuk (tamu), baris daerah "Sekitar … · Ganti", **pin** (Keliling: lingkaran oranye + gerobak; Mangkal: tetes cokelat + toko; "Biasanya di sini": redup; Istirahat: tanda kuning — bentuk akhir kl-uiux), tombol ke lokasi saya, tombol **"Cari di area ini"** setelah peta digeser, baris chip filter aktif (bisa dihapus 1 ketukan), **lembar daftar** yang bisa ditarik: kelompok "Sedang berjualan" lalu "Biasanya di sekitar sini", kartu = foto/ilustrasi, nama, kategori, chip status/mode, jarak, "Pedagang baru"/persen, "Bisa diantar", "Ada: …" | A/B | Keadaan: memuat, kosong (T7 BP-04), offline (data terakhir + bar), lokasi mati, 50+ hasil. Pin bertumpuk dikelompokkan (cluster) |
| H30 | Cari & filter | **1 isian** kata kunci (riwayat pencarian lokal 5 terakhir), grid kategori (E09), chip Radius 1/3/5 km, segmen Cara jualan Semua/Keliling/Mangkal, sakelar "Bisa diantar sekarang" (Tahap B), tombol besar "Tampilkan" | A/B | Filter tersimpan selama app terbuka; "Hapus semua" |
| H32 | Detail Lapak | Hero foto lapak / ilustrasi gerobak, nama, kategori, chip status + `status_text`, jarak, penyelesaian, baris antar ("Bisa diantar · Ongkir Rp5.000" / "Hanya ambil sendiri" / tidak tampil bila tidak berjualan), kartu **"Biasanya di sini"** per tempat (nama, patokan, foto, jadwal, label zona bila beda, tombol Rute kecil), bagian **Dagangan** (E32: Tersedia di atas, Habis abu-abu), **bar bawah: Telepon · WhatsApp · Rute** (Telepon/WA hanya bila `contact_available`) | A/B/C | Belum ada tombol Pesan (PLAN-04, AT-27). 404 → "Lapak ini sedang tidak tersedia" |
| H33 | Detail produk (lembar bawah) | Foto besar (geser bila > 1), nama, harga, satuan, deskripsi, label Habis | B | Tanpa tombol pesan di PLAN-03 |
| H02·S *(ada)* | Lembar "Masuk dulu" | Dipakai saat tamu mengetuk Telepon/WA | C | Setelah masuk kembali ke H32 dan langsung melanjutkan aksi |
| H15 *(diubah)* | Pilih daerah | Tambah isian opsional "Nama daerah Anda (boleh dikosongkan)" setelah memilih daerah resmi | A | AT3-23 |

App Pedagang: tidak ada layar baru di PLAN-03 (teks sakelar `show_contact` diserahkan ke PLAN-02, C3-03). Portal: tidak ada.

Untuk kl-uiux-expert: DESIGN_SYSTEM §6 masih "Pin peta, bottom sheet — Belum"; plan ini membutuhkan spesifikasi pin USUAL & Istirahat, cluster, lembar daftar, dan kartu lapak.

---

## 10. Data uji (dev)

DB3-3 + skenario tetap: 1 lapak Keliling live segar, 1 Keliling posisi 11 menit lalu, 1 Mangkal live, 1 Mangkal keluar radius 6 menit tanpa jawaban, 1 Istirahat, 1 OFFLINE dengan 2 tempat + jadwal, 1 OFFLINE tanpa tempat, 1 NONAKTIF, 1 MENUNGGU_VERIFIKASI, 1 lapak WITA (uji label zona), 1 lapak `show_contact = false`, 1 lapak antar dengan radius 1 km. Hanya dev/staging.

---

## 11. Analisis dampak & risiko

### 11.1 Dampak terhadap kode & dokumen

| Lokasi | Dampak | Pemilik |
|---|---|---|
| `web/kakilima/openapi/openapi.yaml` | Tag `Jelajah`, E30–E33, skema `SellerNearby`, `SellerDetail`, `SellerSpot`, `SpotSchedule`, `Product`, `SellerContact`, `Completion`, `Presence`; kode error `KONTAK_TIDAK_TERSEDIA`; daftar endpoint publik di `info.description` & aturan "berbagi satu hitungan" diperluas ke E30–E32; versi **0.4.0** | kl-api |
| `src/routes/api.rs` | E30–E32 di grup `guest_browse_ip` + `guest_browse_install` + `public_app` (sama dengan `/categories`, `/areas`); E33 di grup bertoken scope `pembeli` (setelah KPT-119) | kl-api |
| `src/domain/` | Modul service baru (mis. `browse.rs`/`search.rs`) tidak bergantung framework: aturan AT3-01..AT3-11, pembulatan, label jarak, ringkasan jadwal; memakai `geo.rs` (`BoundingBox`, `distance_m`, `Coordinate::rounded` — yang ada membulatkan ke 7 desimal untuk penyimpanan, jadi pembulatan pusat 3 desimal AT3-17 perlu fungsi tersendiri) dan `timezone.rs` | kl-api |
| `src/http/handlers/api/` | Handler tipis `sellers_nearby`, `sellers`, `seller_products`, `seller_contact` | kl-api |
| `database/migrations/` | DB3-1 (opsional); tabel PLAN-02 (C3-01, C3-04, C3-05) | kl-db |
| Konfigurasi log | Query string E30/E31 tidak ditulis ke log (AT3-17) | kl-api, kl-devops |
| `mobile/kakilima-mob-core` | Generate ulang klien `dart-dio`; konstanta kode `cari.radius_default_km` sudah ada lewat `params` | kl-mobile |
| `mobile/kakilima-mob-cust` | H06 isi peta, H30, H32, H33, H15; dependensi peta (Google Maps SDK untuk Flutter) & lokasi foreground — **belum ada** di `pubspec.yaml` (saat ini baru `flutter_riverpod`; `url_launcher` ada di core) | kl-mobile |
| `mobile/kakilima-mob-merchan` | Tidak ada | — |
| Portal Admin | Tidak ada | — |
| `doc/bpmn/BP-04` | Catatan diperbarui setelah KP3 (tanpa mengubah alur) | kl-system-analyst |
| `doc/bpmn/STATUS_FLOW.md` | Tidak berubah (presence bukan status) | — |
| `doc/project-plan/ROADMAP.md` | Status PLAN-03, catatan T5–T7 selesai, ketergantungan Tahap A/B/C | kl-tech-writer |
| `doc/uiux/DESIGN_SYSTEM.md` | Pin USUAL/Istirahat, cluster, lembar daftar, kartu lapak (§6 baris "Belum") | kl-uiux-expert |
| [PLAN-02](PLAN-02-lapak.md) *(v1.1: ditulis 2026-12-31)* | Memuat C3-01..C3-05 (PLAN-02 §5.4). *(v1.2)* PLAN-02 v1.1 disetujui (KPT-135..150, 158) | kl-system-analyst |
| `src/services/browse.rs` *(v1.2, KPT-158)* | `stall_photo_url()` (kini selalu `None`) dan `photo_url: None` tempat diganti membaca kolom salinan publik PLAN-02a §5.1 (E30 160 px, E31 640 px); `tests/api_browse.rs` menambah kasus berfoto. Kontrak spec 0.4.0 tetap (field sudah nullable) | kl-api |
| PLAN-04 | Memakai E31 sebagai sumber Detail Lapak + menambah tombol Pesan; C3-06 | kl-system-analyst |
| **BUG-001** (trusted proxy) | Batas laju per IP E30–E32 tidak berfungsi di belakang Nginx sampai BUG-001 diperbaiki → **wajib tutup sebelum uji coba PLAN-03 di server** | kl-api / kl-devops |

### 11.2 Risiko

| # | Risiko | Dampak | Mitigasi |
|---|---|---|---|
| RK3-01 | Implementasi PLAN-02 terlambat → Tahap B mundur, M2 terlambat | Tinggi | *(v1.1)* PLAN-02 sudah direncanakan dengan antarmuka C3 terkunci (PLAN-02 §5.4) dan migration + API sesi lebih dulu; Tahap A berjalan paralel |
| RK3-02 | Scraping daftar & posisi pedagang lewat E30/E31 (id berurutan) | Sedang | Batas laju tamu, 50 hasil, radius maks., cache, tanpa nomor & riwayat (RK-22). Id berurutan tidak membuka data tambahan karena hanya lapak publik; pantau lonjakan per IP |
| RK3-03 | Batas laju tidak efektif di server karena BUG-001 | Tinggi | Tutup BUG-001 sebelum deploy uji coba |
| RK3-04 | CGNAT operator: banyak pembeli satu IP → 429 | Sedang | Batas per `X-Install-Id` lebih ketat dari per IP; nilai IP bisa dinaikkan (D-26); polling hanya bila perlu |
| RK3-05 | Peta + 50 pin berat di HP RAM 2 GB | Sedang | Cluster, thumbnail kecil, polling berhenti di latar; uji U3-40 |
| RK3-06 | Biaya / kuota Google Maps | Sedang | Kunci API dibatasi package + SHA-1 per flavor, pantau kuota di konsol; cadangan OpenStreetMap (CLAUDE.md) |
| RK3-07 | Pusat dibulatkan → penanda "Bisa diantar" keliru di tepi radius (± 80 m) | Rendah | Hanya petunjuk; PLAN-04 memvalidasi titik antar sebenarnya |
| RK3-08 | Token login terlambat (KPT-119) → tombol kontak belum bisa dipakai | Sedang | Tahap C terpisah; tombol tampil "Masuk dulu" tetapi login belum ada → selama itu tombol Telepon/WA **disembunyikan** (pola AT-27), bukan tombol mati |
| RK3-09 | Kinerja haversine kurang di skala nyata | Sedang | Ukur U3-30/U3-31; ambang §5.4; PostGIS sebagai usulan rilis 2 |

---

## 12. Keputusan pemilik produk — **DIPUTUSKAN 2026-12-31**

T5–T7 sudah diputuskan (R22) dan tidak ditanyakan lagi. Kontak tamu sudah diputuskan (KPT-118). *(v1.1)* Pemilik menyetujui **semua rekomendasi KP3-01..KP3-14** pada 2026-12-31; dicatat di [DECISION_LOG](../update-logs/DECISION_LOG.md) sebagai KPT-121..KPT-134. Kolom "Keputusan" = rekomendasi analis yang disetujui.

| # | Pertanyaan | Pilihan yang ada | Keputusan | KPT | Diterapkan di |
|---|---|---|---|---|---|
| KP3-01 | Pedagang yang **tidak sedang berjualan** tapi punya tempat mangkal tersimpan ikut tampil di peta & daftar Beranda? | (a) Ya, pin redup "Biasanya di sini", di bawah yang sedang berjualan; (b) Hanya di Detail Lapak / saat hasil kosong; (c) Pilihan "Tampilkan yang tidak berjualan" | **(a)** — UR-CARI-05 & P3; peta tidak kosong di awal pilot (RM-4) dan Tahap A langsung berguna sebelum PLAN-02 | KPT-121 | AT3-04, AT3-07, E30, H06 |
| KP3-02 | Pedagang yang **disembunyikan** BR-LOK-02/08 diperlakukan bagaimana? | (a) Seperti Tidak Berjualan: tempat tersimpan tetap tampil "Biasanya di sini"; (b) Hilang sepenuhnya | **(a)** — tanpa penanda usang (R3), tidak menghukum pedagang (PR-05); posisi live tetap tidak tampil | KPT-122 | AT3-02, AT3-03, §3.3, U3-01, U3-03 |
| KP3-03 | Filter Keliling/Mangkal: berjualan → mode saat ini; tidak berjualan → tipe lapak (Keliling & Mangkal cocok keduanya)? | Ya / hanya mode saat ini | **Ya** (tafsiran BP-04 v1.2) | KPT-123 | AT3-11, E30 `mode`, U3-13 |
| KP3-04 | Filter "Terima Open PO" disembunyikan sampai PLAN-05? | Sembunyikan / tampil tanpa fungsi | **Sembunyikan** (pola AT-27) | KPT-124 | AT3-24, H30, U3-46 |
| KP3-05 | "Bisa diantar" hanya untuk yang **berjualan (bukan istirahat)**, sakelar "Bisa antar sekarang" menyala, pembeli dalam radius antar? | Ya / juga yang istirahat | **Ya** — BR-PSN-01/03 | KPT-125 | AT3-10, U3-14 |
| KP3-06 | Radius 1 / 3 / 5 km, awal 3 km, batas server 6 km? | Ya / pilihan lain | **Ya** | KPT-126 | AT3-06, E30, U3-17 |
| KP3-07 | Pembeli melihat angka sisa stok bila hitung stok menyala? | Tidak / Ya | **Tidak** di rilis 1 — cukup Tersedia/Habis | KPT-127 | AT3-21, E32, U3-21 |
| KP3-08 | Tampilkan kapan lokasi terakhir diperbarui? | Tidak / Ya | **Tidak** — konsisten R3 | KPT-128 | AT3-18, E30 |
| KP3-09 | Polling 15 detik untuk semua pembeli di rilis 1 (Reverb menyusul bila perlu)? | Polling semua / Reverb untuk yang login | **Polling semua** — memenuhi NFR-01, tidak bergantung uji Reverb | KPT-129 | AT3-19, U3-41 |
| KP3-10 | Pesan WhatsApp terisi "Halo {nama lapak}, saya lihat lapak Anda di KAKI LIMA."? | Ya / kosong | **Ya** | KPT-130 | E33 |
| KP3-11 | Kata kunci juga mencari nama tempat / daerah? | Tidak di rilis 1 / Ya | **Tidak** | KPT-131 | AT3-09 |
| KP3-12 | Lokasi pembeli dibulatkan ± 110 m dan tidak disimpan; jarak tampil kira-kira? | Ya / titik persis | **Ya**. **Dikonfirmasi sekaligus:** posisi pedagang keliling tetap dikirim persis (PLAN-01 §7.1a butir 6) | KPT-132 | AT3-17, AT3-18, U3-19, U3-34, D3-04 |
| KP3-13 | Urutan kerja: PLAN-02 direncanakan sekarang, Tahap A paralel, Tahap B setelah data sesi PLAN-02, Tahap C setelah token? | Setuju / PLAN-03 menunggu PLAN-02 | **Setuju** | KPT-133 | §0.5; PLAN-02 ditulis 2026-12-31 |
| KP3-14 | Selama token login belum ada, tombol Telepon/WA disembunyikan (bukan tombol mati)? | Sembunyikan / tampil "segera" | **Sembunyikan**; otomatis tampil di Tahap C | KPT-134 | AT3-15, RK3-08, U3-46 |

Asumsi teknis (tidak perlu keputusan pemilik, boleh dikoreksi tim): batas 50 hasil tanpa paginasi (AT3-08), cache 15 detik, tanpa parameter sistem baru, id lapak berurutan dipakai apa adanya (RK3-02), penomoran E30+/H30+.

---

## 13. Checklist

### 13.1 Checklist uji (untuk kl-qa)

**Visibilitas & presence** (Tahap B kecuali ditandai A)

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U3-01 | Keliling BERJUALAN, posisi 9 menit 59 detik lalu / 10 menit 1 detik lalu (`lokasi.sembunyi_menit` 10) | `LIVE` / bukan `LIVE` (AT3-03: `USUAL` bila punya tempat, selain itu tidak tampil) |
| U3-02 | Kirim posisi baru setelah U3-01 tersembunyi | Tampil lagi `LIVE` pada permintaan berikutnya setelah cache |
| U3-03 | Mangkal, `left_spot_at` 4 menit lalu / 6 menit lalu (`pindah_sembunyi_menit` 5), lalu pedagang menjawab | `LIVE` / tersembunyi / `LIVE` lagi |
| U3-04 | ISTIRAHAT | `LIVE`, `selling_status ISTIRAHAT`, `delivery_available false`, chip Istirahat |
| U3-05 (A) | OFFLINE dengan 2 tempat dalam radius | Satu baris `USUAL`, tempat terdekat; E31 menampilkan keduanya |
| U3-06 (A) | OFFLINE tanpa tempat | Tidak ada di E30; E31 200 dengan `spots: []` |
| U3-07 (A) | MENUNGGU_VERIFIKASI / DITOLAK / NONAKTIF / akun dinonaktifkan / profil dihapus | Tidak di E30; E31, E32, E33 → 404 |
| U3-08 (A) | Admin menonaktifkan pedagang yang sedang tampil | Hilang ≤ 15 detik (+ masa cache HTTP 10 detik di app) |
| U3-09 | Ganti mode Keliling → Mangkal | Pin berubah bentuk, `position` = tempat, `spot` terisi |

**Cari, filter, urutan, batas**

| # | Skenario | Hasil |
|---|---|---|
| U3-10 (A) | `q=bakso` cocok nama lapak; `q=sayur` cocok kategori; (B) `q=urat` cocok produk → `matched_products` | Benar; produk disembunyikan Admin / dihapus tidak cocok |
| U3-11 (A) | `q` 1 huruf / 41 huruf / hanya spasi / hanya tanda baca `!!` / `%` `_` | 422 "Ketik minimal 2 huruf." / 422 "Kata kunci maksimal 40 huruf." / **200, diperlakukan tanpa kata kunci** (hasil sama dengan tanpa `q`; *v1.2, sesuai implementasi*) / 422 "Ketik minimal 2 huruf." / dicari sebagai huruf biasa (tidak menjadi wildcard) |
| U3-12 (A) | Filter kategori nonaktif / tidak ada | Hasil lapak berkategori itu / 422 |
| U3-13 | Filter `mode=MANGKAL`: LIVE Keliling bertipe MANGKAL; USUAL bertipe KEDUANYA | Tidak ikut / ikut (AT3-11) |
| U3-14 | `delivery=true`: `delivery_available_now` mati; jarak 2,1 km dengan radius 2 km; `delivery_radius_km` null (pakai parameter); ISTIRAHAT; USUAL | Semua tidak ikut kecuali yang memenuhi AT3-10 |
| U3-15 (A) | Urutan | LIVE dulu, lalu USUAL, masing-masing jarak naik; jarak sama → nama |
| U3-16 (A) | 60 lapak dalam radius | 50 baris, `has_more true` |
| U3-17 (A) | `radius_km=20` / `0,1` / kosong | Dipotong ke 6 (`meta.radius_km 6`) / 422 / 3 |
| U3-18 (A) | `lat=40` / `lng=abc` / tanpa `lat` | 422 `errors.lat` / `errors.lng` |
| U3-19 (A) | Jarak dibanding perhitungan referensi | Selisih ≤ 160 m (akibat pembulatan pusat); `distance_label` sesuai AT3-17 |
| U3-20 (A) | Hasil kosong | 200 `data: []`; app menampilkan saran perluas radius / hapus filter |

**Detail Lapak, katalog, jadwal, zona**

| # | Skenario | Hasil |
|---|---|---|
| U3-21 | E32: produk Habis, produk disembunyikan Admin, hitung stok menyala | Habis di bawah, abu-abu; tersembunyi tidak ada; tidak ada angka stok |
| U3-22 | Tempat dengan jadwal Sen–Jum 16.00–21.00 (WIB) dibuka HP `X-Timezone Asia/Makassar` | `timezone_label WIB`; app menampilkan label "WIB"; HP WIB tanpa label |
| U3-23 | Tempat tanpa jadwal | "Jadwal tidak tetap" |
| U3-24 (A) | `custom_area_name` terisi / hanya `area_code` / keduanya kosong | `area_label` = teks bebas / nama kelurahan / dari alamat |
| U3-25 (A) | Tidak ada foto lapak / foto produk | Ilustrasi gerobak umum / ilustrasi makanan |
| U3-25a | *(v1.2, KPT-158; setelah PLAN-02a)* Lapak & tempat dengan salinan foto publik; lapak tanpa salinan | E30 `stall_photo_url` → gambar 160 px, E31 `stall_photo_url` & `spots[].photo_url` → 640 px, bisa diunduh tanpa login, tanpa EXIF; tanpa salinan → null + ilustrasi. URL tidak pernah menunjuk folder privat (PLAN-02 U2-19, U2-56) |
| U3-26 (A) | Sebelum PLAN-04 | Semua `completion.is_new true`, label "Pedagang baru" |
| U3-27 (A) | Rute ke tempat mangkal; Rute ke Keliling live; Google Maps tidak terpasang | Google Maps terbuka ke koordinat; toast "Pedagang keliling bisa berpindah"; browser |

**Kontak (Tahap C, butuh token)**

| # | Skenario | Hasil |
|---|---|---|
| U3-28 | Tamu ketuk Telepon → login OTP → kembali | Lembar "Masuk dulu"; setelah login H32 terbuka lagi dan dialer langsung terbuka |
| U3-29 | E33 tanpa token / scope `pedagang` / `show_contact false` / lapak NONAKTIF / ke-31 dalam 1 jam | 401 / 403 `TIDAK_DIIZINKAN` / 403 `KONTAK_TIDAK_TERSEDIA` / 404 / 429 |
| U3-29a | Respons E30, E31, E32 (tamu dan login) | Tidak memuat nomor HP sama sekali; respons tamu = respons login |

**Kinerja, keamanan, kontrak**

| # | Skenario | Hasil |
|---|---|---|
| U3-30 (A) | `EXPLAIN ANALYZE` E30 radius 5 km pada 10.000 lapak dummy (DB3-3) | Memakai index `(lat, lng)`; p95 ≤ 300 ms tanpa cache |
| U3-31 | Sama dengan 2.000 sesi live + kata kunci produk | p95 ≤ 300 ms; ujung-ke-ujung di HP ≤ 2 detik (NFR-02) |
| U3-32 (A) | 61 permintaan E30 per menit dari satu IP / 31 dari satu `X-Install-Id`, dicampur E09/E19 | Ke-61 / ke-31 → 429 dengan `retry_after` (hitungan bersama) |
| U3-33 (A) | E30 tanpa `X-App-Version` / versi lama | 426 |
| U3-34 (A) | Log aplikasi & Nginx setelah 20 pencarian | Tidak ada koordinat pembeli |
| U3-35 (A) | Uji kontrak E30–E32 (B: + E33) terhadap `openapi.yaml` 0.4.0 | 0 perbedaan; klien Dart & TS di-generate ulang tanpa edit manual |
| U3-36 (A) | Cache: dua permintaan pusat sama dalam 15 detik | Permintaan kedua dari cache (tanpa query DB) |
| U3-37 | Tidak ada endpoint publik yang mengembalikan riwayat posisi | Terbukti dari spec & uji |

**App & kegunaan**

| # | Skenario | Hasil |
|---|---|---|
| U3-40 (A) | HP Android 8, RAM 2 GB, 50 pin + daftar | Geser peta lancar, tidak keluar paksa; pin bertumpuk dikelompokkan |
| U3-41 | Layar peta terbuka 5 menit dengan 1 Keliling live / tanpa Keliling live; app ke latar | ± 20 panggilan / tidak ada polling / polling berhenti |
| U3-42 (A) | Geser peta jauh | Tombol "Cari di area ini" muncul; tidak memanggil otomatis |
| U3-43 (A) | Izin lokasi ditolak → pilih daerah + teks bebas "Kampung Cibogo" | Pusat = daerah resmi; baris "Sekitar Kampung Cibogo · Ganti"; teks tidak dikirim ke server |
| U3-44 (A) | Internet putus saat di Beranda | Data terakhir tetap, bar "Tidak ada internet"; pulih otomatis |
| U3-45 | Pembeli awam mencari "bakso" dan membuka rute ke pedagang terdekat | ≤ 1 menit tanpa bantuan |
| U3-46 (A) | Menu & tombol | Tidak ada tombol Pesan / filter Open PO / (sebelum Tahap C) Telepon-WA |

### 13.2 Checklist deploy (untuk kl-devops)

Prasyarat tetap PLAN-01 D00: server lama hanya uji coba internal dengan data dummy.

| # | Item |
|---|---|
| D3-01 | Migration: DB3-1 (opsional, Tahap A); tabel PLAN-02 untuk Tahap B. Tanpa PostGIS, tanpa superuser |
| D3-02 | `.env` / `.env.example` (tanpa nilai rahasia): `SEARCH_MAX_RESULTS=50`, `SEARCH_CACHE_TTL_SECONDS=15`, `SEARCH_REFRESH_SECONDS=15`, `CONTACT_RATE_LIMIT_PER_HOUR=30`, `CONTACT_RATE_LIMIT_PER_DAY=100` (nama akhir mengikuti kl-api) |
| D3-03 | **BUG-001 (trusted proxy) diperbaiki** sebelum uji coba di server; uji ulang U3-32 di belakang Nginx |
| D3-04 | Nginx/aplikasi: log akses tanpa query string untuk `/api/v1/sellers/nearby` dan `/api/v1/sellers/{id}` (AT3-17) |
| D3-05 | Kunci Google Maps SDK Android untuk app Pembeli: dibatasi package `id.kakilima.customer` / `.dev` + SHA-1 keystore per flavor; disimpan di luar repo (secret CI / `local.properties`), tidak di-commit; pantau kuota |
| D3-06 | Play Console app Pembeli: izin lokasi **hanya saat dipakai** (tanpa latar); formulir Data Safety: lokasi perkiraan/tepat dipakai untuk mencari pedagang, dikirim ke server, **tidak disimpan** |
| D3-07 | Seeder DB3-3 hanya dev/staging, tidak terdaftar di seed produksi |
| D3-08 | Uji pasca-deploy: E30/E31 lewat HTTPS dari HP flavor dev, 3 aplikasi lain tetap normal, RAM setelah uji polling 50 HP simulasi tercatat (RK-20) |
| D3-09 | Rilis app Pembeli bertahap: Tahap A boleh dibagikan sebagai APK internal; jangan rilis ke pengguna nyata sebelum server bersih (D00) |

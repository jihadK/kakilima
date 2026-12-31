# PLAN-02 Lapak

| | |
|---|---|
| Status | **Disetujui (KPT-135..150, 158)** — KP2-01..KP2-16 diputuskan pemilik 2027-01-01 sesuai rekomendasi analis (§12) + keputusan foto lapak publik (KPT-158). Belum mulai implementasi |
| Versi | **1.1 (2027-01-01)** |
| Riwayat | 1.1 (2027-01-01): KP2-01..16 DIPUTUSKAN (KPT-135..150); semua "usulan KP2-xx" menjadi keputusan final dengan rujukan KPT; cabang "bila KP2-02 ditolak" dihapus; **foto publik** (KPT-158): AT2-25..AT2-28, L5a, kolom publik §5.1, E51b, J2-05, RK2-12/13, U2-19, U2-56..U2-59, D2-11, D2-12, PT2-01/02 (§12.1), dampak E30/E31 PLAN-03; STATUS_FLOW v1.4, BP-02/03/09, UR-KAT-01 diperbarui; AT2-09 dikoreksi sesuai kode (`services/images.rs` belum mengubah ukuran) · 1.0 (2026-12-31): draf awal |
| Ukuran | Dipecah (KPT-135): **PLAN-02a Katalog, tempat & menu Dagangan (M)** dan **PLAN-02b Sesi & lokasi (L)** (§0.3) |
| Ketergantungan | PLAN-01 (selesai sebagian: `tbm_seller_profiles`, `tbm_seller_spots`, `tbs_settings` 39 parameter, `tbm_areas`, layanan foto `services/images.rs`, portal Admin W01–W12, FCM & kanal Android); **token login app Pedagang (KPT-119, tunggu s/d 11 Jan 2027)** untuk semua endpoint `/seller/*` |
| Dipakai oleh | **PLAN-03 Tahap B** (antarmuka C3-01..C3-05, §5.4), PLAN-03 Tahap A (URL foto lapak & tempat E30/E31, KPT-158), PLAN-04 (BERJUALAN, `delivery_available_now`, katalog, posisi saat ubah status), PLAN-07 (riwayat sesi sebagai bukti) |
| Acuan | [USER_REQUIREMENTS.md](USER_REQUIREMENTS.md) v1.4 (PR-01..05, UR-KAT, UR-LOK, BR-LOK, BR-STK, BR-PSN-03/04, BR-WKT, NFR-01/03/04/05/06/12) · [USER_STORY.md](USER_STORY.md) D1, D2, D5 · [ROADMAP.md](ROADMAP.md) §1.3–1.5 · [PLAN-01](PLAN-01-fondasi.md) v1.5 (§5, §6, §7, §7.3, AT-10, AT-13..17, AT-27) · [PLAN-03](PLAN-03-cari.md) v1.1 §5.2 · [BP-02](../bpmn/BP-02-katalog-stok.md) · [BP-03](../bpmn/BP-03-sesi-berjualan.md) · [BP-09](../bpmn/BP-09-admin.md) · [STATUS_FLOW](../bpmn/STATUS_FLOW.md) §3, §3.1 · [DECISION_LOG](../update-logs/DECISION_LOG.md) KPT-012..014, 017..021, 024, 026, 039, 040, 119, 121..134, **135..150, 158** · [DESIGN_SYSTEM](../uiux/DESIGN_SYSTEM.md) v2.2 §6 · mockup `20-plan01-app-pedagang.html` · `web/kakilima/openapi/openapi.yaml` 0.3.1 |
| Pelaksana | kl-uiux-expert → kl-api (spec dulu) → kl-db → kl-api → kl-web (portal) / kl-mobile (app Pedagang + `kakilima_core`) → kl-qa → kl-tech-writer → kl-devops |

**Penomoran (tidak bentrok dengan PLAN-03 E30–E39 / H30–H39):** endpoint **E21–E29** (sesi) dan **E40–E51** (katalog, tempat, pengaturan); usulan PLAN-04 mulai **E60**. Layar HP **H16–H29**, portal **W13–W15**, aturan turunan **AT2-xx**, uji **U2-xx**, deploy **D2-xx**, risiko **RK2-xx**, keputusan pemilik **KP2-xx**, tugas terjadwal **J2-xx**.

---

## 0. Ringkasan & ketergantungan (baca dulu)

### 0.1 Isi singkat

Pedagang (atau Admin atas namanya) mengisi **dagangan** (nama, harga, foto) dan menggeser **Tersedia/Habis** dari menu bawah **Dagangan**; menyimpan **tempat mangkal + jadwal**; mengatur **antar, ongkir, radius, dan tombol telepon/WA**. Setiap hari pedagang cukup menekan **Mulai Jualan**: sistem memilih tempat tersimpan terdekat (atau bertanya "Jualan di sini?"), lalu pedagang tampil di peta pembeli. Selama berjualan pedagang bisa **Istirahat/Lanjut**, berganti **Keliling | Mangkal** dengan satu ketukan, dan menyalakan/mematikan **"Bisa antar sekarang"**. Mode Keliling mengirim lokasi otomatis; mode Mangkal memakai geofence dan bertanya **"Anda pindah tempat?"** saat keluar radius. Lokasi usang **disembunyikan tanpa hukuman**, sesi **berakhir otomatis** bila terlalu lama tanpa kabar. Tidak ada status baru.

### 0.2 Apa yang sudah ada vs yang dibuat plan ini

| Data / fitur | Sudah ada (PLAN-01) | Dibuat PLAN-02 |
|---|---|---|
| `selling_status`, `delivery_enabled/fee/radius_km`, `delivery_available_now`, `show_contact`, `timezone`, `timezone_source` di `tbm_seller_profiles` | Ya (kolom; `selling_status` selalu OFFLINE) | Diisi & diubah sungguhan |
| `tbm_seller_spots` (nama, alamat, patokan, foto, lat/lng, `is_primary`, `source`, `last_used_at`, `area_code`, `custom_area_name`) | Ya (titik utama dari W04) | Tambah/ubah/hapus oleh pedagang & Admin; dibuat dari GPS |
| Jadwal tempat mangkal | Tidak | `tbm_seller_spot_schedules` |
| Katalog | Tidak | `tbm_products`, `tbm_product_photos` |
| Sesi, mode, posisi live, keluar radius | Tidak | `tbr_selling_sessions`, `tbr_seller_live_positions`, `tbh_selling_session_events` |
| Parameter `lokasi.*`, `sesi.*`, `pesanan.radius_antar_default_km` | Ya (seed 39, `params.rs` CATALOG) | Dipakai; **tidak ada parameter baru** |
| Kanal `kl_lokasi`, `kl_sesi` | Ya (dibuat app) | Dipakai |
| Endpoint pedagang bertoken | Tidak (KPT-119) | E21–E29, E40–E51 (spec & kode; aktif setelah token) |

### 0.3 Evaluasi ukuran & pemecahan (diputuskan KPT-135)

PLAN-02 menurut ROADMAP berukuran L tetapi berisiko melebihi. Perkiraan analis: katalog + tempat + pengaturan + portal ≈ 1,5–2 minggu; sesi + lokasi latar + geofence + foreground service + job + uji perangkat ≈ 3–4 minggu. Bagian sesi juga membawa risiko di luar kendali tim (deklarasi Play Console, HP yang mematikan app di latar).

| Paket | Isi | Ukuran | Bisa sebelum token? | Membuka |
|---|---|---|---|---|
| **PLAN-02a Katalog, tempat & menu Dagangan** | Katalog + Tersedia/Habis + foto, hitung stok (pengaturan), tempat mangkal + jadwal (CRUD), Pengaturan Lapak (antar, ongkir, radius, `show_contact`, ganti foto lapak), **salinan publik foto lapak/produk/tempat + salin foto lama (KPT-158, AT2-25..28)**, menu Dagangan & baris ringkas Beranda, **portal Admin W13–W15** (pendampingan BP-09), sembunyikan produk | M | **Sebagian besar ya** (portal + migration + domain) | PLAN-03 Tahap B: E32 katalog, kata kunci produk, jadwal "Biasanya di sini" (C3-04, C3-05); **foto lapak & tempat di E30/E31** (Tahap A sudah berjalan, KPT-158) |
| **PLAN-02b Sesi & lokasi** | Mulai/Istirahat/Lanjut/Berhenti, mode Keliling \| Mangkal, "Jualan di sini?" / "Mangkal di sini?", kirim lokasi, geofence + "Anda pindah tempat?", visibilitas, auto selesai, zona dari posisi pertama, "Bisa antar sekarang", kartu sesi, notifikasi `kl_lokasi`/`kl_sesi`, Admin hentikan sesi | L | Migration, domain, job, prototipe HP tanpa server: ya; endpoint: tidak | PLAN-03 Tahap B: pin LIVE, BR-LOK-02/08, filter mode & antar (C3-01..C3-03); PLAN-04 |

**Keputusan (KPT-135):** pecah menjadi dua paket **dalam satu dokumen ini** (bagian bertanda **[02a]** / **[02b]**), dengan status terpisah di ROADMAP. 02a dan 02b boleh berjalan paralel (backend 02a + prototipe lokasi HP 02b), tetapi **02b tidak boleh menunggu 02a selesai** karena jalur kritis M2 ada di 02b.

### 0.4 Yang bisa dikerjakan sebelum token login (KPT-119; cakupan disetujui KPT-150)

| Bagian | Bisa sekarang? | Catatan |
|---|---|---|
| Keputusan §12 (KP2) | **Selesai** | KPT-135..150, 158 (2027-01-01) |
| **Salinan publik foto (AT2-25..28)** + perintah salin foto lapak/tempat yang sudah ada | **Ya, dianjurkan paling awal** | Tidak butuh token (unggah lewat portal Admin); langsung mengisi `stall_photo_url` / `spots[].photo_url` E30/E31 PLAN-03 Tahap A |
| Mockup H07 (isi), H16–H29, W13–W15 | Ya | kl-uiux-expert |
| Spec `openapi.yaml` E21–E29, E40–E51 | Ya | Versi minor berikutnya; urutan dengan PLAN-03 (0.4.0) diatur kl-api |
| Migration §5 + seeder alasan `PRODUK_SEMBUNYI` | Ya | kl-db |
| **Modul domain** (`session`, `catalog`, `schedule`, zona dari koordinat) + uji unit | Ya | Tidak bergantung framework (KPT-035); berisi semua AT2 |
| **Portal Admin W13–W15 + perubahan W05/W03/W02** | **Ya** | Memakai sesi cookie Admin, bukan token. Admin bisa mengisi katalog, tempat & jadwal pedagang sungguhan → data nyata untuk PLAN-03 Tahap B (E32, jadwal) |
| Job J2-01..J2-04 + uji langsung | Ya | Diuji dengan data sesi hasil seeder |
| Perintah dev `sesi:simulasi` (khusus dev) + seeder DB3-3 sesi live | Ya | Menyuntik sesi Keliling/Mangkal palsu agar PLAN-03 Tahap B bisa dibangun & diuji tanpa app Pedagang |
| Handler E21–E51 + uji fitur | **Kode & uji ya, aktif tidak** | Uji fitur memakai penyuntikan pengguna **khusus `cfg(test)`**. **Dilarang** membuat jalan pintas login / header "pura-pura pedagang" di server yang berjalan, termasuk dev |
| App Pedagang: Dagangan, Pengaturan Lapak, kartu sesi, lembar-lembar | Ya, dengan **data palsu di lapisan repository** | Tidak mengedit klien hasil generate |
| **Prototipe lokasi di HP sungguhan** (foreground service Keliling, geofence Mangkal, notifikasi 3 aksi, pemakaian baterai) tanpa server — catat ke log lokal | **Ya, paling dianjurkan** | Risiko terbesar PLAN-02b ada di perilaku HP (RK2-02); temukan lebih awal |
| Bahan deklarasi lokasi latar Play Console (teks + video) | Ya | D2-06 |
| Endpoint E21–E51 dipanggil app sungguhan | **Tidak** | Menunggu token (resmi atau buatan sendiri setelah 11 Jan 2027) |

### 0.5 Urutan yang diusulkan

```mermaid
flowchart LR
    K["KP2 diputuskan<br/>(KPT-135..150, 158)"] --> SPEC["kl-api: spec E21-E29, E40-E51"]
    K --> UX["kl-uiux: mockup H07, H16-H29, W13-W15"]
    SPEC --> DB["kl-db: migration §5"]
    DB --> DOM["kl-api: domain + job + uji"]
    DOM --> WEB["kl-web: W13-W15 (02a)<br/>Admin isi katalog & jadwal"]
    DOM --> SIM["sesi:simulasi + seeder (dev)"]
    WEB --> P3B1["PLAN-03 Tahap B: E32, jadwal"]
    SIM --> P3B2["PLAN-03 Tahap B: LIVE, sembunyi"]
    UX --> MOB["kl-mobile: UI data palsu + prototipe lokasi"]
    TOK["Token login (KPT-119)"] --> API["Aktifkan E21-E51"]
    MOB --> API
    API --> M2(("M2 Pedagang bisa jualan"))
    P3B2 --> M2
```

---

## 1. Latar & referensi

Pembeli hanya akan memakai KAKI LIMA bila peta berisi pedagang yang benar-benar ada dan dagangannya jelas. PLAN-02 menyediakan sisi pedagang: apa yang dijual, di mana biasanya, dan kapan sedang berjualan — dengan beban pedagang serendah mungkin (PR-01: Mulai Jualan, tandai Habis = 1 ketukan; PR-03: Admin boleh mengisi semuanya).

| Kode | Isi | Bagian | Paket |
|---|---|---|---|
| D1 | Menginformasikan lokasi tempat mangkal terkini | §3.3, §4, E22–E28, H07, H16–H21 | 02b (+ tempat di 02a) |
| D2 | Menginformasikan barang dagangan: foto, harga, ketersediaan, deskripsi | §3.2, E40–E45, H22–H23, W13 | 02a |
| D5 (sebagian) | Melihat stok (Tersedia/Habis; angka bila hitung stok) | H22 | 02a |
| UR-KAT-01, 02, 03 (pengaturan), 04 (tampilan), 07 (sembunyikan produk) | | §3.2 | 02a |
| UR-LOK-01..09 | Sesi, mode, lokasi, geofence, izin latar | §3.3, §4 | 02b |
| UR-PSN-15 | Sakelar "Bisa antar sekarang" | AT2-30, E29 | 02b |
| UR-CARI-08 (sakelar) | `show_contact` di Pengaturan Lapak | AT2-21, E51 | 02a |
| UR-NTF-04 | Notifikasi "Anda pindah tempat?" 3 aksi | §8 | 02b |
| UR-ADM-03 (dampingi), UR-AKN-04 (hentikan sesi saat nonaktif) | Portal | §6 | 02a/02b |
| BR-LOK-01..11, BR-STK-01..03, BR-PSN-03/04, BR-WKT-01/02/06, BR-AKN-02, BR-AMN-09 | | §3 | |
| NFR-01, 03, 04, 05, 06, 08, 12 | | §3.4, §11 | |
| BP-02, BP-03, BP-09 (TB pendampingan, T3 efek sesi) | | §4 | |

---

## 2. Ruang lingkup

### 2.1 Masuk lingkup

| # | Item | Paket |
|---|---|---|
| L1 | Katalog: tambah/ubah/hapus produk (nama, harga; foto disarankan, boleh menyusul — KPT-136; satuan & deskripsi opsional), urutan, geser **Tersedia/Habis** | 02a |
| L2 | Hitung stok per produk di "Isian lain" (mati default): isi jumlah, 0 → Habis otomatis. **Pemotongan saat pesanan diterima = PLAN-04**. Fitur pertama yang dipotong bila terlambat (RM-2, KPT-013) | 02a |
| L3 | Menu bawah **Dagangan** + baris ringkas "4 tersedia · 1 habis — Ubah" di Beranda | 02a |
| L4 | Tempat mangkal: daftar, ubah nama/patokan/foto, jadikan utama, hapus; **jadwal per tempat** (manual, T10) | 02a |
| L5 | Pengaturan Lapak: melayani antar, ongkir, radius antar, tombol telepon/WA (`show_contact`), ganti foto lapak (KPT-138) | 02a |
| L5a | **Foto publik (KPT-158):** salinan publik diperkecil untuk foto lapak, produk, dan tempat, terpisah dari folder privat (foto KTP & asli foto lapak); salin foto lapak/tempat yang sudah ada; E30/E31 PLAN-03 mengisi URL foto (AT2-25..28) | 02a |
| L6 | Portal Admin: katalog (termasuk **sembunyikan produk**), tempat & jadwal, pengaturan lapak atas nama pedagang, semua tercatat "oleh Admin" | 02a |
| L7 | Mulai Jualan (pilih tempat otomatis / "Jualan di sini?"), Istirahat ↔ Lanjut, Berhenti Jualan | 02b |
| L8 | Mode Keliling \| Mangkal selama sesi, lembar "Mangkal di sini?" | 02b |
| L9 | Kirim lokasi Keliling (foreground service + notifikasi `kl_sesi`), "Saya di sini sekarang" (UR-LOK-04) | 02b |
| L10 | Geofence Mangkal + "Anda pindah tempat?" (notifikasi `kl_lokasi` 3 aksi, atau dialog dalam app bila izin latar ditolak) | 02b |
| L11 | Visibilitas ke pembeli (BR-LOK-02/08) dihitung saat permintaan; info ke pedagang bila pinnya sedang tidak terlihat (KPT-144) | 02b |
| L12 | Auto selesai sesi (Keliling tanpa lokasi, Mangkal setelah jadwal / batas jam) + pengingat sebelumnya (KPT-143) | 02b |
| L13 | Zona waktu lapak dari posisi pertama Mulai Jualan (selama bukan koreksi Admin) | 02b |
| L14 | Sakelar "Bisa antar sekarang" di kartu sesi, reset setiap Mulai Jualan | 02b |
| L15 | Efek nonaktif Admin / akun nonaktif: sesi dihentikan; Admin bisa **Hentikan sesi** (KPT-145) | 02b |
| L16 | Riwayat sesi berposisi untuk bukti (BR-AMN-09), 90 hari, tanpa riwayat jejak lokasi (KPT-146) | 02b |

### 2.2 Di luar lingkup

| Item | Plan |
|---|---|
| Tab **Pesanan**, pesanan baru, potong/kembalikan stok, "ada pesanan aktif" saat Berhenti (pengingat BP-03 Y7 aktif begitu PLAN-04 ada) | PLAN-04 |
| Terima Open PO, produk tidak ikut Open PO, kuota | PLAN-05 |
| Tambah barang request ke katalog | PLAN-06 |
| Laporan barang laris, ringkasan omzet | PLAN-08 |
| Peta sebaran pedagang di portal, cari produk lintas lapak | PLAN-08 |
| Kategori per produk (UR-KAT-01 opsional) | Rilis 2 (KPT-137) |
| Usulan jadwal otomatis dari riwayat | Rilis 2 (T10) |
| Siaran lokasi live via Reverb | Tidak di rilis 1 untuk pembeli (KPT-129, polling); app Pedagang tidak butuh live |
| Notifikasi pembeli "favorit mulai berjualan" | Rilis 2 (UR-CARI-06) |
| iOS | Rilis 2 |

---

## 3. Aturan bisnis yang berlaku

### 3.1 Aturan dari USER_REQUIREMENTS & keputusan sebelumnya

| ID | Ringkas | Penerapan |
|---|---|---|
| BR-STK-01, UR-KAT-02 | Tersedia/Habis satu geser, bertahan sampai diubah | AT2-04, E43 |
| BR-STK-02, UR-KAT-03 | Hitung stok opsional | AT2-06 (pengaturan saja; potong di PLAN-04) |
| BR-STK-03, UR-KAT-04 | Habis tidak bisa dipesan langsung, tetap tampil abu-abu | Atribut `is_available`; validasi pesan di PLAN-04 |
| UR-KAT-07 | Admin sembunyikan produk melanggar | AT2-08, W13 |
| BR-LOK-01 | Keliling kirim tiap 30 detik / 50 m, hanya saat sesi | AT2-40 |
| BR-LOK-02 | Keliling > `lokasi.sembunyi_menit` tanpa posisi → tidak tampil, tanpa penanda | AT2-50 (dihitung saat permintaan, PLAN-03 AT3-02) |
| BR-LOK-03 | Auto selesai | AT2-52..54 |
| BR-LOK-04 | Di luar sesi hanya tempat tersimpan | Baris live dihapus saat S4 (AT2-35) |
| BR-LOK-05 | Hanya TERVERIFIKASI | AT2-31 |
| BR-LOK-06..11 | Mangkal, geofence, ganti mode, "Jualan di sini?", izin latar, tempat baru | AT2-32..46 |
| BR-PSN-03, UR-PSN-15 | "Bisa antar sekarang", reset tiap Mulai | AT2-30, AT2-22 |
| BR-PSN-04 | Ongkir tetap per pesanan, boleh Rp0 | AT2-20 |
| BR-AKN-02, AT-07, AT-08 | Nonaktif → sesi dihentikan | AT2-36 |
| BR-AKN-03, AT-16 | `show_contact` | AT2-21 |
| BR-WKT-01/02/06, AT-15 | Zona dari posisi pertama; jadwal jam lokal | AT2-13, AT2-33 |
| BR-AMN-09, NFR-08 | Catat waktu, pelaku, posisi | AT2-60 |
| NFR-03 | Hemat baterai | AT2-40, AT2-42 |
| NFR-06, KPT-132 | Tanpa riwayat jejak; posisi pedagang persis ke pembeli | AT2-60, AT2-61 |
| KPT-121/122 | Tersembunyi = "Biasanya di sini" di sisi pembeli | PLAN-03; PLAN-02 hanya menyediakan data |
| PLAN-01 AT-10 | Tenggat disimpan saat transaksi dibuat; parameter perilaku app berlaku setelah muat ulang | `auto_end_at` disimpan (AT2-52) |

### 3.2 [02a] Katalog & Pengaturan Lapak

| ID | Aturan |
|---|---|
| AT2-01 | **Isian produk.** Wajib: **nama** (2–60 huruf) dan **harga** (bilangan bulat Rupiah **Rp100–Rp10.000.000**, kelipatan Rp100 tidak diwajibkan). **Foto: disarankan, boleh menyusul (KPT-136**, UR-KAT-01 diubah): produk tanpa foto tetap tersimpan dan tampil dengan ilustrasi pengganti PLAN-03 AT3-20 + pengingat "Tambah foto agar pembeli tertarik" di H22. Kategori per produk tidak ada di rilis 1 (KPT-137). Opsional, disembunyikan di "Isian lain (boleh dikosongkan)": satuan (≤ 20 huruf, mis. "porsi", "ikat", "kg"), deskripsi (≤ 300 huruf), foto tambahan (total maks. **5**), hitung stok |
| AT2-02 | **Nama produk tidak harus unik** dalam satu lapak (pedagang bisa punya "Es teh" dan "Es teh" ukuran besar); app memberi peringatan lunak "Nama ini sudah ada" tanpa menolak |
| AT2-03 | **Batas jumlah:** maks. **200 produk aktif** per lapak (sama dengan batas E32 PLAN-03). Ke-201 → 422 "Dagangan sudah 200. Hapus yang tidak dijual lagi." Konfigurasi teknis, bukan parameter |
| AT2-04 | **Tersedia/Habis** (`is_available`) satu geser dari H22, berlaku seketika (pembeli melihat setelah cache PLAN-03 ≤ 15 detik). Produk baru default **Tersedia**. Status bertahan melewati sesi (tidak direset saat Mulai/Berhenti Jualan) |
| AT2-05 | **Urutan tampil** diatur pedagang (tahan & geser di H22) atau Admin; produk baru masuk paling atas. Pembeli melihat Tersedia dulu, lalu urutan ini (PLAN-03 E32) |
| AT2-06 | **Hitung stok (opsional, mati default):** sakelar per produk + jumlah (bilangan bulat 0–9.999). Mengisi jumlah 0 → produk otomatis Habis; mengubah jumlah dari 0 ke > 0 → otomatis Tersedia. Menggeser Habis secara manual tetap boleh walau stok > 0. Angka hanya terlihat pedagang & Admin (KPT-127). Pemotongan/pengembalian stok dari pesanan di PLAN-04 (STATUS_FLOW O5/O12/O16) |
| AT2-07 | **Hapus produk** = hapus lunak (`deleted_at`), konfirmasi satu dialog. Riwayat pesanan PLAN-04 memakai salinan nama & harga sehingga tidak terpengaruh. Perubahan harga hanya berlaku untuk pesanan baru (PLAN-04 menyalin harga saat pesanan dibuat) |
| AT2-08 | **Disembunyikan Admin** (UR-KAT-07): Admin memilih alasan grup `PRODUK_SEMBUNYI` + catatan opsional. Produk hilang dari pembeli (E32 & kata kunci). Pedagang tetap melihatnya di H22 berlabel "Disembunyikan Admin: {alasan}" + tombol WhatsApp Admin; pedagang **tidak bisa** menampilkannya kembali, tetapi boleh mengubah isinya. Admin dapat "Tampilkan lagi". Bukan status baru (atribut `hidden_by_admin_at`) |
| AT2-09 | **Foto unggahan** (produk, tempat, lapak): kamera atau galeri (AT-23), JPG/PNG/WEBP ≤ 5 MB. Server memeriksa jenis file dan membuang EXIF (`services/images.rs`, sama dengan PLAN-01), lalu membuat **salinan publik** menurut AT2-25..28. *(v1.1: koreksi — `services/images.rs` saat ini hanya membuang metadata JPG/PNG tanpa mengubah ukuran; portal memperkecil di browser. Ukuran 1.080/320 px versi 1.0 diganti 640/160 px AT2-25 dan pembuatannya di server, lihat §11.1)* |
| AT2-10 | **Tempat mangkal** dibuat dari (a) W04/W14 oleh Admin (pilih di peta), (b) lembar "Mangkal di sini?" / "Jualan di sini?" dari GPS (02b), atau (c) H25 "Tambah tempat dari lokasi saya sekarang". Nama terisi otomatis (AT2-14), patokan & foto opsional (BR-LOK-11) |
| AT2-11 | **Tidak ada tempat kembar:** membuat tempat baru dalam `lokasi.mangkal_radius_m` dari tempat tersimpan → memakai tempat yang sudah ada (respons memberi tahu "Memakai tempat: Depan SDN 3"). Admin di W14 mendapat peringatan, boleh tetap menyimpan |
| AT2-12 | **Batas tempat:** maks. **10 tempat aktif** per lapak (PLAN-03 menampilkan 5 teratas). Bila penuh saat pedagang menyimpan tempat baru dari GPS, tempat **bukan utama, tanpa jadwal, dan paling lama tidak dipakai** otomatis dihapus lunak + toast "Tempat lama {nama} dihapus". Bila semua berjadwal/utama → 422 dengan saran hapus di H25 *(KPT-139)* |
| AT2-13 | **Jadwal** per tempat: baris (hari 1–7 ISO, Senin = 1; jam mulai; jam selesai) dalam **jam setempat lapak** (BR-WKT-02); beberapa baris per tempat boleh (mis. Sen–Jum 06.00–10.00 dan Sab 07.00–12.00). Jam selesai ≤ jam mulai berarti **melewati tengah malam** (mis. 18.00–02.00 selesai keesokan hari), lama maks. 24 jam *(KPT-142)*. Baris yang bertumpuk pada hari & tempat yang sama ditolak. Satu lapak boleh punya jadwal di beberapa tempat pada hari yang sama asal jamnya tidak bertumpuk (peringatan, bukan penolakan) |
| AT2-14 | **Nama tempat otomatis** (UR-LOK-03): app memakai geocoder bawaan HP (Android `Geocoder`, gratis) untuk nama jalan/tempat; bila gagal, server memberi nama kelurahan terdekat dari `tbm_areas` ("Dekat Sukajadi"); bila keduanya gagal "Tempat jualan {n}". Server juga mengisi `area_code` dari kelurahan/kecamatan terdekat. Tanpa API geocoding berbayar di server *(KPT-148)* |
| AT2-15 | **Tempat utama** (`is_primary`): satu per lapak; dipakai sebagai pilihan bila dua tempat sama dekat dan sebagai acuan zona saat belum pernah Mulai Jualan. Menghapus tempat utama → tempat dengan `last_used_at` terbaru menjadi utama |
| AT2-16 | **Hapus tempat** = hapus lunak (jadwalnya ikut tidak berlaku). Tempat yang **sedang dipakai** sesi Mangkal tidak bisa dihapus (409 "Tempat ini sedang Anda pakai. Ganti tempat dulu.") |
| AT2-20 | **Antar:** sakelar "Saya bisa mengantar" (`delivery_enabled`, mati default). Bila nyala: ongkir Rp0–Rp50.000 (default Rp0, tarif tetap per pesanan, BR-PSN-04) dan radius 0,5–10 km step 0,5 (kosong = `pesanan.radius_antar_default_km`). Mengubah sakelar ini **saat sesi berjalan** langsung menyalin nilainya ke `delivery_available_now` |
| AT2-21 | **Tombol telepon/WA** (`show_contact`, default nyala): teks sakelar "Tampilkan tombol telepon & WhatsApp di halaman lapak" + keterangan "Pembeli yang sudah masuk bisa menelepon / WA Anda dari halaman lapak" (C3-03). Berlaku seketika |
| AT2-22 | *(diisi 02b)* `delivery_available_now` direset ke `delivery_enabled` setiap Mulai Jualan (AT-17) |
| AT2-23 | **Data lapak yang boleh diubah pedagang sendiri:** foto lapak dan isian AT2-20/21. **Nama usaha, kategori, tipe lapak** diubah lewat Admin (tombol "Minta ubah lewat Admin" → WhatsApp Admin) *(KPT-138)*. Zona waktu tidak pernah diubah pedagang |
| AT2-24 | **Semua perubahan oleh Admin** (katalog, tempat, jadwal, pengaturan) dicatat `tbh_audit_logs` dengan pelaku Admin dan tampil di app sebagai "Diubah Admin" pada item terkait (UR-ADM-03). Pedagang menerima satu notifikasi ringkas per 10 menit (§8, *KPT-147*) |
| AT2-25 | **Salinan publik foto lapak (KPT-158).** Setiap foto lapak yang tersimpan (unggah W04/W05/W15, ganti foto lapak dari H24/E51b) menghasilkan **dua salinan publik** di server: **sedang** sisi terpanjang **640 px** (Detail Lapak E31) dan **kecil** sisi terpanjang **160 px** (kartu & daftar E30). Salinan di-*encode* ulang dari piksel (bukan disalin byte demi byte) sebagai **JPEG** kualitas ± 80, sRGB, tanpa EXIF/XMP/ICC/komentar, tidak diperbesar bila asli lebih kecil, rasio dipertahankan (tanpa potong). Nama file acak (bukan id lapak, mencegah tebak URL), mis. `media/stall/{acak32}_640.jpg` dan `…_160.jpg`. **Asli foto lapak tetap di folder privat** `sellers/stall` (bukti verifikasi, hanya Admin W05) bersama foto KTP `sellers/ktp` yang **tidak pernah** mendapat salinan publik |
| AT2-26 | **Foto produk & tempat publik dengan pola yang sama (KPT-158, C3-05).** Foto produk (`tbm_product_photos`) dan foto tempat mangkal disimpan **hanya** sebagai salinan publik 640 px + 160 px (AT2-25; tidak ada asli privat karena bukan data identitas). E32 PLAN-03 `photo_urls[]` = URL 640 px urut `sort_order`; daftar produk H22/W13 memakai 160 px; E31 `spots[].photo_url` = URL 640 px. Produk tanpa foto → `photo_urls: []` (KPT-136) |
| AT2-27 | **Lokasi publik terpisah.** Salinan publik hanya ditulis ke disk/prefiks publik (`media/…`: `media/stall/`, `media/products/`, `media/spots/`); folder privat (`storage/app/private`, termasuk `sellers/ktp`, `sellers/stall`) **tidak pernah** dilayani langsung. URL dibentuk server dari path publik (dasar URL dari konfigurasi, D2-11); respons API tidak pernah memuat path privat. Gagal membuat salinan → unggahan ditolak 422 `errors.photo` "Foto tidak bisa dibaca. Coba foto lain." (tidak ada foto setengah jadi) |
| AT2-28 | **Ganti, hapus & foto yang sudah ada.** Saat foto lapak diganti / foto produk-tempat dihapus: baris DB menunjuk file baru dalam transaksi, **salinan publik lama dihapus** oleh job antrian ± 5 menit setelahnya (memberi waktu cache E30/E31 ≤ 15 + 10 detik habis; URL baru berbeda sehingga tidak perlu purge cache). Asli privat foto lapak lama ikut dihapus (data minimal; jejak perubahan ada di `tbh_audit_logs`). Hapus lunak produk/tempat tidak menghapus file; file dibuang bersama penghapusan permanen (bila ada). **Foto lapak & tempat yang sudah tersimpan sebelum fitur ini** dibuatkan salinan lewat perintah satu kali `media:buat-salinan` (idempoten: melewati yang sudah punya salinan, mencatat yang gagal tanpa berhenti; asli privat foto **tempat** dihapus setelah salinannya berhasil sesuai AT2-26, asli foto **lapak** tetap privat) — dijalankan setelah migration kolom baru (D2-12). Selama belum ada salinan, URL = null dan app memakai ilustrasi (AT3-20) |

### 3.3 [02b] Sesi, mode & lokasi

| ID | Aturan |
|---|---|
| AT2-30 | **"Bisa antar sekarang"** (UR-PSN-15): sakelar di kartu sesi, hanya tampil bila `delivery_enabled` dan status BERJUALAN (tidak saat Istirahat). Satu ketukan, berlaku seketika, dicatat sebagai event `BISA_ANTAR` |
| AT2-31 | **Mulai Jualan (S1)** hanya bila `verification_status = TERVERIFIKASI` dan akun tidak dinonaktifkan; selain itu 403 `BELUM_BISA_JUALAN` dengan pesan sesuai status (Menunggu: "Lapak Anda masih diperiksa Admin."; Nonaktif: alasan + "Hubungi Admin"). App mengirim posisi saat ini (izin lokasi "saat dipakai" wajib; bila ditolak: layar H19 menjelaskan, tanpa posisi tidak bisa mulai — S1 "izin lokasi aktif") |
| AT2-32 | **Mode awal (M0)** = `last_selling_mode` lapak; sesi pertama dari tipe lapak (KELILING → Keliling; MANGKAL/KEDUANYA → Mangkal) (BR-LOK-09). Mode awal Mangkal: pilih tempat tersimpan **dalam `lokasi.mangkal_radius_m`** dari posisi; bila lebih dari satu: (1) jadwalnya mencakup sekarang, (2) terdekat, (3) utama |
| AT2-33 | **Zona waktu dari posisi pertama:** pada setiap S1, bila `timezone_source = OTOMATIS`, server menentukan zona dari posisi (kecamatan terdekat yang punya koordinat di `tbm_areas` dalam 50 km → zona provinsinya; tidak ketemu → zona tetap). Bila berbeda dari yang tersimpan → diperbarui, dicatat audit `seller.timezone_auto`; jadwal yang sudah tersimpan tetap dibaca sebagai jam setempat zona baru (BR-WKT-06). `timezone_source = ADMIN` tidak pernah ditimpa |
| AT2-34 | **"Jualan di sini?" (H16):** bila mode awal Mangkal tetapi tidak ada tempat dalam radius, sesi **tetap dimulai** sebagai **Keliling sementara** (pin langsung tampil, lokasi dikirim) dan app menampilkan lembar [Ya, mangkal di sini] / [Saya keliling]. "Ya" → M1 dengan tempat baru; "Saya keliling" atau lembar ditutup → tetap Keliling. Mulai Jualan tetap 1 ketukan dan pedagang tidak pernah "belum mulai" karena lupa menjawab *(KPT-140; STATUS_FLOW §3.1 M0 v1.4)* |
| AT2-35 | **Satu sesi aktif per lapak.** S1 saat sudah BERJUALAN/ISTIRAHAT (mis. ketukan ganda, HP kedua, ulang kirim) → 200 dengan sesi yang sedang berjalan (idempoten, NFR-04). S4 membuat baris sesi tertutup, **menghapus baris posisi live**, mengosongkan mode, menyimpan `last_selling_mode` (M4) |
| AT2-36 | **S4 oleh sistem/Admin:** V6 (pedagang dinonaktifkan), penonaktifan akun (AT-08), **Hentikan sesi** oleh Admin di W05 tanpa menonaktifkan lapak (*KPT-145*; S4 pelaku Admin, STATUS_FLOW §3 v1.4; audit `session.admin_stop` + push `SESI_DIHENTIKAN_ADMIN`), dan auto selesai (AT2-52..54) menutup sesi dalam transaksi yang sama dengan perubahan `selling_status`. App mengetahuinya dari push / respons berikutnya dan menghentikan foreground service & geofence. Pesanan aktif (PLAN-04) tidak dibatalkan |
| AT2-37 | **Istirahat (S2) / Lanjut (S3):** mode & tempat tetap. Keliling **tetap mengirim lokasi** selama Istirahat agar pin tetap tampil berlabel Istirahat (STATUS_FLOW S2 "tetap tampil") *(KPT-149)*. Kontrol segmen & sakelar antar disembunyikan saat Istirahat |
| AT2-38 | **Ganti ke Mangkal (M1):** app mengambil posisi sekali; tempat tersimpan dalam radius → langsung dipakai (toast "Mangkal di {nama}"); tidak ada → lembar **"Mangkal di sini?"** (H17) dan mode **belum berubah** sampai "Ya, mangkal di sini" (Batal = tetap Keliling). Posisi live Mangkal = **koordinat tempat**, bukan GPS mentah (BR-LOK-06). `last_used_at` tempat diperbarui |
| AT2-39 | **Ganti ke Keliling (M2):** geofence dilepas, `current_spot_id` dan `left_spot_at` dikosongkan, posisi = GPS saat itu, foreground service mulai |
| AT2-40 | **Kirim lokasi Keliling:** app mengirim tiap `lokasi.interval_kirim_detik` atau setelah berpindah ≥ `lokasi.jarak_kirim_meter` (nilai dari E10), hanya saat sesi; posisi dengan akurasi > 100 m tidak dikirim kecuali tidak ada yang lebih baik selama 2 menit. Server menerima paling sering 1 kali / 10 detik per lapak (lebih sering diabaikan tanpa error), mengabaikan titik yang lebih lama dari yang tersimpan, dan menolak `recorded_at` > 2 menit di depan jam server. **Hanya titik terakhir yang disimpan** (tanpa riwayat jejak, NFR-06). Offline: app menyimpan **titik terakhir saja** dan mengirimnya saat sinyal kembali |
| AT2-41 | **"Saya di sini sekarang"** (UR-LOK-04) hanya di mode Keliling: memaksa kirim posisi segera (mis. setelah HP sempat mati). Di mode Mangkal padanannya adalah memilih ulang tempat lewat segmen |
| AT2-42 | **Geofence Mangkal:** dipasang di HP dengan pusat koordinat tempat dan radius `lokasi.mangkal_radius_m` (butuh izin latar). Saat keluar radius app mengambil posisi baru; **dianggap keluar** bila jarak ke tempat > radius + akurasi posisi (mencegah salah picu karena GPS melompat). Lalu app menampilkan notifikasi "Anda pindah tempat?" dan melapor ke server (E24 `trigger = GEOFENCE_KELUAR`) → server mengisi `left_spot_at` |
| AT2-43 | **Kembali ke dalam radius sebelum menjawab** (geofence masuk, atau posisi saat app dibuka dalam radius) → dianggap tidak pindah: `left_spot_at` dikosongkan otomatis, notifikasi ditarik. Tidak ada event jawaban |
| AT2-44 | **Jawaban "Anda pindah tempat?"** (E25, langsung dari tombol notifikasi tanpa membuka app): **Mangkal di Sini** → tempat tersimpan terdekat dalam radius posisi baru, atau tempat baru dengan nama otomatis (tanpa lembar; nama bisa diubah nanti di H25) (M3); **Keliling** → M2; **Berhenti Jualan** → S4 (bila PLAN-04 aktif dan ada pesanan aktif: app dibuka dan pengingat BP-03 Y7 tampil). Ketiga pilihan mengosongkan `left_spot_at`; pin tampil lagi pada permintaan pembeli berikutnya |
| AT2-45 | **Izin latar ditolak (BR-LOK-10):** geofence tidak dipasang; posisi dicek saat app dibuka (dan saat pesanan masuk, PLAN-04) lewat E24 `trigger = APP_DIBUKA`; bila di luar radius server mengisi `left_spot_at` dan app menampilkan **dialog** 3 pilihan yang sama. Izin latar diminta **sekali** saat pertama memilih Mangkal dengan layar penjelasan H20; bila ditolak tidak diminta lagi otomatis (bisa dari H24 "Nyalakan lokasi latar") |
| AT2-46 | **Tempat dari jawaban/lembar** mengikuti AT2-11..14 (tanpa kembar, batas 10, nama otomatis) |
| AT2-50 | **Visibilitas ke pembeli** dihitung saat permintaan pembeli (PLAN-03 AT3-02), **tanpa job penyembunyian**: Keliling tampil bila `location_at ≥ now − lokasi.sembunyi_menit`; Mangkal tampil bila `left_spot_at` kosong atau `≥ now − lokasi.pindah_sembunyi_menit`. Tidak ada status baru, tidak ada hukuman, tidak memengaruhi tingkat penyelesaian (BR-LOK-08) |
| AT2-51 | **Info untuk pedagang (PR-05):** E21 mengirim `visible_to_buyers` + alasan; kartu sesi menampilkan baris kuning "Pembeli belum bisa melihat Anda — lokasi belum terkirim. Ketuk Saya di sini sekarang" (Keliling) atau "— jawab dulu: Anda pindah tempat?" (Mangkal) *(KPT-144)* |
| AT2-52 | **Tenggat auto selesai disimpan** (`auto_end_at`, AT-10) dan diperbarui pada setiap kejadian yang relevan; job J2-01 tiap menit menutup sesi yang `auto_end_at < now`. **Keliling:** `auto_end_at = location_at + sesi.auto_selesai_menit` (diperbarui setiap lokasi diterima; nilai parameter dibaca saat itu). Istirahat tidak menghentikan hitungan ini (AT2-37) |
| AT2-53 | **Mangkal berjadwal:** saat tempat dipilih (M0/M1/M3), bila ada baris jadwal tempat itu yang mencakup **sekarang** (jam lapak, termasuk lintas tengah malam), `auto_end_at = akhir baris itu + sesi.auto_selesai_menit` — angka "60 menit" BR-LOK-03 memakai parameter yang sudah ada `sesi.auto_selesai_menit` (default 60) *(KPT-141, tanpa parameter baru)*. Bila jadwal ada tetapi tidak mencakup sekarang (datang di luar jam), diperlakukan seperti tanpa jadwal |
| AT2-54 | **Mangkal tanpa jadwal:** `auto_end_at = waktu mode Mangkal dipilih + sesi.mangkal_maks_jam`. Ganti tempat (M3) atau ke Keliling menghitung ulang |
| AT2-55 | **Pengingat sebelum auto selesai** (PR-05): 10 menit sebelum `auto_end_at` server mengirim push `SESI_AKAN_BERAKHIR` di kanal `kl_lokasi` dengan aksi [Masih jualan] [Berhenti]. *Masih jualan* = app mengirim posisi (Keliling) atau memperpanjang (Mangkal: dihitung ulang seperti AT2-53/54 dari saat itu). Tanpa jawaban → J2-01 menutup sesi dan mengirim `SESI_DIAKHIRI_OTOMATIS` *(KPT-143)* |
| AT2-56 | Auto selesai **tidak** memengaruhi pesanan, tingkat penyelesaian, atau status verifikasi; pedagang cukup menekan Mulai Jualan lagi |
| AT2-60 | **Riwayat sesi (bukti BR-AMN-09):** event `MULAI`, `ISTIRAHAT`, `LANJUT`, `BERHENTI`, `GANTI_MODE`, `TEMPAT_DIPILIH`, `KELUAR_RADIUS`, `KEMBALI_RADIUS`, `JAWAB_PINDAH`, `BISA_ANTAR`, `AUTO_SELESAI`, `ADMIN_HENTIKAN` disimpan dengan waktu, pelaku, nilai lama/baru, dan posisi saat itu. **Pengiriman lokasi berkala tidak dicatat sebagai event.** Retensi **90 hari** lalu dihapus terjadwal; jejak lokasi berkala Keliling tidak disimpan sama sekali *(KPT-146)* |
| AT2-61 | **Privasi:** posisi live hanya keluar lewat endpoint publik PLAN-03 untuk presence LIVE; event berposisi hanya terlihat Admin (W05) dan PLAN-07; pedagang melihat riwayat sesinya sendiri tanpa peta jejak (tidak di rilis 1) |
| AT2-62 | **Dua HP satu akun pedagang** (diperbolehkan, KPT-027): sesi milik lapak, bukan perangkat; perintah dari HP mana pun berlaku; lokasi terbaru menang. App menampilkan "Lapak ini juga sedang dibuka di HP lain" bila menerima posisi dari `device` berbeda dalam 2 menit (informasi, tidak memblokir) |
| AT2-63 | **Nonaktif saat sesi:** setelah V6/AT-08 setiap endpoint sesi menjawab 403 (`BELUM_BISA_JUALAN` / `AKUN_DINONAKTIFKAN`); app menghentikan layanan lokasi saat menerima 403 atau push `PEDAGANG_DINONAKTIFKAN` |

### 3.4 Ringkas angka yang dipakai (semua parameter sudah ada, `params.rs` CATALOG)

| Parameter | Nilai awal | Dipakai | Dibaca |
|---|---|---|---|
| `lokasi.interval_kirim_detik` / `lokasi.jarak_kirim_meter` | 30 dtk / 50 m | AT2-40 | App (E10) |
| `lokasi.sembunyi_menit` | 10 mnt | AT2-50 | Server saat permintaan pembeli |
| `lokasi.mangkal_radius_m` | 150 m | AT2-11, 32, 38, 42 | App (E10) & server |
| `lokasi.pindah_sembunyi_menit` | 5 mnt | AT2-50 | Server saat permintaan pembeli |
| `sesi.auto_selesai_menit` | 60 mnt | AT2-52, 53 | Server saat kejadian, disimpan ke `auto_end_at` |
| `sesi.mangkal_maks_jam` | 12 jam | AT2-54 | Sama |
| `pesanan.radius_antar_default_km` | 2 km | AT2-20 | Server & app |

Konfigurasi teknis baru (`.env`, bukan parameter W09): batas produk 200, tempat 10, foto per produk 5, minimal jeda lokasi 10 detik, jeda pengingat 10 menit, retensi event 90 hari, jeda notifikasi perubahan Admin 10 menit, ukuran salinan foto publik 640/160 px, kualitas JPEG ± 80, jeda hapus salinan lama 5 menit.

---

## 4. Alur proses & status

### 4.1 Status

**Tidak ada status baru.** Memakai STATUS_FLOW §3 (`OFFLINE` / `BERJUALAN` / `ISTIRAHAT`, transisi S1–S4) dan §3.1 (mode, M0–M4) apa adanya. Yang ditambahkan plan ini hanya **atribut & penyimpanan**: `end_reason` sesi, `left_spot_at`, `auto_end_at`, `is_available`, `hidden_by_admin_at` — semuanya bukan status. Keputusan yang mengubah tafsiran STATUS_FLOW (KPT-140 Keliling sementara pada M0, KPT-145 Admin hentikan sesi sebagai S4 pelaku Admin) **sudah dicatat** di STATUS_FLOW v1.4 §3/§3.1, beserta nama tabel `tbr_selling_sessions` / `tbr_seller_live_positions` / `tbh_selling_session_events`.

| Transisi STATUS_FLOW | Endpoint / pemicu PLAN-02 | `end_reason` (S4) |
|---|---|---|
| S1 + M0 | E22 | — |
| S2 / S3 | E26 / E27 | — |
| S4 pedagang | E28; E25 `BERHENTI` | `PEDAGANG`, `PINDAH_TEMPAT_BERHENTI` |
| S4 sistem | J2-01 | `AUTO_TANPA_LOKASI`, `AUTO_JADWAL_SELESAI`, `AUTO_MANGKAL_MAKS` |
| S4 Admin | V6, nonaktif akun (AT-08), W05 Hentikan sesi | `ADMIN_NONAKTIF`, `AKUN_NONAKTIF`, `ADMIN_HENTIKAN` |
| M1 / M2 | E23; E25 `MANGKAL_DI_SINI` / `KELILING` | — |
| M3 | E25 `MANGKAL_DI_SINI` setelah keluar radius; E23 dengan tempat lain | — |
| M4 | bersama S4 | — |

### 4.2 Mulai Jualan

```mermaid
sequenceDiagram
    participant D as App Pedagang
    participant S as API /api/v1/seller
    participant DB as PostgreSQL
    D->>D: ketuk Mulai Jualan, ambil posisi (izin saat dipakai)
    D->>S: E22 POST session/start {lat,lng,accuracy_m}
    S->>DB: cek TERVERIFIKASI, sesi aktif? (idempoten)
    S->>S: mode awal (AT2-32), zona dari posisi (AT2-33)
    alt Mangkal & ada tempat dalam radius
        S->>DB: sesi + live (MANGKAL, tempat, auto_end_at AT2-53/54)
        S-->>D: 200 mode MANGKAL, spot
        D->>D: pasang geofence (minta izin latar bila pertama, H20)
    else Mangkal & tidak ada tempat
        S->>DB: sesi + live (KELILING sementara)
        S-->>D: 200 needs_confirmation JUALAN_DI_SINI + saran nama
        D->>D: lembar H16 [Ya, mangkal di sini] / [Saya keliling]
        D->>S: (bila Ya) E23 mode MANGKAL + new_spot
    else Keliling
        S->>DB: sesi + live (KELILING, auto_end_at = now + auto_selesai)
        S-->>D: 200 mode KELILING
        D->>D: foreground service + notifikasi kl_sesi
    end
    Note over S,DB: delivery_available_now := delivery_enabled; event MULAI berposisi
```

### 4.3 Mangkal: keluar radius & jawaban

```mermaid
flowchart TB
    A["Geofence keluar (atau app dibuka di luar radius, BR-LOK-10)"] --> B{"Jarak > radius + akurasi?"}
    B -->|Tidak| Z["Abaikan (GPS melompat)"]
    B -->|Ya| C["Notifikasi kl_lokasi: Anda pindah tempat?<br/>[Mangkal di Sini] [Keliling] [Berhenti Jualan]"]
    C --> D["E24 trigger GEOFENCE_KELUAR → left_spot_at"]
    D --> E{"Dijawab / kembali ke radius?"}
    E -->|Kembali ke radius| F["left_spot_at dikosongkan (AT2-43)"]
    E -->|Mangkal di Sini| G["M3: tempat terdekat / baru, geofence pindah"]
    E -->|Keliling| H["M2: lepas geofence, kirim GPS"]
    E -->|Berhenti| I["S4 PINDAH_TEMPAT_BERHENTI"]
    E -->|Belum, > lokasi.pindah_sembunyi_menit| J["Pembeli tidak melihat pin (dihitung saat permintaan);<br/>pedagang melihat baris kuning (AT2-51)"]
    J --> E
```

### 4.4 Auto selesai (J2-01, tiap menit)

```mermaid
flowchart LR
    T(["cron schedule:run tiap menit"]) --> P["Sesi auto_end_at - 10 mnt ≤ now, belum diingatkan"] --> N["Push SESI_AKAN_BERAKHIR (kl_lokasi)"]
    T --> Q["Sesi auto_end_at < now"] --> R["S4 SISTEM dalam transaksi + event AUTO_SELESAI<br/>hapus baris live, simpan last_selling_mode"] --> U["Push SESI_DIAKHIRI_OTOMATIS (kl_umum)"]
```

### 4.5 BPMN

BP-02, BP-03, BP-09 tetap berlaku; alur tidak berubah. **Catatan sudah ditambahkan (2027-01-01):** BP-03 — Keliling sementara saat "Jualan di sini?" belum dijawab (KPT-140), pengingat sebelum auto selesai (KPT-143), kembali ke radius = tidak pindah (AT2-43), info "pembeli belum bisa melihat Anda" (KPT-144), Istirahat Keliling tetap kirim lokasi (KPT-149); BP-02 — foto boleh menyusul (KPT-136; label tugas T1 "1 foto (wajib)" disesuaikan), salinan publik foto (KPT-158), sembunyikan produk oleh Admin; BP-09 — Admin hentikan sesi (KPT-145), notifikasi ringkas perubahan oleh Admin (KPT-147).

---

## 5. Model data (usulan untuk kl-db)

Bukan migration. Tipe mengikuti PLAN-01 §5.0. Tanpa PostGIS, tanpa superuser.

### 5.1 [02a] Katalog, tempat & jadwal

**`tbm_products`**

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| seller_profile_id | bigint FK `tbm_seller_profiles` | |
| name | varchar(60) | CHECK panjang ≥ 2 setelah trim |
| price | numeric(12,0) | CHECK `price BETWEEN 100 AND 10000000` |
| unit | varchar(20) null | |
| description | varchar(300) null | |
| is_available | boolean default true | Tersedia/Habis |
| availability_changed_at | timestamptz null | |
| sort_order | integer | kecil = atas |
| track_stock | boolean default false | AT2-06 |
| stock_qty | integer null | CHECK `stock_qty IS NULL OR stock_qty BETWEEN 0 AND 9999`; wajib terisi bila `track_stock` |
| hidden_by_admin_at | timestamptz null | AT2-08 |
| hidden_by_admin_id | bigint null FK `tbm_admins` | |
| hidden_reason_code | varchar(40) null | grup `PRODUK_SEMBUNYI` |
| hidden_note | varchar(255) null | |
| created_by_admin_id | bigint null FK `tbm_admins` | dibuat lewat W13 |
| updated_by_admin_at | timestamptz null | untuk label "Diubah Admin" (AT2-24) |
| created_at, updated_at, deleted_at | timestamptz | |

Index: `(seller_profile_id, sort_order) WHERE deleted_at IS NULL`. Pencarian nama produk PLAN-03 cukup `ILIKE` pada kandidat lapak hasil bounding box; trigram tidak wajib (C3-05).

**`tbm_product_photos`**: `id`, `product_id` FK, `path` (salinan publik 640 px), `thumb_path` (salinan publik 160 px), `sort_order` smallint, `created_at`. Kedua path di disk/prefiks publik `media/products/` (AT2-26); tidak ada asli privat. Maks. 5 per produk (dicek service). Index `(product_id, sort_order)`. Hapus foto = hapus baris + file publik lewat job AT2-28 (bukan lunak; tidak dirujuk riwayat).

**Foto publik lapak & tempat (KPT-158, AT2-25..28)** — kolom baru, semua `varchar(255) null`, path relatif terhadap disk publik:

| Tabel | Kolom baru | Catatan |
|---|---|---|
| `tbm_seller_profiles` | `stall_photo_public_path` (640 px), `stall_photo_thumb_path` (160 px) | `stall_photo_path` yang ada (NOT NULL, disk privat `sellers/stall`) **tidak berubah**; `ktp_photo_path` tidak pernah mendapat kolom publik. Null = belum ada salinan (sebelum `media:buat-salinan`) → E30/E31 `stall_photo_url: null` |
| `tbm_seller_spots` | `photo_public_path` (640 px), `photo_thumb_path` (160 px) | `photo_path` yang ada (privat) dikosongkan setelah salinan berhasil (AT2-28); unggahan baru tidak lagi mengisi `photo_path` |

Tidak ada index baru. Penghapusan file lama dicatat sebagai job antrian (database), bukan tabel baru.

**`tbm_seller_spot_schedules`** (C3-04)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| seller_spot_id | bigint FK `tbm_seller_spots` | |
| day_of_week | smallint | CHECK 1–7 (ISO, Senin = 1); hari **mulai** baris |
| start_time, end_time | time without time zone | jam setempat lapak; `end_time <= start_time` = lewat tengah malam (AT2-13); CHECK `start_time <> end_time` |
| created_at, updated_at | timestamptz | |

Index `(seller_spot_id, day_of_week)`. Jadwal ikut tidak berlaku bila tempatnya dihapus lunak (query menyaring `tbm_seller_spots.deleted_at IS NULL`). Simpan = ganti semua baris tempat itu dalam satu transaksi (E50).

**`tbm_seller_spots`** (sudah ada): tidak ada kolom baru. Catatan: index `(lat, lng)` dipakai PLAN-03; usulan PLAN-03 DB3-1 (index parsial `WHERE deleted_at IS NULL`) diputuskan kl-db.

**`tbm_reason_options`** seed baru grup `PRODUK_SEMBUNYI`: `MELANGGAR_ATURAN` "Melanggar aturan", `FOTO_TIDAK_PANTAS` "Foto tidak pantas", `HARGA_TIDAK_WAJAR` "Harga tidak wajar / menyesatkan", `BUKAN_DAGANGAN` "Bukan barang dagangan", `LAINNYA` "Lainnya (lihat catatan)".

### 5.2 [02b] Sesi & posisi

**`tbm_seller_profiles`** kolom baru: `last_selling_mode` varchar(10) null CHECK (`KELILING`,`MANGKAL`) — M0/M4.

**`tbr_selling_sessions`** — satu baris per sesi

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| seller_profile_id | bigint FK | |
| started_at | timestamptz | |
| start_lat, start_lng | numeric(10,7) | |
| start_mode | varchar(10) | |
| ended_at | timestamptz null | null = aktif |
| end_reason | varchar(30) null | CHECK nilai §4.1 |
| ended_by_type, ended_by_id | varchar(10) null, bigint null | `PEDAGANG` / `SISTEM` / `ADMIN` |
| timezone | varchar(32) | zona lapak saat mulai (untuk laporan) |

Index: **unik parsial `(seller_profile_id) WHERE ended_at IS NULL`** (satu sesi aktif, AT2-35); `(seller_profile_id, started_at)`; `(started_at)` untuk dashboard "aktif minggu ini".

**`tbr_seller_live_positions`** — **tabel sempit**, satu baris per sesi aktif, dihapus saat S4 (C3-01, usulan kinerja PLAN-03)

| Kolom | Tipe | Catatan |
|---|---|---|
| seller_profile_id | bigint PK FK | satu baris per lapak |
| session_id | bigint FK `tbr_selling_sessions` | |
| selling_mode | varchar(10) | `KELILING` / `MANGKAL` |
| lat, lng | numeric(10,7) | Keliling: GPS terakhir; Mangkal: koordinat tempat |
| accuracy_m | smallint null | |
| location_at | timestamptz | waktu posisi terakhir diterima (Keliling) / tempat dipilih (Mangkal) |
| current_spot_id | bigint null FK `tbm_seller_spots` | hanya Mangkal |
| left_spot_at | timestamptz null | AT2-42..44 |
| auto_end_at | timestamptz | AT2-52..54 |
| reminded_at | timestamptz null | pengingat AT2-55 sudah dikirim untuk `auto_end_at` ini (dikosongkan saat `auto_end_at` berubah) |
| last_device | varchar(60) null | AT2-62 |
| updated_at | timestamptz | |

**Tanpa index pada lat/lng** dan tanpa index pada kolom yang sering berubah, `fillfactor` ± 70, agar pembaruan tiap 30 detik menjadi HOT update. Satu-satunya index tambahan: `(auto_end_at)` untuk J2-01 — **catatan kl-db:** index ini ikut berubah setiap ping Keliling sehingga mematahkan HOT; alternatif tanpa index (J2-01 memindai beberapa ribu baris aktif tiap menit) kemungkinan lebih murah — putuskan setelah ukur (U2-62). PLAN-03 memindai tabel ini (ribuan baris) + saringan kotak di SQL.

**`tbh_selling_session_events`** — riwayat bukti (AT2-60)

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| session_id | bigint FK | |
| seller_profile_id | bigint | |
| kind | varchar(20) | CHECK daftar AT2-60 |
| from_value, to_value | varchar(40) null | mis. mode lama/baru, `true`/`false` |
| spot_id | bigint null | |
| lat, lng | numeric(10,7) null | posisi saat kejadian |
| actor_type | varchar(10) | `PEDAGANG` / `SISTEM` / `ADMIN` |
| actor_id | bigint null | |
| created_at | timestamptz | |

Index `(seller_profile_id, created_at)`, `(session_id)`. Append-only; dihapus terjadwal setelah 90 hari (J2-03). `tbr_selling_sessions` (tanpa posisi selain titik mulai) disimpan lebih lama untuk laporan — usulan ikut retensi yang sama untuk `start_lat/lng` (dikosongkan setelah 90 hari).

### 5.3 Relasi

```mermaid
erDiagram
    tbm_seller_profiles ||--o{ tbm_products : "katalog"
    tbm_products ||--o{ tbm_product_photos : "foto (maks 5)"
    tbm_seller_profiles ||--o{ tbm_seller_spots : "tempat (maks 10 aktif)"
    tbm_seller_spots ||--o{ tbm_seller_spot_schedules : "jadwal"
    tbm_seller_profiles ||--o{ tbr_selling_sessions : "sesi"
    tbm_seller_profiles ||--o| tbr_seller_live_positions : "posisi live (sesi aktif)"
    tbr_selling_sessions ||--o| tbr_seller_live_positions : ""
    tbr_selling_sessions ||--o{ tbh_selling_session_events : "bukti"
    tbm_seller_spots |o--o{ tbr_seller_live_positions : "tempat dipakai"
```

### 5.4 Pemenuhan antarmuka PLAN-03 §5.2 (C3-01..C3-05)

| # | Kebutuhan PLAN-03 | Dipenuhi oleh | Paket | Catatan untuk kl-api PLAN-03 |
|---|---|---|---|---|
| C3-01 | `selling_mode`, posisi (lat, lng), `location_at`, `left_spot_at`, `current_spot_id` per lapak yang sedang sesi | `tbr_seller_live_positions` (nama kolom persis sama) | 02b | Baris ada ⇔ sesi aktif (BERJUALAN/ISTIRAHAT). Untuk Mangkal `lat/lng` sudah = koordinat tempat, jadi E30 tidak perlu join ke tempat untuk posisi (join hanya untuk nama tempat). Presence AT3-02 dihitung dari kolom ini + parameter saat permintaan |
| C3-02 | `selling_status` berubah sungguhan | `tbm_seller_profiles.selling_status` diubah dalam transaksi yang sama dengan sesi oleh E22, E25–E28, J2-01, V6, AT-08, W05 | 02b | Sumber kebenaran tetap kolom profil (STATUS_FLOW §3) |
| C3-03 | `delivery_available_now` reset tiap Mulai; `show_contact` bisa diubah | E22 (reset), E29 (sakelar), E51/W15 (`delivery_enabled`, `show_contact`; AT2-20 menyalin saat sesi) | 02a + 02b | Teks sakelar sesuai C3-03 (AT2-21) |
| C3-04 | Jadwal per tempat (hari 1–7, mulai, selesai jam lokal, beberapa baris, tempat hapus lunak) | `tbm_seller_spot_schedules` | 02a | **Tambahan:** `end_time <= start_time` = lewat tengah malam (AT2-13); ringkasan "Sen–Jum 18.00–02.00" tetap per `day_of_week` mulai. "Hari ini / is_now" dihitung di zona lapak |
| C3-05 | Produk: nama, harga `numeric(12,0)`, satuan, deskripsi, foto ≥ 1 urut, Tersedia/Habis, urutan, `hidden_by_admin_at`, hapus lunak | `tbm_products` + `tbm_product_photos` | 02a | **Foto boleh 0 (KPT-136)** → PLAN-03 E32 `photo_urls: []` dan app memakai ilustrasi (AT3-20 sudah menanganinya). `photo_urls[]` = salinan publik 640 px (AT2-26, KPT-158). `stock_qty` tidak boleh keluar di E32 (KPT-127) |
| (tambahan) | Foto lapak & tempat untuk pembeli (E30 `stall_photo_url`, E31 `stall_photo_url` & `spots[].photo_url`) | Kolom publik §5.1 (KPT-158) | 02a | E30 → URL 160 px, E31 → URL 640 px, `spots[].photo_url` → 640 px; null bila belum ada salinan. Kontrak spec 0.4.0 tidak berubah (field sudah nullable); hanya `services/browse.rs` `stall_photo_url()` dan `photo_url: None` diganti membaca kolom publik |

Dengan ini PLAN-03 Tahap B bisa dibangun **begitu migration 02a/02b ada**: data katalog & jadwal diisi Admin lewat W13/W14 (sebelum token), data sesi lewat `sesi:simulasi`/seeder dev.

### 5.5 Domain (modul service, tidak bergantung framework)

| Modul usulan | Isi |
|---|---|
| `domain/session.rs` | Transisi S1–S4 & M0–M4 (memakai `SellingStatus` yang ada di `domain/seller.rs`), pemilihan tempat AT2-32, hitung `auto_end_at` AT2-52..54, aturan keluar/kembali radius AT2-42/43, penerimaan titik AT2-40 |
| `domain/schedule.rs` | Validasi baris jadwal (tumpuk, lintas tengah malam), "mencakup sekarang" di zona lapak, ringkasan "Sen–Jum 16.00–21.00" (dipakai PLAN-03 juga) |
| `domain/catalog.rs` | Validasi produk AT2-01..06, batas jumlah |
| `domain/timezone.rs` (tambah) | Zona dari koordinat lewat area terdekat (AT2-33); `for_region_code` sudah ada |
| `domain/geo.rs` (pakai) | `distance_m`, `within_radius`, `BoundingBox::around` |

---

## 6. Portal Admin (untuk kl-web & kl-uiux-expert) — pendampingan BP-09

Semua halaman di bawah `/admin/sellers/{seller}/…`, sesi cookie Admin, aksi ubah data menulis `tbh_audit_logs` (`product.*`, `spot.*`, `schedule.replace`, `seller.settings_update`, `session.admin_stop`), waktu tampil dalam zona lapak dengan label (BR-WKT-05). Semua Admin (`ADMIN` & `SUPER_ADMIN`) boleh.

| # | Halaman | Path | Isi | Paket |
|---|---|---|---|---|
| W05 *(diubah)* | Detail pedagang | `/admin/sellers/{seller}` | Kartu **Sesi sekarang**: status + mode + tempat, "lokasi diterima {n} menit lalu", **terlihat pembeli: Ya/Tidak (alasan)**, akhir otomatis pukul …; tombol **Hentikan sesi** (dialog konfirmasi, KPT-145). Tautan ke W13/W14/W15. Ringkasan 10 sesi terakhir (mulai, selesai, alasan selesai). Tombol **Isi katalog** di halaman sukses W04 menjadi aktif (→ W13) | 02a/02b |
| W13 | Katalog lapak | `…/products` | Tabel: foto kecil, nama, harga, satuan, Tersedia/Habis (sakelar), stok (bila hitung stok), "Disembunyikan Admin" (badge), urutan (geser). Tambah/ubah dalam panel samping (isian sama dengan H23, unggah banyak foto). Aksi **Sembunyikan** (alasan `PRODUK_SEMBUNYI` + catatan) / **Tampilkan lagi**; Hapus (konfirmasi) | 02a |
| W14 | Tempat mangkal & jadwal | `…/spots` | Daftar tempat (utama ditandai, terakhir dipakai, jadwal ringkas); tambah/ubah: peta pilih titik (komponen peta yang sama dengan W04), nama, alamat, patokan, foto, daerah (pilih `tbm_areas` / teks bebas), **jadwal** (baris: hari-hari [chip Sen..Min], jam mulai–selesai, label "lewat tengah malam" otomatis). Peringatan tempat kembar (AT2-11). Hapus | 02a |
| W15 | Pengaturan lapak | `…/settings` | Melayani antar, ongkir, radius; tombol telepon/WA; foto lapak (pratinjau salinan publik 640 px yang dilihat pembeli; asli privat tetap di W05); nama usaha, kategori, tipe lapak (KPT-138: hanya Admin); zona waktu (sudah ada di W04/W05) | 02a |
| W03 *(diubah)* | Daftar pedagang | `/admin/sellers` | Kolom/filter **"Sedang berjualan"** (badge STATUS_FLOW §6) | 02b |
| W02 *(diubah)* | Dashboard | `/admin` | Kartu "Sedang berjualan sekarang: n"; cincin "pedagang aktif minggu ini" (lapak dengan ≥ 1 sesi dalam 7 hari zona Admin) mulai berisi angka | 02b |

**Catatan dampak kode portal:** di `src/routes/web.rs` belum ada route **ubah data lapak** (W05 "Ubah data, semua isian W04" PLAN-01). W15 mengisi celah itu untuk pengaturan lapak; bila PLAN-01 belum menyelesaikan ubah nama/kategori/tipe/foto lapak oleh Admin, kerjakan di W15 sekaligus.

---

## 7. Kontrak API (usulan untuk kl-api — tulis di `openapi.yaml` dulu)

### 7.1 Konvensi

| Hal | Ketentuan |
|---|---|
| Tag baru | `Lapak` (katalog, tempat, pengaturan) dan `Sesi Jualan` |
| Akses | Semua E21–E29, E40–E51: **Bearer scope `pedagang`** (AT-01), profil pedagang milik token; 403 `TIDAK_DIIZINKAN` scope `pembeli`; batas laju umum 60/menit per token, kecuali E24 (AT2-40). **Butuh token (KPT-119)** |
| Kepemilikan | `{id}` produk/tempat milik lapak lain → **404** `TIDAK_DITEMUKAN` (tidak membocorkan keberadaan) |
| Waktu | Objek lapak/sesi dengan offset zona lapak + `timezone` + `timezone_label` (PLAN-01 §7.1) |
| Koordinat | Kotak Indonesia seperti PLAN-03 §7.1 (`lat` −11..6, `lng` 95..141) → 422 di luar |
| Idempoten | Perintah sesi (E22, E25–E29) aman diulang: kondisi tujuan sudah tercapai → 200 dengan keadaan sekarang (NFR-04, app mengulang otomatis) |
| Upload | `multipart/form-data` dengan `POST` (pola E07/E08); foto `photos[]` |
| Kode error baru | 403 `BELUM_BISA_JUALAN` (pesan sesuai status verifikasi); 409 `SESI_TIDAK_AKTIF` "Anda sedang tidak berjualan." (perintah sesi saat OFFLINE); 409 `TEMPAT_SEDANG_DIPAKAI`; 422 `BATAS_TERCAPAI` (produk 200 / tempat 10 / foto 5) |

### 7.2 Daftar endpoint

| # | Method | Path | Isi | Paket |
|---|---|---|---|---|
| E21 | GET | `/api/v1/seller/home` | Ringkasan Beranda: sesi, visibilitas, ringkasan dagangan, pengaturan antar, pertanyaan tertunda | 02a (dagangan) + 02b |
| E22 | POST | `/api/v1/seller/session/start` | S1 + M0 | 02b |
| E23 | POST | `/api/v1/seller/session/mode` | M1 / M2 / M3 (pilih tempat) | 02b |
| E24 | POST | `/api/v1/seller/session/location` | Lokasi Keliling, geofence keluar/masuk, cek saat app dibuka, "Saya di sini sekarang" | 02b |
| E25 | POST | `/api/v1/seller/session/move-answer` | Jawaban "Anda pindah tempat?" | 02b |
| E26 | POST | `/api/v1/seller/session/break` | S2 Istirahat | 02b |
| E27 | POST | `/api/v1/seller/session/resume` | S3 Lanjut; juga "Masih jualan" dari pengingat AT2-55 saat Mangkal | 02b |
| E28 | POST | `/api/v1/seller/session/stop` | S4 Berhenti Jualan | 02b |
| E29 | POST | `/api/v1/seller/session/delivery` | Sakelar "Bisa antar sekarang" | 02b |
| E40 | GET | `/api/v1/seller/products` | Katalog milik sendiri (termasuk disembunyikan Admin) | 02a |
| E41 | POST | `/api/v1/seller/products` | Tambah produk (multipart) | 02a |
| E42 | POST | `/api/v1/seller/products/{id}` | Ubah produk (multipart; foto tambah/hapus/urut) | 02a |
| E43 | POST | `/api/v1/seller/products/{id}/availability` | Tersedia/Habis | 02a |
| E44 | DELETE | `/api/v1/seller/products/{id}` | Hapus lunak | 02a |
| E45 | POST | `/api/v1/seller/products/order` | Simpan urutan | 02a |
| E46 | GET | `/api/v1/seller/spots` | Tempat + jadwal | 02a |
| E47 | POST | `/api/v1/seller/spots` | Tambah tempat (multipart; dari H25 "lokasi saya sekarang") | 02a |
| E48 | POST | `/api/v1/seller/spots/{id}` | Ubah nama/patokan/foto/utama | 02a |
| E49 | DELETE | `/api/v1/seller/spots/{id}` | Hapus lunak | 02a |
| E50 | PUT | `/api/v1/seller/spots/{id}/schedules` | Ganti semua jadwal tempat | 02a |
| E51 | PATCH | `/api/v1/seller/settings` | Antar, ongkir, radius, `show_contact` (+ foto lapak lewat `POST /seller/settings/stall-photo` multipart, nomor yang sama E51b) | 02a |

### E21 Ringkasan Beranda

Respons 200
```json
{
  "data": {
    "selling_status": "BERJUALAN",
    "selling_status_label": "Sedang Berjualan",
    "session": {
      "id": 3012,
      "started_at": "2026-12-31T16:02:00+07:00",
      "selling_mode": "MANGKAL",
      "selling_mode_label": "Mangkal",
      "status_text": "Sedang mangkal di Depan SDN 3",
      "spot": { "id": 210, "name": "Depan SDN 3", "lat": -6.8902, "lng": 107.5930 },
      "geofence_radius_m": 150,
      "delivery_available_now": true,
      "auto_end_at": "2026-12-31T22:00:00+07:00",
      "visible_to_buyers": false,
      "hidden_reason": "BELUM_JAWAB_PINDAH",
      "hidden_text": "Pembeli belum bisa melihat Anda — jawab dulu: Anda pindah tempat?",
      "pending_question": "PINDAH_TEMPAT"
    },
    "delivery": { "enabled": true, "fee": 5000, "radius_km": 2.0 },
    "show_contact": true,
    "products_summary": { "available": 4, "unavailable": 1, "hidden_by_admin": 0, "without_photo": 1, "label": "4 tersedia · 1 habis" },
    "spots_count": 2,
    "last_selling_mode": "MANGKAL",
    "timezone": "Asia/Jakarta",
    "timezone_label": "WIB"
  }
}
```
`session` = null saat OFFLINE. `hidden_reason`: `LOKASI_LAMA` / `BELUM_JAWAB_PINDAH` / null. `pending_question` dipakai app untuk membuka dialog BR-LOK-10 saat dibuka.

### E22 Mulai Jualan

Request `{ "lat": -6.8901, "lng": 107.5932, "accuracy_m": 12, "device_name": "Redmi 9A" }`

Respons 200 (sesi baru atau sesi yang sudah berjalan)
```json
{
  "data": {
    "session": { "…": "sama dengan E21 data.session" },
    "needs_confirmation": "JUALAN_DI_SINI",
    "suggestion": { "name": "Jl. Sukajadi", "area_code": "32.73.10.1001", "area_label": "Sukajadi", "lat": -6.8901, "lng": 107.5932 },
    "already_running": false
  }
}
```
`needs_confirmation`: null atau `JUALAN_DI_SINI` (sesi sudah berjalan sebagai Keliling sementara, AT2-34). `suggestion.name` hanya cadangan; app mengutamakan hasil geocoder HP (AT2-14).

| HTTP | Kode | Pesan |
|---|---|---|
| 403 | `BELUM_BISA_JUALAN` | "Lapak Anda masih diperiksa Admin." / "Lapak Anda dinonaktifkan Admin: {alasan}." |
| 403 | `AKUN_DINONAKTIFKAN` | (umum) |
| 422 | `DATA_TIDAK_VALID` | `errors.lat` / `errors.lng` "Lokasi di luar jangkauan layanan." |

### E23 Ganti mode / pilih tempat

Request
```json
{ "mode": "MANGKAL", "lat": -6.8901, "lng": 107.5932, "accuracy_m": 10,
  "spot_id": null,
  "new_spot": { "name": "Depan SDN 3", "landmark": "Sebelah warung Bu Ani" } }
```
Perilaku: `mode = KELILING` → M2. `mode = MANGKAL`: `spot_id` diisi → tempat itu (harus milik lapak; boleh di luar radius bila dipilih sengaja dari daftar); `new_spot` diisi → buat tempat (AT2-11..14) lalu M1; keduanya kosong → cari tempat dalam radius; ketemu → M1, tidak ketemu → **200 tanpa perubahan mode** dengan `needs_confirmation: "MANGKAL_DI_SINI"` + `suggestion` (app membuka H17). Respons memuat `session` terbaru dan `spot_auto_removed` (nama tempat yang dihapus otomatis AT2-12, bila ada). 409 `SESI_TIDAK_AKTIF` bila OFFLINE; 409 `TRANSISI_TIDAK_SAH` saat ISTIRAHAT (segmen tidak tersedia).

### E24 Lokasi

Request
```json
{ "lat": -6.8899, "lng": 107.5938, "accuracy_m": 15, "recorded_at": "2026-12-31T16:30:05+07:00", "trigger": "GPS_BERKALA" }
```
`trigger`: `GPS_BERKALA` (Keliling), `MANUAL` ("Saya di sini sekarang"), `GEOFENCE_KELUAR`, `GEOFENCE_MASUK`, `APP_DIBUKA`.

Respons 200 `{ "data": { "accepted": true, "visible_to_buyers": true, "pending_question": null, "auto_end_at": "…" } }` — `accepted: false` bila diabaikan (terlalu sering / lebih lama dari titik tersimpan), bukan error. Keliling: memperbarui posisi + `auto_end_at`. Mangkal: tidak memindah posisi; `GEOFENCE_KELUAR`/`APP_DIBUKA` di luar radius (AT2-42) → `left_spot_at` (bila belum) + event `KELUAR_RADIUS`, `pending_question: "PINDAH_TEMPAT"`; `GEOFENCE_MASUK`/dalam radius → kosongkan (AT2-43). 409 `SESI_TIDAK_AKTIF` → app menghentikan layanan lokasi. Batas laju khusus: 12/menit per token (lebih dari itu 429 tanpa mengganggu aksi lain).

### E25 Jawab "Anda pindah tempat?"

Request `{ "answer": "MANGKAL_DI_SINI", "lat": -6.8950, "lng": 107.6001, "accuracy_m": 20 }` — `answer`: `MANGKAL_DI_SINI` / `KELILING` / `BERHENTI`. Dipanggil dari tombol notifikasi di latar (app Pedagang memakai token yang tersimpan). Respons 200 `{ "data": { "session": {…} | null, "spot_created": true } }`. Jawaban saat `left_spot_at` sudah kosong tetap diterapkan (pedagang secara sadar memilih); saat OFFLINE → 200 `session: null` (idempoten, notifikasi lama).

### E26–E29

| # | Request | Respons 200 | Error |
|---|---|---|---|
| E26 Istirahat | kosong | `{ session }` status ISTIRAHAT | 409 `SESI_TIDAK_AKTIF` |
| E27 Lanjut | kosong (opsional `lat/lng`) | `{ session }` status BERJUALAN; saat Mangkal menghitung ulang `auto_end_at` (dipakai juga oleh aksi *Masih jualan*, AT2-55) | 409 `SESI_TIDAK_AKTIF` |
| E28 Berhenti | opsional `lat/lng` | `{ selling_status: "OFFLINE" }` | — (OFFLINE → 200) |
| E29 Bisa antar sekarang | `{ "available": true }` | `{ session }` | 409 `SESI_TIDAK_AKTIF`; 422 bila `delivery_enabled = false` ("Nyalakan dulu 'Saya bisa mengantar' di Pengaturan Lapak") |

### E40–E45 Katalog

Item E40
```json
{
  "id": 901, "name": "Bakso urat", "price": 15000, "price_label": "Rp15.000",
  "unit": "mangkuk", "description": "Isi 5 butir",
  "photos": [{ "id": 77, "url": "https://…/901_1.jpg", "thumb_url": "https://…/901_1_t.jpg" }],
  "is_available": true, "availability_label": "Tersedia",
  "track_stock": false, "stock_qty": null,
  "sort_order": 1,
  "hidden_by_admin": null,
  "updated_by_admin": false
}
```
`photos[].url` = salinan publik 640 px, `thumb_url` = 160 px (AT2-26); `photos: []` bila belum ada foto (KPT-136). `hidden_by_admin` = `{ "reason": "Foto tidak pantas", "note": "…", "at": "…" }` bila disembunyikan. E40 tanpa paginasi (maks. 200), meta `{ count, available, unavailable }`.

E41/E42 multipart: `name`, `price`, `unit`, `description`, `photos[]` (baru), E42 tambahan `remove_photo_ids[]`, `photo_order[]`, `track_stock`, `stock_qty`. E43 `{ "is_available": false }`. E45 `{ "ids": [903, 901, 902] }` (harus memuat semua produk aktif milik lapak; selain itu 422).

| HTTP | Kode | Contoh pesan |
|---|---|---|
| 422 | `DATA_TIDAK_VALID` | `errors.name` "Nama dagangan 2–60 huruf." · `errors.price` "Harga Rp100 sampai Rp10.000.000." · `errors.photos` "Foto tidak bisa dibaca. Coba foto lain." (AT2-27; tanpa foto tidak pernah error, KPT-136) · `errors.stock_qty` "Isi jumlah stok 0–9.999." |
| 422 | `BATAS_TERCAPAI` | "Dagangan sudah 200. Hapus yang tidak dijual lagi." / "Foto paling banyak 5." |
| 413 | `FILE_TERLALU_BESAR` | (umum) |
| 404 | `TIDAK_DITEMUKAN` | produk milik lapak lain / terhapus |

### E46–E50 Tempat & jadwal

Item E46
```json
{
  "id": 210, "name": "Depan SDN 3", "address": "Jl. Sukajadi No. 12", "landmark": "Sebelah warung Bu Ani",
  "photo_url": null, "lat": -6.8902, "lng": 107.5930, "area_label": "Sukajadi",
  "is_primary": true, "is_current": true, "last_used_at": "2026-12-31T16:02:00+07:00",
  "schedules": [ { "days": [1,2,3,4,5], "start": "16:00", "end": "21:00", "crosses_midnight": false } ],
  "schedule_label": "Sen–Jum 16.00–21.00",
  "updated_by_admin": false
}
```
E47 multipart: `name` (opsional; kosong → nama otomatis), `landmark`, `lat`, `lng`, `photo`. Respons 201 berisi tempat, atau 200 dengan `reused_existing: true` (AT2-11). E48: `name`, `landmark`, `photo`, `remove_photo`, `is_primary`. E49 → 204; 409 `TEMPAT_SEDANG_DIPAKAI`. E50 request `{ "schedules": [ { "days": [6], "start": "18:00", "end": "02:00" } ] }` (daftar kosong = hapus jadwal) → 200 tempat; 422 `errors.schedules` "Jam bertumpuk pada hari Sabtu." Perubahan jadwal tidak menghitung ulang `auto_end_at` sesi yang sedang berjalan (AT-10).

### E51 Pengaturan Lapak

`PATCH /seller/settings` `{ "delivery_enabled": true, "delivery_fee": 5000, "delivery_radius_km": 2.0, "show_contact": false }` (semua opsional) → 200 data pengaturan; `delivery_radius_km: null` = pakai parameter. 422: `errors.delivery_fee` "Ongkir Rp0–Rp50.000.", `errors.delivery_radius_km` "Radius 0,5–10 km, kelipatan 0,5." Foto lapak (E51b, KPT-138): `POST /seller/settings/stall-photo` (multipart `photo`, wajib ada; lapak selalu punya foto) → menyimpan asli privat + salinan publik 640/160 px (AT2-25), menjadwalkan hapus yang lama (AT2-28); respons 200 = data pengaturan E51 (skema `SellerSettingsResponse` di spec) dengan `stall_photo_url` = salinan publik **640 px** (pratinjau H24); 422 `errors.photo` "Foto lapak wajib diisi." (tidak ada file) / "Foto tidak bisa dibaca. Coba foto lain." (AT2-27); 413 `FILE_TERLALU_BESAR`. Nama usaha/kategori/tipe tidak ada di endpoint ini (KPT-138).

### 7.3 Perubahan endpoint yang sudah ada

| Endpoint | Perubahan |
|---|---|
| E04 `/me` | Tidak berubah (Beranda memakai E21). `seller.selling_status` kini bisa BERJUALAN/ISTIRAHAT |
| E10 | Tidak berubah (parameter publik `lokasi.*` sudah ada) |
| E16 reason-options | Grup `PRODUK_SEMBUNYI` (dipakai portal; app tidak memanggil) |
| PLAN-03 E30–E32 | Membaca tabel §5 (C3) — tidak ada perubahan kontrak PLAN-03 (spec 0.4.0). **Perilaku berubah (KPT-158):** E30 `stall_photo_url` (160 px) dan E31 `stall_photo_url` (640 px) & `spots[].photo_url` (640 px) **tidak lagi selalu null** — terisi URL salinan publik bila ada, null bila belum. Kode: `src/services/browse.rs` fungsi `stall_photo_url()` (kini selalu `None`) dan `photo_url: None` pada tempat; uji `tests/api_browse.rs` yang mengharapkan `"photo_url": null` / `"stall_photo_url": null` perlu data seeder dengan/tanpa salinan |
| E07/E08 & W04/W05 (PLAN-01) | Unggah foto lapak & tempat oleh Admin/pendaftaran ikut membuat salinan publik AT2-25/26; foto KTP tidak berubah (tetap privat saja) |

---

## 8. Notifikasi

| Kode `kind` | Pemicu | Kanal (app Pedagang) | Jenis | Judul / isi | Aksi | Paket |
|---|---|---|---|---|---|---|
| — (notifikasi lokal, bukan FCM) | Geofence keluar (AT2-42) | `kl_lokasi` | Heads-up lokal dibuat app | "Anda pindah tempat?" / "Anda keluar dari {nama tempat}." | [Mangkal di Sini] [Keliling] [Berhenti Jualan] berbobot sama → E25 di latar | 02b |
| — (notifikasi permanen) | Foreground service Keliling | `kl_sesi` | Lokal, tanpa suara | "Sedang keliling" / "Lokasi terkirim ke pembeli." | Ketuk → Beranda; aksi [Berhenti] (konfirmasi di app) | 02b |
| `SESI_AKAN_BERAKHIR` | J2-02, 10 mnt sebelum `auto_end_at` (KPT-143) | `kl_lokasi` | FCM data prioritas tinggi; app membangun notifikasi beraksi | "Masih berjualan?" / Keliling: "Lokasi Anda belum terkirim. Sesi berakhir pukul {HH.mm}." Mangkal: "Sesi di {tempat} berakhir pukul {HH.mm}." | [Masih jualan] → E24 `MANUAL` / E27; [Berhenti] → E28 | 02b |
| `SESI_DIAKHIRI_OTOMATIS` | J2-01 | `kl_umum` | Biasa | "Sesi jualan diakhiri" / "Sudah lama tanpa kabar lokasi. Tekan Mulai Jualan bila masih berjualan." | Beranda | 02b |
| `SESI_DIHENTIKAN_ADMIN` | W05 Hentikan sesi (KPT-145) | `kl_umum` | Biasa | "Sesi jualan dihentikan Admin" / "Hubungi Admin bila ada pertanyaan." | Beranda | 02b |
| `PEDAGANG_DINONAKTIFKAN` *(sudah ada)* | V6 | `kl_umum` | Biasa | (PLAN-01) — app kini juga menghentikan layanan lokasi | | 02b |
| `PRODUK_DISEMBUNYIKAN` | W13 Sembunyikan | `kl_umum` | Biasa | "Dagangan disembunyikan Admin" / "{produk}: {alasan}." | H22 | 02a |
| `LAPAK_DIPERBARUI_ADMIN` | W13–W15 (digabung per 10 menit, KPT-147) | `kl_umum` | Biasa | "Lapak Anda diperbarui Admin" / "Admin mengubah {dagangan / tempat mangkal / pengaturan}." | H22 / H25 / H24 | 02a |

Semua push mengikuti PLAN-01 §7.3 (disimpan di `tbr_notifications` app `MERCHANT`, dikirim job antrian). Tidak ada push ke pembeli di PLAN-02 (notifikasi favorit = rilis 2). Notifikasi lokal (`kl_lokasi` geofence, `kl_sesi`) tidak lewat server dan tidak disimpan di kotak notifikasi.

### 8.1 Tugas terjadwal (cron `schedule:run` tiap menit, antrian database)

| # | Tugas | Jadwal | Idempoten |
|---|---|---|---|
| J2-01 | `sesi:auto-selesai` — tutup sesi `auto_end_at < now` (S4 SISTEM, `end_reason` sesuai mode/jadwal), push | Tiap menit | Ya: `UPDATE … WHERE ended_at IS NULL` + kunci baris; sesi yang sudah ditutup dilewati |
| J2-02 | `sesi:pengingat` — `auto_end_at − 10 mnt ≤ now` dan `reminded_at` kosong → push, isi `reminded_at` | Tiap menit | Ya |
| J2-03 | `sesi:bersih-riwayat` — hapus `tbh_selling_session_events` > 90 hari, kosongkan `start_lat/lng` sesi > 90 hari (KPT-146) |
| J2-05 | `media:hapus-lama` — hapus file salinan publik (dan asli privat foto lapak) yang sudah tidak dirujuk, ± 5 menit setelah diganti/dihapus (AT2-28). Job antrian tertunda, bukan cron | Saat diganti + 5 mnt | Ya: file yang sudah tidak ada dilewati; file yang masih dirujuk tidak dihapus | Harian 03.00 UTC | Ya |
| J2-04 | `sesi:periksa-yatim` — baris live tanpa sesi aktif / profil NONAKTIF → bersihkan & catat (penjaga konsistensi) | Tiap 15 menit | Ya |

Tidak ada job penyembunyian lokasi (AT2-50). Bila cron mati, sesi tidak berakhir tetapi pin tetap tersembunyi tepat waktu karena dihitung saat permintaan.

---

## 9. Layar (untuk kl-uiux-expert & kl-mobile) — app Pedagang

Mengikuti DESIGN_SYSTEM v2.2 §6 (kartu sesi, kontrol segmen, sheet "Mangkal di sini?", kartu sesi ringkas, baris ringkasan dagangan, heads-up). Satu pertanyaan per layar/lembar, tombol ≥ 56dp, ikon + teks. **Menu bawah app Pedagang mulai PLAN-02: Beranda · Dagangan · Notifikasi · Akun** (Pesanan menyusul PLAN-04, AT-27).

| # | Layar | Isi minimal | Paket | Catatan |
|---|---|---|---|---|
| H07 *(diubah)* | Beranda pedagang | **Kartu sesi** (OFFLINE: tombol hijau 72dp "Mulai Jualan"; BERJUALAN: teks status + segmen [Keliling \| Mangkal] + sakelar "Bisa antar sekarang" (bila melayani antar) + [Istirahat] [Berhenti]; ISTIRAHAT: kartu kuning [Lanjut] [Berhenti]); baris kuning "Pembeli belum bisa melihat Anda…" (AT2-51); "Saya di sini sekarang" (Keliling, tautan kecil); **baris ringkas Dagangan** "4 tersedia · 1 habis — Ubah"; kartu sesi ringkas saat digulir; pengingat izin (notifikasi PLAN-01, lokasi latar) | 02a/02b | Ruang "Pesanan" disiapkan kosong-tersembunyi untuk PLAN-04. Kartu sambutan jalur A (AT-22) tetap |
| H16 | Lembar "Jualan di sini?" | Alamat terdeteksi, isian nama tempat terisi otomatis (boleh dikosongkan), [Ya, mangkal di sini] (64dp) · [Saya keliling] | 02b | Sesi sudah berjalan sebagai Keliling (AT2-34) — teks kecil "Anda sudah tampil sebagai Keliling" |
| H17 | Lembar "Mangkal di sini?" | Sama dengan DESIGN_SYSTEM §6 + patokan & foto opsional di "Isian lain" | 02b | Batal = tetap Keliling |
| H18 | "Anda pindah tempat?" | Heads-up `kl_lokasi` 3 tombol berbobot sama; versi **dialog dalam app** untuk BR-LOK-10 & `pending_question` | 02b | Dijawab tanpa membuka app |
| H19 | Penjelasan izin lokasi saat dipakai | 1 kalimat + gambar: "Agar pembeli bisa menemukan gerobak Anda", tombol "Izinkan lokasi" | 02b | Sebelum Mulai Jualan pertama; ditolak → pesan + tombol ke pengaturan HP |
| H20 | Penjelasan lokasi latar (prominent disclosure) | Wajib sebelum dialog sistem: "Saat mangkal, KAKI LIMA memakai lokasi **walau aplikasi ditutup** hanya untuk tahu bila Anda pindah tempat. Lokasi tidak dipakai saat Anda tidak berjualan." [Lanjut] [Nanti saja] | 02b | Teks juga untuk Play Console (D2-06). "Nanti saja" = BR-LOK-10 |
| H21 | Notifikasi permanen Keliling | `kl_sesi` | 02b | |
| H22 | Dagangan | Daftar produk (foto 160 px/ilustrasi, nama, harga) dengan **sakelar Tersedia/Habis besar** di kanan; Habis abu-abu; label "Disembunyikan Admin" + WhatsApp Admin; penanda "Belum ada foto"; tombol besar "+ Tambah dagangan"; tahan & geser untuk urutan | 02a | Kosong: ilustrasi + "Belum ada dagangan. Tambah satu, atau minta bantuan Admin" + WhatsApp Admin |
| H23 | Tambah / ubah dagangan | Atas: foto (Ambil foto / Galeri), **Nama**, **Harga** (keyboard angka, format Rp otomatis); "Isian lain (boleh dikosongkan)": satuan (chip saran porsi/bungkus/ikat/kg), deskripsi, foto tambahan, **hitung stok** (sakelar + jumlah); tombol besar "Simpan"; Hapus di bawah (merah, konfirmasi) | 02a | Tiga isian utama di satu layar agar tambah produk tetap cepat; isian lain tertutup (PR-02) |
| H24 | Pengaturan Lapak | Foto lapak (ganti; pratinjau = foto yang dilihat pembeli); "Saya bisa mengantar" (sakelar) → ongkir (Rp), radius (chip 1 / 2 / 3 / 5 km + "lainnya"); "Tampilkan tombol telepon & WhatsApp" + keterangan C3-03; "Tempat mangkal saya" → H25; "Lokasi latar: nyala/mati" + tombol nyalakan; "Ubah nama usaha / jenis dagangan → hubungi Admin" | 02a | |
| H25 | Tempat mangkal saya | Daftar (nama, patokan, jadwal ringkas, tanda Utama/Sedang dipakai); "+ Tambah dari lokasi saya sekarang"; ketuk → H26 | 02a | |
| H26 | Ubah tempat & jadwal | Nama, patokan, foto; **Jadwal**: kartu per baris "Hari: [Sen][Sel]…[Min]" chip + "Jam: 16.00 – 21.00" (pemilih jam besar), "+ Tambah jadwal"; "Jadikan tempat utama"; Hapus | 02a | Label otomatis "selesai besok pagi" untuk lintas tengah malam |
| H27 | Keadaan lokasi bermasalah | GPS mati / izin dicabut di tengah sesi / internet putus: bar di kartu sesi dengan satu tombol perbaikan | 02b | Tidak menghentikan sesi |
| H28 | Info sesi berakhir | Kartu di Beranda setelah auto selesai / dihentikan Admin: alasan sederhana + "Mulai Jualan" | 02b | |
| H29 | (cadangan) | — | — | Disisakan untuk temuan mockup |

Untuk kl-mobile: dependensi baru di app Pedagang (lokasi foreground, foreground service tipe `location`, geofence Android, notifikasi lokal beraksi + handler latar yang bisa memanggil API dengan token) — pilih paket yang aktif dirawat; uji di Xiaomi/Oppo/Vivo (RK2-02). Klien API di `kakilima_core` di-generate ulang, tidak diedit manual.

---

## 10. Data uji (dev/staging saja)

| # | Data |
|---|---|
| DU2-1 | 3 lapak TERVERIFIKASI dengan katalog: 12 produk (2 Habis, 1 tanpa foto, 1 disembunyikan Admin, 1 hitung stok = 0), 1 lapak dengan 200 produk (batas) |
| DU2-2 | Tempat: lapak A 2 tempat berjadwal (Sen–Jum 06.00–10.00; Sab 18.00–02.00 lintas tengah malam), lapak B 10 tempat (batas), lapak C tanpa tempat |
| DU2-3 | Lapak WITA (`Asia/Makassar`, sumber OTOMATIS) dan lapak koreksi Admin (sumber ADMIN) untuk AT2-33 |
| DU2-4 | Perintah `sesi:simulasi` (khusus dev, ditolak bila `APP_ENV=production`): membuat sesi Keliling bergerak (posisi diperbarui tiap 30 dtk sepanjang rute contoh), Keliling diam 11 menit, Mangkal normal, Mangkal keluar radius 6 menit tanpa jawaban, Istirahat — dipakai PLAN-03 §10 |
| DU2-5 | Seeder kinerja PLAN-03 DB3-3: 2.000 baris `tbr_seller_live_positions` acak dalam satu kota |

---

## 11. Analisis dampak & risiko

### 11.1 Dampak terhadap kode & dokumen

| Lokasi | Dampak | Pemilik |
|---|---|---|
| `web/kakilima/openapi/openapi.yaml` | Tag `Lapak`, `Sesi Jualan`; E21–E29, E40–E51; skema `SellerHome`, `SellingSession`, `SellerProduct`, `ProductPhoto`, `SellerSpotDetail`, `SpotScheduleInput`, `SellerSettings`; kode error baru §7.1; versi minor berikutnya | kl-api |
| `database/migrations/` | Tabel §5.1–5.2, kolom `last_selling_mode`, kolom foto publik `tbm_seller_profiles` & `tbm_seller_spots` (§5.1, KPT-158); seed alasan `PRODUK_SEMBUNYI` | kl-db |
| `src/domain/` | Modul baru §5.5; `seller.rs` `Transition::forces_offline` (V6) harus juga menutup sesi & menghapus baris live | kl-api |
| `src/services/sellers.rs` | V6 (nonaktif) memanggil penutupan sesi dalam transaksi yang sama; W04 "Isi katalog" | kl-api |
| `src/http/handlers/admin/user_status.rs` | Nonaktif akun (AT-08) juga menutup sesi bila akun punya lapak | kl-api / kl-web |
| `src/http/handlers/admin/` + `resources/js/pages/` | W13–W15 baru; W05, W03, W02 diubah; route ubah data lapak yang belum ada (§6 catatan) | kl-web |
| `src/routes/api.rs` | Grup `/seller/*` bertoken scope `pedagang` — **menunggu token (KPT-119)** | kl-api |
| `src/services/images.rs` | Dipakai untuk foto produk, tempat, lapak (banyak foto per permintaan). **Perlu fungsi baru (KPT-158):** decode → perkecil 640/160 px → encode JPEG tanpa metadata → simpan ke disk publik (`store_public`), di samping `store_private` yang ada. Saat ini modul **tidak punya decoder gambar** (komentar modul: "photos are not re-encoded here") dan hanya menerima JPG/PNG — butuh crate pengolah gambar (mis. `image`, Rust murni, tanpa library sistem) yang dipilih kl-api; WEBP masuk (AT2-09) ikut didukung lewat decoder yang sama | kl-api |
| `src/services/browse.rs` (PLAN-03 Tahap A) | `stall_photo_url()` (kini selalu `None`) dan `photo_url: None` tempat → membaca kolom publik §5.1 + dasar URL publik; `tests/api_browse.rs` disesuaikan | kl-api |
| `src/http/handlers/admin/sellers.rs`, `seller_files.rs` | Unggah foto lapak/tempat oleh Admin juga membuat salinan publik; foto KTP tetap `store_private("sellers/ktp")` saja | kl-api / kl-web |
| Console | Perintah satu kali `media:buat-salinan` (AT2-28) dan job `media:hapus-lama` (J2-05) | kl-api |
| `src/app.rs` / konfigurasi storage | Disk publik baru (lokal: `storage/app/public/media`; produksi: S3-compatible prefiks `media/`) + dasar URL publik | kl-api / kl-devops |
| `src/domain/params.rs` | **Tidak berubah** (tetap 39 parameter); konfigurasi teknis baru di `src/config/` + `.env.example` | kl-api / kl-devops |
| Console / scheduler | J2-01..J2-04, `sesi:simulasi` (dev) | kl-api |
| `mobile/kakilima-mob-merchan` | Tab Dagangan, H07 isi, H16–H28, layanan lokasi & geofence, handler notifikasi latar, manifest izin (`ACCESS_FINE_LOCATION`, `ACCESS_BACKGROUND_LOCATION`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_LOCATION`) | kl-mobile |
| `mobile/kakilima-mob-core` | Generate ulang klien; konstanta kode alasan; widget foto & sakelar bersama | kl-mobile |
| `mobile/kakilima-mob-cust` | Tidak ada (pembeli memakai PLAN-03) | — |
| PLAN-03 | Kontrak tidak berubah: C3-01..C3-05 dipenuhi (§5.4). **Sudah dicatat di PLAN-03 v1.2:** C3-04 lintas tengah malam (KPT-142), C3-05 foto boleh kosong (KPT-136), foto lapak/tempat/produk dari salinan publik (KPT-158) | kl-system-analyst |
| PLAN-01 | AT-14/AT-17 dipakai apa adanya; W04 tombol "Isi katalog" aktif | — |
| `doc/bpmn/STATUS_FLOW.md` | **Selesai (v1.4):** tidak ada status baru; catatan M0 Keliling sementara (KPT-140) & S4 pelaku Admin "Hentikan sesi" (KPT-145), nama tabel `tbr_selling_sessions`/`tbr_seller_live_positions`/`tbh_selling_session_events` | kl-system-analyst |
| `doc/bpmn/BP-02`, `BP-03`, `BP-09` | **Selesai:** catatan §4.5 | kl-system-analyst |
| `USER_REQUIREMENTS.md` | **Selesai:** UR-KAT-01 "1 foto wajib" → "foto disarankan, boleh menyusul" (KPT-136), kategori produk rilis 2 (KPT-137) | kl-system-analyst |
| `ROADMAP.md` | Baris PLAN-02 → PLAN-02a (M) / PLAN-02b (L) (KPT-135); status | kl-tech-writer |
| `doc/uiux/DESIGN_SYSTEM.md` | Komponen baru: kartu produk dengan sakelar, form produk, pemilih jadwal, baris "belum terlihat pembeli", H19/H20; ukuran foto 160/640 px untuk kartu & detail | kl-uiux-expert |
| `deploy/` (Nginx), konfigurasi S3 | Lokasi publik `/media/` (D2-11) | kl-devops |

### 11.2 Risiko

| # | Risiko | Dampak | Mitigasi |
|---|---|---|---|
| RK2-01 | Token login terlambat (KPT-119) → app Pedagang tidak bisa memanggil API | Tinggi | §0.4: portal, migration, domain, job, UI data palsu, prototipe lokasi berjalan dulu; data katalog & jadwal dari Admin sudah membuka PLAN-03 Tahap B |
| RK2-02 | HP kelas bawah (Xiaomi/Oppo/Vivo) mematikan foreground service / geofence | Tinggi — pedagang hilang dari peta | Prototipe lokasi lebih awal (§0.4), panduan baterai H14 (PLAN-01), pengingat AT2-55, baris AT2-51, "Saya di sini sekarang"; uji U2-50..52 di ≥ 3 merek |
| RK2-03 | Deklarasi lokasi latar Play Console ditolak / tertunda | Tinggi — menunda rilis app Pedagang | Hanya untuk geofence Mangkal; app tetap berfungsi tanpa izin (BR-LOK-10) sehingga bisa rilis dengan izin dicabut sementara; bahan deklarasi disiapkan awal (D2-06) |
| RK2-04 | GPS melompat → "Anda pindah tempat?" palsu | Sedang — pedagang terganggu | Radius min 100 m (X5), syarat jarak > radius + akurasi (AT2-42), kembali ke radius = batal (AT2-43) |
| RK2-05 | Beban tulis lokasi (10.000 Keliling × 30 dtk ≈ 330 tulis/detik) di server kecil (RK-20) | Sedang | Tabel sempit tanpa index lat/lng (HOT update), batas 1/10 dtk, satu baris per lapak; ukur U2-62; skala pilot jauh di bawah angka itu |
| RK2-06 | Pedagang lupa Berhenti Jualan → tampil padahal sudah pulang | Sedang | Keliling: sembunyi 10 mnt + auto selesai 60 mnt; Mangkal: auto selesai jadwal / 12 jam + pengingat; Admin dapat menghentikan (KPT-145) |
| RK2-07 | Zona salah dari posisi dekat batas provinsi | Rendah | AT2-33 + koreksi Admin mengunci (RK-13 PLAN-01) |
| RK2-08 | Katalog kosong karena pedagang awam enggan mengisi | Sedang | Admin mengisi (W13), foto boleh menyusul (KPT-136), tambah produk 3 isian |
| RK2-09 | Ukuran melebihi rencana | Sedang | Pecah 02a/02b (KPT-135); hitung stok fitur pertama yang dipotong (RM-2) |
| RK2-10 | Framework 0.x: scheduler/queue belum teruji di beban nyata | Sedang | Job idempoten; visibilitas tidak bergantung job (AT2-50); J2-04 penjaga; cadangan Axum murni (KPT-035) |
| RK2-11 | Dua HP satu akun mengirim posisi bergantian | Rendah | AT2-62 |
| RK2-12 | Folder privat (foto KTP) ikut terbuka karena salah konfigurasi Nginx/S3 (KPT-158) | **Tinggi** — kebocoran data identitas | Disk publik terpisah fisik/prefiks (AT2-27), Nginx hanya `alias` ke folder `media` publik, S3 publik-read hanya prefiks `media/`; uji U2-19 & D2-11 (URL privat → 404/403) wajib lulus sebelum uji coba |
| RK2-13 | Pengolahan gambar di server memakan RAM/CPU (foto 5 MB, 12 MP) di server kecil | Sedang | Decode satu foto per permintaan, batas piksel (mis. ≤ 40 MP, selebihnya 422), ukur RAM saat U2-02 / `media:buat-salinan` |

---

## 12. Keputusan pemilik produk — **DIPUTUSKAN 2027-01-01**

*(v1.1)* Pemilik menyetujui **semua rekomendasi KP2-01..KP2-16** pada 2027-01-01, dicatat di [DECISION_LOG](../update-logs/DECISION_LOG.md) sebagai KPT-135..KPT-150, ditambah keputusan foto lapak publik **KPT-158**. Kolom "Diputuskan" = rekomendasi analis yang disetujui.

| # | Pertanyaan | Pilihan yang ada | Diputuskan | KPT | Diterapkan di |
|---|---|---|---|---|---|
| KP2-01 | PLAN-02 dipecah menjadi **PLAN-02a Katalog, tempat & menu Dagangan (M)** dan **PLAN-02b Sesi & lokasi (L)**, satu dokumen, status terpisah di ROADMAP? | Pecah / satu paket L+ | **Pecah** — 02a bisa jalan sebelum token lewat portal Admin dan langsung mengisi PLAN-03 Tahap B; risiko lokasi latar terkurung di 02b | KPT-135 | §0.3, ROADMAP |
| KP2-02 | Foto produk wajib saat menyimpan (UR-KAT-01)? | (a) Wajib 1 foto; (b) Boleh menyusul — tampil ilustrasi + pengingat "Tambah foto" | **(b) Boleh menyusul** — PR-02 & PR-03; UR-KAT-01 diubah | KPT-136 | AT2-01, E41, U2-01, UR-KAT-01, BP-02 |
| KP2-03 | Kategori per produk (opsional di UR-KAT-01) di rilis 1? | Ya / rilis 2 | **Rilis 2** — satu kategori per lapak (KPT-029) cukup | KPT-137 | §2.2, AT2-01, UR-KAT-01 |
| KP2-04 | Pedagang boleh mengubah sendiri nama usaha, kategori, tipe lapak? | (a) Semua sendiri; (b) Foto lapak & antar/kontak sendiri, nama/kategori/tipe lewat Admin | **(b)** — identitas lapak terverifikasi tetap diperiksa Admin | KPT-138 | AT2-23, E51, W15, U2-18 |
| KP2-05 | Batas tempat mangkal 10 per lapak; bila penuh, tempat lama tak terpakai (bukan utama, tanpa jadwal) dihapus otomatis? | Ya / tolak & minta pedagang menghapus | **Ya** — PR-05 | KPT-139 | AT2-12, U2-11 |
| KP2-06 | "Jualan di sini?" belum dijawab / ditutup → sesi tetap berjalan sebagai **Keliling sementara**? | Ya / sesi belum dimulai sampai dijawab | **Ya** — Mulai Jualan tetap 1 ketukan | KPT-140 | AT2-34, STATUS_FLOW §3.1 M0, BP-03, U2-23 |
| KP2-07 | Angka "60 menit setelah jadwal selesai" (BR-LOK-03) memakai parameter `sesi.auto_selesai_menit` yang sudah ada? | Ya / parameter baru | **Ya** — tanpa parameter baru | KPT-141 | AT2-53, U2-39 |
| KP2-08 | Jadwal boleh melewati tengah malam (mis. nasi goreng 18.00–02.00)? | Ya / tidak | **Ya**, lama maks. 24 jam | KPT-142 | AT2-13, §5.1, C3-04, U2-12 |
| KP2-09 | Kirim pengingat "Masih berjualan?" 10 menit sebelum sesi berakhir otomatis? | Ya / tidak | **Ya** | KPT-143 | AT2-55, J2-02, U2-33 |
| KP2-10 | Beri tahu pedagang saat pinnya sedang **tidak terlihat** pembeli? | Ya / tidak | **Ya** — untuk pedagang sendiri, bukan penanda usang (R3 tetap) | KPT-144 | AT2-51, E21, H07 |
| KP2-11 | Admin boleh **Hentikan sesi** pedagang tanpa menonaktifkan lapak? | Ya / hanya lewat nonaktif | **Ya** — S4 pelaku Admin, audit, notifikasi | KPT-145 | AT2-36, W05, §8, STATUS_FLOW §3, BP-09, U2-29 |
| KP2-12 | Simpan riwayat sesi berposisi selama **90 hari** lalu dihapus; jejak lokasi Keliling tidak disimpan sama sekali? | 90 hari / 30 / 180 | **90 hari** | KPT-146 | AT2-60, J2-03, U2-42 |
| KP2-13 | Kirim notifikasi ke pedagang saat Admin mengubah lapaknya (digabung paling sering 1 per 10 menit)? | Ya / tidak | **Ya** | KPT-147 | AT2-24, §8, BP-09, U2-17 |
| KP2-14 | Nama tempat otomatis dari geocoder bawaan HP + cadangan nama kelurahan; **tanpa** geocoding berbayar? | Ya / pakai Google Geocoding API server | **Ya** | KPT-148 | AT2-14 |
| KP2-15 | Saat Istirahat mode Keliling, HP tetap mengirim lokasi? | Ya / berhenti kirim | **Ya** — sesuai S2 "tetap tampil" | KPT-149 | AT2-37, BP-03, U2-27 |
| KP2-16 | Sebelum token login ada: kerjakan migration, domain, job, portal Admin, UI app dengan data palsu, dan prototipe lokasi di HP; **tanpa** jalan pintas login di server? | Setuju / tunggu token | **Setuju** | KPT-150 | §0.4 |
| (foto) | Foto lapak untuk pembeli? | Selalu null / salinan publik diperkecil | **Salinan publik diperkecil (thumbnail), terpisah dari folder privat foto KTP**; dikerjakan di 02a bersama ganti foto lapak; E30/E31 mengisi URL dari salinan itu. Foto produk & tempat ikut pola yang sama | KPT-158 | AT2-09, AT2-25..28, §5.1, E51b, J2-05, U2-19, U2-56, D2-11, D2-12, PLAN-03 E30/E31 |

Asumsi teknis (tidak perlu keputusan pemilik, boleh dikoreksi tim): batas 200 produk / 5 foto / 10 tempat sebagai konfigurasi; harga Rp100–Rp10.000.000; ongkir maks. Rp50.000; tabel posisi live terpisah tanpa index lat/lng; visibilitas tanpa job; penomoran E21–E29/E40–E51, H16–H29, W13–W15. *(v1.1, KPT-158)* Ukuran salinan 640/160 px, format **JPEG** (WebP keluaran boleh dipertimbangkan kl-api bila crate yang dipilih mendukung encode WebP tanpa library sistem — tidak wajib), nama file acak, jeda hapus 5 menit, asli privat foto lapak lama ikut dihapus saat diganti.

### 12.1 Pertanyaan terbuka tersisa (untuk tim, bukan pemilik)

| # | Pertanyaan | Asumsi sementara | Pemilik |
|---|---|---|---|
| PT2-01 | Crate pengolah gambar untuk decode/resize/encode di server (belum ada di proyek) | Rust murni (mis. `image`), tanpa library sistem agar build & deploy tetap sederhana | kl-api |
| PT2-02 | Produksi: bucket S3 terpisah untuk publik vs privat, atau satu bucket dengan kebijakan publik-read per prefiks `media/` | **Bucket terpisah** lebih aman (RK2-12); satu bucket + prefiks boleh bila penyedia membatasi jumlah bucket | kl-devops |

---

## 13. Checklist

### 13.1 Checklist uji (untuk kl-qa)

**[02a] Katalog**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U2-01 | Tambah produk nama + harga + 1 foto; tanpa foto (KPT-136); nama 1 huruf; harga 50 / 10.000.001 / "abc" | 201 / 201 + "Belum ada foto", E32 `photo_urls: []` / 422 / 422 |
| U2-02 | Unggah 6 foto; foto 6 MB; foto ber-EXIF lokasi; file bukan gambar berekstensi .jpg | 422 `BATAS_TERCAPAI` / 413 / salinan 640 & 160 px tanpa EXIF / 422 `errors.photos` |
| U2-03 | Produk ke-201 | 422 `BATAS_TERCAPAI` |
| U2-04 | Geser Habis lalu Tersedia; Berhenti & Mulai Jualan lagi | Status bertahan; terlihat di E32 PLAN-03 setelah ≤ 15 detik |
| U2-05 | Hitung stok nyala, isi 0 → isi 5; geser Habis saat stok 5 | Habis otomatis → Tersedia otomatis; Habis manual tetap boleh |
| U2-06 | Admin sembunyikan produk (alasan) → pedagang coba tampilkan; ubah harga | Hilang dari pembeli; H22 label + alasan; tidak ada cara menampilkan; ubah harga berhasil, tetap tersembunyi; push `PRODUK_DISEMBUNYIKAN` |
| U2-07 | Hapus produk; E40/E32 | Tidak tampil; baris tetap dengan `deleted_at` |
| U2-08 | E45 urutan tanpa memuat semua produk | 422 |
| U2-09 | E42/E43/E44 untuk produk lapak lain; token scope `pembeli` | 404 / 403 `TIDAK_DIIZINKAN` |

**[02a] Tempat, jadwal, pengaturan**

| # | Skenario | Hasil |
|---|---|---|
| U2-10 | Tambah tempat 100 m dari tempat yang ada (radius 150) | `reused_existing: true`, tidak ada baris baru |
| U2-11 | Tempat ke-11 dari GPS: ada tempat tanpa jadwal lama / semua berjadwal | Tempat lama terhapus lunak + toast / 422 |
| U2-12 | Jadwal Sen–Jum 16.00–21.00; Sab 18.00–02.00; dua baris bertumpuk Senin; jam mulai = selesai | Tersimpan / tersimpan "lewat tengah malam" / 422 / 422 |
| U2-13 | Hapus tempat yang sedang dipakai sesi Mangkal | 409 `TEMPAT_SEDANG_DIPAKAI` |
| U2-14 | Hapus tempat utama | Tempat `last_used_at` terbaru menjadi utama |
| U2-15 | Pengaturan: ongkir 60.000; radius 0,3 / 2,5 / null; `show_contact` mati | 422 / 422, 200, 200 (pakai parameter); PLAN-03 E31 `contact_available false` |
| U2-16 | Matikan "Saya bisa mengantar" saat sesi dengan "Bisa antar sekarang" nyala | `delivery_available_now` ikut mati seketika |
| U2-17 | Portal W13–W15 oleh Admin | Tercatat `tbh_audit_logs`; app menandai "Diubah Admin"; satu push gabungan per 10 menit |
| U2-18 | Pedagang mencoba ubah nama usaha lewat API (KPT-138) | Tidak ada field; H24 mengarah ke WhatsApp Admin |

**[02a] Foto publik (KPT-158)**

| # | Skenario | Hasil |
|---|---|---|
| U2-19 | Admin/pedagang mengunggah foto lapak JPG 4000×3000 ber-EXIF GPS; PNG 500×300; WEBP. Lalu buka E30 & E31 | Terbentuk salinan publik 640×480 & 160×120 (PNG 500×300 → 500×300 & 160×96, tidak diperbesar), JPEG, **tanpa EXIF/GPS** (cek dengan alat baca metadata); E30 `stall_photo_url` = URL 160 px, E31 `stall_photo_url` = URL 640 px, keduanya bisa diunduh tanpa login; asli tetap di `sellers/stall` privat |
| U2-56 | **Keamanan folder privat:** tebak/akses langsung path privat (`/storage/…/sellers/ktp/…`, `/media/../private/…`, path asli `sellers/stall/…`, URL S3 tanpa prefiks `media/`); cari path privat di semua respons API publik | Semua 404/403; tidak ada respons publik yang memuat `ktp_photo_path`, `stall_photo_path`, atau path privat lain; listing folder `/media/` mati |
| U2-57 | Ganti foto lapak (H24/E51b) & hapus foto produk | URL baru di E30/E31/E32 setelah cache habis; URL lama masih terbuka ≤ 5 menit lalu 404 (J2-05); asli privat lama terhapus; audit tercatat |
| U2-58 | Jalankan `media:buat-salinan` pada data PLAN-01 (lapak & tempat yang sudah ada, 1 file rusak); jalankan lagi | Semua lapak/tempat punya salinan kecuali yang rusak (tercatat, perintah tidak berhenti); jalan kedua tidak membuat salinan ganda; asli privat tempat dikosongkan, asli lapak tetap |
| U2-59 | Lapak belum punya salinan (sebelum perintah) | E30/E31 `stall_photo_url: null` → app menampilkan ilustrasi gerobak (PLAN-03 AT3-20) |

**[02b] Sesi & mode**

| # | Skenario | Hasil |
|---|---|---|
| U2-20 | E22 oleh MENUNGGU_VERIFIKASI / NONAKTIF / akun nonaktif | 403 `BELUM_BISA_JUALAN` (pesan sesuai) / sama / 403 `AKUN_DINONAKTIFKAN` |
| U2-21 | E22 dua kali cepat / dari dua HP | Satu sesi; kedua 200 `already_running: true` |
| U2-22 | Sesi pertama tipe KEDUANYA, ada tempat 120 m | Mode Mangkal di tempat itu, geofence dipasang |
| U2-23 | Tipe MANGKAL, tidak ada tempat dalam radius | Sesi berjalan Keliling sementara + `JUALAN_DI_SINI`; "Ya" → Mangkal tempat baru; ditutup → tetap Keliling |
| U2-24 | Sesi berikutnya setelah terakhir Keliling | Mode awal Keliling (`last_selling_mode`) |
| U2-25 | `delivery_enabled` true, sesi lalu "Bisa antar sekarang" dimatikan, Berhenti, Mulai lagi | Sakelar kembali nyala |
| U2-26 | Segmen Mangkal di tempat baru → Batal | Tetap Keliling |
| U2-27 | Istirahat → segmen & sakelar antar hilang; Keliling tetap kirim lokasi; Lanjut | Sesuai AT2-37; mode sama setelah Lanjut |
| U2-28 | E23/E26/E29 saat OFFLINE; E23 saat ISTIRAHAT | 409 `SESI_TIDAK_AKTIF` / 409 `TRANSISI_TIDAK_SAH` |
| U2-29 | Admin nonaktifkan pedagang yang sedang Keliling; nonaktif akun; W05 Hentikan sesi | Sesi tertutup (`ADMIN_NONAKTIF`/`AKUN_NONAKTIF`/`ADMIN_HENTIKAN`), baris live terhapus, app menghentikan layanan lokasi, push; hilang dari E30 ≤ 15 dtk |
| U2-30 | Zona: lapak OTOMATIS WIB mulai di Makassar; lapak ADMIN WIB mulai di Makassar | WITA + audit / tetap WIB |

**[02b] Lokasi, geofence, visibilitas, auto selesai**

| # | Skenario | Hasil |
|---|---|---|
| U2-31 | Keliling kirim tiap 5 detik; titik `recorded_at` lebih lama; `recorded_at` 5 menit di depan | Diterima ≤ 1/10 dtk (`accepted: false` sisanya) / diabaikan / 422 |
| U2-32 | Keliling posisi terakhir 9 mnt 59 dtk / 10 mnt 1 dtk | PLAN-03 `LIVE` / tidak; E21 `visible_to_buyers false`, `LOKASI_LAMA` |
| U2-33 | Keliling 50 mnt tanpa lokasi; 60 mnt | Push `SESI_AKAN_BERAKHIR` sekali / sesi `AUTO_TANPA_LOKASI` + push; "Masih jualan" sebelum itu memperpanjang |
| U2-34 | Mangkal keluar radius (jarak 300 m, akurasi 20) / lompatan GPS (jarak 160 m, akurasi 40) | `left_spot_at` terisi + notifikasi / diabaikan |
| U2-35 | Keluar radius lalu masuk lagi 2 mnt kemudian tanpa menjawab | `left_spot_at` kosong, notifikasi ditarik |
| U2-36 | Tidak dijawab 4 mnt / 6 mnt, lalu jawab Mangkal di Sini | LIVE / tersembunyi + baris kuning / LIVE di tempat baru (M3) |
| U2-37 | Jawab dari notifikasi saat app tertutup: Keliling; Berhenti | Mode Keliling + foreground service mulai / OFFLINE, tanpa membuka app |
| U2-38 | Izin latar ditolak; buka app di luar radius | Dialog 3 pilihan; `left_spot_at` terisi |
| U2-39 | Mangkal di tempat berjadwal 16.00–21.00 dipilih 17.00; tempat tanpa jadwal pukul 08.00; jadwal Sab 18.00–02.00 dipilih 23.00 | `auto_end_at` 22.00 / 20.00 / 03.00 hari Minggu (jam lapak) |
| U2-40 | Ubah `sesi.auto_selesai_menit` di W09 saat sesi Mangkal berjalan | `auto_end_at` sesi berjalan tidak berubah (AT-10); sesi baru memakai nilai baru |
| U2-41 | Cron mati 10 menit | Visibilitas tetap tepat; sesi ditutup setelah cron hidup lagi, sekali saja |
| U2-42 | Riwayat event | Ada event berposisi untuk mulai, mode, keluar radius, jawaban, berhenti; **tidak ada** catatan lokasi berkala; event > 90 hari terhapus (J2-03) |

**Perangkat, kegunaan, kinerja, kontrak, keamanan**

| # | Skenario | Hasil |
|---|---|---|
| U2-50 | Keliling 2 jam di Android 8 RAM 2 GB dan di Xiaomi/Oppo/Vivo (layar mati) | Lokasi terkirim tanpa celah > 2 menit; notifikasi `kl_sesi` ada; konsumsi baterai dicatat |
| U2-51 | Mangkal 4 jam layar mati, lalu berjalan 300 m | Notifikasi "Anda pindah tempat?" ≤ 3 menit setelah keluar radius |
| U2-52 | Internet putus 5 mnt saat Keliling; ketuk Istirahat saat offline | Titik terakhir terkirim saat pulih; aksi diulang otomatis dan berhasil sekali |
| U2-53 | Pedagang awam: Mulai Jualan sampai tampil di peta pembeli | 1 ketukan (+ izin pertama kali), ≤ 30 detik |
| U2-54 | Pedagang awam menambah 1 dagangan dengan foto | ≤ 1 menit tanpa bantuan |
| U2-55 | Menu bawah app Pedagang | Beranda, Dagangan, Notifikasi, Akun; tanpa Pesanan |
| U2-60 | Uji kontrak E21–E29, E40–E51 terhadap `openapi.yaml` | 0 perbedaan; klien Dart di-generate tanpa edit manual |
| U2-61 | Semua endpoint `/seller/*` tanpa token / scope `pembeli` / data lapak lain | 401 / 403 / 404 |
| U2-62 | 2.000 sesi Keliling simulasi kirim tiap 30 dtk selama 10 mnt; `EXPLAIN` J2-01 & E30 PLAN-03 | p95 E24 ≤ 100 ms; tidak ada index lat/lng ikut ditulis; E30 tetap memenuhi PLAN-03 U3-31; RAM server tercatat |
| U2-63 | Log aplikasi & Nginx | Tidak ada token; koordinat pedagang tidak ditulis ke log akses (body tidak dicatat) |
| U2-64 | `sesi:simulasi` di `APP_ENV=production` | Ditolak |

### 13.2 Checklist deploy (untuk kl-devops)

Prasyarat tetap PLAN-01 D00: server lama hanya uji coba internal dengan data dummy; pilot pedagang sungguhan hanya di server bersih.

| # | Item |
|---|---|
| D2-01 | Migration §5.1 (02a) dan §5.2 (02b) — boleh dideploy terpisah sesuai paket; tanpa PostGIS, tanpa superuser; seed alasan `PRODUK_SEMBUNYI` idempoten |
| D2-02 | `.env` / `.env.example` (tanpa nilai rahasia): `CATALOG_MAX_PRODUCTS=200`, `CATALOG_MAX_PHOTOS=5`, `SPOTS_MAX_ACTIVE=10`, `LOCATION_MIN_INTERVAL_SECONDS=10`, `SESSION_REMINDER_MINUTES=10`, `SESSION_EVENT_RETENTION_DAYS=90`, `ADMIN_CHANGE_NOTIFY_MINUTES=10` (nama akhir mengikuti kl-api). Parameter W09 tetap 39 |
| D2-03 | Cron `schedule:run` tiap menit sudah ada (PLAN-01 D06); pastikan J2-01..J2-04 terdaftar dan tercatat jalan; worker antrian aktif untuk push |
| D2-04 | Penyimpanan foto publik: folder `media/` lapak, produk & tempat (lokal dev, S3-compatible produksi; lihat D2-11), batas Nginx `client_max_body_size` cukup untuk 5 foto per permintaan (≥ 26m untuk E41/E42, atau batasi per foto di app) — sesuaikan D07 PLAN-01 |
| D2-05 | Nginx/aplikasi: body E24 tidak dicatat; batas laju E24 sesuai §7 |
| D2-06 | **Play Console app Pedagang:** deklarasi **lokasi latar** (teks H20 + video demo geofence Mangkal + alasan inti: tahu pedagang pindah tempat), deklarasi **foreground service tipe `location`** (Android 14+), formulir Data Safety (lokasi tepat, dikirim ke server, ditampilkan ke pembeli saat berjualan, tidak dijual); kebijakan privasi memuat penjelasan lokasi pedagang |
| D2-07 | Manifest app Pedagang: `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION`, `ACCESS_BACKGROUND_LOCATION`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_LOCATION`, `POST_NOTIFICATIONS`; app Pembeli **tidak** mendapat izin latar |
| D2-08 | `sesi:simulasi` dan seeder DU2 hanya dev/staging, tidak terdaftar di seed produksi |
| D2-09 | Uji pasca-deploy: Mulai/Berhenti dari HP flavor dev lewat HTTPS, J2-01 menutup sesi uji, RAM & beban tulis setelah U2-62, 3 aplikasi lain tetap normal |
| D2-10 | Rollback: migration 02b dapat di-rollback di staging; di produksi aktifkan fitur sesi hanya setelah app Pedagang versi pendukung terbit (`APP_MIN_VERSION_MERCHANT`) |
| D2-11 | **Foto publik terpisah dari privat (KPT-158):** lokal/server sendiri — Nginx `location /media/ { alias …/storage/app/public/media/; }` **hanya** untuk folder itu, tanpa `autoindex`, `Cache-Control: public, max-age=31536000, immutable` (nama file acak & berganti saat diganti), hanya `GET/HEAD`; **tidak ada** location yang menunjuk `storage/app/private` atau `storage/` secara umum. Produksi S3-compatible — publik-read **hanya** untuk prefiks `media/` (lebih aman: bucket publik terpisah, PT2-02); objek privat (`sellers/ktp`, `sellers/stall`) tanpa ACL publik dan hanya dibaca aplikasi. `.env.example` (tanpa nilai rahasia): `MEDIA_PUBLIC_DISK`, `MEDIA_PUBLIC_URL`, `MEDIA_THUMB_SIZES=640,160` (nama akhir mengikuti kl-api). Verifikasi U2-56 di belakang Nginx sungguhan sebelum uji coba |
| D2-12 | **Urutan rilis foto:** migration kolom publik §5.1 → deploy kode → jalankan sekali `media:buat-salinan` (aman diulang) → cek log yang gagal → baru aktifkan pengisian URL di E30/E31. Rollback: kolom publik boleh dikosongkan (E30/E31 kembali null, app memakai ilustrasi) tanpa menyentuh foto privat |

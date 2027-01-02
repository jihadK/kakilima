# KAKI LIMA — Alur Status (State Machine)

Sumber tunggal untuk nama status, transisi yang sah, efek sistem, dan label tampilan. Dipakai oleh database (kl-db), API (kl-api), portal admin (kl-web), aplikasi (kl-mobile), dan uji (kl-qa).
Turunan dari [USER_REQUIREMENTS.md](../project-plan/USER_REQUIREMENTS.md) **v1.4** (dengan pembaruan 2027-01-02). **Versi dokumen: v1.5 (2027-01-02).**

**Aturan:** status tidak boleh ditambah atau diubah tanpa memperbarui dokumen ini. Transisi di luar tabel harus **ditolak** oleh API (HTTP 409).

**Perubahan v1.1:** status `DITERIMA` dihapus. Saat pedagang menekan *Terima*, pesanan langsung otomatis menjadi `DIPROSES` (label *Sedang Disiapkan*). Pedagang dapat langsung menekan *Selesai* dari `DIPROSES` / `TERJADWAL`. Pembeli tidak dapat membatalkan setelah pesanan diterima. Ditambah entitas **laporan masalah** (§5).

**Perubahan v1.2 (review mockup):** tidak ada status baru. Label tombol sesi: *Selesai Jualan* → **Berhenti Jualan**, *Lanjut Jualan* → **Lanjut**. Ditambah §3.1 **mode jualan** Keliling/Mangkal sebagai atribut sesi (bukan status) dan aturan visibilitas "Anda pindah tempat?".

**Perubahan v1.3:** tidak ada status baru. Catatan *tawaran ambil sendiri* pada O1/O7 (pesanan pengganti memakai O1). Semua waktu transisi disimpan UTC; tenggat & jam lapak mengikuti zona waktu lapak (BR-WKT).

**Perubahan v1.4 (PLAN-02, 2027-01-01):** tidak ada status baru. §3 S4 kini juga bisa dipicu Admin lewat **Hentikan sesi** tanpa menonaktifkan lapak (KPT-145); §3.1 M0 mencatat **Keliling sementara** bila "Jualan di sini?" belum dijawab / ditutup (KPT-140); nama tabel penyimpanan sesi ditetapkan (`tbr_selling_sessions`, `tbr_seller_live_positions`, `tbh_selling_session_events`).

**Perubahan v1.5 (PLAN-04 & PLAN-07, 2027-01-02):** **tidak ada status baru.** (1) **O12 diperluas**: pedagang boleh *Batalkan pesanan* dari `SIAP_DIAMBIL` dan `SEDANG_DIANTAR`, bukan hanya `DIPROSES` (KPT-178, SF4-2). (2) O5 boleh saat pedagang ISTIRAHAT/OFFLINE selama tenggat belum lewat (KPT-176, SF4-1; catatan S2/S4). (3) Catatan O16: GAGAL karena pembeli tidak datang tidak dihitung ke tingkat penyelesaian kecuali tandanya dihapus Admin (KPT-177, SF4-3). (4) O9 juga dijalankan pemeriksaan malas (SF4-4). (5) Baru **§1.1 Tanda tidak datang** sebagai **atribut pesanan GAGAL** (`no_show_state`: MASA_SANGGAH / DISANGGAH / BERLAKU / DIHAPUS), termasuk tanda terpakai (KPT-206, KPT-191) + labelnya di §6.

---

## 1. Pesanan (`orders.status`)

Satu entitas pesanan dengan `jenis` = `LANGSUNG` | `OPEN_PO` | `REQUEST` dan `metode` = `AMBIL` | `ANTAR`.

**Ketukan pedagang (paling banyak 3):** Terima → Siap Diambil / Antar Sekarang → Selesai. Atau Terima → Selesai bila pembeli sudah di depan gerobak.

```mermaid
stateDiagram-v2
    [*] --> MENUNGGU_KONFIRMASI : Pembeli kirim pesanan LANGSUNG atau OPEN_PO
    [*] --> DIPROSES : Pembeli setujui tawaran request untuk hari ini
    [*] --> TERJADWAL : Pembeli setujui tawaran request untuk hari lain

    MENUNGGU_KONFIRMASI --> DIPROSES : Pedagang Terima, LANGSUNG
    MENUNGGU_KONFIRMASI --> TERJADWAL : Pedagang Terima, OPEN_PO
    MENUNGGU_KONFIRMASI --> DITOLAK : Pedagang Tolak
    MENUNGGU_KONFIRMASI --> DIBATALKAN : Pembeli batalkan
    MENUNGGU_KONFIRMASI --> KEDALUWARSA : Batas respons lewat

    TERJADWAL --> DIBATALKAN : Pembeli sebelum batas pemesanan, atau pedagang dengan alasan
    DIPROSES --> DIBATALKAN : Pedagang dengan alasan
    SIAP_DIAMBIL --> DIBATALKAN : Pedagang dengan alasan (v1.5)
    SEDANG_DIANTAR --> DIBATALKAN : Pedagang dengan alasan (v1.5)

    TERJADWAL --> SIAP_DIAMBIL : Hari H, Siap Diambil
    TERJADWAL --> SEDANG_DIANTAR : Hari H, Antar Sekarang
    TERJADWAL --> SELESAI : Hari H, langsung Selesai
    DIPROSES --> SIAP_DIAMBIL : Siap Diambil
    DIPROSES --> SEDANG_DIANTAR : Antar Sekarang
    DIPROSES --> SELESAI : Langsung Selesai

    SIAP_DIAMBIL --> SELESAI : Selesai, dibayar COD
    SEDANG_DIANTAR --> SELESAI : Selesai, dibayar COD
    SIAP_DIAMBIL --> GAGAL : Tidak Datang
    SEDANG_DIANTAR --> GAGAL : Tidak Ditemui

    SELESAI --> [*]
    DITOLAK --> [*]
    DIBATALKAN --> [*]
    KEDALUWARSA --> [*]
    GAGAL --> [*]
```

### Tabel transisi

| # | Dari | Ke | Pelaku | Jenis | Syarat | Efek sistem |
|---|---|---|---|---|---|---|
| O1 | — | MENUNGGU_KONFIRMASI | Pembeli | LANGSUNG | Pedagang BERJUALAN; produk Tersedia; pembeli tidak diblokir (global / oleh pedagang); pesanan menunggu < `pesanan.maks_menunggu_per_pembeli`; metode ANTAR hanya bila melayani antar + "Bisa antar sekarang" menyala + dalam radius (BR-PSN-03). Juga dipakai untuk **pesanan pengganti** dari tawaran ambil sendiri (lihat catatan di bawah) | Push berbunyi ke pedagang dengan rekam jejak pembeli; timer `pesanan.batas_respons_menit` |
| O2 | — | MENUNGGU_KONFIRMASI | Pembeli | OPEN_PO | Tanggal ≥ besok & ≤ `po.maks_hari_kedepan`; belum lewat batas pemesanan; kuota cukup (bila diatur); pembeli tidak diblokir; batas pembeli baru (BR-AMN-02) | Push ke pedagang; timer BR-PO-04 |
| O3 | — | DIPROSES | Sistem | REQUEST | Pembeli setujui tawaran, waktu = hari ini | Push ke pedagang |
| O4 | — | TERJADWAL | Sistem | REQUEST | Pembeli setujui tawaran, waktu = hari lain | Push ke pedagang; masuk rekap belanja |
| O5 | MENUNGGU_KONFIRMASI | DIPROSES | Pedagang | LANGSUNG | Tenggat respons belum lewat; bila hitung stok menyala: stok cukup. **v1.5 (KPT-176):** boleh juga saat pedagang ISTIRAHAT / OFFLINE — syarat O5 tidak menuntut BERJUALAN | Potong stok (hanya bila hitung stok); push ke pembeli "Sedang disiapkan" |
| O6 | MENUNGGU_KONFIRMASI | TERJADWAL | Pedagang | OPEN_PO | Kuota cukup (bila diatur) | Kurangi kuota (bila diatur); push ke pembeli; jadwalkan pengingat |
| O7 | MENUNGGU_KONFIRMASI | DITOLAK | Pedagang | semua | Alasan dipilih dari daftar | Push ke pembeli. Alasan `TIDAK_BISA_ANTAR` (hanya LANGSUNG + ANTAR): push berisi tawaran [Ambil Sendiri] [Tidak jadi] (catatan di bawah). Penolakan tidak memengaruhi tingkat penyelesaian |
| O8 | MENUNGGU_KONFIRMASI | DIBATALKAN | Pembeli | semua | — | Push ke pedagang |
| O9 | MENUNGGU_KONFIRMASI | KEDALUWARSA | Sistem | semua | Timer respons habis. **v1.5:** dijalankan job terjadwal **dan** pemeriksaan malas — setiap baca/tulis pesanan yang tenggatnya sudah lewat menjalankan O9 dalam transaksi yang sama, sehingga *Terima* setelah tenggat ditolak walau job belum jalan (PLAN-04 AT4-20) | Push ke pembeli. Tidak memengaruhi tingkat penyelesaian |
| O10 | TERJADWAL | DIBATALKAN | Pembeli | OPEN_PO, REQUEST | Sebelum batas pemesanan (BR-PO-06) | Kembalikan kuota; push ke pedagang. Tanpa sanksi |
| O11 | TERJADWAL | DIBATALKAN | Pedagang | OPEN_PO, REQUEST | Alasan wajib | Kembalikan kuota; push ke pembeli; **menurunkan tingkat penyelesaian** |
| O12 | DIPROSES / **SIAP_DIAMBIL / SEDANG_DIANTAR** *(v1.5, KPT-178)* | DIBATALKAN | Pedagang | semua | Alasan wajib dari grup `PESANAN_BATAL` (mis. pembeli menelepon minta batal, bahan habis). Dari SIAP_DIAMBIL / SEDANG_DIANTAR dipakai bila pembeli memberi tahu batal setelah pesanan disiapkan / dalam perjalanan, agar tidak perlu menunggu lalu menandai *Tidak Datang* | Kembalikan stok (bila hitung stok); hapus posisi antar (bila SEDANG_DIANTAR); push ke pembeli; menurunkan tingkat penyelesaian kecuali alasan `PERMINTAAN_PEMBELI` ("Pembeli minta batal") |
| O13 | DIPROSES / TERJADWAL (hari H) | SIAP_DIAMBIL | Pedagang | metode AMBIL | — | Push ke pembeli + lokasi pedagang; timer `pesanan.tunggu_ambil_menit` |
| O14 | DIPROSES / TERJADWAL (hari H) | SEDANG_DIANTAR | Pedagang | metode ANTAR | — | Push ke pembeli; posisi pedagang terlihat oleh pembeli |
| O15 | DIPROSES / TERJADWAL (hari H) / SIAP_DIAMBIL / SEDANG_DIANTAR | SELESAI | Pedagang | semua | Barang diserahkan & dibayar | Catat penjualan (barang laris); tambah "pesanan selesai" di rekam jejak pembeli; push ke pembeli |
| O16 | SIAP_DIAMBIL / SEDANG_DIANTAR | GAGAL | Pedagang | semua | AMBIL: setelah timer tunggu habis. ANTAR: posisi pedagang dicatat | Kembalikan stok (bila hitung stok); push ke pembeli dengan tombol sanggah (`amn.batas_sanggah_jam`); tanda tidak datang mulai `MASA_SANGGAH` (§1.1); setelah masa sanggah, hitung *tidak datang* (BR-AMN-03). **v1.5 (KPT-177):** GAGAL ini **tidak dihitung** ke tingkat penyelesaian pedagang, kecuali tandanya `DIHAPUS` Admin (saat itu dihitung sebagai kegagalan pedagang) |

Setiap transisi ditulis ke `order_status_histories` (status lama, status baru, pelaku, alasan, waktu, **posisi GPS pedagang** bila pelakunya pedagang).

**Tawaran ambil sendiri tanpa status baru (v1.3, BR-PSN-11):** pesanan LANGSUNG + ANTAR yang ditolak (O7) dengan alasan `TIDAK_BISA_ANTAR` **tetap DITOLAK**. Tawaran disimpan sebagai atribut pesanan asal (`pickup_offer_expires_at` = waktu tolak + `pesanan.tawaran_ambil_menit`, `pickup_offer_declined_at`, `replaced_by_order_id`) dan berlaku selama belum lewat waktu **dan** pedagang masih BERJUALAN. Bila pembeli menekan *Ambil Sendiri*, sistem membuat **pesanan baru** lewat O1 (metode AMBIL, barang sama, tanpa ongkir, `replaces_order_id` = pesanan asal) dengan seluruh syarat O1 diperiksa ulang; pesanan baru menjalani alur biasa. *Tidak jadi* atau tawaran lewat waktu tidak mengubah status apa pun. Satu pesanan asal maksimal satu pengganti.

**Pengingat tanpa perubahan status:** Open PO yang masih TERJADWAL / SIAP_DIAMBIL / SEDANG_DIANTAR `po.tanya_selesai_jam` setelah jam serah terima → sistem menanyakan pedagang dengan tombol *Sudah Selesai* / *Pembeli Tidak Datang* (BR-PO-09). **v1.5 (KPT-180):** pesanan LANGSUNG yang masih DIPROSES / SIAP_DIAMBIL / SEDANG_DIANTAR `pesanan.tanya_selesai_menit` setelah diterima → pertanyaan yang sama sekali per pesanan (PLAN-04 AT4-76). Tidak ada perubahan status otomatis.

**Tingkat penyelesaian per transisi (v1.5, BR-AMN-06, KPT-177):** pembilang = pesanan yang melewati O5/O6 (diterima) lalu berakhir SELESAI; penyebut = pesanan diterima yang sudah final dalam 30 hari, **tanpa** O12 alasan `PERMINTAAN_PEMBELI` dan **tanpa** O16 (GAGAL karena pembeli) kecuali tandanya `DIHAPUS`. O7, O8, O9 tidak pernah dihitung.

### 1.1 Tanda tidak datang (`orders.no_show_state`) — atribut pesanan GAGAL, bukan status (v1.5)

Setiap pesanan yang menjadi **GAGAL lewat O16** membawa satu **tanda tidak datang** untuk pembelinya. Keadaan tanda disimpan sebagai **atribut** pesanan (`no_show_state`, null untuk pesanan yang bukan GAGAL); **status pesanan tetap GAGAL** dan tidak ada transisi pesanan baru (KPT-206, PLAN-07 §4.2).

**Alasan tidak dijadikan status pesanan:** (1) bagi pedagang dan laporan penjualan pesanan sudah final (GAGAL); (2) keadaan tanda hanya memengaruhi **rekam jejak & blokir pembeli** (BR-AMN-03/05) dan tingkat penyelesaian pedagang; (3) bila dijadikan status, GAGAL harus dipecah empat dan semua plan yang membaca status final ikut berubah — pola yang sama dengan mode jualan (§3.1).

```mermaid
stateDiagram-v2
    [*] --> MASA_SANGGAH : O16 GAGAL (pedagang)
    MASA_SANGGAH --> DISANGGAH : Pembeli sanggah sebelum batas
    MASA_SANGGAH --> BERLAKU : Masa sanggah lewat (sistem)
    DISANGGAH --> BERLAKU : Admin tetapkan tanda
    DISANGGAH --> DIHAPUS : Admin hapus tanda
    BERLAKU --> [*]
    DIHAPUS --> [*]
```

| # | Dari | Ke | Pelaku | Syarat | Efek sistem |
|---|---|---|---|---|---|
| N1 | — | MASA_SANGGAH | Pedagang (O16) | Pesanan menjadi GAGAL | `no_show_dispute_until` = waktu O16 + `amn.batas_sanggah_jam` (disimpan saat O16); push ke pembeli dengan tombol *Saya sudah datang, laporkan* |
| N2 | MASA_SANGGAH | DISANGGAH | Pembeli | `now < no_show_dispute_until`, satu kali per pesanan | Laporan `SANGGAH_TIDAK_DATANG` DIBUKA (§5); tanda ditahan dari hitungan sampai diputuskan (BR-AMN-05), tanpa batas waktu yang mengaktifkannya otomatis (KPT-200) |
| N3 | MASA_SANGGAH | BERLAKU | Sistem | Masa sanggah lewat tanpa sanggah (job tiap menit + pemeriksaan malas) | Evaluasi blokir otomatis (BR-AMN-03) |
| N4 | DISANGGAH | BERLAKU | Admin | Keputusan laporan `TETAPKAN_TANDA` | Evaluasi blokir otomatis; waktu tanda tetap waktu O16 |
| N5 | DISANGGAH | DIHAPUS | Admin | Keputusan laporan `HAPUS_TANDA` | Pesanan dihitung sebagai kegagalan **pedagang** untuk tingkat penyelesaian; blokir otomatis yang dipicu tanda ini dibuka sistem bila sisa tanda pemicu < ambang |

**Aturan hitungan (BR-AMN-03, KPT-191):**
- Hanya tanda `BERLAKU` yang dihitung untuk blokir otomatis dan rekam jejak ("{m}× tidak datang" 30 hari). `MASA_SANGGAH`, `DISANGGAH`, `DIHAPUS` tidak dihitung.
- **Tanda terpakai:** tanda yang sudah memicu satu blokir otomatis dicatat sebagai *terpakai* (`no_show_consumed_by_block_id`) dan **tidak dihitung lagi** untuk blokir berikutnya. Tanda terpakai tetap tampil di rekam jejak selama 30 hari. "Terpakai" adalah penanda, bukan keadaan kelima.
- Blokir pembeli tetap **atribut akun** (§5 kalimat terakhir). Blokir otomatis yang dibuat saat pembeli **pernah** diblokir sebelumnya masuk tinjauan Admin dan tetap berlaku selama ditinjau (KPT-192).

---

## 2. Request barang (`product_requests.status`)

```mermaid
stateDiagram-v2
    [*] --> DIAJUKAN : Pembeli kirim request
    DIAJUKAN --> DITAWARKAN : Pedagang Sanggup dengan harga
    DIAJUKAN --> DITOLAK : Pedagang Tolak
    DIAJUKAN --> DIBATALKAN : Pembeli batalkan
    DIAJUKAN --> KEDALUWARSA : 24 jam tanpa jawaban
    DITAWARKAN --> DIKONFIRMASI : Pembeli Setuju
    DITAWARKAN --> TAWARAN_DITOLAK : Pembeli Tidak Jadi
    DITAWARKAN --> KEDALUWARSA : 24 jam tanpa jawaban
    DIKONFIRMASI --> [*]
    DITOLAK --> [*]
    DIBATALKAN --> [*]
    KEDALUWARSA --> [*]
    TAWARAN_DITOLAK --> [*]
```

| # | Dari | Ke | Pelaku | Syarat | Efek sistem |
|---|---|---|---|---|---|
| R1 | — | DIAJUKAN | Pembeli | Request aktif ke pedagang ini < `request.maks_aktif_per_pedagang`; tidak diblokir | Push ke pedagang; timer `request.batas_respons_jam` |
| R2 | DIAJUKAN | DITAWARKAN | Pedagang | Harga wajib | Opsional buat produk katalog; push ke pembeli; timer `request.batas_konfirmasi_jam` |
| R3 | DIAJUKAN | DITOLAK | Pedagang | Alasan dari daftar | Push ke pembeli |
| R4 | DIAJUKAN | DIBATALKAN | Pembeli | — | Push ke pedagang |
| R5 | DIAJUKAN / DITAWARKAN | KEDALUWARSA | Sistem | Timer habis | Push ke pihak terkait |
| R6 | DITAWARKAN | DIKONFIRMASI | Pembeli | — | Buat pesanan jenis REQUEST (O3/O4) |
| R7 | DITAWARKAN | TAWARAN_DITOLAK | Pembeli | — | Push ke pedagang |

---

## 3. Sesi berjualan (`seller_profiles.selling_status`)

```mermaid
stateDiagram-v2
    [*] --> OFFLINE
    OFFLINE --> BERJUALAN : Mulai Jualan
    BERJUALAN --> ISTIRAHAT : Istirahat
    ISTIRAHAT --> BERJUALAN : Lanjut
    BERJUALAN --> OFFLINE : Berhenti Jualan, auto selesai, dinonaktifkan atau dihentikan Admin
    ISTIRAHAT --> OFFLINE : Berhenti Jualan, auto selesai, dinonaktifkan atau dihentikan Admin
```

| # | Dari | Ke | Pelaku | Tombol | Syarat / efek |
|---|---|---|---|---|---|
| S1 | OFFLINE | BERJUALAN | Pedagang | **Mulai Jualan** | Akun TERVERIFIKASI, izin lokasi aktif; mode awal ditentukan BR-LOK-09 (lihat §3.1 M0); tampil di peta |
| S2 | BERJUALAN | ISTIRAHAT | Pedagang | **Istirahat** | Tetap tampil; tidak menerima pesanan LANGSUNG **baru**; mode jualan tetap tersimpan. **v1.5 (KPT-176):** pesanan yang sudah MENUNGGU_KONFIRMASI tetap bisa diterima (O5) sampai tenggatnya habis |
| S3 | ISTIRAHAT | BERJUALAN | Pedagang | **Lanjut** | Kembali ke mode sebelum istirahat |
| S4 | BERJUALAN / ISTIRAHAT | OFFLINE | Pedagang / Sistem / Admin | **Berhenti Jualan** (ringkas: "Berhenti") | Posisi live disembunyikan, pengiriman GPS & geofence dihentikan; pesanan aktif tetap bisa diselesaikan; pesanan MENUNGGU_KONFIRMASI tetap bisa diterima sampai tenggatnya habis (v1.5, KPT-176). Bila masih ada pesanan aktif, tombol Berhenti menampilkan pengingat H58 (PLAN-04 AT4-75). Sistem: BR-LOK-03. Juga dipicu tombol *Berhenti Jualan* pada notifikasi "Anda pindah tempat?". **Admin (v1.4):** penonaktifan lapak (V6) / akun, atau tombol **Hentikan sesi** di W05 tanpa menonaktifkan lapak (KPT-145) — tercatat audit `session.admin_stop`, pedagang menerima push `SESI_DIHENTIKAN_ADMIN`, lapak tetap TERVERIFIKASI dan boleh Mulai Jualan lagi |

**Penyimpanan sesi (v1.4, PLAN-02 §5.2):** kolom `tbm_seller_profiles.selling_status` tetap sumber kebenaran status. Setiap sesi (S1 s/d S4) = satu baris `tbr_selling_sessions` (`ended_at` null = aktif; `end_reason` + `ended_by_type` `PEDAGANG`/`SISTEM`/`ADMIN` mencatat siapa memicu S4, mis. `ADMIN_HENTIKAN`); posisi & mode sesi aktif di `tbr_seller_live_positions` (dihapus saat S4); bukti per transisi S1–S4 & M0–M4 di `tbh_selling_session_events` (disimpan 90 hari, KPT-146; lokasi berkala Keliling tidak dicatat). `end_reason` bukan status.

**Perubahan label v1.2:** "Selesai Jualan" → **"Berhenti Jualan"** (agar tidak tertukar dengan tombol pesanan *Selesai*); "Lanjut Jualan" → **"Lanjut"**. Status dan transisi tidak berubah.

**Visibilitas (tidak disimpan sebagai status):** pedagang BERJUALAN/ISTIRAHAT **tidak ditampilkan** di peta & pencarian bila:
- mode Keliling dan posisinya tidak diperbarui > `lokasi.sembunyi_menit` (BR-LOK-02), tampil lagi otomatis saat posisi terkirim; atau
- mode Mangkal, keluar radius, dan "Anda pindah tempat?" belum dijawab > `lokasi.pindah_sembunyi_menit` (BR-LOK-08), tampil lagi begitu dijawab.

Tidak ada penanda "lokasi usang" (v1.1) dan tidak ada hukuman.

### 3.1 Mode jualan (`selling_mode`) — atribut sesi, bukan status (v1.2)

Mode `KELILING` / `MANGKAL` disimpan sebagai **atribut** sesi yang sedang berjalan (bernilai kosong saat OFFLINE), bukan sebagai status baru.

**Alasan tidak dijadikan status:**
1. Mode **ortogonal** terhadap BERJUALAN/ISTIRAHAT. Bila dijadikan status, setiap status sesi harus dipecah dua (BERJUALAN_KELILING, BERJUALAN_MANGKAL, ISTIRAHAT_KELILING, …), sehingga transisi menjadi berlipat tanpa menambah arti bagi pembeli.
2. Aturan pesanan (BR-PSN-01, O1) hanya bergantung pada BERJUALAN vs ISTIRAHAT/OFFLINE, tidak pada mode.
3. Mode hanya memengaruhi **cara posisi diperoleh** (GPS berkala vs titik tetap + geofence) dan **bentuk pin** di peta.

| # | Dari mode | Ke mode | Pelaku | Pemicu | Efek sistem |
|---|---|---|---|---|---|
| M0 | — | KELILING / MANGKAL | Pedagang / Sistem | S1 Mulai Jualan | Mode awal = mode sesi terakhir (sesi pertama: tipe lapak; Keduanya → Mangkal). Mangkal: pilih tempat tersimpan terdekat dalam `lokasi.mangkal_radius_m`, atau lembar "Jualan di sini?". **v1.4 (KPT-140):** bila tidak ada tempat dalam radius, sesi **langsung berjalan sebagai KELILING sementara** (pin tampil, lokasi dikirim) sambil lembar "Jualan di sini?" ditampilkan; *Ya, mangkal di sini* → M1 dengan tempat baru; *Saya keliling* / lembar ditutup / tidak dijawab → tetap KELILING. Tidak ada keadaan "belum mulai" |
| M1 | KELILING | MANGKAL | Pedagang | Ketuk segmen *Mangkal*, atau *Mangkal di Sini* pada notifikasi | Posisi diambil sekali dari GPS; tempat belum tersimpan → lembar "Mangkal di sini?"; GPS berkala berhenti; geofence dipasang |
| M2 | MANGKAL | KELILING | Pedagang | Ketuk segmen *Keliling*, atau *Keliling* pada notifikasi | Geofence dilepas; mulai kirim posisi (BR-LOK-01) |
| M3 | MANGKAL | MANGKAL (tempat lain) | Pedagang | *Mangkal di Sini* setelah keluar radius | Tempat baru / tempat tersimpan terdekat menjadi posisi; geofence dipindah; pin tampil lagi |
| M4 | KELILING / MANGKAL | — | Pedagang / Sistem / Admin | S4 (termasuk *Hentikan sesi* Admin, KPT-145) | Mode dikosongkan; mode terakhir diingat untuk M0 berikutnya (`tbm_seller_profiles.last_selling_mode`) |

Pergantian mode hanya tersedia saat **BERJUALAN** (kontrol segmen tidak ditampilkan saat ISTIRAHAT). Pergantian mode tidak mengubah status pesanan apa pun. Setiap pergantian dicatat (waktu, mode lama/baru, posisi) sebagai bukti (BR-AMN-09), tetapi tidak masuk `order_status_histories`.

---

## 4. Verifikasi pedagang (`seller_profiles.verification_status`)

```mermaid
stateDiagram-v2
    [*] --> TERVERIFIKASI : Didaftarkan Admin
    [*] --> MENUNGGU_VERIFIKASI : Pedagang daftar sendiri
    MENUNGGU_VERIFIKASI --> TERVERIFIKASI : Admin setujui
    MENUNGGU_VERIFIKASI --> DITOLAK : Admin tolak dengan alasan
    DITOLAK --> MENUNGGU_VERIFIKASI : Pedagang perbaiki dan ajukan ulang
    TERVERIFIKASI --> NONAKTIF : Admin nonaktifkan
    NONAKTIF --> TERVERIFIKASI : Admin aktifkan kembali
```

---

## 5. Laporan masalah (`order_reports.status`) — baru v1.1

Dibuat oleh pembeli (*Laporkan Masalah* atau sanggahan *Saya sudah datang*) atau pedagang (*Laporkan pembeli*).

```mermaid
stateDiagram-v2
    [*] --> DIBUKA : Pembeli atau pedagang melapor
    DIBUKA --> DITANGANI : Admin mulai meninjau
    DITANGANI --> SELESAI_DITANGANI : Admin memutuskan tindakan
    DIBUKA --> SELESAI_DITANGANI : Admin langsung memutuskan
    SELESAI_DITANGANI --> [*]
```

| Jenis laporan | Pelapor | Keputusan Admin yang tersedia |
|---|---|---|
| `SANGGAH_TIDAK_DATANG` | Pembeli | Hapus tanda tidak datang / tetapkan tanda tidak datang |
| `PEDAGANG_TIDAK_DATANG` | Pembeli | Peringatan pedagang / nonaktifkan pedagang / tidak ada tindakan |
| `DIBATALKAN_SEPIHAK` | Pembeli | Peringatan pedagang / tidak ada tindakan |
| `BARANG_TIDAK_SESUAI` | Pembeli | Peringatan pedagang / tidak ada tindakan |
| `PEMBELI_ISENG` | Pedagang | Peringatan pembeli / blokir pembeli / tidak ada tindakan |

Status blokir pembeli disimpan di akun (`users.order_blocked_until`, sumber: otomatis / Admin), bukan sebagai status pesanan.

---

## 6. Label & warna tampilan (web dan app wajib sama)

| Kode | Label | Warna badge |
|---|---|---|
| MENUNGGU_KONFIRMASI | Menunggu Konfirmasi | Kuning |
| TERJADWAL | Terjadwal | Ungu |
| DIPROSES | Sedang Disiapkan | Biru |
| SIAP_DIAMBIL | Siap Diambil | Hijau muda |
| SEDANG_DIANTAR | Sedang Diantar | Hijau muda |
| SELESAI | Selesai | Hijau |
| DITOLAK | Ditolak | Merah |
| GAGAL | Tidak Datang | Merah |
| DIBATALKAN | Dibatalkan | Abu-abu |
| KEDALUWARSA | Tidak Direspons | Abu-abu |
| DIAJUKAN | Diajukan | Kuning |
| DITAWARKAN | Ada Tawaran Harga | Ungu |
| DIKONFIRMASI | Disetujui | Hijau |
| TAWARAN_DITOLAK | Tidak Jadi | Abu-abu |
| BERJUALAN | Sedang Berjualan | Hijau |
| ISTIRAHAT | Istirahat | Kuning |
| OFFLINE | Tidak Berjualan | Abu-abu |
| MENUNGGU_VERIFIKASI | Menunggu Verifikasi | Kuning |
| TERVERIFIKASI | Terverifikasi | Hijau |
| NONAKTIF | Nonaktif | Merah |
| DIBUKA / DITANGANI / SELESAI_DITANGANI | Laporan Dikirim / Sedang Ditinjau / Selesai Ditinjau | Kuning / Biru / Hijau |

Kode warna persis ditentukan kl-uiux-expert di `doc/uiux/DESIGN_SYSTEM.md`.

**Label tanda tidak datang (atribut §1.1, v1.5 — hanya tampil ke pembeli pemilik pesanan & Admin, tidak ke pedagang):**

| Kode | Label | Warna |
|---|---|---|
| MASA_SANGGAH | Bisa dilaporkan sampai {jam} | Kuning |
| DISANGGAH | Sedang ditinjau | Biru |
| BERLAKU | Tercatat tidak datang | Merah |
| DIHAPUS | Catatan dihapus | Abu-abu |

**Label mode jualan (atribut, bukan status — tidak memakai badge status):** `KELILING` = "Keliling" (teks status "Sedang keliling · lokasi terkirim baru saja"), `MANGKAL` = "Mangkal" (teks status "Sedang mangkal di {nama tempat}"). Di peta dibedakan bentuk pin (DESIGN_SYSTEM §12.4), bukan warna badge.

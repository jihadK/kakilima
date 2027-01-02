# PLAN-07 Anti pesanan fiktif & laporan masalah

| | |
|---|---|
| Status | **Disetujui** (2027-01-02, KPT-191..206 — semua rekomendasi KP7-01..KP7-16). Belum mulai implementasi |
| Versi | **1.1 (2027-01-02)** |
| Riwayat | 1.0 (2027-01-02): draf awal · **1.1 (2027-01-02): keputusan KPT-191..206 diterapkan (cabang alternatif dihapus, §12 diputuskan); §1.1 tanda tidak datang ditulis di STATUS_FLOW v1.5 (KPT-206); token login lewat Laravel Rust 0.7.0 (KPT-172); posisi dalam MVP versi 1 = M3 (KPT-173): dikerjakan setelah PLAN-04a, sebelum PLAN-04b** |
| Ukuran | **M** (perkiraan 1,5–2 minggu; tidak perlu dipecah). Porsi terbesar di portal Admin (W20–W23) yang bisa dikerjakan sebelum token aktif |
| Ketergantungan | **PLAN-04a** (pesanan, O16 GAGAL + `no_show_dispute_until`, riwayat status berposisi, rekam jejak, fungsi `ensure_buyer_may_order` — antarmuka C4-01..C4-03); PLAN-02b (`tbh_selling_session_events` sebagai bukti, 90 hari); PLAN-01 (`tbm_users`, `tbh_audit_logs`, `tbr_notifications`, disk privat foto, parameter `amn.*`, transisi V6 nonaktif pedagang); PLAN-03 E33 (kontak); **token login** — Personal Access Token resmi setelah naik ke Laravel Rust 0.7.0 (KPT-172) — untuk endpoint app |
| Dipakai oleh | PLAN-05 (O2: blokir & batas pembeli baru), PLAN-06 (R1: blokir), PLAN-08 (dashboard pembeli/pedagang bermasalah) |
| Acuan | [USER_REQUIREMENTS.md](USER_REQUIREMENTS.md) v1.4 (UR-AMN-02/03/06..09, UR-ADM-05/07, BR-AMN-03..07, 09, NFR-06/08) · [USER_STORY.md](USER_STORY.md) · [ROADMAP.md](ROADMAP.md) §1.1 (RM-1: PLAN-07 sebelum PLAN-05) · [PLAN-04](PLAN-04-pesanan.md) v1.1 · [PLAN-02](PLAN-02-lapak.md) v1.1 AT2-60/61 · [PLAN-01](PLAN-01-fondasi.md) v1.5 (§5, §6.4, AT-08, AT-11, K-10) · [BP-10](../bpmn/BP-10-laporan-masalah.md) · [SP-01](../bpmn/SP-01-serah-terima.md) · [BP-09](../bpmn/BP-09-admin.md) · [STATUS_FLOW](../bpmn/STATUS_FLOW.md) v1.5 §1 O16, §1.1, §5 · [DECISION_LOG](../update-logs/DECISION_LOG.md) KPT-010, 015, 022, 044, 068, 084, 087, 110, 111, 118, 119, 146, 150, **172, 173, 177, 191–206** · `web/kakilima/openapi/openapi.yaml` 0.5.2 |
| Pelaksana | kl-uiux-expert → kl-api (spec dulu) → kl-db → kl-api → kl-web (portal) / kl-mobile → kl-qa → kl-tech-writer → kl-devops |

**Penomoran (tidak bentrok):** endpoint **E80–E89** (spec 0.5.2 memakai s/d E51b; PLAN-04 E60–E79). Layar HP **H60–H69** (PLAN-04 H40–H59). Portal **W20–W23** (PLAN-04 W16–W17; W18–W19 cadangan). Aturan **AT7-xx**, uji **U7-xx**, deploy **D7-xx**, risiko **RK7-xx**, tugas terjadwal **J7-xx**, data uji **DU7-xx**, keputusan **KP7-xx**.

---

## 0. Ringkasan & ketergantungan (baca dulu)

### 0.1 Isi singkat

Melindungi **kedua pihak** dari pesanan fiktif dan sengketa (KPT-015), dengan keputusan akhir di tangan Admin berdasarkan **bukti yang tercatat otomatis**:

1. **Tanda *Tidak Datang*** dari PLAN-04 (O16) kini bisa **disanggah** pembeli dalam 24 jam ("Saya sudah datang, laporkan"). Tanda yang tidak disanggah (atau sanggahannya ditolak Admin) **dihitung**; 2 tanda dalam 30 hari dari pedagang mana pun → pembeli **diblokir memesan 7 hari** otomatis, diberi tahu alasannya, tetap bisa melihat peta & katalog. Blokir kedua dan seterusnya masuk tinjauan Admin.
2. Pedagang bisa **memblokir pembeli** tertentu dari lapaknya (satu ketukan dari halaman pesanan) dan **melaporkan pembeli** iseng / alamat palsu.
3. Pembeli bisa **Laporkan Masalah** pada pesanan (pedagang tidak datang, dibatalkan sepihak, barang tidak sesuai).
4. Admin menangani laporan di portal (antrian berbadge, bukti: riwayat status + posisi pedagang + titik antar + riwayat sesi + rekam jejak kedua pihak) lalu memutuskan: hapus/tetapkan tanda, peringatan, blokir pembeli, nonaktifkan pedagang, atau tidak ada tindakan. Admin juga bisa membuka blokir dan meninjau **pedagang dengan penyelesaian rendah** (< 70 % dari ≥ 10 pesanan, 30 hari).

**Tidak ada status pesanan baru.** Entitas laporan memakai STATUS_FLOW §5 apa adanya.

### 0.2 Apa yang sudah ada vs yang dibuat plan ini

| Data / fitur | Sudah ada | Dibuat PLAN-07 |
|---|---|---|
| Pesanan GAGAL + `no_show_dispute_until`, riwayat status berposisi, `buyer_record`, `counts_for_completion` | PLAN-04 (C4-01, C4-02) | Status tanda tidak datang (atribut), hitungan, blokir |
| Pemeriksaan "boleh memesan" di O1 | PLAN-04 (C4-03, selalu boleh) | Diisi: blokir global + blokir oleh pedagang |
| Riwayat sesi berposisi 90 hari | PLAN-02b `tbh_selling_session_events` | Ditampilkan sebagai bukti di W21 |
| Parameter `amn.blokir_tidak_datang` (2), `amn.periode_hitung_hari` (30), `amn.lama_blokir_hari` (7), `amn.batas_sanggah_jam` (24), `amn.tinjau_penyelesaian_persen` (70), `amn.tinjau_min_pesanan` (10) | PLAN-01 | Dipakai; **1 parameter baru** `amn.batas_lapor_hari` (KPT-195) → 41 parameter |
| Nonaktifkan pedagang (V6, alasan `BANYAK_LAPORAN`) | PLAN-01 | Dipanggil dari keputusan laporan |
| Disk privat (foto KTP) | PLAN-01 | Foto bukti laporan di folder privat `reports/` |
| Kolom blokir di akun | Tidak (PLAN-01 §5: "ditambahkan PLAN-07") | `tbm_users.order_blocked_until` dkk. |
| Tabel laporan, blokir, peringatan, tinjauan | Tidak | §5 |

### 0.3 Yang bisa dikerjakan sebelum token aktif (KPT-172; pola KPT-150)

Token login datang lewat **upgrade Laravel Rust 0.5.0 → 0.7.0** (Personal Access Token resmi, KPT-172); batas tunggu 11 Jan 2027 dan opsi token buatan sendiri (KPT-119) tidak berlaku lagi. *Catatan penamaan:* "spec 0.7.0" di plan ini adalah versi kontrak `openapi.yaml` (setelah 0.6.0 PLAN-04), **bukan** versi framework Laravel Rust 0.7.0 — kebetulan sama angkanya.

| Bagian | Bisa sekarang? | Catatan |
|---|---|---|
| Keputusan §12 (KP7) | **Selesai** (KPT-191..206) | |
| Mockup H60–H66, W20–W23 | Ya | kl-uiux-expert |
| Spec E80–E87 (spec 0.7.0, setelah 0.6.0 PLAN-04) | Ya | kl-api |
| Migration §5 + seed alasan | Ya | kl-db |
| **Domain** `domain/no_show.rs` (status tanda, hitungan, pemicu blokir, tanda terpakai), `domain/reports.rs` (jenis × status pesanan × batas waktu × keputusan yang sah) + uji unit | **Ya, paling awal** | Tidak bergantung framework |
| **Portal W20–W23 + perubahan W02/W05/W07/W17** | **Ya, seluruhnya** | Sesi cookie Admin; data dari seeder DU7 / `laporan:simulasi` |
| Job J7-01..J7-04 | Ya | |
| Handler E80–E87 + uji fitur | Kode & uji ya, **aktif tidak** | Penyuntikan pengguna khusus `cfg(test)`; tanpa jalan pintas login |
| UI app dengan data palsu | Ya | |
| Dipakai app sungguhan | **Tidak** | Menunggu upgrade Laravel Rust 0.7.0 + E02/E03/E17/E18 (KPT-172) |

### 0.4 Urutan kerja

Urutan menuju **MVP versi 1 = tonggak M3** (KPT-173, [ROADMAP §1.1](ROADMAP.md)): token (upgrade 0.7.0) → endpoint pedagang PLAN-02a/02b + PLAN-03 Tahap B → PLAN-04a → **PLAN-07** → PLAN-04b.

```mermaid
flowchart LR
    P4["PLAN-04a domain & tabel pesanan"] --> DOM["domain/no_show.rs, reports.rs"]
    K["KPT-191..206 (selesai)"] --> SPEC["spec 0.7.0 E80-E87"]
    K --> UX["mockup H60-H66, W20-W23"]
    SPEC --> DB["migration §5"]
    DB --> DOM
    DOM --> WEB["Portal W20-W23 (sebelum token)"]
    DOM --> JOB["J7-01..04"]
    UX --> MOB["UI app data palsu"]
    TOK["Token (Laravel Rust 0.7.0, KPT-172)"] --> API["Aktifkan E80-E87 + C4-03"]
    MOB --> API
    WEB --> P4B["PLAN-04b"]
    API --> P4B
    P4B --> M3(("M3 = MVP versi 1"))
```

---

## 1. Latar & referensi

COD tanpa DP (KPT-002) berarti pedagang menanggung risiko pembeli yang tidak datang, dan pembeli menanggung risiko pedagang yang membatalkan sepihak. ROADMAP RM-1 menempatkan plan ini sebelum Open PO karena (1) O16 PLAN-04 sudah menjanjikan sanggah & hitungan, (2) pemeriksaan blokir adalah syarat O1/O2/R1, (3) Open PO lebih rawan fiktif.

| Kode | Isi | Bagian |
|---|---|---|
| UR-AMN-02 | Blokir otomatis pembeli yang sering tidak datang, diberi tahu alasannya | AT7-01..12, J7-01 |
| UR-AMN-03 | Pedagang memblokir pembeli (1 ketukan dari pesanan) | AT7-20..26, E84–E86 |
| UR-AMN-06 | Laporkan Masalah | AT7-30..39, E80 |
| UR-AMN-07 | Sanggah *Tidak Datang* dalam batas waktu | AT7-05..08, E80 |
| UR-AMN-08 (S) | Pedagang melaporkan pembeli | AT7-31, E83 |
| UR-AMN-09, UR-ADM-07 (tangani laporan) | Penanganan Admin | AT7-40..49, W20/W21 |
| UR-ADM-05 (buka blokir) | Admin membuka/membuat blokir | AT7-12, W22 |
| BR-AMN-03..07, 09 | | §3 |
| NFR-06, NFR-08 | Privasi bukti, audit | AT7-60..64 |
| BP-10, SP-01 (sanggah), BP-09 T3/T4 | | §4 |

---

## 2. Ruang lingkup

### 2.1 Masuk lingkup

| # | Item |
|---|---|
| L1 | Status tanda tidak datang per pesanan GAGAL (masa sanggah → disanggah → berlaku / dihapus) sebagai **atribut**, bukan status pesanan |
| L2 | Hitung tanda & blokir otomatis global (BR-AMN-03), notifikasi alasan + tanggal berakhir, banner di app Pembeli |
| L3 | Blokir kedua dan seterusnya → antrian tinjauan Admin |
| L4 | Sanggah "Saya sudah datang, laporkan" dari notifikasi & detail pesanan |
| L5 | Laporkan Masalah (pembeli) dan Laporkan pembeli (pedagang) dengan keterangan + foto opsional; bukti otomatis dilampirkan |
| L6 | Blokir pembeli oleh pedagang + daftar & buka blokir di app Pedagang |
| L7 | Portal: antrian laporan (badge), detail + bukti + keputusan, daftar blokir (buka, blokir manual, tinjau blokir berulang), tinjauan pedagang penyelesaian rendah |
| L8 | Peringatan Admin ke pembeli/pedagang (notifikasi + catatan) |
| L9 | Rekam jejak pembeli memakai tanda berlaku sebenarnya (C4-02); pembeli melihat catatan tidak datang miliknya |
| L10 | Pemeriksaan blokir untuk O1 (PLAN-04), E33 kontak (PLAN-03), dan disiapkan untuk O2/R1 |

### 2.2 Di luar lingkup

| Item | Plan |
|---|---|
| Batas Open PO pembeli baru (BR-AMN-02, UR-AMN-04) | PLAN-05 (memakai fungsi C4-03 yang sama) |
| Blokir otomatis pedagang | Tidak pernah (BR-AMN-03: pedagang dilindungi tinjauan Admin) |
| Chat / mediasi dalam app | Tidak (KPT-008); Admin menghubungi lewat WhatsApp |
| Pengembalian uang | Tidak relevan (COD) |
| Verifikasi identitas pembeli (KTP) | Tidak di rilis 1 |
| Play Integrity / deteksi akun ganda | Kandidat rilis 2 (ROADMAP §3) |
| Laporan & grafik pembeli/pedagang bermasalah | PLAN-08 (PLAN-07 hanya antrian kerja) |
| Jenis laporan "Lainnya" | Setelah pilot (KPT-196) |

---

## 3. Aturan bisnis yang berlaku

### 3.1 Aturan dari USER_REQUIREMENTS & keputusan sebelumnya

| ID | Ringkas | Penerapan |
|---|---|---|
| BR-AMN-03, KPT-015 (R18) | Hanya pembeli; tanda dari semua pedagang; hanya yang lewat masa sanggah / sanggah ditolak; 2 dalam 30 hari → blokir 7 hari ke semua pedagang; tetap lihat peta; pesanan aktif tetap berjalan; blokir ke-2+ ditinjau; Admin bisa buka lebih awal; pedagang tidak diblokir otomatis | AT7-01..12 |
| BR-AMN-04 | Diblokir pedagang → tidak bisa pesan / Open PO / request ke pedagang itu | AT7-20..26 |
| BR-AMN-05 | Sanggah 24 jam; selama disanggah tidak dihitung | AT7-05..08 |
| BR-AMN-06/07 | Penyelesaian; tinjauan < 70 % dari ≥ 10 (30 hari) | AT7-50..53; definisi dari PLAN-04 AT4-63 |
| BR-AMN-09, NFR-08 | Bukti waktu, pelaku, posisi | AT7-42 |
| STATUS_FLOW §5 | Laporan DIBUKA → DITANGANI → SELESAI_DITANGANI; 5 jenis + keputusan per jenis | AT7-30, AT7-45 |
| PLAN-01 §5 | `users.order_blocked_until` ditambahkan PLAN-07 | §5.2 |
| PLAN-01 K-10 / KPT-068, 110 | Pemberitahuan Admin lewat badge + dashboard, tanpa email/push | AT7-41 |
| KPT-084 | Foto privat, URL bertanda tangan untuk Admin, akses dicatat | AT7-62 |
| KPT-146 | Riwayat sesi 90 hari | AT7-63 |
| PLAN-03 §7 E33 catatan | Kontak untuk pembeli yang diblokir pedagang — diputuskan KPT-194 | AT7-24 |
| PLAN-04 AT4-63 | GAGAL tidak dihitung ke penyelesaian kecuali tanda dihapus Admin | AT7-46 |

### 3.2 Tanda *Tidak Datang* & blokir otomatis

| ID | Aturan |
|---|---|
| AT7-01 | **Tanda** = satu pesanan GAGAL (O16, pelaku pedagang). Keadaan tanda (`no_show_state`, **atribut pesanan, bukan status** — §4.2): `MASA_SANGGAH` (sejak O16 sampai `no_show_dispute_until`) → `BERLAKU` (masa sanggah lewat tanpa sanggah) / `DISANGGAH` (ada laporan `SANGGAH_TIDAK_DATANG` belum diputuskan) → `BERLAKU` (Admin *tetapkan*) / `DIHAPUS` (Admin *hapus*) |
| AT7-02 | **Hanya tanda `BERLAKU` yang dihitung** untuk blokir dan rekam jejak (BR-AMN-03/05). Waktu tanda = waktu O16 (`finished_at`), bukan waktu menjadi berlaku |
| AT7-03 | **Pemicu blokir** dievaluasi setiap kali sebuah tanda menjadi `BERLAKU` (J7-01 untuk masa sanggah lewat; seketika saat keputusan Admin): hitung tanda `BERLAKU` **yang belum terpakai** (AT7-04) milik pembeli dengan waktu tanda ≥ `now − amn.periode_hitung_hari`. ≥ `amn.blokir_tidak_datang` → blokir otomatis. `amn.blokir_tidak_datang = 0` → blokir otomatis mati (PLAN-01) |
| AT7-04 | **Tanda terpakai (KPT-191):** tanda yang sudah memicu satu blokir ditandai `consumed_by_block_id` dan tidak dihitung lagi, sehingga setelah blokir berakhir satu tanda baru tidak langsung memblokir ulang karena tanda lama yang masih di jendela 30 hari |
| AT7-05 | **Sanggah** hanya oleh pembeli pesanan itu, pesanan GAGAL, `now < no_show_dispute_until` (`amn.batas_sanggah_jam` dari O16, disimpan PLAN-04), satu kali per pesanan. Lewat batas → tombol hilang; E80 → 409 `BATAS_LAPOR_LEWAT` |
| AT7-06 | Membuat sanggah mengubah tanda ke `DISANGGAH` **seketika** dan menahannya dari hitungan sampai diputuskan, walau masa sanggah sudah lewat (BR-AMN-05). Tidak ada batas waktu Admin yang mengaktifkan tanda otomatis (KPT-200) |
| AT7-07 | **Keputusan sanggah** (STATUS_FLOW §5): `HAPUS_TANDA` → tanda `DIHAPUS`; pesanan menjadi kegagalan pedagang untuk tingkat penyelesaian (`counts_for_completion = true`, AT4-63b) + hitung ulang kolom penyelesaian; bila pembeli sedang diblokir karena tanda itu → AT7-11. `TETAPKAN_TANDA` → tanda `BERLAKU` sejak keputusan (waktu tanda tetap waktu O16) + evaluasi AT7-03 |
| AT7-08 | Pesanan GAGAL milik pembeli yang sudah diblokir **tetap bisa disanggah** (membela diri saat sedang diblokir) |
| AT7-09 | **Blokir otomatis:** `order_blocked_until = now + amn.lama_blokir_hari`, sumber `OTOMATIS`, baris `tbr_buyer_blocks` dengan daftar tanda pemicu. Nilai parameter dibaca saat blokir dibuat dan disimpan (AT-10). Bila pembeli sudah diblokir (sampai tanggal lebih jauh), tidak diperpendek; blokir baru dicatat dan berakhir paling akhir di antara keduanya |
| AT7-10 | **Efek blokir global:** O1 (PLAN-04), O2 (PLAN-05), R1 (PLAN-06) ditolak 403 `PEMBELI_DIBLOKIR` "Anda belum bisa memesan sampai {tanggal jam zona HP}. Alasan: 2 kali tidak datang mengambil pesanan dalam 30 hari." (alasan Admin bila manual). Peta, Detail Lapak, katalog, kontak (E33), kotak notifikasi, **pesanan aktif**, pembatalan pesanan sendiri, sanggah, dan Laporkan Masalah **tetap bisa** (BR-AMN-03). E60 pratinjau melapor `blocking_reason: DIBLOKIR` agar app menampilkan alasan sebelum pembeli mengisi alamat |
| AT7-11 | **Berakhir / dibuka:** blokir berakhir sendiri saat `order_blocked_until` lewat (dibaca saat permintaan, J7-02 hanya merapikan kolom & mengirim notifikasi "Anda sudah bisa memesan lagi"). Admin **Buka blokir** (alasan wajib) → berakhir seketika + notifikasi. Bila tanda pemicu dihapus (AT7-07) sehingga jumlah tanda pemicu yang tersisa < ambang → blokir otomatis itu dibuka sistem (audit "tanda dihapus") |
| AT7-12 | **Blokir kedua dan seterusnya (KPT-192):** blokir otomatis yang dibuat saat pembeli pernah punya blokir sebelumnya (kapan pun, sumber apa pun) ditandai `needs_review` dan masuk W22 "Perlu ditinjau". Blokir tetap berlaku selama menunggu; Admin memilih **Setuju** (tetap), **Perpanjang** (30 hari / sampai dibuka), atau **Buka blokir** |
| AT7-13 | **Blokir manual Admin (KPT-199):** dari W07 atau keputusan laporan `BLOKIR_PEMBELI`: alasan grup `BLOKIR_PEMBELI` + lama **7 hari / 30 hari / sampai dibuka** + catatan internal. Sumber `ADMIN` |
| AT7-14 | **Rekam jejak (C4-02):** "{m}× tidak datang" = tanda `BERLAKU` dalam 30 hari (termasuk yang terpakai); "Sedang diblokir" **tidak** ditampilkan ke pedagang (pembeli yang diblokir memang tidak bisa memesan) |
| AT7-15 | **Transparansi ke pembeli (KPT-204):** Akun → "Catatan pesanan saya": jumlah tanda berlaku 30 hari, tanggal masing-masing hangus dari hitungan, tanda dalam masa sanggah (dengan tombol sanggah), status blokir + tanggal berakhir |

### 3.3 Blokir pembeli oleh pedagang

| ID | Aturan |
|---|---|
| AT7-20 | **Dari mana:** tombol **Blokir pembeli ini** di detail pesanan pedagang (H54) untuk pesanan apa pun milik pembeli itu (termasuk yang sudah final), dan dari lembar Tolak (H52) sebagai pilihan "Tolak & blokir pembeli ini". Satu dialog konfirmasi: "Blokir {nama}? Ia tidak bisa memesan lagi di lapak Anda." [Batal] [Blokir] |
| AT7-21 | Pesanan MENUNGGU saat memblokir dari H54 → dialog menanyakan "Tolak juga pesanan ini?" (default Ya, alasan `LAINNYA`). Pesanan aktif lain tetap berjalan (pedagang membatalkannya sendiri bila perlu, O12) |
| AT7-22 | **Identitas:** blokir berdasar akun pembeli (`user_id`), bukan nomor yang terlihat; pedagang tidak pernah melihat nomor setelah pesanan final (AT4-62) |
| AT7-23 | **Efek:** O1/O2/R1 ke lapak itu ditolak **403 `TIDAK_BISA_PESAN_DI_LAPAK_INI`** dengan pesan netral "Lapak ini sedang tidak menerima pesanan dari Anda." — pembeli **tidak diberi tahu** kata "diblokir" dan tidak mendapat notifikasi (KPT-193). E60 melapor `blocking_reason: TIDAK_BISA_DI_LAPAK_INI`. Detail Lapak & katalog tetap terlihat (respons publik identik untuk semua, AT3-16) |
| AT7-24 | **Kontak (KPT-194):** E33 untuk pembeli yang diblokir pedagang itu → 403 `KONTAK_TIDAK_TERSEDIA` (pesan sama dengan `show_contact = false`, tidak membocorkan blokir). Kontak di pesanan aktif tetap ada (AT4-62) |
| AT7-25 | **Buka blokir oleh pedagang (KPT-203):** Akun → "Pembeli yang saya blokir" (nama, tanggal, dari pesanan {kode}) → Buka blokir. Maks. 500 blokir aktif per lapak (konfigurasi teknis) |
| AT7-26 | Admin melihat jumlah lapak yang memblokir seorang pembeli di W07 (sinyal, tanpa efek otomatis). Blokir oleh pedagang tidak menghitung ke blokir global |

### 3.4 Laporan masalah

| ID | Aturan |
|---|---|
| AT7-30 | **Jenis, pelapor, dan pesanan yang boleh dilaporkan** (STATUS_FLOW §5; batas `amn.batas_lapor_hari` = 7 hari sejak pesanan final/aktif terakhir berubah, KPT-195; tetap **5 jenis** tanpa "Lainnya", KPT-196): |

| Jenis | Pelapor | Status pesanan yang boleh | Batas waktu | Keterangan |
|---|---|---|---|---|
| `SANGGAH_TIDAK_DATANG` | Pembeli | GAGAL | `amn.batas_sanggah_jam` sejak O16 | Keterangan opsional ("Saya sudah di depan gerobak jam 16.20"); foto opsional |
| `PEDAGANG_TIDAK_DATANG` | Pembeli | DIPROSES ≥ 30 mnt, SIAP_DIAMBIL, SEDANG_DIANTAR ≥ 30 mnt, GAGAL, DIBATALKAN (O12) | selama aktif + `amn.batas_lapor_hari` setelah final | "Pedagang tidak ada di tempat / tidak datang mengantar" |
| `DIBATALKAN_SEPIHAK` | Pembeli | DIBATALKAN oleh pedagang (O12) | `amn.batas_lapor_hari` | |
| `BARANG_TIDAK_SESUAI` | Pembeli | SELESAI | `amn.batas_lapor_hari` | Keterangan **wajib** (10–500 huruf) |
| `PEMBELI_ISENG` | Pedagang | DITOLAK, DIBATALKAN, GAGAL, SELESAI, KEDALUWARSA | `amn.batas_lapor_hari` | Pilihan cepat: "Alamat palsu", "Tidak bisa dihubungi", "Pesan iseng berulang", "Lainnya" (grup `LAPOR_PEMBELI`) |

| ID | Aturan |
|---|---|
| AT7-31 | **Isi laporan:** jenis (satu ketukan), keterangan opsional ≤ 500 huruf (wajib untuk `BARANG_TIDAK_SESUAI`), foto opsional **maks. 3** (JPG/PNG/WEBP ≤ 5 MB, EXIF dibuang, disimpan **privat**, KPT-197). Tidak boleh memuat kontak lawan secara otomatis |
| AT7-32 | **Satu laporan per jenis per pesanan per pelapor**; diulang → 200 laporan yang sama (idempoten). Maks. **5 laporan terbuka** per pelapor (konfigurasi teknis) → 429 `TERLALU_BANYAK_LAPORAN` "Anda masih punya 5 laporan yang sedang ditinjau." |
| AT7-33 | **Bukti otomatis** (BR-AMN-09) disalin ke laporan saat dibuat (`evidence` jsonb): riwayat status pesanan (waktu, pelaku, alasan, posisi pedagang + jarak ke titik antar / tempat), titik antar & `delivery_distance_m`, posisi lapak saat dipesan, event sesi pedagang pada rentang pesanan (`tbh_selling_session_events`, PLAN-02 AT2-60), rekam jejak kedua pihak saat itu. Salinan mencegah bukti hilang oleh retensi 90 hari |
| AT7-34 | **Tenggat data pribadi ditahan:** selama pesanan punya laporan belum SELESAI_DITANGANI, J4-04 (PLAN-04) dan J2-03 (PLAN-02) tidak menghapus data pesanan/sesi terkait (C4-01) |
| AT7-35 | Pelapor melihat laporannya sendiri (status berlabel STATUS_FLOW §6 + pesan hasil); **terlapor tidak melihat isi laporan** maupun foto |
| AT7-36 | Laporan tidak mengubah status pesanan mana pun |
| AT7-37 | Laporan `SANGGAH_TIDAK_DATANG` juga terbuka dari tombol aksi notifikasi `PESANAN_TIDAK_DATANG` ("Saya sudah datang, laporkan", UR-AMN-07) |
| AT7-38 | Laporan atas pesanan yang lawan transaksinya sudah dinonaktifkan tetap boleh |
| AT7-39 | Pedagang yang membuat `PEMBELI_ISENG` boleh sekaligus memblokir (centang "Blokir juga pembeli ini", default mati) |

### 3.5 Penanganan oleh Admin

| ID | Aturan |
|---|---|
| AT7-40 | **Status laporan** (STATUS_FLOW §5): DIBUKA saat dibuat → DITANGANI saat Admin menekan **Saya tangani** (mencatat Admin penangan; Admin lain melihat "Ditangani {nama}", boleh mengambil alih dengan konfirmasi) → SELESAI_DITANGANI saat keputusan disimpan. DIBUKA → SELESAI_DITANGANI langsung juga sah. Tidak ada transisi kembali (koreksi: AT7-48) |
| AT7-41 | **Pemberitahuan Admin:** badge angka laporan DIBUKA di menu **Laporan** + kartu dashboard "Laporan terbuka" + "Perlu ditinjau" (blokir berulang, pedagang rendah) — tanpa push/email (K-10) |
| AT7-42 | **Urutan antrian W20:** `SANGGAH_TIDAK_DATANG` dulu (pembeli bisa sedang diblokir karenanya), lalu terlama. Target penanganan **2 × 24 jam** ditampilkan ke pelapor ("Admin akan meninjau dalam 2 hari kerja") dan di W20 (umur laporan, merah bila lewat) (KPT-200) |
| AT7-43 | **Bukti di W21:** linimasa riwayat status dengan posisi di peta (titik antar, posisi pedagang di setiap transisi, tempat mangkal), jarak otomatis ("Pedagang menekan Tidak Ditemui 35 m dari titik antar"), event sesi pedagang di rentang pesanan, foto, rekam jejak kedua pihak (pesanan selesai, tanda, blokir, peringatan, laporan sebelumnya), tombol WhatsApp ke pelapor/terlapor (wa.me, dicatat audit) |
| AT7-44 | **Satu keputusan per laporan** dari daftar yang sah per jenis + **catatan internal** (wajib, hanya Admin) + **pesan untuk pelapor** (template yang bisa diubah, ≤ 300 huruf) |
| AT7-45 | **Keputusan sah per jenis** (STATUS_FLOW §5): |

| Jenis | Keputusan | Efek |
|---|---|---|
| `SANGGAH_TIDAK_DATANG` | `HAPUS_TANDA` / `TETAPKAN_TANDA` | AT7-07 |
| `PEDAGANG_TIDAK_DATANG` | `PERINGATAN_PEDAGANG` / `NONAKTIFKAN_PEDAGANG` / `TIDAK_ADA_TINDAKAN` | Peringatan AT7-47; nonaktif = V6 alasan `BANYAK_LAPORAN` (sesi dihentikan, PLAN-02 AT2-36) |
| `DIBATALKAN_SEPIHAK` | `PERINGATAN_PEDAGANG` / `TIDAK_ADA_TINDAKAN` | |
| `BARANG_TIDAK_SESUAI` | `PERINGATAN_PEDAGANG` / `TIDAK_ADA_TINDAKAN` | |
| `PEMBELI_ISENG` | `PERINGATAN_PEMBELI` / `BLOKIR_PEMBELI` / `TIDAK_ADA_TINDAKAN` | Blokir = AT7-13 |

| ID | Aturan |
|---|---|
| AT7-46 | **Tingkat penyelesaian & laporan:** keputusan atas `PEDAGANG_TIDAK_DATANG` / `DIBATALKAN_SEPIHAK` tidak mengubah hitungan (pembatalan sudah dihitung AT4-63); hanya `HAPUS_TANDA` yang mengubah GAGAL menjadi kegagalan pedagang |
| AT7-47 | **Peringatan (KPT-202):** notifikasi `PERINGATAN_ADMIN` ke pengguna (app sesuai peran: pedagang → MERCHANT, pembeli → CUSTOMER) dengan teks dari Admin + baris `tbh_user_warnings`. Terlihat di rekam jejak versi Admin saja; tidak memicu blokir otomatis |
| AT7-48 | **Keputusan final** dan tercatat `tbh_audit_logs` (`report.decide`). Koreksi dilakukan lewat tindakan langsung yang tersedia (Buka blokir W22, aktifkan pedagang V7), bukan mengubah laporan |
| AT7-49 | **Pemberitahuan hasil (KPT-198):** pelapor **selalu** mendapat `LAPORAN_SELESAI` berisi pesan hasil. Terlapor hanya diberi tahu bila ada tindakan terhadapnya (peringatan / blokir / nonaktif — notifikasi tindakannya sendiri); untuk `HAPUS_TANDA` pedagang tidak diberi tahu, pembeli diberi tahu lewat `LAPORAN_SELESAI` |

### 3.6 Tinjauan pedagang penyelesaian rendah (BR-AMN-07)

| ID | Aturan |
|---|---|
| AT7-50 | J7-03 harian menandai lapak dengan penyebut 30 hari ≥ `amn.tinjau_min_pesanan` dan persen < `amn.tinjau_penyelesaian_persen` (definisi AT4-63) → baris `tbr_seller_reviews` status `PERLU_DITINJAU` (bila belum ada yang terbuka) |
| AT7-51 | W23 menampilkan daftar: lapak, persen, penyebut, rincian (dibatalkan pedagang per alasan, GAGAL yang tandanya dihapus), laporan terkait 30 hari; aksi: WhatsApp pedagang, **Beri peringatan**, **Nonaktifkan** (V6), **Tandai sudah ditinjau** (catatan wajib) |
| AT7-52 | Lapak yang sudah ditinjau tidak muncul lagi selama **30 hari** kecuali persennya turun ≥ 10 poin dari saat ditinjau (konfigurasi teknis) |
| AT7-53 | Tidak ada tindakan otomatis terhadap pedagang (KPT-201, PR-05) |

### 3.7 Privasi, audit, retensi

| ID | Aturan |
|---|---|
| AT7-60 | Semua aksi Admin (tangani, putuskan, buka/buat blokir, peringatan, tinjau) → `tbh_audit_logs` dengan Admin, waktu, nilai lama/baru |
| AT7-61 | Pembukaan W21 dicatat (`report.view`) karena memuat data pribadi & posisi |
| AT7-62 | Foto laporan di disk **privat** `reports/` (tidak pernah salinan publik, pola foto KTP KPT-084): URL bertanda tangan berumur pendek hanya untuk Admin, setiap akses dicatat |
| AT7-63 | **Retensi (KPT-205):** laporan & keputusan disimpan **1 tahun** setelah SELESAI_DITANGANI lalu `evidence` dan foto dihapus (baris ringkas jenis/keputusan/tanggal tetap untuk rekam jejak); `tbr_buyer_blocks` & `tbh_user_warnings` 1 tahun setelah berakhir |
| AT7-64 | Endpoint laporan tidak pernah mengembalikan nomor HP, posisi, atau `evidence` ke app |

### 3.8 Angka yang dipakai

| Parameter | Nilai awal | Dipakai |
|---|---|---|
| `amn.blokir_tidak_datang` | 2 (0 = mati) | AT7-03 |
| `amn.periode_hitung_hari` | 30 | AT7-03, AT7-14 |
| `amn.lama_blokir_hari` | 7 | AT7-09, AT7-13 |
| `amn.batas_sanggah_jam` | 24 | AT7-05 (disimpan PLAN-04 saat O16) |
| `amn.tinjau_penyelesaian_persen` / `amn.tinjau_min_pesanan` | 70 / 10 | AT7-50 |
| **`amn.batas_lapor_hari`** *(baru, KPT-195 — parameter ke-41)* | 7 (1–30, step 1) | AT7-30 |

Dengan KPT-180 (`pesanan.tanya_selesai_menit`) dan KPT-195, total parameter menjadi **41**. Konfigurasi teknis (`.env`): maks. 5 laporan terbuka, 3 foto, 500 blokir per lapak, jeda tinjau ulang 30 hari / 10 poin, target penanganan 48 jam (teks), retensi 1 tahun.

---

## 4. Alur proses & status

### 4.1 Status — tidak ada status baru

- **Pesanan:** tidak berubah. O16 (GAGAL) tetap; PLAN-07 hanya membaca & menambah atribut tanda.
- **Laporan masalah:** STATUS_FLOW §5 (`DIBUKA` / `DITANGANI` / `SELESAI_DITANGANI`) apa adanya; lima jenis dan keputusan per jenis sesuai tabel §5.

```mermaid
stateDiagram-v2
    [*] --> DIBUKA : Pembeli / pedagang melapor (E80 / E83)
    DIBUKA --> DITANGANI : Admin "Saya tangani"
    DITANGANI --> SELESAI_DITANGANI : Admin memutuskan
    DIBUKA --> SELESAI_DITANGANI : Admin langsung memutuskan
    SELESAI_DITANGANI --> [*]
```

### 4.2 Atribut baru yang menyentuh STATUS_FLOW — **diputuskan, diterapkan di STATUS_FLOW v1.5 §1.1**

`no_show_state` pada pesanan GAGAL **bukan status pesanan** (pesanan tetap GAGAL), sama seperti mode jualan di STATUS_FLOW §3.1. Karena berperilaku seperti mesin keadaan dan memengaruhi blokir, ia dicatat di [STATUS_FLOW v1.5 §1.1](../bpmn/STATUS_FLOW.md) **"Tanda tidak datang (atribut, bukan status)"** (KPT-206), termasuk aturan tanda terpakai (KPT-191). Sumber acuan transisi N1–N5 adalah STATUS_FLOW; tabel di bawah salinannya.

```mermaid
stateDiagram-v2
    [*] --> MASA_SANGGAH : O16 GAGAL
    MASA_SANGGAH --> DISANGGAH : Pembeli sanggah (sebelum batas)
    MASA_SANGGAH --> BERLAKU : Masa sanggah lewat (J7-01)
    DISANGGAH --> BERLAKU : Admin TETAPKAN_TANDA
    DISANGGAH --> DIHAPUS : Admin HAPUS_TANDA
    BERLAKU --> [*]
    DIHAPUS --> [*]
```

| # | Dari | Ke | Pelaku | Efek |
|---|---|---|---|---|
| N1 | — | MASA_SANGGAH | Pedagang (O16) | `no_show_dispute_until` (PLAN-04) |
| N2 | MASA_SANGGAH | DISANGGAH | Pembeli | Laporan `SANGGAH_TIDAK_DATANG` DIBUKA |
| N3 | MASA_SANGGAH | BERLAKU | Sistem | Evaluasi blokir AT7-03 |
| N4 | DISANGGAH | BERLAKU | Admin | Evaluasi blokir AT7-03 |
| N5 | DISANGGAH | DIHAPUS | Admin | `counts_for_completion = true`; buka blokir bila perlu (AT7-11) |

Label (STATUS_FLOW v1.5 §6, hanya tampil ke pembeli sendiri & Admin): MASA_SANGGAH "Bisa dilaporkan sampai {jam}" kuning · DISANGGAH "Sedang ditinjau" biru · BERLAKU "Tercatat tidak datang" merah · DIHAPUS "Catatan dihapus" abu-abu.

Status blokir pembeli tetap **atribut akun** (`tbm_users.order_blocked_until`, STATUS_FLOW §5 kalimat terakhir), bukan status.

### 4.3 Sanggah & blokir otomatis

```mermaid
sequenceDiagram
    participant D as App Pedagang
    participant S as API
    participant J as Scheduler
    participant P as App Pembeli
    participant A as Portal Admin
    D->>S: E73 NO_SHOW (+ posisi)
    S->>P: push PESANAN_TIDAK_DATANG [Saya sudah datang, laporkan]
    alt Pembeli menyanggah < 24 jam
        P->>S: E80 SANGGAH_TIDAK_DATANG (+ keterangan/foto)
        S->>S: tanda DISANGGAH, bukti disalin
        S-->>A: badge Laporan +1
        A->>S: HAPUS_TANDA / TETAPKAN_TANDA
        S->>P: LAPORAN_SELESAI
    else Tidak menyanggah
        J->>S: J7-01 masa sanggah lewat → BERLAKU
    end
    S->>S: hitung tanda BERLAKU belum terpakai 30 hari
    opt ≥ amn.blokir_tidak_datang
        S->>S: blokir 7 hari, tanda terpakai, needs_review bila blokir ke-2+
        S->>P: push PEMBELI_DIBLOKIR (alasan + tanggal)
    end
```

### 4.4 BPMN

BP-10 tetap berlaku. Catatan keputusan **sudah ditambahkan (2027-01-02)**: ke [BP-10](../bpmn/BP-10-laporan-masalah.md) — DITANGANI lewat "Saya tangani" (AT7-40), terlapor hanya diberi tahu bila ada tindakan (KPT-198), tanda terpakai (KPT-191), blokir ke-2 ditinjau (KPT-192), target 2 × 24 jam tanpa tanda aktif otomatis (KPT-200), batas lapor 7 hari & 5 jenis (KPT-195/196), foto privat (KPT-197); ke [SP-01](../bpmn/SP-01-serah-terima.md) — sanggah lewat tombol notifikasi (AT7-37), keadaan tanda §1.1 (KPT-206); ke [BP-09](../bpmn/BP-09-admin.md) — W20–W23, blokir langsung dari W07 (KPT-199), tinjauan pedagang manual (KPT-201).

---

## 5. Model data (usulan untuk kl-db)

Tipe mengikuti PLAN-01 §5.0 / KPT-052. Tanpa superuser.

### 5.1 Tabel baru

**`tbr_order_reports`**

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| code | varchar(12) unik | mis. `LP-4K9M2Q` |
| order_id | bigint FK `tbr_orders` | |
| report_type | varchar(30) | CHECK 5 jenis STATUS_FLOW §5 |
| reporter_role | varchar(10) | CHECK `PEMBELI`,`PEDAGANG` |
| reporter_user_id | bigint FK `tbm_users` | |
| reported_user_id | bigint FK `tbm_users` | pemilik lapak / pembeli |
| reason_code | varchar(40) null | grup `LAPOR_PEMBELI` (untuk `PEMBELI_ISENG`) |
| note | varchar(500) null | |
| status | varchar(20) | CHECK `DIBUKA`,`DITANGANI`,`SELESAI_DITANGANI` |
| evidence | jsonb | AT7-33 |
| handled_by_admin_id | bigint null FK `tbm_admins` | |
| handling_started_at | timestamptz null | |
| decision_code | varchar(30) null | CHECK `HAPUS_TANDA`,`TETAPKAN_TANDA`,`PERINGATAN_PEDAGANG`,`PERINGATAN_PEMBELI`,`NONAKTIFKAN_PEDAGANG`,`BLOKIR_PEMBELI`,`TIDAK_ADA_TINDAKAN` + CHECK kecocokan jenis (atau di service) |
| decision_note | varchar(500) null | internal Admin |
| message_to_reporter | varchar(300) null | |
| decided_by_admin_id, decided_at | bigint null, timestamptz null | |
| created_at, updated_at | timestamptz | |

Index: unik `(order_id, reporter_user_id, report_type)`; parsial `(status, created_at) WHERE status <> 'SELESAI_DITANGANI'` (W20, badge); `(reported_user_id, created_at)`; `(reporter_user_id, status)` (AT7-32).

**`tbr_order_report_photos`**: `id`, `report_id` FK, `path` (disk privat `reports/`), `created_at`. Maks. 3 (service).

**`tbr_buyer_blocks`** — riwayat blokir global

| Kolom | Tipe | Catatan |
|---|---|---|
| id | bigint PK | |
| user_id | bigint FK `tbm_users` | |
| source | varchar(10) | CHECK `OTOMATIS`,`ADMIN` |
| reason_code | varchar(40) | `TIDAK_DATANG_BERULANG` (otomatis) / grup `BLOKIR_PEMBELI` |
| note | varchar(500) null | internal |
| report_id | bigint null FK | bila dari keputusan laporan |
| starts_at | timestamptz | |
| ends_at | timestamptz null | null = sampai dibuka |
| needs_review | boolean default false | AT7-12 |
| reviewed_at, reviewed_by_admin_id, review_outcome | timestamptz null, bigint null, varchar(20) null | `SETUJU`,`PERPANJANG`,`DIBUKA` |
| lifted_at, lifted_by_type, lifted_by_id, lift_reason | timestamptz null, varchar(10) null, bigint null, varchar(255) null | `ADMIN` / `SISTEM` (tanda dihapus) |
| created_by_admin_id | bigint null | |
| created_at | timestamptz | |

Index: `(user_id, starts_at)`; parsial `(needs_review) WHERE needs_review AND reviewed_at IS NULL`.

**`tbr_seller_buyer_blocks`** — blokir oleh pedagang: `id`, `seller_profile_id` FK, `buyer_user_id` FK, `source_order_id` bigint null FK, `created_at`, `removed_at` timestamptz null. Unik parsial `(seller_profile_id, buyer_user_id) WHERE removed_at IS NULL`; index `(buyer_user_id) WHERE removed_at IS NULL`.

**`tbh_user_warnings`**: `id`, `user_id` FK, `role` (`PEMBELI`/`PEDAGANG`), `report_id` null, `seller_review_id` null, `admin_id`, `message` varchar(300), `created_at`. Append-only.

**`tbr_seller_reviews`** — antrian tinjauan BR-AMN-07: `id`, `seller_profile_id`, `flagged_at`, `window_final`, `window_done`, `percent` smallint, `status` varchar(20) CHECK `PERLU_DITINJAU`,`SUDAH_DITINJAU` *(keadaan antrian kerja Admin, bukan status bisnis STATUS_FLOW)*, `reviewed_by_admin_id`, `reviewed_at`, `outcome` (`TIDAK_ADA_TINDAKAN`,`PERINGATAN`,`NONAKTIF`), `note`. Unik parsial `(seller_profile_id) WHERE status = 'PERLU_DITINJAU'`.

### 5.2 Kolom baru di tabel yang ada

| Tabel | Kolom | Catatan |
|---|---|---|
| `tbm_users` | `order_blocked_until` timestamptz null, `order_block_source` varchar(10) null CHECK (`OTOMATIS`,`ADMIN`), `current_block_id` bigint null FK `tbr_buyer_blocks` | Denormalisasi untuk pemeriksaan O1 cepat (PLAN-01 §5); `ends_at` null ⇒ `order_blocked_until = 'infinity'` |
| `tbr_orders` | `no_show_state` varchar(15) null CHECK (`MASA_SANGGAH`,`DISANGGAH`,`BERLAKU`,`DIHAPUS`), `no_show_effective_at` timestamptz null, `no_show_consumed_by_block_id` bigint null FK, `has_open_report` boolean default false | §4.2; `has_open_report` menahan J4-04 (AT7-34). Index parsial `(buyer_user_id, finished_at) WHERE no_show_state = 'BERLAKU'`; parsial `(no_show_dispute_until) WHERE no_show_state = 'MASA_SANGGAH'` (J7-01) |

### 5.3 Data master

Seed `tbm_reason_options` (label awal; dapat dikoreksi kl-uiux tanpa keputusan pemilik):
- `LAPOR_PEMBELI` (pedagang, `PEMBELI_ISENG`): `ALAMAT_PALSU` "Alamat palsu / tidak ada", `TIDAK_BISA_DIHUBUNGI` "Tidak bisa dihubungi", `PESAN_ISENG` "Pesan iseng berulang", `LAINNYA` "Lainnya".
- `BLOKIR_PEMBELI` (Admin): `TIDAK_DATANG_BERULANG` "Sering tidak datang", `PESANAN_ISENG` "Pesanan iseng", `PENIPUAN` "Terindikasi penipuan", `LAINNYA` "Lainnya (lihat catatan)".
- `BUKA_BLOKIR` (Admin): `SANGGAH_DITERIMA` "Sanggahan diterima", `KESALAHAN_PEDAGANG` "Kesalahan pedagang", `PERTIMBANGAN_ADMIN` "Pertimbangan Admin", `LAINNYA`.

Parameter baru (KPT-195): `amn.batas_lapor_hari` INT hari, awal 7, 1–30, tidak publik (app menerima batas per pesanan dari API).

### 5.4 Relasi

```mermaid
erDiagram
    tbr_orders ||--o{ tbr_order_reports : "dilaporkan"
    tbr_order_reports ||--o{ tbr_order_report_photos : "foto (maks 3)"
    tbm_users ||--o{ tbr_buyer_blocks : "blokir global"
    tbr_buyer_blocks |o--o{ tbr_orders : "tanda terpakai"
    tbm_seller_profiles ||--o{ tbr_seller_buyer_blocks : "blokir lapak"
    tbm_users ||--o{ tbr_seller_buyer_blocks : "pembeli diblokir"
    tbm_users ||--o{ tbh_user_warnings : "peringatan"
    tbm_seller_profiles ||--o{ tbr_seller_reviews : "tinjauan"
```

### 5.5 Domain (modul service, tidak bergantung framework)

| Modul | Isi |
|---|---|
| `domain/no_show.rs` | Keadaan tanda N1–N5, hitung tanda berlaku belum terpakai, keputusan blokir (AT7-03/04/09/11/12) |
| `domain/reports.rs` | Tabel jenis × pelapor × status pesanan × batas waktu (AT7-30), keputusan sah per jenis (AT7-45), transisi status laporan |
| `domain/buyer_record.rs` (PLAN-04, diubah) | Hitung tanda dari `no_show_state = BERLAKU` (C4-02) |
| `services/order_eligibility.rs` | `ensure_buyer_may_order` (C4-03): akun aktif → blokir global → blokir lapak; dipakai O1/O2/R1 & E33 |

---

## 6. Portal Admin (untuk kl-web & kl-uiux-expert)

Menu baru **Laporan** (badge jumlah DIBUKA, pola W06 Verifikasi KPT-110) dan **Pembeli diblokir**; **Pedagang perlu ditinjau** sebagai tab di Laporan. Semua Admin (`ADMIN`, `SUPER_ADMIN`) boleh; semua aksi tercatat audit.

| # | Halaman | Path | Isi |
|---|---|---|---|
| W20 | Antrian laporan | `/admin/reports` | Tab: **Terbuka** (DIBUKA + DITANGANI) · Selesai. Kolom: kode, jenis (ikon + label), pelapor → terlapor, lapak, pesanan (→ W17), umur (merah > 48 jam), penangan. Saring jenis/lapak. Urut AT7-42 |
| W21 | Detail laporan | `/admin/reports/{report}` | Kiri: keterangan, foto (URL bertanda tangan), **bukti** AT7-43 (peta + linimasa + jarak otomatis + event sesi), rekam jejak kedua pihak, laporan lain antara dua pihak ini. Kanan: tombol **Saya tangani**, WhatsApp pelapor/terlapor, **keputusan** (hanya yang sah untuk jenisnya), catatan internal (wajib), pesan untuk pelapor (template), pilihan lama blokir bila `BLOKIR_PEMBELI`; konfirmasi sebelum simpan |
| W22 | Pembeli diblokir | `/admin/buyer-blocks` | Tab **Perlu ditinjau** (blokir ke-2+, AT7-12: Setuju / Perpanjang / Buka) · **Aktif** (nama, sumber, alasan, sampai, tanda pemicu → W17) · Riwayat. Aksi **Buka blokir** (alasan `BUKA_BLOKIR`). Tombol **Blokir pembeli** juga di W07 (AT7-13) |
| W23 | Pedagang perlu ditinjau | `/admin/reports/sellers` | AT7-51 |
| W02 *(diubah)* | Dashboard | `/admin` | Kartu "Laporan terbuka" (+ lewat 48 jam), "Pembeli diblokir aktif", "Perlu ditinjau" (blokir berulang + pedagang rendah) — UR-ADM-02, BP-09 catatan |
| W05 *(diubah)* | Detail pedagang | | Laporan terhadap lapak (30 hari), peringatan, tinjauan terakhir, jumlah pembeli yang diblokir lapak ini |
| W07 *(diubah)* | Detail pengguna | | Rekam jejak lengkap: tanda per keadaan, blokir (aktif & riwayat), peringatan, laporan dibuat/diterima, jumlah lapak yang memblokir; tombol **Blokir pembeli** / **Buka blokir** |
| W17 *(diubah, PLAN-04)* | Detail pesanan | | Keadaan tanda tidak datang + laporan terkait |

---

## 7. Kontrak API (untuk kl-api — spec dulu, versi spec 0.7.0; bukan versi framework)

### 7.1 Konvensi

| Hal | Ketentuan |
|---|---|
| Tag baru | `Laporan` (kedua app) dan `Pembeli Diblokir` (app Pedagang) |
| Akses | E80–E82, E87 scope `pembeli` (E81/E82 juga `pedagang` untuk laporan miliknya); E83–E86 scope `pedagang`. **Butuh token** (Personal Access Token resmi Laravel Rust 0.7.0, KPT-172) |
| Kepemilikan | Pesanan/laporan milik orang lain → 404 |
| Upload | `multipart/form-data` `POST` (pola E41), `photos[]` |
| Kode error baru | 403 `PEMBELI_DIBLOKIR` (+ `blocked_until`), 403 `TIDAK_BISA_PESAN_DI_LAPAK_INI`, 409 `BATAS_LAPOR_LEWAT`, 409 `JENIS_LAPORAN_TIDAK_SAH` (jenis tidak cocok dengan status pesanan), 429 `TERLALU_BANYAK_LAPORAN` |

### 7.2 Daftar endpoint

| # | Method | Path | Isi |
|---|---|---|---|
| E80 | POST | `/api/v1/orders/{id}/reports` | Pembeli: Laporkan Masalah / sanggah (multipart) |
| E81 | GET | `/api/v1/reports` | Laporan yang saya buat (app sesuai scope) |
| E82 | GET | `/api/v1/reports/{id}` | Detail laporan saya (status + pesan hasil) |
| E83 | POST | `/api/v1/seller/orders/{id}/reports` | Pedagang: Laporkan pembeli (multipart, `block_buyer` opsional) |
| E84 | POST | `/api/v1/seller/blocked-buyers` | Blokir pembeli `{order_id, reject_pending}` |
| E85 | GET | `/api/v1/seller/blocked-buyers` | Daftar pembeli yang saya blokir |
| E86 | DELETE | `/api/v1/seller/blocked-buyers/{id}` | Buka blokir |
| E87 | GET | `/api/v1/me/order-record` | Catatan pesanan saya (AT7-15) |

E88–E89 cadangan.

### E80 Laporkan (pembeli)

Multipart: `report_type`, `note`, `photos[]`. Respons 201 (200 bila sudah ada, AT7-32):
```json
{ "data": { "id": 311, "code": "LP-4K9M2Q", "report_type": "SANGGAH_TIDAK_DATANG", "report_type_label": "Saya sudah datang",
  "status": "DIBUKA", "status_label": "Laporan Dikirim", "order": { "id": 8812, "code": "KL-7F3K2A", "seller_name": "Bakso Pak Darto" },
  "created_at": "2027-01-10T17:10:00+07:00", "review_target_text": "Admin akan meninjau dalam 2 hari kerja.", "result_message": null } }
```
| HTTP | Kode | Pesan |
|---|---|---|
| 409 | `BATAS_LAPOR_LEWAT` | Batas waktu melaporkan pesanan ini sudah lewat. |
| 409 | `JENIS_LAPORAN_TIDAK_SAH` | Masalah ini tidak bisa dilaporkan untuk pesanan ini. |
| 422 | `DATA_TIDAK_VALID` | `errors.note` "Ceritakan singkat masalahnya (10–500 huruf)." · `errors.photos` "Foto paling banyak 3." / "Foto tidak bisa dibaca. Coba foto lain." |
| 429 | `TERLALU_BANYAK_LAPORAN` | Anda masih punya 5 laporan yang sedang ditinjau. |

### E63 / E72 (PLAN-04) — tambahan

`Order` mendapat: `no_show` = `{ "state": "MASA_SANGGAH", "state_label": "Bisa dilaporkan sampai 16.20 besok", "dispute_until": "…" }` (pembeli saja; null bila bukan GAGAL); `report_options` = daftar jenis yang boleh dilaporkan sekarang + batas waktu (kedua app, AT7-30); `reports` = ringkas laporan pengguna ini atas pesanan itu; (pedagang) `buyer_blocked_by_me` boolean. `next_actions` pembeli bertambah `REPORT`; pedagang bertambah `REPORT_BUYER`, `BLOCK_BUYER`.

### E83 Laporkan pembeli (pedagang)

Multipart: `reason_code` (`LAPOR_PEMBELI`), `note`, `photos[]`, `block_buyer` (bool, default false). Respons 201 seperti E80 + `buyer_blocked`. Error sama dengan E80.

### E84–E86 Blokir oleh pedagang

E84 `{ "order_id": 8812, "reject_pending": true }` → 201 `{ id, buyer_name, created_at, source_order_code, rejected_order_id }` (200 bila sudah diblokir). E85 → `data[]` `{ id, buyer_name, created_at, source_order_code }` (paginasi 50). E86 → 204 (idempoten). 422 `BATAS_TERCAPAI` bila 500 blokir aktif.

### E87 Catatan pesanan saya (pembeli)

```json
{ "data": { "no_show_30d": 1, "marks": [ { "order_code": "KL-…", "seller_name": "…", "at": "…", "state": "BERLAKU", "state_label": "Tercatat tidak datang", "counts_until": "2027-02-09T16:00:00+07:00" } ],
  "block": { "blocked": true, "until": "2027-01-17T16:00:00+07:00", "reason_label": "2 kali tidak datang mengambil pesanan dalam 30 hari" } } }
```

### 7.3 Perubahan endpoint yang sudah ada

| Endpoint | Perubahan |
|---|---|
| E04 `/me` | `order_block: { blocked, until, reason_label } \| null` (banner app Pembeli) |
| E60 / E61 / E65 (PLAN-04) | 403 `PEMBELI_DIBLOKIR`, 403 `TIDAK_BISA_PESAN_DI_LAPAK_INI`; E60 `blocking_reason` `DIBLOKIR` / `TIDAK_BISA_DI_LAPAK_INI` |
| E33 (PLAN-03) | 403 `KONTAK_TIDAK_TERSEDIA` untuk pembeli yang diblokir lapak itu (AT7-24) |
| E63 / E72 | §7.2 tambahan |
| E13 | `kind` baru §8; `target.screen` `REPORT_DETAIL`, `ORDER_RECORD` |
| E16 | Grup `LAPOR_PEMBELI` |
| PLAN-05 O2, PLAN-06 R1 | Memanggil C4-03 yang sama |

---

## 8. Notifikasi

Semua `kl_umum`, pesan FCM biasa (PLAN-01 §7.3), disimpan di `tbr_notifications`. Tidak ada pesan mendesak. Admin tidak menerima push (K-10).

| Kode `kind` | Pemicu | Penerima / App | Judul / isi | Aksi / tujuan |
|---|---|---|---|---|
| `PESANAN_TIDAK_DATANG` *(PLAN-04, ditambah aksi)* | O16 | Pembeli / CUSTOMER | "Pesanan ditandai tidak diambil" / "{lapak} menandai Anda tidak datang. Sudah datang? Laporkan sebelum {jam}." | **[Saya sudah datang, laporkan]** → H61 (jenis sanggah terpilih) |
| `PEMBELI_DIBLOKIR` | AT7-09, AT7-13 | Pembeli | "Anda belum bisa memesan" / "Sampai {tanggal jam}. Alasan: {alasan}. Anda tetap bisa melihat pedagang di peta." | H64 |
| `BLOKIR_DIBUKA` | AT7-11 (Admin / sistem / berakhir) | Pembeli | "Anda sudah bisa memesan lagi" / — | Beranda |
| `LAPORAN_SELESAI` | Keputusan | Pelapor / app pelapor | "Laporan Anda sudah ditinjau" / "{pesan untuk pelapor}" | H63 |
| `PERINGATAN_ADMIN` | AT7-47 | Terlapor / app sesuai peran | "Pesan dari Admin KAKI LIMA" / "{teks}" | Kotak notifikasi |
| `PEDAGANG_DINONAKTIFKAN` *(sudah ada)* | Keputusan `NONAKTIFKAN_PEDAGANG` (V6) | Pedagang | (PLAN-01) alasan `BANYAK_LAPORAN` | |

Pembeli yang diblokir pedagang **tidak** menerima notifikasi (KPT-193). Pedagang **tidak** diberi tahu saat pembeli menyanggah atau saat tanda dihapus (KPT-198).

### 8.1 Tugas terjadwal

| # | Tugas | Jadwal | Idempoten |
|---|---|---|---|
| J7-01 | `tanda:berlaku` — pesanan `no_show_state = MASA_SANGGAH` dan `no_show_dispute_until ≤ now` → BERLAKU + evaluasi blokir (AT7-03) | Tiap menit | Ya: kunci baris pembeli; tanda yang sudah BERLAKU dilewati |
| J7-02 | `blokir:berakhir` — blokir dengan `ends_at ≤ now` belum dirapikan → kosongkan kolom `tbm_users`, push `BLOKIR_DIBUKA` | Tiap 5 menit | Ya (pemeriksaan O1 membaca waktu, tidak bergantung job) |
| J7-03 | `pedagang:tinjau-penyelesaian` — AT7-50, setelah J4-03 | Harian 18.00 UTC | Ya (unik parsial) |
| J7-04 | `laporan:bersih` — retensi AT7-63; matikan `has_open_report` pesanan yang laporannya selesai | Harian 19.30 UTC | Ya |

---

## 9. Layar (untuk kl-uiux-expert & kl-mobile)

### 9.1 App Pembeli (P)

| # | Layar | Isi minimal |
|---|---|---|
| H46 *(diubah, PLAN-04)* | Detail pesanan | Tombol kecil **Laporkan Masalah** (bila `report_options` tidak kosong); GAGAL: kartu kuning "Ditandai tidak datang · bisa dilaporkan sampai {jam}" + tombol besar **Saya sudah datang, laporkan**; status laporan bila ada |
| H60 | Pilih masalah | Lembar: jenis yang boleh saja, masing-masing tombol besar berikon ("Saya sudah datang", "Pedagang tidak datang / tidak ada", "Dibatalkan sepihak", "Barang tidak sesuai") |
| H61 | Tulis laporan | Keterangan (placeholder contoh), foto (maks. 3, kamera/galeri), teks "Admin akan meninjau dalam 2 hari kerja. Bukti pesanan terlampir otomatis."; tombol **Kirim Laporan** |
| H62 | Laporan saya | Daftar laporan + badge status (STATUS_FLOW §6) |
| H63 | Detail laporan | Jenis, pesanan, status, pesan hasil |
| H64 | Catatan pesanan saya + banner blokir | Akun → E87; banner merah di tab Pesanan & di H43 saat diblokir: "Anda belum bisa memesan sampai {tanggal}. Alasan: …" + tautan H64 |

### 9.2 App Pedagang (D)

| # | Layar | Isi minimal |
|---|---|---|
| H54 *(diubah, PLAN-04)* | Detail pesanan | Menu "⋯": **Laporkan pembeli**, **Blokir pembeli ini** (atau "Pembeli ini sudah Anda blokir") |
| H52 *(diubah)* | Lembar Tolak | Pilihan tambahan di bawah: "Tolak & blokir pembeli ini" |
| H65 | Laporkan pembeli | Alasan `LAPOR_PEMBELI` sebagai tombol besar, keterangan opsional, foto opsional, centang "Blokir juga pembeli ini"; Kirim |
| H66 | Pembeli yang saya blokir | Akun → daftar (nama, tanggal, dari pesanan) + Buka blokir (konfirmasi) |
| H67–H69 | (cadangan) | — |

---

## 10. Data uji (dev/staging saja)

| # | Data |
|---|---|
| DU7-1 | Pembeli A: 1 tanda BERLAKU 20 hari lalu + 1 GAGAL dalam masa sanggah (uji blokir saat masa sanggah lewat) |
| DU7-2 | Pembeli B: blokir otomatis pertama sudah berakhir + tanda terpakai (uji KPT-191 & blokir ke-2 `needs_review`, KPT-192) |
| DU7-3 | Pembeli C: diblokir 2 lapak; pembeli D: diblokir Admin "sampai dibuka" |
| DU7-4 | Laporan tiap jenis dalam tiap status, dengan/tanpa foto, satu lewat 48 jam |
| DU7-5 | Lapak 12 pesanan final 30 hari, 7 selesai (58 %) → W23; lapak 9 pesanan 50 % → tidak (di bawah ambang) |
| DU7-6 | Perintah dev `laporan:simulasi` (ditolak di produksi) membuat laporan & tanda lewat service yang sama |

Pengujian lokal mengikuti [PLAN-04 §11](PLAN-04-pesanan.md) (polling + kotak notifikasi, OTP mode log & nomor uji hanya `APP_ENV=local`, `adb reverse`). Tambahan PLAN-07: untuk uji cepat masa sanggah & blokir, turunkan `amn.batas_sanggah_jam` (min. rentang PLAN-01 §6.5) dan `amn.lama_blokir_hari` di W09 lalu kembalikan; `laporan:simulasi` mengisi antrian W20 tanpa app.

---

## 11. Analisis dampak & risiko

### 11.1 Dampak terhadap kode & dokumen

| Lokasi | Dampak | Pemilik |
|---|---|---|
| `openapi.yaml` | Tag `Laporan`, `Pembeli Diblokir`; E80–E87; skema `OrderReport`, `ReportOption`, `BlockedBuyer`, `OrderRecord`, `OrderBlock`; tambahan `Order` (PLAN-04), E04, E33; kode error §7.1; versi 0.7.0 | kl-api |
| `database/migrations/` | §5.1–5.2; seed 3 grup alasan (`database/seeders/reason_options.rs`); parameter `amn.batas_lapor_hari` (`database/seeders/settings.rs`, `src/domain/params.rs`) | kl-db |
| `src/domain/` | `no_show.rs`, `reports.rs` baru; `buyer_record.rs` diubah | kl-api |
| `src/services/` | `order_eligibility.rs` (C4-03) dipanggil `orders.rs` (O1), `browse.rs`/kontak E33; `sellers.rs` V6 dipanggil dari keputusan; `images.rs` simpan privat `reports/` | kl-api |
| `src/console/` | J7-01..04, `laporan:simulasi` | kl-api |
| Portal (`src/routes/web.rs`, `src/http/handlers/admin/`, `resources/js/pages/`) | W20–W23 baru, W02/W05/W07/W17 diubah, menu + badge | kl-web |
| `mobile/kakilima-mob-cust` | H46 diubah, H60–H64, banner blokir, aksi notifikasi sanggah | kl-mobile |
| `mobile/kakilima-mob-merchan` | H52/H54 diubah, H65–H66 | kl-mobile |
| PLAN-04 | C4-01..03 dipenuhi; notifikasi `PESANAN_TIDAK_DATANG` mendapat aksi; J4-04 menghormati `has_open_report` | kl-api |
| PLAN-03 | E33 perilaku AT7-24 (catatan PLAN-03 §7 E33 dijawab) | kl-api |
| PLAN-05 / 06 | O2/R1 memanggil C4-03; BR-AMN-02 ditambahkan PLAN-05 ke fungsi yang sama | kl-system-analyst |
| `doc/bpmn/STATUS_FLOW.md` | **Sudah diubah ke v1.5** (2027-01-02): §1.1 tanda tidak datang (atribut, KPT-206), label §6 | kl-system-analyst |
| `doc/bpmn/BP-10`, `SP-01`, `BP-09` | **Catatan §4.4 sudah ditambahkan** (2027-01-02) | kl-system-analyst |
| `USER_REQUIREMENTS.md` | **Sudah diperbarui** (2027-01-02): parameter ke-41 (KPT-195); tafsiran BR-AMN-03 "tanda terpakai" (KPT-191) dan "blokir kedua" (KPT-192) | kl-system-analyst |
| `ROADMAP.md` | **Sudah diperbarui**: status PLAN-07 Disetujui, posisi dalam urutan menuju M3 / MVP versi 1 (KPT-173) | kl-system-analyst / kl-tech-writer |
| `Cargo.toml` / `Cargo.lock` | Upgrade Laravel Rust 0.7.0 (KPT-172) — prasyarat endpoint E80–E87 | kl-api, kl-devops |

### 11.2 Risiko

| # | Risiko | Dampak | Mitigasi |
|---|---|---|---|
| RK7-01 | Pedagang menyalahgunakan *Tidak Datang* untuk menjatuhkan pembeli | Sedang | Sanggah 24 jam, tanda ditahan selama disanggah, posisi pedagang tercatat, `HAPUS_TANDA` menghitung kegagalan ke pedagang, W05 menampilkan pola pedagang |
| RK7-02 | Admin lambat menangani → pembeli tertahan lama / pedagang tidak terlindungi | Sedang | Target 48 jam + penanda merah + kartu dashboard; tanda disanggah tidak dihitung (pembeli tidak dirugikan menunggu) |
| RK7-03 | Pembeli iseng membuat akun baru setelah diblokir | Sedang | Satu nomor satu akun + OTP (BR-AMN-01); Play Integrity / deteksi perangkat = rilis 2 |
| RK7-04 | Laporan spam membebani Admin | Rendah | Satu per jenis per pesanan, maks. 5 terbuka, batas 7 hari |
| RK7-05 | Kebocoran bukti (posisi, alamat, foto) | Tinggi | Portal saja, akses dicatat, foto privat URL bertanda tangan, API app tanpa `evidence`, retensi 1 tahun |
| RK7-06 | Pembeli tahu ia diblokir pedagang lalu marah | Rendah | Pesan netral, tanpa notifikasi (KPT-193) |
| RK7-07 | Job J7-01 mati → tanda tidak pernah berlaku | Sedang | Evaluasi juga dijalankan malas saat O1 pembeli itu (hitung tanda yang `dispute_until` lewat) — blokir tetap tepat waktu bila pembeli mencoba memesan |
| RK7-08 | Aturan "tanda terpakai" dianggap melonggarkan BR-AMN-03 | Rendah | Keputusan eksplisit pemilik (KPT-191); parameter tetap bisa diperketat |
| RK7-09 | Pilot di server lama dengan data pribadi laporan | **Tinggi** | Pilot hanya di server bersih (RM-8, PLAN-01 D00) |

---

## 12. Keputusan pemilik produk — **DIPUTUSKAN** (2027-01-02)

Pemilik menyetujui seluruh rekomendasi analis KP7-01..KP7-16; tercatat di [DECISION_LOG](../update-logs/DECISION_LOG.md) **KPT-191..206**. Pilihan alternatif tidak berlaku lagi. Terkait: KPT-172 (token lewat Laravel Rust 0.7.0), KPT-173 (MVP versi 1 = M3), KPT-177 (penyebut tingkat penyelesaian, PLAN-04).

| # | Keputusan | KPT | Diterapkan di |
|---|---|---|---|
| KP7-01 | Tanda *Tidak Datang* yang sudah memicu satu blokir **dipakai sekali** (tidak dihitung lagi untuk blokir berikutnya) | KPT-191 | AT7-04 |
| KP7-02 | Blokir kedua dst. masuk tinjauan Admin bila pembeli **pernah** diblokir (kapan pun); blokir **tetap berlaku** selama ditinjau | KPT-192 | AT7-12, W22 |
| KP7-03 | Pembeli yang diblokir pedagang mendapat pesan **netral** "Lapak ini sedang tidak menerima pesanan dari Anda", tanpa notifikasi | KPT-193 | AT7-23 |
| KP7-04 | Pembeli yang diblokir pedagang **tidak** melihat telepon/WA lapak itu di E33 (pesan sama dengan kontak dimatikan) | KPT-194 | AT7-24 |
| KP7-05 | Batas membuat laporan 7 hari, parameter baru `amn.batas_lapor_hari` (1–30) → 41 parameter; sanggah tetap 24 jam | KPT-195 | AT7-30 |
| KP7-06 | Jenis laporan tetap **5** (tanpa "Lainnya") di pilot | KPT-196 | AT7-30 |
| KP7-07 | Foto bukti laporan opsional, maks. 3, **privat** (hanya Admin) | KPT-197 | AT7-31, AT7-62 |
| KP7-08 | Pelapor selalu diberi tahu hasil; **terlapor hanya bila ada tindakan** terhadapnya | KPT-198 | AT7-49 |
| KP7-09 | Admin boleh **memblokir pembeli langsung** dari W07 (alasan + 7 hari / 30 hari / sampai dibuka) | KPT-199 | AT7-13 |
| KP7-10 | Target penanganan **2 × 24 jam**; laporan yang belum diputuskan **tidak** pernah mengaktifkan tanda otomatis | KPT-200 | AT7-06, AT7-42 |
| KP7-11 | Tinjauan pedagang penyelesaian rendah = daftar + tindakan manual Admin, tanpa tindakan otomatis | KPT-201 | AT7-50..53 |
| KP7-12 | **Peringatan** = notifikasi + catatan di rekam jejak versi Admin; tidak memengaruhi blokir otomatis / tampilan pihak lain | KPT-202 | AT7-47 |
| KP7-13 | Pedagang bisa **membuka sendiri** blokir yang ia buat | KPT-203 | AT7-25, E86 |
| KP7-14 | Pembeli melihat **catatan tidak datang miliknya** (jumlah, kapan hangus, status blokir) | KPT-204 | AT7-15, E87, H64 |
| KP7-15 | Retensi laporan & bukti **1 tahun** setelah ditutup (ringkasan tetap); blokir & peringatan 1 tahun setelah berakhir | KPT-205 | AT7-63 |
| KP7-16 | Keadaan tanda tidak datang dicatat sebagai **atribut pesanan** di STATUS_FLOW §1.1 (bukan status baru) | KPT-206 | §4.2, STATUS_FLOW v1.5 §1.1 |

Asumsi teknis (tidak perlu keputusan pemilik): "Saya tangani" eksplisit (bukan otomatis saat dibuka); maks. 5 laporan terbuka; 500 blokir per lapak; tinjau ulang pedagang setelah 30 hari / turun 10 poin; kode laporan `LP-xxxxxx`; penomoran E80–E87, H60–H69, W20–W23; spec 0.7.0.

---

## 13. Checklist

### 13.1 Checklist uji (untuk kl-qa)

**Tanda & blokir otomatis**

| # | Skenario | Hasil yang diharapkan |
|---|---|---|
| U7-01 | O16 → 23 jam 59 mnt tanpa sanggah / 24 jam 1 mnt | MASA_SANGGAH / BERLAKU (J7-01) |
| U7-02 | Tanda ke-2 BERLAKU dalam 30 hari (dari 2 lapak berbeda) | Blokir 7 hari, push `PEMBELI_DIBLOKIR` dengan alasan & tanggal; E61 403 `PEMBELI_DIBLOKIR` |
| U7-03 | Tanda ke-2 tetapi tanda pertama 31 hari lalu | Tidak diblokir |
| U7-04 | Satu tanda dalam masa sanggah + satu berlaku | Tidak diblokir sampai masa sanggah lewat |
| U7-05 | Disanggah, masa sanggah lewat, belum diputuskan | Tidak dihitung (BR-AMN-05) |
| U7-06 | Blokir berakhir, satu tanda baru (tanda lama terpakai masih < 30 hari) | Tidak diblokir (KPT-191); tanda baru ke-2 → blokir + `needs_review` (KPT-192) |
| U7-07 | `amn.blokir_tidak_datang = 0` | Tidak pernah diblokir otomatis |
| U7-08 | Pembeli diblokir: peta, Detail Lapak, katalog, pesanan aktif, batal pesanan sendiri, sanggah, laporan, kotak notifikasi | Semua tetap bisa; hanya O1 (dan nanti O2/R1) ditolak |
| U7-09 | Blokir berakhir saat J7-02 mati | O1 diizinkan tepat waktu; kolom dirapikan saat job hidup |
| U7-10 | `HAPUS_TANDA` pada tanda pemicu blokir aktif | Blokir dibuka sistem, push `BLOKIR_DIBUKA`, penyelesaian pedagang turun |
| U7-11 | Admin Buka blokir lebih awal tanpa alasan / dengan alasan | 422 / berakhir + audit + push |
| U7-12 | Rekam jejak di layar penuh pedagang | "{m}× tidak datang" = tanda BERLAKU 30 hari; tidak menyebut blokir |
| U7-13 | E87 | Jumlah, tanggal hangus, blokir sesuai |

**Sanggah & laporan**

| # | Skenario | Hasil |
|---|---|---|
| U7-20 | Sanggah dari tombol notifikasi saat app tertutup | H61 terbuka dengan jenis sanggah; laporan DIBUKA; tanda DISANGGAH |
| U7-21 | Sanggah 24 jam 1 mnt setelah O16; sanggah kedua | 409 `BATAS_LAPOR_LEWAT` / 200 laporan sama |
| U7-22 | Tiap jenis pada status pesanan yang tidak sah (mis. `BARANG_TIDAK_SESUAI` pada GAGAL) | 409 `JENIS_LAPORAN_TIDAK_SAH`; `report_options` tidak menawarkannya |
| U7-23 | `BARANG_TIDAK_SESUAI` tanpa keterangan; 4 foto; file bukan gambar | 422 |
| U7-24 | Laporan ke-6 terbuka | 429 `TERLALU_BANYAK_LAPORAN` |
| U7-25 | Laporan 8 hari setelah pesanan selesai | 409 `BATAS_LAPOR_LEWAT` |
| U7-26 | Pedagang `PEMBELI_ISENG` + centang blokir | Laporan + blokir lapak |
| U7-27 | Terlapor membuka E81/E82/E63 | Tidak melihat laporan lawan |
| U7-28 | Bukti `evidence` setelah J4-04/J2-03 berjalan 91 hari | Tetap utuh di laporan; data pesanan terkait tidak dihapus selama laporan terbuka |

**Blokir oleh pedagang**

| # | Skenario | Hasil |
|---|---|---|
| U7-30 | Blokir dari H54 pesanan MENUNGGU, "Tolak juga" Ya | Pesanan DITOLAK; pembeli tidak bisa memesan di lapak itu (403 netral), bisa di lapak lain |
| U7-31 | Pembeli yang diblokir: Detail Lapak, katalog, E33 | Terlihat normal / E33 403 `KONTAK_TIDAK_TERSEDIA` |
| U7-32 | Pembeli diblokir pedagang tidak menerima notifikasi apa pun | Tidak ada baris `tbr_notifications` untuknya |
| U7-33 | Pedagang buka blokir; blokir dua kali | Bisa pesan lagi / 200 idempoten |
| U7-34 | Blokir pembeli lapak lain lewat `order_id` bukan milik lapak | 404 |

**Portal Admin**

| # | Skenario | Hasil |
|---|---|---|
| U7-40 | Badge menu Laporan & kartu dashboard | = jumlah DIBUKA; merah untuk > 48 jam |
| U7-41 | Dua Admin membuka laporan yang sama; satu "Saya tangani" | Yang lain melihat "Ditangani {nama}", ambil alih dengan konfirmasi |
| U7-42 | Keputusan yang tidak sah untuk jenisnya (lewat permintaan buatan) | Ditolak |
| U7-43 | `NONAKTIFKAN_PEDAGANG` | V6 berjalan: sesi dihentikan, lapak hilang dari peta, push `PEDAGANG_DINONAKTIFKAN`, pesanan aktif tetap bisa diselesaikan |
| U7-44 | Pemberitahuan hasil | Pelapor selalu; terlapor hanya bila peringatan/blokir/nonaktif |
| U7-45 | W21 bukti: posisi pedagang saat Tidak Ditemui & jarak ke titik antar | Tampil di peta, jarak otomatis benar (± 5 m dari perhitungan referensi) |
| U7-46 | Foto laporan lewat URL langsung tanpa tanda tangan / tanda tangan kedaluwarsa / dari app | 403/404; akses Admin tercatat |
| U7-47 | W22 blokir ke-2 → Setuju / Perpanjang 30 hari / Buka | Sesuai; audit |
| U7-48 | W23 lapak 58 % dari 12; lapak 50 % dari 9; tandai ditinjau lalu turun 12 poin | Tampil / tidak / tampil lagi |
| U7-49 | Semua aksi Admin di `tbh_audit_logs` | Ada, dengan Admin & nilai lama/baru |

**Kontrak, keamanan, kegunaan**

| # | Skenario | Hasil |
|---|---|---|
| U7-50 | Uji kontrak E80–E87 + perubahan E04/E33/E60/E61/E63/E72 terhadap spec 0.7.0 | 0 perbedaan |
| U7-51 | Respons app mana pun | Tidak memuat `evidence`, posisi, nomor HP lawan setelah final, path privat |
| U7-52 | Endpoint tanpa token / scope salah | 401 / 403 |
| U7-53 | Pembeli awam menyanggah dari notifikasi | ≤ 1 menit tanpa bantuan |
| U7-54 | Pedagang awam memblokir pembeli dari pesanan | ≤ 2 ketukan + konfirmasi |
| U7-55 | `laporan:simulasi` di produksi | Ditolak |

### 13.2 Checklist deploy (untuk kl-devops)

Prasyarat: PLAN-04 terpasang; pilot dengan pengguna nyata **hanya di server bersih** (RM-8, PLAN-01 D00).

| # | Item |
|---|---|
| D7-01 | Migration §5.1–5.2 (setelah migration PLAN-04) + seed 3 grup alasan + parameter `amn.batas_lapor_hari` (KPT-195), idempoten; tanpa superuser |
| D7-02 | Backfill: pesanan GAGAL yang sudah ada dari PLAN-04 → `no_show_state` = MASA_SANGGAH / BERLAKU sesuai `no_show_dispute_until` (perintah satu kali, idempoten), **sebelum** J7-01 diaktifkan |
| D7-03 | Disk privat `reports/` (lokal `storage/app/private/reports`, produksi bucket/prefiks privat tanpa ACL publik — pola PT2-02); Nginx tidak melayani folder ini (uji U7-46) |
| D7-04 | `.env.example` (tanpa nilai rahasia): `REPORTS_MAX_OPEN=5`, `REPORTS_MAX_PHOTOS=3`, `SELLER_BLOCKS_MAX=500`, `REPORT_RETENTION_DAYS=365`, `SELLER_REVIEW_COOLDOWN_DAYS=30` (nama akhir mengikuti kl-api) |
| D7-05 | Cron: J7-01..04 terdaftar & tercatat jalan; J7-03 setelah J4-03 |
| D7-06 | Nginx/aplikasi: body E80/E83 (keterangan, foto) tidak dicatat |
| D7-07 | `laporan:simulasi` & seeder DU7 hanya dev/staging |
| D7-08 | Kebijakan privasi & Data Safety: laporan, foto bukti, dan riwayat posisi pedagang dipakai untuk penyelesaian sengketa, disimpan 1 tahun |
| D7-09 | Uji pasca-deploy: sanggah dari HP flavor dev, keputusan di portal lewat HTTPS, blokir otomatis uji dengan parameter diturunkan lalu dikembalikan, 3 aplikasi lain tetap normal |

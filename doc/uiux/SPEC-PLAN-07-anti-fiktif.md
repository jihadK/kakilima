# Spesifikasi layar — PLAN-07 Anti pesanan fiktif & laporan masalah (App Pembeli & App Pedagang)

| | |
|---|---|
| Versi | 1.0 · 2027-01-02 |
| Pemilik | kl-uiux-expert |
| Rencana | [PLAN-07-anti-fiktif.md](../project-plan/PLAN-07-anti-fiktif.md) (§3 AT7-xx, §7 E80–E87, §8 notifikasi, §9 layar) |
| Keputusan | KPT-191..206 (KP7-01..16, semua rekomendasi analis disetujui 2027-01-02). Yang membentuk layar: **KPT-193** pesan netral untuk pembeli yang diblokir pedagang, tanpa notifikasi · **KPT-194** kontak lapak disembunyikan untuknya · **KPT-196** 5 jenis laporan (tanpa "Lainnya") · **KPT-197** foto opsional maks. 3, privat · **KPT-198** terlapor hanya diberi tahu bila ada tindakan · **KPT-200** target 2 × 24 jam ditampilkan ke pelapor · **KPT-203** pedagang membuka blokir sendiri · **KPT-204** pembeli melihat catatan tidak datang miliknya · **KPT-206** tanda tidak datang = atribut, bukan status |
| Mockup | [mockup/27-plan07-anti-fiktif-hp.html](mockup/27-plan07-anti-fiktif-hp.html) |
| Design system | [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) **v2.5** — §6.3 "Laporan, sanggah & blokir", §2.3 label tanda & laporan |
| Bergantung pada | [SPEC-PLAN-04-pesanan.md](SPEC-PLAN-04-pesanan.md) (H46, H52, H54, pola bersama) |

**Prinsip:** melindungi kedua pihak tanpa membuat gesekan di lapangan. Pembeli yang ditandai **selalu tahu** cara membela diri dan kapan catatannya hangus; pembeli yang diblokir pedagang **tidak pernah** melihat kata "diblokir". Pedagang memblokir dengan ≤ 2 ketukan + konfirmasi (U7-54) dan bisa membatalkannya sendiri. Tidak ada angka atau label yang mempermalukan; laporan tidak mengubah status pesanan (AT7-36).

---

## Ringkasan layar

| # | Layar | App | User story / UR | Endpoint |
|---|---|---|---|---|
| H46 *(diubah)* | Detail pesanan — kartu sanggah, Laporkan Masalah, status laporan | Pembeli | UR-AMN-06/07 | E63 (`no_show`, `report_options`, `reports`) |
| H60 | Pilih masalah (lembar) | Pembeli | UR-AMN-06 | E63 `report_options` |
| H61 | Tulis laporan (keterangan + foto ≤ 3) | Pembeli | UR-AMN-06/07 · KPT-197 | E80 |
| H62 | Laporan saya | Pembeli | UR-AMN-06 | E81 |
| H63 | Detail laporan | Pembeli | UR-AMN-06 · KPT-198 | E82 |
| H64 | Catatan pesanan saya | Pembeli | UR-AMN-02 · KPT-204 | E87 |
| Banner blokir | Tab Pesanan, H43, bar keranjang H32 | Pembeli | UR-AMN-02 · BR-AMN-03 | E04 `order_block`, E60 `blocking_reason` |
| Pesan netral | H43 (dan H32 bila diketahui) | Pembeli | UR-AMN-03 · KPT-193/194 | E60 `TIDAK_BISA_DI_LAPAK_INI`, E33 403 |
| H10·P *(diubah)* | Notifikasi: tidak datang (+ tombol sanggah), diblokir, blokir dibuka, laporan selesai, peringatan | Pembeli | UR-AMN-02/07 | E13 |
| H11·P *(diubah)* | Akun — baris "Catatan pesanan saya" & "Laporan saya" | Pembeli | KPT-204 | E04 |
| H54 *(diubah)* | Detail pesanan pedagang — menu ⋯, dialog blokir | Pedagang | UR-AMN-03/08 | E72 (`buyer_blocked_by_me`, `report_options`), E84 |
| H52 *(diubah)* | Lembar Tolak — "Tolak & blokir pembeli ini" | Pedagang | UR-AMN-03 | E73 + E84 |
| H65 | Laporkan pembeli | Pedagang | UR-AMN-08 | E83 |
| H66 | Pembeli yang saya blokir | Pedagang | UR-AMN-03 · KPT-203 | E85, E86 |
| H11·D *(diubah)* | Akun — baris "Pembeli yang saya blokir" | Pedagang | KPT-203 | E85 (jumlah) |
| H10·D *(diubah)* | Notifikasi: laporan selesai, peringatan Admin | Pedagang | KPT-198 | E13 |

---

## Pola bersama

| Pola | Aturan |
|---|---|
| **Label** | Status laporan: Laporan Dikirim (kuning) · Sedang Ditinjau (biru) · Selesai Ditinjau (hijau) — STATUS_FLOW §6. Tanda tidak datang (atribut, KPT-206; label usulan menunggu STATUS_FLOW v1.5): "Bisa dilaporkan sampai {jam}" kuning · "Sedang ditinjau" biru · "Tercatat tidak datang" merah · "Catatan dihapus" abu. Pesanan tetap berchip **Tidak Datang** (merah) |
| **Batas waktu** | Selalu jam & hari yang jelas ("sampai **besok 16.50**", "sampai **Sab, 17 Jan 16.00**"), dari `dispute_until` / `report_options[].deadline_at`, zona HP (label zona bila beda). Lewat batas → tombol hilang, bukan mati |
| **Janji tinjau (KPT-200)** | Teks tetap "Admin akan meninjau dalam 2 hari kerja. Bukti pesanan terlampir otomatis." di H61 dan H63 (dari `review_target_text` server) |
| **Privasi** | App tidak pernah menampilkan bukti (posisi, riwayat sesi) — hanya Admin (AT7-64). Foto: "Foto hanya dilihat Admin." Terlapor tidak melihat laporan lawan (AT7-35) |
| **Netral** | Pembeli yang diblokir pedagang: kotak abu berikon info "Lapak ini sedang tidak menerima pesanan dari Anda." + **Cari pedagang lain**; Telepon/WA lapak itu disembunyikan seperti `show_contact = false`. Tidak ada merah, tidak ada notifikasi, tidak ada kata "blokir" (KPT-193/194) |
| **Offline** | Kirim Laporan, Blokir, Buka blokir nonaktif "Butuh internet"; isian & foto laporan disimpan sebagai draf di HP sampai dikirim |
| **Foto** | Pola P3 (Ambil Foto / Pilih dari Galeri), JPG/PNG/WEBP ≤ 5 MB (app memperkecil), maks. 3; saat mengirim: bilah unggah per foto |

---

# App Pembeli

## H46 Detail pesanan *(diubah)*

| Keadaan pesanan | Tambahan PLAN-07 |
|---|---|
| **Tidak Datang · masa sanggah** (`no_show.state = MASA_SANGGAH`) | Kartu sanggah kuning (§6.3) di atas linimasa: "**Ditandai tidak datang**" / "Sudah datang? Laporkan sebelum **besok 16.50**." + **Saya sudah datang, laporkan** oranye 60 → H61 jenis sanggah terpilih |
| Tidak Datang · disanggah | Kartu biru: "**Sedang ditinjau Admin**" / "Catatan ini tidak dihitung selama ditinjau. Admin akan meninjau dalam 2 hari kerja." + tautan **Lihat laporan** → H63 |
| Tidak Datang · berlaku | Kartu merah lembut: "**Tercatat tidak datang**" / "Hangus dari hitungan pada 9 Feb 2027." + tautan **Catatan pesanan saya** → H64 |
| Tidak Datang · dihapus | Kartu abu: "**Catatan dihapus**" / "Admin menerima laporan Anda." |
| Pesanan lain dengan `report_options` tidak kosong | Tautan **Laporkan Masalah** (ikon bendera, 48 dp, abu bergaris bawah) di akhir halaman → H60 |
| Sudah ada laporan atas pesanan ini | Baris "Laporan Anda · {chip status}" → H63 (menggantikan tautan bila tidak ada jenis lain yang boleh) |

## H60 Pilih masalah (lembar) 

Judul "**Ada masalah apa?**" + "Pilih satu. Admin akan meninjau." Hanya jenis dari `report_options` (KPT-196, 5 jenis; pembeli maks. 4):

| Jenis | Tombol (judul / keterangan) | Ikon | Muncul pada |
|---|---|---|---|
| `SANGGAH_TIDAK_DATANG` | "Saya sudah datang" / "Tapi ditandai tidak datang" | tas-centang | Tidak Datang, ≤ 24 jam |
| `PEDAGANG_TIDAK_DATANG` | "Pedagang tidak ada / tidak datang" / "Tidak ada di tempat atau tidak mengantar" | pin dicoret | Disiapkan ≥ 30 mnt, Siap Diambil, Diantar ≥ 30 mnt, Tidak Datang, Dibatalkan pedagang |
| `DIBATALKAN_SEPIHAK` | "Dibatalkan sepihak" / "Pedagang membatalkan tanpa alasan jelas" | silang | Dibatalkan pedagang (kecuali alasan "Pembeli minta batal", lihat pertanyaan #4) |
| `BARANG_TIDAK_SESUAI` | "Barang tidak sesuai" / "Isi atau jumlah berbeda" | kotak-peringatan | Selesai |

Keterangan kaki 14 abu: "Bisa dilaporkan sampai {deadline terdekat}." Satu ketukan → H61.

## H61 Tulis laporan

| Bagian | Isi | Aturan |
|---|---|---|
| Kepala | Kembali + judul jenis ("Saya sudah datang") + "Pesanan KL-7F3K2A · Bakso Pak Darto" | |
| Keterangan | Kotak 4 baris, penghitung `0/500`. Contoh per jenis: sanggah "Saya sudah di depan gerobak jam 16.20, pedagang tidak ada." · barang "Pesan 2 bakso urat, datang 1." | Opsional, **wajib 10–500 huruf** untuk Barang tidak sesuai ("(wajib)" di label) |
| Foto | Slot foto 3 × 96 dp (§6.3) + "Foto hanya dilihat Admin. (boleh dikosongkan)" | Maks. 3 (KPT-197) |
| Info | Kotak biru ikon perisai: "Admin akan meninjau dalam **2 hari kerja**. Bukti pesanan terlampir otomatis." | AT7-33 |
| Bar bawah | **Kirim Laporan** oranye 60 | E80 multipart |

**Keadaan:** Kosong · Terisi + 3 foto (slot tambah hilang) · Galat wajib ("Ceritakan singkat masalahnya (10–500 huruf).") · Mengunggah (bilah per foto, tombol "Mengirim…") · Berhasil → H63 + toast "Laporan terkirim" · `BATAS_LAPOR_LEWAT` (dialog "Batas waktu melaporkan pesanan ini sudah lewat." [Mengerti]) · `TERLALU_BANYAK_LAPORAN` (banner "Anda masih punya 5 laporan yang sedang ditinjau.") · Foto gagal dibaca (slot merah "Foto tidak bisa dibaca. Coba foto lain.") · Offline (tombol mati, draf disimpan).

## H62 Laporan saya

Akun → "Laporan saya". Daftar kartu: jenis (ikon + label), "Pesanan KL-7F3K2A · Bakso Pak Darto", tanggal, chip status. Kosong: "Belum ada laporan" + "Kalau ada masalah dengan pesanan, laporkan dari halaman pesanan." Ketuk → H63.

## H63 Detail laporan

Chip status besar, jenis, pesanan (→ H46), keterangan & jumlah foto yang dikirim ("2 foto terkirim" — foto tidak ditampilkan ulang untuk menghemat data; lihat pertanyaan #5), linimasa (Dikirim 17.10 → Sedang ditinjau → Selesai ditinjau), janji tinjau. **Selesai Ditinjau:** kotak hijau muda "**Hasil dari Admin**" berisi `result_message` ("Catatan tidak datang dihapus. Terima kasih sudah melapor.") + tautan **Hubungi Admin** (WA) bila belum puas.

## H64 Catatan pesanan saya (KPT-204)

Akun → "Catatan pesanan saya" (selalu ada, juga tanpa catatan).

| Bagian | Isi |
|---|---|
| Banner blokir (bila diblokir) | §6.3: "**Anda belum bisa memesan sampai Sab, 17 Jan 16.00**" + alasan + "Anda tetap bisa melihat pedagang dan pesanan yang sedang berjalan." |
| Ringkas | Angka besar "**1** catatan tidak datang" + "dalam 30 hari terakhir. Bila mencapai 2, Anda tidak bisa memesan selama 7 hari." (angka dari server) |
| Daftar tanda | Kartu: lapak, tanggal, chip label tanda, baris keterangan: masa sanggah → tombol **Saya sudah datang, laporkan** · berlaku → "Hangus dari hitungan 9 Feb" · disanggah → "Tidak dihitung selama ditinjau" · dihapus → "Tidak dihitung" |
| Bersih | Ilustrasi kecil + "**Tidak ada catatan**" + "Terima kasih selalu mengambil pesanan Anda." |
| Cara kerja | Lipatan "Bagaimana catatan dihitung?" (tertutup): 3 butir pendek (ditandai pedagang → 24 jam untuk melapor → dihitung 30 hari) |

## Banner blokir (pembeli diblokir global)

| Tempat | Tampilan |
|---|---|
| Tab Pesanan (H45) | Banner merah §6.3 di atas "Sedang berjalan" + tautan **Lihat catatan** |
| H32 bar keranjang | Bar abu "Belum bisa memesan sampai 17 Jan" (ikon kunci) — tombol + tetap ada agar keranjang bisa disiapkan? **Tidak**: tombol + disembunyikan selama diblokir (lihat pertanyaan #2) |
| H43 | Bila tetap sampai ke sini (E60 `DIBLOKIR`): banner merah + tombol Kirim mati |
| Notifikasi | `PEMBELI_DIBLOKIR` "Anda belum bisa memesan" / "Sampai Sab, 17 Jan 16.00. Alasan: … Anda tetap bisa melihat pedagang di peta." → H64; `BLOKIR_DIBUKA` "Anda sudah bisa memesan lagi" → Beranda |

Pesanan aktif, pembatalan sendiri, sanggah, Laporkan Masalah, dan kontak di pesanan aktif tetap berjalan (AT7-10).

## Pesan netral (diblokir pedagang, KPT-193)

E31 identik untuk semua pembeli (AT3-16), sehingga H32 tampil normal dan keranjang bisa diisi. Saat **Pesan** di H40, E60 melapor `TIDAK_BISA_DI_LAPAK_INI` → H40 menampilkan kotak abu netral di atas tombol (Pesan mati): "Lapak ini sedang tidak menerima pesanan dari Anda." + **Cari pedagang lain**. Baris kontak H32 untuk lapak itu tidak menampilkan Telepon/WA (E33 403 `KONTAK_TIDAK_TERSEDIA` = sama dengan kontak dimatikan). Tidak ada notifikasi.

## H10·P Notifikasi *(diubah)*

| `kind` | Tampilan | Aksi |
|---|---|---|
| `PESANAN_TIDAK_DATANG` | Ikon peringatan merah; "Pesanan ditandai tidak diambil" / "Bakso Pak Darto menandai Anda tidak datang. Sudah datang? Laporkan sebelum besok 16.50." | Tombol di notifikasi sistem & baris: **Saya sudah datang, laporkan** → H61 (AT7-37). Setelah lewat batas tombol hilang dari baris |
| `PEMBELI_DIBLOKIR` | Ikon kunci merah | → H64 |
| `BLOKIR_DIBUKA` | Ikon centang hijau | → Beranda |
| `LAPORAN_SELESAI` | Ikon perisai biru; "Laporan Anda sudah ditinjau" / pesan Admin | → H63 |
| `PERINGATAN_ADMIN` | Ikon perisai-orang biru; "Pesan dari Admin KAKI LIMA" / teks | Kotak notifikasi saja |

---

# App Pedagang

## H54 Detail pesanan *(diubah)*

Kepala mendapat tombol **⋯** 48 dp (aria-label "Pilihan lain") → lembar:

| Pilihan | Muncul bila | Hasil |
|---|---|---|
| **Laporkan pembeli** (bendera) | `report_options` berisi `PEMBELI_ISENG` (Ditolak, Dibatalkan, Tidak Datang, Selesai, Tidak Direspons; ≤ 7 hari) | → H65 |
| **Blokir pembeli ini** (ikon orang dicoret, teks merah) | Pembeli belum diblokir lapak ini | Dialog konfirmasi (di bawah) |
| Baris info "Pembeli ini sudah Anda blokir" + **Buka blokir** | `buyer_blocked_by_me = true` | Dialog buka blokir (pola H66) |

**Dialog blokir** (AT7-20/21): judul "**Blokir Rina?**", "Ia tidak bisa memesan lagi di lapak Anda. Bisa dibuka lagi kapan saja di Akun." Pesanan masih Menunggu → tambahan **centang "Tolak juga pesanan ini"** (tercentang). [Batal] · [Blokir] (bergaris merah). Hasil: toast "Rina diblokir" (+ "· pesanan ditolak"). Pesanan aktif lain tidak berubah; baris info abu kecil "Pesanan yang sedang berjalan tetap perlu diselesaikan." bila ada.

Bila pedagang sudah melaporkan: baris "Laporan Anda · {chip status}" di atas linimasa (pedagang tidak punya daftar laporan sendiri di rilis 1, lihat pertanyaan #6).

## H52 Lembar Tolak *(diubah)*

Di bawah daftar alasan, dipisah garis: tombol bergaris merah 56 **Tolak & blokir pembeli ini** (ikon orang dicoret) → dialog blokir versi singkat: "Tolak pesanan dan blokir Rina?" / "Ia tidak bisa memesan lagi di lapak Anda." [Batal] [Tolak & Blokir] → E73 `REJECT` (`LAINNYA`) + E84. Dua ketukan + konfirmasi (U7-54).

## H65 Laporkan pembeli

| Bagian | Isi | Aturan |
|---|---|---|
| Kepala | Kembali + "Laporkan pembeli" + "Rina · KL-7F3K2A" | |
| Alasan | Tombol 64 dp berpilihan satu (grup `LAPOR_PEMBELI`): **Alamat palsu / tidak ada** · **Tidak bisa dihubungi** · **Pesan iseng berulang** · **Lainnya** | Wajib pilih satu; terpilih = garis oranye + centang (tidak langsung terkirim, karena ada isian opsional di bawah) |
| Keterangan | Kotak 3 baris "(boleh dikosongkan)", `0/500` | |
| Foto | Slot 3 × 96 "(boleh dikosongkan)" | |
| Blokir | Baris sakelar/centang 64 "**Blokir juga pembeli ini**" + "Ia tidak bisa memesan lagi di lapak Anda." — **mati** bawaan (AT7-39) | |
| Info | "Admin akan meninjau dalam 2 hari kerja. Pembeli tidak melihat isi laporan Anda." | |
| Bar bawah | **Kirim Laporan** 64 | E83 |

Keadaan: Kosong (Kirim mati sampai alasan dipilih) · Terisi · Mengirim · Terkirim (kembali ke H54 + toast "Laporan terkirim" / "Laporan terkirim · Rina diblokir") · Batas lewat · Offline.

## H66 Pembeli yang saya blokir (KPT-203)

Akun → "Pembeli yang saya blokir" ("2 pembeli"). Keterangan atas 16 abu: "Pembeli ini tidak bisa memesan di lapak Anda. Mereka tidak diberi tahu." Daftar baris §6.3 (nama, "Diblokir 3 Jan · dari pesanan KL-7F3K2A", **Buka blokir** bergaris 48). Buka blokir → dialog "Buka blokir Rina?" / "Ia bisa memesan lagi di lapak Anda." [Batal] [Buka blokir] → E86 → baris hilang + toast "Blokir Rina dibuka". Kosong: "Belum ada pembeli yang diblokir" + "Blokir bisa dilakukan dari halaman pesanan." Memuat: kerangka 3 baris. Offline: tombol mati "Butuh internet".

## Rekam jejak

Angka "{m}× tidak datang" di H50/kartu/H54 kini dari tanda **berlaku** 30 hari (C4-02); tidak pernah ada label "sedang diblokir" (AT7-14). Tampilan tidak berubah dari SPEC-PLAN-04.

## H10·D Notifikasi pedagang *(diubah)*

`LAPORAN_SELESAI` (laporan pembeli iseng yang dibuat pedagang) → H54 pesanan itu · `PERINGATAN_ADMIN` → kotak notifikasi. Pedagang **tidak** diberi tahu saat pembeli menyanggah atau saat tanda dihapus (KPT-198).

---

## Perbedaan terhadap implementasi saat ini (untuk kl-mobile)

| Bagian | Sekarang | Harapan PLAN-07 |
|---|---|---|
| App Pembeli | Belum ada tab Pesanan / Akun lengkap (lihat SPEC-PLAN-04) | H60–H64 setelah H46; baris Akun "Catatan pesanan saya" & "Laporan saya"; banner blokir membaca E04 `order_block` saat app dibuka dan setiap kembali ke depan |
| Aksi notifikasi | Belum ada penangan aksi notifikasi pembeli | Aksi **Saya sudah datang, laporkan** membuka H61 langsung (deep link `ORDER_REPORT?type=SANGGAH_TIDAK_DATANG`), juga dari app tertutup (U7-20) |
| App Pedagang | `account_screen.dart` tanpa baris blokir | Baris "Pembeli yang saya blokir" + H66; menu ⋯ H54; tombol "Tolak & blokir" di H52; H65 |
| `kakilima_core` | `KlPhotoPicker`, `KlSheets`, `KlBanner` | `KlPhotoSlots(max: 3)` (unggah multipart + bilah), `KlBanner.neutral` (abu, tanpa merah), label tanda tidak datang (tone dari §2.3), draf laporan lokal |
| Data | — | Repository palsu E80–E87 (KPT-150) |

---

## Pertanyaan terbuka (untuk kl-system-analyst / kl-api)

| # | Celah | Rekomendasi desainer |
|---|---|---|
| 1 | **Label tanda tidak datang** di STATUS_FLOW §6 masih usulan (v1.5 belum ditulis) | Pakai label PLAN-07 §4.2 apa adanya; app membaca `no_show.state_label` dari server agar perubahan kata tidak perlu rilis app |
| 2 | **Pembeli diblokir global: boleh mengisi keranjang?** PLAN-07 hanya menolak O1 | Sembunyikan tombol + dan tampilkan bar abu "Belum bisa memesan sampai …" di H32 (E04 `order_block` sudah diketahui app) — lebih jujur daripada membiarkan mengisi lalu ditolak di H43 |
| 3 | **Pembeli diblokir pedagang baru tahu di H40** (E31 identik, AT3-16) | Terima (menjaga kerahasiaan). Pastikan E60 dipanggil saat **Pesan** di H40 (sebelum H41/H42) supaya pembeli tidak sempat mengisi alamat. Usul: E60 `blocking_reason` memiliki pesan `blocking_message` dari server |
| 4 | **`DIBATALKAN_SEPIHAK` untuk alasan "Pembeli minta batal"** — menurut tabel AT7-30 semua O12 boleh dilaporkan | Jangan tawarkan `DIBATALKAN_SEPIHAK` bila `cancel_reason_code = PERMINTAAN_PEMBELI` (pembeli sendiri yang meminta); `PEDAGANG_TIDAK_DATANG` tetap boleh. Perlu ditulis di AT7-30 |
| 5 | **Foto laporan milik pembeli sendiri** — AT7-64 melarang path privat ke app; apakah pelapor boleh melihat ulang fotonya? | Rilis 1: tidak (hanya "2 foto terkirim"); hemat data & tanpa URL privat ke app |
| 6 | **Pedagang tidak punya "Laporan saya"** — E81 melayani scope `pedagang`, tetapi PLAN-07 §9.2 tidak punya layar | Rilis 1 cukup baris status di H54 + notifikasi `LAPORAN_SELESAI`; daftar H62 versi pedagang ditunda |
| 7 | **Dialog blokir dari H54 saat Menunggu** — AT7-21 "dialog menanyakan Tolak juga?" (dua dialog) | Satu dialog dengan **centang tercentang** "Tolak juga pesanan ini" (PR-01, satu pertanyaan) |
| 8 | **"Tolak & blokir" memakai alasan `LAINNYA`** — pembeli menerima "Pesanan ditolak: Lainnya" | Notifikasi pembeli untuk `LAINNYA` berbunyi netral "Pesanan ditolak pedagang. Coba pedagang lain di sekitar Anda." (tanpa kata "Lainnya") |
| 9 | **Catatan pesanan saya — jumlah ambang** ditampilkan ("Bila mencapai 2 …") | E87 menambah `threshold` dan `block_days` (dari parameter) agar teks tidak di-hardcode; bila `amn.blokir_tidak_datang = 0` kalimat ambang disembunyikan |
| 10 | **Sanggah lewat tombol notifikasi saat app tertutup & belum login** (token kedaluwarsa) | Buka H02 "Masuk dulu" lalu kembali ke H61 dengan jenis terpilih (pola gerbang PLAN-04) |

---

## Referensi

PLAN-07 AT7-01..AT7-64, E80–E87, §8, §9, U7-xx · PLAN-04 AT4-27, AT4-60..62 · STATUS_FLOW §1, §5, §6 · BP-10, SP-01 · USER_REQUIREMENTS UR-AMN-02/03/06..09, BR-AMN-03..05 · DECISION_LOG KPT-191..206 · DESIGN_SYSTEM v2.5 §2.3, §6.3.

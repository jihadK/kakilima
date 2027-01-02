# Changelog — KAKI LIMA

Semua perubahan penting dicatat di sini, mengikuti format [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/).
Kelompok: **Ditambahkan**, **Diubah**, **Diperbaiki**, **Dihapus**. Setiap entri merujuk ID rencana (`PLAN-*`), keputusan (`KPT-*`, [DECISION_LOG](doc/update-logs/DECISION_LOG.md)), dan bug (`BUG-*`, [BUG_LOG](doc/bugs-list/BUG_LOG.md)). Tanggal `YYYY-MM-DD`.
Belum ada rilis resmi; versi yang disebut di bawah adalah versi kontrak API (`web/kakilima/openapi/openapi.yaml`). Riwayat sebelum 2026-12-31 belum dicatat di berkas ini (lihat riwayat git dan DECISION_LOG).

## [Belum dirilis]

### 2027-01-02 — Keputusan pemilik produk (KPT-172..206)

#### Diubah

- **Laravel Rust naik dari 0.5.0 ke 0.7.0** (dikunci 0.7.0) agar login HP memakai Personal Access Token resmi. Upgrade mengikuti panduan resmi `docs/upgrade.md` bagian 0.6.0 dan 0.7.0, lalu uji regresi penuh. Batas tunggu token sampai 11 Jan 2027 dan rencana token buatan sendiri tidak berlaku lagi (KPT-172, menjalankan KPT-119).
- **MVP versi 1 = tonggak M3.** Isinya PLAN-01, PLAN-02a/02b, PLAN-03, PLAN-04 (04a dulu) dan PLAN-07, dan bisa dicoba lengkap di laptop (server lokal + dua APK). Open PO, Request, dan Laporan menyusul setelahnya. Urutan kerja: token → endpoint pedagang 02a/02b + PLAN-03 Tahap B → PLAN-04a → PLAN-07 → PLAN-04b (KPT-173).
- **PLAN-04 Pesanan langsung disetujui** (v1.1). Semua keputusan KP4-01..KP4-16 mengikuti rekomendasi analis, termasuk KP4-04b:
  - PLAN-04 dipecah menjadi **04a Inti pesanan** (L) dan **04b Pelengkap pesanan** (M), dalam satu dokumen dengan status terpisah di ROADMAP (KPT-174).
  - Lapak yang sedang tersembunyi dari peta tidak bisa dipesan (KPT-175).
  - Pesanan yang sudah masuk tetap bisa diterima walau pedagang sedang Istirahat atau sudah Berhenti Jualan, selama 5 menitnya belum habis (KPT-176).
  - Perhitungan tingkat penyelesaian diperbaiki (BR-AMN-06). Pembeli yang tidak datang dan pembatalan "Pembeli minta batal" tidak menurunkan nilai pedagang. Pengecualiannya: tanda tidak datang yang dihapus Admin dihitung sebagai kegagalan pedagang (KPT-177).
  - Pedagang boleh **membatalkan pesanan yang sudah Siap Diambil atau Sedang Diantar**, misalnya bila pembeli menelepon minta batal. Ini perluasan transisi O12, bukan status baru (KPT-178).
  - Nomor HP lawan transaksi terlihat sejak pesanan menunggu konfirmasi dan hilang setelah pesanan berakhir (KPT-179).
  - Pedagang ditanya "Pesanan ini sudah selesai?" 120 menit setelah menerima pesanan yang belum selesai. Dipakai parameter baru `pesanan.tanya_selesai_menit` (KPT-180).
  - Pembeli bisa melihat posisi pedagang saat pesanan Sedang Diantar. Geofence Mangkal dijeda selama mengantar. Dikerjakan di 04b (KPT-181).
  - Alamat favorit di rilis 1 cukup berupa "alamat terakhir" yang disimpan di HP (KPT-182).
  - Saat menolak dengan alasan "Barangnya habis", pedagang bisa sekaligus menandai produknya Habis (KPT-183).
  - Portal Admin mendapat W16 Daftar dan W17 Detail pesanan, hanya untuk melihat, ditarik dari PLAN-08. Admin tidak bisa mengubah status pesanan (KPT-184).
  - Alasan pembatalan oleh pedagang ditetapkan: Pembeli minta batal, Bahan/barang habis, Tidak sempat membuat, Tidak bisa mengantar, Lainnya (KPT-185).
  - Keranjang dibatasi maksimal 20 jenis barang, 1–99 per barang, dan total Rp1.000.000 (KPT-186).
  - Titik antar dan posisi di riwayat pesanan dihapus setelah 90 hari (KPT-187).
  - Uji lokal memakai polling dan kotak notifikasi tanpa FCM. OTP mode log dan nomor uji hanya boleh di `APP_ENV=local`. HP tersambung lewat `adb reverse` (KPT-188).
  - Pesanan mendapat satu catatan opsional untuk pedagang (KPT-189).
  - Hitung stok tetap masuk 04b dan tetap jadi fitur pertama yang dipotong bila jadwal terlambat (KPT-190).
- **PLAN-07 Anti pesanan fiktif disetujui** (v1.1). Semua keputusan KP7-01..KP7-16 mengikuti rekomendasi analis:
  - Tanda tidak datang yang sudah memicu satu blokir tidak dihitung lagi (KPT-191).
  - Blokir kedua dan seterusnya masuk tinjauan Admin dan tetap berlaku selama ditinjau (KPT-192).
  - Pembeli yang diblokir pedagang hanya melihat pesan netral, tanpa notifikasi (KPT-193), dan tidak melihat kontak lapak itu (KPT-194).
  - Laporan hanya bisa dibuat sampai 7 hari setelah pesanan berakhir. Dipakai parameter baru `amn.batas_lapor_hari` (KPT-195).
  - Jenis laporan tetap 5 (KPT-196). Foto bukti paling banyak 3 dan disimpan privat (KPT-197).
  - Pihak yang dilaporkan hanya diberi tahu bila ada tindakan terhadapnya (KPT-198).
  - Admin boleh memblokir pembeli langsung (KPT-199).
  - Target penanganan laporan 2 × 24 jam. Tanda tidak pernah aktif otomatis selama laporan belum diputuskan (KPT-200).
  - Tinjauan pedagang dilakukan manual oleh Admin (KPT-201). Peringatan hanya terlihat oleh Admin (KPT-202).
  - Pedagang bisa membuka sendiri blokir yang ia buat (KPT-203).
  - Pembeli bisa melihat catatan tidak datang miliknya (KPT-204).
  - Laporan dan bukti disimpan 1 tahun (KPT-205).
  - Keadaan tanda tidak datang dicatat sebagai atribut pesanan, bukan status baru (KPT-206).
- **STATUS_FLOW v1.5**, tanpa status baru:
  - O12 kini juga berlaku dari SIAP_DIAMBIL dan SEDANG_DIANTAR.
  - Ditambahkan catatan untuk O5, O9, O16, S2, dan S4.
  - Bagian baru §1.1 *Tanda tidak datang* (MASA_SANGGAH / DISANGGAH / BERLAKU / DIHAPUS) beserta labelnya di §6.
- USER_REQUIREMENTS diperbarui:
  - Kalimat BR-AMN-06 diperbaiki.
  - Ditambahkan tafsiran BR-AMN-03 (tanda terpakai, blokir kedua).
  - BR-PSN-05 dan UR-PSN-12 disesuaikan dengan O12 yang diperluas.
  - UR-AKN-06 menjadi "alamat terakhir", dan UR-PSN-08 dikerjakan di PLAN-04b.
  - Parameter ke-40 dan ke-41 ditambahkan, sehingga total menjadi **41 parameter**.
  - Keputusan dicatat sebagai R32–R34.
- ROADMAP v1.6:
  - Baris PLAN-04a dan PLAN-04b dipisah. PLAN-04 dan PLAN-07 berstatus *Disetujui*.
  - M3 ditandai sebagai MVP versi 1. Tidak ada tanggal tonggak yang diubah.
  - PLAN-03 Tahap C kini "token via Laravel Rust 0.7.0".
  - Ditambahkan urutan kerja menuju M3.
- Catatan keputusan ditambahkan ke BPMN BP-05, SP-01, BP-10, BP-09, dan BP-03.

### 2027-01-01 — Keputusan pemilik produk (KPT-135..158)

#### Diubah

- **PLAN-02 dipecah** menjadi PLAN-02a *Katalog, tempat & menu Dagangan* (M) dan PLAN-02b *Sesi & lokasi* (L), dalam satu dokumen dengan status terpisah di [ROADMAP](doc/project-plan/ROADMAP.md). Keduanya berstatus *Disetujui — implementasi dimulai (pra-token)* (KPT-135).
- PLAN-02, keputusan KP2-02..KP2-16 disetujui:
  - Foto produk boleh menyusul. Produk tanpa foto tampil dengan ilustrasi pengganti dan pengingat "Tambah foto agar pembeli tertarik". UR-KAT-01 berubah dari "1 foto wajib" menjadi "foto disarankan" (KPT-136).
  - Kategori per produk ditunda ke rilis 2. Rilis 1 cukup satu kategori per lapak (KPT-137).
  - Pedagang boleh mengubah sendiri foto lapak, pengaturan antar, dan tombol kontak. Nama usaha, kategori, dan tipe lapak hanya bisa diubah lewat Admin, dengan tombol "Minta ubah lewat Admin" (KPT-138).
  - Maksimal 10 tempat mangkal aktif per lapak. Bila penuh, tempat lama yang tidak terpakai dihapus otomatis (KPT-139).
  - Pertanyaan "Jualan di sini?" yang belum dijawab membuat sesi tetap berjalan sebagai Keliling sementara (KPT-140).
  - Mangkal berjadwal berakhir otomatis pada akhir jadwal ditambah `sesi.auto_selesai_menit`, tanpa parameter baru (KPT-141).
  - Jadwal boleh melewati tengah malam, dengan lama maksimal 24 jam (KPT-142).
  - Pengingat "Masih berjualan?" muncul 10 menit sebelum sesi berakhir otomatis (KPT-143).
  - Pedagang diberi tahu bila pinnya sedang tidak terlihat pembeli (KPT-144).
  - Admin boleh "Hentikan sesi" tanpa menonaktifkan lapak (KPT-145).
  - Riwayat event sesi disimpan 90 hari. Jejak lokasi Keliling tidak disimpan (KPT-146).
  - Pedagang mendapat notifikasi bila Admin mengubah lapaknya, paling sering 1 per 10 menit (KPT-147).
  - Nama tempat diambil dari geocoder bawaan HP, dengan cadangan nama kelurahan dari server. Tidak memakai layanan geocoding berbayar (KPT-148).
  - Saat Istirahat dalam mode Keliling, lokasi tetap dikirim (KPT-149).
  - Sebelum token login tersedia, pekerjaan dibatasi pada migration, domain, job, portal Admin, UI dengan data palsu, dan purwarupa lokasi. Tidak ada jalan pintas login di server (KPT-150).
- PLAN-03, detail layar U-1..U-7 disetujui:
  - Kelompok pedagang yang tidak berjualan diberi judul "Biasanya di sini" (KPT-151).
  - Label "Pedagang baru" hanya tampil di Detail Lapak (KPT-152).
  - Tombol Rute untuk pedagang yang tidak berjualan mengarah ke tempat pertama. Setiap kartu tempat punya tombol Rute sendiri (KPT-153).
  - Bila pedagang tidak punya posisi maupun tempat, tampil teks "Lokasi belum tersedia" (KPT-154).
  - Layar H15 mendapat langkah konfirmasi "Pakai Daerah Ini" dengan nama daerah buatan pembeli (opsional). Nama itu maksimal 40 huruf dan hanya disimpan di HP (KPT-155, KPT-156).
  - Sementara semua kategori memakai ikon toko umum. Juga disetujui: kartu ringkas saat pin diketuk, tombol bulat "lokasi saya", dan teks offline "Tidak ada internet. Menampilkan data terakhir." (KPT-157).
- **Foto lapak untuk pembeli** memakai salinan publik yang diperkecil, terpisah dari folder privat foto KTP. Pekerjaannya masuk PLAN-02a. Nanti E30/E31 mengisi URL foto dari salinan ini (KPT-158).

### 2026-12-31 — PLAN-03 Cari Tahap A (spec API 0.4.0, commit 1e64e9b)

#### Ditambahkan

- **E30 `GET /api/v1/sellers/nearby`, cari pedagang sekitar.** Endpoint ini publik, jadi tamu tanpa login bisa memakainya, dengan batas jelajah tamu. Pada Tahap A yang tampil adalah pedagang terverifikasi yang punya tempat mangkal tersimpan, dengan label "Biasanya di sini" (presence `USUAL`). Kata kunci mencari nama lapak dan kategori. Filter yang tersedia: kategori, radius, dan cara jualan (PLAN-03, KPT-121).
- **E31 `GET /api/v1/sellers/{id}`, Detail Lapak.** Tidak memuat nomor HP (PLAN-03 AT3-15).
- Spec OpenAPI **0.4.0**. Operasi baru E30–E33 dengan tag `Jelajah` dan kode error `KONTAK_TIDAK_TERSEDIA`. Yang aktif baru E30 dan E31. E32 (katalog) menunggu Tahap B, E33 (kontak) menunggu Tahap C dan token login. Operasi versi 0.3.1 tidak berubah.
- Seeder khusus dev/staging:
  - `demo_cari` berisi 11 lapak skenario di Bandung, Jakarta, Makassar (WITA), dan Jayapura (WIT).
  - `demo_cari_volume` berisi 10.000 lapak dan ± 13.000 tempat di Bandung (PLAN-03 DB3-3).
  - Keduanya tidak ikut `db:seed` bawaan.
- Uji kinerja E30 (PLAN-03 U3-30): radius 5 km pada 10.000 lapak dummy, p95 **30 ms** di laptop dev. Target ≤ 300 ms.

#### Diubah

- **Privasi pembeli:** lokasi pembeli dibulatkan ke 3 desimal (± 110 m) sebelum jarak dihitung. Koordinat pembeli tidak disimpan dan tidak dicatat ke log (KPT-132, AT3-17).

### 2026-12-31 — Perbaikan hasil review QA PLAN-01 (commit fb99400)

Status ketujuh bug: *Diperbaiki, menunggu verifikasi QA*.

#### Diperbaiki

- **BUG-001 (Tinggi).** Masalahnya: di belakang Nginx, semua klien terbaca dari satu IP, sehingga batas laju, throttle login Admin, dan IP audit tidak berlaku per klien. Perbaikannya: pengaturan baru `TRUSTED_PROXIES`, yang bawaannya tidak memercayai proxy apa pun. Tindak lanjut kl-devops: isi `TRUSTED_PROXIES` di server dan periksa konfigurasi Nginx.
- **BUG-002.** Di W04, mengaktifkan antar tanpa mengisi radius sekarang menyimpan radius kosong. Lapak itu lalu mengikuti parameter `pesanan.radius_antar_default_km`, bukan angka tetap 2 km.
- **BUG-003.** Di W08, nama kategori yang hanya berbeda spasi di tengah sekarang dianggap sama dan ditolak. Nama juga dirapikan sebelum disimpan.
- **BUG-004.** Kontak WhatsApp Admin yang belum diisi tidak lagi memunculkan peringatan palsu di log pada setiap panggilan E10 dan setiap simpan di W09.
- **BUG-005.** Bila kontak Admin kosong, pesan WhatsApp untuk pedagang baru berakhir dengan "Butuh bantuan? Balas pesan ini." dan tidak lagi dengan "WhatsApp Admin -.".
- **BUG-006.** Sepuluh kolom waktu di tabel bawaan framework diubah ke `timestamptz` lewat migration forward-only.
- **BUG-007.** Di W09, semua pesan tolak nilai angka sekarang menyebut rentang yang diizinkan.

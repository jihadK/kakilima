# KAKI LIMA — User Requirements

| | |
|---|---|
| Versi | 1.4 (stack teknis & dua app Android, keputusan K-03..K-10, K-12..K-16, RM-2, RM-3, T12, T13, keamanan pasca-insiden server; lihat 9.1 Q16–Q20, 9.2 R25–R31) |
| Tanggal | 2026-12-25 |
| Riwayat | 0.1 draft awal · 0.2 arti Open PO, COD, verifikasi pedagang · 0.3 rekap belanja Open PO, parameter sistem · 1.0 semua pertanyaan terbuka dikonfirmasi · 1.1 review BPMN: prinsip kesederhanaan pedagang, registrasi dibantu Admin, stok cukup Tersedia/Habis, lokasi usang disembunyikan, pencegahan pesanan fiktif, status pengerjaan disederhanakan · **1.2 review mockup: mode Keliling/Mangkal dapat diganti selama sesi (geofence, "Anda pindah tempat?"), label Berhenti Jualan / Lanjut, pesanan baru layar penuh, satu antrian pesanan di Beranda, alamat + patokan + Lihat Rute untuk pesanan diantar, 3 parameter baru · **1.3: OTP WhatsApp + cadangan SMS, tautan aplikasi lewat wa.me manual, zona waktu menyesuaikan lapak (WIB/WITA/WIT), tampil penyelesaian setelah ≥ 10 pesanan, kontak di Detail Lapak (bisa dimatikan), tawaran "Tidak bisa antar, bisa diambil" + sakelar "Bisa antar sekarang", 4 parameter baru** · **1.4: dua app Android (Pembeli & Pedagang, satu akun untuk keduanya), stack Laravel Rust + PostgreSQL + Inertia/React, ganti nomor HP lewat Admin, batas OTP & kontak Admin menjadi parameter, hitung stok tetap rilis 1, export Excel ke rilis 2, T12/T13 disetujui, aturan keamanan setelah insiden server dev (NFR-15)** · *pembaruan 1.4 (2027-01-02, R32–R34): BR-AMN-06 diperbaiki, tafsiran BR-AMN-03, BR-PSN-05 & UR-PSN-12 (O12 diperluas), UR-AKN-06 alamat terakhir, UR-PSN-08 di PLAN-04b, parameter ke-40 & ke-41 (total 41)* |
| Arsitektur | [doc/arsitektur/arsitektur-kakilima.html](../arsitektur/arsitektur-kakilima.html) (disetujui 2026-12-25) |
| Sumber | [USER_STORY.md](USER_STORY.md) (P1–P8 pembeli, D1–D6 pedagang) |
| Turunan | Alur status: [doc/bpmn/STATUS_FLOW.md](../bpmn/STATUS_FLOW.md) · Diagram proses: [doc/bpmn/](../bpmn/README.md) |

---

## 1. Ruang lingkup

**Masuk lingkup (rilis 1)**
- **Dua aplikasi Android** *(v1.4, Q16)*: **app Pembeli** dan **app Pedagang**. Satu nomor HP = satu akun; akun yang sama bisa masuk di kedua app (Q19).
- Portal web **Admin** (berjalan di browser, dilayani backend yang sama dengan API aplikasi; Q17).
- Lokasi pedagang secara live dan titik mangkal, katalog dagangan, pemesanan langsung (ambil sendiri / diantar), Open PO (pesanan untuk hari lain), request barang, notifikasi, laporan barang laris, pencegahan pesanan fiktif.

**Di luar lingkup (rilis 1)** *(Dikonfirmasi)*
- Pembayaran online / dompet digital / DP. Pembayaran **tunai / transfer langsung saat serah terima (COD)**, di luar aplikasi.
- Chat di dalam aplikasi (diganti tombol telepon/WhatsApp).
- Komisi/biaya platform.
- Rating & ulasan, multi-gerobak & karyawan dalam satu akun, aplikasi iOS → **rencana rilis 2**.
- Promo/voucher, kurir pihak ketiga.
- Ilustrasi per kategori dan usulan jadwal mangkal otomatis dari riwayat → **rencana rilis 2** *(v1.3, T7, T10)*. Rilis 1 memakai satu ilustrasi gerobak umum dan jadwal mangkal manual (opsional).
- Pengiriman otomatis tautan aplikasi (template WA/SMS) dan QR code untuk pedagang yang didaftarkan Admin *(v1.3, Q14)*.

### 1.1 Prinsip utama: sesimpel mungkin untuk pedagang *(Dikonfirmasi)*

Pedagang adalah orang awam yang belum tentu terbiasa dengan teknologi. Semua kebutuhan, alur, dan layar wajib mengikuti prinsip ini:

| # | Prinsip |
|---|---|
| PR-01 | Aksi harian (mulai jualan, terima pesanan, tandai habis, tandai selesai) cukup **1 ketukan** dari layar utama pedagang |
| PR-02 | Isian wajib seminimal mungkin. Yang tidak wajib disembunyikan di "Pengaturan lanjutan" dan **mati secara default** (mis. hitung stok angka, kuota Open PO) |
| PR-03 | Pedagang **boleh dibantu Admin**: didaftarkan, diisikan katalog awal, dan diatur lapaknya oleh Admin |
| PR-04 | Tombol besar, ikon + teks bahasa sehari-hari, tanpa istilah teknis. Pesanan baru berbunyi keras |
| PR-05 | Aplikasi tidak menghukum pedagang karena lupa menekan tombol; sistem mengingatkan dan memberi pilihan sederhana |

---

## 2. Aktor

| Aktor | Deskripsi | Aplikasi |
|---|---|---|
| **Pembeli** | Pengguna umum yang mencari pedagang dan memesan | Mobile |
| **Pedagang** | Pedagang kaki lima, tipe **keliling** (berpindah) atau **mangkal** (tetap di titik tertentu), atau keduanya. Selama berjualan dapat berganti mode Keliling / Mangkal kapan saja (v1.2). Diasumsikan awam teknologi | Mobile |
| **Admin** | Pengelola platform: mendaftarkan & mendampingi pedagang, verifikasi, data master, penanganan laporan, monitoring | Web |
| **Sistem** | Proses otomatis: batas waktu, menyembunyikan lokasi usang, pengingat, blokir otomatis, notifikasi push | Backend |

---

## 3. Glosarium

| Istilah | Arti |
|---|---|
| **Keliling** | Mode jualan berpindah-pindah; posisinya dikirim otomatis dari HP selama sesi berjualan |
| **Mangkal** | Mode jualan di titik tetap; titik diambil dari GPS saat memilih Mangkal dan disimpan sebagai *tempat mangkal* (nama tempat, patokan & foto opsional, jadwal opsional) |
| **Mode jualan** *(v1.2)* | Keliling atau Mangkal; atribut sesi berjualan yang dapat diganti pedagang dengan satu ketukan selama BERJUALAN. Bukan status |
| **Tipe lapak** | Keliling / Mangkal / Keduanya; cara jualan yang biasa, dipakai sebagai mode awal sesi pertama dan label profil |
| **Radius mangkal** *(v1.2)* | Lingkaran di sekitar tempat mangkal (`lokasi.mangkal_radius_m`). Keluar radius saat mode Mangkal → aplikasi bertanya "Anda pindah tempat?" |
| **Sesi berjualan** | Periode saat pedagang menekan "Mulai Jualan" sampai "Berhenti Jualan" |
| **Zona waktu lapak** *(v1.3)* | WIB / WITA / WIT lapak, diisi otomatis dari lokasi lapak; acuan semua jam yang terkait lapak (BR-WKT) |
| **Tawaran ambil sendiri** *(v1.3)* | Tawaran ke pembeli setelah pedagang menolak pesanan *Diantar* dengan alasan "Tidak bisa antar, bisa diambil"; satu ketukan membuat pesanan pengganti *Ambil sendiri* |
| **Bisa antar sekarang** *(v1.3)* | Sakelar sesi pedagang; bila mati, pilihan *Diantar* disembunyikan dari pembeli |
| **Pesanan langsung** | Pesanan untuk dipenuhi hari itu juga, secepatnya |
| **Open PO** | Pesanan untuk **hari tertentu di masa depan** (minimal besok) berisi satu atau beberapa produk dari katalog pedagang. Contoh: makanan A, B, C untuk besok; ikan tongkol + kangkung untuk hari Rabu |
| **Request barang** | Permintaan pembeli atas barang yang belum ada di katalog pedagang |
| **Ambil sendiri** | Pembeli datang ke titik mangkal / posisi pedagang |
| **Diantar** | Pedagang mengantar ke titik pembeli |
| **Rekam jejak pembeli** | Ringkasan yang dilihat pedagang: "Pembeli baru" atau "12 pesanan selesai · 1 kali tidak datang" |
| **Tingkat penyelesaian pedagang** | Persentase pesanan yang diterima pedagang dan berakhir *Selesai*; tampil di profil pedagang |

---

## 4. Kebutuhan fungsional

Format ID: `UR-<modul>-<nomor>`. Prioritas: **M** = Must (rilis 1), **S** = Should, **C** = Could.

### 4.1 Akun, registrasi & verifikasi (AKN)

| ID | Kebutuhan | Aktor | Prio | Ref |
|---|---|---|---|---|
| UR-AKN-01 | Pengguna masuk/mendaftar cukup dengan **nomor HP + kode OTP** dan nama. Satu nomor HP = satu akun | Pembeli, Pedagang | M | — |
| UR-AKN-02 | **Didaftarkan Admin (jalur utama pedagang):** Admin mengisi data pedagang di portal web (nomor HP, nama, nama usaha, kategori, tipe keliling/mangkal, foto lapak, titik mangkal, opsi antar). Akun langsung berstatus **TERVERIFIKASI**; pedagang menerima pesan WhatsApp berisi tautan unduh aplikasi dan cara masuk, lalu cukup login dengan nomor HP + OTP. *(v1.3, Q14)* Pesan dikirim **manual oleh Admin**: setelah menyimpan, portal menampilkan tombol "Kirim lewat WhatsApp" yang membuka wa.me ke nomor pedagang dengan pesan terisi; Admin menekan kirim sendiri. Tanpa QR code dan tanpa pengiriman otomatis di rilis 1 | Admin, Pedagang | M | D1, D2 |
| UR-AKN-03 | **Daftar sendiri:** pedagang mengisi data minimal (nama usaha, kategori, keliling/mangkal, foto lapak, foto KTP). Status *Menunggu Verifikasi* dan belum tampil ke pembeli sampai disetujui Admin | Pedagang | M | — |
| UR-AKN-04 | Admin dapat menyetujui, menolak (dengan alasan), menonaktifkan, dan mengaktifkan kembali pedagang | Admin | M | — |
| UR-AKN-05 | Pedagang yang ditolak dapat memperbaiki data dan mengajukan ulang | Pedagang | M | — |
| UR-AKN-06 | Pembeli dapat menyimpan alamat/titik antar favorit. *(KPT-182, 2027-01-02)* Rilis 1 cukup **"alamat terakhir"**: setelah pesanan *Diantar* terkirim, alamat + patokan + pin disimpan **hanya di HP** dan ditawarkan di checkout berikutnya ("Pakai alamat terakhir"); tanpa daftar favorit/tabel alamat di server. Dikerjakan di PLAN-04b | Pembeli | S | P6 |

### 4.2 Katalog dagangan (KAT)

| ID | Kebutuhan | Aktor | Prio | Ref |
|---|---|---|---|---|
| UR-KAT-01 | Pedagang dapat menambah, mengubah, dan menghapus produk. Wajib: **nama, harga**. **Foto disarankan, boleh menyusul** *(KPT-136, 2027-01-01; sebelumnya "1 foto wajib")*: produk tanpa foto tetap tampil dengan ilustrasi pengganti + pengingat "Tambah foto". Opsional: satuan, deskripsi, foto tambahan. Kategori per produk ditunda ke rilis 2 (KPT-137) | Pedagang | M | D2 |
| UR-KAT-02 | **Ketersediaan cukup dengan geser tombol Tersedia / Habis** langsung dari daftar produk, tanpa input jumlah stok *(Dikonfirmasi)*. Daftar produk ada di menu bawah **Dagangan**; Beranda pedagang hanya menampilkan satu baris ringkas ("4 tersedia · 1 habis — Ubah") *(v1.2, R8)* | Pedagang | M | D2, D5 |
| UR-KAT-03 | *Pengaturan lanjutan (default mati):* pedagang dapat menyalakan **hitung stok** per produk. Bila menyala, stok berkurang otomatis saat pesanan diterima dan produk otomatis *Habis* saat stok 0 | Pedagang | C | D5 |
| UR-KAT-04 | Produk *Habis* tetap tampil di katalog (abu-abu) tetapi tidak dapat dipesan langsung | Sistem | M | P4 |
| UR-KAT-05 | Pedagang dapat menyalakan **Terima Open PO** untuk lapaknya; default: semua produk ikut, batas pemesanan H-1 pukul 20.00. *Pengaturan lanjutan:* hari yang dilayani, jam serah terima, produk yang tidak ikut, kuota per hari | Pedagang | M | D4 |
| UR-KAT-06 | Pembeli dapat melihat katalog pedagang: foto, harga, Tersedia/Habis, deskripsi | Pembeli | M | P4 |
| UR-KAT-07 | Admin dapat mengelola data master kategori (nama, ikon) dan menyembunyikan produk yang melanggar | Admin | M | — |

### 4.3 Lokasi & sesi berjualan (LOK)

| ID | Kebutuhan | Aktor | Prio | Ref |
|---|---|---|---|---|
| UR-LOK-01 | Pedagang menekan satu tombol besar **Mulai Jualan** / **Berhenti Jualan** (ringkas: "Berhenti"). Label "Selesai Jualan" tidak dipakai agar tidak tertukar dengan tombol pesanan "Selesai" *(v1.2, R15)* | Pedagang | M | D1 |
| UR-LOK-02 | Mode Keliling: selama sesi, aplikasi mengirim posisi GPS otomatis (BR-LOK-01); pedagang tidak perlu melakukan apa pun | Sistem | M | D1, P1 |
| UR-LOK-03 | Mangkal *(diubah v1.2)*: titik diambil dari **GPS saat itu**. Bila tempat belum tersimpan, muncul lembar **"Mangkal di sini?"** berisi nama tempat (terisi otomatis dari alamat, bisa diubah) dan tombol "Ya, mangkal di sini"; patokan dan foto tempat opsional. Tempat tersimpan + jadwal (opsional, diisi pedagang atau Admin) dipakai untuk info **"Biasanya di sini"** ke pembeli dan untuk pilihan otomatis. Saat **Mulai Jualan**, tempat tersimpan terdekat dipilih otomatis; bila posisi jauh dari semua tempat tersimpan, sistem bertanya **"Jualan di sini?"** (BR-LOK-09) | Pedagang, Admin | M | D1, P3 |
| UR-LOK-04 | Pedagang dapat menekan "Saya di sini sekarang" untuk memperbarui lokasi secara manual | Pedagang | S | D1 |
| UR-LOK-05 | Pedagang keliling yang posisinya **tidak diperbarui** melewati batas waktu **tidak ditampilkan** ke pembeli, dan muncul lagi otomatis saat posisi kembali terkirim. Sesi diakhiri otomatis bila terlalu lama (BR-LOK-02/03) *(Dikonfirmasi)* | Sistem | M | P1 |
| UR-LOK-06 | Pedagang dapat menandai **Istirahat** (tetap tampil, tidak menerima pesanan langsung); saat istirahat tombol berubah menjadi **Lanjut** *(v1.2)* | Pedagang | S | — |
| UR-LOK-07 | *(baru v1.2, R11)* Selama BERJUALAN pedagang dapat **berganti mode Keliling / Mangkal kapan saja dengan satu ketukan** lewat kontrol segmen dua pilihan (bukan satu tombol yang labelnya berganti). Teks status: "Sedang mangkal di {nama tempat}" / "Sedang keliling · lokasi terkirim baru saja". Berlaku untuk semua tipe lapak, termasuk Keduanya | Pedagang | M | D1 |
| UR-LOK-08 | *(baru v1.2, R12)* Mode Mangkal: pengiriman GPS berkala berhenti dan aplikasi memasang **geofence** dengan radius `lokasi.mangkal_radius_m`. Saat keluar radius, notifikasi **"Anda pindah tempat?"** dengan tiga tombol berbobot sama: **[Mangkal di Sini] [Keliling] [Berhenti Jualan]**. Bila tidak dijawab dalam `lokasi.pindah_sembunyi_menit`, pin disembunyikan dari peta **tanpa hukuman** (PR-05) dan tampil lagi begitu dijawab (BR-LOK-08) | Sistem, Pedagang | M | D1, P1, P3 |
| UR-LOK-09 | *(baru v1.2, R13)* Izin lokasi latar ("Izinkan sepanjang waktu") diminta **sekali** saat pertama memilih Mangkal, dengan penjelasan sederhana. Bila ditolak, pedagang tetap bisa berjualan; posisi hanya dicek saat aplikasi dibuka dan saat ada pesanan masuk (BR-LOK-10) | Pedagang, Sistem | M | D1 |

### 4.4 Pencarian & peta (CARI)

| ID | Kebutuhan | Aktor | Prio | Ref |
|---|---|---|---|---|
| UR-CARI-01 | Pembeli melihat peta berisi pedagang di sekitar lokasinya; pin membedakan *keliling* dan *mangkal* **sesuai mode sesi saat ini** *(v1.2)*. Hanya pedagang dengan lokasi terkini yang tampil (BR-LOK-02, BR-LOK-08) | Pembeli | M | P1, P3 |
| UR-CARI-02 | Pin/kartu pedagang menampilkan nama, kategori, jarak, status (berjualan/istirahat), tingkat penyelesaian | Pembeli | M | P1 |
| UR-CARI-03 | Pembeli dapat mencari dengan kata kunci (nama pedagang / produk, mis. "bakso") dan filter kategori, radius, keliling/mangkal, "bisa diantar", "terima Open PO" | Pembeli | M | P2 |
| UR-CARI-04 | Hasil pencarian tersedia sebagai peta dan daftar yang diurutkan berdasarkan jarak | Pembeli | M | P2 |
| UR-CARI-05 | Pembeli dapat melihat titik mangkal dan jadwal pedagang meskipun pedagang sedang tidak berjualan, ditampilkan sebagai **"Biasanya di sini"** (nama tempat, patokan, foto bila ada, jadwal bila diisi) *(v1.2)* | Pembeli | M | P3 |
| UR-CARI-06 | Pembeli dapat menyimpan pedagang favorit dan diberi notifikasi saat pedagang favorit mulai berjualan di dekatnya | Pembeli | C | P1 |
| UR-CARI-07 | Pembeli dapat membuka navigasi (Google Maps) ke posisi pedagang | Pembeli | S | P3, P6 |
| UR-CARI-08 | *(baru v1.3, R22)* Detail Lapak menampilkan tombol **telepon / WhatsApp** pedagang meskipun belum ada pesanan. Pedagang dapat mematikannya di Pengaturan Lapak (**default tampil**). Nomor pembeli tetap tidak pernah terlihat di luar pesanan aktif | Pembeli, Pedagang | M | P1, P4 |

### 4.5 Pesanan langsung (PSN)

| ID | Kebutuhan | Aktor | Prio | Ref |
|---|---|---|---|---|
| UR-PSN-01 | Pembeli memasukkan produk ke keranjang. Satu keranjang = satu pedagang | Pembeli | M | P6 |
| UR-PSN-02 | Saat checkout pembeli memilih **Ambil sendiri** atau **Diantar**. Pilihan *Diantar* **tidak muncul** bila pedagang tidak melayani antar, sakelar "Bisa antar sekarang" mati, atau pembeli di luar radius antar (BR-PSN-03) *(v1.3)* | Pembeli | M | P6, D3 |
| UR-PSN-03 | Untuk *Diantar*, pembeli menentukan titik antar (pin + detail alamat + **patokan** opsional + catatan). Pesanan menyimpan **salinan** alamat, patokan, dan koordinat saat dibuat (BR-PSN-09) *(v1.2)* | Pembeli | M | P6 |
| UR-PSN-04 | Pembeli melihat ringkasan (item, ongkir, total, bayar COD) sebelum mengirim | Pembeli | M | P6 |
| UR-PSN-05 | Pesanan baru berbunyi di HP pedagang dan tampil dengan **rekam jejak pembeli**; pedagang menekan **Terima** atau **Tolak** (pilih alasan dari daftar, tanpa mengetik) dalam batas waktu. *(v1.2, R10)* Pesanan baru tampil **layar penuh** dengan suara + getar di mana pun pedagang berada, berisi rekam jejak pembeli, isi pesanan, total, cara terima, alamat bila diantar, hitung mundur besar, dan tombol besar **Tolak / Terima**. Layar boleh ditutup dengan X; pesanan tetap ada di antrian Beranda ("Pesanan tetap ada di Beranda") | Pedagang | M | D3 |
| UR-PSN-06 | **Status pengerjaan dengan ketukan minimal** *(Dikonfirmasi)*: setelah *Terima*, status otomatis **Sedang Disiapkan**. Pedagang lalu cukup menekan satu tombol: **Siap Diambil** / **Antar Sekarang**, kemudian **Selesai**. Jika pembeli sudah ada di depan gerobak, pedagang boleh langsung menekan **Selesai** | Pedagang | M | D3, P7 |
| UR-PSN-07 | Pembeli melihat status pesanan dan riwayatnya secara real-time (push + refresh) | Pembeli | M | P7 |
| UR-PSN-08 | Untuk pesanan *Diantar*, pembeli melihat posisi pedagang di peta selama *Sedang Diantar*. *(KPT-181, 2027-01-02)* Tetap rilis 1, dikerjakan di **PLAN-04b**: posisi terakhir saja (tanpa jejak), hanya untuk pembeli pesanan itu, dan geofence Mangkal dijeda selama mengantar. Kandidat potong **kedua** bila jadwal terlambat (setelah hitung stok) | Pembeli | S | P7 |
| UR-PSN-09 | Pembeli dapat membatalkan hanya selama *Menunggu Konfirmasi*. Setelah diterima, pembatalan harus lewat pedagang (telepon/WA) agar pedagang tidak rugi bahan | Pembeli | M | P7 |
| UR-PSN-10 | Pedagang dapat menandai **Tidak Datang / Tidak Ditemui** (status *Gagal*) | Pedagang | M | D3 |
| UR-PSN-11 | Pembeli & pedagang dapat menelepon / WhatsApp satu sama lain dari halaman pesanan aktif | Pembeli, Pedagang | M | — |
| UR-PSN-12 | *(baru v1.2, R9, R17)* Beranda pedagang **tanpa tab**, berisi **satu antrian pesanan** yang diurutkan paling mendesak: *Menunggu Konfirmasi* (sisa waktu tersedikit dulu, dengan hitung mundur) lalu *Sedang Disiapkan* (terlama dulu). Setiap kartu hanya menampilkan tombol **langkah berikutnya**. Kartu *Sedang Disiapkan* memuat tautan kecil **"Batalkan pesanan"** (mengikuti alasan BR-PSN-05); *(KPT-178, 2027-01-02)* tautan yang sama juga ada di kartu *Siap Diambil* dan *Sedang Diantar*. Kartu sesi mengecil menjadi satu baris saat layar digulir | Pedagang | M | D3 |
| UR-PSN-13 | *(baru v1.2, R16)* Kartu pesanan *Diantar* di sisi pedagang menampilkan baris berikon antar "Diantar · 1,2 km", alamat terdaftar / titik antar (maksimal 2 baris), "Patokan: …" bila ada, dan tombol sekunder **"Lihat Rute"** yang membuka Google Maps ke titik antar. Pesanan *Ambil sendiri* tetap satu baris tanpa alamat | Pedagang | M | D3 |
| UR-PSN-14 | *(baru v1.3, R23)* **Tidak bisa antar, bisa diambil:** untuk pesanan langsung *Diantar*, pedagang dapat menekan **Tolak** dengan alasan "Tidak bisa antar, bisa diambil". Pembeli menerima notifikasi "{Lapak} tidak bisa mengantar sekarang, tapi pesanan bisa diambil di lapak ({jarak})" dengan tombol **[Ambil Sendiri] [Tidak jadi]**. *Ambil Sendiri* membuat **pesanan baru** berisi barang yang sama dengan cara terima *Ambil sendiri* dalam satu ketukan (tanpa memilih menu lagi), tertaut ke pesanan asal, lalu masuk ke pedagang sebagai *Menunggu Konfirmasi* (BR-PSN-11) | Pedagang, Pembeli, Sistem | M | D3, P6 |
| UR-PSN-15 | *(baru v1.3, R23)* Selama sesi, pedagang yang melayani antar dapat menyalakan/mematikan sakelar **"Bisa antar sekarang"** dengan satu ketukan (setiap Mulai Jualan kembali ke pengaturan lapak "Melayani antar"). Bila mati, pilihan *Diantar* tidak muncul bagi pembeli | Pedagang | M | D3 |

### 4.6 Open PO (PO)

| ID | Kebutuhan | Aktor | Prio | Ref |
|---|---|---|---|---|
| UR-PO-01 | Pembeli membuat Open PO berisi **satu atau beberapa produk** untuk **tanggal tertentu** (besok atau hari lain), memilih jam serah terima, metode (ambil/antar), dan catatan | Pembeli | M | P5 |
| UR-PO-02 | Sistem hanya menawarkan tanggal & jam yang sesuai pengaturan pedagang | Sistem | M | P5, D4 |
| UR-PO-03 | Pedagang menerima atau menolak Open PO (dengan melihat rekam jejak pembeli); yang diterima berstatus *Terjadwal* | Pedagang | M | D4 |
| UR-PO-04 | Pedagang melihat daftar Open PO per tanggal | Pedagang | M | D4 |
| UR-PO-05 | Sistem mengirim pengingat ke pembeli (dengan tombol *Batalkan* bila tidak jadi) dan ke pedagang sebelum hari H | Sistem | M | P5, D4 |
| UR-PO-06 | Pada hari H, pedagang cukup menekan **Siap Diambil** / **Antar Sekarang**, lalu **Selesai** (atau langsung **Selesai**) | Pedagang | M | D4 |
| UR-PO-07 | Pembeli dapat membatalkan Open PO sampai batas pemesanan tanpa sanksi | Pembeli | M | P5 |
| UR-PO-08 | Ketersediaan Open PO terpisah dari status hari ini: produk yang hari ini *Habis* tetap dapat dipesan untuk hari lain | Sistem | M | P5 |
| UR-PO-09 | **Rekap belanja otomatis** *(Dikonfirmasi)*: saat batas pemesanan tiba, pedagang menerima notifikasi berisi total per produk (mis. "tongkol 5 kg, kangkung 12 ikat") dan daftar per pembeli (nama, rekam jejak, item, jam, ambil/antar, titik antar). Bisa dibuka tanpa internet dan dibagikan via WhatsApp/cetak | Sistem, Pedagang | M | D4, D5 |
| UR-PO-10 | Jika Open PO hari H belum ditandai Selesai/Tidak Datang beberapa jam setelah jam serah terima, sistem menanyakan pedagang dengan dua tombol: **Sudah Selesai** / **Pembeli Tidak Datang** | Sistem, Pedagang | M | D4 |

### 4.7 Request barang (REQ)

| ID | Kebutuhan | Aktor | Prio | Ref |
|---|---|---|---|---|
| UR-REQ-01 | Dari halaman pedagang, pembeli mengajukan request barang: nama barang, jumlah, foto contoh (opsional), waktu diinginkan, metode | Pembeli | M | P8 |
| UR-REQ-02 | Pedagang menekan **Tolak** atau **Sanggup** dengan mengisi harga (dan perkiraan waktu bila berbeda) | Pedagang | M | D6 |
| UR-REQ-03 | Pembeli **Setuju** (otomatis menjadi pesanan *Sedang Disiapkan*, atau *Terjadwal* bila untuk hari lain) atau **Tidak Jadi** | Pembeli | M | P8 |
| UR-REQ-04 | Request/tawaran yang tidak dijawab dalam batas waktu otomatis *Kedaluwarsa* | Sistem | M | P8 |
| UR-REQ-05 | Saat menyetujui, pedagang dapat sekaligus menambahkan barang tersebut ke katalog (satu centang) | Pedagang | S | D2, D6 |
| UR-REQ-06 | Pembeli dan pedagang melihat daftar request beserta statusnya | Pembeli, Pedagang | M | P8, D6 |

### 4.8 Laporan pedagang (LAP)

| ID | Kebutuhan | Aktor | Prio | Ref |
|---|---|---|---|---|
| UR-LAP-01 | Pedagang melihat daftar produk beserta status Tersedia/Habis (dan jumlah stok bila hitung stok menyala) | Pedagang | M | D5 |
| UR-LAP-02 | Pedagang melihat **barang terlaris** (jumlah terjual dari pesanan *Selesai*) untuk hari ini, 7 hari, 30 hari, dalam bentuk daftar peringkat sederhana. Batas "hari" mengikuti zona waktu lapak (BR-WKT-03) | Pedagang | M | D5 |
| UR-LAP-03 | Pedagang melihat ringkasan: jumlah pesanan selesai dan omzet per periode | Pedagang | S | D5 |

### 4.9 Notifikasi (NTF)

| ID | Kebutuhan | Aktor | Prio |
|---|---|---|---|
| UR-NTF-01 | Push notifikasi untuk: pesanan baru, perubahan status, tawaran ambil sendiri (dengan tombol [Ambil Sendiri] [Tidak jadi], v1.3), Open PO baru/diterima/ditolak, pengingat & rekap Open PO, request & tawaran, hasil verifikasi, blokir/peringatan, hasil laporan masalah | Semua | M |
| UR-NTF-02 | Daftar notifikasi di dalam aplikasi | Pembeli, Pedagang | M |
| UR-NTF-03 | Pesanan baru di HP pedagang berbunyi dengan nada khusus yang keras dan berulang sampai dibuka. *(v1.2)* Dikirim sebagai notifikasi **prioritas tinggi** yang membuka layar penuh (full-screen intent) atau, bila tidak diizinkan sistem, heads-up dengan bunyi berulang (UR-PSN-05) | Pedagang | M |
| UR-NTF-04 | *(baru v1.2)* Notifikasi "Anda pindah tempat?" berupa heads-up dengan tiga tombol aksi yang dapat dijawab langsung dari notifikasi tanpa membuka aplikasi (UR-LOK-08) | Pedagang | M |

### 4.10 Pencegahan pesanan fiktif & perlindungan kedua pihak (AMN)

| ID | Kebutuhan | Aktor | Prio | Melindungi |
|---|---|---|---|---|
| UR-AMN-01 | Pedagang melihat **rekam jejak pembeli** pada setiap pesanan, Open PO, request, dan rekap belanja | Pedagang | M | Pedagang |
| UR-AMN-02 | Pembeli yang sering **tidak datang** otomatis diblokir memesan sementara (BR-AMN-03), dan diberi tahu alasannya | Sistem | M | Pedagang |
| UR-AMN-03 | Pedagang dapat **memblokir** pembeli tertentu dari lapaknya (satu ketukan dari halaman pesanan) | Pedagang | M | Pedagang |
| UR-AMN-04 | Pembeli baru dibatasi jumlah dan nilai Open PO aktifnya (BR-AMN-02) | Sistem | M | Pedagang |
| UR-AMN-05 | Profil pedagang menampilkan **tingkat penyelesaian** (mis. "95% pesanan selesai"). *(v1.3, R22)* Angka baru ditampilkan setelah pedagang menerima minimal `amn.tampil_penyelesaian_min_pesanan` (10) pesanan; sebelumnya tampil **"Pedagang baru"** | Pembeli | M | Pembeli |
| UR-AMN-06 | Pembeli dapat menekan **Laporkan Masalah** pada pesanan (pedagang tidak datang, pesanan dibatalkan sepihak, ditandai tidak datang padahal sudah datang, barang tidak sesuai) | Pembeli | M | Pembeli |
| UR-AMN-07 | Saat pedagang menandai *Tidak Datang*, pembeli menerima notifikasi dengan tombol **"Saya sudah datang, laporkan"** dalam batas waktu sanggah | Pembeli | M | Pembeli |
| UR-AMN-08 | Pedagang dapat melaporkan pembeli (iseng, alamat palsu) dari halaman pesanan | Pedagang | S | Pedagang |
| UR-AMN-09 | Admin menangani laporan di portal: lihat riwayat status, waktu, dan posisi pedagang saat menandai status; lalu memutuskan (hapus catatan *tidak datang* pembeli, beri peringatan, blokir pembeli, nonaktifkan pedagang) | Admin | M | Keduanya |

### 4.11 Admin (ADM)

| ID | Kebutuhan | Aktor | Prio |
|---|---|---|---|
| UR-ADM-01 | Login admin, kelola akun admin | Admin | M |
| UR-ADM-02 | Dashboard: pedagang terdaftar/aktif berjualan, pesanan hari ini per status, antrian verifikasi, laporan masalah terbuka | Admin | M |
| UR-ADM-03 | **Daftarkan pedagang** atas nama pedagang (UR-AKN-02) dan **dampingi**: isi/ubah katalog, titik mangkal, dan pengaturan lapak atas nama pedagang (termasuk **mengoreksi zona waktu lapak**, v1.3); setiap perubahan tercatat "oleh Admin" | Admin | M |
| UR-ADM-04 | Antrian verifikasi pedagang yang mendaftar sendiri | Admin | M |
| UR-ADM-05 | Kelola pengguna: cari, lihat detail & rekam jejak, nonaktifkan/aktifkan, buka blokir | Admin | M |
| UR-ADM-06 | Kelola kategori dagangan | Admin | M |
| UR-ADM-07 | Lihat & cari pesanan, Open PO, request; **tangani laporan masalah** (UR-AMN-09) | Admin | M |
| UR-ADM-08 | Peta sebaran pedagang yang sedang berjualan | Admin | S |
| UR-ADM-09 | Menu **Pengaturan Sistem**: mengubah parameter (tabel 5.1) dengan validasi rentang dan riwayat perubahan | Admin | M |
| UR-ADM-10 | Laporan: pertumbuhan pengguna, transaksi per kategori/wilayah, pedagang/pembeli bermasalah, export Excel | Admin | S |

---

## 5. Aturan bisnis

Angka pada aturan di bawah disimpan sebagai **parameter sistem** (tabel 5.1) yang dapat diubah Admin melalui menu *Pengaturan Sistem* (UR-ADM-09) tanpa ubah kode. *(Dikonfirmasi)*

### 5.1 Parameter sistem (nilai awal)

| Kode parameter | Arti | Nilai awal | Dipakai di |
|---|---|---|---|
| `lokasi.interval_kirim_detik` | Interval HP pedagang keliling mengirim posisi | 30 detik | BR-LOK-01 |
| `lokasi.jarak_kirim_meter` | Kirim posisi lebih awal bila sudah berpindah sejauh ini | 50 m | BR-LOK-01 |
| `lokasi.sembunyi_menit` | Pedagang keliling disembunyikan dari peta bila posisi tidak diperbarui | 10 menit | BR-LOK-02 |
| `lokasi.mangkal_radius_m` *(v1.2)* | Radius geofence tempat mangkal; keluar radius → "Anda pindah tempat?". Juga jarak maksimal untuk memilih otomatis tempat tersimpan saat Mulai Jualan. **Minimum 100 m** | 150 m | BR-LOK-06, 08, 09 |
| `lokasi.pindah_sembunyi_menit` *(v1.2, disetujui v1.3)* | Pin pedagang mangkal disembunyikan bila "Anda pindah tempat?" tidak dijawab selama ini (rentang 2–30 menit) | 5 menit | BR-LOK-08 |
| `sesi.auto_selesai_menit` | Sesi berjualan diakhiri otomatis bila tidak ada pembaruan | 60 menit | BR-LOK-03 |
| `sesi.mangkal_maks_jam` *(v1.2, disetujui v1.3)* | Sesi mangkal di tempat **tanpa jadwal** diakhiri otomatis setelah sekian jam sejak mode Mangkal terakhir dipilih (rentang 4–18 jam) | 12 jam | BR-LOK-03 |
| `pesanan.batas_respons_menit` | Waktu pedagang untuk terima/tolak pesanan langsung | 5 menit | BR-PSN-02 |
| `pesanan.radius_antar_default_km` | Radius antar default (pedagang boleh mengubah) | 2 km | BR-PSN-03 |
| `pesanan.tunggu_ambil_menit` | Lama menunggu pembeli sebelum tombol *Tidak Datang* aktif | 30 menit | BR-PSN-06 |
| `pesanan.maks_menunggu_per_pembeli` | Maksimal pesanan *Menunggu Konfirmasi* per pembeli | 3 | BR-PSN-07 |
| `pesanan.tawaran_ambil_menit` *(v1.3; disetujui v1.4, T12)* | Masa berlaku tawaran "bisa diambil" setelah pedagang menolak dengan alasan *Tidak bisa antar, bisa diambil* (rentang 5–60 menit); tawaran juga gugur bila pedagang tidak lagi BERJUALAN. Hanya untuk pesanan LANGSUNG (T13) | 15 menit | BR-PSN-11 |
| `po.batas_pesan_default` | Batas pemesanan Open PO default, **jam setempat lapak** | H-1 pukul 20.00 | BR-PO-01, 06 |
| `po.maks_hari_kedepan` | Open PO paling jauh berapa hari ke depan | 7 hari | BR-PO-01 |
| `po.batas_respons_jam` | Waktu pedagang merespons Open PO | 12 jam | BR-PO-04 |
| `po.batas_respons_sebelum_jam` | …atau paling lambat sekian jam sebelum jam serah terima | 3 jam | BR-PO-04 |
| `po.pengingat_pembeli` | Waktu pengingat pembeli (dengan tombol Batalkan), **jam setempat lapak** | H-1 pukul 17.00 | BR-PO-08 |
| `po.pengingat_pedagang` *(v1.3; disetujui v1.4, T12)* | Jam pengingat pedagang pada pagi hari H, **jam setempat lapak** (rentang 04.00–10.00). Sebelumnya hanya "pagi hari H" tanpa angka | Hari H pukul 06.00 | BR-PO-08 |
| `po.tanya_selesai_jam` | Sistem menanyakan pedagang bila Open PO belum diselesaikan sekian jam setelah jam serah terima | 2 jam | BR-PO-09 |
| `request.batas_respons_jam` | Waktu pedagang menjawab request | 24 jam | BR-REQ-02 |
| `request.batas_konfirmasi_jam` | Waktu pembeli menyetujui tawaran | 24 jam | BR-REQ-03 |
| `request.maks_aktif_per_pedagang` | Maksimal request aktif pembeli ke satu pedagang | 3 | BR-REQ-01 |
| `cari.radius_default_km` | Radius awal peta pembeli | 3 km | UR-CARI-01 |
| `amn.po_maks_aktif_pembeli_baru` | Maksimal Open PO aktif untuk pembeli tanpa pesanan selesai | 1 | BR-AMN-02 |
| `amn.po_maks_nilai_pembeli_baru` | Maksimal total nilai Open PO aktif pembeli baru | Rp100.000 | BR-AMN-02 |
| `amn.blokir_tidak_datang` | Jumlah *Tidak Datang* dalam periode hitung sebelum **pembeli** diblokir otomatis; `0` = blokir otomatis dimatikan | 2 | BR-AMN-03 |
| `amn.periode_hitung_hari` | Periode hitung *Tidak Datang* (hari ke belakang) | 30 hari | BR-AMN-03 |
| `amn.lama_blokir_hari` | Lama blokir otomatis | 7 hari | BR-AMN-03 |
| `amn.batas_sanggah_jam` | Waktu pembeli menyanggah tanda *Tidak Datang* | 24 jam | BR-AMN-05 |
| `amn.tinjau_penyelesaian_persen` | Pedagang ditinjau Admin bila tingkat penyelesaian di bawah nilai ini | 70% | BR-AMN-07 |
| `amn.tinjau_min_pesanan` | …dengan minimal jumlah pesanan diterima (30 hari) | 10 | BR-AMN-07 |
| `amn.tampil_penyelesaian_min_pesanan` *(v1.3, T5)* | Tingkat penyelesaian baru ditampilkan ke pembeli setelah pedagang menerima minimal sekian pesanan; sebelumnya "Pedagang baru" (rentang 1–50) | 10 | BR-AMN-06 |
| `otp.berlaku_menit` *(v1.4, K-03)* | Masa berlaku kode OTP (rentang 2–10) | 5 menit | UR-AKN-01 |
| `otp.jeda_kirim_ulang_detik` *(v1.4, K-03)* | Jeda sebelum boleh minta kode lagi (30–300) | 60 detik | UR-AKN-01 |
| `otp.maks_kirim_per_jam` *(v1.4, K-03)* | Maksimal permintaan kode per nomor per jam (3–10) | 5 | UR-AKN-01 |
| `otp.maks_kirim_per_hari` *(v1.4, K-03)* | Maksimal permintaan kode per nomor per hari (5–20) | 10 | UR-AKN-01 |
| `otp.maks_salah_per_kode` *(v1.4, K-03)* | Kode hangus setelah salah sekian kali (3–10) | 5 | UR-AKN-01 |
| `otp.kunci_menit` *(v1.4, K-03)* | Lama nomor dikunci setelah terlalu banyak kode salah (15–120) | 30 menit | UR-AKN-01 |
| `kontak.wa_admin` *(v1.4, K-13)* | Nomor WhatsApp bantuan Admin yang ditampilkan di aplikasi & pesan wa.me | diisi saat deploy | UR-ADM-03, BR-AKN |
| `pesanan.tanya_selesai_menit` *(ke-40; 2027-01-02, KPT-180)* | Sistem menanyakan pedagang "Pesanan ini sudah selesai?" bila pesanan langsung belum final sekian menit setelah diterima; sekali per pesanan, tanpa perubahan status otomatis (rentang 30–360, step 30) | 120 menit | PLAN-04 AT4-76 (pola BR-PO-09) |
| `amn.batas_lapor_hari` *(ke-41; 2027-01-02, KPT-195)* | Batas waktu membuat laporan masalah sejak pesanan berakhir; sanggah *Tidak Datang* tetap memakai `amn.batas_sanggah_jam` (rentang 1–30, step 1) | 7 hari | UR-AMN-06, UR-AMN-08, PLAN-07 AT7-30 |

Rentang semua parameter (min, maks, step) dan aturan silang antar-parameter: [PLAN-01 §6.5–6.6](PLAN-01-fondasi.md) — disetujui 2026-12-25 (K-14). Total **41 parameter** *(39 PLAN-01 + 2 baru 2027-01-02: KPT-180, KPT-195; rentang kedua parameter baru ditetapkan di PLAN-04 §5.3 dan PLAN-07 §5.3)*.

Aturan perubahan parameter: hanya Admin; dicatat (nilai lama, baru, siapa, kapan); berlaku untuk transaksi yang **dibuat setelah** perubahan; dibatasi rentang nilai wajar. Parameter berbentuk **jam** (mis. "H-1 pukul 20.00") selalu dibaca sebagai **jam setempat zona waktu lapak** (BR-WKT-02) *(v1.3)*.

### Lokasi (BR-LOK)
| ID | Aturan |
|---|---|
| BR-LOK-01 | Pedagang dalam **mode Keliling** mengirim posisi setiap 30 detik atau setelah berpindah ≥ 50 m, hanya selama sesi berjualan |
| BR-LOK-02 | Pedagang mode Keliling yang posisinya tidak diperbarui > 10 menit **tidak ditampilkan** di peta dan hasil pencarian. Tidak ada penanda "lokasi usang". Begitu posisi terkirim lagi, pedagang tampil kembali *(Dikonfirmasi)* |
| BR-LOK-03 | Sesi mode Keliling berakhir otomatis bila tidak ada pembaruan > `sesi.auto_selesai_menit` (60 menit). Sesi mode Mangkal berakhir otomatis 60 menit setelah jam jadwal tempat itu selesai; bila tempat **tidak berjadwal**, setelah `sesi.mangkal_maks_jam` sejak mode Mangkal dipilih *(v1.2, disetujui v1.3)*. Jam jadwal = waktu setempat lapak (BR-WKT-02) |
| BR-LOK-04 | Di luar sesi berjualan, yang tampil hanya tempat mangkal tersimpan ("Biasanya di sini") + jadwal; posisi live tidak pernah ditampilkan |
| BR-LOK-05 | Hanya pedagang TERVERIFIKASI yang dapat memulai sesi |
| BR-LOK-06 | Pedagang dalam **mode Mangkal** tidak mengirim GPS berkala; posisinya = tempat mangkal yang dipilih (diambil dari GPS saat memilih Mangkal). Aplikasi memasang geofence radius `lokasi.mangkal_radius_m` (default 150 m, minimum 100 m) di sekitar tempat itu *(v1.2)* |
| BR-LOK-07 | *(v1.2)* Mode jualan (Keliling / Mangkal) adalah **atribut sesi**, bukan status. Selama BERJUALAN pedagang boleh berganti mode kapan saja dengan satu ketukan, tanpa memandang tipe lapak. Mengganti mode tidak memengaruhi pesanan yang sedang berjalan. Ganti ke Keliling → mulai mengirim posisi & lepas geofence; ganti ke Mangkal → posisi diambil sekali, pengiriman berkala berhenti, geofence dipasang |
| BR-LOK-08 | *(v1.2)* Mode Mangkal keluar radius → notifikasi "Anda pindah tempat?" dengan tiga pilihan berbobot sama: **Mangkal di Sini** (tempat baru/tersimpan terdekat menjadi posisi), **Keliling** (pindah mode), **Berhenti Jualan** (ke OFFLINE; bila masih ada pesanan aktif berlaku pengingat BP-03). Bila tidak dijawab dalam `lokasi.pindah_sembunyi_menit`, pin **disembunyikan** dari peta & pencarian seperti BR-LOK-02 — tanpa hukuman, tanpa perubahan status, tidak memengaruhi tingkat penyelesaian, pesanan aktif tetap berjalan — dan tampil lagi begitu salah satu pilihan dijawab |
| BR-LOK-09 | *(v1.2)* Mulai Jualan: mode awal = mode sesi terakhir (sesi pertama: dari tipe lapak; Keduanya → Mangkal). Bila mode awal Mangkal, tempat tersimpan terdekat dalam `lokasi.mangkal_radius_m` dipilih otomatis (utamakan yang jadwalnya cocok). Bila tidak ada yang dalam radius, muncul lembar **"Jualan di sini?"**: [Ya, mangkal di sini] (simpan tempat baru) atau [Saya keliling] |
| BR-LOK-10 | *(v1.2)* Izin lokasi latar diminta sekali saat pertama kali memilih Mangkal. Bila ditolak, geofence tidak dipasang; posisi dicek hanya saat aplikasi dibuka dan saat pesanan masuk, dan bila di luar radius pertanyaan "Anda pindah tempat?" ditampilkan di dalam aplikasi. Penolakan izin tidak menghalangi berjualan |
| BR-LOK-11 | *(v1.2)* Tempat mangkal baru disimpan dengan **nama tempat** (terisi otomatis dari alamat; bila dikosongkan memakai alamat), koordinat, dan opsional **patokan** & **foto tempat**. Jadwal per tempat opsional (diisi pedagang atau Admin) |

### Ketersediaan & stok (BR-STK)
| ID | Aturan |
|---|---|
| BR-STK-01 | Default: ketersediaan produk hanya **Tersedia / Habis**, diatur pedagang dengan satu geser. Status bertahan sampai pedagang mengubahnya *(Dikonfirmasi)* |
| BR-STK-02 | Bila *hitung stok* menyala (opsional): stok dipotong saat pedagang menerima pesanan, dikembalikan bila pesanan dibatalkan/gagal, dan produk otomatis *Habis* saat stok 0 |
| BR-STK-03 | Produk *Habis* tidak dapat dipesan langsung, tetapi tetap dapat dipesan lewat Open PO untuk hari lain |
| BR-STK-04 | Open PO tidak memengaruhi status/stok hari ini; dibatasi kuota per produk per tanggal hanya bila pedagang mengaturnya |

### Pesanan langsung (BR-PSN)
| ID | Aturan |
|---|---|
| BR-PSN-01 | Pesanan langsung hanya ke pedagang yang sedang **berjualan** (bukan istirahat/offline) |
| BR-PSN-02 | Pedagang merespons dalam 5 menit; jika tidak → *Kedaluwarsa* dan pembeli diberi tahu. Kedaluwarsa **tidak** mengurangi tingkat penyelesaian pedagang (PR-05) |
| BR-PSN-03 | *Diantar* hanya bila pedagang melayani antar, sakelar **"Bisa antar sekarang"** menyala *(v1.3)*, dan jarak ≤ radius antar (default 2 km). Bila salah satu tidak terpenuhi, pilihan *Diantar* tidak ditampilkan sama sekali. Sakelar kembali ke pengaturan "Melayani antar" setiap Mulai Jualan |
| BR-PSN-04 | Ongkos antar ditentukan pedagang (tarif tetap per pesanan, boleh Rp0) |
| BR-PSN-05 | Pembeli hanya dapat membatalkan selama *Menunggu Konfirmasi*. Setelah diterima, hanya pedagang yang dapat membatalkan (dengan alasan) — mis. setelah pembeli menelepon. *(KPT-178, 2027-01-02)* Pembatalan pedagang berlaku selama *Sedang Disiapkan*, *Siap Diambil*, dan *Sedang Diantar* (STATUS_FLOW v1.5 O12); alasan "Pembeli minta batal" tidak menurunkan tingkat penyelesaian |
| BR-PSN-06 | Untuk *Ambil sendiri*, tombol *Tidak Datang* baru aktif 30 menit setelah *Siap Diambil*. Untuk *Diantar*, tombol aktif saat status *Sedang Diantar* dan posisi pedagang dicatat sebagai bukti |
| BR-PSN-07 | Satu pembeli maksimal 3 pesanan *Menunggu Konfirmasi* sekaligus |
| BR-PSN-08 | Pedagang boleh menekan *Selesai* langsung dari *Sedang Disiapkan* (pembeli sudah di depan gerobak) |
| BR-PSN-09 | *(v1.2)* Pesanan *Diantar* menyimpan **salinan** alamat, patokan, catatan, koordinat titik antar, dan jarak saat pesanan dibuat; perubahan alamat tersimpan pembeli setelahnya tidak mengubah pesanan. Data ini hanya terlihat oleh pedagang pada pesanan tersebut (NFR-06) |
| BR-PSN-10 | *(v1.2)* Menutup layar penuh pesanan baru (X) tidak mengubah status; hitung mundur `pesanan.batas_respons_menit` tetap berjalan dan pesanan tetap di antrian Beranda |
| BR-PSN-11 | *(v1.3)* **Tawaran ambil sendiri.** (a) Berlaku hanya untuk pesanan LANGSUNG metode ANTAR yang ditolak dengan alasan `TIDAK_BISA_ANTAR`. (b) Pesanan asal tetap berstatus DITOLAK (tanpa status baru); tawaran adalah atribut pesanan asal, berlaku `pesanan.tawaran_ambil_menit` **dan** selama pedagang masih BERJUALAN. (c) *Ambil Sendiri* membuat pesanan baru (O1) dengan barang & jumlah sama, metode AMBIL, tanpa ongkir, tertaut ke pesanan asal (`replaces_order_id`); semua syarat O1 divalidasi ulang (pedagang BERJUALAN, produk Tersedia, pembeli tidak diblokir). (d) Bila semua barang tersedia dan harganya tidak berubah, pesanan terkirim dengan satu ketukan; bila ada yang habis atau harga berubah, pembeli melihat ringkasan dulu. (e) Pesanan pengganti menggantikan pesanan asal sehingga dihitung **satu** pesanan untuk batas per pembeli. (f) Satu pesanan asal hanya dapat menghasilkan satu pesanan pengganti |

### Open PO (BR-PO)
| ID | Aturan |
|---|---|
| BR-PO-01 | Pengaturan default per lapak: semua produk ikut, semua hari, batas pemesanan H-1 pukul 20.00 **waktu setempat lapak** (v1.3), maksimal 7 hari ke depan. Pengaturan lanjutan (opsional): hari dilayani, jam serah terima, produk yang tidak ikut, kuota per hari |
| BR-PO-02 | Tanggal Open PO minimal besok (H+1) menurut **tanggal setempat lapak**; untuk hari ini memakai pesanan langsung |
| BR-PO-03 | Satu Open PO = satu pedagang, satu tanggal, satu metode, boleh banyak produk |
| BR-PO-04 | Pedagang merespons paling lambat 12 jam setelah Open PO dibuat atau 3 jam sebelum jam serah terima, mana yang lebih dulu; jika tidak → *Kedaluwarsa* |
| BR-PO-05 | Bila kuota diatur: Open PO yang diterima mengurangi kuota tanggal tersebut; kuota kembali bila dibatalkan/ditolak |
| BR-PO-06 | Pembeli dapat membatalkan Open PO sampai batas pemesanan **tanpa sanksi**. Setelah batas, pembatalan hanya lewat pedagang |
| BR-PO-07 | Saat batas pemesanan tercapai, sistem mengirim **rekap belanja** hari berikutnya ke pedagang (total per produk + daftar pembeli + rekam jejak). Open PO yang masih *Menunggu Konfirmasi* ditampilkan terpisah *(Dikonfirmasi)* |
| BR-PO-08 | Pengingat ke pembeli H-1 pukul 17.00 (sebelum batas pemesanan) dengan tombol *Batalkan*, supaya pembeli yang berubah pikiran membatalkan sebelum pedagang belanja. Pengingat ke pedagang pada pagi hari H (`po.pengingat_pedagang`, 06.00; disetujui T12). Semua jam ini **waktu setempat lapak**; pembeli di zona lain melihat label zona (BR-WKT-04) *(v1.3)* |
| BR-PO-09 | Bila Open PO belum ditandai Selesai/Tidak Datang 2 jam setelah jam serah terima, sistem menanyakan pedagang (UR-PO-10). Tidak ada perubahan status otomatis |
| BR-PO-10 | Tidak ada DP; pembayaran COD saat serah terima *(Dikonfirmasi)* |

### Request barang (BR-REQ)
| ID | Aturan |
|---|---|
| BR-REQ-01 | Request hanya ke pedagang terverifikasi; maksimal 3 request aktif per pembeli per pedagang |
| BR-REQ-02 | Pedagang menjawab dalam 24 jam; jika tidak → *Kedaluwarsa* |
| BR-REQ-03 | Tawaran berlaku 24 jam untuk disetujui pembeli; jika tidak → *Kedaluwarsa* |
| BR-REQ-04 | Request yang disetujui menjadi pesanan dengan item bertanda "barang request", tidak memengaruhi stok katalog |

### Pencegahan pesanan fiktif (BR-AMN) *(Dikonfirmasi: kedua pihak tidak saling dirugikan)*
| ID | Aturan | Melindungi |
|---|---|---|
| BR-AMN-01 | Setiap akun wajib nomor HP terverifikasi OTP; satu nomor satu akun | Keduanya |
| BR-AMN-02 | Pembeli **baru** (belum pernah punya pesanan *Selesai*) hanya boleh memiliki 1 Open PO aktif dengan total ≤ Rp100.000 | Pedagang |
| BR-AMN-03 | Berlaku **hanya untuk pembeli**. Tanda *Tidak Datang* dihitung dari **semua pedagang** (bukan per pedagang), hanya yang sudah lewat masa sanggah atau sanggahannya ditolak. Bila mencapai `amn.blokir_tidak_datang` (2) dalam `amn.periode_hitung_hari` (30 hari), pembeli otomatis **diblokir memesan / Open PO / request ke semua pedagang** selama `amn.lama_blokir_hari` (7 hari); tetap bisa melihat peta & katalog, dan pesanan aktif tetap berjalan. Blokir kedua dan seterusnya masuk tinjauan Admin. Admin dapat membuka blokir lebih awal. Pedagang **tidak** diblokir otomatis — perlindungan pembeli lewat tingkat penyelesaian & tinjauan Admin (BR-AMN-07). **Tafsiran (2027-01-02):** (a) *tanda terpakai* — tanda yang sudah memicu satu blokir otomatis **tidak dihitung lagi** untuk blokir berikutnya, walau masih dalam 30 hari (KPT-191); (b) *blokir kedua dan seterusnya* = blokir otomatis yang terjadi saat pembeli **pernah** diblokir sebelumnya (kapan pun, sumber apa pun); blokir itu **tetap berlaku** selama ditinjau Admin (KPT-192); (c) Admin juga boleh memblokir pembeli langsung tanpa laporan (7 hari / 30 hari / sampai dibuka, KPT-199). Keadaan tanda dicatat sebagai atribut pesanan GAGAL (STATUS_FLOW §1.1, KPT-206) | Pedagang |
| BR-AMN-04 | Pembeli yang diblokir pedagang tidak dapat memesan / Open PO / request ke pedagang tersebut | Pedagang |
| BR-AMN-05 | Tanda *Tidak Datang* dapat disanggah pembeli dalam 24 jam; selama disanggah, tanda tidak dihitung untuk blokir sampai Admin memutuskan | Pembeli |
| BR-AMN-06 | *(kalimat diperbaiki 2027-01-02, KPT-177)* Tingkat penyelesaian pedagang = pesanan *Selesai* ÷ pesanan yang **diterima** pedagang dan **sudah berakhir** dalam 30 hari terakhir (pesanan yang masih berjalan belum dihitung). Dari penyebut **dikecualikan**: (a) pembatalan pedagang dengan alasan **"Pembeli minta batal"**; (b) pesanan *Tidak Datang / Tidak Ditemui* (GAGAL karena pembeli), **kecuali** tandanya dihapus Admin setelah sanggah — saat itu dihitung sebagai kegagalan pedagang. Pembatalan pedagang dengan alasan lain menurunkan nilai ini; penolakan dan kedaluwarsa sebelum diterima tidak pernah dihitung — **termasuk penolakan "Tidak bisa antar, bisa diambil"** (v1.3, ditegaskan). Angka baru ditampilkan setelah ≥ `amn.tampil_penyelesaian_min_pesanan` pesanan diterima (sepanjang waktu); sebelumnya "Pedagang baru". Bila pesanan diterima dalam 30 hari < nilai itu tetapi total sudah mencukupi, persentase dihitung dari sejumlah nilai itu pesanan diterima terakhir | Pembeli |
| BR-AMN-07 | Pedagang dengan tingkat penyelesaian < 70% dari minimal 10 pesanan diterima (30 hari) masuk tinjauan Admin | Pembeli |
| BR-AMN-08 | Pembayaran selalu saat serah terima (COD), sehingga pembeli tidak pernah kehilangan uang di muka | Pembeli |
| BR-AMN-09 | Semua perubahan status mencatat waktu, pelaku, dan (untuk pedagang) posisi GPS saat itu sebagai bukti bila ada sengketa | Keduanya |

### Akun (BR-AKN)
| ID | Aturan |
|---|---|
| BR-AKN-01 | Pedagang yang didaftarkan Admin langsung TERVERIFIKASI; yang mendaftar sendiri wajib diverifikasi Admin *(Dikonfirmasi)* |
| BR-AKN-02 | Pedagang dinonaktifkan Admin → sesi berjualan dihentikan, tidak tampil di pencarian; pesanan aktif tetap dapat diselesaikan |
| BR-AKN-03 | *(v1.3)* Pedagang dapat mematikan tampilan tombol telepon/WA di Detail Lapak (default tampil). Di pesanan aktif tombol kontak selalu ada (UR-PSN-11) |
| BR-AKN-04 | *(v1.4, Q19)* Satu nomor HP = satu akun. Akun yang sama dapat masuk di app Pembeli dan app Pedagang; login di masing-masing app terpisah (keluar dari satu app tidak mengeluarkan app lain). Fitur pedagang hanya ada di app Pedagang; pendaftaran mandiri pedagang dilakukan di app Pedagang |
| BR-AKN-05 | *(v1.4, K-15)* Nomor HP tidak bisa diganti sendiri. Ganti nomor dilakukan Admin: Admin mengisi nomor baru, pengguna membuktikannya dengan masuk memakai nomor baru + kode OTP dalam 24 jam; setelah itu semua login lama dikeluarkan. Admin tidak pernah melihat kode OTP |
| BR-AKN-07 | *(v1.4, diputuskan 2026-12-25)* **Pembeli boleh melihat tanpa login (tamu):** Beranda/peta, pencarian, Detail Lapak, katalog. Login (nomor HP + OTP) diminta hanya saat aksi yang butuh akun: memesan, Open PO, request, melihat pesanan & notifikasi, akun, melapor, dan menghubungi pedagang (usulan, dikonfirmasi di PLAN-03). App Pedagang selalu wajib login. Rincian: PLAN-01 AT-20, §7.1a |
| BR-AKN-06 | *(v1.4, K-12)* Pengguna tidak dipaksa login ulang: login berlaku 180 hari dan diperpanjang otomatis selama aplikasi dipakai. Pengguna dan Admin dapat mengeluarkan akun dari semua HP |

### Zona waktu (BR-WKT) *(baru v1.3, Q15)*
| ID | Aturan |
|---|---|
| BR-WKT-01 | Semua waktu kejadian disimpan dalam **UTC**. Setiap lapak punya atribut **zona waktu** IANA: `Asia/Jakarta` (WIB), `Asia/Makassar` (WITA), `Asia/Jayapura` (WIT). Diisi otomatis dari lokasi lapak (titik mangkal utama, atau posisi pertama saat Mulai Jualan bila belum ada) dan dapat dikoreksi Admin; koreksi Admin mengunci nilai dari pengisian otomatis |
| BR-WKT-02 | Jam berikut dibaca sebagai **waktu setempat lapak**: batas pesan Open PO, pengingat pembeli, rekap belanja, pengingat pedagang pagi hari H, jadwal mangkal, auto-selesai sesi mangkal berbasis jadwal, tanggal "besok"/"hari H" Open PO, dan batas hari untuk laporan harian pedagang. Tenggat hasil perhitungan disimpan UTC saat transaksi dibuat |
| BR-WKT-03 | Laporan & rekap pedagang ("hari ini", 7 hari, 30 hari) memakai batas hari pukul 00.00 waktu setempat lapak |
| BR-WKT-04 | Pembeli yang zona waktu HP-nya **berbeda** dari zona lapak melihat jam lapak dengan label zona (mis. "Pesan sebelum 20.00 WITA"). Bila sama, label boleh tidak ditampilkan. Hitung mundur selalu berupa sisa waktu (tanpa zona) |
| BR-WKT-05 | Portal Admin menampilkan waktu sesuai zona lapak terkait **selalu dengan label** (WIB/WITA/WIT). Angka agregat dashboard ("hari ini") memakai zona Admin yang login (default WIB) |
| BR-WKT-06 | Perubahan zona waktu lapak hanya berlaku untuk transaksi/jadwal yang dihitung setelah perubahan; transaksi berjalan memakai tenggat UTC yang sudah tersimpan |

---

## 6. Status & transisi

Acuan tunggal status ada di **[doc/bpmn/STATUS_FLOW.md](../bpmn/STATUS_FLOW.md)**: pesanan, request barang, sesi berjualan, verifikasi pedagang, dan laporan masalah.

Ringkasan status pesanan (v1.1): `MENUNGGU_KONFIRMASI` → `TERJADWAL` (Open PO) / `DIPROSES` *(label: Sedang Disiapkan)* → `SIAP_DIAMBIL` / `SEDANG_DIANTAR` → `SELESAI`; status akhir lain `DITOLAK`, `DIBATALKAN`, `KEDALUWARSA`, `GAGAL` *(label: Tidak Datang)*. Status `DITERIMA` dihapus pada v1.1 dan digabung ke `DIPROSES`.

Sesi berjualan (v1.2): status tetap `OFFLINE` / `BERJUALAN` / `ISTIRAHAT`. Tombol: *Mulai Jualan*, *Istirahat* ↔ *Lanjut*, *Berhenti Jualan*. Mode Keliling / Mangkal adalah **atribut sesi**, bukan status (STATUS_FLOW §3.1).

---

## 7. Proses bisnis

Diagram dan penjelasan per proses ada di **[doc/bpmn/](../bpmn/README.md)**.

| ID | Proses | Lane | Kebutuhan terkait |
|---|---|---|---|
| BP-01 | Registrasi pedagang (dibantu Admin / daftar sendiri) | Admin, Pedagang, Sistem | UR-AKN, UR-ADM-03/04 |
| BP-02 | Kelola katalog & ketersediaan | Pedagang, Sistem | UR-KAT |
| BP-03 | Sesi berjualan, mode Keliling/Mangkal & pembaruan lokasi | Pedagang, Sistem | UR-LOK, UR-NTF-04 |
| BP-04 | Cari pedagang & lihat katalog | Pembeli, Sistem | UR-CARI, UR-KAT-06 |
| BP-05 | Pesanan langsung (ambil / antar) | Pembeli, Sistem, Pedagang | UR-PSN, UR-AMN-01..04 |
| BP-06 | Open PO & rekap belanja | Pembeli, Sistem, Pedagang | UR-PO, UR-AMN-01..04 |
| BP-07 | Request barang | Pembeli, Sistem, Pedagang | UR-REQ |
| BP-08 | Pemantauan ketersediaan & barang laris | Pedagang, Sistem | UR-LAP |
| BP-09 | Admin: pendampingan, moderasi & monitoring | Admin, Sistem | UR-ADM |
| BP-10 | Laporan masalah & sanggahan | Pembeli, Pedagang, Sistem, Admin | UR-AMN-05..09 |
| SP-01 | Sub-proses serah terima (dipakai BP-05/06/07) | Pembeli, Sistem, Pedagang | UR-PSN-06, 10, UR-PO-06, 10 |

---

## 8. Kebutuhan non-fungsional

| ID | Kebutuhan |
|---|---|
| NFR-01 | Posisi pedagang keliling tampil di peta pembeli paling lambat ≤ 1 menit sejak dikirim |
| NFR-02 | Pencarian pedagang dalam radius 5 km merespons ≤ 2 detik pada 10.000 pedagang aktif |
| NFR-03 | Aplikasi pedagang hemat baterai: pengiriman lokasi berhenti total di luar sesi; mode keliling memakai foreground service dengan notifikasi permanen; mode mangkal hanya memakai geofence (tanpa GPS berkala) *(v1.2)* |
| NFR-04 | Tetap berfungsi pada jaringan lambat; aksi pedagang (terima, ubah status) diulang otomatis bila gagal kirim |
| NFR-05 | Android minimal 8.0, berjalan baik di HP kelas bawah (RAM 2 GB); iOS menyusul (rilis 2). *(v1.4)* Dua app terpisah di Play Store (Pembeli, Pedagang) agar app Pembeli tetap ringan dan tidak meminta izin lokasi latar |
| NFR-06 | Privasi: nomor HP **pembeli** hanya terlihat oleh pedagang pada pesanan aktif; nomor **pedagang** terlihat di Detail Lapak kecuali dimatikan pedagang (BR-AKN-03, v1.3); posisi pembeli tidak pernah ditampilkan ke pedagang kecuali titik antar pada pesanan *Diantar*. *(v1.4)* Untuk tamu (BR-AKN-07): posisi pedagang hanya saat berjualan, tanpa riwayat jejak, tanpa nomor HP pedagang, jumlah hasil & laju permintaan dibatasi |
| NFR-07 | Keamanan: autentikasi token (*v1.4:* token disimpan ter-hash, terpisah per app dengan hak akses berbeda; portal Admin memakai sesi login), pedagang hanya mengakses data miliknya, upload foto divalidasi (≤ 5 MB), kredensial hanya di `.env` (tidak di dokumen/repo) |
| NFR-08 | Seluruh perubahan status tercatat dengan waktu, pelaku, dan posisi pedagang (audit trail, BR-AMN-09) |
| NFR-09 | Bahasa Indonesia sehari-hari, format Rupiah. Zona waktu **menyesuaikan lapak** (WIB/WITA/WIT), disimpan UTC, API ISO 8601 dengan offset (BR-WKT, v1.3; sebelumnya WIB saja) |
| NFR-10 | Admin web berjalan di browser desktop terkini (Chrome, Edge, Firefox). *(v1.4)* Dibangun sebagai halaman React (Inertia) sehingga berpindah menu tanpa muat ulang penuh |
| NFR-14 | *(v1.4)* Kontrak API terdokumentasi dalam satu spesifikasi OpenAPI yang ditulis lebih dulu daripada kode; aplikasi & portal memakai klien yang dibuat dari spesifikasi itu |
| NFR-15 | *(v1.4, setelah insiden server dev Des 2026)* Keamanan server & database: port database tidak pernah terbuka ke internet; aplikasi memakai akun database khusus tanpa hak superuser (`kakilima_app`); program berjalan sebagai user sistem khusus (bukan root); kredensial hanya di `.env` server; backup terenkripsi. Rincian: PLAN-01 §13.2 |
| NFR-11 | Kemudahan pedagang: pedagang baru dapat menerima pesanan pertamanya tanpa pelatihan lebih dari 5 menit; diuji dengan minimal 5 pedagang sungguhan sebelum rilis |
| NFR-12 | *(v1.2)* Kompatibel dengan kebijakan Android & Google Play: notifikasi layar penuh (izin `USE_FULL_SCREEN_INTENT`, Android 14+ perlu persetujuan pengguna) dengan cadangan heads-up berbunyi berulang; izin lokasi latar dengan penjelasan menonjol (prominent disclosure) dan deklarasi Play Console |
| NFR-13 | *(v1.2)* Tampilan mengikuti `doc/uiux/DESIGN_SYSTEM.md` (palet "Gerobak Hangat", satu gaya ilustrasi untuk HP dan web) |

---

## 9. Keputusan pemilik produk

### 9.1 Pertanyaan awal (dikonfirmasi 2026-11-17)

| # | Pertanyaan | Keputusan |
|---|---|---|
| Q1 | Pembayaran di dalam aplikasi? | Tidak. COD saat serah terima |
| Q2 | Arti Open PO | Pembeli memesan beberapa produk untuk hari tertentu (mis. makanan A, B, C untuk besok; ikan tongkol + kangkung untuk hari Rabu) |
| Q3 | DP untuk Open PO? | Tidak |
| Q4 | Verifikasi pedagang oleh Admin? | Ya untuk yang daftar sendiri; yang didaftarkan Admin langsung terverifikasi (lihat R1) |
| Q5 | Komisi platform? | Tidak pada rilis 1 |
| Q6 | Ongkos antar | Tarif tetap per pesanan ditentukan pedagang (boleh Rp0) |
| Q7 | Multi-gerobak / karyawan | Satu akun = satu gerobak; multi-gerobak rilis 2 |
| Q8 | Chat dalam aplikasi | Tidak; telepon/WhatsApp |
| Q9 | Rating & ulasan | Rilis 2 |
| Q10 | Angka batas waktu | Parameter sistem yang diubah Admin (tabel 5.1) |
| Q11 | iOS di rilis 1? | Android dulu |
| Q12 | Siapa yang menandai Selesai? | Pedagang saja |
| Q13 | *(2026-11-20, PLAN-01 K-01)* Penyedia & saluran OTP | **WhatsApp resmi + cadangan SMS**; kode dibuat & diverifikasi backend |
| Q14 | *(2026-11-20, PLAN-01 K-02)* Pengiriman tautan aplikasi ke pedagang yang didaftarkan Admin | **Manual lewat wa.me** dari WhatsApp Admin: tombol "Kirim lewat WhatsApp" dengan pesan terisi (tautan Play Store + cara masuk nomor HP + OTP); Admin menekan kirim sendiri. Tanpa QR code dan tanpa pengiriman otomatis di rilis 1 |
| Q15 | *(2026-11-20, PLAN-01 K-11)* Zona waktu | **Menyesuaikan lapak** (WIB/WITA/WIT), disimpan UTC; jam lapak berlaku untuk Open PO, pengingat, rekap, jadwal mangkal, auto-selesai, laporan harian; label zona untuk pembeli beda zona dan di portal Admin (BR-WKT) |
| Q16 | *(2026-12-25, dokumen arsitektur)* Satu app atau dua app? | **Dua app Android**: Pembeli (`id.kakilima.customer`) dan Pedagang (`id.kakilima.merchant`) + paket kode bersama; izin lokasi latar & geofence hanya di app Pedagang |
| Q17 | *(2026-12-25, dokumen arsitektur)* Teknologi backend & portal | **Laravel Rust** (dikunci 0.5.0; cadangan Axum murni) satu program untuk API, portal Admin, WebSocket, worker. Portal Admin **Inertia + React + TypeScript + Tailwind** (bukan Blade); Next.js hanya untuk website publik nanti |
| Q18 | *(2026-12-25, dokumen arsitektur)* Database | **PostgreSQL 16**, prefiks tabel `tbm_` / `tbr_` / `tbh_` / `tbs_` / `v_`, tanpa PostGIS di rilis 1 (haversine + index). Pengembangan lokal memakai PostgreSQL di Docker Desktop laptop, bukan database server |
| Q19 | *(2026-12-25, PLAN-01 K-16)* Satu akun untuk pembeli & pedagang? | **Ya** — satu nomor HP satu akun, dapat masuk di kedua app (BR-AKN-04) |
| Q20 | *(2026-12-25, dokumen arsitektur + catatan insiden)* Server dev & deploy | Ubuntu 22.04 tanpa Docker (berbagi dengan 3 aplikasi lain), biner + systemd + Nginx, alamat sementara `sslip.io` + Certbot; build di laptop/CI. Pasca-insiden 18–21 Des 2026: **server lama hanya untuk uji coba internal** (data dummy, rahasia uji); **production / pilot hanya di server bersih** (R29). Rincian: PLAN-01 §13.2 D00 |

### 9.2 Hasil review BPMN (2026-11-17)

| # | Catatan pemilik produk | Keputusan / solusi |
|---|---|---|
| R0 | Pedagang orang awam; buat sesimpel mungkin | Prinsip PR-01..05 (bagian 1.1) berlaku untuk semua fitur |
| R1 | BP-01: registrasi bisa dibantu Admin dan otomatis terverifikasi | UR-AKN-02, UR-ADM-03, BR-AKN-01. Jalur daftar sendiri tetap ada dengan verifikasi |
| R2 | BP-02: cukup tombol geser Tersedia/Habis, input jumlah stok membebani | UR-KAT-02/03, BR-STK-01/02. Hitung stok menjadi opsi lanjutan, default mati |
| R3 | BP-03: lokasi usang tidak perlu ditandai dan tidak ditampilkan | UR-LOK-05, BR-LOK-02. Pedagang disembunyikan, muncul lagi otomatis |
| R4 | BP-05/06: cegah pesanan fiktif, kedua pihak tidak dirugikan | Modul AMN (UR-AMN-01..09, BR-AMN-01..09) + proses BP-10 |
| R5 | BP-05/06: perlu status pengerjaan? | Ya, untuk informasi pembeli, tetapi dengan ketukan minimal: Terima → (otomatis Sedang Disiapkan) → Siap Diambil / Antar Sekarang → Selesai, atau langsung Selesai. Status DITERIMA dihapus (UR-PSN-06, UR-PO-06) |

**Hasil review mockup (2026-11-18 s.d. 2026-11-20)** — sumber: review mockup `doc/uiux/mockup/00-tema-v2.html`, `10-tema-web-dashboard.html`, `DESIGN_SYSTEM.md` v2.2

| # | Keputusan pengguna | Dicatat di |
|---|---|---|
| R6 | Tema: palet "Gerobak Hangat" (primer Oranye Sambal `#C2410C`, dst.), tata letak hero ilustrasi + kartu, **satu gaya ilustrasi** (gerobak + penjual, flat) untuk HP dan web | NFR-13, DESIGN_SYSTEM |
| R7 | Web Admin memakai palet yang sama. Sidebar berupa kartu tetap; hanya daftar menu yang scroll; menu maksimal 3 level | NFR-13, DESIGN_SYSTEM §12 |
| R8 | Beranda Pedagang tanpa tab; daftar produk pindah ke menu bawah **Dagangan**; Beranda hanya satu baris ringkas "4 tersedia · 1 habis — Ubah" | UR-KAT-02 |
| R9 | Beranda berisi **satu antrian pesanan** urut paling mendesak (Menunggu Konfirmasi + hitung mundur di atas, lalu Sedang Disiapkan); setiap kartu hanya tombol langkah berikutnya; kartu sesi mengecil jadi satu baris saat digulir | UR-PSN-12 |
| R10 | Pesanan baru tampil **layar penuh** dengan suara + getar di mana pun pedagang berada (prioritas tinggi). Boleh ditutup X; pesanan tetap di antrian Beranda | UR-PSN-05, UR-NTF-03, BR-PSN-10, NFR-12 |
| R11 | Mode **Keliling \| Mangkal** dapat diganti kapan saja selama BERJUALAN dengan kontrol segmen dua pilihan; teks status "Sedang mangkal di …" / "Sedang keliling · lokasi terkirim baru saja"; berlaku juga untuk tipe Keduanya | UR-LOK-07, BR-LOK-07 |
| R12 | Mangkal: titik dari GPS, lembar "Mangkal di sini?" (nama tempat otomatis, patokan & foto opsional), GPS berkala berhenti, geofence radius `lokasi.mangkal_radius_m` (150 m, min 100). Keluar radius → "Anda pindah tempat?" [Mangkal di Sini] [Keliling] [Berhenti Jualan] berbobot sama; tidak dijawab → pin disembunyikan tanpa hukuman, tampil lagi saat dijawab | UR-LOK-03, 08, UR-NTF-04, BR-LOK-06, 08, 11 |
| R13 | Izin lokasi latar diminta sekali saat pertama memilih Mangkal; bila ditolak posisi hanya dicek saat aplikasi dibuka & pesanan masuk | UR-LOK-09, BR-LOK-10 |
| R14 | Mulai Jualan: tempat tersimpan terdekat dipilih otomatis; bila jauh dari semua tempat tersimpan → "Jualan di sini?". Tempat tersimpan + jadwal tetap dipakai untuk "Biasanya di sini" | UR-LOK-03, UR-CARI-05, BR-LOK-09 |
| R15 | Label sesi: **"Berhenti Jualan"** (ringkas "Berhenti") menggantikan "Selesai Jualan"; saat istirahat tombol Istirahat menjadi **"Lanjut"** | UR-LOK-01, 06, STATUS_FLOW §3, BP-03 |
| R16 | Pesanan diantar: kartu pedagang menampilkan "Diantar · 1,2 km", alamat (maks 2 baris), "Patokan: …", tombol sekunder "Lihat Rute" (Google Maps). Pesanan menyimpan salinan alamat, patokan, koordinat. Ambil sendiri tetap satu baris | UR-PSN-03, 13, BR-PSN-09 |
| R17 | Tautan kecil "Batalkan pesanan" tetap ada di kartu Sedang Disiapkan, mengikuti aturan alasan yang ada | UR-PSN-12, BR-PSN-05 |
| R18 | Blokir otomatis pembeli: tetap seperti BR-AMN-03, tidak berubah | BR-AMN-03 |
| R19 | Urutan pengerjaan plan PLAN-01 → 02 → 03 → 04 → 07 → 05 → 06 → 08 disetujui (RM-1) | [ROADMAP.md](ROADMAP.md) |

**Keputusan lanjutan (2026-11-20)** — sumber: jawaban pengguna atas §9.3 T1–T10 dan usulan "pesanan diantar tetapi pedagang tidak bisa mengantar"

| # | Keputusan pengguna | Dicatat di |
|---|---|---|
| R20 | Dashboard web: sapaan memakai **nama login**; kolom kanan **hanya di Dashboard**; **tiga cincin** profil disetujui; **peta mini statis** + "Buka peta" (T1–T4) | PLAN-08, DESIGN_SYSTEM §12 |
| R21 | Parameter `lokasi.pindah_sembunyi_menit` (5 menit) dan `sesi.mangkal_maks_jam` (12 jam) disetujui; mode awal = mode sesi terakhir dan kontrol segmen hanya saat BERJUALAN disetujui; jadwal mangkal manual di rilis 1, usulan otomatis rilis 2 (T8–T10) | Tabel 5.1, BR-LOK-03, 08, 09 |
| R22 | "x% pesanan selesai" tampil setelah ≥ 10 pesanan diterima (parameter `amn.tampil_penyelesaian_min_pesanan`), sebelumnya "Pedagang baru" (T5). Tombol telepon/WA tampil di Detail Lapak sebelum ada pesanan, dapat dimatikan pedagang, default tampil (T6). Satu ilustrasi gerobak umum di rilis 1, per kategori rilis 2 (T7) | UR-AMN-05, BR-AMN-06, UR-CARI-08, BR-AKN-03, NFR-06, §1 |
| R23 | **Pesanan diantar tetapi pedagang tidak bisa mengantar (opsi A):** tolak dengan alasan "Tidak bisa antar, bisa diambil" → pembeli mendapat tawaran [Ambil Sendiri] [Tidak jadi] → pesanan pengganti *Ambil sendiri* satu ketukan (`replaces_order_id`), validasi ulang, tidak menurunkan tingkat penyelesaian. Pencegahan: sakelar "Bisa antar sekarang" dan *Diantar* disembunyikan di luar radius. Tanpa status baru | UR-PSN-02, 14, 15, UR-NTF-01, BR-PSN-03, 11, BR-AMN-06, STATUS_FLOW §1, BP-05 |
| R24 | K-01, K-02, K-11 diputuskan (Q13–Q15) | §9.1, PLAN-01 §12 |

**Keputusan 2026-12-25** — sumber: persetujuan dokumen arsitektur, jawaban pengguna "ikut saran" untuk keputusan yang masih terbuka, dan catatan insiden server dev

| # | Keputusan pengguna | Dicatat di |
|---|---|---|
| R25 | K-03..K-10 dan K-12..K-16 diputuskan **sesuai rekomendasi analis**: batas OTP & nomor WA Admin menjadi parameter (tabel 5.1), login Admin email + sandi (2FA rilis 2), Pengaturan Sistem hanya diubah SUPER_ADMIN, satu kategori per lapak, tipe Keduanya ada, retensi foto KTP, data boleh diubah saat menunggu verifikasi, target verifikasi 1×24 jam, login 180 hari, rentang parameter disetujui, ganti nomor lewat Admin, satu akun dua app | PLAN-01 §12, BR-AKN-04..06, tabel 5.1 |
| R26 | RM-2: **hitung stok tetap rilis 1**, fitur pertama yang dipotong bila terlambat. RM-3: **export Excel pindah ke rilis 2**. RM-4 (wilayah pilot) diputuskan nanti | ROADMAP §2.2, §3, §4; UR-KAT-03, UR-ADM-10 |
| R27 | T12 disetujui (`pesanan.tawaran_ambil_menit` 15 menit, 5–60; `po.pengingat_pedagang` 06.00, 04.00–10.00). T13 disetujui: tawaran ambil sendiri **hanya** untuk pesanan LANGSUNG | Tabel 5.1, BR-PSN-11, BR-PO-08 |
| R28 | Insiden server dev (18–21 Des 2026, malware lewat database yang terbuka ke internet): port database ditutup (S5 selesai), akun KAKI LIMA `kakilima_app` tanpa hak superuser, dev lokal di Docker laptop, hardening wajib. Pemakaian server: lihat R29 | NFR-15, PLAN-01 §13.2, RK-21, ROADMAP RM-8 |
| R30 | Review mockup PLAN-01 (M-01..M-16) disetujui, termasuk **pembeli boleh melihat tanpa login** (BR-AKN-07), pilih daerah dengan mengetik nama kelurahan bila lokasi ditolak, tanpa notifikasi sambutan pembeli, izin notifikasi pedagang boleh ditolak dengan pengingat tetap | PLAN-01 §12.2, BR-AKN-07, NFR-06, BP-04, BP-05 |
| R31 | Mobile: Flutter 3.50.4 / Dart 3.14.4, Android compileSdk 36, flavor dev/prod, font dibundel, klien Dart dari OpenAPI (`dart-dio`); nama app "KAKI LIMA Pedagang" | PLAN-01 §0, M-17 |
| R29 | Server lama (belum dibangun ulang) **boleh dipakai hanya untuk uji coba internal** dengan data dummy & rahasia uji; **production / pilot dengan pedagang & pembeli sungguhan hanya di server bersih** | PLAN-01 D00, RK-21, T-01-f; ROADMAP RM-8 |

**Keputusan 2027-01-02** — sumber: persetujuan pemilik atas semua rekomendasi PLAN-04 (KP4-01..16, termasuk KP4-04b) dan PLAN-07 (KP7-01..16); [DECISION_LOG](../update-logs/DECISION_LOG.md) KPT-172..206

| # | Keputusan pengguna | Dicatat di |
|---|---|---|
| R32 | Laravel Rust naik ke **0.7.0** untuk Personal Access Token resmi (KPT-172); **MVP versi 1 = tonggak M3** (KPT-173) | ROADMAP §1.1–1.2, PLAN-04 §0.4, PLAN-07 §0.3 |
| R33 | PLAN-04 (KPT-174..190): pecah 04a/04b; lapak tersembunyi tidak bisa dipesan; Terima saat Istirahat/Berhenti; **BR-AMN-06 diperbaiki** (GAGAL karena pembeli & "Pembeli minta batal" tidak dihitung); **O12 diperluas** ke Siap Diambil / Sedang Diantar; kontak sejak Menunggu Konfirmasi; parameter `pesanan.tanya_selesai_menit`; UR-PSN-08 di 04b; UR-AKN-06 = alamat terakhir di HP; tandai Habis saat tolak; W16/W17 hanya lihat; alasan `PESANAN_BATAL`; batas keranjang; retensi 90 hari; uji lokal polling; satu catatan pesanan; hitung stok tetap dipotong pertama | UR-AKN-06, UR-PSN-08, UR-PSN-12, BR-PSN-05, BR-AMN-06, tabel 5.1, STATUS_FLOW v1.5, PLAN-04 §13 |
| R34 | PLAN-07 (KPT-191..206): tanda terpakai; blokir kedua (pernah diblokir, tetap berlaku); blokir pedagang netral & tanpa kontak; parameter `amn.batas_lapor_hari`; 5 jenis laporan; foto privat maks. 3; terlapor hanya diberi tahu bila ada tindakan; blokir langsung oleh Admin; target 2 × 24 jam; tinjauan pedagang manual; peringatan; buka blokir oleh pedagang; catatan milik pembeli; retensi 1 tahun; tanda tidak datang = atribut pesanan (STATUS_FLOW §1.1) | BR-AMN-03, tabel 5.1, STATUS_FLOW v1.5 §1.1, PLAN-07 §12 |

### 9.3 Pertanyaan terbuka (per 2026-12-25)

| # | Pertanyaan | Status |
|---|---|---|
| T1 | Dashboard web: sapaan memakai nama login atau "Admin"? | **Selesai** — nama login (R20) |
| T2 | Dashboard web: kolom kanan hanya di halaman Dashboard? | **Selesai** — ya (R20) |
| T3 | Dashboard web: tiga cincin profil? | **Selesai** — setuju (R20) |
| T4 | Dashboard web: peta mini statis + "Buka peta"? | **Selesai** — ya (R20) |
| T5 | Tingkat penyelesaian baru ditampilkan setelah minimal 10 pesanan? | **Selesai** — ya, parameter `amn.tampil_penyelesaian_min_pesanan` (R22) |
| T6 | Tombol telepon/WA di Detail Lapak sebelum ada pesanan? | **Selesai** — tampil, bisa dimatikan pedagang, default tampil (R22) |
| T7 | Ilustrasi per kategori atau satu ilustrasi umum? | **Selesai** — satu umum rilis 1, per kategori rilis 2 (R22) |
| T8 | Parameter `lokasi.pindah_sembunyi_menit` dan `sesi.mangkal_maks_jam`? | **Selesai** — disetujui (R21) |
| T9 | Mode awal = mode sesi terakhir; segmen hanya saat BERJUALAN? | **Selesai** — disetujui (R21) |
| T10 | Jadwal mangkal manual atau otomatis? | **Selesai** — manual rilis 1, otomatis rilis 2 (R21) |
| T11 | Keputusan teknis PLAN-01 dan peta rilis: K-03..K-10, K-12..K-16 dan RM-2..RM-4 | **Sebagian selesai** — K-03..K-16, RM-2, RM-3 diputuskan (R25, R26). **RM-4 (wilayah pilot & 5 pedagang uji) masih terbuka**, paling lambat sebelum tonggak M3 |
| T12 | *(v1.3)* Parameter `pesanan.tawaran_ambil_menit` dan `po.pengingat_pedagang` | **Selesai** — disetujui (R27) |
| T13 | *(v1.3)* Tawaran ambil sendiri hanya untuk pesanan LANGSUNG? | **Selesai** — ya (R27) |
| T14 | *(v1.4)* Port PostgreSQL server dev terbuka ke publik (S5) | **Selesai** — ditutup pemilik 21 Des 2026; akses DB hanya lewat VPN / SSH tunnel (R28) |
| T15 | *(v1.4)* WebSocket bawaan (Reverb) dapat di-self-host di server dev? | Terbuka — diuji di server lama sebagai uji coba internal (R29), diulang di server bersih; cadangan polling 10–15 detik |
| T16 | *(v1.4)* Server dev dibangun ulang dari nol (server bersih baru / rebuild server lama) atau dinyatakan bersih? | **Sebagian diputuskan (R29):** server lama untuk uji coba internal saja; production/pilot menunggu server bersih — kapan & bagaimana dibangun ulang masih terbuka (wajib sebelum tonggak M3) |

---

## 10. Matriks keterlacakan user story

| User story | Kebutuhan | Proses |
|---|---|---|
| P1 Lihat lokasi terkini & jualan apa | UR-CARI-01, 02, 08, UR-LOK-02, 05 | BP-03, BP-04 |
| P2 Cari pedagang sesuai kebutuhan | UR-CARI-03, 04 | BP-04 |
| P3 Lihat tempat mangkal | UR-LOK-03, 07, 08, UR-CARI-05, 07 | BP-03, BP-04 |
| P4 Lihat dagangan (foto, harga, ketersediaan, deskripsi) | UR-KAT-04, 06 | BP-04 |
| P5 Booking / Open PO | UR-PO-01..10 (jam mengikuti zona lapak, BR-WKT) | BP-06 |
| P6 Pesan (ambil / antar) | UR-PSN-01..04 (alamat + patokan disalin ke pesanan), UR-PSN-14 (tawaran ambil sendiri) | BP-05 |
| P7 Lihat status pesanan | UR-PSN-06..08, UR-NTF-01 | BP-05, BP-06, SP-01 |
| P8 Request barang | UR-REQ-01, 03, 04, 06 | BP-07 |
| D1 Informasikan lokasi mangkal | UR-LOK-01..04, 06..09, UR-NTF-04 | BP-03 |
| D2 Informasikan dagangan | UR-KAT-01..03 | BP-02 |
| D3 Terima pesanan online | UR-PSN-05, 06, 10, 12..15, UR-NTF-03 | BP-05, SP-01 |
| D4 Terima Open PO | UR-PO-03..06, 09, 10 | BP-06 |
| D5 Lihat stok & barang laris | UR-LAP-01..03 | BP-08 |
| D6 Terima/tolak request barang | UR-REQ-02, 05 | BP-07 |
| (review) Pencegahan pesanan fiktif | UR-AMN-01..09 | BP-05, BP-06, BP-10 |
| (v1.3) Zona waktu lapak | BR-WKT-01..06, UR-ADM-03, UR-LAP-02, NFR-09 | BP-03, BP-06, BP-08, BP-09 |

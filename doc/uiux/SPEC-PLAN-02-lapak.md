# Spesifikasi layar — PLAN-02 Lapak (App Pedagang)

| | |
|---|---|
| Versi | 1.0 · 2027-01-01 |
| Pemilik | kl-uiux-expert |
| Rencana | [PLAN-02-lapak.md](../project-plan/PLAN-02-lapak.md) (§3 aturan AT2-xx, §7 E21–E29 & E40–E51, §8 notifikasi, §9 layar) |
| Keputusan | KPT-135..150 (KP2-01..16, semua rekomendasi analis disetujui 2027-01-01) · KPT-158 (foto lapak publik = salinan kecil) · KPT-119 (token) · KPT-127 (stok tidak terlihat pembeli) |
| Mockup | [mockup/24-plan02-app-pedagang.html](mockup/24-plan02-app-pedagang.html) |
| Design system | [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) **v2.4** — §6 komponen baru "Pedagang: Dagangan & tempat" |
| Titik awal | [mockup/20-plan01-app-pedagang.html](mockup/20-plan01-app-pedagang.html) (H07 kerangka, H10, H11) dan [mockup/00-tema-v2.html](mockup/00-tema-v2.html) (kartu sesi, segmen, heads-up, sheet "Mangkal di sini?") |

**Paket** (KPT-135): **[02a]** = Katalog, tempat & menu Dagangan — **dibangun lebih dulu**, bisa dengan data palsu di lapisan repository sebelum token (KPT-150). **[02b]** = Sesi & lokasi.

**Prinsip yang dipakai (PR-01..05):** teks dasar 18 px, tombol aksi 56–72 dp, sentuh ≥ 48 dp, ikon selalu dengan teks, satu pertanyaan per layar/lembar, isian wajib minimal (dagangan: nama + harga; foto boleh menyusul), isian lain tertutup di "Isian lain (boleh dikosongkan)", aksi harian **1 ketukan** (Mulai Jualan, Tersedia/Habis, Istirahat/Lanjut, Bisa antar sekarang), tidak ada hukuman — hanya pengingat dengan pilihan sederhana. Bahasa sehari-hari: "dagangan", "tempat mangkal", "Diubah Admin", "Minta ubah lewat Admin".

---

## Ringkasan layar

| # | Layar | Paket | User story / UR | Endpoint |
|---|---|---|---|---|
| H07 | Beranda pedagang — **baris Dagangan** | 02a | D2, D5 · UR-KAT-02 | E21 (`products_summary`) |
| H22 | Dagangan (menu bawah) | 02a | D2, D5 · UR-KAT-02/04/07 | E40, E43, E45 |
| H23 | Tambah / ubah dagangan | 02a | D2 · UR-KAT-01/03 | E41, E42, E44 |
| H24 | Pengaturan Lapak (+ ganti foto lapak) | 02a | D2 · UR-PSN-15 (sakelar dasar), UR-CARI-08 · KPT-138, KPT-158 | E51, E51b, E04 |
| H25 | Tempat mangkal saya | 02a | D1 · UR-LOK-03 | E46, E47 |
| H26 | Ubah tempat & jadwal | 02a | D1 · BR-WKT-02 · KPT-142 | E48, E49, E50 |
| H11 | Akun *(diubah)* — baris Pengaturan Lapak & Tempat mangkal | 02a | — | E04 |
| H10 | Notifikasi *(diubah)* — jenis baru | 02a/02b | UR-ADM-03 · KPT-147 | (PLAN-01 E13) |
| H07 | Beranda pedagang — **kartu sesi** | 02b | D1 · UR-LOK-01..09, UR-PSN-15 | E21, E22, E23, E24, E26–E29 |
| H16 | Lembar "Jualan di sini?" | 02b | BR-LOK-09 · KPT-140 | E22 → E23 |
| H17 | Lembar "Mangkal di sini?" | 02b | BR-LOK-06/11 | E23 |
| H18 | "Anda pindah tempat?" (heads-up + dialog) | 02b | UR-NTF-04 · BR-LOK-07/10 | E24, E25 |
| H19 | Penjelasan izin lokasi (saat dipakai) | 02b | AT2-31 | — |
| H20 | Penjelasan lokasi latar | 02b | BR-LOK-10 · D2-06 | — |
| H21 | Notifikasi sistem: Keliling permanen, "Masih berjualan?" | 02b | AT2-55 · KPT-143 | E24, E27, E28 |
| H27 | Bar lokasi bermasalah | 02b | NFR-04 | E24 |
| H28 | Kartu sesi berakhir | 02b | BR-LOK-03 · KPT-145 | E21 |

Menu bawah App Pedagang mulai PLAN-02 (U2-55): **Beranda · Dagangan · Notifikasi · Akun** (4 item, aktif = pill oranye lembut). Tab Pesanan baru muncul di PLAN-04.

---

## Pola bersama

| Pola | Aturan |
|---|---|
| **Simpan langsung** | Sakelar dan chip di H22/H24 tersimpan seketika saat diketuk (E43 / E51 PATCH sebagian) + toast 2 dtk ("Bakso urat: Habis", "Tersimpan"). Tidak ada tombol Simpan untuk sakelar. Formulir berisi teks (H23, H26) memakai tombol **Simpan** 64 dp di bar bawah |
| **Ubah optimistis + antri ulang** | Sakelar langsung berubah di layar; bila gagal karena sinyal, app mengulang otomatis (NFR-04) dan menampilkan ikon jam kecil + "Menunggu sinyal" di baris itu. Gagal karena server (4xx) → sakelar kembali + toast pesan server |
| **Foto** | Dua tombol (pola P3): **Ambil Foto** (utama, kamera) · **Pilih dari Galeri** (bergaris). JPG/PNG/WEBP ≤ 5 MB; app memperkecil sebelum kirim bila > 5 MB. Saat mengunggah: kotak foto abu + spinner + "Mengunggah…" (AT2-09) |
| **"Diubah Admin"** (AT2-24, KPT-147) | Tag non-status bergaris biru + ikon perisai-orang, 14 tebal, di item yang `updated_by_admin = true` (produk, tempat) dan di kepala kartu pengaturan. Tidak bisa diketuk. Lihat pertanyaan #6 (berapa lama tampil) |
| **WhatsApp Admin** | Lembar bawah pola H11 "Butuh bantuan?" dengan pesan terisi sesuai konteks (produk tersembunyi, minta ubah nama usaha, katalog kosong). Nomor dari `kontak.wa_admin` |
| **Offline** | Bar gelap di bawah status bar "Tidak ada internet. Perubahan dikirim saat sinyal kembali." Data terakhir tetap tampil; sakelar tetap bisa digeser (antri); tombol yang butuh server langsung (Simpan foto, Mulai Jualan, Tambah tempat dari lokasi) nonaktif dengan teks "Butuh internet" |
| **Hapus** | Selalu satu dialog konfirmasi: judul "Hapus {nama}?", alasan singkat, [Batal] (bergaris) · [Hapus] (bergaris merah). Tidak ada hapus dengan geser |
| **Format** | `Rp15.000` (`formatRupiah` di `kakilima_core`), jam `16.00`, rentang `16.00–21.00`, hari pendek Sen Sel Rab Kam Jum Sab Min |

---

# [02a] Katalog, tempat & menu Dagangan

## H07 Beranda — baris Dagangan [02a]

**Tujuan.** Pedagang tahu sekilas keadaan dagangannya dan satu ketukan ke menu Dagangan. Daftar produk & sakelar **tidak** ada di Beranda (UR-KAT-02).

**Masuk dari:** pembuka app, tab Beranda.

**Susunan.** Di bawah kartu sesi (02b; sebelum 02b selesai kartu sesi tetap seperti PLAN-01): satu kartu satu baris (DESIGN_SYSTEM §6 "Baris ringkasan dagangan").

| Elemen | Field E21 `products_summary` | Aturan |
|---|---|---|
| Judul | — | "Dagangan" 18 tebal, ikon toko |
| Ringkas | `available`, `unavailable` | "**4 tersedia** · 1 habis" (angka tersedia hijau). Bila `unavailable = 0` → "5 tersedia" saja |
| Pengingat foto | `without_photo` | Baris kedua oranye tua 15: "1 belum ada foto" (hanya bila > 0) |
| Tersembunyi | `hidden_by_admin` | Baris kedua merah 15: "1 disembunyikan Admin" (didahulukan daripada pengingat foto) |
| Tombol | — | **Ubah** 48 dp bergaris → H22 |

**Keadaan.**

| Keadaan | Tampilan |
|---|---|
| Ada dagangan | Seperti di atas |
| Katalog kosong | "Belum ada dagangan" + "Tambahkan agar pembeli tahu jualan Anda" + tombol **Tambah** (oranye, 48 dp) → H23 |
| Memuat | Kerangka satu baris |
| Gagal / offline | Angka terakhir tetap; bila belum pernah dimuat → "Dagangan" + "Belum bisa dimuat" + **Coba Lagi** |

**Keluar ke:** H22 (Ubah), H23 (Tambah, saat kosong).

---

## H22 Dagangan [02a]

**Tujuan.** Menandai **Tersedia / Habis dengan satu geser** (PR-01, BR-STK-01), melihat semua dagangan, menambah yang baru.

**Masuk dari:** tab bawah **Dagangan**, baris Dagangan H07, notifikasi `PRODUK_DISEMBUNYIKAN` / `LAPAK_DIPERBARUI_ADMIN` (dagangan).

### Susunan (atas ke bawah)

1. **Kepala:** judul "Dagangan" 24 tebal + "4 tersedia · 1 habis" 16 abu; kanan tombol bergaris kecil **Urutkan** (ikon panah atas-bawah + teks, 48 dp). Tombol Urutkan disembunyikan bila produk < 2.
2. **Pengingat foto** (bila ada produk tanpa foto, AT2-01/KPT-136): kartu oranye lembut, ikon kamera, "**Tambah foto agar pembeli tertarik**" + "{n} dagangan belum ada foto." Tidak bisa ditutup; hilang sendiri setelah semua berfoto. Tidak menghalangi apa pun.
3. **Daftar produk** urut `sort_order` (AT2-05; Habis **tidak** dipindah ke bawah di sisi pedagang agar posisi tidak melompat saat digeser).
4. **Tombol "+ Tambah dagangan"** oranye 64 dp lebar penuh, menempel di atas navigasi bawah (bayangan atas), selalu terlihat.
5. Navigasi bawah (Dagangan aktif).

### Baris produk (komponen "Baris dagangan pedagang", DESIGN_SYSTEM §6)

| Elemen | Field E40 | Aturan |
|---|---|---|
| Thumbnail 64 | `photos[0].thumb_url` | Tanpa foto → ilustrasi makanan/ikon gambar di `--c-surface-2` + lencana kamera kecil; Habis → abu-abu 55% |
| Nama | `name` | 18 tebal, maks. 2 baris |
| Harga + satuan | `price_label`, `unit` | 18 tebal oranye + "/ mangkuk" 15 abu; Habis → abu |
| Baris info (maks. 1, urutan prioritas) | `hidden_by_admin`, `photos`, `track_stock`/`stock_qty`, `updated_by_admin` | (1) kotak merah lembut "Disembunyikan Admin: {reason}" + tombol kecil **Tanya Admin** (WA) — (2) "Belum ada foto · **Tambah foto**" (tautan 48 dp → H23 fokus ke foto) — (3) chip "Stok 12" (hanya pedagang; 0 → "Stok 0") — (4) tag "Diubah Admin" |
| Sakelar kanan | `is_available`, `availability_label` | Jalur 64×36 hijau / abu + label di bawahnya "Tersedia" (hijau tebal) / "Habis" (abu tebal). Area sentuh 72×72. `semanticLabel` "{nama}, Tersedia. Ketuk untuk tandai Habis" |
| Seluruh baris (kecuali sakelar & tombol kecil) | — | Ketuk → H23 mode ubah |

### Aturan

- Geser sakelar → E43 `{ is_available }` seketika + toast "{nama}: Habis" / "{nama}: Tersedia" (AT2-04). Bertahan melewati sesi.
- Hitung stok nyala dan stok 0, pedagang menggeser ke **Tersedia** → lembar kecil "Isi jumlah stok dulu" dengan penghitung − / + dan tombol **Simpan & Tersedia** (lihat pertanyaan #2).
- Produk disembunyikan Admin: sakelar tetap bisa digeser (berlaku saat ditampilkan lagi, lihat pertanyaan #3); tidak ada tombol "Tampilkan" (AT2-08).
- **Urutkan:** masuk mode urut — setiap baris mendapat pegangan geser (ikon ⋮⋮) **dan** tombol ▲ ▼ 48 dp (pedagang awam sering tidak tahu tahan-geser); sakelar disembunyikan; kepala berubah "Atur urutan" + tombol **Selesai** (oranye). Selesai → E45 (semua id) + toast "Urutan disimpan". Kembali tanpa Selesai → dialog "Simpan urutan?".
- Produk baru masuk paling atas (AT2-05).

### Keadaan

| Keadaan | Tampilan |
|---|---|
| Normal | Daftar + pengingat foto bila perlu |
| Kosong | Ilustrasi gerobak 170, "**Belum ada dagangan**", "Tambah satu, atau minta bantuan Admin.", tombol **+ Tambah dagangan** (64) dan **Minta bantuan Admin** (bergaris, WA dengan pesan "…tolong isikan dagangan saya") |
| Memuat | Kerangka 4 baris (kotak 64 + 2 garis + sakelar abu) |
| Gagal memuat | Ikon awan, "Dagangan belum bisa dimuat", **Coba Lagi** |
| Offline | Bar gelap; sakelar tetap bisa digeser (antri, ikon jam di baris); Tambah dagangan tetap bisa dibuka tetapi Simpan menunggu sinyal (lihat H23) |
| Menunggu sinyal | Baris yang belum terkirim menampilkan ikon jam + "Menunggu sinyal" 14 abu |
| Mode urut | Lihat Aturan |
| Batas 200 | Tombol tambah tetap; saat disimpan server menjawab 422 → toast "Dagangan sudah 200. Hapus yang tidak dijual lagi." |

**Keluar ke:** H23 (tambah / ubah), WhatsApp Admin, tab lain.

---

## H23 Tambah / ubah dagangan [02a]

**Tujuan.** Menambah dagangan dalam **≤ 1 menit** (U2-54): tiga isian utama di satu layar — foto (boleh menyusul), nama, harga.

**Masuk dari:** H22 (+ Tambah / ketuk baris / "Tambah foto"), H07 (Tambah saat kosong).

### Susunan

| Bagian | Isi | Aturan |
|---|---|---|
| Kepala | Kembali + "Tambah dagangan" / "Ubah dagangan" | Kembali dengan isian berubah → dialog "Buang perubahan?" [Lanjut isi] [Buang] |
| Banner (ubah, bila disembunyikan) | Merah lembut: "Disembunyikan Admin: {reason}" + catatan Admin bila ada + **Tanya Admin** | Pedagang tetap boleh mengubah isi (AT2-08) |
| **Foto** | Kotak 1:1 tinggi 200 sudut 20 bergaris putus-putus + ikon kamera + "Foto boleh menyusul"; tombol **Ambil Foto** (oranye) · **Galeri** (bergaris), 56 dp | Ada foto → foto besar + tombol kecil "Ganti" & "Hapus foto" (48 dp). Foto tambahan ada di Isian lain |
| **Nama dagangan** | Isian 64 dp, contoh "Bakso urat" | Wajib, 2–60 huruf. Peringatan lunak kuning bila nama sama dengan dagangan lain: "Nama ini sudah ada. Tetap simpan boleh." (AT2-02; dicek di app dari daftar E40) |
| **Harga** | Isian 64 dp dengan awalan "Rp" tetap, keyboard angka, titik ribuan otomatis saat mengetik ("15.000") | Wajib, Rp100–Rp10.000.000 |
| **Isian lain (boleh dikosongkan)** | Baris lipat 56 dp, tertutup default (PR-02); judul menampilkan ringkasan bila ada isi ("Satuan: mangkuk · Stok dihitung") | Isi di bawah |
| ↳ Satuan | Chip saran **porsi · mangkuk · bungkus · gelas · ikat · kg** + chip "Lainnya" (isian ≤ 20 huruf) | Satu pilihan, ketuk lagi = lepas. Tampil di pembeli "/ mangkuk" |
| ↳ Keterangan | Kotak teks 3 baris, contoh "Isi 5 butir, kuah sapi", penghitung "0/300" | ≤ 300 huruf |
| ↳ Foto tambahan | Kotak kecil 76 dp berjajar + kotak "+" ; penanda "2/5 foto" | Total maks. 5 (termasuk foto utama). Foto pertama = foto utama; urutan tidak bisa diubah di rilis 1 kecuali hapus & tambah lagi (lihat pertanyaan #8) |
| ↳ Hitung stok | Sakelar "Hitung stok" (mati default) + keterangan "Bila habis (0), otomatis ditandai Habis. Angka hanya terlihat Anda dan Admin." Nyala → penghitung besar **−  12  +** (tombol 56 dp, angka bisa diketik) | 0–9.999. 0 → Habis otomatis; 0 → > 0 → Tersedia otomatis (AT2-06) |
| Bar bawah | **Simpan** oranye 64 dp lebar penuh | Aktif selalu; validasi saat ditekan |
| Hapus (ubah saja) | Tautan merah "Hapus dagangan ini" 48 dp di akhir halaman (di luar bar bawah agar tidak tertekan tak sengaja) | Dialog: "Hapus Bakso urat?" / "Dagangan ini tidak tampil lagi ke pembeli. Pesanan lama tidak berubah." [Batal] [Hapus] → E44 → H22 + toast "Bakso urat dihapus" |

### Aturan

- Simpan → E41 / E42 multipart. Sukses → kembali ke H22, item baru di atas, toast "Tersimpan · Bakso urat". Produk baru default **Tersedia**.
- Simpan tanpa foto → tersimpan, toast "Tersimpan. Jangan lupa tambah foto ya." (KPT-136).
- Galat 422 ditampilkan di bawah isian terkait (pesan server): "Nama dagangan 2–60 huruf." · "Harga Rp100 sampai Rp10.000.000." · "Isi jumlah stok 0–9.999." · `BATAS_TERCAPAI` foto "Foto paling banyak 5." Layar menggulir ke isian galat pertama.
- Perubahan harga hanya berlaku untuk pesanan baru — keterangan kecil di bawah Harga pada mode ubah: "Harga baru berlaku untuk pesanan berikutnya." (AT2-07).

### Keadaan

Baru (kosong) · Terisi · Isian lain terbuka · Galat isian · Menyimpan (tombol berisi spinner + "Menyimpan…", isian dikunci) · Mengunggah foto · Gagal simpan (banner merah "Belum tersimpan. Coba Lagi" — isian tidak hilang) · Offline (Simpan nonaktif "Butuh internet untuk menyimpan"; isian disimpan sebagai draf di HP) · Ubah + disembunyikan Admin · Ubah + "Diubah Admin" (tag di kepala) · Dialog hapus · Izin kamera ditolak (banner + tombol Pengaturan HP; Galeri tetap bisa).

**Keluar ke:** H22.

---

## H24 Pengaturan Lapak [02a]

**Tujuan.** Pedagang mengatur sendiri **foto lapak, antar, ongkir, radius, dan tombol telepon/WA**; nama usaha, jenis dagangan, cara jualan hanya lewat Admin (KPT-138).

**Masuk dari:** H11 Akun → "Pengaturan Lapak"; galat E29 "Nyalakan dulu 'Saya bisa mengantar'…"; notifikasi `LAPAK_DIPERBARUI_ADMIN` (pengaturan).

### Susunan (kartu-kartu, satu kolom)

| Kartu | Isi | Field | Aturan |
|---|---|---|---|
| **Foto lapak** | Foto 16:9 sudut 20 (salinan kecil publik, KPT-158) + "Foto ini tampil di halaman lapak untuk pembeli." + tombol **Ganti Foto** (bergaris, ikon kamera, 56 dp) | `stall_photo_url` (lihat pertanyaan #1) | Ganti → lembar "Ganti foto lapak" [Ambil Foto] [Pilih dari Galeri] → pratinjau → **Pakai Foto Ini** → E51b. Tidak ada "hapus foto" (lapak selalu berfoto). Mengunggah: foto lama diredupkan + spinner |
| **Data lapak** (baca saja) | Baris: Nama usaha · Jenis dagangan · Cara jualan, masing-masing dengan ikon gembok kecil; tombol **Minta ubah lewat Admin** (bergaris, ikon WA) | E04 `seller.business_name`, `category_label`, `seller_type_label` | Lembar WA dengan pesan "Halo Admin, saya {nama} (lapak {nama usaha}). Saya ingin mengubah: " (KPT-138) |
| **Antar ke pembeli** | Sakelar besar "Saya bisa mengantar" + keterangan "Pembeli bisa memilih diantar saat Anda sedang jualan." | `delivery_enabled` | Mati default. Nyala → muncul dua bagian di bawah (animasi buka) |
| ↳ Ongkir | Chip **Gratis (Rp0) · Rp2.000 · Rp3.000 · Rp5.000 · Lainnya** (48 dp); Lainnya → isian Rp | `delivery_fee` | Rp0–Rp50.000. Keterangan "Satu tarif untuk setiap pesanan." (BR-PSN-04) |
| ↳ Jarak antar | Chip **1 km · 2 km · 3 km · 5 km · Lainnya**; chip bawaan diberi teks kecil "bawaan" | `delivery_radius_km` (null = parameter, 2 km) | Lainnya → penghitung − / + langkah 0,5 (0,5–10). Keterangan "Dihitung dari posisi Anda saat ada pesanan." |
| **Tombol telepon & WhatsApp** | Sakelar "Tampilkan tombol telepon & WhatsApp di halaman lapak" + keterangan "Pembeli yang sudah masuk bisa menelepon / WA Anda dari halaman lapak. Nomor Anda tidak ditampilkan." | `show_contact` | Nyala default (AT2-21, C3-03) |
| **Tempat mangkal saya** | Baris → H25: "2 tempat · Depan SDN 3 (utama)" | E46 jumlah | — |
| **Lokasi latar** [02b] | Baris: "Pemberitahuan pindah tempat" + "Nyala" (hijau) / "Mati — hanya dicek saat aplikasi dibuka" + tombol **Nyalakan** → H20 | izin HP | Hanya tampil setelah 02b |

### Aturan

- Setiap sakelar/chip tersimpan seketika (E51 PATCH satu field) + toast "Tersimpan". Isian "Lainnya" tersimpan saat tombol **Pakai** diketuk.
- Mematikan "Saya bisa mengantar" saat sedang jualan → toast "Tersimpan. Bisa antar sekarang ikut mati." (AT2-20, U2-16).
- Galat 422 dari server tampil di bawah bagian terkait ("Ongkir Rp0–Rp50.000.", "Radius 0,5–10 km, kelipatan 0,5.").

### Keadaan

Antar mati · Antar nyala · Lainnya terbuka · Ganti foto (lembar) · Pratinjau foto · Mengunggah · Gagal unggah (banner "Foto belum terkirim. Coba Lagi") · Lembar "Minta ubah lewat Admin" · Diubah Admin (tag di kepala kartu yang diubah) · Memuat (kerangka kartu) · Offline (sakelar antri; Ganti Foto nonaktif "Butuh internet").

**Keluar ke:** H25, H20, WhatsApp Admin, Kembali → H11.

---

## H25 Tempat mangkal saya [02a]

**Tujuan.** Melihat tempat mangkal tersimpan beserta jadwalnya; menambah tempat dari lokasi sekarang.

**Masuk dari:** H24, H11, notifikasi `LAPAK_DIPERBARUI_ADMIN` (tempat).

### Susunan

1. Kepala: Kembali + "Tempat mangkal saya" + "2 dari 10 tempat".
2. Keterangan 16 abu (sekali di atas): "Tempat tersimpan otomatis saat Anda mangkal. Pembeli melihat jadwalnya saat Anda belum jualan."
3. **Kartu tempat** per baris (urut: sedang dipakai, utama, lalu `last_used_at` terbaru):

| Elemen | Field E46 | Aturan |
|---|---|---|
| Foto 64 | `photo_url` | Kosong → kotak ikon pin-lapak abu |
| Nama | `name` | 18 tebal |
| Patokan · daerah | `landmark`, `area_label` | 15 abu, 1 baris "…" |
| Jadwal | `schedule_label` | Ikon kalender + "Sen–Jum 06.00–10.00"; kosong → "Belum ada jadwal" (abu, miring tidak) |
| Tag | `is_current`, `is_primary`, `updated_by_admin` | Chip hijau muda "Sedang dipakai" · tag oranye lembut "Utama" · tag biru "Diubah Admin" |
| Seluruh kartu | — | Ketuk → H26 |

4. Tombol **+ Tambah dari lokasi saya sekarang** (oranye 64 dp) di bar bawah + keterangan "Berdiri di tempat mangkal, lalu tekan."

### Alur tambah (AT2-10c)

Ketuk → (izin lokasi belum ada → H19) → tombol berisi spinner "Mencari lokasi Anda…" → lembar **"Simpan tempat ini?"** (sama dengan komponen sheet "Mangkal di sini?"): alamat terdeteksi, isian "Nama tempat (boleh dikosongkan)" terisi otomatis dari geocoder HP (AT2-14, KPT-148), patokan di Isian lain, tombol **Simpan Tempat** 64 → E47.

| Hasil E47 | Tampilan |
|---|---|
| 201 | Kartu baru muncul di atas + toast "Tempat disimpan · Jl. Sukajadi" |
| 200 `reused_existing` | Toast "Memakai tempat: Depan SDN 3" (AT2-11), tidak ada kartu baru |
| `spot_auto_removed` | Toast "Tempat lama Gang Mawar dihapus" (AT2-12) |
| 422 `BATAS_TERCAPAI` | Dialog "Tempat sudah 10" / "Semua tempat punya jadwal. Hapus satu tempat dulu." [Mengerti] |

### Keadaan

| Keadaan | Tampilan |
|---|---|
| Normal | 1–9 tempat |
| Kosong | Ilustrasi pin, "**Belum ada tempat mangkal**", "Tempat tersimpan sendiri saat Anda mangkal. Atau tambah sekarang dari lokasi Anda." + tombol tambah |
| **Penuh 10, ada yang bisa diganti** | Kotak info biru di atas daftar: "10 dari 10 tempat. Tempat baru akan menggantikan **Gang Mawar** (paling lama tidak dipakai, tanpa jadwal)." Tombol tambah tetap aktif (KPT-139 — pedagang tahu sebelumnya) |
| **Penuh 10, semua berjadwal/utama** | Kotak kuning: "10 dari 10 tempat, semuanya berjadwal. Hapus satu tempat untuk menambah." Tombol tambah nonaktif |
| Mencari lokasi | Spinner di tombol |
| GPS mati / izin ditolak | Banner kuning "Lokasi HP mati" + **Nyalakan** |
| Memuat / gagal / offline | Kerangka 2 kartu / "Belum bisa dimuat. Coba Lagi" / bar gelap + tombol tambah nonaktif "Butuh internet" |

**Keluar ke:** H26, H19, Kembali.

---

## H26 Ubah tempat & jadwal [02a]

**Tujuan.** Memberi nama, patokan, foto, dan **jadwal** pada satu tempat — termasuk jadwal malam yang melewati tengah malam (KPT-142).

**Masuk dari:** kartu di H25.

### Susunan

| Bagian | Isi | Aturan |
|---|---|---|
| Kepala | Kembali + "Ubah tempat" + tag "Sedang dipakai"/"Diubah Admin" bila ada | |
| Peta kecil | Peta statis 140 dp dengan pin Mangkal di titik tempat + "Titik tidak bisa digeser di sini. Salah titik? **Minta Admin**" (tautan WA) | Lihat pertanyaan #5 |
| Foto tempat | Kotak 120 + [Ambil Foto] [Galeri] kecil 48 dp; ada foto → Ganti / Hapus | Opsional |
| Nama tempat | Isian 64 | Wajib saat disimpan (kosong → kembali ke nama otomatis lama) |
| Patokan | Isian 64, contoh "Sebelah warung Bu Ani" | Opsional |
| **Jadwal** | Judul "Kapan Anda biasanya di sini?" + keterangan "Kosongkan bila tidak tentu." Lalu **kartu jadwal** per baris + tombol **+ Tambah jadwal** (bergaris 56) | Lihat komponen di bawah |
| Tempat utama | Sakelar "Jadikan tempat utama" + keterangan "Dipilih lebih dulu bila dua tempat sama dekat." | Bila sudah utama: teks "Ini tempat utama Anda" tanpa sakelar (utama tidak bisa dimatikan langsung; pilih tempat lain sebagai utama) |
| Bar bawah | **Simpan** 64 | E48 lalu E50 (dua panggilan; jadwal hanya dikirim bila berubah) |
| Hapus | Tautan merah "Hapus tempat ini" di akhir | Dialog "Hapus Depan SDN 3?" / "Jadwalnya ikut terhapus. Pembeli tidak melihat tempat ini lagi." Sedang dipakai → tautan nonaktif + teks "Tempat ini sedang Anda pakai. Ganti tempat dulu." (AT2-16) |

### Kartu jadwal (komponen "Pemilih jadwal", DESIGN_SYSTEM §6)

1. Baris judul: ringkasan "Sen–Jum · 16.00–21.00" 16 tebal + tombol ikon tong sampah 48 dp ("Hapus jadwal ini").
2. **Hari:** chip cepat **Setiap hari · Sen–Jum · Sab–Min** (48 dp, bergaris), lalu kisi 4 kolom berisi 7 chip hari **Sen Sel Rab Kam / Jum Sab Min** (48 dp, terpilih = oranye pekat + centang). Kisi 4 kolom dipilih karena 7 chip ≥ 48 dp tidak muat satu baris di 390 px.
3. **Jam:** dua tombol besar berdampingan **Mulai 16.00** · **Selesai 21.00** (64 dp, label kecil di atas angka 22 tebal). Ketuk → lembar **Pilih jam**.
4. Jam selesai ≤ jam mulai → baris info biru dengan ikon bulan: "**Selesai besok pagi** (lewat tengah malam)" (AT2-13). Lama 24 jam pas (mulai = selesai) ditolak: "Jam mulai dan selesai tidak boleh sama."
5. Galat tumpuk (server 422 / cek app): garis kartu merah + "Jam bertumpuk pada hari Sabtu." Peringatan beda tempat (bukan penolakan): kotak kuning "Hari Senin Anda juga di Pasar Sederhana 15.00–18.00. Tetap simpan boleh." (lihat pertanyaan #4).

**Lembar Pilih jam:** judul "Jam mulai" / "Jam selesai"; kisi **jam 00–23** (6 kolom × 4, chip 48 dp, jam 05–22 lebih tebal sebagai jam umum), lalu **menit 00 · 15 · 30 · 45** (4 chip 56 dp); tombol **Pakai 16.00** 64 dp. Tanpa roda gulir (sulit bagi awam). Langkah menit 15 (lihat pertanyaan #7).

**Zona waktu:** jam selalu jam setempat lapak (BR-WKT-02). Bila zona HP ≠ zona lapak: label kecil "Jam WIB (waktu lapak)" di bawah judul Jadwal.

### Keadaan

Tanpa jadwal · Satu jadwal Sen–Jum · Dua jadwal (Sen–Jum pagi + Sab malam lintas tengah malam) · Lembar pilih jam · Galat tumpuk · Peringatan beda tempat · Menyimpan · Tersimpan (kembali ke H25 + toast "Tempat disimpan") · Sedang dipakai (hapus nonaktif) · Dialog hapus · Offline (Simpan nonaktif "Butuh internet").

**Keluar ke:** H25.

---

## H11 Akun *(diubah)* [02a]

Kartu "Lapak" (PLAN-01) mendapat dua baris di bawah nama lapak: **Pengaturan Lapak** ("Foto, antar, tombol telepon") → H24 dan **Tempat mangkal saya** ("2 tempat") → H25. Baris nama lapak tetap dengan chip Terverifikasi.

## H10 Notifikasi *(diubah)*

Jenis baru (PLAN-02 §8), ikon & tujuan:

| `kind` | Ikon | Judul / isi | Ketuk → | Paket |
|---|---|---|---|---|
| `PRODUK_DISEMBUNYIKAN` | mata dicoret, merah | "Dagangan disembunyikan Admin" / "Es teh jumbo: Foto tidak pantas." | H22 | 02a |
| `LAPAK_DIPERBARUI_ADMIN` | perisai-orang, biru | "Lapak Anda diperbarui Admin" / "Admin mengubah dagangan dan tempat mangkal." | Area pertama yang disebut (H22 / H25 / H24) | 02a |
| `SESI_DIAKHIRI_OTOMATIS` | jam, abu | "Sesi jualan diakhiri" / "Sudah lama tanpa kabar lokasi. Tekan Mulai Jualan bila masih berjualan." | H07 | 02b |
| `SESI_DIHENTIKAN_ADMIN` | daya, abu | "Sesi jualan dihentikan Admin" / "Hubungi Admin bila ada pertanyaan." | H07 | 02b |
| `SESI_AKAN_BERAKHIR` | — | Tidak masuk kotak (notifikasi beraksi saja, H21) — **lihat pertanyaan #9** | | 02b |

---

# [02b] Sesi & lokasi

## H07 Beranda — kartu sesi [02b]

**Tujuan.** Mulai berjualan dengan **1 ketukan**, mengganti Keliling | Mangkal, Istirahat / Lanjut / Berhenti, menyalakan "Bisa antar sekarang", dan tahu bila pembeli belum bisa melihat dirinya (KPT-144).

**Masuk dari:** pembuka app, tab Beranda, notifikasi sesi, ketuk notifikasi permanen Keliling.

### Susunan kartu sesi (DESIGN_SYSTEM §6 "Kartu sesi pedagang" v2.2 + tambahan v2.4)

| Keadaan (`selling_status` · `selling_mode`) | Isi |
|---|---|
| **OFFLINE** | "Belum berjualan" + "Pembeli belum bisa melihat lapak Anda." + tombol hijau **Mulai Jualan** 72 dp |
| **BERJUALAN · KELILING** | Titik hijau berdenyut + "Sedang keliling" + "Lokasi terkirim baru saja · sejak 16.02" (hijau); tautan kecil **Saya di sini sekarang** (ikon lokasi, 48 dp, AT2-41); segmen **[Keliling] [Mangkal]**; sakelar **Bisa antar sekarang** (bila `delivery.enabled`); **[Istirahat] [Berhenti]** 56 dp |
| **BERJUALAN · MANGKAL** | "Sedang mangkal di {spot.name}" + "Lokasi tetap · hemat baterai"; bila tempat berjadwal: "Jadwal di sini sampai 21.00"; segmen; sakelar antar; Istirahat/Berhenti |
| **Keliling sementara** (KPT-140) | Sama dengan Keliling + lembar H16 terbuka di atasnya pada respons E22 `needs_confirmation = JUALAN_DI_SINI` |
| **ISTIRAHAT** | Kartu kuning: "Sedang istirahat" + "Lapak tetap terlihat di peta, tapi pembeli belum bisa pesan." + **[Lanjut]** hijau · **[Berhenti]**. Segmen & sakelar antar disembunyikan (AT2-37) |
| **Tidak terlihat** (`visible_to_buyers = false`) | **Baris kuning** di dalam kartu, di bawah teks status (komponen "Baris belum terlihat"): ikon mata dicoret + `hidden_text`. `LOKASI_LAMA` → "Pembeli belum bisa melihat Anda — lokasi belum terkirim." + tombol **Saya di sini sekarang** (ink, 48 dp). `BELUM_JAWAB_PINDAH` → "Pembeli belum bisa melihat Anda — jawab dulu: Anda pindah tempat?" + tombol **Jawab** → dialog H18. Titik status berubah dari hijau berdenyut menjadi kuning diam |
| HP lain (AT2-62) | Baris info biru kecil "Lapak ini juga sedang dibuka di HP lain." (tidak memblokir) |

Di bawah kartu sesi: **baris Dagangan** (H07 02a), lalu ruang Pesanan (tersembunyi sampai PLAN-04). Kartu sesi ringkas menempel saat digulir (v2.1).

### Aksi

| Aksi | Endpoint | Hasil |
|---|---|---|
| Mulai Jualan | izin lokasi (belum → H19) → ambil posisi → E22 | Tombol berisi spinner "Mencari lokasi Anda…" (maks. 15 dtk, lalu memakai posisi terakhir yang ada). Mode Mangkal di tempat → toast "Mangkal di Depan SDN 3"; Keliling → notifikasi permanen H21 mulai; `JUALAN_DI_SINI` → H16. 403 `BELUM_BISA_JUALAN` → kartu dengan pesan server (PLAN-01 H07 Nonaktif/Menunggu). Pertama kali Mangkal → H20 |
| Segmen Mangkal | ambil posisi → E23 `mode=MANGKAL` | Tempat dalam radius → toast "Mangkal di {nama}"; tidak ada → lembar H17 (mode belum berubah) |
| Segmen Keliling | E23 `mode=KELILING` | Toast "Keliling · lokasi dikirim otomatis" |
| Saya di sini sekarang | E24 `trigger=MANUAL` | Toast "Lokasi terkirim"; baris kuning hilang |
| Bisa antar sekarang | E29 | Sakelar langsung berubah + toast "Bisa antar: nyala" |
| Istirahat / Lanjut | E26 / E27 | Kartu berganti seketika |
| Berhenti | E28 | Tanpa dialog (sudah keputusan v2.2: tombol tetap di kanan); kartu kembali OFFLINE + toast "Jualan selesai. Sampai besok!" Notifikasi permanen & geofence dihentikan |

### Keadaan tambahan

Memulai (spinner) · Memuat (kerangka kartu) · Offline (tombol Mulai nonaktif "Butuh internet"; saat berjualan: aksi diantri & diulang otomatis, kartu menampilkan keadaan yang diminta + ikon jam) · H27 bar masalah lokasi · H28 sesi berakhir.

---

## H16 Lembar "Jualan di sini?" [02b]

**Tujuan.** Pedagang bertipe Mangkal yang mulai di tempat baru langsung tampil (sebagai Keliling sementara), lalu cukup satu ketukan untuk menjadikannya tempat mangkal.

**Masuk dari:** respons E22 `needs_confirmation = JUALAN_DI_SINI`.

**Susunan:** pegangan; kotak hijau muda kecil di atas judul "**Anda sudah tampil sebagai Keliling**" (ikon centang); judul "Jualan di sini?"; alamat terdeteksi (ikon pin, dari geocoder HP; cadangan `suggestion.name`); isian "Nama tempat (boleh dikosongkan)" 56 dp terisi otomatis; tombol **Ya, mangkal di sini** 64 dp (oranye); tombol **Saya keliling** 56 dp bergaris.

**Aturan:** Ya → E23 `mode=MANGKAL` + `new_spot` → toast "Mangkal di {nama}" (+ toast tempat lama dihapus bila `spot_auto_removed`). Saya keliling / geser turun / Kembali → tetap Keliling, tanpa panggilan. Lembar tidak muncul lagi pada sesi itu.

## H17 Lembar "Mangkal di sini?" [02b]

Komponen sheet DESIGN_SYSTEM §6 + **Isian lain (boleh dikosongkan)** tertutup: patokan (56 dp) dan foto tempat (Ambil Foto / Galeri). **Ya, mangkal di sini** → E23 `new_spot`. **Batal** → tetap Keliling (AT2-38, U2-26). Tempat penuh & tak ada yang bisa diganti → 422 → dialog seperti H25.

## H18 "Anda pindah tempat?" [02b]

| Versi | Aturan |
|---|---|
| **Heads-up** (`kl_lokasi`, notifikasi lokal) | DESIGN_SYSTEM §6 "Notifikasi heads-up": judul "Anda pindah tempat?", isi "Anda keluar dari Depan SDN 3.", tiga tombol berbobot sama **[Mangkal di Sini] [Keliling] [Berhenti Jualan]** → E25 di latar tanpa membuka app. Kembali ke radius sebelum dijawab → notifikasi ditarik (AT2-43) |
| **Dialog dalam app** (izin latar ditolak BR-LOK-10, atau `pending_question = PINDAH_TEMPAT` saat app dibuka) | Dialog tengah: ikon pin, judul "Anda pindah tempat?", "Lokasi Anda sekarang sekitar 300 m dari Depan SDN 3.", tiga tombol **bertumpuk** 64 dp berbobot sama (bergaris netral) dengan ikon: Mangkal di Sini (pin-lapak) · Keliling (gerobak) · Berhenti Jualan (daya). Tanpa tombol tutup; Kembali Android = tutup, baris kuning H07 tetap mengingatkan |

Hasil: toast "Mangkal di Jl. Sukajadi" / "Keliling · lokasi dikirim otomatis" / "Jualan selesai".

## H19 Izin lokasi [02b]

Layar penuh: hero gradasi + ilustrasi gerobak dengan pin; judul "Izinkan lokasi"; "**Agar pembeli bisa menemukan gerobak Anda.** Lokasi hanya dipakai saat Anda berjualan."; tombol **Izinkan Lokasi** 64 → dialog sistem ("Saat aplikasi digunakan"). Ditolak → layar yang sama dengan banner merah "Tanpa lokasi, Anda belum bisa mulai jualan." + **Buka Pengaturan HP** + tautan "Nanti saja" (kembali ke H07, Mulai Jualan tetap minta izin lagi). Muncul sebelum Mulai Jualan pertama dan dari H25 Tambah.

## H20 Lokasi latar (prominent disclosure) [02b]

Layar penuh, **wajib sebelum dialog sistem** (D2-06). Ikon pin-lapak dalam lingkaran, judul "Lokasi saat aplikasi ditutup", teks persis: "Saat mangkal, KAKI LIMA memakai lokasi **walau aplikasi ditutup** hanya untuk tahu bila Anda pindah tempat. Lokasi tidak dipakai saat Anda tidak berjualan." Tiga butir bergambar: "Tahu bila Anda pindah", "Hemat baterai", "Mati saat tidak jualan". **Lanjut** 64 → panduan singkat "Pilih **Izinkan sepanjang waktu**" + dialog sistem; **Nanti saja** → BR-LOK-10 (dialog dalam app). Muncul sekali saat pertama Mangkal; selanjutnya dari H24.

## H21 Notifikasi sistem [02b]

| Notifikasi | Kanal | Isi | Aksi |
|---|---|---|---|
| Permanen Keliling | `kl_sesi` (tanpa suara, tidak bisa digeser) | Ikon app cokelat kecap, "Sedang keliling" / "Lokasi terkirim ke pembeli." | Ketuk → H07; **[Berhenti]** → membuka H07 dengan dialog "Berhenti jualan?" (dari luar app perlu konfirmasi karena mudah tersentuh di saku) |
| "Masih berjualan?" (`SESI_AKAN_BERAKHIR`) | `kl_lokasi` (heads-up) | Keliling: "Lokasi Anda belum terkirim. Sesi berakhir pukul 17.10." · Mangkal: "Sesi di Depan SDN 3 berakhir pukul 22.00." | **[Masih jualan]** → E24 `MANUAL` (Keliling) / E27 (Mangkal) · **[Berhenti]** → E28. Dua tombol berbobot sama |
| "Anda pindah tempat?" | `kl_lokasi` | H18 | H18 |

## H27 Bar lokasi bermasalah [02b]

Bar di dalam kartu sesi (di atas segmen), merah lembut bergaris merah, ikon + satu kalimat + **satu tombol** 48 dp. Tidak menghentikan sesi. Bila masalah ini juga membuat pin tidak terlihat, bar ini **menggantikan** baris kuning (hanya satu peringatan tampil).

| Masalah | Teks | Tombol |
|---|---|---|
| GPS mati | "GPS HP mati. Pembeli tidak bisa melihat posisi Anda." | **Nyalakan GPS** |
| Izin lokasi dicabut | "Izin lokasi dicabut. Lokasi tidak terkirim." | **Izinkan lagi** |
| Internet putus | "Tidak ada internet. Lokasi terakhir dikirim saat sinyal kembali." | — (tanpa tombol; hilang sendiri) |
| Mode hemat baterai membatasi | "HP membatasi aplikasi. Lokasi bisa terlambat." | **Atur** → panduan baterai H14 |

## H28 Kartu sesi berakhir [02b]

Kartu di atas kartu sesi OFFLINE (bisa ditutup ×), latar abu lembut, ikon jam / daya: judul + alasan sederhana sesuai `end_reason`, lalu kartu sesi biasa dengan **Mulai Jualan** di bawahnya. Tidak ada kata "hukuman", tidak ada angka.

| `end_reason` | Judul / isi |
|---|---|
| `AUTO_TANPA_LOKASI` | "Jualan diakhiri otomatis" / "Sudah lama lokasi tidak terkirim (16.10). Tekan Mulai Jualan bila masih berjualan." |
| `AUTO_JADWAL_SELESAI` | "Jualan diakhiri otomatis" / "Jadwal di Depan SDN 3 sudah lewat (21.00)." |
| `AUTO_MANGKAL_MAKS` | "Jualan diakhiri otomatis" / "Sudah 12 jam mangkal tanpa jadwal." |
| `ADMIN_HENTIKAN` | "Jualan dihentikan Admin" / "Hubungi Admin bila ada pertanyaan." + tautan **Chat Admin** |

Sumber data: lihat pertanyaan #10 (E21 belum memuat sesi terakhir).

---

## Perbedaan terhadap implementasi saat ini (untuk kl-mobile)

App Pedagang saat ini (`mobile/kakilima-mob-merchan/lib/app/router.dart`) baru berisi pembuka, masuk (H02), OTP (H03), dan perlu pembaruan (H13); setelah OTP selalu kembali ke H02 karena token belum ada (KPT-119). Semua layar di dokumen ini **baru**. Yang perlu diperhatikan:

| Bagian | Sekarang | Harapan PLAN-02 |
|---|---|---|
| Shell / navigasi | Belum ada menu bawah | Menu bawah 4 item **Beranda · Dagangan · Notifikasi · Akun** (`StatefulShellRoute` go_router); Dagangan langsung terlihat (aturan P1 PLAN-01 kini dicabut untuk Dagangan) |
| Data | Belum ada repository lapak | Repository palsu untuk E21, E40–E51 (KPT-150) dengan data contoh mockup; **jangan** mengedit klien hasil generate — ganti ke klien generate saat spec 02a terbit |
| Widget bersama `kakilima_core` | `KlBigButton`, `KlStatusBadge`, `KlBanner`, `KlHero`, `formatRupiah` | Tambah: `KlAvailabilitySwitch` (64×36 + label Tersedia/Habis), `KlPhotoPicker` (Ambil Foto / Galeri), `KlAdminTag` ("Diubah Admin"), `KlMoneyField` (awalan Rp + titik ribuan), `KlDayChips` & `KlTimeGridSheet` (pemilih jadwal), `KlWhatsAppAdminSheet` (pesan terisi). Token dari DESIGN_SYSTEM v2.4 §6 |
| Masukan harga | — | Formatter titik ribuan saat mengetik; simpan sebagai bilangan bulat |
| Mode urut | — | `ReorderableListView` **plus** tombol ▲ ▼ per baris |
| Lokasi (02b) | — | Prototipe di HP sungguhan dulu (KPT-150); H19/H20 wajib sebelum dialog sistem |

---

## Pertanyaan terbuka (untuk kl-system-analyst / kl-api)

| # | Celah | Rekomendasi desainer |
|---|---|---|
| 1 | **H24 tidak punya sumber baca.** E51 hanya PATCH; E21 memuat `delivery` & `show_contact` tetapi tidak memuat foto lapak (salinan publik KPT-158), nama usaha, kategori, tipe | Tambah `GET /seller/settings` (E51 GET) berisi `stall_photo_url` (thumbnail publik), `delivery`, `show_contact`, `business_name`, `category_label`, `seller_type_label`, `updated_by_admin`. Respons E51b mengembalikan `stall_photo_url` baru |
| 2 | **Hitung stok nyala, stok 0, pedagang menggeser ke Tersedia** — AT2-06 tidak menyebut | App membuka lembar kecil "Isi jumlah stok dulu" (penghitung + Simpan & Tersedia). Server menolak `is_available = true` saat `track_stock` dan `stock_qty = 0` (422 "Isi jumlah stok dulu.") agar konsisten di portal |
| 3 | **Produk disembunyikan Admin: sakelar Tersedia/Habis boleh digeser?** | Boleh — nilainya disimpan dan berlaku saat Admin menampilkan lagi; tidak membingungkan karena kotak merah menjelaskan bahwa pembeli tidak melihatnya |
| 4 | **Peringatan jadwal beda tempat bertumpuk** (AT2-13 "peringatan, bukan penolakan") belum punya bentuk di respons E50 | E50 200 memuat `warnings: [{ day: 1, other_spot_name, start, end }]`; app menampilkannya sebagai kotak kuning setelah simpan. Juga jelaskan tumpuk **lintas tengah malam** (Sab 18.00–02.00 vs Min 01.00–05.00 dianggap bertumpuk pada Minggu 01.00–02.00) |
| 5 | **Pedagang tidak bisa memperbaiki titik tempat** (E48 tanpa lat/lng) | Rilis 1: tidak bisa di app; tautan "Salah titik? Minta Admin" (W14). Alternatif murah bila diminta: tombol "Pindahkan ke lokasi saya sekarang" di H26 (E48 menerima lat/lng + cek AT2-11) — jangan geser pin di peta |
| 6 | **Berapa lama tag "Diubah Admin" tampil?** `updated_by_admin_at` ada, batasnya belum | Tampil **7 hari** sejak perubahan **atau** sampai pedagang sendiri mengubah item itu (mana yang lebih dulu). Server mengirim `updated_by_admin` sudah dihitung |
| 7 | **Ketelitian jam jadwal** belum diatur | App memakai langkah **15 menit**; server menerima menit apa pun (Admin W14 bisa lebih teliti) |
| 8 | **Urutan foto produk** — E42 punya `photo_order[]`, tetapi menggeser foto menambah kerumitan | Rilis 1 di app: foto pertama = utama, tanpa geser urut; tombol "Jadikan foto utama" pada foto tambahan (satu ketukan) memakai `photo_order[]`. Portal boleh geser |
| 9 | **`SESI_AKAN_BERAKHIR` masuk kotak Notifikasi (H10)?** §8 menyimpan semua push di `tbr_notifications` | Jangan tampilkan di H10 (kedaluwarsa dalam 10 menit dan membingungkan bila dibaca belakangan); simpan untuk audit saja (`is_listed = false`) |
| 10 | **H28 butuh alasan sesi terakhir** — E21 `session = null` saat OFFLINE, tanpa `end_reason` | E21 tambah `last_session_end: { reason, ended_at, spot_name, last_location_at } \| null`, hanya bila berakhir oleh sistem/Admin dalam 12 jam terakhir dan belum ada sesi baru |
| 11 | **Batas 10 tempat & calon pengganti** tidak diketahui app (konfigurasi teknis) | E46 `meta: { count, max, replace_candidate: { id, name } \| null }` agar H25 bisa menampilkan "Tempat baru akan menggantikan Gang Mawar" sebelum pedagang menekan |
| 12 | **Lapak tanpa foto lapak** (didaftarkan Admin jalur A bila W04 tidak mewajibkan foto) bertentangan dengan "lapak selalu punya foto" (E51b) | H24 menampilkan kotak "Belum ada foto lapak" + tombol **Tambah Foto** (mockup keadaan "Tanpa foto lapak"); pembeli melihat ilustrasi gerobak (T7). Pastikan PLAN-01 W04 konsisten |
| 13 | **Berhenti dari notifikasi permanen** — §8 "konfirmasi di app" berarti app terbuka | Sesuai: aksi [Berhenti] membuka H07 + dialog "Berhenti jualan?" [Belum] [Berhenti]. Tombol Berhenti di kartu sesi tetap **tanpa** dialog (v2.2) |

---

## Referensi

PLAN-02 AT2-01..AT2-63, E21–E29, E40–E51, U2-01..U2-64 · BP-02, BP-03, BP-09 · STATUS_FLOW §3, §3.1, §6 · USER_STORY D1, D2, D5 · USER_REQUIREMENTS PR-01..05, UR-KAT, UR-LOK · DECISION_LOG KPT-135..150, KPT-158 · DESIGN_SYSTEM v2.4.

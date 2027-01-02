# Spesifikasi layar — PLAN-02 Lapak (Portal Admin)

| | |
|---|---|
| Versi | 1.0 · 2027-01-01 |
| Pemilik | kl-uiux-expert |
| Rencana | [PLAN-02-lapak.md](../project-plan/PLAN-02-lapak.md) §6 (portal), §3.2 (aturan 02a), §3.3 (AT2-36, 50, 51, 52–54), §4.1 (`end_reason`), §5.1 (data), §7 E40–E51 (pesan error), §8 (notifikasi) |
| Keputusan | KPT-135..150 (KP2-01..16, semua rekomendasi analis disetujui) · KPT-158 (foto lapak publik diperkecil) |
| Mockup | [mockup/25-plan02-admin.html](mockup/25-plan02-admin.html) — 1440 lebar, tombol "Tablet 1024" di bar review |
| Titik awal | [mockup/22-plan01-admin.html](mockup/22-plan01-admin.html) (W02–W05) · [mockup/10-tema-web-dashboard.html](mockup/10-tema-web-dashboard.html) · implementasi portal saat ini (`pages/Admin/Sellers/Show.tsx` belum punya "Ubah data") |
| Design system | [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) v2.3 §12 (web) — **tidak diubah**; usulan token di bagian akhir dokumen ini |
| Pasangan app | SPEC-PLAN-02-lapak.md + mockup 24 (app Pedagang, ditulis terpisah). Isian W13 = H23, W14 = H25/H26, W15 = H24 |

**Paket** (KPT-135): **02a** = W13, W14, W15, W04, W05 (tab & ringkasan katalog/tempat) — bisa dikerjakan sebelum token login (KPT-150) · **02b** = W05 kartu Sesi sekarang + Hentikan sesi + 10 sesi terakhir, W03 kolom Jualan, W02 kartu & cincin.

**Prinsip yang dipakai**

1. **Admin mendampingi pedagang awam (BP-09):** isian wajib minimal (produk = nama + harga), aksi berulang tanpa membuka/menutup layar (tambah beruntun dengan Enter), sakelar berlaku seketika tanpa tombol simpan.
2. **Satu bahasa dengan app pedagang:** "dagangan" (bukan "produk/katalog") di semua label portal; label status persis STATUS_FLOW §6.
3. **Penanda non-status = tag** (garis tipis + ikon, DESIGN_SYSTEM §12.3): "Disembunyikan Admin", "Belum ada foto", "Diubah Admin", "Utama", "Sedang dipakai", "Lewat tengah malam". Chip berwarna hanya untuk status verifikasi dan status jualan.
4. **Waktu** selalu dalam zona lapak dengan label (`14.30 WIB`, BR-WKT-05); Rupiah `Rp15.000`; desimal km pakai koma (`0,5 km`).
5. Tombol ≥ 44 px (kecil 36), sentuh nyaman di tablet; warna tidak pernah satu-satunya penanda.

---

## Ringkasan layar

| # | Layar | Rute (Inertia) | Paket | Referensi |
|---|---|---|---|---|
| W02 *(diubah)* | Dashboard | `GET /admin` | 02b | §6, BP-09 |
| W03 *(diubah)* | Daftar pedagang | `GET /admin/sellers?selling=…` | 02b | §6, STATUS_FLOW §6 |
| W04 *(diubah)* | Daftarkan — halaman sukses | `GET /admin/sellers/{seller}/registered` | 02a | PLAN-01 §W04, §6 |
| W05 *(diubah)* | Detail pedagang | `GET /admin/sellers/{seller}` | 02a/02b | §6, KPT-145, AT2-36/50/51/52–54/60/61 |
| W13 | Dagangan (katalog) | `GET /admin/sellers/{seller}/products` | 02a | AT2-01..08, KPT-136, KPT-147, UR-KAT-07 |
| W14 | Tempat & jadwal | `GET /admin/sellers/{seller}/spots` | 02a | AT2-10..16, KPT-139, KPT-142 |
| W15 | Pengaturan lapak | `GET /admin/sellers/{seller}/settings` | 02a | AT2-20..24, KPT-138, KPT-158 |

Semua halaman: sesi cookie Admin, **ADMIN dan SUPER_ADMIN** boleh (PLAN-02 §6). Setiap aksi ubah menulis `tbh_audit_logs` dan memicu notifikasi gabungan `LAPAK_DIPERBARUI_ADMIN` (KPT-147), kecuali yang punya notifikasi sendiri (`PRODUK_DISEMBUNYIKAN`, `SESI_DIHENTIKAN_ADMIN`).

### Aksi tulis (usulan untuk kl-web; nama handler mengikuti pola resource/sub-resource di `AGENTS.md`)

| Aksi | Metode & path | Audit | Catatan |
|---|---|---|---|
| Tambah dagangan | `POST …/products` (multipart) | `product.create` | Tambah cepat & panel memakai rute yang sama |
| Ubah dagangan | `POST …/products/{product}` + `_method=PATCH` (multipart) | `product.update` | Kirim `updated_at` yang dimuat (lihat Pertanyaan #6) |
| Tersedia/Habis | `PATCH …/products/{product}/availability` | `product.availability` | Tanpa reload halaman (`preserveScroll`, optimistik) |
| Tambah foto dari baris | `POST …/products/{product}/photos` | `product.update` | Satu file atau banyak |
| Sembunyikan / Tampilkan lagi | `PUT` / `DELETE …/products/{product}/visibility` | `product.hide` / `product.unhide` | Push `PRODUK_DISEMBUNYIKAN` hanya saat sembunyi |
| Hapus dagangan | `DELETE …/products/{product}` | `product.delete` | Hapus lunak |
| Urutan | `PUT …/products/order` `{ ids: [...] }` | `product.reorder` | Harus memuat semua produk aktif (sama dengan E45) |
| Tambah / ubah tempat | `POST …/spots`, `POST …/spots/{spot}` + `_method=PATCH` | `spot.create` / `spot.update` | Jadwal dikirim bersama (satu simpan) → `schedule.replace` |
| Jadikan utama | `PUT …/spots/{spot}/primary` | `spot.update` | |
| Hapus tempat | `DELETE …/spots/{spot}` | `spot.delete` | 409 bila sedang dipakai |
| Simpan pengaturan | `POST …/settings` + `_method=PATCH` (multipart, foto opsional) | `seller.settings_update` (+ `seller.profile_update` untuk identitas, usulan) | |
| Hentikan sesi | `DELETE /admin/sellers/{seller}/session` | `session.admin_stop` | Body opsional `{ note }` |

`…` = `/admin/sellers/{seller}`. Error validasi dikembalikan sebagai error Inertia per field (setara 422 `DATA_TIDAK_VALID`), dengan **teks pesan sama persis** dengan API E40–E51 agar app & portal berbunyi sama.

---

## Komponen bersama baru

| Komponen | Aturan |
|---|---|
| **Tab lapak** `<SellerTabs>` | Di bawah kepala halaman W05/W13/W14/W15: **Ringkasan · Dagangan {n} · Tempat & jadwal {n} · Pengaturan lapak**. Tinggi 46, aktif = teks `#9A3412` + garis bawah 3 px oranye (`aria-current="page"`). Angka = produk aktif / tempat aktif. Titik kuning pada tab Pengaturan bila ada perubahan belum disimpan. Gulir horizontal di layar sempit, tanpa scrollbar. Kepala halaman (nama lapak + chip verifikasi) dan breadcrumb `Dashboard › Pedagang › {nama lapak} › {tab}` sama di keempat halaman |
| **Panel samping** `<Drawer>` | Dari kanan, lebar 540 (W13) / 640 (W14), sudut kiri 24, latar redup; kepala (judul + keterangan + × 40 px), isi bergulir, kaki tetap (aksi). Esc / klik latar = tutup; bila ada isian berubah → konfirmasi "Buang perubahan?". Fokus pertama ke isian Nama; fokus dikunci di panel. < 900 px: lebar penuh tanpa sudut |
| **Tag "Diubah Admin"** | Tag biru garis tipis; `title`/tooltip "Diubah {nama Admin} · {tanggal jam zona}". Di portal tampil bila perubahan terakhir item itu oleh Admin; sebaliknya tag abu "Diubah pedagang {jam}" bila diubah pedagang hari ini (membantu Admin yang sedang mendampingi lewat telepon) |
| **Riwayat perubahan** `<ChangeLog>` | Linimasa di bawah W13 dan W15 (W14: di W05 Jejak audit). Setiap baris diawali penanda pelaku **Admin** (biru) / **Pedagang** (cokelat) / **Sistem** (abu), lalu aksi + nilai lama → baru. Maks. 10 terbaru + tautan "Semua jejak audit →" (W05). Banner info di atasnya menyebut kapan notifikasi gabungan terakhir terkirim dan kapan paling cepat berikutnya (KPT-147) |
| **Penanda pelaku** | Label kecil 20 px sudut 6: Admin `--c-info-soft`/`#1E3A8A`; Pedagang `--c-secondary-soft`/`--c-secondary`; Sistem `--st-abu-*` |

---

## W13 Dagangan

**Tujuan.** Admin mengisi dan merapikan dagangan pedagang dengan cepat (sering sambil duduk bersama pedagang atau lewat telepon), serta menyembunyikan dagangan yang melanggar.

**Masuk dari:** tab Dagangan, kartu "Dagangan" di W05, tombol "Isi dagangan" di W04 sukses, kartu "Lapak tanpa dagangan" W02 (usulan). Dari W04 → fokus langsung ke isian Nama tambah cepat.

### Susunan

1. Kepala + tab. Di bawah judul: chip jualan bila sedang sesi + "Perubahan langsung terlihat pembeli (≤ 15 detik)".
2. **Kotak Tambah dagangan** (kartu bergaris oranye lembut, selalu di atas):

   | Isian | Aturan |
   |---|---|
   | Nama dagangan * | 2–60 huruf (dipangkas spasi). Peringatan lunak (kuning, tidak menolak) bila nama sama persis (abaikan besar-kecil huruf) sudah ada: "Nama ini sudah ada. Tetap boleh disimpan (mis. ukuran berbeda)." (AT2-02) |
   | Harga * | Hanya angka, format ribuan otomatis saat diketik (`15000` → `15.000`), awalan "Rp". Rp100–Rp10.000.000. Bila nilai < 100 tampil saran biru **"Maksud Anda Rp{n×1.000}?"** (klik = isi); tidak pernah diubah otomatis |
   | Satuan | Opsional, ≤ 20 huruf, saran dari daftar (porsi, mangkuk, gelas, biji, bungkus, tusuk, ikat, kg) |
   | **Tambah** | Juga **Enter** di isian mana pun |

   Setelah berhasil: isian dikosongkan, fokus kembali ke Nama, baris baru tampil **paling atas** (AT2-05) dengan latar hijau muda 4 detik dan tag "Baru ditambah"; toast "**{nama} ditambahkan.** {n} dari 200. Ketik dagangan berikutnya." + **Batalkan** (5 detik, = hapus lunak). Default Tersedia (AT2-04). Tautan "Isi lengkap (foto, keterangan, stok)" membuka panel kosong dengan nama & harga yang sudah diketik ikut terbawa.

3. **Toolbar:** cari (nama, di sisi klien karena maks. 200) + segmen saring **Semua · Tersedia · Habis · Disembunyikan · Belum ada foto** dengan angka.
4. **Tabel** (urut `sort_order`, sama dengan app):

   | Kolom | Isi |
   |---|---|
   | Pegangan | Geser untuk urutan; keyboard: fokus pegangan → ↑/↓, Spasi untuk lepas. **Nonaktif** (redup + tooltip) bila saringan ≠ Semua atau ada kata kunci, karena urutan harus memuat semua produk |
   | Foto | Thumbnail 48 (foto pertama) + angka bila > 1 foto. **Tanpa foto:** kotak putus-putus "+ Foto" yang langsung membuka pemilih file (boleh pilih banyak) dan mengunggah tanpa membuka panel; juga bisa seret file ke baris. Habis/tersembunyi: thumbnail abu-abu redup |
   | Dagangan | Nama (tebal) + baris kecil "satuan · keterangan" (dipotong 1 baris) |
   | Harga | `Rp15.000`, rata kanan |
   | Tersedia | Sakelar + label teks **Tersedia/Habis** (berubah bersama). Berlaku seketika (optimistik; gagal → kembali + toast "Belum tersimpan. Coba lagi.") |
   | Stok | Angka bila hitung stok nyala (0 merah), selain itu "—". Hanya Admin & pedagang (KPT-127) |
   | Keterangan | Tag: **Disembunyikan Admin: {alasan}** (merah, ikon mata dicoret; tooltip pelaku, waktu, catatan) · **Belum ada foto** (kuning, KPT-136) · **Habis otomatis: stok 0** · **Diubah Admin** / **Diubah pedagang {jam}** |
   | Aksi | Tautan **Ubah** · **Sembunyikan** (atau **Tampilkan lagi**) · **Hapus** |

   Baris Habis: teks harga & nama abu (`--row-off-fg`). Baris disembunyikan: latar `--row-hidden-bg`.

5. **Riwayat perubahan dagangan** (komponen bersama).

### Panel Tambah / Ubah dagangan

Isian sama dengan H23 (urutan: foto, nama, harga, sakelar Tersedia, lalu "Isian lain (boleh dikosongkan)" yang tertutup saat tambah dan terbuka saat ubah bila ada isinya).

| Isian | Aturan |
|---|---|
| Foto | Kisi 5 kotak, maks. **5** (AT2-01). Seret beberapa file sekaligus; geser untuk urutan, yang pertama berlabel **Utama**. JPG/PNG/WEBP ≤ 5 MB dicek di peramban sebelum unggah; server mengompres (AT2-09). Kotak gagal merah + pesan per file |
| Nama *, Harga * | Sama dengan tambah cepat, penghitung "10/60" |
| Tersedia | Sakelar (tambah: nyala) |
| Satuan | Isian + chip saran (pilih = isi) |
| Keterangan | ≤ 300 huruf, penghitung |
| Hitung stok | Sakelar (mati default, AT2-06) → isian jumlah 0–9.999 wajib bila nyala. Keterangan: "Mati = cukup geser Tersedia/Habis. Bila nyala, stok 0 membuat dagangan otomatis Habis. Angka stok tidak terlihat pembeli." |

Kaki panel — **Tambah:** "Simpan" (bergaris) + **"Simpan & Tambah Lagi"** (utama; `Ctrl+Enter`) → panel tetap terbuka, dikosongkan. **Ubah:** "Hapus dagangan" (tautan merah, kiri) · Batal · **Simpan**. Keterangan di bawah harga saat ubah: "Harga baru hanya berlaku untuk pesanan berikutnya." (AT2-07).

### Dialog

| Dialog | Isi |
|---|---|
| **Sembunyikan** (AT2-08) | Judul `Sembunyikan "{nama}" dari pembeli?`; keterangan "Dagangan hilang dari Detail Lapak dan pencarian. Pedagang tetap melihatnya berlabel 'Disembunyikan Admin' beserta alasan, dan tidak bisa menampilkannya sendiri." Alasan * (radio grup `PRODUK_SEMBUNYI`: Melanggar aturan · Foto tidak pantas · Harga tidak wajar / menyesatkan · Bukan barang dagangan · Lainnya (lihat catatan)). Catatan untuk pedagang ≤ 255, **wajib bila Lainnya**. Tombol **Sembunyikan** (merah) |
| **Tampilkan lagi** | Tanpa dialog: satu klik + toast "{nama} tampil lagi ke pembeli." + Batalkan 5 detik |
| **Hapus** | `Hapus "{nama}"?` · "Dagangan hilang dari app pedagang dan pembeli. Riwayat pesanan lama tidak berubah. Pedagang diberi tahu lewat notifikasi ringkas." Tombol **Hapus** (merah) |

### Keadaan

| Keadaan | Tampilan |
|---|---|
| Ada data | Seperti di atas |
| **Kosong** | Kotak tambah cepat tetap di atas (fokus ke Nama) + keadaan kosong berilustrasi: "Belum ada dagangan" / "Ketik nama dan harga di kotak 'Tambah dagangan' di atas, lalu tekan Enter. Ulangi untuk dagangan berikutnya. Foto bisa ditambahkan nanti." + tombol "Isi lengkap dengan foto" |
| Tambah beruntun | Baris baru hijau + toast Batalkan (lihat Susunan 2) |
| Memuat | Kerangka 3 baris (thumbnail + 2 garis + sakelar) |
| Hasil saring/cari kosong | `Tidak ada dagangan "{kata}"` / "Coba kata lain, atau tambahkan sebagai dagangan baru di atas." + Hapus pencarian |
| **Validasi 422** | Spanduk merah di atas isi panel "Periksa {n} isian yang ditandai merah" + isian merah dengan pesan di bawahnya (lihat tabel pesan). Fokus ke isian salah pertama |
| **Batas 200** | Spanduk kuning "Dagangan sudah 200 (batas) — Hapus dagangan yang tidak dijual lagi sebelum menambah yang baru." + [Tampilkan yang Habis]; isian tambah cepat & "Isi lengkap" mati |
| **Disembunyikan Admin** | Baris berlatar merah sangat muda + tag merah + aksi "Tampilkan lagi". Admin tetap bisa mengubah isi (AT2-08) |
| **Bentrok** (usulan, Pertanyaan #6) | Spanduk merah di panel: "Pedagang baru saja mengubah dagangan ini — Diubah dari HP pukul 14.31 (harga Rp15.000 → Rp16.000). Isian Anda belum disimpan." + [Muat data terbaru]; Simpan mati |
| Gagal muat / server mati | Spanduk merah "Dagangan belum bisa dimuat. Periksa koneksi lalu coba lagi." + Muat ulang (pola W03) |
| Lapak belum terverifikasi / nonaktif | Halaman tetap bisa diisi (Admin boleh menyiapkan dagangan); spanduk info "Lapak belum tampil ke pembeli ({status})." |

### Pesan error (sama dengan E40–E45)

| Field / kode | Pesan |
|---|---|
| `name` | Nama dagangan 2–60 huruf. |
| `price` | Harga Rp100 sampai Rp10.000.000. |
| `unit` | Satuan paling banyak 20 huruf. |
| `description` | Keterangan paling banyak 300 huruf. |
| `stock_qty` | Isi jumlah stok 0–9.999. |
| `BATAS_TERCAPAI` (produk) | Dagangan sudah 200. Hapus yang tidak dijual lagi. |
| `BATAS_TERCAPAI` (foto) | Foto paling banyak 5. |
| `FILE_TERLALU_BESAR` / cek peramban | {nama file} lebih dari 5 MB. Pilih foto lain atau perkecil dulu. |
| Jenis file | {nama file} bukan foto JPG, PNG, atau WEBP. |
| `reason` (sembunyikan) | Pilih alasan. |
| `note` (alasan Lainnya) | Tulis catatan untuk alasan Lainnya. |
| `TIDAK_DITEMUKAN` | Dagangan ini sudah dihapus. Daftar dimuat ulang. (toast) |
| Urutan tidak lengkap | Urutan belum tersimpan karena daftar berubah. Daftar dimuat ulang. (toast) |

### Keluar ke

W05 / W14 / W15 (tab), W05 Jejak audit.

---

## W14 Tempat & jadwal

**Tujuan.** Admin mencatat tempat mangkal pedagang beserta jadwal rutin, agar pembeli melihat "Biasanya di sini" dengan jam yang benar.

**Masuk dari:** tab, kartu "Tempat & jadwal" W05, W04 sukses "Atur tempat & jadwal".

### Susunan

Dua kolom (≥ 900 px; di bawahnya bertumpuk): **daftar tempat** (kiri) dan **peta semua tempat** (kanan, pin Mangkal bernomor sesuai daftar, klik pin = buka tempat). Tombol utama **Tambah Tempat** di kepala halaman. Sub judul daftar: "{n} dari 10 · pembeli melihat 5 teratas sebagai 'Biasanya di sini'". Keterangan kepala: "Jam mengikuti waktu lapak (WIB)."

Kartu tempat (urut: utama, lalu `last_used_at` terbaru — sama dengan H25):

| Elemen | Isi |
|---|---|
| Nomor | Bulatan cokelat kecap, sama dengan pin |
| Nama + tag | **Utama** (bintang, tag oranye lembut) · **Sedang dipakai** (tag hijau, kartu bergaris hijau) · **Diubah Admin** |
| Baris 2 | Alamat · patokan · daerah; "Dibuat pedagang dari HP" bila sumbernya GPS |
| Jadwal | Satu baris per kelompok hari: "Sen–Jum 06.00–10.00"; lintas tengah malam + tag ungu "selesai Minggu 02.00" (ikon bulan); tanpa jadwal → "Jadwal tidak tetap" (istilah sama dengan PLAN-03) |
| Terakhir dipakai | "Terakhir dipakai Kam 31 Des · 06.10 WIB" / "Dipakai sejak 13.05 WIB hari ini" / "Belum pernah dipakai" |
| Aksi | Ubah · Jadikan utama (bukan pada yang utama) · Hapus |

### Panel Tambah / Ubah tempat (640 px)

| Isian | Aturan |
|---|---|
| Titik di peta * | Komponen peta W04: klik peta / geser pin. Di bawahnya isian koordinat yang menerima tempel `-7,7712, 110,3778`, `-7.7712,110.3778`, atau tautan Google Maps berkoordinat (diurai di peramban; tanpa API geocoding berbayar, KPT-148) |
| Daerah | Terisi otomatis dari kelurahan `tbm_areas` terdekat; bisa dipilih ulang (cari nama). Teks bebas hanya bila tidak ada yang cocok |
| Nama tempat | Opsional. Kosong → placeholder memperlihatkan nama otomatis yang akan dipakai ("Otomatis: Dekat Sinduadi", AT2-14). ≤ 60 huruf (usulan, sama dengan nama produk) |
| Patokan, Alamat | Opsional (BR-LOK-11) |
| Foto tempat | Opsional, satu foto; bisa diganti/dihapus |
| **Jadwal** | Daftar baris; tiap baris: **chip hari** Sen…Min (pilih banyak, 40 px) + **jam mulai** "sampai" **jam selesai** (isian 92 px, ketik `1600`/`16`/`16.00`/`16:00` → dirapikan `16.00`, 24 jam) + hapus baris. Pintasan: "Setiap hari", "Sen–Jum", "Sab–Min" (mengisi chip baris yang sedang difokus atau baris baru). "+ Tambah baris jadwal". Bila jam selesai ≤ jam mulai → tag ungu otomatis **"Lewat tengah malam · selesai {hari berikut} {jam}"** (KPT-142; lama maks. 24 jam otomatis karena mulai ≠ selesai). Keterangan: "Mengubah jadwal tidak mengubah sesi yang sedang berjalan." (AT-10) |
| Jadikan tempat utama | Kotak centang |

Satu tombol **Simpan Tempat** menyimpan data tempat + seluruh jadwal (server: ganti semua baris jadwal dalam satu transaksi, E50). Satu baris dengan banyak hari disimpan sebagai beberapa baris `day_of_week` (satu per hari) dan dikelompokkan lagi saat ditampilkan.

### Aturan & keadaan

| Keadaan | Tampilan |
|---|---|
| Daftar | Seperti di atas |
| **Kosong** | Keadaan kosong: "Belum ada tempat mangkal" / "Pedagang keliling boleh tanpa tempat. Tempat juga tercatat otomatis saat pedagang memilih Mangkal di HP-nya." + Tambah Tempat |
| **Tempat kembar** (AT2-11) | Saat titik dipilih dalam `lokasi.mangkal_radius_m` dari tempat lain: lingkaran radius tempat itu tampil di peta + spanduk kuning "Titik ini {jarak} m dari '{nama}' — Kemungkinan tempat yang sama. Pakai tempat itu saja agar jadwal tidak terpecah." [Buka {nama}] [Tetap tempat baru]. Tidak menolak |
| **Tempat penuh** (KPT-139) | 10 tempat aktif: tombol Tambah mati + spanduk kuning "Tempat sudah 10 (batas) — Hapus tempat yang tidak dipakai lagi sebelum menambah. Saran: **{nama}** — tanpa jadwal, terakhir dipakai {tanggal}." [Hapus tempat ini]. Bila tidak ada calon (semua utama/berjadwal): "Semua tempat berjadwal. Hapus salah satu bila sudah tidak dipakai." **Admin tidak memakai hapus otomatis** (Pertanyaan #2) |
| **Jadwal salah (422)** | Spanduk merah di panel + baris merah dengan pesan di bawahnya (tabel pesan) |
| Jadwal bertumpuk dengan tempat lain | Peringatan kuning di baris: "{Hari} {jam} bertumpuk dengan jadwal di '{tempat lain}'. Tetap boleh disimpan." (AT2-13) |
| **Hapus — tempat sedang dipakai (409)** | Dialog: "Tempat ini sedang dipakai — **{nama}** sedang dipakai pedagang untuk mangkal sejak {jam}. Tempat bisa dihapus setelah pedagang pindah, berhenti, atau sesinya dihentikan." [Tutup] [Lihat sesi di Ringkasan]. Tombol Hapus tidak dimatikan lebih dulu — status bisa berubah sejak halaman dimuat |
| Hapus tempat biasa | Dialog "Hapus '{nama}'? Jadwalnya ikut terhapus dan tidak tampil lagi ke pembeli." Bila utama: tambah "**{nama lain}** menjadi tempat utama." (AT2-15) |
| Gagal muat / server mati | Spanduk merah + Muat ulang |

### Pesan error

| Field / kode | Pesan |
|---|---|
| `lat`/`lng` | Pilih titik di peta. / Koordinat tidak dikenali. Contoh: -7,7712, 110,3778. |
| `name` | Nama tempat paling banyak 60 huruf. |
| `schedules.{i}.days` | Pilih minimal satu hari. |
| `schedules.{i}.start/end` | Jam tidak valid. Contoh: 16.00. · Jam mulai dan jam selesai tidak boleh sama. |
| `schedules` (tumpuk) | Jam bertumpuk pada hari {Hari}. |
| `BATAS_TERCAPAI` | Tempat sudah 10. Hapus tempat yang tidak dipakai lagi. |
| `TEMPAT_SEDANG_DIPAKAI` (409) | Dialog di atas |

---

## W15 Pengaturan lapak

**Tujuan.** Admin mengubah data lapak yang hanya boleh diubah Admin (identitas) dan membantu pedagang mengatur foto, antar, kontak, dan zona. Mengisi celah "Ubah data" W05 PLAN-01 yang belum ada di portal (PLAN-02 §6 catatan).

**Masuk dari:** tab, tautan "Ubah di Pengaturan lapak →" di kartu Data lapak W05.

### Susunan (satu formulir, kartu per bagian)

| Kartu | Isian | Aturan |
|---|---|---|
| **Identitas lapak** · tag "Hanya Admin" | Nama usaha * (2–60, penghitung) · Kategori * (kategori aktif W08) · Tipe * (kartu pilihan Keliling / Mangkal / Keliling & Mangkal) | KPT-138: pedagang tidak punya isian ini. Keterangan: "Hanya bisa diubah Admin. Pedagang meminta lewat tombol 'Minta ubah lewat Admin' di HP." Tipe: "Tipe hanya menentukan cara jualan awal. Pedagang tetap bisa berganti Keliling/Mangkal saat berjualan." |
| **Foto lapak** | Foto saat ini + sumber ("Diganti pedagang · 20 Des 2026 · 14.02 WIB") + **Ganti Foto** | Wajib selalu ada: tidak ada tombol Hapus. KPT-158: "Pembeli melihat **salinan yang diperkecil** dari foto ini di peta dan Detail Lapak. Foto KTP disimpan terpisah dan tidak pernah tampil ke pembeli. Jangan unggah foto KTP atau foto wajah orang lain di sini." |
| **Antar** | Sakelar **Melayani antar** → Ongkir per pesanan (Rp0–Rp50.000, default Rp0) · Radius antar (0,5–10 km kelipatan 0,5; kosong = parameter, placeholder menampilkan nilainya "2") | AT2-20. Isian ongkir/radius disembunyikan saat sakelar mati (nilai lama disimpan) |
| **Kontak** | Sakelar "Tampilkan tombol telepon & WhatsApp di halaman lapak" | AT2-21, teks C3-03 + "Nomor tidak pernah ditampilkan sebagai teks." |
| **Zona waktu** | Segmen WIB / WITA / WIT + tag sumber ("Otomatis dari posisi" / "Diatur Admin") | Pilih manual = `timezone_source ADMIN` (AT2-33). Lihat Pertanyaan #5 untuk kembali ke otomatis |
| **Riwayat perubahan pengaturan** | Komponen bersama | |

**Kaki formulir menempel:** kiri "Semua perubahan tersimpan." / "**{n} perubahan belum disimpan**" / "**{n} isian perlu diperbaiki**"; kanan **Batalkan Perubahan** + **Simpan Perubahan** (mati bila tidak ada perubahan). Pindah tab / tinggalkan halaman dengan perubahan → dialog "Tinggalkan tanpa menyimpan?" [Tetap di sini] [Tinggalkan].

### Keadaan

| Keadaan | Tampilan |
|---|---|
| Normal | Semua tersimpan, tombol simpan mati |
| Ada perubahan | Titik kuning di tab + teks kaki + tombol aktif |
| **Validasi 422** | Spanduk merah atas "Periksa {n} isian yang ditandai merah" + pesan per isian |
| Pedagang sedang berjualan | Spanduk info: "Pedagang sedang berjualan ({mode}). Mematikan 'Melayani antar' langsung mematikan 'Bisa antar sekarang' di HP pedagang. Perubahan lain berlaku seketika." (AT2-20) |
| Tersimpan | Toast "Pengaturan lapak disimpan. Pedagang diberi tahu dalam 10 menit." + baris baru di riwayat |
| Bentrok | Sama dengan W13 (Pertanyaan #6) |

### Pesan error

| Field | Pesan |
|---|---|
| `business_name` | Nama usaha 2–60 huruf. |
| `category_id` | Pilih kategori. / Kategori ini sudah tidak aktif. Pilih kategori lain. |
| `seller_type` | Pilih tipe lapak. |
| `delivery_fee` | Ongkir Rp0–Rp50.000. |
| `delivery_radius_km` | Radius 0,5–10 km, kelipatan 0,5. |
| `stall_photo` | (ukuran/jenis sama dengan W13) |

---

## W05 Detail pedagang *(diubah)*

**Perubahan terhadap PLAN-01:**

1. **Tab lapak** di bawah kepala halaman.
2. **Kartu Sesi sekarang** (hanya lapak TERVERIFIKASI; paket 02b) — di atas, lebar penuh, garis kiri 6 px berwarna sesuai keadaan.
3. **Dua kartu ringkas** menggantikan kartu "Titik mangkal": **Dagangan** ("12 dagangan" + "9 tersedia · 2 habis · 1 disembunyikan Admin" + tag "2 belum ada foto") dan **Tempat & jadwal** ("3 tempat" + "Utama: {nama} · {jadwal}" + tag "{n} tanpa jadwal"); keduanya tautan ke W13/W14.
4. Kartu **Data lapak** mendapat tautan "Ubah di Pengaturan lapak →" (W15). Tombol kepala "Ubah data" PLAN-01 tidak dipakai (diganti W15).
5. Kartu **10 sesi terakhir** (02b).
6. **Jejak audit** memuat aksi PLAN-02 (dagangan, tempat, jadwal, pengaturan, hentikan sesi) dengan pelaku.
7. Dialog **Nonaktifkan** mendapat kalimat "Sesi jualan yang berjalan ikut dihentikan." (AT2-36).

### Kartu Sesi sekarang

| Baris | Sumber | Aturan tampil |
|---|---|---|
| Kepala | `selling_status`, mode, tempat | Chip besar **Sedang Berjualan** (hijau) / **Istirahat** (kuning) / **Tidak Berjualan** (abu) + tag mode "Keliling" atau "Mangkal · {tempat}" + "sejak {jam} · {lama}" |
| Lokasi diterima | `location_at`, `accuracy_m`, `last_device` | Keliling: "{n} menit lalu · 14.29 WIB" + "Akurasi 12 m · dari Redmi 9A". Mangkal: baris "Tempat dipilih {jam} · {tempat}" |
| **Terlihat pembeli** | dihitung seperti AT2-50 | **Ya** (hijau, ikon mata) / **Ya, berlabel Istirahat** / **Tidak** (kuning, mata dicoret) + alasan & cara pulih: Keliling "Lokasi terakhir {n} menit lalu (lebih dari 10 menit). Pin muncul lagi begitu HP pedagang mengirim lokasi."; Mangkal "Keluar dari tempat pukul {jam} ({n} menit lalu) dan belum menjawab 'Anda pindah tempat?'. Pin disembunyikan setelah 5 menit. Pin muncul lagi setelah pedagang menjawab atau kembali ke tempat." Angka menit dari parameter |
| Bisa antar sekarang | `delivery_available_now` | "Ya · ongkir Rp3.000 · sampai 2 km" / "Tidak" / "— Tidak berlaku saat istirahat" |
| Akhir otomatis | `auto_end_at` | Jam (+ hari bila bukan hari ini) + sebab: "Bila tidak ada lokasi baru selama 60 menit. Pedagang diingatkan 10 menit sebelumnya." / "{n} menit setelah jadwal selesai ({jam})" / "12 jam setelah tempat dipilih (tempat ini tanpa jadwal)." / Istirahat: "Istirahat tidak menghentikan hitungan ini." |
| Peta kecil | `lat/lng` live | Pin Keliling di posisi GPS / pin Mangkal di titik tempat; label "Posisi terakhir · hanya untuk Admin" (AT2-61). Tanpa jejak |
| Aksi | | **Hentikan sesi** (merah bergaris, ikon stop) + keterangan "Untuk pedagang yang lupa menekan Berhenti. Lapak tetap aktif." Saat tidak terlihat: tambah **Tanya lewat WhatsApp** (pesan terisi "Halo Pak/Bu {nama}, apakah masih berjualan di {tempat}?") |
| Tidak berjualan | sesi terakhir | "Terakhir berjualan: {hari tanggal} · {mulai}–{selesai} WIB" + "{mode} · {tempat} · diakhiri: {alasan}" + "Bisa berjualan? Ya · pedagang cukup menekan Mulai Jualan di HP" + kotak kecil "Tidak tampil di peta pembeli — Tempat mangkal tetap tampil sebagai 'Biasanya di sini'." Tanpa tombol Hentikan |

Data kartu dimuat bersama halaman; tombol kecil "Muat ulang" (ikon) di kepala kartu, **tanpa** pembaruan otomatis (Pertanyaan #7).

### Hentikan sesi (KPT-145)

Dialog: judul "Hentikan sesi jualan {nama lapak}?"; keterangan "Gunakan bila pedagang sudah pulang tetapi lupa menekan Berhenti Jualan."; daftar dampak (ikon + teks): "Pin langsung hilang dari peta pembeli (paling lama 15 detik)." · "Lapak **tetap aktif**. Pedagang bisa Mulai Jualan lagi kapan saja." · "Pedagang menerima notifikasi 'Sesi jualan dihentikan Admin'."; **Catatan (opsional, hanya terlihat Admin)** ≤ 255 → disimpan di audit. Tombol Batal · **Hentikan Sesi** (merah). Setelah PLAN-04 aktif dan ada pesanan berjalan: tambah baris kuning "{n} pesanan sedang berjalan tidak dibatalkan." (AT2-36).

| Hasil | Tampilan |
|---|---|
| Berhasil | Kartu menjadi Tidak Berjualan "diakhiri: **Dihentikan Admin ({nama})** · pedagang sudah diberi tahu"; toast "Sesi {nama lapak} dihentikan. Pedagang sudah diberi tahu."; baris baru di 10 sesi terakhir & jejak audit |
| Sesi sudah berakhir (409 `SESI_TIDAK_AKTIF`) | Bukan error: toast info "Sesi sudah berakhir sebelumnya: pedagang menekan Berhenti pukul 14.34. Data sudah dimuat ulang." |
| Gagal jaringan | Dialog tetap terbuka, pesan merah "Belum berhasil. Coba lagi." |

### 10 sesi terakhir

Tabel: **Tanggal** ("Hari ini" / "Kam 31 Des") · **Jam** ("06.12 – berjalan" / "18.20 – 01.48") · **Lama** ("8 j 18 m") · **Mode** (mode awal) · **Diakhiri** = penanda pelaku + label `end_reason`:

| `end_reason` | Pelaku | Label |
|---|---|---|
| `PEDAGANG` | Pedagang | Berhenti sendiri |
| `PINDAH_TEMPAT_BERHENTI` | Pedagang | Berhenti saat pindah tempat |
| `AUTO_TANPA_LOKASI` | Sistem | Otomatis: tanpa kabar lokasi |
| `AUTO_JADWAL_SELESAI` | Sistem | Otomatis: jadwal selesai |
| `AUTO_MANGKAL_MAKS` | Sistem | Otomatis: batas lama mangkal |
| `ADMIN_HENTIKAN` | Admin | Dihentikan Admin ({nama}) |
| `ADMIN_NONAKTIF` | Admin | Lapak dinonaktifkan |
| `AKUN_NONAKTIF` | Admin | Akun dinonaktifkan |

Kosong: "Belum pernah berjualan." Waktu dalam zona sesi (`tbr_selling_sessions.timezone`) dengan label.

---

## W03 Daftar pedagang *(diubah, 02b)*

- Kolom baru **Jualan sekarang**: chip STATUS_FLOW §6 (Sedang Berjualan / Istirahat / Tidak Berjualan) + tag mode untuk yang sedang sesi. Lapak yang tidak TERVERIFIKASI: "—".
- Filter baru **Jualan**: Semua · Sedang berjualan (termasuk Istirahat) · Tidak berjualan. Tersimpan di query string (`?selling=aktif`). Penghitung "37 sedang berjualan · Hapus filter".
- *(Usulan)* Kolom **Dagangan** (jumlah produk aktif, rata kanan) + tag kuning "Kosong" bila 0 dan terverifikasi.

## W02 Dashboard *(diubah, 02b)*

- Kartu angka baru **Sedang berjualan sekarang** = lapak BERJUALAN + ISTIRAHAT; keterangan "{k} keliling · {m} mangkal · {i} di antaranya istirahat"; klik → W03 `?selling=aktif`. 0 → "Pedagang tampil di sini setelah Mulai Jualan". Grid kartu menjadi 3 × 2 (2 × 3 di sempit).
- *(Usulan)* Kartu **Lapak tanpa dagangan** = TERVERIFIKASI dengan 0 produk aktif; "Perlu dibantu isi katalog"; klik → W03 berfilter (Pertanyaan #3).
- Peta **Sebaran pedagang sekarang** berisi pin live (bentuk DESIGN_SYSTEM §12.4 butir 6) + legenda berangka; dimuat saat halaman dibuka.
- Cincin **Pedagang aktif minggu ini** = lapak TERVERIFIKASI dengan ≥ 1 sesi dalam 7 hari terakhir (zona Admin) ÷ jumlah TERVERIFIKASI; warna oranye (aktivitas, §12.4 butir 4); ringkasan teks "117 dari 182 lapak terverifikasi …" (Pertanyaan #8 untuk penyebut).
- Sapaan hero menyebut "**{n} pedagang** sedang berjualan sekarang." sebelum antrian verifikasi.

## W04 Daftarkan — halaman sukses *(diubah, 02a)*

Tombol "Isi katalog" PLAN-01 aktif dengan label **"Isi dagangan"** (bergaris oranye) → W13 dengan fokus tambah cepat; tambah **"Atur tempat & jadwal"** (bergaris abu) → W14. "Kirim lewat WhatsApp" tetap utama. Keterangan: "Dagangan dan jadwal boleh diisi nanti. Foto dagangan boleh menyusul."

---

## Tablet & aksesibilitas

- ≤ 1099 px sidebar mode ikon (PLAN-01). ≤ 900 px: W14 dua kolom bertumpuk (peta di bawah), panel samping lebar penuh, kartu sesi bertumpuk (peta di bawah). Tabel W13 bergulir horizontal; kolom Foto, Dagangan, Tersedia tetap terlihat (kolom Aksi boleh tergulir).
- Semua sakelar `role="switch"` + label teks; chip hari `aria-pressed`; panel `role="dialog" aria-modal`; error isian `aria-invalid` + `aria-describedby`; toast `role="status"`.
- Pegangan urutan bisa dipakai dengan keyboard; urutan baru diumumkan ("Bakso urat dipindah ke urutan 3 dari 12").

## Usulan token baru (belum masuk DESIGN_SYSTEM — untuk ditinjau)

| Token | Nilai terang | Nilai gelap (usulan) | Dipakai | Tailwind |
|---|---|---|---|---|
| `--drawer-w` | `540px` (lebar `640px`) | sama | Panel samping | `w-[var(--drawer-w)]` |
| `--row-hidden-bg` | `#FFF6F5` | `#2A1414` | Baris "Disembunyikan Admin" | `bg-row-hidden` |
| `--row-new-bg` | `#F0FDF4` | `#0B2A17` | Baris baru 4 detik | `bg-row-new` |
| `--row-off-fg` | `#8A786B` (kontras 4,6:1 di putih) | `#A8978A` | Teks baris Habis | `text-row-off` |
| `--tag-night-bg` / `-fg` | `#EDE9FE` / `#4C1D95` | `#2E1065` / `#DDD6FE` | Tag "lewat tengah malam" (juga dipakai H26 bila disetujui) | `bg-night text-night-fg` |
| `--who-admin-*`, `--who-seller-*` | = `--c-info-soft`/`#1E3A8A`, `--c-secondary-soft`/`--c-secondary` | turunan token gelap | Penanda pelaku riwayat | alias saja |

Komponen baru untuk DESIGN_SYSTEM §12.3 (usulan): Tab lapak, Panel samping, Kotak tambah cepat, Editor jadwal (chip hari + jam), Kartu Sesi sekarang (web), Penanda pelaku.

---

## Pertanyaan terbuka + rekomendasi

| # | Pertanyaan | Rekomendasi |
|---|---|---|
| 1 | **Nama pemilik** tidak disebut di W15 (§6 hanya nama usaha/kategori/tipe), padahal "Ubah data" W05 PLAN-01 mencakup semua isian W04. Nomor HP sudah lewat W07 (AT-18). | Tambah **Nama pemilik** ke kartu Identitas W15 (hanya Admin), audit `seller.profile_update`. Nomor HP tetap hanya di W07 |
| 2 | KPT-139 hapus-otomatis tempat lama saat penuh — berlaku juga untuk Admin di W14? | **Tidak** untuk Admin: tombol Tambah mati + saran satu tempat untuk dihapus (Admin bisa memutuskan dengan sadar). Hapus otomatis hanya jalur pedagang dari GPS (tujuan KPT-139: Mulai Jualan tidak terhenti) |
| 3 | Kartu W02 "Lapak tanpa dagangan" dan kolom W03 "Dagangan" tidak ada di §6. | Setujui sebagai tambahan kecil (data sudah ada, tanpa tabel baru) — langsung mendukung RK2-08 "katalog kosong". Bila ditolak, mockup cukup dihapus bagiannya |
| 4 | Mengubah **nama usaha / kategori / tipe** lapak TERVERIFIKASI oleh Admin: apakah perlu verifikasi ulang atau catatan khusus? | Tidak perlu verifikasi ulang (Admin sudah pemeriksa); cukup audit + notifikasi gabungan KPT-147 + nama lama tampil di riwayat. Kategori nonaktif tidak bisa dipilih |
| 5 | Zona `timezone_source = ADMIN` "tidak pernah ditimpa" (AT2-33) — bagaimana kembali ke otomatis? | Tambah tautan "Kembalikan ke otomatis" di kartu Zona W15 (mengubah sumber ke OTOMATIS; zona dihitung lagi pada Mulai Jualan berikutnya) |
| 6 | **Bentrok** Admin & pedagang mengubah item yang sama (pedagang dan Admin bisa bekerja bersamaan saat pendampingan lewat telepon). §7 tidak mengatur. | Kunci optimistik ringan: portal mengirim `updated_at` yang dimuat; bila berbeda → 409 `DATA_BERUBAH` dan tampilan "Bentrok" (W13/W14/W15). Sakelar Tersedia/Habis **dikecualikan** (nilai terakhir menang) agar tetap 1 klik |
| 7 | Kartu Sesi sekarang perlu diperbarui otomatis? | Tidak di rilis 1 — cukup saat halaman dibuka + tombol Muat ulang (selaras KPT-129 tanpa siaran live). Bisa ditambah polling 30 dtk nanti bila Admin sering memantau |
| 8 | Penyebut cincin "Pedagang aktif minggu ini": semua TERVERIFIKASI saat ini, atau yang sudah terverifikasi ≥ 7 hari? | Semua TERVERIFIKASI saat ini (sederhana, mudah dijelaskan); teks ringkasan menyebut angkanya |
| 9 | Kapan label **"Diubah Admin"** di app pedagang hilang? AT2-24 tidak menyebut. | Hilang saat pedagang membuka item itu (H23/H26/H24) atau setelah 7 hari; portal tetap menampilkan tag selama perubahan terakhir oleh Admin. Perlu diselaraskan dengan SPEC-PLAN-02-lapak (app) |
| 10 | Batas panjang **nama tempat** & patokan tidak ada di §5.1 (kolom `tbm_seller_spots` sudah ada dari PLAN-01). | Nama ≤ 60, patokan ≤ 120, alamat ≤ 160 — kl-db/kl-api menyesuaikan dengan panjang kolom yang ada |
| 11 | Catatan **Hentikan sesi** (opsional, hanya Admin) — tidak disebut KPT-145. | Setujui: membantu Admin lain memahami alasan; tidak dikirim ke pedagang (notifikasi tetap teks baku) |
| 12 | Saran harga "Maksud Anda Rp{n×1.000}?" untuk angka < 100. | Setujui sebagai bantuan klien saja (tidak mengubah aturan AT2-01); pakai juga di H23 app bila kl-uiux app setuju |

## Kontrak props untuk kl-web

*(ditulis kl-api, PLAN-02a; sumber kebenaran = handler di `src/http/handlers/admin/`. Waktu = ISO 8601 UTC (`2027-01-01T07:30:00Z`), tampilkan dalam `seller.zone`. Angka uang = bilangan bulat Rupiah.)*

### Bentuk bersama

| Nama | Bentuk |
|---|---|
| `seller` (kepala W05/W13/W14/W15; di W05 bernama `lapak`) | `{ id, business_name, status, status_label, zone: { iana, label }, selling: null \| { status, status_label, mode, mode_label, spot_name }, tabs: { products, spots } }` — `tabs` = jumlah produk aktif / tempat aktif untuk `<SellerTabs>` |
| `change_log[]` (`<ChangeLog>`) | `{ action, actor_type: "ADMIN"\|"USER"\|"SISTEM", actor_name, summary, changes, created_at }`, maks. 10 terbaru. `summary` = kalimat siap tampil ("Mengubah urutan dagangan") |
| `notification` (banner KPT-147) | `{ last_at, next_at, window_minutes }` — `next_at` = paling cepat notifikasi gabungan berikutnya; `null` = perubahan berikut langsung memicu notifikasi baru |
| `updated_by_admin` (tag "Diubah Admin") | `null \| { by, at }` — perubahan terakhir item itu oleh Admin dalam 7 hari |

### Komponen & props

| Layar | Komponen Inertia | Props |
|---|---|---|
| W13 | `Admin/Sellers/Products` | `seller`, `products[]`, `summary: { total, available, unavailable, hidden_by_admin, without_photo, label }`, `limits: { max_products, max_photos }`, `hide_reasons[]: { code, label }`, `change_log`, `notification` |
| W14 | `Admin/Sellers/Spots` | `seller`, `spots[]`, `limits: { max_spots }`, `removal_suggestion: id \| null` (hanya terisi bila penuh, KPT-139), `primary_successor_id: number \| null` (BUG-014: calon tempat utama bila tempat utama sekarang dihapus — aturan yang sama dengan server AT2-15: `last_used_at` terbaru, lalu `created_at` terbaru, lalu id terbesar; `null` = tidak ada tempat utama atau tidak ada tempat lain; pakai ini untuk dialog Hapus, jangan menghitung di klien), `mangkal_radius_m`, `notification` |
| W15 | `Admin/Sellers/Settings` | `seller`, `settings`, `categories[]: { id, name }` (aktif saja), `change_log`, `notification` |
| W05 *(tambahan)* | `Admin/Sellers/Show` | props lama + `lapak` (= `seller` di atas), `products_summary` (= `summary` W13), `spots_summary: { total, primary: null \| { id, name, schedule_label }, without_schedule }`, `session: null \| CurrentSession`, `recent_sessions[]` (10), `stall_photo_public_url` |
| W03 *(tambahan)* | `Admin/Sellers/Index` | filter baru `selling=aktif\|tidak`, `products=kosong`; baris baru `selling_status`, `selling_mode` (`null` bila tidak sesi), `product_count`; prop `selling_count` |
| W02 *(tambahan)* | `Admin/Dashboard` | `selling: { total, keliling, mangkal, resting, active_week }`, `no_products`, `pins[]: { seller_id, business_name, selling_status, selling_mode, lat, lng, location_at }` (maks. 500), `rings.active_sellers` = persen (angka, tetap bentuk lama), `rings.active_sellers_of: { active, verified }`; `activity[]` kini juga memuat aksi PLAN-02 dan tiap baris mendapat `label` (bahasa sehari-hari), `tone` (`hijau`/`kuning`/`merah`/`biru`, warna titik) dan `summary` (kalimat dari audit, boleh `null`). Pakai `label`/`tone` dari server, bukan peta `activityText` di halaman. Tersedia/Habis dan urutan dagangan tidak tampil di kartu ini (terlalu sering) |

`products[]`: `{ id, name, price, price_label, unit, description, is_available, availability_label, track_stock, stock_qty, sort_order, photos[]: { id, url, thumb_url }, hidden_by_admin: null | { reason_code, reason_label, note, at, by }, updated_by_admin, created_at, updated_at }` — urut `sort_order` (sama dengan app).

`spots[]`: `{ id, name, address, landmark, area_code, area_label, custom_area_name, lat, lng, photo_url, photo_thumb_url, is_primary, is_current, source: "ADMIN"|"PEDAGANG", last_used_at, in_use_since, schedules[]: { days: [1..7], days_label, start, end, hours_label, crosses_midnight }, schedule_label, has_schedule, updated_by_admin, created_at, updated_at }` — hari 1 = Senin … 7 = Minggu.

- `in_use_since: string (ISO) | null` (BUG-017): waktu sesi Mangkal yang sedang berjalan mulai memakai tempat ini = `last_used_at` tempat bila ≥ mulai sesi, selain itu `started_at` sesi. Hanya terisi bila `is_current`; tempat lain selalu `null`. Kartu: "Dipakai sejak {jam} {zona} hari ini"; dialog 409 `TEMPAT_SEDANG_DIPAKAI`: "… sejak {jam}".
- `last_used_at` untuk tempat yang sedang dipakai tidak pernah lebih lama dari `in_use_since` (tidak lagi `null` walau kolom DB kosong, mis. data `demo_sesi`). `primary_successor_id` memakai nilai yang sama.

`settings`: `{ business_name, owner_name, category: { id, name, is_active }, seller_type, delivery_enabled, delivery_fee, delivery_radius_km, delivery_radius_default_km, show_contact, timezone, timezone_label, timezone_source, stall_photo: { url (640), thumb_url (160), original_url (privat, hanya Admin), changed: null | { by, at } }, updated_at }`. `settings.updated_at` = **versi pengaturan** (`settings_updated_at`): hanya naik saat isian W15 disimpan, tidak oleh penutupan sesi, V3–V7, atau job — jadi tidak ada bentrok palsu.

`session` (CurrentSession): `{ session_id, started_at, start_mode, selling_status, selling_status_label, selling_mode, selling_mode_label, spot: null | { id, name }, lat, lng, accuracy_m, location_at, last_device, left_spot_at, visible_to_buyers, hidden_reason: null | "LOKASI_LAMA" | "BELUM_JAWAB_PINDAH", delivery_available_now, auto_end_at, auto_end_basis: "LOKASI"|"JADWAL"|"MANGKAL_MAKS", schedule_end, reminded_at, rules: { hide_after_minutes, left_spot_hide_minutes, auto_end_minutes, mangkal_max_hours, reminder_minutes } }`. `recent_sessions[]`: `{ id, started_at, ended_at, start_mode, end_reason, ended_by_type, ended_by_name, duration_minutes, timezone }`.

### Aksi tulis (semua di grup Admin, sesi cookie + CSRF, ADMIN & SUPER_ADMIN)

`…` = `/admin/sellers/{seller}`. Isian dengan file dikirim multipart; Inertia `router.post(url, { _method: 'patch', … })` untuk PATCH + file.

| Aksi | Rute | Isian | Berhasil |
|---|---|---|---|
| Tambah dagangan | `POST …/products` | `name`, `price` (teks; titik ribuan boleh), `unit`, `description`, `is_available`, `track_stock`, `stock_qty`, `photos[]` | redirect W13, toast, flash `created: { id, name }` (untuk **Batalkan** = hapus) |
| Ubah dagangan | `PATCH …/products/{product}` | isian di atas + `remove_photo_ids[]`, `photo_order[]` (id foto lama, urutan baru), `updated_at` | redirect W13, toast |
| Tersedia/Habis | `PATCH …/products/{product}/availability` | `is_available` (tanpa `updated_at`) | redirect back, tanpa toast. Ditolak (hitung stok nyala, stok 0 → Tersedia): error field `errors.is_available = "Stok masih 0. Isi jumlah stok dulu."` (422 `DATA_TIDAK_VALID`, tanpa flash `problem`, tanpa toast) — lihat catatan BUG-013 di bawah |
| Tambah foto dari baris | `POST …/products/{product}/photos` | `photos[]` (1–5) | back, toast |
| Sembunyikan / Tampilkan lagi | `PUT` / `DELETE …/products/{product}/visibility` | PUT: `reason_code`, `note` | back, toast |
| Hapus dagangan | `DELETE …/products/{product}` | — | redirect W13, toast |
| Urutan | `PUT …/products/order` | `ids[]` = **semua** produk aktif | back, toast |
| Tambah / ubah tempat | `POST …/spots`, `PATCH …/spots/{spot}` | `name`, `address`, `landmark`, `lat`, `lng`, `area_code`, `custom_area_name`, `is_primary`, `schedules[i][days][]`, `schedules[i][start]`, `schedules[i][end]` (`1600`/`16`/`16.00`/`16:00`), `photo`, `remove_photo`, `updated_at` (ubah) | redirect W14, toast, flash `spot_saved: { id, warnings[]: { day, other_spot_id, other_spot_name, message }, near_spot_id }` |
| Jadikan utama | `PUT …/spots/{spot}/primary` | — | back, toast |
| Hapus tempat | `DELETE …/spots/{spot}` | — | redirect W14, toast (menyebut tempat utama baru) |
| Simpan pengaturan | `PATCH …/settings` | `business_name`, `owner_name`, `category_id`, `seller_type`, `delivery_enabled`, `delivery_fee`, `delivery_radius_km`, `show_contact`, `timezone`, `timezone_source` (`ADMIN` = zona dipilih; `OTOMATIS` = "Kembalikan ke otomatis"), `stall_photo`, `updated_at` | redirect W15, toast |
| Hentikan sesi | `DELETE …/session` | `note` (opsional ≤ 255, hanya audit) | back, toast |
| Cari daerah (panel W14) | `GET /admin/areas?q=&limit=` | — | JSON `{ data: AreaHit[] }` (sama dengan E19) |
| Daerah otomatis titik | `GET /admin/areas/nearest?lat=&lng=&seller=` (`seller` = id lapak, opsional) | — | JSON `{ data: null \| { area_code, area_name, automatic_name, source: "KELURAHAN" \| "TEMPAT_LAIN" \| "KECAMATAN" } }` — rantai BUG-011: kelurahan terdekat ≤ 5 km ("Dekat {kelurahan}") → daerah tempat lain milik lapak yang sama ≤ 1 km (nama tetap "Tempat jualan {n}") → kecamatan terdekat ≤ 10 km ("Dekat {kecamatan}") → `null`. Tempat baru tanpa nama/daerah di W14 memakai rantai yang sama |

Kirim `updated_at` **apa adanya** seperti yang dimuat (jangan diformat ulang).

**Simpan tanpa perubahan (BUG-015).** Ubah dagangan, ubah tempat, dan Simpan pengaturan yang isinya sama persis dengan data tersimpan tetap redirect sukses, tetapi **tidak** menulis audit, tidak memasang "Diubah Admin", tidak menaikkan `updated_at`/`settings_updated_at`, dan tidak memicu notifikasi gabungan. Toast W13/W14 tetap "{nama} disimpan."; W15 memberi toast "Tidak ada perubahan.".

**Audit jadwal (BUG-016).** Jadwal yang tersimpan dicatat sebagai `schedule.replace` (dengan `changes.spot_id`, `before`, `after`): saat tambah tempat berjadwal (bersama `spot.create`) dan saat ubah tempat bila jadwal berubah. `spot.update` hanya ditulis bila isian tempat (nama, titik, patokan, alamat, daerah, utama, foto) berubah. Tag "Diubah Admin" tempat memperhitungkan keduanya.

### Bentuk error (keputusan teknis kl-api)

Inertia memakai HTTP 409 untuk memuat ulang aset, jadi portal **tidak** menerima 409/404 seperti API. Padanannya:

| Kode API | Di portal |
|---|---|
| 422 `DATA_TIDAK_VALID` | error validasi Inertia per field (`form.errors.price`, `schedules.0.start`, `schedules`, `photos`, …), teks sama dengan E40–E51 |
| 422 `BATAS_TERCAPAI` | error field `limit` + flash `problem: { code: "BATAS_TERCAPAI", message }` |
| 409 `DATA_BERUBAH` | error field `updated_at` (tampilkan spanduk "Bentrok" + Muat data terbaru) + flash `problem` |
| 409 `TEMPAT_SEDANG_DIPAKAI` | redirect back + flash `problem` + toast error (buka dialog "Tempat ini sedang dipakai") |
| 409 `SESI_TIDAK_AKTIF` | redirect back + flash `problem` + toast **info** (bukan error) |
| 404 `TIDAK_DITEMUKAN` | redirect back + flash `problem` + toast error ("Dagangan ini sudah dihapus. Daftar dimuat ulang.") |
| Urutan tidak lengkap | flash `problem: { code: "DATA_BERUBAH" }` + toast error, halaman dimuat ulang |

`problem` hanya ada di respons setelah aksi yang ditolak; periksa `page.flash.problem?.code`.

**Penolakan Tersedia saat stok 0 (BUG-013).** Server menjawab dengan error validasi Inertia `errors.is_available = "Stok masih 0. Isi jumlah stok dulu."` (padanan 422 `DATA_TIDAK_VALID` E43) — **tanpa** flash `problem` dan tanpa toast dari server. Halaman membaca `errors.is_available` lebih dulu, lalu `flash.problem.message` (untuk penolakan lain seperti `TIDAK_DITEMUKAN`); pesan umum "Belum tersimpan. Coba lagi." hanya untuk galat jaringan/server.

## Referensi

PLAN-02 §3.2 AT2-01..24, §3.3 AT2-36/50/51/52–55/60/61, §4.1, §5.1, §6, §7 E40–E51, §8, §13.1 U2-01..18, U2-29 · STATUS_FLOW §3, §6 · BP-09 · USER_STORY D1 (tempat mangkal), D2 (dagangan), D5 (stok) · DECISION_LOG KPT-135..150, KPT-158 · DESIGN_SYSTEM §12.

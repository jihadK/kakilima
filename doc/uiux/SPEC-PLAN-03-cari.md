# Spesifikasi layar — PLAN-03 Cari (App Pembeli)

| | |
|---|---|
| Versi | 1.0 · 2026-12-31 |
| Pemilik | kl-uiux-expert |
| Rencana | [PLAN-03-cari.md](../project-plan/PLAN-03-cari.md) (§3 aturan, §7 E30–E33, §9 layar, §12 KP3) |
| Keputusan | KPT-121..134 (KP3-01..14, semua rekomendasi analis disetujui 2026-12-31) · KPT-117, 118, 119 |
| Mockup | [mockup/23-plan03-cari-pembeli.html](mockup/23-plan03-cari-pembeli.html) |
| Design system | [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) v2.3 — §6 (komponen peta & lapak), §12.4 butir 6 |
| Titik awal | [mockup/21-plan01-app-pembeli.html](mockup/21-plan01-app-pembeli.html) (H06, H15, H02·S) dan implementasi app Pembeli saat ini (kolom cari + Masuk, baris chip kategori, baris "Sekitar … · Ganti") |

**Tahap** (PLAN-03 §0.5): **A** = data PLAN-01 saja (hanya presence `USUAL`, tanpa jadwal & katalog) · **B** = setelah data sesi/katalog PLAN-02 (LIVE, Istirahat, jadwal, katalog, Bisa diantar, polling) · **C** = setelah token login (Telepon/WA).

**Prinsip yang dipakai:** teks dasar pembeli 16 px (nama lapak 18 px), sentuh ≥ 48 dp, tombol utama 56–64 dp, ikon selalu dengan teks (kecuali Kembali/Tutup dengan `aria-label`), warna tidak pernah satu-satunya penanda (pin dibedakan **bentuk**), istilah sehari-hari. Tidak ada tombol Pesan, filter Open PO, angka stok, atau "diperbarui X menit lalu".

---

## Ringkasan layar

| # | Layar | Tahap | User story | Endpoint |
|---|---|---|---|---|
| H06 | Beranda peta + lembar daftar *(diubah)* | A/B | P1, P2, P3 · UR-CARI-01, 02, 04, 05 | E30, E09 |
| H30 | Cari & filter | A/B | P2 · UR-CARI-03 | — (menyusun parameter E30) |
| H32 | Detail Lapak | A/B/C | P1, P3, P4 · UR-CARI-05, 07, 08 · UR-AMN-05 | E31, E32, E33 |
| H33 | Detail produk (lembar bawah) | B | P4 · UR-KAT-04, 06 | E32 (data sudah dimuat) |
| H02·S | Lembar "Masuk dulu" — varian kontak *(ada)* | C | KPT-118, AT-20 | — |
| H15 | Pilih daerah + nama sendiri *(diubah)* | A | KPT-117, AT3-23 | E19 |

---

## H06 Beranda peta *(diubah)*

**Tujuan.** Pembeli langsung melihat siapa yang sedang berjualan di dekatnya dan di mana pedagang biasanya mangkal, tanpa harus masuk.

**Masuk dari:** H01 (pembuka), H06·L, H15, kembali dari H30/H32, tab Beranda.

### Susunan (atas ke bawah)

1. **Baris cari:** kolom "Cari bakso, sayur…" (pill 56 dp, ketuk → H30) + tombol **Masuk** (hanya tamu, → H02). Sudah masuk: kolom cari memenuhi lebar. Bila ada kata kunci aktif, kolom menampilkan kata itu (tebal) + tombol × 48 dp untuk menghapusnya.
2. **Baris chip** (geser horizontal, chip 48 dp, sudut 14): chip **Filter** (ikon sliders; menampilkan angka jumlah filter aktif selain kategori & kata kunci) → H30, lalu **chip filter aktif** (oranye pekat + ×, satu ketukan menghapus: jarak bila ≠ 3 km, Keliling/Mangkal, Bisa diantar), lalu **chip kategori** dari E09 (ketuk = pilih/lepas, hanya satu kategori, terpilih = oranye pekat + ×).
3. **Baris daerah** "Sekitar {nama} · Ganti" — hanya bila memakai daerah pilihan (H15). Nama = teks bebas bila diisi, selain itu nama daerah resmi (AT3-23).
4. **Tombol "Cari di area ini"** — pill bergaris oranye 48 dp di tengah, muncul setelah peta digeser/di-zoom lebih dari ±30% radius. Ketuk → panggil E30 dengan pusat peta; tombol hilang. Geser peta **tidak** memanggil otomatis (AT3-19).
5. **Peta** dengan titik biru lokasi pembeli (bila izin), pin, dan cluster (lihat DESIGN_SYSTEM §6 "Pin peta").
6. **Tombol ke lokasi saya** (bulat 48 dp, kanan, di atas lembar). Pada mode daerah: meminta izin lokasi lagi / membuka Pengaturan.
7. **Lembar daftar** yang bisa ditarik (intip / setengah / penuh).
8. Navigasi bawah: Beranda · Notifikasi · Akun (tanpa tab Pesanan, AT-27).

### Data (E30 per baris)

| Elemen | Field | Aturan tampil |
|---|---|---|
| Jenis pin | `presence`, `selling_mode`, `selling_status` | LIVE + KELILING → pin Keliling; LIVE + MANGKAL → pin Mangkal; LIVE + `ISTIRAHAT` → bentuk mode + lencana jeda; USUAL → pin "Biasanya di sini" |
| Posisi pin | `position` | Keliling: posisi live persis (KPT-132); Mangkal/USUAL: titik tempat |
| Judul lembar | `meta.count`, `meta.radius_km`, jumlah `presence=LIVE` | "12 pedagang dalam 3 km" + "5 sedang berjualan · urut dari yang terdekat". Dengan kata kunci: `3 pedagang untuk "bakso"` + "Dalam 3 km · Keliling" |
| Kelompok | `presence` | **Sedang berjualan** (LIVE, termasuk Istirahat) lalu **Biasanya di sini** (USUAL) + keterangan "Sedang tidak berjualan. Ini tempat mangkal biasanya." Urutan dari server (AT3-07), app tidak mengurut ulang |
| Kartu lapak | lihat DESIGN_SYSTEM §6 "Kartu lapak" | |
| Banyak hasil | `meta.has_more` | Kotak info di atas daftar: "Menampilkan 50 terdekat. Perkecil jarak atau tambah kata kunci." |

### Aksi

| Aksi | Hasil |
|---|---|
| Ketuk pin | Pin membesar + label nama di atasnya; lembar daftar turun, muncul **kartu ringkas** (kartu lapak + "Lihat Lapak" utama + "Rute" bergaris + × tutup). Ketuk kartu/Lihat Lapak → H32 |
| Ketuk cluster | Peta di-zoom ke batas isi cluster (tidak membuka daftar) |
| Ketuk kartu di daftar | H32 |
| Rute di kartu ringkas | Intent Google Maps (AT3-22); keliling → toast "Pedagang keliling bisa berpindah" |
| Ketuk kolom cari / chip Filter | H30 |
| Ketuk × pada chip filter aktif / kata kunci | Filter dilepas, E30 dipanggil ulang |
| Tarik lembar | Intip ↔ setengah ↔ penuh; posisi penuh berhenti di bawah baris chip agar filter tetap terlihat |

### Keadaan

| Keadaan | Tampilan |
|---|---|
| Ada hasil (tamu) | Pin + cluster, lembar intip berisi judul + kartu pertama, tombol Masuk |
| Ada hasil (sudah masuk) | Sama, tanpa tombol Masuk. Respons E30 identik (AT3-16) |
| Pin diketuk | Kartu ringkas di atas navigasi bawah |
| Peta digeser | Tombol "Cari di area ini"; pin lama tetap sampai pembeli mengetuk |
| Memuat | Pill "Mencari pedagang di sekitar…" dengan spinner; kerangka (skeleton) judul + 1 kartu; tanpa pin |
| Kosong, tanpa filter | Ilustrasi gerobak kecil, "Belum ada pedagang di sekitar sini", "Coba perluas jarak, atau cek lagi nanti. Pedagang keliling bisa lewat kapan saja." + tombol **Perluas ke 5 km** (hanya bila radius < 5) |
| Kosong, dengan filter/kata kunci | "Tidak ada yang cocok", kalimat yang menyebut kata kunci & filter, tombol **Hapus Filter** (utama) + **Perluas ke {radius berikut}** (bila < 5) — BP-04 T7 |
| Lebih dari 50 | Kotak info `has_more` |
| Tahap A | Hanya kelompok "Biasanya di sini"; keterangan kelompok "Belum ada pedagang yang sedang berjualan. Ini tempat mangkal biasanya."; jadwal "Jadwal tidak tetap" |
| Offline | Bar gelap di bawah status bar "Tidak ada internet. Menampilkan data terakhir."; pin & daftar terakhir tetap; polling berhenti; pulih otomatis saat tersambung (U3-44). Tanpa jam data terakhir (KPT-128) |
| Izin lokasi ditolak, belum pilih daerah | Peta diredupkan, tanpa pin; lembar berisi spanduk kuning "Lokasi Anda mati" + **Pilih Daerah** / **Nyalakan** (seperti sekarang) |
| Memakai daerah pilihan | Baris "Sekitar … · Ganti"; tanpa titik biru; pusat = titik tengah daerah resmi |
| Error 429 | Bar kuning "Terlalu sering memuat. Coba lagi sebentar lagi." + hitung mundur `retry_after`; data terakhir tetap |
| Error 426 | H13 (ada) |
| Error lain / server mati | Data terakhir tetap + bar "Belum bisa memuat. Coba Lagi" (tombol 48 dp) |

### Pembaruan berkala (Tahap B)

Setiap `meta.refresh_after_s` (15 dtk) **hanya bila** ada LIVE Keliling di hasil dan layar di depan (KPT-129). Pin keliling berpindah dengan animasi 300 ms (tanpa animasi bila `reduce motion`). Tidak ada penanda waktu posisi. Lapak yang hilang dari hasil → pin memudar keluar; kartu ringkas yang sedang terbuka untuk lapak itu ditutup.

### Keluar ke

H30, H32, H15 (Ganti), H02 (Masuk), H02·S (tab Notifikasi/Akun untuk tamu), Google Maps.

---

## H30 Cari & filter

**Tujuan.** Menyaring pedagang dengan satu layar sederhana: kata kunci, kategori, jarak, cara jualan, bisa diantar.

**Masuk dari:** kolom cari atau chip Filter di H06. Isian kata kunci langsung fokus (keyboard terbuka) bila dibuka dari kolom cari; tidak fokus bila dari chip Filter.

### Susunan

| Bagian | Isi | Catatan |
|---|---|---|
| Bar atas | Kembali + **1 isian** "Cari bakso, sayur, es teh…" (56 dp, ikon cari, × hapus) | Tombol keyboard = "Cari" (= Tampilkan) |
| Pencarian terakhir | Maks. 5 kata kunci terakhir, ikon jam, × per baris, tautan "Hapus" | Hanya di HP; tampil bila isian kosong; ketuk = isi kata kunci + langsung Tampilkan |
| Kategori | Kotak 3 kolom (ikon + nama 2 baris, ≥ 92 dp), dari E09 | Satu pilihan; ketuk lagi = lepas; terpilih: garis & latar oranye + centang |
| Jarak dari Anda | Chip **1 km / 3 km / 5 km** (52 dp) | Awal = `cari.radius_default_km` (3) — KPT-126 |
| Cara jualan | Segmen **Semua / Keliling / Mangkal** (56 dp, ikon gerobak / toko) | KPT-123 |
| Bisa diantar sekarang | Sakelar 64×36 + keterangan "Hanya pedagang yang sedang berjualan dan mau mengantar ke tempat Anda" | **Tahap B saja** (KPT-125). Tahap A: baris tidak ada |
| Bar bawah | **Hapus Semua** (bergaris) · **Tampilkan** (oranye, 2× lebar) | |

Filter **Terima Open PO tidak ditampilkan** sampai PLAN-05 (KPT-124).

### Aturan

- Kata kunci dirapikan di app sama seperti server (huruf kecil, spasi ganda → satu). Kosong boleh. 1 huruf → isian merah + "Ketik minimal 2 huruf." dan Tampilkan tidak memanggil server. Maks. 40 huruf (isian menolak huruf ke-41).
- Filter tersimpan selama app terbuka (tidak setelah app ditutup); kata kunci masuk riwayat saat Tampilkan.
- **Hapus Semua** → tanpa kata kunci, tanpa kategori, 3 km, Semua, antar mati (belum memanggil server sampai Tampilkan).
- 422 dari server (`errors.q`, `errors.category_id`) → pesan di bawah isian terkait.

### Keadaan

Baru dibuka (riwayat + nilai awal) · Filter dipilih · Tahap A (tanpa sakelar antar) · Kurang 2 huruf · Riwayat kosong (bagian "Pencarian terakhir" tidak tampil) · Kategori gagal dimuat (kotak kategori diganti baris "Kategori belum bisa dimuat. Coba Lagi", seperti di Beranda sekarang) · Offline (Tampilkan tetap aktif; hasil di H06 mengikuti keadaan offline).

### Keluar ke

Tampilkan → H06 (lembar daftar setengah terbuka, chip filter aktif terlihat). Kembali → H06 tanpa perubahan.

---

## H32 Detail Lapak

**Tujuan.** Pembeli mengenal lapak: sedang jualan atau tidak, di mana biasanya, jual apa, bisa diantar atau tidak, lalu berangkat (Rute) atau menghubungi pedagang.

**Masuk dari:** kartu daftar / kartu ringkas pin di H06; tautan langsung (id) di masa depan.

### Susunan

1. **Hero** gradasi (`--hero-grad`): Kembali; nama lapak (30/36, maks. 2 baris); "{kategori} · {seller_type_label}"; baris meta: **chip status** besar (Sedang Berjualan / Istirahat / Tidak Berjualan — STATUS_FLOW §6) + **tag mode** (Keliling/Mangkal, hanya LIVE) + jarak (`distance_label`); lalu `status_text` 18 tebal. Di bawahnya **foto lapak** (lebar penuh, 170 dp) atau **ilustrasi gerobak umum** bila tidak ada foto (T7).
2. **Kartu menumpuk** (sudut 32):
   - Baris **penyelesaian**: "Pedagang baru" + "Belum cukup pesanan untuk dinilai" (ikon orang+, biru) — atau "x% pesanan selesai" + "dari n pesanan" (ikon perisai, hijau) setelah PLAN-04 (AT3-14).
   - Baris **antar** (hanya presence LIVE + BERJUALAN): "Bisa diantar · Ongkir Rp5.000" + "Sampai {radius} km dari pedagang" (`delivery.available_now` & `available_here` ≠ false) / "Hanya ambil sendiri" + "Pedagang tidak mengantar saat ini". Bila `available_here = false`: "Bisa diantar, tapi Anda di luar jangkauan ({radius} km)". Tidak berjualan → baris tidak ada.
   - Baris **Istirahat** (kuning): "Sedang istirahat" + "Lapak tetap di tempat. Pesanan dibuka lagi setelah pedagang lanjut jualan."
   - Bagian **Biasanya di sini** (bila `spots` tidak kosong): kartu per tempat (DESIGN_SYSTEM §6 "Kartu Biasanya di sini"); tempat yang sedang dipakai diberi chip hijau muda "Sekarang di sini" dan garis hijau.
   - Bagian **Dagangan** (Tahap B, E32): judul + "{n} tersedia · {m} habis", baris produk (DESIGN_SYSTEM §6 "Baris dagangan"). Ketuk → H33. Katalog kosong → "Pedagang belum memasang dagangan." Tahap A → bagian tidak ada.
3. **Bar bawah** (melayang, sudut atas 24).

### Bar bawah — aturan tampil

| Kondisi | Isi |
|---|---|
| Tahap C (token ada) **dan** `contact_available = true` | **Telepon** · **WhatsApp** (bergaris, ikon di atas label 14 tebal) · **Rute** (oranye, 2× lebar) |
| Token belum ada (Tahap A/B) — KPT-134 | Hanya **Rute** lebar penuh. Telepon/WA **tidak ada sama sekali** (bukan tombol mati) |
| `contact_available = false` | Hanya **Rute** |
| Tidak ada posisi live dan `spots` kosong | Bar tidak ditampilkan (lihat pertanyaan terbuka #4) |

**Rute (AT3-22):** LIVE Keliling → posisi saat diketuk + toast "Pedagang keliling bisa berpindah. Membuka Google Maps…"; LIVE Mangkal → tempat yang dipakai; tidak berjualan → tempat pertama di `spots` (urutan server). Tombol Rute kecil di tiap kartu tempat → tempat itu.

**Telepon / WhatsApp (Tahap C):** tamu → lembar **H02·S varian kontak** ("Masuk dulu untuk menghubungi pedagang" / "Supaya pedagang tahu siapa yang menelepon. Setelah masuk, telepon langsung tersambung.") → setelah masuk kembali ke H32 dan aksi langsung dilanjutkan. Sudah masuk → E33 (tombol menampilkan spinner kecil selama memanggil) → `tel:` atau `whatsapp_url` (pesan terisi, KPT-130). Nomor tidak pernah ditampilkan di layar. Error E33: 403 `KONTAK_TIDAK_TERSEDIA` → toast "Pedagang ini tidak menampilkan nomor teleponnya." dan kedua tombol disembunyikan; 429 → toast "Terlalu sering. Coba lagi nanti."; 404 → keadaan "Tidak tersedia".

### Keadaan

| Keadaan | Ciri |
|---|---|
| Keliling, sedang berjualan | Chip hijau berkedip + tag Keliling + "Sedang keliling"; baris antar; kartu tempat (bila tipe Keliling & Mangkal) |
| Mangkal, sedang berjualan | "Sedang mangkal di {tempat}"; kartu tempat dengan "Sekarang di sini" |
| Istirahat | Chip kuning, "Istirahat · belum menerima pesanan", baris kuning, tanpa baris antar |
| Tidak berjualan (termasuk yang tersembunyi BR-LOK-02/08, KPT-122) | Chip abu "Tidak Berjualan", "Tidak sedang berjualan", tanpa tag mode & baris antar; tempat + jadwal ditonjolkan |
| Tahap A | Tanpa jadwal ("Jadwal tidak tetap"), tanpa Dagangan |
| Beda zona waktu | Label WIB/WITA/WIT di setiap jam + catatan "Jam mengikuti waktu lapak (WIB). HP Anda memakai WITA." (BR-WKT-04) |
| Memuat | Kerangka hero + 2 baris + kartu |
| Tidak tersedia (404, juga saat pembaruan berkala, AT3-25) | Ikon toko abu, "Lapak ini sedang tidak tersedia", "Coba cari pedagang lain di sekitar Anda.", tombol **Kembali ke Peta** |
| Offline | Bar gelap seperti H06; data terakhir tetap; Rute tetap bisa (Google Maps menangani sendiri); Telepon/WA → toast "Tidak ada internet." |

Saat digulir melewati hero, bar atas menempel dengan Kembali + nama lapak.

Pembaruan berkala sama dengan H06 (hanya bila lapak ini LIVE Keliling).

### Keluar ke

H06 (Kembali), H33, H02·S → H02, Google Maps, dialer, WhatsApp.

---

## H33 Detail produk (lembar bawah)

**Tujuan.** Melihat foto besar, harga, dan keterangan satu dagangan.

**Masuk dari:** baris dagangan di H32. Data dari E32 yang sudah dimuat (tanpa panggilan baru).

| Elemen | Field | Aturan |
|---|---|---|
| Galeri | `photo_urls` | Tinggi 250, sudut 20; geser bila > 1 (penanda "1/2" + titik). Kosong → ilustrasi makanan di latar krem (DESIGN_SYSTEM §8). Habis → foto abu-abu redup |
| Nama | `name` | 24/32 tebal; Habis → warna teks pelengkap |
| Ketersediaan | `is_available`, `availability_label` | Chip **Tersedia** hijau muda / **Habis** abu-abu. **Tanpa angka stok** (KPT-127) |
| Harga + satuan | `price_label`, `unit` | 28 tebal oranye (Habis: abu) + "/ mangkuk" 16 |
| Deskripsi | `description` | 16/24; kosong → tidak tampil. Habis tanpa deskripsi → "Sedang habis. Cek lagi nanti, atau lihat dagangan lain di lapak ini." |

**Tanpa tombol pesan** (PLAN-04). Tutup: × 48 dp, geser ke bawah, tombol Kembali Android. Keadaan: Tersedia (≥ 2 foto), Habis, Tanpa foto.

---

## H02·S Lembar "Masuk dulu" — varian kontak *(ada, Tahap C)*

Komponen sama dengan mockup 21. Varian baru: ikon telepon, judul "Masuk dulu untuk menghubungi pedagang", alasan "Supaya pedagang tahu siapa yang menelepon. Setelah masuk, telepon langsung tersambung." (untuk WhatsApp: "…Setelah masuk, WhatsApp langsung terbuka."). Tombol **Masuk dengan Nomor HP** → H02; **Nanti saja** → tetap di H32. Setelah masuk: kembali ke H32 dan aksi dilanjutkan (U3-28).

---

## H15 Pilih daerah *(diubah, Tahap A)*

Tidak berubah sampai pembeli mengetuk satu hasil (screenshot `pembeli-h15-*`). Yang baru: **langkah konfirmasi** pada layar yang sama.

| Elemen | Aturan |
|---|---|
| Kartu daerah terpilih | Latar oranye lembut + garis oranye, ikon pin, nama daerah resmi + "Kec. …, Kota …", tautan **Ganti** (kembali ke kolom cari) |
| Isian "Nama daerah Anda (boleh dikosongkan)" | 60 dp, ikon rumah, contoh "Kampung Cibogo"; keterangan "Hanya tampil di HP Anda. Pedagang tetap dicari di sekitar {daerah resmi}."; penghitung "14/40" saat diisi |
| Tombol | **Pakai Daerah Ini** (64 dp) — selalu aktif |

Disimpan hanya di HP; tidak dikirim ke server (U3-43). Ke: H06 dengan baris "Sekitar Kampung Cibogo · Ganti" (kosong → "Sekitar Sukajadi · Ganti"). Membuka H15 lagi dari "Ganti" menampilkan langkah ini dengan isian terisi nilai sebelumnya.

---

## Perbedaan terhadap implementasi saat ini (untuk kl-mobile)

| Layar | Elemen | Sekarang (screenshot) | Harapan PLAN-03 |
|---|---|---|---|
| H06 | Baris chip | Hanya chip kategori (ikon toko sama) | Tambah chip **Filter** di depan + chip filter aktif oranye dengan × |
| H06 | Lembar | "Pedagang di sekitar Anda / Geser peta… / Belum ada pedagang yang tampil di sini." | Judul berjumlah + kelompok + kartu lapak; teks "Geser peta…" dihapus (diganti tombol "Cari di area ini") |
| H06 | Daerah dipilih | Lembar memuat kalimat "Lokasi mati, memakai daerah pilihan: …" + tombol "Pakai Lokasi Saya" | Kalimat cukup di baris "Sekitar … · Ganti"; "Pakai Lokasi Saya" pindah ke tombol bulat lokasi agar lembar dipakai untuk daftar |
| H06 | Offline | "Tidak ada internet. Peta mungkin tidak lengkap." | "Tidak ada internet. Menampilkan data terakhir." |
| H15 | Setelah memilih | Langsung kembali ke H06 | Langkah konfirmasi + isian nama sendiri |

---

## Referensi

PLAN-03 AT3-01..AT3-25, U3-01..U3-46 · BP-04 · STATUS_FLOW §3, §6 · USER_STORY P1–P4 · DECISION_LOG KPT-117..134.

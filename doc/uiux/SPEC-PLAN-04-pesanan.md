# Spesifikasi layar — PLAN-04 Pesanan langsung (App Pembeli & App Pedagang)

| | |
|---|---|
| Versi | 1.0 · 2027-01-02 |
| Pemilik | kl-uiux-expert |
| Rencana | [PLAN-04-pesanan.md](../project-plan/PLAN-04-pesanan.md) (§3 AT4-xx, §7 E60–E76, §8 notifikasi, §9 layar, §11 uji lokal) |
| Keputusan | KPT-174..190 (KP4-01..16, semua rekomendasi analis disetujui 2027-01-02). Yang paling membentuk layar: **KPT-175** lapak tersembunyi tidak bisa dipesan · **KPT-176** Terima tetap bisa saat Istirahat/Berhenti selama 5 menit belum habis · **KPT-178** Batalkan juga dari Siap Diambil / Sedang Diantar · **KPT-179** nomor lawan terlihat selama aktif termasuk Menunggu · **KPT-180** pengingat "Sudah selesai?" · **KPT-181** posisi pedagang saat diantar [04b] · **KPT-182** alamat terakhir di HP · **KPT-183** tolak "Barangnya habis" + tandai Habis · **KPT-185** alasan batal · **KPT-186** batas keranjang · **KPT-188** uji lokal tanpa FCM (polling + kotak notifikasi) · **KPT-189** satu catatan ≤ 200 huruf |
| Mockup | [mockup/26-plan04-pesanan-hp.html](mockup/26-plan04-pesanan-hp.html) (kedua app, tombol keadaan) |
| Design system | [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) **v2.5** — §6.2 "Pesanan" (baru), §2.3 badge status |
| Titik awal | [mockup/00-tema-v2.html](mockup/00-tema-v2.html) (layar penuh, kartu pesanan, baris pembeli Diantar, Lihat Rute, Batalkan) · [mockup/23-plan03-cari-pembeli.html](mockup/23-plan03-cari-pembeli.html) (H32/H33) · [mockup/24-plan02-app-pedagang.html](mockup/24-plan02-app-pedagang.html) (H07 kartu sesi) |

**Paket** (KPT-174): **[04a]** inti — dibangun lebih dulu; **[04b]** pelengkap — tawaran ambil sendiri, stok, posisi saat diantar, "Sudah selesai?", tolak habis + tandai Habis, alamat terakhir. Mockup menandai tiap layar/keadaan 04a (hijau) / 04b (biru).

**Prinsip (PR-01..05):** pedagang — teks dasar 18, tombol aksi 64–72 dp, satu pertanyaan per lembar, **setiap langkah 1 ketukan** (Terima, Siap Diambil, Antar Sekarang, Selesai), alasan dipilih tanpa mengetik, tidak ada hukuman untuk pesanan yang tidak sempat dijawab. Pembeli — teks dasar 16, sentuh ≥ 48 dp, tidak ada harga yang berubah diam-diam, bayar di tempat. Bahasa: "Pesanan", "Sedang Disiapkan", "Ambil sendiri", "Diantar", "Ongkir", "Bayar ke pedagang saat barang diterima".

---

## Ringkasan layar

| # | Layar | App | Paket | User story / UR | Endpoint |
|---|---|---|---|---|---|
| H32 *(diubah)* | Detail Lapak — tombol +, baris kontak, bar keranjang | Pembeli | 04a | P6 · UR-PSN-01 | E31 |
| H33 *(diubah)* | Detail produk — jumlah + Tambah ke keranjang | Pembeli | 04a | P6 | E31 |
| H40 | Keranjang (lembar bawah) + catatan | Pembeli | 04a | P6 · UR-PSN-01/02 · KPT-186, 189 | — (lokal) → E60 |
| H41 | Cara terima | Pembeli | 04a | P6 · UR-PSN-03 · BR-PSN-03 | E60 |
| H42 | Titik antar | Pembeli | 04a (+ alamat terakhir 04b) | UR-PSN-03 · BR-PSN-09 · KPT-182 | E60 |
| H43 | Ringkasan & kirim | Pembeli | 04a | UR-PSN-04 · BR-AMN-08 | E60, E61 |
| H44 | Menunggu jawaban | Pembeli | 04a | P7 · UR-PSN-07/09 | E63 (polling), E64 |
| H45 | Pesanan (tab) | Pembeli | 04a | P7 | E62 |
| H46 | Detail pesanan | Pembeli | 04a (+ posisi antar 04b) | P7 · UR-PSN-08/10 · KPT-179, 181 | E63, E64 |
| H47 | Tawaran ambil sendiri | Pembeli | 04b | UR-PSN-14 · BR-PSN-11 | E65, E66 |
| H02·S *(ada)* | Masuk dulu (gerbang checkout) | Pembeli | 04a | AT4-01 | E01–E03 |
| H10·P *(diubah)* | Notifikasi pembeli — jenis pesanan | Pembeli | 04a | UR-NTF-01 | E13 |
| H50 | **Layar penuh pesanan baru** | Pedagang | 04a | D3 · UR-PSN-05 · UR-NTF-03 · UR-AMN-01 | E75, E76, E73 |
| H51 = H07 *(diubah)* | Beranda + antrian pesanan | Pedagang | 04a | D3 · UR-PSN-06/12/13 | E21, E70 (polling), E73 |
| H52 | Lembar Tolak (+ tandai Habis 04b) | Pedagang | 04a/04b | UR-PSN-05 · KPT-183 | E16, E73, (E43) |
| H53 | Lembar Batalkan pesanan | Pedagang | 04a | AT4-28 · KPT-178, 185 | E16, E73 |
| H54 | Detail pesanan pedagang | Pedagang | 04a | D3 · KPT-179 | E72, E73 |
| H55 | Pesanan (tab) — riwayat per hari | Pedagang | 04a | D3 | E71 |
| H56 | Dialog Tidak Datang / Tidak Ditemui | Pedagang | 04a | BR-PSN-06 | E73 `NO_SHOW` |
| H57 | "Sudah selesai?" (notifikasi + kartu) | Pedagang | 04b | KPT-180 | E73 |
| H58 | Lembar "Masih ada pesanan" saat Berhenti | Pedagang | 04a | BP-03 Y7 · AT4-75 | E21, E28 |
| H14 *(ada, dipakai)* | Izin layar penuh & baterai + pita Beranda | Pedagang | 04a | NFR-12 · KPT-102 | — |
| H10·D *(diubah)* | Notifikasi pedagang — jenis pesanan | Pedagang | 04a | UR-NTF-01 | E13 |

**Menu bawah** (AT-27 dicabut untuk Pesanan): App Pembeli **Beranda · Pesanan · Notifikasi · Akun**; App Pedagang **Beranda · Pesanan · Dagangan · Notifikasi · Akun** (5 item, label 14, DESIGN_SYSTEM §6.2). Tab Pesanan pedagang = **riwayat**; antrian kerja tetap di Beranda (KPT-097, satu antrian).

---

## Pola bersama

| Pola | Aturan |
|---|---|
| **Label status** | Selalu `status_label` dari server + warna STATUS_FLOW §6 (DESIGN_SYSTEM §2.3): Menunggu Konfirmasi (kuning) · Sedang Disiapkan (biru) · Siap Diambil / Sedang Diantar (hijau muda) · Selesai (hijau pekat) · Ditolak / Tidak Datang (merah) · Dibatalkan / Tidak Direspons (abu). App tidak menerjemahkan status sendiri. |
| **Hitung mundur** | `response_deadline_at − meta.server_time` saat diterima, lalu dihitung di HP. Format `04.32`. Kuning; ≤ 60 dtk merah + teks "Segera jawab". Di 00.00: pedagang — kartu/layar penuh berubah "Waktu menjawab sudah habis" (abu, tanpa tombol) lalu hilang dari antrian saat polling berikutnya; pembeli — H44 berubah ke Tidak Direspons. |
| **Aksi satu ketukan** | Terima, Siap Diambil, Antar Sekarang langsung dikirim (tanpa dialog) + toast ("Diterima · Sedang Disiapkan"). **Selesai**: toast **Batal** 5 dtk sebelum perintah dikirim (AT4-26). Tidak Datang / Tidak Ditemui: satu dialog (H56). Tolak / Batalkan: satu ketukan pada alasan. |
| **Aksi diulang (NFR-04)** | Tombol yang ditekan berubah menjadi spinner + label aksi ("Menerima…"). Gagal karena sinyal → app mengulang otomatis tiap 3 dtk; setelah 10 dtk label menjadi ikon jam + "**Menunggu sinyal…**" dan kartu tetap di tempat. 409 `TRANSISI_TIDAK_SAH` → kartu diganti dengan data terbaru dari respons + toast "Pesanan sudah berubah: {status_label}". 409 `PESANAN_KEDALUWARSA` → "Waktu menjawab sudah habis. Tidak apa-apa." |
| **Real-time tanpa FCM (KPT-188)** | Sumber kebenaran REST. Pedagang: E70 tiap `meta.poll_after_s` (10 dtk) selama Beranda terbuka / foreground service sesi berjalan; pesanan MENUNGGU yang `seen = false` → app sendiri membuka H50 + bunyi (jalur tampilan sama dengan FCM). Pembeli: E63 tiap 10 dtk selama H44/H46 terbuka; badge Notifikasi dari E13 `meta.unread` tiap 30 dtk saat app di depan. Kotak Notifikasi (H10) menampilkan semua notifikasi pesanan dari `tbr_notifications`, jadi alur bisa diuji lengkap tanpa push. **Mode uji** (flavor `dev`, `PUSH_MODE=polling`): pil kecil di atas antrian "Mode uji · cek pesanan tiap 10 detik" — tidak pernah tampil di flavor `prod`. |
| **Offline** | Pedagang: bar merah lembut di atas judul Pesanan "Tidak ada internet. **Pesanan baru belum bisa masuk.**" (lebih keras dari bar gelap PLAN-02 karena pesanan bisa terlewat); kartu tetap tampil; aksi diantri ("Menunggu sinyal"). Pembeli: bar ink "Tidak ada internet. Status pesanan diperbarui saat sinyal kembali."; Kirim Pesanan / Batalkan nonaktif "Butuh internet". Tidak ada penanda "terakhir diperbarui" (KPT-128). |
| **Kontak (KPT-179)** | Telepon & WhatsApp (`contact.phone`, `contact.whatsapp_url` dengan pesan terisi "Halo, saya {nama} soal pesanan {kode} di KAKI LIMA.") tampil selama status **aktif termasuk Menunggu Konfirmasi**, di kedua app, walau `show_contact = false`. Setelah final `contact = null` → teks "Nomor tidak ditampilkan lagi setelah pesanan selesai." |
| **Rekam jejak pembeli** | Satu baris berikon di kotak `--c-surface-2` (§6 v2.1): perisai hijau "**12 pesanan selesai** · belanja ke-4 di lapak Anda"; pembeli baru → kotak biru "**Pembeli baru** · bergabung Jan 2027"; ada tanda → tambah "**1× tidak datang**" (kuning tebal). Dari `buyer.record` salinan saat dipesan (AT4-61). Tidak pernah menyebut "diblokir". |
| **Format** | `Rp39.000`, jam `16.07`, hitung mundur `04.32`, jarak `820 m` / `1,2 km`, kode `KL-7F3K2A` (huruf besar, spasi tidak ada). Tanggal riwayat "Hari ini", "Kemarin", "Sab, 9 Jan". |
| **Zona waktu (AT4-71)** | Jam di pesanan = zona lapak. Pembeli: bila zona HP ≠ zona lapak, tambahkan label kecil ("16.07 WITA"). Pengelompokan riwayat pedagang per hari zona lapak. |
| **Fitur plan lain** | Tombol Open PO, request barang, Laporkan Masalah, sanggah, Blokir pembeli **tidak ditampilkan** sampai PLAN-05/06/07 (AT4-80); PLAN-07 menambahkannya (lihat SPEC-PLAN-07). |

---

# App Pembeli

## H32 Detail Lapak *(diubah)* [04a]

**Tujuan.** Menambah dagangan ke keranjang langsung dari daftar, satu ketukan per barang.

**Perubahan dari SPEC-PLAN-03:**

| Bagian | Aturan |
|---|---|
| Baris kontak (baru, di atas katalog) | Tiga tombol bergaris 48 dp: **Telepon**, **WhatsApp**, **Rute**. Telepon/WA disembunyikan bila `contact_available = false` (aturan PLAN-03 tetap) |
| Baris dagangan Tersedia | Tombol **+** 48 dp di kanan. Setelah ditambah → penghitung kecil `[− 2 +]`; jumlah 1 → tombol − berikon tong sampah. Ketuk badan baris → H33 |
| Baris Habis | Tanpa tombol, tetap di bawah (PLAN-03) |
| **Bar keranjang** | Muncul bila keranjang berisi ≥ 1 barang dari lapak ini: tombol oranye 60 dp "[2] Lihat keranjang · Rp34.000" → H40 |
| Lapak tidak bisa dipesan (AT4-03: Istirahat, Tidak Berjualan, tersembunyi KPT-175) | Tombol + tidak ada; bar abu "Pedagang sedang tidak menerima pesanan" (ikon jeda). Istirahat: keterangan kecil di bar "Bisa dipesan lagi setelah pedagang lanjut jualan." Keranjang lama tetap tersimpan |
| Keranjang dari lapak lain | Menekan + → dialog **"Kosongkan keranjang Es Teh Solo Mas Yudi?"** "Keranjang hanya bisa berisi dari satu pedagang." [Batal] [Kosongkan & tambah] (AT4-02) |
| Batas (KPT-186) | + pada jenis ke-21 → toast "Keranjang maksimal 20 jenis barang." Total > Rp1.000.000 → toast "Total belanja maksimal Rp1.000.000." (angka batas dari server, lihat pertanyaan #5) |

**Keadaan:** Keranjang kosong · Berisi (bar keranjang) · Produk Habis · Tidak menerima pesanan · Dialog ganti lapak · Batas tercapai · Tamu (sama dengan login; gerbang baru di H40 Pesan).

## H33 Detail produk *(diubah)* [04a]

Lembar bawah PLAN-03 + **penghitung** 48/56/48 (1–99) dan tombol oranye 60 dp **Tambah ke keranjang · Rp30.000** (total berubah saat jumlah diubah). Bila sudah di keranjang: tombol menjadi **Simpan jumlah** dan ada tautan merah "Hapus dari keranjang". Produk Habis: tanpa penghitung, tombol abu "Sedang habis".

## H40 Keranjang (lembar bawah) [04a]

**Tujuan.** Memeriksa isi, mengubah jumlah, menulis satu catatan, lalu **Pesan**.

**Masuk dari:** bar keranjang H32. **Keluar ke:** H41 / H43 (Pesan), H02·S (tamu), H32 (tutup).

| Bagian | Isi | Aturan |
|---|---|---|
| Kepala | "Keranjang" 24 tebal + nama lapak 16 abu + × tutup | |
| Daftar | Baris: thumbnail 56, nama 16 tebal, harga satuan 14 abu, penghitung kecil `[− 2 +]`, subtotal kanan 16 tebal | Jumlah 1 → tombol − = tong sampah (hapus tanpa dialog + toast "Bakso urat dihapus · **Batal**") |
| Produk berubah habis sejak ditambah | Baris abu + "Sedang habis" + tombol kecil **Hapus** (dari E31 terbaru saat lembar dibuka) | Pesan tetap bisa, barang habis tidak ikut (E60 `removed_items`) |
| **Catatan untuk pedagang** (KPT-189) | Kotak teks 2 baris, "(boleh dikosongkan)", contoh "Sambal dipisah, tidak pakai seledri", penghitung `0/200` | Satu catatan untuk seluruh pesanan; > 200 huruf tidak bisa diketik |
| Total barang | "Total barang" + `Rp34.000` 20 tebal; "Ongkir dihitung di langkah berikutnya" 14 abu bila lapak bisa antar | |
| Tombol | **Pesan** oranye 60 dp | Tamu → H02·S "Masuk dulu untuk memesan" → setelah masuk kembali ke H40 dengan keranjang utuh (AT4-01). Login → E60 pratinjau → H41 (bila Antar tersedia) atau H43 (hanya Ambil) |

**Keadaan:** Normal · Catatan diisi · Ada barang habis · Batas 99 (tombol + mati "Maksimal 99") · Total > Rp1.000.000 (banner merah di atas tombol, Pesan mati) · Tamu → Masuk dulu · Memeriksa (Pesan berisi spinner "Memeriksa…") · E60 `blocking_reason` → lihat H43 keadaan.

## H41 Cara terima [04a]

**Tujuan.** Satu pilihan: **Ambil sendiri** atau **Diantar**.

**Masuk dari:** H40 Pesan bila `delivery.available` atau alasan `DI_LUAR_RADIUS` (artinya lapak mengantar, tinggal titik). **Dilewati** langsung ke H43 bila hanya Ambil (`TIDAK_MELAYANI`, `SEDANG_TIDAK_BISA`) — pembeli tidak pernah melihat pilihan Diantar yang mati (BR-PSN-03).

| Kartu | Isi | Aturan |
|---|---|---|
| **Ambil sendiri** | Ikon tas, "Ambil sendiri", "Datang ke lapak · ± 180 m", "Tanpa ongkir" | `pickup_distance` dari lokasi HP; tanpa izin lokasi → "Datang ke lapak" saja |
| **Diantar** | Ikon motor, "Diantar", "Ongkir Rp5.000 · sampai 2 km" | Ongkir Rp0 → "Gratis ongkir" |
| Tombol | **Lanjut** 60 dp | Ambil → H43; Diantar → H42 |

Pilihan terakhir diingat per HP (bawaan = pilihan sebelumnya; pertama kali belum ada pilihan, Lanjut mati).

## H42 Titik antar [04a; alamat terakhir 04b]

**Tujuan.** Pedagang tahu persis ke mana mengantar: pin + alamat + patokan.

| Bagian | Isi | Aturan |
|---|---|---|
| Kepala | Kembali + "Antar ke mana?" | |
| **Pakai alamat terakhir** [04b, KPT-182] | Kartu bergaris putus-putus di atas peta: ikon jam-putar, "Pakai alamat terakhir", "Jl. Sukajadi Gg. Mawar No. 3 · Patokan: pagar hijau" | Ketuk → pin, alamat, patokan terisi. Hanya di HP (tidak ada di server). Tidak tampil bila belum pernah memesan antar |
| Peta | 320 dp, pin tengah tetap, tombol lokasi saya 48; awal = lokasi HP (atau alamat terakhir) | Koordinat persis, tidak dibulatkan (AT4-13) |
| Alamat | Kotak 64 ikon pin, terisi dari geocoder HP saat peta berhenti digeser; bisa diubah | Wajib 5–200 huruf; galat "Tulis alamat 5–200 huruf." |
| Patokan | Isian 56 "(boleh dikosongkan)", contoh "Pagar hijau, sebelah warung" | ≤ 100 |
| Catatan antar | Isian 56 "(boleh dikosongkan)", contoh "Telepon kalau sudah di gang" | ≤ 200 |
| Di luar jangkauan | Banner kuning: "Titik ini di luar jangkauan antar (2,8 km). **Geser pin lebih dekat** atau pilih Ambil sendiri." + tombol bergaris **Ganti ke Ambil sendiri** | Lanjut mati. Dicek lewat E60 setiap peta berhenti (debounce 600 ms) |
| Tombol | **Lanjut** 60 dp → H43 | |

**Keadaan:** Normal · Alamat terakhir tersedia · Mencari alamat (spinner kecil di kotak alamat) · Di luar jangkauan · Alamat kosong/galat · Izin lokasi ditolak (peta mulai di pusat daerah H15 + banner info "Lokasi HP mati. Geser peta ke tempat Anda." — tetap bisa) · Geocoder gagal/offline (alamat kosong, "Tulis alamat Anda").

## H43 Ringkasan & kirim [04a]

**Tujuan.** Pembeli melihat **total akhir** dan cara bayar sebelum mengirim; tidak ada kejutan.

| Bagian | Isi | Aturan |
|---|---|---|
| Kepala | Kembali + "Periksa pesanan" + nama lapak | |
| Cara terima | Baris berikon + **Ubah**: "Diantar · 820 m" + alamat 2 baris + patokan; atau "Ambil sendiri · ± 180 m · Bakso Pak Darto" | Ubah → H41/H42 |
| Isi | Komponen "Ringkasan COD" §6.2: baris item, Ongkir (Diantar), **Total** 24 tebal | Dari E60 (server menghitung) |
| Catatan | "Catatan: Sambal dipisah" 16 + **Ubah** (→ H40) | Bila ada |
| Bayar | Kotak hijau muda ikon uang: "**Bayar ke pedagang saat barang diterima** · tunai atau transfer langsung" | COD satu-satunya (KPT-002) |
| Janji | 14 abu: "Pedagang menjawab dalam 5 menit. Kalau tidak dijawab, pesanan batal sendiri." | |
| Bar bawah | **Kirim Pesanan · Rp39.000** 60 dp | E61 + `client_request_id` + `expected_total`; ketuk ganda aman (AT4-08) |

**Keadaan & galat:**

| Keadaan | Tampilan |
|---|---|
| Mengirim | Tombol spinner "Mengirim…"; layar dikunci |
| Berhasil | → H44 (tumpukan navigasi checkout dibersihkan; Kembali dari H44 → H32) + keranjang lapak ini dikosongkan |
| `BARANG_BERUBAH` | Banner kuning di atas: "Ada perubahan harga atau barang habis. Periksa lagi, lalu kirim." Baris berubah disorot (harga lama dicoret / "Habis, dihapus"); total baru; tombol tetap **Kirim Pesanan · {total baru}** |
| `ANTAR_TIDAK_TERSEDIA` / `delivery.reason` berubah | Banner kuning "Pedagang sedang tidak bisa mengantar ke titik ini." + tombol **Ambil sendiri saja** (mengganti metode, total diperbarui) |
| `LAPAK_TIDAK_MENERIMA` (Istirahat/berhenti/tersembunyi) | Layar kosong berilustrasi: "Pedagang sedang tidak menerima pesanan" + "Keranjang Anda tetap tersimpan." + **Kembali ke lapak** / **Cari pedagang lain** |
| `BATAS_PESANAN_MENUNGGU` | Banner merah: "Anda masih punya 3 pesanan menunggu jawaban. Tunggu jawabannya dulu." + tautan **Lihat pesanan** (→ H45); tombol Kirim mati |
| `LAPAK_SENDIRI` | "Tidak bisa memesan di lapak sendiri." (tombol mati) |
| 429 | Toast "Terlalu sering. Coba lagi sebentar." |
| Offline | Bar ink; tombol mati "Butuh internet untuk mengirim" |
| (PLAN-07) `DIBLOKIR` / `TIDAK_BISA_DI_LAPAK_INI` | Lihat SPEC-PLAN-07 |

## H44 Menunggu jawaban [04a]

**Tujuan.** Pembeli tahu pesanan sudah sampai dan kapan paling lambat dijawab; bisa membatalkan.

| Bagian | Isi |
|---|---|
| Hero | Gradasi + ilustrasi gerobak kecil; chip **Menunggu Konfirmasi**; judul "Menunggu Bakso Pak Darto menjawab"; kode kecil `KL-7F3K2A` |
| Hitung mundur | Cincin 96 "04.12" + "Paling lambat 16.07" |
| Ringkas | "2 Bakso urat, 1 Es teh manis · Rp39.000 · Diantar" + tautan **Lihat rincian** (→ H46) |
| Kontak (KPT-179) | Telepon · WhatsApp 56 dp bergaris: "Ada yang mau ditanyakan? Hubungi pedagang." |
| Batalkan | Tombol bergaris merah 56 **Batalkan Pesanan** → dialog "Batalkan pesanan?" / "Pedagang belum menjawab. Pesanan dibatalkan tanpa biaya." [Tidak] [Ya, batalkan] → E64 |

**Perubahan otomatis (polling E63 / push):** Diterima → layar berganti ke H46 Sedang Disiapkan + toast "Pesanan diterima!"; Ditolak → H46 Ditolak; Tidak Direspons → H46 Tidak Direspons; `TIDAK_BISA_ANTAR` → H47 terbuka di atas H46.

**Keadaan:** Menunggu · ≤ 60 dtk (merah "Sebentar lagi…") · Dialog batal · Batal kalah cepat (409: dialog tutup + toast "Pesanan sudah diterima pedagang. Untuk membatalkan, hubungi pedagang." + H46) · Offline (bar ink, hitung mundur tetap berjalan, Batalkan mati "Butuh internet").

## H45 Pesanan (tab) [04a]

| Bagian | Isi |
|---|---|
| Kepala | "Pesanan" 24 tebal |
| **Sedang berjalan** | Kartu per pesanan aktif (E62 `state=active`): nama lapak 18 tebal, chip status, "2 Bakso urat, 1 Es teh manis", total, cara terima berikon, jam; pesanan dengan tawaran berlaku → baris oranye "Bisa diambil sendiri · berlaku sampai 16.24" |
| **Riwayat** | Baris ringkas (lapak, chip status, total, tanggal) dengan paginasi 20 ("Muat lagi" 48 dp) |
| Kosong | Ilustrasi, "Belum ada pesanan", "Pesan jajanan dari pedagang di sekitar Anda." + **Cari pedagang** → H06 |
| Tamu | "Masuk untuk melihat pesanan" + **Masuk** → H02 |

Memuat: kerangka 2 kartu. Gagal: "Pesanan belum bisa dimuat" + **Coba Lagi**. Tarik-untuk-muat-ulang tersedia.

## H46 Detail pesanan [04a; posisi antar 04b]

**Tujuan.** Status, isi, dan satu aksi yang relevan untuk status itu.

**Susunan:** kepala (Kembali + nama lapak + kode), chip status besar, kalimat status, **linimasa** (Dikirim 16.02 → Diterima 16.03 → Siap Diambil / Diantar → Selesai), kartu isi + total + bayar, cara terima, catatan, kontak, aksi.

| Status | Kalimat & aksi |
|---|---|
| Menunggu Konfirmasi | = H44 (tautan kembali ke hitung mundur) |
| **Sedang Disiapkan** | "Pedagang sedang menyiapkan pesanan Anda." · Telepon / WhatsApp · kotak abu "**Mau membatalkan?** Pesanan sudah diterima pedagang. Untuk membatalkan, hubungi pedagang." (AT4-24) |
| **Siap Diambil** | "Pesanan siap. Ambil di Bakso Pak Darto." + tempat/jarak + **Rute** oranye 60 + "Bayar di tempat Rp34.000" · Telepon / WhatsApp |
| **Sedang Diantar** | "Pesanan sedang diantar. Siapkan Rp39.000." · [04b, KPT-181] peta 200 dp: titik antar (tetes oranye) + posisi pedagang (lingkaran gerobak) bila ≤ 5 menit; selain itu kotak abu "Posisi pedagang belum tersedia" (tanpa waktu) · Telepon / WhatsApp |
| **Selesai** | Chip hijau pekat; "Terima kasih sudah belanja." + **Pesan lagi** (mengisi keranjang dengan barang yang sama, lalu H32) |
| **Ditolak** | "Bakso Pak Darto menolak: Barangnya habis." + **Cari pedagang lain** oranye + **Pesan lagi di lapak ini** (bergaris) |
| Ditolak `TIDAK_BISA_ANTAR` + tawaran berlaku [04b] | Kartu oranye lembut "Tidak bisa mengantar, tapi bisa diambil (± 800 m). Berlaku sampai 16.24." + **Ambil Sendiri** 60 / **Tidak jadi** (→ E65/E66, sama dengan H47) |
| Diganti pesanan pengganti | Baris info "Diganti pesanan **KL-9Q2M4T** (Ambil sendiri)" → H46 pesanan itu |
| **Tidak Direspons** | "Pedagang belum sempat menjawab. Pesanan dibatalkan otomatis, tanpa biaya." + **Pesan lagi** / **Cari pedagang lain** |
| **Dibatalkan** | Oleh pembeli: "Anda membatalkan pesanan ini." · Oleh pedagang: "Dibatalkan pedagang: Bahan habis." |
| **Tidak Datang** | "Bakso Pak Darto menandai pesanan ini tidak diambil." (PLAN-07 menambah kartu sanggah) |

Final → kontak diganti teks "Nomor tidak ditampilkan lagi setelah pesanan selesai." (KPT-179). Polling 10 dtk selama aktif. Offline: bar ink.

## H47 Tawaran ambil sendiri [04b]

Lembar bawah (dibuka dari notifikasi `PESANAN_TIDAK_BISA_ANTAR`, H44, atau H46): ikon tas dalam lingkaran oranye lembut, judul "**Bakso Pak Darto tidak bisa mengantar sekarang**", "Pesanan yang sama bisa diambil di lapak (± 800 m). **Tanpa ongkir · Rp34.000.**", "Berlaku sampai 16.24"; tombol **Ambil Sendiri** oranye 64 · **Tidak jadi** bergaris 56.

| Hasil | Tampilan |
|---|---|
| E65 201 | Toast "Pesanan baru dikirim" → H44 pesanan pengganti (hitung mundur baru) |
| 422 `BARANG_BERUBAH` | → H43 bermetode Ambil dengan sorotan perubahan |
| 409 `TAWARAN_BERAKHIR` / `LAPAK_TIDAK_MENERIMA` | Lembar berubah: "Tawaran sudah berakhir" + **Cari pedagang lain** |
| Tidak jadi (E66) | Lembar tertutup + toast "Baik, pesanan tidak dilanjutkan." |

## H10·P Notifikasi pembeli *(diubah)* [04a]

Jenis baru (PLAN-04 §8), ikon & tujuan: `PESANAN_DITERIMA` (centang, hijau) · `PESANAN_DITOLAK` (silang, merah) · `PESANAN_TIDAK_BISA_ANTAR` (motor, oranye; dengan dua tombol kecil **Ambil Sendiri** / **Tidak jadi** selama tawaran berlaku [04b]) · `PESANAN_KEDALUWARSA` (jam, abu) · `PESANAN_SIAP_DIAMBIL` (tas, hijau) · `PESANAN_DIANTAR` (motor, hijau) · `PESANAN_SELESAI` (centang, hijau) · `PESANAN_DIBATALKAN_PEDAGANG` (silang, abu) · `PESANAN_TIDAK_DATANG` (peringatan, merah). Semua → H46 pesanan itu. Tanpa FCM (KPT-188) kotak ini adalah jalan utama melihat perubahan saat app ditutup; badge diperbarui tiap 30 dtk saat app di depan.

---

# App Pedagang

## H50 Layar penuh pesanan baru [04a]

**Tujuan.** Pesanan **tidak pernah terlewat**: muncul di atas apa pun, berbunyi keras berulang + getar, dijawab dengan **satu ketukan** (UR-PSN-05, PR-04).

**Masuk dari:** full-screen intent `kl_pesanan_baru` (FCM atau, di mode polling, pemicu lokal dari E70), notifikasi heads-up cadangan, atau langsung bila app terbuka.

### Susunan (DESIGN_SYSTEM §6 v2.1 + §6.2)

| Bagian | Isi | Field (E75) |
|---|---|---|
| Atas (gradasi kuning status) | Ikon lonceng berdenyut 56 · "**Pesanan baru!**" 28 tebal · "Pesanan tetap ada di Beranda" 14 · penanda "Bunyi · Getar" · × 48 | — |
| Pita (bila berlaku) | Pil ink "**2 pesanan menunggu**" · pil biru "**Pengganti pesanan diantar tadi**" | E70 `meta.pending_count`, `is_replacement` |
| Hitung mundur | Cincin 112 "04.32" + "**Jawab dalam 5 menit.** Kalau tidak dijawab, pesanan batal sendiri. Tidak ada hukuman." | `response_deadline_at`, `seconds_left` |
| Kartu pembeli | Avatar inisial, nama 18 tebal, tombol **Telepon** ikon 48 bergaris (KPT-179); rekam jejak; baris metode: Ambil "Ambil sendiri · 180 m" / Diantar "Diantar · 820 m" + alamat 2 baris + "Patokan: …" + **Lihat Rute** | `buyer.name`, `buyer.record_label`, `method_line`, `address_lines`, `landmark` |
| Isi | Maks. 4 baris "**2×** Bakso urat ··· Rp30.000" + "dan 2 lainnya" | `items` |
| Catatan pembeli | Kotak `--c-surface-2` ikon pesan: "Sambal dipisah" | `buyer_note` |
| Total | "Total (bayar di tempat)" + `Rp39.000` 24 tebal; Diantar: "termasuk ongkir Rp5.000" 14 abu | `grand_total_label` |
| Bar bawah | **Tolak** (garis merah) · **Terima** (hijau) 72 dp, 1 : 1,6 | — |

### Aturan

- Terima → E73 `ACCEPT` **tanpa dialog** → layar penuh tutup + toast "Diterima · Sedang Disiapkan" di Beranda (kartu pindah ke Sedang Disiapkan). Diterima saat Istirahat/Berhenti tetap sah selama hitung mundur berjalan (KPT-176).
- Tolak → H52 di atas layar penuh.
- × → layar tutup, bunyi berhenti, pesanan tetap di antrian dengan hitung mundur (BR-PSN-10).
- Dibuka → E76 `seen` (menghentikan dering di HP lain pedagang yang sama).
- **Beberapa pesanan:** satu layar penuh untuk pesanan dengan tenggat paling dekat; pita "2 pesanan menunggu"; setelah dijawab pesanan berikutnya langsung tampil (bunyi tidak diulang dari awal).
- 04b: `STOK_TIDAK_CUKUP` saat Terima → dialog "Stok Bakso urat tinggal 1." [Ubah stok] [Tolak: Barangnya habis].

### Keadaan

Diantar · Ambil sendiri (pembeli baru) · Pembeli 1× tidak datang (rekam jejak kuning) · ≤ 60 dtk (cincin merah "Segera jawab") · 2 pesanan menunggu · Pengganti · Di atas layar kunci (jam besar di atas, tombol sama; Terima tidak perlu membuka kunci — lihat pertanyaan #2) · Menerima… / Menunggu sinyal · Waktu habis saat dibuka ("Waktu menjawab sudah habis. Tidak apa-apa, pembeli sudah diberi tahu." + **Tutup**) · Sudah dijawab di HP lain ("Pesanan ini sudah dijawab di HP lain." + Tutup) · **Heads-up cadangan** (izin layar penuh tidak ada, RK-10): notifikasi berbunyi berulang "Pesanan baru · Rp39.000" / "Rina · Diantar 820 m · sisa 04.32" dengan tombol **Lihat** (→ H50) — tanpa tombol Terima di notifikasi agar pedagang sempat membaca isi.

## H51 = H07 Beranda + antrian [04a]

**Tujuan.** Satu tempat kerja: kartu sesi, lalu **semua pesanan aktif** dengan satu tombol langkah berikutnya (KPT-097).

**Susunan:** (pita H14 bila izin kurang) → kartu sesi (PLAN-02) → baris Dagangan → **bar cek pesanan** (offline / mode uji, bila berlaku) → judul "**Pesanan**" + jumlah aktif → kartu antrian (urut E70: Menunggu tenggat terdekat dulu, lalu aktif terlama dulu).

### Kartu per status (komponen "Kartu antrian per status" §6.2)

| Status | Kepala | Badan | Tombol |
|---|---|---|---|
| Menunggu Konfirmasi | Chip kuning + hitung mundur + bilah | Pembeli + rekam jejak, baris metode, ringkas isi, catatan 1 baris, total | **Tolak** · **Terima** 64 |
| Sedang Disiapkan · Ambil | Chip biru + "diterima 16.03" | Pembeli, "Ambil sendiri · 180 m", isi, total | **Selesai** (bergaris oranye) · **Siap Diambil** (oranye) + tautan "Batalkan pesanan" |
| Sedang Disiapkan · Diantar | sama | + alamat 2 baris, patokan, **Lihat Rute** | **Selesai** · **Antar Sekarang** (ikon motor) + "Batalkan pesanan" |
| Siap Diambil | Chip hijau muda + "siap 16.15" | Pembeli, isi, total | **Tidak Datang** (bergaris merah; abu "bisa pukul 16.45" sebelum waktunya) · **Selesai** (hijau) + "Batalkan pesanan" (KPT-178) |
| Sedang Diantar | Chip hijau muda + "berangkat 16.20" | + alamat, patokan, Lihat Rute | **Tidak Ditemui** (bergaris merah) · **Selesai** (hijau) + "Batalkan pesanan" (KPT-178) |

Telepon & WA ikon 48 di baris pembeli setiap kartu (KPT-179). Ketuk badan kartu → H54. Kartu Menunggu yang belum dilihat (`seen = false`) saat app terbuka → H50 otomatis.

### Keadaan

Antrian campur · Kosong ("Belum ada pesanan" + "Pesanan baru akan muncul memenuhi layar, dengan bunyi dan getar") · Belum berjualan & kosong (judul Pesanan tetap, teks "Mulai Jualan agar pembeli bisa memesan.") · Pita izin H14 · Offline (bar merah "Pesanan baru belum bisa masuk") · Aksi menunggu sinyal (ikon jam di tombol) · Toast diterima · **Toast Selesai + Batal 5 dtk** · Mode uji polling (flavor dev) · Kartu "Sudah selesai?" (H57) · Memuat (kerangka kartu).

**Saat berjualan dengan pesanan Diantar (04b):** teks foreground service "Sedang mengantar pesanan"; geofence Mangkal dijeda (AT4-42) — tidak ada tampilan tambahan.

## H52 Lembar Tolak [04a; tandai Habis 04b]

Judul "**Kenapa ditolak?**" + "Pembeli diberi tahu. Tidak mengurangi nilai Anda." Tombol 64 dp satu ketukan (E16 grup `PESANAN_TOLAK`, disaring `applies_to`):

| Urutan | Alasan | Catatan |
|---|---|---|
| 1 (Diantar saja) | **Tidak bisa antar, bisa diambil** (ikon motor dicoret) + keterangan 14 "Pembeli ditawari ambil sendiri" | Memicu H47 di pembeli [04b] |
| 2 | **Barangnya habis** | [04b] membuka langkah 2 (di bawah); [04a] langsung menolak |
| 3 | **Sedang ramai, tidak sempat** | |
| 4 | **Sudah mau tutup** | |
| 5 | **Lainnya** | |
| — | Tautan "Kembali" | Tidak menolak |

**Langkah 2 "Barangnya habis" (KPT-183):** judul "Barang mana yang habis?" + "Sekalian ditandai Habis agar tidak dipesan lagi."; daftar produk pesanan dengan centang 28 (baris 56, **semua tercentang**); tombol merah **Tolak & tandai Habis** 64 (berubah menjadi **Tolak saja** bila semua centang dilepas). Hasil: toast "Ditolak · Bakso urat ditandai Habis".

## H53 Lembar Batalkan pesanan [04a]

Dari tautan "Batalkan pesanan" di Sedang Disiapkan, **Siap Diambil, Sedang Diantar** (KPT-178). Judul "**Kenapa dibatalkan?**"; keterangan kotak hijau muda "**Pembeli minta batal** tidak mengurangi nilai Anda." Tombol (grup `PESANAN_BATAL`, KPT-185): **Pembeli minta batal** (paling atas, ikon telepon) · Bahan/barang habis · Tidak sempat membuat · Tidak bisa mengantar (Diantar saja) · Lainnya. Satu ketukan → E73 `CANCEL` → toast "Pesanan dibatalkan". Kotak kecil abu di Siap Diambil: "Pembeli tidak datang? Tunggu sampai 16.45 lalu tekan **Tidak Datang**." (mengarahkan ke jalur yang benar).

## H54 Detail pesanan pedagang [04a]

Kepala: Kembali + kode `KL-7F3K2A` + chip status. Isi: rekam jejak (salinan), pembeli + **Telepon / WhatsApp** 56 (aktif saja), cara terima + alamat lengkap + patokan + catatan antar + **Lihat Rute**, isi lengkap + total + "bayar di tempat", catatan pembeli, linimasa (tanpa posisi), tombol langkah berikutnya (sama dengan kartu) di bar bawah. Final: kontak hilang + teks KPT-179; Ditolak/Dibatalkan menampilkan alasan. (PLAN-07: menu ⋯.)

## H55 Pesanan (tab) — riwayat [04a]

Kepala "Pesanan" + pemilih tanggal (chip **Hari ini** · **Kemarin** · ikon kalender 48 → pemilih tanggal 30 hari). Ringkas hari: "**12 selesai** · Rp480.000" (lihat pertanyaan #6) + "2 ditolak · 1 tidak direspons" 14 abu. Daftar kartu ringkas (jam, nama pembeli, isi 1 baris, total, chip status) → H54. Pesanan aktif tidak di sini (ada di Beranda) — baris info di atas "3 pesanan aktif ada di Beranda" + tautan. Kosong: "Belum ada pesanan hari ini."

## H56 Dialog Tidak Datang / Tidak Ditemui [04a]

| Varian | Judul / isi | Tombol |
|---|---|---|
| Tidak Datang (Ambil) | "Pembeli tidak datang?" / "Pesanan Rina akan ditandai **Tidak Datang**. Pembeli bisa melaporkan bila keberatan." | [Batal] · [Ya, tidak datang] (bergaris merah) |
| Tidak Ditemui (Diantar) | "Pembeli tidak ditemui?" / "Posisi Anda sekarang dicatat sebagai bukti." | [Batal] · [Ya, tidak ditemui] |
| GPS mati | + baris kuning "GPS mati — ditandai tanpa posisi." (tetap boleh, PR-05) | sama |
| Belum waktunya | Tombol abu di kartu tidak membuka dialog; ketuk → toast "Tombol Tidak Datang bisa ditekan pukul 16.45." | — |

## H57 "Sudah selesai?" [04b, KPT-180]

Notifikasi `kl_umum` 120 menit setelah diterima: "Pesanan ini sudah selesai?" / "KL-7F3K2A · Rina" + **[Sudah Selesai] [Tidak Datang]** (Tidak Datang hanya bila boleh). Versi kartu di Beranda: kartu pesanan yang bersangkutan diberi pita kuning "Sudah lebih dari 2 jam. Sudah selesai?" di kepala — tombol tetap sama. Tanpa perubahan status otomatis.

## H58 Lembar "Masih ada pesanan" saat Berhenti [04a]

Ketuk **Berhenti** dengan `orders.active_count > 0` → lembar: ikon peringatan, "**Masih ada 2 pesanan belum selesai**", "Berhenti jualan tidak membatalkan pesanan. Selesaikan dulu bila bisa." + **Lihat pesanan** (oranye 64, gulir ke antrian) · **Tetap Berhenti** (ink 56). Tanpa pesanan aktif: Berhenti tetap 1 ketukan tanpa lembar (KPT-162).

## H14 Izin layar penuh & pita Beranda [04a]

H14 PLAN-01 dipakai sungguhan: tiga baris izin (Notifikasi, Tampil di layar penuh, Baterai tanpa batasan) masing-masing dengan status "Sudah" (hijau) / tombol **Izinkan**. Beranda menampilkan pita kuning "Pesanan baru mungkin tidak berbunyi keras" + **Perbaiki** bila salah satu belum (KPT-102). Tombol **Coba bunyi pesanan** (bergaris) di H14 memutar bunyi & menampilkan H50 contoh selama 5 detik — membantu pedagang dan penguji lokal.

## H10·D Notifikasi pedagang *(diubah)* [04a]

`PESANAN_DIBATALKAN_PEMBELI` (silang, abu) → Beranda · `PESANAN_TIDAK_DIJAWAB` (jam, abu) "Pesanan tidak sempat dijawab" / "Rina, Rp39.000. Tidak apa-apa, pembeli sudah diberi tahu." → H55 · `PESANAN_TANYA_SELESAI` [04b] → H54. `PESANAN_BARU` **tidak** masuk daftar sebagai baris biasa selama masih menunggu (sudah ada layar penuh & antrian); setelah final tercatat sebagai "Pesanan baru dari Rina · Rp39.000".

---

## Tampilan uji lokal tanpa FCM (KPT-188)

| Yang diuji | Cara melihatnya di app |
|---|---|
| Pesanan masuk ke pedagang | Beranda terbuka → E70 tiap 10 dtk → H50 + bunyi (sama persis dengan jalur FCM). Pil "Mode uji · cek pesanan tiap 10 detik" di atas antrian (flavor dev) |
| Pedagang di layar lain app | Polling tetap berjalan selama foreground service sesi Keliling; Mangkal tanpa foreground service: hanya saat app di depan (batasan dicatat PLAN-04 §11.5) |
| Pembeli melihat perubahan | H44/H46 polling 10 dtk; tab Notifikasi badge tiap 30 dtk; daftar notifikasi lengkap |
| Tanpa app Pembeli | `pesanan:simulasi` (DU4-3) → kartu & H50 muncul seperti pesanan asli |
| Uji bunyi tanpa pesanan | H14 **Coba bunyi pesanan** |
| Sinyal putus | Bar merah "Pesanan baru belum bisa masuk"; aksi berlabel "Menunggu sinyal…" lalu terkirim sendiri |

---

## Perbedaan terhadap implementasi saat ini (untuk kl-mobile)

| Bagian | Sekarang (dibaca 2027-01-02) | Harapan PLAN-04 |
|---|---|---|
| App Pembeli navigasi | `routes.dart` hanya H01, H06·L, H15, H06, H30, H32, H02/H03, H13 — **tanpa menu bawah** | Shell `StatefulShellRoute` 4 item **Beranda · Pesanan · Notifikasi · Akun**; rute baru H40–H47 (H40/H47 sebagai lembar) |
| App Pedagang navigasi | `shell.dart` 4 item Beranda · Dagangan · Notifikasi · Akun (ikon Material) | **5 item** Beranda · **Pesanan** · Dagangan · Notifikasi · Akun; label 14 (§6.2); badge angka Pesanan = menunggu konfirmasi |
| H32 Detail Lapak | Bar bawah Telepon/WA/Rute (PLAN-03) | Baris kontak di atas katalog; tombol +/penghitung per baris; **bar keranjang**; bar abu "tidak menerima pesanan" |
| Keranjang | Tidak ada | State lokal per HP (satu lapak) di `shared_preferences`, bertahan saat app ditutup & saat tamu masuk |
| Beranda pedagang | `home_screen.dart` kartu sesi + baris Dagangan; ruang Pesanan tersembunyi | Antrian E70 + polling + kartu per status; bar offline/mode uji; pita H14 |
| Layar penuh | Belum ada (purwarupa dianjurkan PLAN-04 §0.4) | `IncomingOrderScreen` + notifikasi lokal `kl_pesanan_baru` (full-screen intent, `FLAG_INSISTENT`, getar berulang); pemicu FCM **dan** pemicu polling memanggil fungsi tampil yang sama |
| `kakilima_core` | `KlStatusBadge`, `KlToast`, `KlSkeleton`, `KlCounter`, `KlSheets`, `formatRupiah`, `kl_time` | Tambah `KlOrderStatus` (10 status → tone), `KlCountdown`, `KlOrderCard`, `KlBuyerRecord`, `KlReasonSheet`, `KlUndoToast`, `KlQtyStepper`, `KlCartBar`, `KlOrderTimeline`, layanan polling (berhenti saat layar tidak terlihat) |
| Data | Repository palsu PLAN-02 (`fake_lapak_store.dart`) | Repository palsu E60–E76 dengan data mockup (KPT-150); jangan edit klien hasil generate |
| Flavor | — | `--dart-define=PUSH_MODE=polling` di flavor dev (pil mode uji hanya di dev) |

---

## Pertanyaan terbuka (untuk kl-system-analyst / kl-api)

| # | Celah | Rekomendasi desainer |
|---|---|---|
| 1 | **Warna latar H50.** PLAN-04 §9 menulis "Latar oranye penuh", sedangkan DESIGN_SYSTEM v2.1/v2.2 (disetujui) memakai gradasi **kuning status** + ikon lonceng oranye | Tetap **kuning status** (konsisten dengan chip Menunggu Konfirmasi; oranye penuh membuat teks putih/hitam di atasnya sulit di bawah matahari dan bersaing dengan tombol Terima hijau). Mohon §9 disesuaikan |
| 2 | **Terima dari layar kunci** — perlu membuka kunci HP dulu? | Tidak: Terima & Tolak berjalan di atas layar kunci (`showWhenLocked`); hanya Lihat Rute / Telepon yang meminta buka kunci. Aman karena aksi hanya menyangkut pesanan itu |
| 3 | **E70 item kurang field** untuk kartu: `contact` (Telepon/WA di kartu, KPT-179), `buyer_note` (catatan 1 baris), `items` (ringkas sudah `summary`), `no_show_allowed_at` (label "bisa pukul 16.45"), `accepted_at`/`ready_at`/`delivering_at` (jam di kepala), `finish_prompted` (pita H57) | Tambahkan ke E70 item; atau `next_actions` memuat `{ action, label, enabled, available_at, style: primary\|secondary\|link }` sehingga app tidak menghitung sendiri kapan Tidak Datang aktif dan mana yang tautan (Batalkan) |
| 4 | **Urutan tombol vs `next_actions`** — server mengirim daftar, app menentukan tata letak | App memetakan per status (tabel H51) dan memakai `next_actions` hanya untuk *enabled/label*; aksi di `next_actions` yang tidak dikenal app diabaikan. Tulis di spec agar kl-api tidak mengandalkan urutan |
| 5 | **Batas keranjang (20 / 99 / Rp1.000.000) adalah konfigurasi `.env`** — app tidak tahu angkanya sebelum E60 | E10 client-info (atau E31) memuat `cart_limits: { max_lines, max_qty, max_items_total }` agar H32/H40 bisa menolak lebih awal dengan pesan yang sama; server tetap sumber kebenaran |
| 6 | **Ringkasan hari H55** ("12 selesai · Rp480.000") tidak ada di E71 | E71 `meta.day_summary: { completed_count, completed_total_label, rejected_count, expired_count }` untuk tanggal yang diminta (zona lapak). Alternatif: tunda ringkasan ke PLAN-08 |
| 7 | **H41 dilewati bila hanya Ambil** — app butuh tahu sebelum titik antar dipilih | E60 boleh dipanggil dengan `method: ANTAR` **tanpa** `delivery` dan mengembalikan `delivery.available` + `reason` tanpa jarak; `DI_LUAR_RADIUS` hanya setelah titik ada |
| 8 | **Beberapa pesanan menunggu di layar penuh** — PLAN §8 butir 5 "satu layar penuh dengan penanda" | Satu pesanan per layar (tenggat terdekat), pita "2 pesanan menunggu", otomatis lanjut setelah dijawab; tanpa geser kiri/kanan (mudah salah) |
| 9 | **`PESANAN_BARU` di kotak Notifikasi pedagang** — tampil sebagai baris biasa? | Sembunyikan selama masih menunggu (sudah ada H50 + antrian; menghindari dua tempat menjawab); tampil setelah final sebagai catatan. Perlu `is_listed` atau penyaringan di E13 |
| 10 | **Titik di tab Pesanan pembeli** — angka atau titik? | Titik oranye bila ada pesanan aktif (angka merah hanya di Notifikasi) agar tidak terlihat seperti "masalah" |
| 11 | **Pesan lagi** (H46 Selesai/Ditolak) tidak disebut PLAN-04 | Fitur kecil lokal: mengisi keranjang dengan barang yang sama (harga terbaru dari E31) lalu membuka H32; tidak butuh endpoint baru. Setuju masuk 04a? |
| 12 | **Pembatalan oleh pembeli setelah diterima lewat telepon** — pedagang memilih "Pembeli minta batal"; pembeli tidak mendapat konfirmasi selain notifikasi `PESANAN_DIBATALKAN_PEDAGANG` | Untuk alasan `PERMINTAAN_PEMBELI`, judul notifikasi pembeli menjadi "Pesanan dibatalkan sesuai permintaan Anda" (bukan "dibatalkan pedagang") agar tidak terasa sepihak — dan PLAN-07 tidak menawarkan "Dibatalkan sepihak" untuk alasan itu |
| 13 | **Tombol Coba bunyi pesanan** (H14) belum ada di PLAN-04 | Tambahkan sebagai fitur app (tanpa API); penting untuk pedagang awam dan uji U4-40..47 |

---

## Referensi

PLAN-04 AT4-01..AT4-80, E60–E76, §8, §9, §11, U4-xx · BP-05, SP-01, BP-03 Y7 · STATUS_FLOW §1, §6 · USER_STORY P6, P7, D3 · USER_REQUIREMENTS PR-01..05, UR-PSN-01..15, UR-NTF-01/03, UR-AMN-01/05 · DECISION_LOG KPT-097..102, KPT-162, KPT-174..190 · DESIGN_SYSTEM v2.5 §2.3, §6, §6.2.

# KAKI LIMA — Design System

**Status:** Draf v2.5 untuk review · 2027-01-02 (**v2.5: komponen pesanan PLAN-04 & anti fiktif PLAN-07** — menu bawah 5 item pedagang & 4 item pembeli dengan Pesanan, bar keranjang, penghitung jumlah pembeli, kartu opsi cara terima, pemilih titik antar, ringkasan COD, kartu antrian per status, layar penuh pesanan baru (diperinci), lembar alasan satu ketukan, toast Batal 5 detik, linimasa pesanan, bar "cek pesanan" (polling/offline), kartu sanggah, lembar pilih masalah, slot foto laporan, banner blokir, pesan netral, label tanda tidak datang; tanpa token warna baru · v2.1: Beranda Pedagang tanpa tab, layar penuh pesanan baru, Keliling/Mangkal, alamat pesanan diantar · v2.2: kartu sesi lebih ringkas, Lihat Rute, Batalkan pesanan · v2.3: komponen peta & lapak untuk PLAN-03 — pin 4 jenis, cluster, lembar daftar, kartu lapak, chip filter aktif, kartu "Biasanya di sini", baris dagangan, bar bawah Detail Lapak tanpa Pesan · **v2.4: komponen pedagang PLAN-02** — menu bawah 4 item, baris dagangan pedagang dengan sakelar, pengingat foto, tag "Diubah Admin", kotak "Disembunyikan Admin", formulir dagangan, isian Rupiah, lipatan "Isian lain", penghitung stok, kartu tempat, pemilih jadwal + lembar pilih jam, sakelar "Bisa antar sekarang", baris "belum terlihat", bar masalah lokasi, kartu sesi berakhir, layar izin lokasi; tanpa token warna baru)
**Pemilik:** kl-uiux-expert
**Palet warna:** **Disetujui pengguna** (palet v1 "Gerobak Hangat"). Bagian lain masih draf.

| Mockup | Isi |
|---|---|
| [mockup/00-tema-v2.html](mockup/00-tema-v2.html) | **Acuan saat ini.** Detail Lapak (pembeli) + Beranda Pedagang + Pesanan baru layar penuh + panel token, ikon, ilustrasi, tombol simulasi |
| [mockup/00-tema-beranda-pedagang.html](mockup/00-tema-beranda-pedagang.html) | v1, disimpan untuk perbandingan |
| [mockup/10-tema-web-dashboard.html](mockup/10-tema-web-dashboard.html) | **Web Admin:** Dashboard 1440×900 + panel token web (lihat §12) |
| [mockup/23-plan03-cari-pembeli.html](mockup/23-plan03-cari-pembeli.html) | **PLAN-03 Cari:** panel komponen pin/cluster/kartu lapak (terang & gelap), H06 peta + lembar daftar, H30, H32, H33, H15. Spesifikasi: [SPEC-PLAN-03-cari.md](SPEC-PLAN-03-cari.md) |
| [mockup/24-plan02-app-pedagang.html](mockup/24-plan02-app-pedagang.html) | **PLAN-02 Lapak (App Pedagang):** panel komponen v2.4, H07 (baris Dagangan & kartu sesi), H22–H26, H11, H10, H16–H21, H27, H28. Spesifikasi: [SPEC-PLAN-02-lapak.md](SPEC-PLAN-02-lapak.md) |
| [mockup/26-plan04-pesanan-hp.html](mockup/26-plan04-pesanan-hp.html) | **PLAN-04 Pesanan (kedua app):** panel komponen v2.5, pembeli H32·keranjang, H40–H47, Notifikasi; pedagang H50 layar penuh, H07 antrian, H52–H58, H14 pita. Spesifikasi: [SPEC-PLAN-04-pesanan.md](SPEC-PLAN-04-pesanan.md) |
| [mockup/27-plan07-anti-fiktif-hp.html](mockup/27-plan07-anti-fiktif-hp.html) | **PLAN-07 Anti fiktif (kedua app):** sanggah, Laporkan Masalah, laporan saya, catatan pesanan saya, banner blokir, pesan netral; pedagang blokir/buka blokir, laporkan pembeli. Spesifikasi: [SPEC-PLAN-07-anti-fiktif.md](SPEC-PLAN-07-anti-fiktif.md) |
| [assets/ilustrasi-gerobak.svg](assets/ilustrasi-gerobak.svg) | Ilustrasi gerobak bakso & penjual (dapat dipakai ulang) |

Token di dokumen ini menjadi acuan Flutter `ThemeData` (mobile) dan CSS variables (portal admin). `tokens.css` dibuat setelah v2 disetujui.

---

## 1. Arah tema

**Warna (v1, disetujui):** "Gerobak Hangat" — oranye sambal, cokelat kecap, krem nasi. Hangat dan khas jajanan, kontras tinggi untuk luar ruangan.

**Gaya & tata letak (v2, dari gambar referensi pengguna):** modern, lapang, minimal.
- Hero besar berlatar gradasi lembut **peach → krem** (versi hangat dari mint di referensi) dengan **ilustrasi gerobak & penjual** menggantikan foto produk.
- Judul besar tebal di kiri atas + subjudul abu.
- **Kartu putih bersudut besar menumpuk di atas hero**; ilustrasi "berdiri" di tepi atas kartu.
- Pilihan menu sebagai **kotak thumbnail**, jumlah sebagai **chip** (terpilih = isi oranye), opsi ambil/antar sebagai kartu opsi.
- **Aksi utama di bar bawah** yang terjangkau jempol (pembeli). Pada pedagang, aksi harian ada di kartu (Terima/Tolak, sesi) dan selalu 1 ketukan.
- Ruang putih lega: padding tepi 20px, jarak antar bagian 24–32px.

**Prinsip tetap (PR-01..05):** tombol besar, ikon + teks, aksi harian 1 ketukan, teks dasar pedagang 18px, target sentuh ≥48dp, WCAG AA, warna tidak pernah jadi satu-satunya penanda.

**Arti warna (tetap dari v1):** hijau = ya/jalan (Terima, Mulai Jualan, Tersedia) · merah = tidak/stop (Tolak) · oranye = langkah berikutnya & aksi utama pembeli (Pesan, Siap Diambil, Antar Sekarang) · gelap (ink) = Berhenti Jualan.

## 2. Warna

### 2.1 Merek, latar, teks (disetujui)

| Token | Terang | Gelap | Kegunaan & alasan |
|---|---|---|---|
| `--c-primary` | `#C2410C` | `#FB923C` | Oranye Sambal. Aksi utama, harga sorotan, chip terpilih, nav aktif. Putih di atasnya 5,2:1 |
| `--c-primary-hover` | `#9A3412` | `#FDBA74` | Tekan / hover |
| `--c-primary-soft` | `#FFEDD5` | `#431407` | Latar pilihan terpilih, pill nav aktif |
| `--c-on-primary` | `#FFFFFF` | `#1C0F06` | Teks di atas primer |
| `--c-secondary` | `#7C2D12` | `#FDBA74` | Cokelat Kecap. Ikon opsi, inisial pembeli, badan gerobak di ilustrasi |
| `--c-secondary-soft` | `#F5E6D8` | `#3A2418` | Latar avatar |
| `--c-bg` | `#FFF8F0` | `#15100C` | Krem Nasi. Latar layar |
| `--c-surface` | `#FFFFFF` | `#211812` | Kartu, bar bawah |
| `--c-surface-2` | `#FBF1E6` | `#2B2018` | Latar thumbnail, kotak rekam jejak |
| `--c-border` | `#EBDCCD` | `#3E3027` | Garis pemisah (dekoratif) |
| `--c-border-strong` | `#8F7766` | `#8A7363` | **v2: digelapkan** dari `#B89F8A` agar garis kontrol (chip, opsi, sakelar mati) ≥3:1 terhadap putih |
| `--c-text` | `#2A1D14` | `#F8EEE4` | Teks utama (~15:1) |
| `--c-text-muted` | `#6B5547` | `#CDB9A8` | Teks pelengkap (~6,6:1) |
| `--c-text-disabled` | `#A8978A` | `#7A685B` | Nonaktif / Habis (selalu disertai label) |
| `--c-ink` | `#2A1D14` | `#F8EEE4` | Tombol Berhenti Jualan |
| `--hero-top` | `#FFE4CC` | `#2A1A10` | **Baru v2.** Warna status bar & puncak hero |
| `--hero-grad` | `#FFE4CC → #FFEFE0 → #FFF8F0` | `#2E1B10 → #15100C` | **Baru v2.** Gradasi hero (vertikal) |

### 2.2 Semantik (sama dengan v1)

| Token | Terang | Gelap | Kegunaan |
|---|---|---|---|
| `--c-success` / `-soft` | `#15803D` / `#DCFCE7` | `#4ADE80` / `#052E16` | Terima, Mulai Jualan, Lanjut (saat istirahat), sakelar Tersedia, "95% pesanan selesai" |
| `--c-warning` / `-soft` | `#B45309` / `#FEF3C7` | `#FBBF24` / `#422006` | "1 kali tidak datang" |
| `--c-danger` / `-soft` | `#B91C1C` / `#FEE2E2` | `#F87171` / `#450A0A` | Tolak, hapus, angka di nav |
| `--c-info` / `-soft` | `#1D4ED8` / `#DBEAFE` | `#93C5FD` / `#172554` | Pembeli baru, fokus keyboard |

### 2.3 Warna badge status (STATUS_FLOW §6) — tidak berubah dari v1

| Nama (§6) | Latar | Teks | Titik | Dipakai untuk |
|---|---|---|---|---|
| Kuning | `#FEF3C7` | `#78350F` | `#D97706` | Menunggu Konfirmasi, Diajukan, Istirahat, Menunggu Verifikasi, Laporan Dikirim |
| Ungu | `#EDE9FE` | `#5B21B6` | `#7C3AED` | Terjadwal, Ada Tawaran Harga |
| Biru | `#DBEAFE` | `#1E3A8A` | `#2563EB` | Sedang Disiapkan, Sedang Ditinjau |
| Hijau muda | `#DCFCE7` | `#166534` | `#22C55E` | Siap Diambil, Sedang Diantar |
| Hijau | `#15803D` (pekat) | `#FFFFFF` | `#FFFFFF` | Selesai, Disetujui, Sedang Berjualan, Terverifikasi, Selesai Ditinjau |
| Merah | `#FEE2E2` | `#991B1B` | `#DC2626` | Ditolak, Tidak Datang, Nonaktif |
| Abu-abu | `#E7E5E4` | `#44403C` | `#78716C` | Dibatalkan, Tidak Direspons, Tidak Jadi, Tidak Berjualan |

Hijau muda = latar lembut (masih berjalan); Hijau = latar pekat (tuntas). Chip "Sedang Berjualan" diberi titik berkedip pelan (mati bila `prefers-reduced-motion`).

*(v2.5)* **Tanda tidak datang** (atribut pesanan GAGAL, bukan status — PLAN-07 §4.2, KPT-206; label menunggu STATUS_FLOW v1.5) memakai keluarga warna yang sama, hanya tampil ke pembeli pemiliknya & Admin: MASA_SANGGAH "Bisa dilaporkan sampai {jam}" **Kuning** · DISANGGAH "Sedang ditinjau" **Biru** · BERLAKU "Tercatat tidak datang" **Merah** · DIHAPUS "Catatan dihapus" **Abu-abu**. Laporan: Laporan Dikirim **Kuning** · Sedang Ditinjau **Biru** · Selesai Ditinjau **Hijau**.

### 2.4 Palet ilustrasi (bukan untuk teks/kontrol UI)

| Nama | Hex | Dipakai |
|---|---|---|
| Cabai | `#D9412B` / gelap `#A92E1C` | Garis terpal, tutup toples, motif mangkuk |
| Kunyit | `#F2B63D` | Papan "BAKSO", list gerobak, kuning telur, mie |
| Daun | `#5DB38A`, `#7CC9A2`, batang `#3E8E68` | Daun dekoratif, daun bawang, sawi |
| Kayu | `#C99566`, tua `#5A3621` | Roda, meja |
| Biru mangkuk | `#2F7DB8` | Bibir mangkuk, baju penjual (kontras dengan latar peach) |
| Kulit | `#C98B5A`, bayangan `#B5764A` | Penjual |
| Pola titik | `#F2A877` | Pola titik dekoratif (gema dari referensi) |

### 2.5 Warna peta & pin *(v2.3)*

| Token | Terang | Gelap | Kegunaan |
|---|---|---|---|
| `--pin-kel` | `#C2410C` | `#EA580C` | Pin Keliling live (ikon putih; cincin putih 3 dp memberi kontras terhadap peta) |
| `--pin-mkl` | `#7C2D12` | `#9A3412` | Pin Mangkal live |
| `--pin-rest` | `#D97706` | `#D97706` | Lencana Istirahat (= titik badge Kuning §2.3) |
| `--pin-ring` | `#FFFFFF` | `#FFFFFF` | Cincin semua pin & lencana |
| `--pin-usual-bg` / `-line` / `-ic` | `#FFFFFF` / `#8F7766` / `#6B5547` | `#211812` / `#A8978A` / `#E7D5C4` | Pin "Biasanya di sini"; garis ≥ 3:1 terhadap latar peta |
| `--map-bg` / `-road` / `-road-edge` / `-park` / `-water` / `-label` | `#F3ECE2` / `#FFFFFF` / `#E2D4C3` / `#DCEFD9` / `#BFDDEB` / `#8F7766` | `#1E1915` / `#3A322B` / `#2A231E` / `#1C2B1E` / `#1B2C38` / `#A8978A` | Gaya peta (JSON style Google Maps) selaras palet; dipakai juga di mockup |

## 3. Tipografi

**Font: Plus Jakarta Sans** (tetap dari v1). Font sans geometris modern yang dekat dengan gaya referensi, berlisensi OFL, dibuat studio Indonesia, dan angka/hurufnya jelas pada ukuran besar. Mengganti font tidak menambah nilai; cukup dibuat lebih tebal dan rapat pada judul hero (`letter-spacing -0.5px`). Cadangan: Roboto / system-ui.

| Token | Ukuran / baris | Bobot | Contoh |
|---|---|---|---|
| `hero` *(baru v2)* | 32 / 38 | 800 | Nama lapak di hero Detail Lapak |
| `display` | 34 / 40 | 800 | Hitung mundur besar (cadangan) |
| `h1` | 28 / 36 | 800 | Nama lapak di hero pedagang, harga "Mulai dari" |
| `h2` | 24 / 32 | 800 | Judul kartu sesi, total, hitung mundur |
| `title` | 20 / 28 | 800 | Judul bagian, tombol besar |
| `body` | 18 / 26 | 400–800 | **Teks dasar app pedagang** |
| `small` | 16 / 24 | 400–800 | **Teks dasar pembeli & admin**, deskripsi |
| `caption` | 14 / 20 | 600–700 | Hanya label pendek: nama di thumbnail, chip status, "Pedagang baru", nav. *(v2.3: "Diperbarui X menit lalu" tidak ditampilkan ke pembeli — KPT-128)* |

Angka harga & waktu memakai `tabular-nums`. Format: `Rp15.000`, `14.30`, hitung mundur `04.32`.

## 4. Jarak, radius, bayangan

| Token | Nilai | Kegunaan |
|---|---|---|
| `--sp-*` | 4, 8, 12, 16, 20, 24, 32, 40 | Kelipatan 4 |
| Tepi layar | 20px (pembeli), 16px (pedagang, agar kartu lebih lebar) | |
| Antar bagian | 24px dalam kartu, 32px antar kelompok kartu | Kesan lapang |
| `--sp-3` 12px | Jarak minimum antar tombol bersebelahan | Cegah salah ketuk |
| `--r-sm` | 10px *(v1: 8)* | Input |
| `--r-md` | 14px *(v1: 12)* | Tombol standar, chip pilihan, thumbnail kecil |
| `--r-lg` | 20px *(v1: 16)* | Tombol besar, thumbnail menu, kartu opsi |
| `--r-xl` | 28px *(v1: 24)* | Kartu |
| `--r-2xl` | 32px *(baru)* | Kartu besar yang menumpuk di atas hero |
| `--shadow-1/2` | bernuansa cokelat, lembut | Kartu |
| `--shadow-up` | `0 -8px 24px` | Kartu di atas hero, bar bawah |
| Bayangan tombol | `0 6px 16px` warna tombol 22–25% | Primer & sukses saja |

## 5. Ukuran sentuh

| Token | Nilai | Aturan |
|---|---|---|
| `--tap-min` | 48dp | Semua target: chip porsi, tautan, ikon bulat |
| `--btn-h` | 56dp | Tombol standar |
| `--btn-h-lg` | 64dp | Aksi harian pedagang: Terima, Tolak, Istirahat, Berhenti Jualan, Siap Diambil, Selesai |
| — | 72dp | Mulai Jualan (satu-satunya aksi saat belum berjualan) |
| Bar bawah pembeli | tombol 60dp | Pesan + tombol telepon persegi 60×60 |
| Sakelar | jalur 64×36, baris ≥48 | Label "Tersedia"/"Habis" ikut berubah |

## 6. Komponen

| Komponen | Aturan |
|---|---|
| Hero | Gradasi `--hero-grad`, status bar ikut `--hero-top`. Judul kiri atas. Ilustrasi diletakkan agar **kaki penjual & roda tepat di tepi atas kartu**; bayangan lantai boleh menumpuk ke kartu, teks kartu tidak boleh tertutup (padding atas kartu ≥36px) |
| Kartu menumpuk | Putih, sudut atas `--r-2xl`, `margin-top: -24px` di atas hero, `--shadow-up` |
| Harga & kepercayaan (pembeli) | Kiri: "Mulai dari" + harga `h1` oranye. Kanan: ikon perisai + "95% pesanan selesai" hijau + "dari 320 pesanan" |
| Thumbnail menu | 4 kolom, kotak 1:1 `--r-lg`, garis 2px. Terpilih: garis oranye + latar oranye lembut + lencana centang. Habis: abu-abu, redup, label "Habis", tidak bisa diketuk |
| Chip pilihan | Tinggi 48, garis 1.5px `--c-border-strong`; terpilih isi oranye teks putih |
| Kartu opsi | Ambil sendiri / Diantar: ikon dalam kotak + 2 baris teks; terpilih garis 2px oranye, ikon berlatar oranye |
| Bar aksi bawah | Melayang di bawah, sudut atas 24px, `--shadow-up`. Kiri tombol sekunder persegi bergaris, kanan tombol utama memenuhi sisa lebar dengan ikon + label + total |
| Kartu sesi pedagang *(v2.2)* | Putih, padding 22/18. Berjualan: titik hijau berdenyut + teks status sesuai cara jualan, kontrol segmen, lalu **satu baris** dua tombol setengah lebar (`minmax(0,1fr) minmax(0,1fr)`, jarak 10) tinggi **56dp**: **Istirahat** (bergaris, ikon jeda) dan **Berhenti** (ink, ikon daya, `aria-label` "Berhenti jualan"). Berhenti selalu di kanan dan tidak dipindah. Istirahat: kartu kuning, tombol kiri menjadi **Lanjut** (hijau), Berhenti tetap gelap. Tidak berjualan: satu tombol hijau 72dp "Mulai Jualan". Tujuan: judul "Pesanan" dan awal kartu pesanan pertama terlihat tanpa scroll di layar 844px |
| Kontrol segmen *(v2.1)* | Dua pilihan berdampingan **Keliling** (ikon gerobak bergerak) / **Mangkal** (ikon pin lapak), tinggi 56dp, sudut `--r-md`. Aktif = isi oranye teks putih; lainnya garis 2px `--c-border-strong`. Satu ketukan untuk pindah. Teks status di atasnya: Keliling → "Sedang keliling" + "Lokasi terkirim baru saja" (hijau); Mangkal → "Sedang mangkal di {nama tempat}" + "Lokasi tetap · hemat baterai" |
| Sheet "Mangkal di sini?" *(v2.1)* | Muncul saat memilih Mangkal di tempat yang belum tersimpan. Bottom sheet sudut 28: judul, alamat terdeteksi (ikon pin), isian "Nama tempat (boleh dikosongkan)" 56dp yang sudah terisi otomatis dari alamat, tombol 64dp "Ya, mangkal di sini", tautan Batal. Kosong → pakai alamat |
| Kartu sesi ringkas *(v2.1)* | Saat kartu sesi tergulir keluar layar, satu baris menempel di bawah status bar (64dp, sudut bawah 20): titik status, "Keliling" / "Mangkal · {tempat}" / "Istirahat" / "Tidak berjualan" + keterangan kecil, dan satu tombol kecil 48dp (Istirahat / Lanjut / Mulai Jualan). Disembunyikan lagi saat kembali ke atas |
| Baris ringkasan dagangan *(v2.1)* | Satu kartu satu baris: ikon toko, "Dagangan" + "4 tersedia · 1 habis" (angka tersedia hijau), tombol kecil "Ubah" 48dp → menu Dagangan. Daftar produk & sakelar tidak ada di Beranda |
| Antrian pesanan *(v2.1)* | **Tanpa tab.** Satu judul "Pesanan" + jumlah. Urutan: Menunggu Konfirmasi (sisa waktu tersedikit dulu) → Sedang Disiapkan (terlama dulu). Setiap kartu hanya menampilkan tombol langkah berikutnya. Kosong: ilustrasi gerobak kecil + "Belum ada pesanan" + "Pesanan baru akan muncul memenuhi layar, dengan bunyi dan getar" |
| Kartu pesanan | Pita kuning + hitung mundur + bilah sisa waktu, rekam jejak, Tolak bergaris merah / Terima hijau rasio 1 : 1,7, sudut `--r-xl` |
| Baris pembeli *(v2.1)* | Ambil sendiri: nama, lalu ikon tas + "Ambil sendiri · 180 m", tanpa alamat. **Diantar:** nama, lalu ikon motor + "Diantar · 1,2 km", lalu alamat terdaftar/titik antar (16px, maksimal 2 baris lalu terpotong), lalu "Patokan: …" (14px abu, 1 baris), lalu tombol kecil bergaris **"Lihat Rute"** *(v2.2)* (ikon navigasi biru, 48dp, 16px) yang membuka Google Maps ke titik antar — bukan aksi utama. Berlaku di antrian dan layar penuh |
| Sedang Disiapkan | Ambil sendiri: Selesai (bergaris oranye) + Siap Diambil (oranye). Diantar: Selesai + **Antar Sekarang** (oranye, ikon motor). Tidak pernah keduanya (STATUS_FLOW O13/O14). Di bawahnya tautan teks merah kecil **"Batalkan pesanan"** *(v2.2)* (16px, area sentuh 48dp, membuka pilihan alasan) |
| Layar penuh pesanan baru *(v2.1)* | Muncul di mana pun pedagang berada, dengan bunyi keras + getar (PR-04). Atas: latar gradasi kuning status, ikon lonceng berdenyut, "Pesanan baru!", keterangan kecil "Pesanan tetap ada di Beranda" *(v2.2)*, penanda Bunyi/Getar, tombol tutup X (boleh ditutup — disetujui pengguna). Cincin hitung mundur 112px (kuning → merah ≤1 menit) + "Jawab dalam 5 menit. Kalau tidak dijawab, pesanan batal sendiri. Tidak ada hukuman." Tengah: kartu pembeli (rekam jejak, cara terima + alamat), isi, total. Bawah: Tolak (garis merah) / Terima (hijau) **72dp**, rasio 1 : 1,6 |
| Notifikasi heads-up *(v2.1)* | Gaya Android heads-up, kartu putih sudut 22 di atas layar, bayangan kuat. Baris aplikasi (logo + "KAKI LIMA · sekarang"), judul 18px tebal, isi 16px, maksimal 3 tombol aksi sama lebar ≥48dp (label boleh 2 baris), **berbobot sama** (semua bergaris netral, tanpa pilihan yang diutamakan). Contoh: "Anda pindah tempat?" → [Mangkal di Sini] [Keliling] [Berhenti Jualan], muncul saat Mangkal keluar radius `lokasi.mangkal_radius_m` (bawaan 150 m). Tidak dijawab beberapa menit → pin disembunyikan, tanpa hukuman (PR-05) |
| Toast | Kartu gelap (ink) di atas nav bawah, 2–3 detik, untuk konfirmasi aksi 1 ketukan ("Mangkal di …", "Diterima · Sedang Disiapkan") |
| Navigasi bawah | 4 item ikon + label, aktif = pill oranye lembut, angka merah di Pesanan |
| Pin peta *(v2.3)* | Dibedakan **bentuk**, bukan hanya warna; semua punya cincin putih 3 dp + bayangan agar terbaca di peta terang/gelap & di bawah matahari. Target sentuh ≥ 48 dp (area ketuk diperluas di luar gambar). **Keliling live:** lingkaran 46 dp `--pin-kel` (`#C2410C`, gelap `#EA580C`) + ikon gerobak bergerak putih 24 + halo berdenyut pelan (mati bila *reduce motion*). **Mangkal live:** tetes 44 dp `--pin-mkl` (`#7C2D12`, gelap `#9A3412`) + ikon toko putih, ujung tetes = koordinat. **Istirahat:** bentuk & warna mode tetap (saturasi 75%, tanpa halo) + **lencana jeda** 24 dp kuning `#D97706` bergaris putih di kanan atas. **Biasanya di sini (USUAL):** tetes lebih kecil 36 dp, isi `--c-surface`, garis **putus-putus** 2,5 dp `#8F7766` (gelap `#A8978A`), ikon toko `--c-text-muted`; digambar di bawah pin LIVE (z-index lebih rendah). Lokasi pembeli: titik biru `#2563EB` + halo. Tidak ada penanda "lokasi usang" atau waktu posisi (KPT-122, KPT-128). `semanticLabel`: "{nama}, {Keliling/Mangkal}, {status}" / "{nama}, biasanya di sini" |
| Pin terpilih *(v2.3)* | Skala 1,18 + label nama di atasnya (kotak ink, teks 14 tebal, ekor segitiga). Hanya satu pin terpilih; ketuk peta kosong = batal |
| Cluster *(v2.3)* | Pin yang bertumpuk (< 48 dp antar pusat pada zoom saat ini) dikelompokkan. Lingkaran 52 dp putih + angka 18 tebal; **cincin oranye 3 dp + titik oranye** di kanan atas bila berisi ≥ 1 lapak LIVE; **cincin putus-putus abu** (46 dp) bila semuanya USUAL; ≥ 10 → 60 dp. Ketuk = zoom ke batas isinya. `semanticLabel`: "{n} pedagang, {m} sedang berjualan" |
| Kartu lapak *(v2.3)* | Baris lebar penuh, padding 12/20, pemisah 1 dp. Kiri: thumbnail 76 dp sudut 14 (foto lapak; tanpa foto → ilustrasi gerobak di latar `--hero-grad`; USUAL → saturasi 55%). Kanan, maks. 5 baris: (1) nama 18 tebal 1 baris "…", (2) "{kategori} · **{jarak}**" 15, (3) chip status (§2.3) + tag mode bergaris berikon (hanya LIVE), (4) satu-dua baris info 15 tebal berikon: "Bisa diantar · Ongkir Rp5.000" (hijau, motor), "di {tempat}" (Mangkal), "Belum menerima pesanan" (Istirahat, kuning), "Biasanya di {tempat}" + "Hari ini 06.00–10.00" / "Jadwal tidak tetap" (USUAL), "Ada: Bakso urat, Bakso telur" (oranye tua, hanya bila produk cocok kata kunci), (5) "Pedagang baru" / "x% pesanan selesai" 14 abu (lihat SPEC pertanyaan #2). Seluruh baris satu target ketuk → Detail Lapak |
| Kartu ringkas pin *(v2.3)* | Kartu melayang sudut 24 di atas navigasi bawah: kartu lapak + tombol **Lihat Lapak** (oranye, 1,6) dan **Rute** (bergaris) 56 dp + × tutup 48 dp. Muncul saat pin diketuk, lembar daftar turun |
| Lembar daftar (bottom sheet) *(v2.3)* | Putih, sudut atas 28, `--shadow-up`, pegangan 44×5. Tiga tinggi: **intip** ±262 dp (judul + kartu pertama), **setengah**, **penuh** (berhenti di bawah baris chip agar filter terlihat). Judul 20 tebal "{n} pedagang dalam {r} km" + keterangan 15 abu. Kelompok: **Sedang berjualan** {n} lalu **Biasanya di sini** {n} (dipisah garis tebal 8 dp `--c-surface-2` + keterangan 14 abu). Urutan dari server. Kotak info biru bila >50 hasil. Kosong: ilustrasi gerobak 150 + judul + 1–2 tombol |
| Lembar bawah umum | Sudut atas 28, latar gelap 50%, pegangan; dipakai H02·S, H33, "Mangkal di sini?". Tutup dengan ×, geser ke bawah, atau Kembali |
| Baris chip peta *(v2.3)* | Geser horizontal di bawah kolom cari. Urutan: chip **Filter** (ikon sliders + angka filter aktif), **chip filter aktif** (isi oranye + ×, satu ketukan menghapus), lalu chip kategori. Chip 48 dp, sudut 14, garis 1,5 `--c-border-strong`, latar putih + bayangan tipis |
| Tombol "Cari di area ini" *(v2.3)* | Pill 48 dp bergaris oranye 2 dp, teks oranye 16 tebal + ikon cari, di tengah di bawah baris chip; muncul setelah peta digeser, hilang setelah diketuk |
| Kartu "Biasanya di sini" *(v2.3)* | Garis 1,5 `--c-border`, sudut 20, padding 14: foto tempat 72 dp (tanpa foto → kotak ikon gambar abu), nama tempat 18 tebal, "Patokan: … · {daerah}" 15 abu; kotak jadwal `--c-surface-2` ikon kalender: **"Hari ini 06.00–10.00"** tebal lalu ringkasan "Sen–Jum 06.00–10.00", label zona (pil biru kecil) hanya bila zona HP beda; baris bawah jarak + tombol bergaris kecil **Rute** 48 dp. Tempat yang sedang dipakai: chip hijau muda "Sekarang di sini" + garis 2 dp hijau |
| Baris dagangan *(v2.3)* | Tinggi ≥ 84 dp: thumbnail 64 sudut 14 (foto / ilustrasi makanan), nama 18 tebal, harga 18 tebal oranye + "/ satuan" 15 abu, chevron. **Habis:** thumbnail abu-abu 55%, teks abu, chip abu "Habis", di bawah semua yang Tersedia. Tanpa angka stok (KPT-127). Ketuk → lembar Detail produk |
| Bar bawah Detail Lapak *(v2.3, PLAN-03; **diganti v2.5** oleh "Bar keranjang" §6.2 — Telepon/WA/Rute pindah ke baris kontak di atas katalog)* | Menggantikan sementara "Bar aksi bawah" (Pesan) sampai PLAN-04. Tiga tombol 60 dp sudut 20: **Telepon** dan **WhatsApp** (bergaris, ikon di atas label 14 tebal) + **Rute** (oranye, ikon navigasi + label 18, lebar 2×). Telepon/WA **disembunyikan** (bukan mati) bila token login belum ada (KPT-134) atau `contact_available = false` → Rute lebar penuh. PLAN-04 menambah tombol Pesan sebagai aksi utama; Rute lalu turun menjadi tombol bergaris |

### 6.1 Pedagang: Dagangan, tempat & sesi *(v2.4, PLAN-02)*

Tidak ada token warna baru; semua memakai §2. Contoh visual: [mockup/24-plan02-app-pedagang.html](mockup/24-plan02-app-pedagang.html) §0.

| Komponen | Aturan |
|---|---|
| Navigasi bawah pedagang *(v2.4)* | Mulai PLAN-02: **Beranda · Dagangan · Notifikasi · Akun** (4 item; ikon keranjang untuk Dagangan). Pesanan ditambahkan PLAN-04 di posisi kedua |
| Baris dagangan pedagang | Daftar dalam satu kartu putih sudut 28, pemisah 1 dp. Baris ≥ 92 dp, padding 12/8/12/14: thumbnail 64 sudut 14 (foto; **tanpa foto** = kotak `--c-surface-2` bergaris putus-putus 2 dp `--c-border-strong` + ikon kamera), nama 18 tebal (≤ 2 baris), harga 18 tebal oranye + "/ satuan" 15 abu, satu baris info opsional, lalu kolom kanan 76 dp berisi **sakelar 64×36** + label 14 tebal "Tersedia" (hijau) / "Habis" (abu) di bawahnya. Area sentuh sakelar ≥ 72×72 dan terpisah dari ketukan baris (baris → ubah). **Habis:** thumbnail abu 55%, teks `--c-text-disabled`, posisi tidak berpindah. **Disembunyikan Admin:** latar merah sangat tipis + kotak info. Menunggu sinyal: ikon jam 16 + "Menunggu sinyal" 14 abu |
| Mode urut | Sakelar diganti tombol ▲ ▼ 48 dp bergaris + pegangan ⋮⋮ di kiri; baris yang diangkat: bayangan kuat, skala 1,02. Kepala "Atur urutan" + tombol **Selesai** oranye |
| Pengingat foto | Kartu `--c-primary-soft` garis 1,5 `#F4B183` (gelap `#7C2D12`), sudut 20: lingkaran putih 44 + ikon kamera oranye, judul 18 "Tambah foto agar pembeli tertarik", isi 16 "{n} dagangan belum ada foto." Tidak bisa ditutup; hilang sendiri |
| Tag "Diubah Admin" | Tag non-status (§12.3) bergaris 1,5 `--c-info`, teks `--c-info` 14 tebal + ikon perisai-orang 16. Tidak bisa diketuk. Tag sejenis: **Utama** (isi `--c-primary-soft`, teks `#9A3412`), **Stok 12** (isi `--c-surface-2`) — hanya di app pedagang |
| Kotak "Disembunyikan Admin" | `--c-danger-soft`, teks `--st-merah-fg` 15 tebal, ikon mata dicoret, "Disembunyikan Admin: {alasan}" + tombol bergaris merah 44 **Tanya Admin** (WA). Bukan chip status |
| Formulir dagangan | Urutan tetap: **Foto** (kotak 200 bergaris putus-putus, tombol Ambil Foto oranye + Galeri bergaris 56) → **Nama** → **Harga** → lipatan **Isian lain** → bar bawah **Simpan** 64. Hapus = tautan merah di akhir halaman, bukan di bar bawah |
| Isian Rupiah | Isian 64 dp, awalan "Rp" 20 tebal abu yang tidak bisa dihapus, angka 20 tebal, titik ribuan otomatis saat mengetik, keyboard angka |
| Lipatan "Isian lain (boleh dikosongkan)" | Kotak bergaris 1,5 `--c-border-strong` sudut 20, kepala 60 dp: judul 18 tebal + ringkasan isi 14 abu + chevron. Tertutup default (PR-02) |
| Penghitung | Tiga kolom 56 / sisa / 56: tombol − dan + bergaris 2 dp, angka 26 tebal di kotak bergaris oranye (bisa diketik) |
| Kartu tempat | Sudut 20, garis 1,5 `--c-border`, padding 14: foto 64 (kosong → ikon pin-lapak), nama 18 tebal, "Patokan: … · {daerah}" 15 abu 1 baris, jadwal ikon kalender 15 tebal ("Belum ada jadwal" abu), tag (chip hijau muda **Sedang dipakai** + garis kartu 2 dp hijau, tag Utama, tag Diubah Admin), chevron. Akan diganti (penuh 10): garis putus-putus + redup 55% |
| Pemilih jadwal | Kartu per baris jadwal, garis 1,5, sudut 20: ringkasan "Sen–Jum · 16.00–21.00" 18 tebal + tong sampah 48; chip cepat **Setiap hari · Sen–Jum · Sab–Min** 44; kisi **4 kolom** chip hari 48 dp (terpilih oranye + centang; 7 chip tidak muat 1 baris di 390); dua tombol jam 64 dp ("Mulai"/"Selesai" 13 abu + jam 22 tebal). Selesai ≤ mulai → baris `--c-info-soft` ikon bulan "**Selesai besok pagi** (lewat tengah malam)". Galat: garis 2 dp merah + pesan merah; peringatan beda tempat: banner kuning |
| Lembar pilih jam | Lembar bawah: kisi jam 00–23 **6 kolom** chip 48 (jam 04 lebih redup), lalu menit **.00 .15 .30 .45** 4 chip 56, baris "Selesai besok pagi" bila berlaku, tombol **Pakai 02.00** 64. Tanpa roda gulir |
| Sakelar di kartu sesi *(v2.4)* | Baris `--c-surface-2` sudut 14, tinggi ≥ 64: ikon motor, "Bisa antar sekarang" 18 tebal + "Ongkir Rp5.000 · sampai 2 km" 14 abu, sakelar 64×36 kanan. Di bawah segmen, di atas Istirahat/Berhenti. Disembunyikan saat Istirahat |
| Baris "belum terlihat pembeli" *(v2.4)* | Di dalam kartu sesi di bawah teks status: latar `--st-kuning-bg` garis 1,5 `--st-kuning-dot`, ikon mata dicoret, teks 16 tebal "Pembeli belum bisa melihat Anda — …", tombol ink 48 dp (**Saya di sini sekarang** / **Jawab**). Titik status berubah dari hijau berdenyut ke kuning diam |
| Tautan "Saya di sini sekarang" | Tautan oranye bergaris bawah 16 tebal + ikon target, area 48 dp, di bawah teks status Keliling |
| Bar masalah lokasi (H27) | Seperti baris "belum terlihat" tetapi merah (`--c-danger-soft`, garis `--st-merah-dot`), satu kalimat + satu tombol bergaris merah 48; versi abu tanpa tombol untuk internet putus. Bila keduanya berlaku, hanya bar masalah yang tampil |
| Kartu sesi berakhir (H28) | Kartu putih sudut 28 garis 2 dp `--st-abu-dot` di atas kartu sesi: lingkaran 48 abu + ikon (jam / kalender / daya), judul 18 tebal, alasan 16 abu, × 48. Tanpa angka/hukuman |
| Layar izin (H19, H20) | Hero gradasi + ilustrasi (H19) atau ikon besar (H20), judul `h1`, satu kalimat alasan dengan bagian penting tebal, (H20) tiga butir berikon, tombol utama 64 + tautan "Nanti saja". Selalu sebelum dialog sistem |
| Lembar "Jualan di sini?" | Sama dengan sheet "Mangkal di sini?" + kotak hijau muda kecil di atas judul "Anda sudah tampil sebagai Keliling"; tombol kedua **Saya keliling** bergaris 56 (bukan tautan) |
| Dialog "Anda pindah tempat?" | Versi dalam app dari heads-up: ikon pin dalam lingkaran oranye lembut, tiga tombol **bertumpuk** 64 dp bergaris netral berikon, berbobot sama |
| Notifikasi sistem pedagang | Heads-up §6 dengan logo app **cokelat kecap** (P2). "Masih berjualan?": 2 tombol sama lebar. Permanen Keliling: 1 tombol Berhenti (membuka app + dialog konfirmasi) |
| Simpan langsung | Sakelar & chip pengaturan tersimpan saat diketuk + toast 2 dtk; formulir teks memakai Simpan 64 di bar bawah |

### 6.2 Pesanan *(v2.5, PLAN-04)*

Tidak ada token warna baru. Contoh visual: [mockup/26-plan04-pesanan-hp.html](mockup/26-plan04-pesanan-hp.html) §0. Label & warna status selalu dari §2.3 (STATUS_FLOW §6), sama di app & portal.

| Komponen | Aturan |
|---|---|
| Navigasi bawah *(v2.5)* | **Pedagang 5 item:** Beranda · **Pesanan** · Dagangan · Notifikasi · Akun — label 14 tebal, pill 56×32, angka merah di Pesanan = jumlah **menunggu konfirmasi** (bukan semua aktif). **Pembeli 4 item:** Beranda · **Pesanan** · Notifikasi · Akun — Pesanan diberi **titik** oranye (bukan angka) bila ada pesanan aktif; angka merah hanya di Notifikasi (belum dibaca) |
| Tombol tambah produk (pembeli) | Lingkaran 48 dp bergaris oranye 2 dp + ikon plus oranye di kanan baris dagangan. Setelah ditambah berubah menjadi **penghitung kecil** `[− 2 +]` (tinggi 48, tombol 48×48, angka 18 tebal; jumlah 1 → tombol − menjadi ikon tong sampah). Produk Habis: tanpa tombol |
| Bar keranjang (H32) | Menggantikan bar Telepon/WA/Rute. Satu tombol oranye 60 dp sudut 20 lebar penuh: kiri lencana putih berangka jumlah barang, tengah "Lihat keranjang", kanan total `Rp34.000`. Tidak bisa dipesan: bar abu `--st-abu-bg` teks `--st-abu-fg` 16 tebal "Pedagang sedang tidak menerima pesanan" (ikon jeda) tanpa tombol. Kontak & rute pindah ke **baris kontak** di atas katalog: tiga tombol bergaris 48 dp (Telepon, WhatsApp, Rute) |
| Penghitung jumlah (H33/H40) | Pola "Penghitung" §6.1 versi pembeli: 48 / 56 / 48, angka 20 tebal; batas 1–99 (tombol + mati di 99 dengan teks "Maksimal 99") |
| Kartu opsi cara terima (H41) | Dua kartu bertumpuk tinggi ≥ 96 dp, sudut 20, garis 2 dp: ikon 56 dalam kotak (tas / motor), judul 20 tebal, dua baris keterangan 16 ("Datang ke lapak · ± 180 m" / "Ongkir Rp5.000 · sampai 2 km"). Terpilih: garis oranye + latar `--c-primary-soft` + lingkaran centang. Diantar tidak tersedia = **tidak tampil** (bukan mati) |
| Pemilih titik antar (H42) | Peta 320 dp dengan **pin tengah tetap** (peta digeser, pin diam; tetes oranye 44 + bayangan titik), tombol lokasi saya 48 di kanan bawah peta; di bawah: kotak alamat 64 (ikon pin, terisi geocoder, bisa diubah), Patokan 56, Catatan antar 56 (keduanya "(boleh dikosongkan)"). Kartu **"Pakai alamat terakhir"** (garis putus-putus `--c-border-strong`, ikon jam-putar) di atas peta bila ada. Di luar radius: banner kuning di atas tombol + tombol **Lanjut** mati |
| Ringkasan COD (H43) | Kartu putih: baris item (jumlah tebal · nama · harga kanan), garis putus-putus, Ongkir, **Total** `h2` tebal; di bawahnya kotak `--c-success-soft` ikon uang tunai "**Bayar ke pedagang saat barang diterima** · tunai atau transfer langsung". Bar bawah **Kirim Pesanan · Rp39.000** 60 dp. Baris yang berubah (`BARANG_BERUBAH`): latar `--st-kuning-bg` + harga lama dicoret + label "Harga baru" / "Habis, dihapus" |
| Hitung mundur | Format `04.32` (menit.detik) `tabular-nums`. Pedagang: cincin 112 (layar penuh) / angka 24 + bilah 6 dp (kartu). Pembeli: cincin 96 di H44. Kuning `--st-kuning-dot`, **merah** ≤ 60 detik. Selalu dihitung dari `response_deadline_at` server − `meta.server_time` (bukan jam HP) |
| Layar penuh pesanan baru (H50) *(diperinci)* | Komponen §6 v2.1 + aturan: kartu tengah berurutan **rekam jejak → cara terima (+ alamat 2 baris, patokan, Lihat Rute) → isi (maks. 4 baris + "dan 2 lainnya") → catatan pembeli (kotak `--c-surface-2` ikon pesan, 1–3 baris) → total**. Pita atas tambahan: "**2 pesanan menunggu**" (pil ink) bila > 1; "**Pengganti pesanan diantar tadi**" (pil biru) bila pengganti. Tombol Telepon kecil 48 bergaris di kartu pembeli (KPT-179). Tekan Terima → tombol berisi spinner "Menerima…" maks. 10 dtk lalu "Menunggu sinyal…" (diulang otomatis) |
| Kartu antrian per status | Kepala 52 dp (`o-top`) berisi **chip status** + kode kecil + jam/hitung mundur kanan. **Menunggu Konfirmasi:** garis kuning 2 dp, bilah sisa waktu, [Tolak] [Terima] 64 dp 1 : 1,7. **Sedang Disiapkan:** [Selesai] bergaris oranye + [Siap Diambil]/[Antar Sekarang] oranye 64 dp + tautan merah "Batalkan pesanan". **Siap Diambil:** [Tidak Datang] bergaris merah + [Selesai] hijau 64; sebelum waktunya Tidak Datang abu dengan 2 baris "Tidak Datang / bisa pukul 16.45". **Sedang Diantar:** [Tidak Ditemui] bergaris merah + [Selesai] hijau. Tautan "Batalkan pesanan" juga di Siap Diambil & Sedang Diantar (KPT-178). Telepon & WA: dua tombol ikon 48 bergaris di kanan baris pembeli. Ketuk badan kartu → H54 |
| Lembar alasan satu ketukan (H52/H53) | Lembar bawah, judul 24 tebal "Kenapa ditolak?", daftar tombol 64 dp lebar penuh bergaris netral rata kiri berikon; satu ketukan = langsung menjalankan (tanpa tombol kirim). Pengecualian: "Barangnya habis" membuka langkah kedua berisi **centang per produk** (kotak 28, baris 56, default tercentang, KPT-183) + tombol merah **Tolak** 64. Keterangan penenang 16 abu di kepala ("Tidak mengurangi nilai Anda.") |
| Toast Batal (undo) | Toast ink + tombol teks **Batal** oranye muda 48 dp di kanan + bilah waktu 5 dtk di bawah toast. Dipakai untuk **Selesai** (tidak bisa dibalik). Perintah baru dikirim setelah 5 dtk |
| Linimasa pesanan (H46/H54) | Daftar vertikal titik 12 + garis 2 dp: langkah selesai = titik warna status + jam; langkah sekarang = titik besar 16 berdenyut; langkah berikutnya = titik abu bergaris; tanpa posisi (posisi hanya untuk Admin) |
| Bar cek pesanan (polling/offline) | Pedagang, di bawah kartu sesi di atas judul "Pesanan": **Offline** → bar merah lembut "Tidak ada internet. **Pesanan baru belum bisa masuk.**" + ikon wifi dicoret; aksi yang tertunda di kartu menampilkan ikon jam + "Menunggu sinyal". **Mode uji polling** (flavor `dev` saja) → pil info kecil "Mode uji · cek pesanan tiap 10 detik". Pembeli: bar ink di bawah status bar "Tidak ada internet. Status pesanan diperbarui saat sinyal kembali." Tidak ada penanda "terakhir diperbarui" (KPT-128) |
| Pita izin pesanan (H14) | Pita kuning di Beranda pedagang, di atas kartu sesi: ikon lonceng dicoret, "Pesanan baru mungkin tidak berbunyi keras" + tombol ink 48 **Perbaiki** → H14 |
| Kontak pesanan aktif | Tombol **Telepon** & **WhatsApp** 56 dp bergaris (ikon + label) di H46/H54 selama status aktif termasuk Menunggu (KPT-179). Setelah final: diganti teks 14 abu "Nomor tidak ditampilkan lagi setelah pesanan selesai." |

### 6.3 Laporan, sanggah & blokir *(v2.5, PLAN-07)*

Contoh visual: [mockup/27-plan07-anti-fiktif-hp.html](mockup/27-plan07-anti-fiktif-hp.html).

| Komponen | Aturan |
|---|---|
| Kartu sanggah (H46 GAGAL) | Kartu `--st-kuning-bg` garis 2 dp `--st-kuning-dot`, ikon jam: "**Ditandai tidak datang**" + "Sudah datang? Laporkan sebelum **besok 16.50**." + tombol oranye 60 **Saya sudah datang, laporkan**. Setelah disanggah: kartu biru "Sedang ditinjau Admin" tanpa tombol. Lewat batas: kartu merah "Tercatat tidak datang" + "Hangus dari hitungan 9 Feb" |
| Tautan Laporkan Masalah | Tombol teks 48 dp abu bergaris bawah + ikon bendera, di akhir H46 (bukan di bar bawah); hanya bila `report_options` tidak kosong |
| Lembar pilih masalah (H60) | Pola lembar alasan §6.2 untuk pembeli: tombol 64 dp bergaris netral berikon 2 baris (judul 18 tebal + keterangan 14 abu). Hanya jenis yang sah |
| Slot foto laporan (H61) | 3 kotak 96 dp sudut 14 berjajar: kosong = garis putus-putus + ikon kamera + "Foto"; terisi = foto + tombol × 32 (area 48) di pojok. Ketuk kosong → lembar [Ambil Foto] [Pilih dari Galeri] (pola P3). Teks "Foto hanya dilihat Admin." |
| Banner blokir pembeli | Banner `--c-danger-soft` garis `--st-merah-dot`, ikon kunci: "**Anda belum bisa memesan sampai Sab, 17 Jan 16.00**" + "Alasan: 2 kali tidak datang mengambil pesanan dalam 30 hari. Anda tetap bisa melihat pedagang." + tautan **Lihat catatan** → H64. Di tab Pesanan, H43, dan bar keranjang H32 (bar abu berteks "Belum bisa memesan sampai 17 Jan") |
| Pesan netral (diblokir pedagang, KPT-193) | **Tidak** memakai merah atau kata "diblokir": kotak `--st-abu-bg` ikon info "Lapak ini sedang tidak menerima pesanan dari Anda." + tombol bergaris **Cari pedagang lain**. Tombol Telepon/WA lapak itu disembunyikan seperti `show_contact = false` (KPT-194) |
| Catatan pesanan saya (H64) | Kartu ringkas angka besar "**1** catatan tidak datang (30 hari)" + "Diblokir bila 2"; daftar tanda dengan chip label tanda §2.3 + "Hangus dari hitungan {tanggal}" |
| Menu ⋯ pedagang (H54) | Tombol ikon 48 di kepala → lembar 2 tombol 64 dp: **Laporkan pembeli** (bendera) · **Blokir pembeli ini** (ikon orang dicoret, teks merah). Sudah diblokir: baris info abu "Pembeli ini sudah Anda blokir" + tombol **Buka blokir** |
| Baris pembeli diblokir (H66) | Baris 72 dp: avatar inisial, nama 18 tebal, "Diblokir 3 Jan · dari pesanan KL-7F3K2A" 14 abu, tombol bergaris 48 **Buka blokir** |

## 7. Ikon

- Satu set bergaya **Lucide**: grid 24×24, garis **2px**, ujung & sudut bulat, tanpa isi (kecuali `play`).
- Ukuran: 20 (dalam teks), 24 (tombol, nav), 28 (tombol 72dp).
- Warna mengikuti `currentColor` teks di sekitarnya.
- Selalu didampingi label teks (PR-04); ikon tanpa label hanya untuk Kembali, Bagikan, Pemberitahuan, Telepon — wajib punya `aria-label`/`semanticLabel`.
- Set dasar: beranda, pesanan, dagangan, akun, keranjang, tas (ambil sendiri), motor (diantar), telepon, pin, lokasi terkirim, jam, perisai (rekam jejak), pembeli baru, centang, silang, mulai, istirahat, berhenti, lonceng, uang tunai, peringatan, kembali, bagikan; *(v2.1)* gerobak bergerak (Keliling), pin lapak (Mangkal), bunyi, getar.
- Flutter: paket `lucide_icons` (atau SVG yang sama). Admin: SVG sprite yang sama.
- Tidak memakai emoji.

## 8. Ilustrasi

- **Gaya:** flat/semi-flat modern, tanpa garis tepi, bentuk membulat, gradasi hanya pada kaca dan logam (panci), bayangan lantai elips 13%.
- **Isi utama:** gerobak bakso (terpal bergaris cabai/krem dengan tepi bergelombang, etalase kaca berisi tumpukan mangkuk & toples bakso, panci kuah beruap, papan "BAKSO" kunyit, roda kayu, kaki penyangga) dan Pak Kumis (peci, kumis, mata tersenyum, baju biru, celemek putih, memegang mangkuk bakso dan sendok kuah). Dekorasi: daun, pola titik, titik aksen kunyit/cabai, lingkaran cahaya putih di belakang.
- **Dipakai di:** hero Detail Lapak (lebar ±330px), hero Beranda Pedagang (±220px), nanti layar kosong/onboarding.
- **Ilustrasi makanan 64×64** (bakso urat, bakso telur, mie ayam, es teh, es jeruk) hanya **pengganti foto** saat pedagang belum mengunggah foto produk; foto asli selalu diutamakan.
- Ilustrasi bersifat dekoratif di layar fungsional: selalu `aria-hidden` atau diberi label singkat, tidak pernah membawa informasi yang tidak ada di teks.
- Mode gelap: ilustrasi tidak diubah warnanya; latar hero ikut gelap.
- **Satu gaya ilustrasi untuk HP dan web** (keputusan pengguna): aset yang sama (`assets/ilustrasi-gerobak.svg`), latar gradasi peach → krem (`--hero-grad`), pola titik oranye, daun hijau, bayangan lantai lembut. **Tidak** memakai gaya 3D seperti referensi web Octavia.
- **Kapan dipakai di web:** hero dashboard, halaman login, kartu ajakan (mis. "Daftarkan pedagang baru" di sidebar), dan keadaan kosong. **Tidak** dipakai di tabel, formulir, atau halaman kerja padat (daftar pedagang, pesanan, pengaturan).
- Di web, ilustrasi diletakkan sebagai kolom tersendiri dalam hero (teks | ilustrasi | tombol) sehingga tidak pernah menimpa teks; disembunyikan bila lebar konten < 640px.

## 9. Padanan Flutter & CSS admin (usulan)

| Token | Flutter | CSS admin |
|---|---|---|
| `--c-primary` / `on-primary` / `primary-soft` | `colorScheme.primary` / `onPrimary` / `primaryContainer` | sama |
| `--c-secondary` | `colorScheme.secondary` | sama |
| `--c-bg` / `--c-surface` / `--c-surface-2` | `scaffoldBackgroundColor` / `surfaceContainerLowest` / `surfaceContainer` | sama |
| `--c-text` / `-muted` | `onSurface` / `onSurfaceVariant` | sama |
| `--c-border` / `-strong` | `outlineVariant` / `outline` | sama |
| `--c-danger` | `colorScheme.error` | sama |
| `--c-success`, `--c-warning`, `--c-info`, `--st-*`, `--hero-*` | `ThemeExtension<KlColors>` | sama |
| Tipografi | `TextTheme`: displayLarge=hero, displaySmall=display, headlineMedium=h1, headlineSmall=h2, titleLarge=title, bodyLarge=body, bodyMedium=small, labelMedium=caption | `--fs-*`, `--lh-*` |
| Tombol | `FilledButtonThemeData(minimumSize: Size(64, 56), shape: r14)`; besar 64 / r20 | `.btn`, `.btn-lg` |
| Kartu | `CardTheme(shape: r28, elevation 0 + shadow kustom)` | `.card` |
| Chip pilihan | `ChoiceChip` dengan `selectedColor: primary` | `.pchip` |
| Hero gradasi | `Container(decoration: BoxDecoration(gradient: LinearGradient(...)))` + `SystemUiOverlayStyle` sewarna `--hero-top` | `--hero-grad` |
| Ilustrasi | `flutter_svg` dari `assets/ilustrasi-gerobak.svg` | `<img>` / sprite |
| Mode gelap | `darkTheme`; default `ThemeMode.light` untuk pedagang (usulan) | `[data-theme="dark"]` |
| Warna pin *(v2.3)* `--pin-kel`, `--pin-mkl`, `--pin-rest`, `--pin-usual-*` | `ThemeExtension<KlMapColors>` (terang/gelap) | `--pin-*` (peta sebaran PLAN-08) |
| Pin peta *(v2.3)* | Widget pin dirender ke `BitmapDescriptor` sekali per jenis × tema × terpilih (cache), bukan per lapak; ikon Lucide dari `kakilima_core` | SVG sprite yang sama |
| Cluster *(v2.3)* | Paket cluster untuk `google_maps_flutter` (mis. `google_maps_cluster_manager`) atau pengelompokan sederhana berbasis grid piksel di app; ikon cluster dirender seperti pin | — |
| Lembar daftar *(v2.3)* | `DraggableScrollableSheet` dengan `snapSizes` (intip, setengah, penuh) | — |
| Sakelar Tersedia/Habis *(v2.4)* | `KlAvailabilitySwitch` di `kakilima_core`: `Switch` dengan `materialTapTargetSize` diperluas, ukuran jalur 64×36 lewat `Transform.scale`/kustom, label di bawah; `Semantics(toggled:, label:)` | Sakelar W13 portal memakai warna & label sama |
| Tag "Diubah Admin", Utama, Stok *(v2.4)* | `KlAdminTag`, `KlTag` | `.tag`, `.tag.admin` |
| Isian Rupiah *(v2.4)* | `KlMoneyField`: `TextField` + `prefixText: 'Rp'` + `TextInputFormatter` titik ribuan; nilai `int` | Komponen isian harga W13 |
| Foto (Ambil / Galeri) *(v2.4)* | `KlPhotoPicker` (paket `image_picker`) dengan pengecilan sebelum unggah | — |
| Pemilih jadwal *(v2.4)* | `KlDayChips` (`Wrap`/`GridView` 4 kolom `FilterChip`) + `KlTimeGridSheet` (lembar bawah kisi jam & menit) | W14 memakai chip hari & label "lewat tengah malam" yang sama |
| Mode urut *(v2.4)* | `ReorderableListView` + tombol ▲ ▼ per baris | Geser baris di tabel W13 |
| Status pesanan *(v2.5)* | `KlOrderStatus` → `KlStatusTone` (peta 10 status §2.3) dipakai `KlStatusBadge`; label dari `status_label` server | Chip status W16/W17 dengan peta yang sama |
| Hitung mundur *(v2.5)* | `KlCountdown` (ring / teks + bilah) berbasis `deadline − serverOffset`; `Semantics(liveRegion)` tiap menit, tiap 10 dtk saat ≤ 60 dtk | — |
| Layar penuh pesanan *(v2.5)* | `IncomingOrderScreen` (app Pedagang) dibuka dari full-screen intent / notifikasi lokal `kl_pesanan_baru`; `WakelockPlus` + `showWhenLocked` | — |
| Kartu antrian *(v2.5)* | `KlOrderCard` (varian per status dari `next_actions`), `KlBuyerRecord`, `KlMethodLine` | W17 memakai rekam jejak & baris metode yang sama |
| Lembar alasan *(v2.5)* | `KlReasonSheet` (data E16, satu ketukan) + `KlCheckList` (tandai Habis) | — |
| Keranjang *(v2.5)* | `KlQtyStepper`, `KlCartBar`; state keranjang di `shared_preferences` per lapak (satu lapak) | — |
| Toast Batal *(v2.5)* | `KlUndoToast` (5 dtk, `Timer` + `SnackBarAction`) | Pola P7 portal (toast Batalkan) |
| Linimasa *(v2.5)* | `KlOrderTimeline` | Linimasa W17 (tanpa posisi di app) |
| Slot foto laporan *(v2.5)* | `KlPhotoSlots(max: 3)` memakai `KlPhotoPicker` | — |
| Banner blokir / pesan netral *(v2.5)* | `KlBanner.danger` / `KlBanner.neutral` dengan aksi | — |

## 10. Perubahan dari v1

| Aspek | v1 | v2 |
|---|---|---|
| Palet | Gerobak Hangat | **Sama — disetujui pengguna.** Tambah `--hero-top`, `--hero-grad`; `--c-border-strong` digelapkan ke `#8F7766` |
| Header | App bar oranye pekat | Hero gradasi peach + judul besar + ilustrasi |
| Kartu sesi | Latar hijau pekat | Kartu putih + titik hijau berdenyut |
| Radius | 8/12/16/24 | 10/14/20/28/32 |
| Ikon | Bebas | Set Lucide 2px |
| Produk | Ikon umum | Ilustrasi makanan (pengganti foto) |
| Arti warna | — | Tidak berubah |

**Diubah dari referensi karena aturan produk:**
- Bintang & jumlah ulasan → **"95% pesanan selesai · dari 320 pesanan"** (rating & ulasan = rilis 2, USER_REQUIREMENTS §Q9).
- Tombol hati (favorit) di bar bawah → **tombol telepon/WhatsApp** (favorit UR-CARI-06 berprioritas *Could*; chat diganti telepon/WA, §Q8).
- Pilihan warna/ukuran sepatu → **thumbnail menu + chip jumlah porsi + opsi Ambil sendiri / Diantar**.
- Hijau tua & mint referensi → **palet hangat v1** (keputusan pengguna); hanya gaya & tata letak yang diambil.

## 11. Hal yang menunggu keputusan

1. ~~Ilustrasi per kategori atau satu ilustrasi umum?~~ **Diputuskan (R22, T7):** satu ilustrasi gerobak umum di rilis 1.
2. ~~Tombol telepon/WA sebelum ada pesanan?~~ **Diputuskan (R22, T6; KPT-118, KPT-134):** tampil di Detail Lapak, bisa dimatikan pedagang; tamu → "Masuk dulu"; nomor hanya lewat E33; disembunyikan sampai token login ada.
3. ~~"95% pesanan selesai"?~~ **Diputuskan (R22, T5):** tampil setelah ≥ `amn.tampil_penyelesaian_min_pesanan` (10) pesanan, sebelumnya "Pedagang baru".
4. Kartu sesi pedagang putih (v2) atau hijau pekat (v1) — mana yang lebih terbaca di bawah sinar matahari?
5. ~~Label "Berhenti Jualan" vs "Selesai Jualan"?~~ **Diputuskan:** "Mulai Jualan"; "Istirahat" (menjadi "Lanjut" saat istirahat); "Berhenti Jualan" (ringkas: "Berhenti"). Sudah dicatat analyst di USER_REQUIREMENTS v1.2 & BP-03.
6. ~~Keranjang multi-menu perlu layar sendiri?~~ **Diputuskan (v2.5, PLAN-04 AT4-02, KPT-186):** keranjang satu lapak sebagai lembar bawah H40 (maks. 20 jenis, 1–99, ≤ Rp1.000.000), tombol + di tiap baris dagangan H32.
7. ~~Layar penuh pesanan baru boleh ditutup?~~ **Diputuskan (v2.2):** boleh ditutup, dengan keterangan "Pesanan tetap ada di Beranda".
8. ~~Notifikasi pindah tempat: perlu pilihan yang diutamakan?~~ **Diputuskan:** tidak ada; ketiga tombol berbobot sama (semua bergaris netral).
9. ~~Tombol rute di pesanan diantar?~~ **Diputuskan (v2.2):** tombol kecil bergaris "Lihat Rute" ke Google Maps.
   **Juga diputuskan (v2.2):** Istirahat | Berhenti satu baris (Berhenti tidak dipindah), tautan "Batalkan pesanan" kembali di kartu Sedang Disiapkan.
10. *(v2.1)* Hal yang perlu ditetapkan analyst (belum ada di BPMN/requirement): mode Keliling/Mangkal yang bisa diganti selama sesi, nama tempat mangkal, parameter `lokasi.mangkal_radius_m`, batas waktu sebelum pin disembunyikan bila notifikasi pindah tempat tidak dijawab, dan alamat + patokan di data pesanan diantar.
11. ~~*(Web)* Sapaan "Admin" atau nama?~~ **Diputuskan:** nama Admin yang login ("Selamat pagi, Ayu"); pagi 04.00–10.59, siang 11.00–14.59, sore 15.00–17.59, malam 18.00–03.59 (zona Admin).
12. ~~*(Web)* Kolom kanan selalu tampil?~~ **Diputuskan:** hanya di Dashboard.
13. ~~*(Web)* Tiga cincin profil?~~ **Diputuskan:** setuju; cincin yang belum punya data tampil "—".
14. ~~*(Web)* Peta mini?~~ **Diputuskan:** statis + tautan "Buka peta".

### 11.1 Pola yang disepakati untuk PLAN-01 (mockup 20/21/22)

| # | Pola | Keputusan |
|---|---|---|
| P1 | Fitur plan berikutnya | **Disembunyikan**, tidak ditampilkan sebagai item mati "Segera hadir" — berlaku untuk tab bawah App Pedagang (Pesanan, Dagangan), tab Pesanan App Pembeli, dan menu Admin (Pesanan, Laporan Masalah, Laporan). Menu bawah kedua app di PLAN-01: **Beranda, Notifikasi, Akun**. *(v2.4)* PLAN-02 memunculkan **Dagangan** di App Pedagang (Beranda · Dagangan · Notifikasi · Akun) |
| P2 | Ikon aplikasi | App Pedagang ("KAKI LIMA Pedagang") berlatar cokelat kecap `#7C2D12`; App Pembeli berlatar oranye `#C2410C` |
| P3 | Ambil foto (lapak, KTP) | Dua tombol: **Ambil Foto** (utama, kamera) dan **Pilih dari Galeri** (sekunder) |
| P4 | Izin ditolak | Pengguna boleh lanjut; peringatan tetap tampil sebagai banner di Beranda sampai izin diberikan (notifikasi pedagang = banner merah) |
| P5 | Masuk di App Pembeli | Tamu boleh melihat Beranda/peta; lembar "Masuk dulu" muncul saat aksi butuh akun (pesan, notifikasi, akun) |
| P6 | Pilih daerah manual (H15) | Kolom cari kelurahan/daerah (≥ 3 huruf) dengan hasil pencarian, bukan geser pin; di Beranda tampil baris "Sekitar Sukajadi · Ganti" |
| P7 | Persetujuan cepat (Admin) | Satu klik + toast "Batalkan" 5 detik, tanpa dialog; tindakan menolak/menonaktifkan tetap lewat dialog beralasan |
| P8 | Data penting sebelum simpan | Langkah konfirmasi menampilkan ulang nilai dengan huruf besar (mis. nomor HP di W04), bukan isian ganda |
| P9 | Foto data pribadi kosong | Tampilkan kotak "Tidak ada foto KTP", bukan gambar tertutup |

---

## 12. Web Admin *(draf)*

Mockup: [mockup/10-tema-web-dashboard.html](mockup/10-tema-web-dashboard.html) — Dashboard 1440×900, tetap rapi di 1280; sidebar menjadi ikon di bawah 1100px; kolom kanan pindah ke bawah di bawah 960px (tablet).
Gaya tata letak dari referensi web pengguna (dashboard "Octavia"): sidebar kartu melayang, sapaan besar, kartu grafik membulat, daftar baris dengan panah, kolom kanan abu dengan profil + cincin + linimasa. **Palet, ikon, dan ilustrasi sama dengan HP.**

### 12.1 Perbedaan dari HP

| Aspek | HP (pedagang/pembeli) | Web Admin | Alasan |
|---|---|---|---|
| Latar | Krem Nasi `#FFF8F0` | Abu-krem netral `--w-bg #F5F2ED`; kolom kanan `--w-bg-2 #EDE7DF` | Kerja lama di dalam ruangan: lebih tenang, kartu putih tetap menonjol |
| Teks dasar | 18px (pedagang) / 16px (pembeli) | **15/22**; isi tabel 14/20; label sumbu 12–13 | Layar besar, jarak baca dekat, banyak data |
| Judul | hero 32 | sapaan 34/42 (30/38 bila sempit), angka kartu 32/38, judul kartu 18/26 | |
| Ukuran sentuh | ≥48dp, tombol 56–72 | Tombol 44 (kecil 36), tombol bulat ikon 48, baris menu 46 | Penunjuk tetikus; tetap ≥44 agar nyaman di tablet |
| Kepadatan tabel | — | **Nyaman 48px** (bawaan) / **Rapat 40px** (pilihan pengguna); padding sel 14; kepala tabel 40px huruf kapital kecil abu, sudut 12 | |
| Radius | kartu 28, tombol 14–20 | kartu 24, sidebar & hero 28, kolom kanan 32 (sisi kiri), tombol 14 | Sama keluarga, sedikit lebih kecil |
| Bayangan | hangat | sama, lebih tipis (`--shadow-card`), sidebar `--shadow-float` | |
| Ilustrasi | hero, layar kosong | hero dashboard, login, kartu ajakan, keadaan kosong — **tidak** di tabel/halaman kerja padat | Lihat §8 |

### 12.2 Kapan oranye dipakai di web

Hanya untuk: **aksi utama** (satu per area, mis. "Daftarkan Pedagang"), **menu aktif** (`--c-primary-soft` + teks `#9A3412`), **sorotan data** (batang hari ini, garis "Sekarang" di linimasa, titik lonceng), dan kartu ajakan di sidebar (gradasi cokelat kecap → oranye). Selain itu netral: teks cokelat tua, garis `--c-border`, kartu putih. Status selalu memakai warna status §2.3, bukan oranye.

### 12.3 Komponen web

| Komponen | Aturan |
|---|---|
| Sidebar | Kartu putih melayang 248px, sudut 28, jarak 20 dari tepi, `position: sticky`. Logo (kotak oranye + ikon gerobak) + "KAKI LIMA / Portal Admin". Tombol ciutkan bulat 32px menempel di tepi kanan kartu. Menu 46px, ikon 22 + label 16. Badge: **kuning** = antrian (Pedagang: menunggu verifikasi), **merah** = masalah (Laporan Masalah terbuka). Pemisah, lalu Pengaturan Sistem & Keluar. Kartu ajakan gelap bergradasi cokelat kecap → oranye dengan ilustrasi gerobak + tombol putih "Daftarkan". Mode ikon (≤1099px atau diciutkan): lebar 84, badge jadi angka kecil di pojok ikon, kartu ajakan jadi tombol + oranye, label lewat `title`/tooltip |
| Sidebar: perilaku scroll *(wajib)* | **Kartu tetap:** `position: fixed`, `top/bottom: 20px`, tinggi = layar − 40, `overflow: hidden`; konten utama scroll di dokumen biasa dengan kolom kosong selebar sidebar. Kartu dibagi tiga: **(a) kepala** logo + tombol ciutkan (tombol di dalam kepala, rata kanan, tidak pernah terpotong) — diam; **(b) daftar menu** `flex: 1; min-height: 0; overflow-y: auto; overflow-x: hidden` — **satu-satunya bagian yang scroll**, scrollbar tipis 6px berwarna garis di dalam kartu, muncul saat hover (`scrollbar-width: thin` untuk Firefox), `scrollbar-gutter: stable`; **(c) kaki** kartu ajakan — diam. **Tidak boleh ada scroll horizontal**: label panjang dipotong "…" dengan `title`. Tinggi layar < 860px: kartu ajakan diringkas jadi tombol "+ Daftarkan pedagang" tanpa ilustrasi |
| Menu bertingkat | Maksimal **3 level**. Induk berupa tombol dengan chevron (putar 90° saat terbuka, `aria-expanded`); ketuk induk untuk buka/tutup. Level 2: tinggi 40, teks 15, indentasi + garis panduan vertikal 1,5px `--c-border`; level 3: tinggi 36, teks 14, indentasi tambahan. Item aktif di level mana pun = latar oranye lembut. Badge induk disembunyikan saat terbuka karena angkanya tampil di item submenu (mis. "Menunggu verifikasi 6"). Mode ikon: submenu **disembunyikan** (bukan flyout) — mengetuk ikon induk membuka halaman utama menu itu; dipilih karena paling sederhana dan tidak menambah perilaku hover |
| Hero sapaan | Kartu gradasi `--hero-grad`, sudut 28, tinggi ±176–220. Tiga kolom: teks (tanggal · jam, sapaan, ringkasan antrian) \| ilustrasi gerobak 190–236px berdiri di tepi bawah \| tombol bulat Cari & Lonceng (titik oranye). Ilustrasi disembunyikan bila konten < 640px. Kartu angka harus tetap terlihat di layar 900px |
| Kartu angka | 4 kolom (2×2 bila sempit): ikon 40 dalam kotak berwarna lembut, label 14, angka 32/800, perubahan vs kemarin dengan **panah + teks** ("naik 5 dari kemarin"); hijau = baik, merah = buruk, oranye-cokelat = perlu perhatian |
| Daftar "Perlu tindakan" | Baris kartu `--c-surface-2` sudut 20: ikon jenis, judul 16 tebal, keterangan 14 (umur/tanggal), chip status atau tag, panah bulat. Urut paling lama di atas. Tautan "Lihat semua" |
| Tag non-status | Garis tipis + ikon (mis. "Blokir berulang", "Di bawah 70%"). Dipakai untuk penanda yang **bukan** status di STATUS_FLOW, agar tidak tertukar dengan chip status |
| Kolom kanan | Kartu profil (avatar inisial gradasi, nama, peran) + tiga cincin 66px; "Aktivitas hari ini" berupa linimasa jam |

### 12.4 Aturan grafik

1. Tanpa pustaka di mockup; implementasi boleh memakai pustaka grafik asal mengikuti aturan ini.
2. **Batang waktu:** data biasa `--c-primary-soft` bergaris `#F4B183`; satu batang sorotan (hari ini) oranye penuh + pil angka gelap. Setiap batang berlabel angka; sumbu Y 4–5 garis putus-putus berlabel; label X di bawah ("Kam 13" … "Hari ini").
3. **Per status:** batang horizontal, **chip status (teks + titik)** di kiri, angka di kanan, isian = warna titik status (Selesai = hijau pekat). Tidak pernah legenda warna saja.
4. **Cincin:** 66px, garis 7, persen di tengah, label di bawah; warna: hijau (kualitas), oranye (aktivitas), biru (layanan admin).
5. **Linimasa:** blok latar lembut keluarga warna status + garis kiri 4px warna pekat + jam di dalam teks; garis "Sekarang" oranye.
6. **Peta:** pin Keliling = lingkaran oranye + cincin + ikon gerobak; pin Mangkal = pin tetes cokelat kecap + ikon toko (bentuk berbeda, bukan hanya warna). *(v2.3)* Istirahat = bentuk mode + lencana jeda kuning; "Biasanya di sini" = tetes kecil putih bergaris putus-putus; cluster = lingkaran putih berangka (cincin oranye bila ada yang berjualan, putus-putus abu bila tidak). Ukuran, warna terang/gelap, dan aturan lengkap di §6 "Pin peta" & "Cluster"; contoh visual di `mockup/23-plan03-cari-pembeli.html` §0. Legenda dengan jumlah (di web). Pin ini acuan bersama HP dan portal (PLAN-08).
7. Setiap grafik punya teks alternatif (`role="img"` + `aria-label` berisi angka) dan ringkasan angka di kaki kartu.

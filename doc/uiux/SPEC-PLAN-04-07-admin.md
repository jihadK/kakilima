# Spesifikasi layar — PLAN-04 Pesanan & PLAN-07 Anti fiktif (Portal Admin)

| | |
|---|---|
| Versi | 1.0 · 2027-01-02 |
| Pemilik | kl-uiux-expert |
| Rencana | [PLAN-04-pesanan.md](../project-plan/PLAN-04-pesanan.md) §6 (portal), §3.8 (rekam jejak, penyelesaian), §3.9 (riwayat status, kode, zona), §5.1 (data) · [PLAN-07-anti-fiktif.md](../project-plan/PLAN-07-anti-fiktif.md) §6 (portal), §3.2–3.7 (AT7-01..64), §5 (data), §8 (notifikasi) |
| Keputusan | KPT-174..206, terutama KPT-184 (W16/W17 hanya lihat), KPT-177 (penyebut penyelesaian), KPT-187 (retensi 90 hari), KPT-191 (tanda dipakai sekali), KPT-192 (blokir ke-2 ditinjau), KPT-198 (siapa diberi tahu), KPT-199 (blokir langsung dari W07), KPT-200 (target 2×24 jam), KPT-201 (tinjauan pedagang manual), KPT-202 (peringatan), KPT-205 (retensi 1 tahun) |
| Mockup | [mockup/28-plan04-07-admin.html](mockup/28-plan04-07-admin.html) — lebar 1440, tombol "Tablet 1024" di bar review (sidebar mode ikon, sama dengan `@media (max-width:1099px)` di `AdminLayout.tsx`) |
| Titik awal | mockup 22 (W02, W05, W07) dan 25 (W05 tab lapak, pola dialog), serta komponen portal yang sudah dibangun: `AdminLayout` (menu dan `badge-count`), `WhatsAppButton` (tautan `wa.me` + POST audit), `ReasonDialog`, `Modal`, `Pagination`, `EmptyState`, `When` (waktu + zona), `HistoryTimeline`, `lapak/PointMap` |
| Design system | [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) §2.3 (badge status) dan §12 (web). Tidak diubah. Usulan token ada di bagian akhir dokumen ini |
| Pasangan app | SPEC-PLAN-04-pesanan.md dan SPEC-PLAN-07-anti-fiktif.md (ditulis terpisah). Label status dan label keadaan tanda wajib sama persis |

**Paket:** 04a = W16, W17, W02 (kartu pesanan), W05 (Penyelesaian + 10 pesanan), W07 (rekam jejak + 10 pesanan). PLAN-07 = W20–W23, W02 (kartu laporan/blokir/tinjau), W05/W07/W17 (tambahan). Seluruhnya bisa dibangun sebelum token login karena memakai sesi cookie Admin dan data seeder DU7 / `laporan:simulasi` (PLAN-07 §0.3).

**Waktu contoh di mockup:** W02, W16, W17 = Sabtu 2 Jan 2027 sekitar 14.30 WIB. W20–W23, W07 = Minggu 3 Jan 2027 sekitar 14.20 WIB (sehari setelah pesanan KL-7F3K2A ditandai tidak datang dan disanggah).

## Prinsip yang dipakai

1. **Admin hanya melihat pesanan** (KPT-184). Di W16/W17 tidak ada tombol, menu, atau pintasan yang mengubah status pesanan. Aksi Admin hanya WhatsApp (tercatat audit) dan tautan ke laporan.
2. **Keputusan berdasarkan bukti.** W21 menempatkan bukti di kiri (posisi, jarak otomatis, linimasa pesanan digabung dengan event sesi, rekam jejak kedua pihak) dan keputusan di kanan. Setiap pilihan keputusan disertai kalimat efek dengan angka nyata ("92% → 90%").
3. **Satu keputusan, final, dengan konfirmasi.** Dialog konfirmasi menyebut siapa yang diberi tahu dan siapa yang tidak (KPT-198).
4. **Label sama dengan app.** Label dan warna status pesanan serta status laporan mengikuti STATUS_FLOW §6 / DESIGN_SYSTEM §2.3. Keadaan tanda tidak datang memakai label PLAN-07 §4.2. Penanda yang bukan status memakai **tag** (garis tipis), bukan chip.
5. **Privasi.** Nomor HP disamarkan di daftar. Nomor lengkap, alamat, dan posisi hanya tampil di detail yang pembukaannya dicatat audit. Foto laporan memakai URL bertanda tangan.
6. **Waktu** selalu berlabel zona (`14.22 WIB`). Pesanan memakai zona lapak, blokir pembeli memakai zona Admin. Rupiah ditulis `Rp36.000`, jarak `1,2 km` / `420 m`.
7. Tombol minimal 44 px (kecil 36 px), radio 44 px. Warna tidak pernah menjadi satu-satunya penanda: selalu ada teks atau angka.

---

## Ringkasan layar & rute

| # | Layar | Rute (Inertia, `GET`) | Paket | Referensi |
|---|---|---|---|---|
| W02 *(diubah)* | Dashboard | `/admin` | 04a + 07 | P04 §6, P07 §6, AT7-41 |
| W16 | Daftar pesanan | `/admin/orders?date=&status=&seller=&phone=&code=&page=` | 04a | P04 §6, KPT-184 |
| W17 | Detail pesanan | `/admin/orders/{order}` | 04a + 07 | P04 §6, AT4-70, AT7-01, KPT-187 |
| W20 | Antrian laporan | `/admin/reports?tab=open\|done&type=&seller=&handler=all\|none\|me&page=` | 07 | AT7-40..42, KPT-200 |
| W21 | Detail laporan | `/admin/reports/{report}` | 07 | AT7-43..49, STATUS_FLOW §5 |
| W22 | Pembeli diblokir | `/admin/buyer-blocks?tab=review\|active\|history&q=&ended=&page=` | 07 | AT7-09..13, KPT-192 |
| W23 | Pedagang perlu ditinjau | `/admin/reports/sellers` | 07 | AT7-50..53, KPT-201 |
| W05 *(diubah)* | Detail pedagang, tab Ringkasan | `/admin/sellers/{seller}` | 04a + 07 | P04 §6, P07 §6 |
| W07 *(diubah)* | Detail pengguna | `/admin/users/{user}` | 04a + 07 | AT7-13/14/26, KPT-199 |

Semua halaman memakai sesi cookie Admin dan boleh dibuka **ADMIN** maupun **SUPER_ADMIN**. Halaman yang memuat data pribadi mencatat pembukaannya ke `tbh_audit_logs`: W17 sebagai `order.view` dan W21 sebagai `report.view`. W16, W20, W22, dan W23 tidak dicatat karena nomor HP di sana sudah disamarkan.

### Menu (AdminLayout)

| Urutan | Menu | Ikon | Badge | Aktif untuk |
|---|---|---|---|---|
| setelah Verifikasi | **Pesanan** | struk (`receipt`) | — | `/admin/orders*` |
| | **Laporan** | bendera (`flag`) | kuning, jumlah laporan **DIBUKA** (belum ada penangan) | `/admin/reports*` (termasuk W23) |
| | **Pembeli diblokir** | lingkaran coret (`ban`) | kuning, jumlah blokir `needs_review` yang belum ditinjau *(usulan, Pertanyaan #8)* | `/admin/buyer-blocks*` |

Di mode ikon (≤ 1099 px) badge pindah ke pojok kanan atas ikon, sama dengan Verifikasi. `aria-label` badge: "{n} laporan belum ditangani" dan "{n} perlu ditinjau". Ikon yang perlu ditambahkan ke `Icon.tsx` bila belum ada: `receipt`, `flag`, `ban`, `hand`, `megaphone`, `clip`, `motor`, `bag`, `home`, `unlock`, `box-x` (path ada di mockup).

### Aksi tulis (usulan untuk kl-web; handler resource/sub-resource sesuai `AGENTS.md`)

| Aksi | Metode & path | Body | Audit | Notifikasi |
|---|---|---|---|---|
| WhatsApp dari pesanan | `POST /admin/orders/{order}/whatsapp` | `{ party: "buyer"\|"seller" }` | `order.contact` | — |
| WhatsApp dari laporan | `POST /admin/reports/{report}/whatsapp` | `{ party: "reporter"\|"reported" }` | `report.contact` | — |
| WhatsApp dari W22/W23 | `POST /admin/users/{user}/whatsapp` · `POST /admin/sellers/{seller}/whatsapp` (sudah ada) | — | `user.contact` / yang ada | — |
| Saya tangani / ambil alih | `PUT /admin/reports/{report}/handler` | `{ take_over: bool }` | `report.handle` / `report.take_over` | — |
| Putuskan laporan | `POST /admin/reports/{report}/decision` | lihat W21 §Isian | `report.decide` (+ `block.create` / `warning.create` / `seller.deactivate` bila ada) | `LAPORAN_SELESAI` ke pelapor + notifikasi tindakan ke terlapor (AT7-49) |
| Buka foto laporan | `GET /admin/reports/{report}/photos/{photo}` → 302 ke URL bertanda tangan (10 menit) | — | `report.photo_view` | — |
| Blokir pembeli (W07) | `POST /admin/users/{user}/buyer-blocks` | `{ reason_code, duration: "7"\|"30"\|"open", note }` | `block.create` | `PEMBELI_DIBLOKIR` |
| Tinjau blokir ke-2+ | `PUT /admin/buyer-blocks/{block}/review` | `{ outcome: "SETUJU"\|"PERPANJANG", duration?: "30"\|"open", note? }` | `block.review` | `PEMBELI_DIBLOKIR` (hanya Perpanjang, berisi tanggal baru) |
| Buka blokir | `DELETE /admin/buyer-blocks/{block}` | `{ reason_code, note? }` | `block.lift` | `BLOKIR_DIBUKA` |
| Peringatan pedagang (W23) | `POST /admin/reports/sellers/{review}/warning` | `{ message, note? }` | `warning.create` + `seller_review.resolve` | `PERINGATAN_ADMIN` (MERCHANT) |
| Tandai sudah ditinjau (W23) | `POST /admin/reports/sellers/{review}/resolution` | `{ note }` | `seller_review.resolve` | — |
| Nonaktifkan dari W23 | Dialog V6 yang sudah ada di W05 (`?review={id}`). Bila berhasil, tinjauan ditutup dengan hasil `NONAKTIF` | — | yang ada + `seller_review.resolve` | `PEDAGANG_DINONAKTIFKAN` |

Polanya mengikuti `WhatsAppButton.tsx`: tautan `wa.me` dibuka di tab baru, dan `onClick` mengirim POST audit dengan `preserveState`. Pesan awal: "Halo, saya Admin KAKI LIMA soal pesanan {kode}." atau "… soal laporan {kode}.".

Error validasi dikembalikan sebagai error Inertia per field (setara 422). Bentrok dikirim sebagai flash toast/banner lalu halaman dimuat ulang (setara 409). Teks pesan ada di §Pesan error.

---

## Komponen bersama baru

| Komponen | Aturan |
|---|---|
| **`<OrderStatusChip>`** | Memetakan 10 status pesanan ke label dan warna STATUS_FLOW §6: Menunggu Konfirmasi (kuning) · Sedang Disiapkan (biru) · Siap Diambil dan Sedang Diantar (hijau muda, kelas `chip hm`) · Selesai (hijau pekat) · Ditolak dan Tidak Datang (merah) · Dibatalkan dan Tidak Direspons (abu-abu) · Terjadwal (ungu, PLAN-05). Komponen ini memperluas `statusColors` di `lib/format.ts` dengan `biru`, `hm`, `ungu`, `abu`. Kelas CSS `chip biru/hm/ungu/abu` perlu ditambah di CSS portal |
| **`<ReportStatusChip>`** | DIBUKA "Laporan Dikirim" kuning · DITANGANI "Sedang Ditinjau" biru · SELESAI_DITANGANI "Selesai Ditinjau" hijau (STATUS_FLOW §6, lihat Pertanyaan #3) |
| **`<NoShowTag>`** | Keadaan tanda (atribut, bukan status, KPT-206), label PLAN-07 §4.2: MASA_SANGGAH "Bisa dilaporkan sampai {jam}" kuning · DISANGGAH "Sedang ditinjau" biru · BERLAKU "Tercatat tidak datang" merah · DIHAPUS "Catatan dihapus" abu-abu. Tampil sebagai **tag** di samping chip Tidak Datang pada daftar, dan sebagai chip di kartu "Tanda tidak datang" W17 |
| **`<HowTag>`** | Ikon tas + "Ambil sendiri · {jarak}" atau ikon motor + "Diantar · {jarak}". Jarak: `< 1000` → "{n} m", selain itu "{x,y} km" |
| **`<ReportTypeLabel>`** | Ikon berlatar 30 px + label Admin (§Label). Warna ikon menandai **pihak terlapor**: kuning = sanggah, cokelat = pedagang, biru = pembeli |
| **`<AgeCell>`** | Umur laporan sejak `created_at`: "{n} jam" (< 24 jam) atau "{d} hari {h} jam", dengan baris kecil "dikirim {tgl} · {jam}". Teks biasa < 36 jam, **kuning** 36–48 jam, **merah** > 48 jam + tag merah pekat "Lewat 48 jam" (KPT-200). Nilai 36/48 dari konfigurasi teknis (PLAN-07 §3.8 "target penanganan 48 jam") |
| **`<OrderTimeline>`** | Linimasa vertikal dari `tbh_order_status_histories`. Tiap butir: jam (zona lapak), penanda pelaku (Pembeli ungu / Pedagang cokelat / Sistem abu / Admin biru, pola penanda pelaku PLAN-02), nama aksi, chip status tujuan, lalu baris posisi ("{n} m dari titik antar · akurasi {a} m") dengan lingkaran bernomor yang sama dengan peta, dan alasan (label grup `PESANAN_TOLAK` / `PESANAN_BATAL`). Di W21 event sesi (`tbh_selling_session_events`) disisipkan sebagai butir abu berlabel "Sesi". Pesanan aktif diberi butir oranye "Sekarang" |
| **`<EvidenceMap>`** | Memakai `lapak/PointMap` (W04/W14). Lapisan: pin **titik antar** (rumah, biru, usulan `--pin-antar`), pin lapak saat dipesan (bentuk keliling/mangkal DESIGN_SYSTEM §12.4), lingkaran bernomor posisi pedagang tiap transisi (`--pin-posisi`; hijau untuk Selesai, merah untuk Tidak Datang/Tidak Ditemui), garis putus-putus rute kasar antar-posisi, dan garis merah + label jarak dari posisi O16 ke titik antar. Legenda teks selalu ada. Pesanan Ambil sendiri: tanpa pin rumah, jarak O16 dihitung ke lapak/tempat mangkal |
| **`<DistanceCallout>`** | Kotak di bawah peta: angka besar + kalimat otomatis "Pedagang menekan {aksi} {jarak} dari {titik antar \| lapak}", lalu akurasi dan selisih waktu. Garis merah untuk O16, hijau untuk O15. Bila posisi tidak dikirim HP: "Posisi tidak terkirim (izin lokasi mati)" abu-abu |
| **`<RecordStats>`** | Kotak angka 2×2 / 4 kolom (`kv`) untuk rekam jejak. Angka tanda berlaku ≥ 1 ditulis merah, lapak yang memblokir ≥ 1 kuning |
| **`<DecisionPanel>`** | Panel kanan W21, `position: sticky`. Di ≤ 960 px panel turun ke bawah bukti dan tidak lagi sticky |
| **`<ReviewCard>`** | Kartu bergaris kiri 6 px (kuning = menunggu tinjauan blokir, merah = penyelesaian rendah) dengan kepala (pihak + tag), grid 3 kolom info, dan kaki aksi. Dipakai W22 "Perlu ditinjau" dan W23 |

---

## W02 Dashboard *(diubah)*

**Tujuan:** Admin langsung tahu apakah ada pesanan macet dan laporan yang mendekati batas waktu, tanpa push atau email (K-10).

**Data:** lima kartu baru (garis hijau "baru" selama satu rilis, pola PLAN-02), ditambah dua kartu di baris bawah.

| Kartu | Nilai | Baris kecil | Klik |
|---|---|---|---|
| Pesanan hari ini | jumlah pesanan dibuat hari ini (zona lapak) | "{s} selesai · {b} sedang berjalan" | W16 `?date=today` |
| Menunggu konfirmasi sekarang | jumlah MENUNGGU_KONFIRMASI | "Paling lama {n} menit lagi tidak direspons" | W16 `?status=MENUNGGU_KONFIRMASI` |
| Laporan terbuka | DIBUKA + DITANGANI | "{x} lewat 48 jam · {y} sanggahan" (merah bila x > 0) | W20 |
| Pembeli diblokir aktif | blokir aktif | "{o} otomatis · {a} oleh Admin" | W22 `?tab=active` |
| Perlu ditinjau | blokir ke-2+ belum ditinjau + tinjauan pedagang terbuka | "{b} blokir berulang · {p} pedagang penyelesaian rendah" | W22 `?tab=review` |

- **Pesanan hari ini per status:** batang horizontal dengan chip status di kiri dan angka di kanan (DESIGN_SYSTEM §12 butir 3). Klik baris membuka W16 dengan saringan status itu. Status yang jumlahnya 0 disembunyikan.
- **Perlu perhatian Admin:** maksimal 5 butir, urut berikut: laporan lewat 48 jam → sanggahan → blokir ke-2 → pedagang rendah. Tiap butir berupa tag + tautan.

**Keadaan:** ada data · nol ("Belum ada pesanan hari ini", kartu tetap tampil dengan angka 0).

---

## W16 Daftar pesanan

**Tujuan:** menemukan satu pesanan dengan cepat saat pedagang atau pembeli menghubungi Admin lewat telepon/WA ("kode KL-…", "nomor saya 0857…"), dan memantau pesanan hari ini. **Hanya lihat.**

**Saringan** (semua di query string agar tautan dari W02/W05/W07 langsung terfilter):

| Isian | Kontrol | Nilai awal | Aturan |
|---|---|---|---|
| Tanggal `date` | segmen **Hari ini · Kemarin · 7 hari · Pilih tanggal** (kalender satu tanggal atau rentang maksimal 31 hari) | Hari ini | Hari dihitung **per zona lapak** (AT4-71, Pertanyaan #2) |
| Status `status` | pilihan: Semua status · **Sedang berjalan** (MENUNGGU_KONFIRMASI, DIPROSES, SIAP_DIAMBIL, SEDANG_DIANTAR) · 9 status LANGSUNG satu per satu | Semua | Label STATUS_FLOW §6 |
| Lapak `seller` | combobox cari nama usaha (minimal 2 huruf, debounce 300 ms) | — | Dari W05 terisi `seller={id}` |
| Nomor HP pembeli `phone` | teks `inputmode=tel` | — | Dinormalkan (spasi, strip, `+62`, `62` → `08`). Harus 10–13 angka. Dicocokkan penuh |
| Kode `code` | teks | — | Tanpa beda huruf besar/kecil, `KL-` boleh tidak ditulis. Dicocokkan penuh. Saringan tanggal **tetap berlaku** (Pertanyaan #12) |

**Kolom tabel:** Kode (tautan, huruf monospace) · Waktu (jam + zona lapak; tanggal ditambahkan bila rentang > 1 hari) · Lapak (nama + mode di baris kecil) · Pembeli (nama + nomor **disamarkan** `0857-****-3344`) · Cara terima (`<HowTag>`) · Total (`grand_total`, rata kanan) · Status (`<OrderStatusChip>` + tag pendamping).

**Tag pendamping** (bukan status): alasan tolak ("Barangnya habis") · "oleh pembeli" / "oleh pedagang" untuk Dibatalkan · "sisa {n} mnt" kuning untuk Menunggu Konfirmasi · `<NoShowTag>` untuk Tidak Datang · "{n} laporan" untuk pesanan yang punya laporan.

**Aturan:**
- Urutan: terbaru dulu (`created_at desc`). 50 per halaman (`Pagination` yang ada). Tanpa ekspor (rilis 2).
- Seluruh baris bisa diklik → W17. Kode juga berupa tautan agar bisa dipakai dengan keyboard.
- Hanya `order_type = LANGSUNG` di rilis ini. Saat PLAN-05/06 aktif, kolom Jenis ditambahkan.
- Tidak ada pembaruan otomatis. Angka "sisa {n} mnt" dihitung saat halaman dimuat.

**Keadaan:** memuat (kerangka 3 baris, `aria-busy`) · ada data · cari nomor HP (hitungan "{nama} · {n} pesanan") · belum ada pesanan hari ini (kosong + tombol "Lihat 7 hari terakhir") · saringan tanpa hasil ("Pesanan {kode} tidak ditemukan" + Hapus saringan) · isian saringan salah (pesan di bawah toolbar, daftar tidak berubah) · gagal memuat (banner merah + Coba lagi, saringan tetap). Offline di portal = gagal memuat.

**Navigasi:** masuk dari menu Pesanan, kartu W02, W05/W07 "Semua pesanan →". Keluar ke W17.

---

## W17 Detail pesanan

**Tujuan:** melihat seluruh isi dan jejak satu pesanan sebagai bukti, lalu menghubungi pihak terkait. **Hanya lihat** (KPT-184).

**Kepala:** kode (judul) + chip status besar + tag cara terima + tag "Bayar di tempat" · "Dipesan {hari tgl} · {jam zona}" · tautan lapak (W05) · tautan pembeli (W07) · tombol **WhatsApp pembeli** dan **WhatsApp pedagang** (`WhatsAppButton`, `btn-outline`).

**Kolom kiri:**

| Kartu | Isi |
|---|---|
| Isi pesanan | baris "{qty}×  {nama} · {satuan} · {harga satuan}" dengan subtotal baris · Jumlah barang · Ongkir · **Total · bayar di tempat**. Semuanya salinan saat dipesan (AT4-04). Catatan pembeli (≤ 200) dalam kotak abu-abu |
| Titik antar & posisi (hanya Antar; untuk Ambil judulnya "Lokasi & posisi") | Alamat + patokan · Catatan antar · Jarak saat dipesan + ongkir · `<EvidenceMap>` + legenda · `<DistanceCallout>` untuk O15/O16 · tautan "Buka di Google Maps ↗" (`mapsLink`) |
| Riwayat status | `<OrderTimeline>` zona lapak. Sanggahan tampil sebagai butir abu "Menyanggah · laporan {kode}", **bukan** perubahan status |

**Kolom kanan:** kartu **Pembeli** (nama, nomor lengkap, rekam jejak **saat memesan** = `buyer_record` salinan yang dilihat pedagang, lalu baris "Sekarang: …" + tautan W07) · kartu **Pedagang** (lapak, pemilik, nomor, penyelesaian sekarang, sesi saat dipesan) · kartu **Tanda tidak datang** (hanya GAGAL, PLAN-07) · kartu **Laporan atas pesanan ini** (kode, jenis, status → W21; bila belum ada: "Belum ada laporan. Pembeli bisa melapor sampai {batas}.") · kartu **Pesanan terkait** ("Pengganti dari {kode} (ditolak: {alasan})" / "Diganti oleh {kode}") · catatan kecil "Pembukaan halaman ini dan setiap klik WhatsApp dicatat di jejak audit."

**Aturan:**
- Semua waktu memakai zona lapak berlabel. Bila pembeli dan lapak berbeda zona, baris pembeli tidak diberi keterangan tambahan (Admin membaca zona lapak saja).
- **Pesanan aktif:** banner info "Pesanan masih berjalan. Admin hanya bisa melihat …" + tautan "muat ulang". Tanpa polling. Posisi langsung kurir (04b) **tidak** ditampilkan (Pertanyaan #14).
- **Lewat 90 hari** (KPT-187): banner abu "Data pribadi sudah diringkas"; alamat ditampilkan sebagai kelurahan saja; catatan antar "—"; peta diganti kotak "Peta tidak tersedia — titik antar dan posisi sudah dihapus (90 hari)"; baris posisi di linimasa menjadi "Posisi dihapus (90 hari)". Bila pesanan punya laporan terbuka, data tidak diringkas (AT7-34), jadi keadaan ini tidak muncul.
- Kartu **Tanda tidak datang**: MASA_SANGGAH → chip kuning "Bisa dilaporkan sampai {jam} {hari}" + "Bila pembeli tidak menyanggah, tanda berlaku {waktu} dan ikut dihitung (ambang blokir: {n} dalam {d} hari)". DISANGGAH → chip biru "Sedang ditinjau" + "Tidak dihitung untuk blokir sampai Admin memutuskan" + banner kuning di kepala dengan tombol **Buka laporan**. BERLAKU → chip merah + "Terpakai untuk blokir {tgl}" bila `consumed_by_block_id`. DIHAPUS → chip abu + "Dihapus {Admin} lewat {kode laporan}; dihitung sebagai kegagalan pedagang". Selalu ditambah kalimat AT4-63: "Kegagalan ini tidak menurunkan penyelesaian pedagang kecuali tandanya dihapus Admin".

**Keadaan:** Sedang Diantar (aktif) · Selesai · Tidak Datang disanggah · Tidak Datang masa sanggah · lewat 90 hari · tidak ditemukan (404 → kartu kosong "Pesanan tidak ditemukan" + Kembali ke daftar) · memuat (kerangka kartu) · izin lokasi ditolak di HP pedagang (posisi null → `<DistanceCallout>` abu "Posisi tidak terkirim", pin bernomor untuk transisi itu tidak digambar).

**Navigasi:** masuk dari W16, W05/W07 (10 pesanan terakhir), W20/W21/W22 (tautan kode). Keluar ke W05, W07, W21, pesanan terkait, `wa.me` (tab baru).

---

## W20 Antrian laporan

**Tujuan:** menangani laporan sesuai urutan yang adil dan dalam target 2 × 24 jam (KPT-200).

**Tab bersama** (komponen `SellerTabs`-style, satu baris): **Terbuka {n}** · **Selesai** · **Pedagang perlu ditinjau {n}** (→ W23, rute sendiri).

**Saringan:** Jenis (Semua + 5 jenis) · Lapak (combobox) · segmen Penangan **Semua · Belum ditangani {n} · Saya tangani {n}** (hanya di tab Terbuka). Hitungan di kanan: "{n} terbuka · {x} lewat 48 jam".

**Kolom tab Terbuka:** Kode · Jenis (`<ReportTypeLabel>`) · Pelapor → terlapor (nama + peran di baris kecil) · Pesanan (kode → W17) · Umur (`<AgeCell>`) · Status (`<ReportStatusChip>`) · Penangan ("Anda" tebal / nama Admin / "—").

**Kolom tab Selesai:** Kode · Jenis · Pelapor → terlapor · Keputusan (label §Label, ditambah lama blokir bila ada) · Diputuskan (Admin + waktu) · Lama tangani (merah bila > 48 jam) · Status. Rentang 30 hari terakhir dengan pemilih tanggal seperti W16; 50 per halaman.

**Aturan:**
- Urutan tetap (AT7-42) dan tidak bisa diubah pengguna: semua `SANGGAH_TIDAK_DATANG` dulu (baris berlatar `--row-prio-bg` dengan garis kiri kuning), terlama dulu; lalu jenis lain, terlama dulu.
- Badge menu = jumlah DIBUKA. Angka di tab = DIBUKA + DITANGANI.
- Seluruh baris bisa diklik → W21.

**Keadaan:** terbuka · saringan aktif (hitungan + Hapus saringan) · tab Selesai · kosong ("Tidak ada laporan terbuka" + "Lihat yang selesai") · saringan tanpa hasil ("Tidak ada laporan {jenis} yang terbuka") · memuat · gagal memuat (sama dengan W16).

---

## W21 Detail laporan

**Tujuan:** memeriksa bukti lalu menyimpan **satu** keputusan yang sah untuk jenis laporan itu.

**Kepala:** kode + `<ReportTypeLabel>` + `<ReportStatusChip>` besar · "Dari {pelapor} ({peran}) tentang {terlapor} · pesanan {kode} · dikirim {tgl jam zona}". Tautan pihak mengarah ke W07 (pembeli) atau W05 (pedagang).

**Kolom kiri (bukti):**
1. **Keterangan pelapor** (kutipan) + alasan cepat (`LAPOR_PEMBELI`) sebagai tag untuk `PEMBELI_ISENG`. Catatan kecil: "Terlapor tidak melihat isi & foto ini".
2. **Foto** (0–3, 120×96, klik → pratinjau besar dalam `Modal`, panah kiri/kanan, Esc). URL bertanda tangan 10 menit. Bila kedaluwarsa, tampil teks "Tautan foto sudah kedaluwarsa. Muat ulang halaman."
3. **Bukti otomatis** dari salinan `evidence` (AT7-33), bukan data hidup: `<EvidenceMap>` + `<DistanceCallout>` + `<OrderTimeline>` dengan event sesi. Kalimat tambahan "posisi pembeli tidak dicatat aplikasi" agar Admin tidak mencarinya. Tautan "Detail pesanan →".
4. **Rekam jejak kedua pihak** (`<RecordStats>`). Pembeli: pesanan selesai (semua), tanda berlaku 30 hari, blokir (semua), peringatan, laporan dibuat/diterima, jumlah lapak yang memblokir. Pedagang: penyelesaian (persen + penyebut), berapa kali menandai tidak datang 30 hari, tanda yang dihapus Admin, laporan lain diterima, peringatan, jumlah pembeli yang ia blokir.
5. **Laporan lain antara dua pihak ini** (kode, jenis, keputusan) atau "Tidak ada".

**Panel kanan:**
1. **Target waktu:** "{umur} · sisa {n} jam" + batang (kuning, merah bila lewat). Bila lewat: "Lewat {n} jam dari target".
2. **Penangan:**
   - DIBUKA: "Belum ada yang menangani" + tombol **Saya Tangani** (outline). Tombol ini tidak wajib; form keputusan tetap aktif.
   - DITANGANI oleh saya: "Anda menangani sejak {jam}".
   - DITANGANI oleh Admin lain: latar biru "Ditangani {nama} sejak {jam} · {n} menit lalu" + tombol **Ambil alih**. Form keputusan **terkunci** (redup, tidak bisa diklik) sampai Ambil alih (Pertanyaan #4). Dialog ambil alih: "Ambil alih dari {nama}?" / "… Sebaiknya kabari dulu lewat grup Admin." [Batal] [Ambil Alih].
3. **WA pelapor** · **WA terlapor** (audit `report.contact`).
4. **Keputusan** (hanya saat belum SELESAI_DITANGANI):

| Isian | Wajib | Aturan |
|---|---|---|
| Keputusan `decision` | Ya | Radio besar. Hanya pilihan sah untuk jenisnya (tabel di bawah). Setiap pilihan punya kalimat efek dengan angka nyata |
| Isi peringatan `warning_text` | Ya bila `PERINGATAN_*` | ≤ 300, penghitung huruf. Teks awal dari template, boleh diubah. Dikirim ke app sesuai peran |
| Lama blokir `block_duration` | Ya bila `BLOKIR_PEMBELI` | Segmen **7 hari · 30 hari · Sampai dibuka** (awal 7 hari); di bawahnya "Sampai {tgl jam zona Admin}" |
| Alasan blokir `block_reason` | Ya bila `BLOKIR_PEMBELI` | Grup `BLOKIR_PEMBELI`; awal "Pesanan iseng" untuk `PEMBELI_ISENG`. Petunjuk: "Alasan tampil ke {nama}: …" |
| Catatan internal `note` | Ya | 1–500 huruf, hanya Admin |
| Pesan untuk pelapor `message_to_reporter` | Ya (terisi otomatis) | 1–300 huruf. Template mengikuti keputusan; berganti otomatis saat keputusan diganti **kecuali** Admin sudah mengubah teksnya (lalu muncul tautan "Pakai template") |

| Jenis (label Admin) | Pilihan (label) | Kalimat efek |
|---|---|---|
| Sanggah tidak datang | **Hapus tanda** · **Tetapkan tanda** | Hapus: "Pembeli benar. Tanda tidak dihitung; kegagalan dihitung ke penyelesaian pedagang ({a}% → {b}%). Pedagang tidak diberi tahu." Bila blokir aktif karena tanda ini, ditambah: "Blokir {nama} dibuka otomatis." · Tetapkan: "Pedagang benar. Tanda berlaku sekarang; {nama} punya {m} tanda dalam 30 hari." Bila ambang tercapai: "**{nama} akan diblokir {d} hari**" (merah) |
| Pedagang tidak datang | **Beri peringatan** · **Nonaktifkan lapak** · **Tidak ada tindakan** | Nonaktifkan: "Lapak hilang dari peta, sesi jualan dihentikan. Alasan: Banyak laporan dari pembeli." Nonaktif dikunci bila lapak sudah nonaktif ("Lapak sudah nonaktif") |
| Dibatalkan sepihak | **Beri peringatan** · **Tidak ada tindakan** | "Penyelesaian tidak berubah (pembatalan sudah dihitung)" (AT7-46) |
| Barang tidak sesuai | **Beri peringatan** · **Tidak ada tindakan** | sama |
| Pembeli iseng | **Beri peringatan** · **Blokir memesan** · **Tidak ada tindakan** | Blokir: "Ke semua pedagang. Tetap bisa melihat peta & katalog." Bila sudah diblokir: "{nama} sedang diblokir sampai {tgl}; yang berlaku adalah yang berakhir paling akhir" |

5. Tombol **Simpan Keputusan** (primer, selebar panel) → validasi di klien → **dialog konfirmasi**: judul berupa kalimat keputusan ("Hapus tanda tidak datang untuk Rina?"), "Keputusan ini final dan tidak bisa diubah dari laporan.", lalu daftar efek (apa yang berubah, siapa diberi tahu, siapa **tidak** diberi tahu). Tombol [Periksa Lagi] [Ya, {aksi}] (aksi merah untuk Nonaktifkan/Blokir). Setelah berhasil: toast "Keputusan disimpan. {pelapor} sudah diberi tahu." lalu halaman tampil dalam keadaan Selesai.

**Hasil (SELESAI_DITANGANI):** kartu baca-saja berisi Keputusan · Oleh (Admin + waktu + "Ditangani {umur} sejak dikirim") · Catatan internal · Pesan ke pelapor · Isi peringatan / lama blokir · Efek. Ditambah kalimat "Keputusan final. Bila keliru: buka blokir di Pembeli diblokir atau aktifkan pedagang di W05." (AT7-48).

**Keadaan:** dibuka · saya tangani · ditangani Admin lain (terkunci) · dialog ambil alih · isian kurang (radio bergaris merah + "Pilih satu keputusan."; catatan "Tulis catatan internal …") · konfirmasi · sudah diputuskan Admin lain (409, banner merah di kepala + muat ulang) · selesai · jenis Pembeli iseng (blokir) · tidak ditemukan (404) · foto kedaluwarsa · memuat.

---

## W22 Pembeli diblokir

**Tujuan:** meninjau blokir kedua dan seterusnya (KPT-192), melihat siapa yang sedang diblokir, dan membuka blokir bila perlu.

**Kepala:** judul + keterangan "Blokir memesan ke semua pedagang · pembeli tetap bisa melihat peta & katalog · waktu {zona Admin}" + tombol sekunder **Blokir pembeli lain…** (→ W07 daftar Pengguna; blokir selalu dimulai dari halaman orangnya agar rekam jejak terlihat dulu).

**Tab:** **Perlu ditinjau {n}** (awal bila n > 0, selain itu Aktif) · **Aktif {n}** · **Riwayat**.

**Perlu ditinjau:** banner info penjelasan, lalu satu `<ReviewCard>` per blokir: pembeli (nama → W07, nomor lengkap karena Admin akan menghubungi) + tag "Blokir ke-{k}" + tag sumber · **Blokir sekarang** (mulai, sampai + sisa, alasan) · **Tanda pemicu** (kode → W17, lapak, tanggal) · **Riwayat blokir** (semua blokir sebelumnya + cara berakhir) + ringkas peringatan/laporan/lapak yang memblokir. Aksi:
- **Setuju** (hijau, tanpa dialog): menandai ditinjau, blokir tidak berubah, toast "Blokir {nama} disetujui." Tanpa notifikasi ke pembeli.
- **Perpanjang…** → dialog: radio **30 hari** / **Sampai dibuka Admin**, dengan tanggal hasil dihitung dari **awal blokir ini** (Pertanyaan #13); catatan internal wajib; fakta "{nama} menerima notifikasi … dengan tanggal baru".
- **Buka blokir…** → dialog Buka blokir (di bawah).
- **WhatsApp** (kanan).

**Aktif:** tabel Pembeli (nama + nomor disamarkan) · Sumber (tag Otomatis / "Admin · {nama}") + tag "Perlu ditinjau" · Alasan · Mulai · Sampai (tebal + "sisa {n} hari", atau "Sampai dibuka") · Pemicu (kode pesanan / kode laporan / "dari W07") · **Buka blokir**. Urutan: yang "sampai"-nya paling dekat dulu, "Sampai dibuka" paling bawah.

**Riwayat:** cari nama/nomor, saringan cara berakhir (Berakhir sendiri · Dibuka Admin · Dibuka sistem — tanda dihapus). Kolom: Pembeli · Sumber · alasan · Berlaku (mulai → akhir, dan → akhir baru bila diperpanjang) · Berakhir (penanda pelaku + keterangan) · Tinjauan. Satu tahun terakhir (KPT-205).

**Dialog Buka blokir** (juga dipakai di W07): judul "Buka blokir {nama}?" / "Blokir berakhir sekarang, bukan {tgl jam}." · Alasan wajib (radio grup `BUKA_BLOKIR`) · Catatan (wajib bila Lainnya) · fakta: "{nama} langsung bisa memesan lagi dan menerima notifikasi …" dan "Tanda pemicu tetap tercatat (sudah terpakai) — tidak memblokir ulang" (KPT-191) · [Batal] [Buka Blokir].

**Keadaan:** perlu ditinjau · dialog perpanjang · aktif · dialog buka blokir · buka tanpa alasan (422) · blokir sudah berakhir (409 → toast info + muat ulang) · riwayat · tidak ada yang perlu ditinjau (kosong) · tidak ada blokir aktif (kosong: "Tidak ada pembeli yang sedang diblokir").

---

## W23 Pedagang perlu ditinjau

**Tujuan:** menindaklanjuti lapak dengan penyelesaian < 70 % dari ≥ 10 pesanan dalam 30 hari, **secara manual** (KPT-201). Tidak ada tindakan otomatis terhadap pedagang.

**Letak:** tab ketiga di halaman Laporan (menu Laporan aktif). Judul halaman tetap "Laporan". Keterangan: "Penyelesaian di bawah {p}% dari minimal {n} pesanan dalam 30 hari · diperbarui tiap hari {jam J7-03 dalam zona Admin}" (angka dari parameter `amn.tinjau_*`).

**Banner info tetap:** "Tidak ada tindakan otomatis. Pedagang tidak diberi tahu bahwa ia ada di daftar ini. Hubungi dulu lewat WhatsApp — sering kali pedagang hanya perlu dibantu memakai tombol 'Habis'." (PR-05)

**Satu `<ReviewCard>` merah per lapak**, urut persen terendah lalu ditandai terlama:
- Kepala: lapak (→ W05) + pemilik, nomor, mode, "ditandai {tgl jam}" · batang persen dengan garis ambang hitam di 70 % dan angka di kiri (`role="img"` + `aria-label`).
- **Hitungan 30 hari:** pesanan diterima & final (penyebut) · selesai · tidak dihitung ("Pembeli minta batal", tidak datang oleh pembeli) agar Admin paham angkanya.
- **Yang menurunkan:** dibatalkan pedagang per alasan (`PESANAN_BATAL`) · tanda tidak datang yang dihapus Admin.
- **Laporan & riwayat:** laporan 30 hari (jumlah + terbuka → W20 tersaring lapak) · peringatan terakhir · tinjauan sebelumnya.
- Aksi: **WhatsApp pedagang** · **Beri peringatan…** · **Tandai sudah ditinjau…** · **Nonaktifkan lapak…** (kanan, merah bergaris, kecil agar tidak menjadi aksi utama).

**Dialog Beri peringatan:** Isi peringatan wajib ≤ 300 (template §Template, petunjuk "Bahasa sederhana. Hindari kata 'hukuman'") · Catatan internal opsional · fakta: tinjauan ditutup dengan hasil "Peringatan", tampil lagi bila turun ≥ 10 poin atau setelah 30 hari (AT7-52), peringatan hanya terlihat Admin · [Batal] [Kirim Peringatan].

**Dialog Tandai sudah ditinjau:** "Tanpa tindakan ke pedagang." · Catatan wajib · [Batal] [Tandai Ditinjau].

**Nonaktifkan:** membuka dialog V6 W05 yang sudah ada (alasan dipilih Admin, Pertanyaan #10). Bila berhasil, tinjauan ditutup dengan hasil NONAKTIF dan Admin kembali ke W23 dengan toast.

**Bagian lipat "Sudah ditinjau 30 hari terakhir ({n})":** Lapak · saat ditinjau (persen, penyebut, tanggal) · sekarang · hasil · oleh · "Muncul lagi bila < {persen − 10}% atau setelah {tgl}".

**Keadaan:** daftar · dialog peringatan · dialog tandai ditinjau (termasuk catatan kosong) · sudah ditinjau Admin lain (409 → toast + muat ulang) · kosong ("Tidak ada pedagang yang perlu ditinjau …").

---

## W05 Detail pedagang *(diubah, tab Ringkasan)*

Di bawah kartu PLAN-02 (Sesi, Dagangan, Tempat) ditambahkan:

| Bagian | Isi |
|---|---|
| Banner kuning (bila ada tinjauan terbuka) | "Masuk daftar Pedagang perlu ditinjau · Penyelesaian {p}% dari {n} pesanan (30 hari). Belum ditinjau." + tombol **Tinjau** → W23 |
| Kartu **Penyelesaian** | Cincin 84 px: hijau ≥ ambang, merah < ambang, abu "—" untuk **Pedagang baru** (tag biru + "Baru {n} pesanan diterima. Persen tampil setelah {ambang} pesanan."). Kalimat persis seperti yang dilihat pembeli ("92% pesanan selesai") + rincian penyebut dan yang tidak dihitung (AT4-63/64) |
| Kartu **Laporan & tindakan** | `<RecordStats>`: laporan terhadap lapak 30 hari · laporan terbuka · peringatan 1 tahun · pembeli yang diblokir lapak ini (angka saja, tanpa nama). Baris kecil: tinjauan terakhir · tanda tidak datang yang dibuat 30 hari (berapa yang dihapus Admin). Tautan "Semua laporan →" (W20 tersaring lapak) |
| Tabel **10 pesanan terakhir** | Kode · Waktu (zona lapak) · Pembeli (nama saja) · Cara terima · Total · Status + tag. Baris → W17. "Semua pesanan lapak ini →" (W16 `?seller={id}&date=7d`) |

Jejak audit W05 menambahkan aksi `warning.create`, `seller_review.resolve`, dan `report.decide` yang menyangkut lapak ini.

---

## W07 Detail pengguna *(diubah)*

**Kepala:** chip merah "Diblokir memesan" bila blokir aktif. Tombol baru **Blokir memesan…** (merah bergaris, berikon ban); saat blokir aktif berganti **Buka blokir…** (outline). Tombol ini diletakkan **sebelum** "Nonaktifkan akun" dan diberi label berbeda agar dua tindakan itu tidak tertukar. Blokir hanya menahan pemesanan; nonaktif akun mengeluarkan pengguna dari aplikasi (AT-08).

**Banner** (blokir aktif): "Diblokir memesan sampai {tgl jam zona}" + oleh siapa / otomatis, asal (laporan/tanda), alasan, lama, dan kalimat "tetap bisa melihat peta & katalog; pesanan aktif tetap berjalan".

**Kartu Rekam jejak pembeli** (versi Admin): pesanan selesai dari total · tanda berlaku 30 hari (berapa yang terpakai) · tanda per keadaan lainnya (disanggah, masa sanggah, dihapus) · jumlah lapak yang memblokir (AT7-26). Di bawahnya tiga kolom: **Blokir** (aktif + riwayat) · **Peringatan** · **Laporan** (dibuat / diterima → W20). Untuk akun yang belum pernah memesan: "Belum pernah memesan" (kartu tetap ada).

**Tabel 10 pesanan terakhir** sebagai pembeli (kolom seperti W05 dengan Lapak menggantikan Pembeli).

**Dialog Blokir memesan** (KPT-199): judul "Blokir {nama} dari memesan?" / "Berlaku ke semua pedagang. Gunakan untuk kasus yang dilaporkan di luar aplikasi (mis. lewat WhatsApp)."

| Isian | Wajib | Aturan |
|---|---|---|
| Alasan | Ya | Radio grup `BLOKIR_PEMBELI`, tanpa nilai awal (Admin harus memilih). Label "— tampil ke {nama}" |
| Lama | Ya | Segmen **7 hari** (awal) · **30 hari** · **Sampai dibuka**; hasil "Sampai {tgl jam}" atau "Tidak berakhir sendiri" |
| Catatan internal | Ya (Pertanyaan #7) | 1–500 |

Fakta: efek blokir (AT7-10) dan notifikasi `PEMBELI_DIBLOKIR`. Bila sudah ada blokir aktif, fakta ditambah "{nama} sedang diblokir sampai {tgl}. Yang berlaku adalah yang berakhir paling akhir." [Batal] [Blokir Memesan] (merah).

**Keadaan:** pembeli normal · dialog blokir · isian kurang · sedang diblokir · sudah diblokir Admin lain sesaat sebelumnya (banner kuning, muat ulang; blokir baru tetap boleh dibuat).

---

## Label (portal)

| Kode | Label Admin | Catatan |
|---|---|---|
| `SANGGAH_TIDAK_DATANG` | Sanggah tidak datang | App Pembeli memakai "Saya sudah datang" (PLAN-07 E80). Label Admin sengaja netral |
| `PEDAGANG_TIDAK_DATANG` | Pedagang tidak datang | |
| `DIBATALKAN_SEPIHAK` | Dibatalkan sepihak | |
| `BARANG_TIDAK_SESUAI` | Barang tidak sesuai | |
| `PEMBELI_ISENG` | Pembeli iseng | |
| `HAPUS_TANDA` / `TETAPKAN_TANDA` | Hapus tanda / Tetapkan tanda | Hasil di tab Selesai: "Tanda dihapus" / "Tanda tetap berlaku" |
| `PERINGATAN_PEDAGANG` / `PERINGATAN_PEMBELI` | Beri peringatan | Hasil: "Peringatan pedagang" / "Peringatan pembeli" |
| `NONAKTIFKAN_PEDAGANG` | Nonaktifkan lapak | Hasil: "Lapak dinonaktifkan" |
| `BLOKIR_PEMBELI` | Blokir memesan | Hasil: "Blokir pembeli · {lama}" |
| `TIDAK_ADA_TINDAKAN` | Tidak ada tindakan | |
| Sumber blokir `OTOMATIS` / `ADMIN` | Otomatis / Admin · {nama} | Tag abu / tag biru |
| `review_outcome` | Disetujui / Diperpanjang {lama} / Dibuka | W22 Riwayat kolom Tinjauan |

## Template pesan (boleh diubah Admin sebelum disimpan)

| Keputusan | Pesan untuk pelapor (≤ 300) | Isi peringatan ke terlapor (≤ 300) |
|---|---|---|
| Hapus tanda | "Terima kasih, Kak. Catatan tidak datang untuk pesanan {kode} sudah kami hapus." | — |
| Tetapkan tanda | "Kami sudah memeriksa riwayat pesanan {kode}. Catatan tidak datang tetap berlaku. Hubungi Admin lewat WhatsApp bila ada bukti lain." | — |
| Peringatan pedagang | "Terima kasih laporannya. Kami sudah mengingatkan pedagang agar tidak terulang." | "Pak/Bu, ada pembeli yang melaporkan pesanan {kode}. Mohon pesanan yang sudah diterima diselesaikan atau dibatalkan dengan alasan yang benar. Terima kasih." |
| Nonaktifkan lapak | "Terima kasih laporannya. Lapak ini sudah kami nonaktifkan." | — (notifikasi V6) |
| Peringatan pembeli | "Terima kasih laporannya, Pak/Bu. Pembeli ini sudah kami ingatkan." | "Kak, ada pedagang yang melaporkan pesanan {kode}. Mohon hanya memesan bila benar-benar akan mengambil/menerima pesanan." |
| Blokir memesan | "Terima kasih laporannya, Pak/Bu. Pembeli ini sudah kami blokir dari memesan untuk sementara." | — (notifikasi blokir) |
| Tidak ada tindakan | "Terima kasih laporannya. Setelah kami periksa, belum ada tindakan yang perlu diambil." | — |
| W23 peringatan | — | "Pak/Bu, beberapa pesanan bulan ini dibatalkan. Tekan 'Habis' di dagangan sebelum barangnya habis, supaya pembeli tidak kecewa. Terima kasih." |

## Pesan error & info

| Situasi | Bentuk | Teks |
|---|---|---|
| W16 nomor HP salah | error field | "Nomor HP 10–13 angka, diawali 08 atau 62." |
| W16 kode salah | error field | "Kode pesanan seperti KL-7F3K2A (6 huruf/angka setelah KL-)." |
| W16 rentang tanggal > 31 hari | error field | "Pilih paling lama 31 hari." |
| Daftar gagal dimuat | banner merah | "Daftar pesanan gagal dimuat. Periksa koneksi lalu coba lagi." (W20/W22: "Daftar laporan …" / "Daftar blokir …") |
| W17/W21 tidak ditemukan | 404 kartu kosong | "Pesanan tidak ditemukan." / "Laporan tidak ditemukan." |
| W21 keputusan kosong | error field | "Pilih satu keputusan." |
| W21 keputusan tidak sah untuk jenis | 422 | "Keputusan ini tidak tersedia untuk jenis laporan ini." |
| Catatan internal kosong (W21, W07 blokir, W22 perpanjang) | error field | "Tulis catatan internal agar Admin lain tahu alasannya." |
| Catatan > 500 | error field | "Catatan paling banyak 500 huruf." |
| Pesan pelapor / peringatan kosong atau > 300 | error field | "Tulis pesan (paling banyak 300 huruf)." |
| Lama/alasan blokir kosong | error field | "Pilih lama blokir." / "Pilih alasan blokir." |
| Buka blokir tanpa alasan | error field (U7-11) | "Pilih alasan membuka blokir." |
| Buka blokir "Lainnya" tanpa catatan | error field | "Tulis catatan untuk alasan Lainnya." |
| W21 sudah diputuskan Admin lain | 409 banner merah | "Laporan ini sudah diputuskan oleh {nama} pukul {jam}. Keputusan Anda tidak disimpan. Halaman dimuat ulang dengan keputusan terbaru." |
| W21 ambil alih, tetapi penangan berganti | 409 toast | "Laporan ini baru saja diambil {nama}. Data dimuat ulang." |
| W21 form dikirim saat dikunci Admin lain | 409 toast | "Laporan ini sedang ditangani {nama}. Ambil alih dulu untuk memutuskan." |
| W21 Nonaktifkan, lapak sudah nonaktif | radio mati + hint | "Lapak sudah nonaktif." |
| Foto kedaluwarsa | teks di tempat foto | "Tautan foto sudah kedaluwarsa. Muat ulang halaman." |
| W22 blokir sudah berakhir / dibuka | 409 toast info | "Blokir {nama} sudah berakhir pukul {jam}. Data dimuat ulang." |
| W22 sudah ditinjau Admin lain | 409 toast info | "Blokir ini sudah ditinjau {nama}. Data dimuat ulang." |
| W07 sudah diblokir sesaat sebelumnya | banner kuning info | "{nama} sudah diblokir oleh {Admin} {n} menit lalu. Sampai {tgl jam}. …" |
| W23 sudah ditinjau Admin lain | 409 toast info | "Lapak ini sudah ditinjau {nama}. Data dimuat ulang." |
| Sukses | toast | "Keputusan disimpan. {pelapor} sudah diberi tahu." · "Blokir {nama} disetujui." · "Blokir {nama} diperpanjang sampai {tgl}." · "Blokir {nama} dibuka. Ia sudah bisa memesan lagi." · "{nama} diblokir memesan sampai {tgl}." · "Peringatan terkirim ke {lapak}." · "{lapak} ditandai sudah ditinjau." |

## Aksesibilitas

- Tabel: `th scope="col"`. Baris yang bisa diklik tetap memiliki tautan di sel pertama (urutan Tab). Tidak memakai `onclick` pada `tr` tanpa padanan keyboard.
- Radio keputusan memakai `role="radiogroup"` / `role="radio"` dengan `aria-checked` dan navigasi panah. Error dihubungkan lewat `aria-describedby`.
- Dialog memakai `Modal` yang ada (fokus dikunci, Esc = batal, fokus kembali ke tombol pemicu). Fokus awal: radio pertama, atau tombol Batal untuk dialog yang merusak.
- Peta diberi `role="img"` + `aria-label` berisi kalimat jarak. Informasi peta selalu juga tertulis (`<DistanceCallout>` + linimasa).
- Batang persen dan umur laporan selalu menyertakan teks angka. Kontras: teks merah `#B91C1C` dan kuning `#B45309` di atas putih lulus AA (≥ 4,5:1).

## Usulan token (tidak ditulis ke DESIGN_SYSTEM; untuk diputuskan kl-uiux/kl-web)

| Token | Terang | Gelap (usulan) | Dipakai | Padanan Tailwind (`@theme`) |
|---|---|---|---|---|
| `--pin-antar` | `#1D4ED8` | `#93C5FD` | Pin rumah titik antar di peta portal (dan nanti H54 app Pedagang) | `--color-pin-antar` |
| `--pin-posisi` | `#7C2D12` | `#F5E6D8` | Lingkaran bernomor posisi pedagang | `--color-pin-posisi` |
| `--row-prio-bg` | `#FFFBEB` | `#2A1F0A` | Latar baris sanggah di W20 | `--color-row-prio` |
| Kelas chip `biru`, `hm`, `ungu`, `abu` | token §2.3 yang sudah ada | — | Belum ada di CSS portal (`statusColors` saat ini hanya kuning/hijau/merah) | `chip-biru` dst. |
| Penanda pelaku "Pembeli" | latar `#F3E8FF`, teks `#6B21A8` | `#3B0764` / `#E9D5FF` | Linimasa pesanan (pelengkap penanda Admin/Pedagang/Sistem PLAN-02) | `--color-who-buyer` |

Flutter `ThemeData`: `--pin-antar` dan `--pin-posisi` cukup sebagai konstanta `KlMapColors.delivery` / `KlMapColors.courierPoint` di `kakilima_core` bila app Pedagang nanti menampilkan titik antar. Yang lain hanya dipakai di portal.

---

## Pertanyaan terbuka (dengan rekomendasi)

| # | Pertanyaan | Rekomendasi |
|---|---|---|
| 1 | Nomor HP di W16/W20/W22-Aktif ditampilkan **disamarkan** (4 digit terakhir), nomor lengkap hanya di W17/W21/W07 yang pembukaannya dicatat audit? | **Ya.** Daftar sering dibuka dan tidak dicatat; pencarian nomor tetap mencocokkan nomor lengkap (NFR-06) |
| 2 | "Hari ini" di W16 dan W02 dihitung per **zona lapak** atau zona Admin? | **Zona lapak** (sama dengan AT4-71 dan omzet PLAN-08). Kolom Waktu sudah berlabel zona |
| 3 | Status laporan di portal memakai label pelapor "Laporan Dikirim / Sedang Ditinjau / Selesai Ditinjau" (STATUS_FLOW §6) walau terdengar dari sisi pelapor? | **Ya, apa adanya** (aturan label web = app). Kolom Penangan dan segmen "Belum ditangani" sudah memberi sudut pandang Admin. Alternatif: tambah label Admin di STATUS_FLOW (perlu analis) |
| 4 | Saat laporan DITANGANI Admin lain, form keputusan **dikunci** sampai Ambil alih? | **Ya.** PLAN-07 AT7-40 hanya menyebut "boleh mengambil alih dengan konfirmasi"; kunci mencegah dua Admin memutuskan bersamaan. Server tetap menolak 409 bila penangan bukan pengirim, kecuali laporan masih DIBUKA |
| 5 | **Setuju** di W22 tanpa dialog? | **Ya.** Tidak mengubah blokir; koreksi masih bisa lewat Perpanjang/Buka di tab Aktif |
| 6 | Zona waktu tampilan blokir pembeli (tidak punya zona lapak)? | Zona **Admin** (dari profil/zona default portal) berlabel. App Pembeli memakai zona HP (PLAN-07 AT7-10) |
| 7 | Catatan internal **wajib** pada blokir manual W07 dan Perpanjang W22? (AT7-13 menyebut "+ catatan internal" tanpa kata wajib) | **Wajib** untuk blokir & perpanjang (tindakan yang merugikan pengguna butuh alasan untuk Admin lain); pada Buka blokir wajib hanya bila alasan "Lainnya" |
| 8 | Badge menu **Pembeli diblokir** untuk blokir yang perlu ditinjau? (PLAN-07 §6 hanya menyebut badge di Laporan) | **Ya**, pola yang sama dengan Verifikasi/Laporan; tanpa badge, tinjauan blokir hanya terlihat dari kartu W02 |
| 9 | Admin boleh memberi **peringatan langsung** dari W07 (pembeli) atau W05 (pedagang) tanpa laporan/tinjauan? | **Tidak di rilis 1.** Peringatan hanya lewat keputusan laporan dan W23 agar selalu ada konteks; keluhan lewat WA cukup diblokir (pembeli) atau dihubungi (pedagang). Catat untuk PLAN-08 |
| 10 | Alasan nonaktif saat Nonaktifkan dari W23 (grup `PEDAGANG_NONAKTIF` punya `BANYAK_LAPORAN`, belum ada "Penyelesaian rendah")? | Pakai dialog V6 apa adanya; Admin memilih alasan yang ada. Bila pilot sering memakainya, analis menambah `PENYELESAIAN_RENDAH` ke data master |
| 11 | Teks ke pelapor "Admin akan meninjau dalam **2 hari kerja**" (AT7-42/E80) tidak sama dengan target **2 × 24 jam** kalender yang diukur di W20 | Samakan teksnya menjadi **"dalam 2 hari"** (48 jam kalender) agar Admin dan pelapor memakai ukuran yang sama. Perlu persetujuan analis karena teks ada di spec API |
| 12 | Pencarian kode di W16 tetap dibatasi saringan tanggal? | **Ya**, tetapi saat kode lengkap cocok dengan pesanan di luar rentang, tampilkan baris info "KL-… ada pada {tgl} — [Lihat]" agar Admin tidak bingung |
| 13 | **Perpanjang** di W22 dihitung dari awal blokir atau dari sekarang? | **Dari awal blokir ini** ("30 hari" berarti total 30 hari), agar mudah dijelaskan ke pembeli |
| 14 | W17 menampilkan **posisi langsung** kurir saat Sedang Diantar (04b, `tbr_order_courier_positions`)? | **Tidak.** Posisi langsung cukup di W05 kartu Sesi; W17 menampilkan posisi yang tercatat saat transisi saja (lebih sedikit data pribadi) |
| 15 | Angka kuning umur laporan mulai 36 jam — konfigurasi teknis atau parameter W09? | Konfigurasi teknis (`.env`) bersama target 48 jam (PLAN-07 §3.8); bukan parameter pemilik |
| 16 | Penomoran keputusan di permintaan tugas (KPT-183 untuk W16/W17 hanya lihat) tidak cocok dengan DECISION_LOG | Dokumen ini merujuk **KPT-184** (W16/W17 hanya lihat). KPT-183 adalah "Tolak Barangnya habis + tandai Habis". KPT lain yang dirujuk (191, 192, 199, 200, 201, 202) sudah cocok |

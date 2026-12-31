# BP-04 Cari pedagang & lihat katalog

**Kebutuhan:** UR-CARI-01..07, UR-KAT-06 · **User story:** P1–P4

```mermaid
flowchart TB
    subgraph PB["Pembeli"]
        S(("Mulai: buka aplikasi"))
        T1["Tentukan lokasi manual di peta"]
        T2["Input kata kunci & filter: kategori, radius, keliling/mangkal, bisa antar, terima Open PO"]
        T3["Pilih pedagang"]
        G3{"Langkah berikutnya?"}
        T4["Buka navigasi Google Maps"]
    end
    subgraph SY["Sistem"]
        G1{"Izin lokasi diberikan?"}
        T5["Tampilkan pedagang sekitar (radius default) sebagai peta & daftar"]
        T6["Cari & urutkan berdasarkan jarak"]
        G2{"Hasil ditemukan?"}
        T7["Sarankan perluas radius, tampilkan pedagang mangkal & jadwalnya"]
        T8["Tampilkan profil, status, titik mangkal & jadwal, katalog: foto, harga, stok, deskripsi"]
    end
    C1[["BP-05 Pesanan langsung"]]
    C2[["BP-06 Open PO"]]
    C3[["BP-07 Request barang"]]
    E1((("Selesai")))

    S --> G1
    G1 -->|Tidak| T1 --> T5
    G1 -->|Ya| T5
    T5 --> T2 --> T6 --> G2
    G2 -->|Tidak| T7 --> T2
    G2 -->|Ya| T3 --> T8 --> G3
    G3 -->|Pesan sekarang| C1
    G3 -->|Pesan untuk hari lain| C2
    G3 -->|Barang tidak ada| C3
    G3 -->|Navigasi| T4 --> E1
    G3 -->|Selesai melihat| E1
```

**Catatan**
- Pin peta membedakan *keliling* dan *mangkal* sesuai **mode sesi saat ini** (bentuk pin berbeda, DESIGN_SYSTEM §12.4). Pedagang keliling yang posisinya tidak terbaru tidak ditampilkan (BR-LOK-02); pedagang mangkal yang belum menjawab "Anda pindah tempat?" melewati batas waktu juga tidak ditampilkan (BR-LOK-08) *(v1.2)*.
- Posisi live hanya tampil untuk pedagang BERJUALAN/ISTIRAHAT (BR-LOK-04); pedagang OFFLINE hanya tampil tempat mangkal tersimpan sebagai **"Biasanya di sini"** (nama tempat, patokan, foto bila ada, jadwal bila diisi).
- Filter keliling/mangkal: pedagang yang sedang berjualan disaring berdasarkan mode saat ini; yang tidak berjualan berdasarkan tipe lapak (Keliling & Mangkal cocok keduanya) *(DIPUTUSKAN 2026-12-31, KPT-123)*.
- *(2026-12-31, KPT-121/122)* Pedagang tidak berjualan **atau** yang disembunyikan BR-LOK-02/08 tetap tampil sebagai pin redup **"Biasanya di sini"** (bila punya tempat tersimpan dalam radius), di bawah yang sedang berjualan; posisi live tidak tampil, tanpa penanda usang. Filter "Terima Open PO" (T2) disembunyikan sampai PLAN-05 (KPT-124). "Bisa diantar" hanya untuk pedagang BERJUALAN (bukan istirahat) dengan sakelar "Bisa antar sekarang" menyala dan pembeli dalam radius (KPT-125). Rincian: [PLAN-03](../project-plan/PLAN-03-cari.md) §3.
- Kartu pedagang menampilkan tingkat penyelesaian (mis. "95% pesanan selesai") agar pembeli bisa menilai pedagang (UR-AMN-05); sebelum ≥ `amn.tampil_penyelesaian_min_pesanan` (10) pesanan diterima tampil "Pedagang baru" *(v1.3)*.
- *(v1.3)* Detail Lapak menampilkan tombol telepon/WA pedagang kecuali dimatikan pedagang (UR-CARI-08). Jam jadwal mangkal ditampilkan dengan label zona bila zona pembeli berbeda (BR-WKT-04). Ilustrasi: satu gerobak umum di rilis 1.
- *(v1.4, diputuskan 2026-12-25, M-07)* **Seluruh proses ini boleh dijalankan tamu** (app Pembeli tanpa login): peta, pencarian, filter, Detail Lapak, katalog, titik mangkal. Login baru diminta saat pembeli memulai aksi yang butuh akun — memesan (masuk BP-05), Open PO (BP-06), request (BP-07), melapor (BP-10), dan tombol telepon/WA (DIPUTUSKAN KPT-118; selama token login belum ada tombol disembunyikan, KPT-134). Setelah login pembeli kembali ke layar yang sama. Tamu memperbarui posisi pedagang lewat polling, tanpa nomor HP pedagang dan tanpa riwayat posisi (PLAN-01 §7.1a).
- *(v1.4, M-08)* Bila izin lokasi ditolak, pembeli memilih daerah dengan mengetik nama kelurahan/daerah; pusat daerah menjadi pusat peta dan pencarian.

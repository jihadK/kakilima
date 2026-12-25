# BP-05 Pesanan langsung (ambil sendiri / diantar)

**Kebutuhan:** UR-PSN-01..15, UR-NTF-01, 03, UR-AMN-01..05 · **Aturan:** BR-PSN-01..11, BR-STK-02, BR-AMN · **Status:** O1, O5, O7–O9, O12 ([STATUS_FLOW §1](STATUS_FLOW.md)) · **Versi:** v1.3 (v1.2: review mockup R9, R10, R16, R17 · v1.3: tawaran ambil sendiri & sakelar "Bisa antar sekarang", R23)

**Ketukan pedagang:** Terima → Siap Diambil / Antar Sekarang → Selesai (atau Terima → Selesai bila pembeli sudah di depan gerobak).

**Gerbang login (v1.4, diputuskan 2026-12-25, M-07):** pembeli boleh mengisi keranjang sebagai tamu (disimpan lokal di HP). Saat menekan *Pesan* / checkout, tamu diminta masuk (nomor HP + OTP, PLAN-01 §4.2) lalu kembali ke ringkasan pesanan dengan keranjang utuh. Pesanan (O1) **hanya** dibuat oleh akun yang sudah login, sehingga aturan BR-AMN-01 dan rekam jejak tetap berlaku. Tidak ada status baru.

```mermaid
flowchart TB
    subgraph PB["Pembeli"]
        S(("Mulai: tambah produk ke keranjang"))
        T1["Checkout"]
        G2{"Pilih cara terima"}
        T2["Tentukan titik antar: pin, detail alamat, patokan (opsional), catatan"]
        T3["Periksa ringkasan: item, ongkir, total, bayar COD. Kirim"]
        T4["Batalkan (hanya selama menunggu)"]
        T18["Tekan Ambil Sendiri"]
        T19["Tekan Tidak jadi"]
    end
    subgraph SY["Sistem"]
        G1{"Pedagang berjualan, produk Tersedia, pembeli tidak diblokir?"}
        E0((("Tidak bisa dipesan; tawarkan Open PO")))
        G3{"Melayani antar, Bisa antar sekarang menyala, dan pembeli dalam radius antar?"}
        T5["Buat pesanan, status MENUNGGU_KONFIRMASI; Diantar: simpan salinan alamat, patokan, catatan, koordinat, jarak"]
        M1>"🔔 Prioritas tinggi: layar penuh + bunyi keras + getar di mana pun pedagang berada"]
        Q1["Masukkan ke antrian Beranda, urut paling mendesak (hitung mundur)"]
        EG{"⬠ Tunggu respons"}
        TM1(["⏱ pesanan.batas_respons_menit"])
        T6["Status KEDALUWARSA"]
        G4{"Alasan = Tidak bisa antar, bisa diambil?"}
        T7["Status DITOLAK"]
        T7b["Status DITOLAK; simpan tawaran ambil sendiri: berlaku pesanan.tawaran_ambil_menit dan selama pedagang BERJUALAN. Tidak mengurangi tingkat penyelesaian"]
        M3>"🔔 Ke pembeli: Lapak tidak bisa mengantar sekarang, tapi pesanan bisa diambil di lapak (jarak). [Ambil Sendiri] [Tidak jadi]"]
        EG2{"⬠ Tunggu jawaban pembeli"}
        TM2(["⏱ pesanan.tawaran_ambil_menit habis atau pedagang tidak BERJUALAN lagi"])
        G5{"Tawaran masih berlaku dan pedagang BERJUALAN?"}
        E3((("Tawaran berakhir; pembeli diberi tahu")))
        G6{"Semua barang masih Tersedia dan harga sama?"}
        T20["Buat pesanan pengganti: barang sama, Ambil sendiri, tanpa ongkir, replaces_order_id = pesanan asal"]
        T8["Status DIBATALKAN"]
        Mn>"🔔 Notifikasi ke pihak terkait"]
        E1((("Pesanan berakhir")))
        T9["Status DIPROSES (Sedang Disiapkan); potong stok bila hitung stok menyala"]
        M2>"🔔 Push ke pembeli: pesanan sedang disiapkan"]
        T12["Status DIBATALKAN, stok kembali"]
    end
    subgraph PD["Pedagang"]
        T17["Sakelar Bisa antar sekarang: nyala / mati dengan satu ketukan selama sesi"]
        T10["Layar penuh: rekam jejak, isi, total, cara terima, alamat + patokan bila diantar, hitung mundur. Tekan Terima"]
        T11["Tekan Tolak, pilih alasan (Diantar: tersedia Tidak bisa antar, bisa diambil)"]
        T15["Tutup layar penuh (X): pesanan tetap di antrian Beranda"]
        T16["Lihat Rute (opsional, pesanan Diantar): buka Google Maps ke titik antar"]
        T13["Tautan Batalkan pesanan di kartu Sedang Disiapkan, pilih alasan (mis. pembeli menelepon minta batal)"]
        T14["Tekan Blokir pembeli (opsional)"]
    end
    C1[["SP-01 Serah terima pesanan"]]
    E2((("Selesai / Tidak Datang")))

    S --> G1
    G1 -->|Tidak| E0
    G1 -->|Ya| T1 --> G3
    T17 -.-> G3
    G3 -->|Ya| G2
    G3 -->|Tidak: pilihan Diantar tidak ditampilkan| T3
    G2 -->|Ambil sendiri| T3
    G2 -->|Diantar| T2 --> T3
    T3 --> T5 --> M1 --> EG
    T5 --> Q1
    M1 -.-> T15 -.-> Q1
    Q1 -.->|Ketuk kartu di Beranda| EG
    T10 -.-> T16
    EG --> T10 --> T9 --> M2 --> C1 --> E2
    EG --> T11 --> G4
    G4 -->|Tidak| T7 --> Mn
    G4 -->|Ya| T7b --> M3 --> EG2
    T11 -.-> T14
    EG2 --> T18 --> G5
    EG2 --> T19 --> E1
    EG2 --> TM2 --> E3
    G5 -->|Tidak| E3
    G5 -->|Ya| G6
    G6 -->|Ya, satu ketukan| T20 --> M1
    T20 --> Q1
    G6 -->|Tidak: ringkasan diperbarui| T3
    EG --> T4 --> T8 --> Mn
    EG --> TM1 --> T6 --> Mn
    Mn --> E1
    M2 -.->|selama disiapkan| T13 --> T12 --> Mn
```

## Tampilan di sisi pedagang (v1.2)

| Hal | Ketentuan |
|---|---|
| Pesanan baru | Layar penuh dengan bunyi keras + getar di mana pun pedagang berada (notifikasi prioritas tinggi / full-screen intent; cadangan heads-up berbunyi berulang). Boleh ditutup X; menutup tidak mengubah status dan hitung mundur tetap berjalan (BR-PSN-10) |
| Antrian Beranda | Tanpa tab, satu antrian: MENUNGGU_KONFIRMASI (sisa waktu tersedikit dulu) lalu DIPROSES (terlama dulu). Setiap kartu hanya tombol langkah berikutnya |
| Kartu Ambil sendiri | Satu baris: "Ambil sendiri · 180 m", tanpa alamat |
| Kartu Diantar | "Diantar · 1,2 km", alamat (maks 2 baris), "Patokan: …" bila ada, tombol sekunder **Lihat Rute** (Google Maps ke titik antar) |
| Data alamat | Diambil dari salinan pada pesanan (BR-PSN-09), bukan dari alamat tersimpan pembeli yang bisa berubah |
| Kartu Sedang Disiapkan | Tombol langkah berikutnya (Siap Diambil / Antar Sekarang, atau Selesai) + tautan kecil **Batalkan pesanan** (alasan wajib, O12) |
| Sakelar "Bisa antar sekarang" *(v1.3)* | Hanya untuk lapak yang melayani antar; satu ketukan selama sesi; setiap Mulai Jualan kembali ke pengaturan lapak. Mati → pembeli tidak melihat pilihan *Diantar* |
| Pesanan pengganti *(v1.3)* | Tampil seperti pesanan baru biasa, dengan keterangan kecil "Pengganti pesanan diantar tadi" |

## Tawaran ambil sendiri (v1.3, BR-PSN-11)

| Hal | Ketentuan |
|---|---|
| Berlaku untuk | Pesanan LANGSUNG metode ANTAR yang ditolak dengan alasan `TIDAK_BISA_ANTAR` |
| Status | Pesanan asal tetap DITOLAK; tidak ada status baru (STATUS_FLOW §1, catatan O7) |
| Masa berlaku | `pesanan.tawaran_ambil_menit` (usulan 15 menit) **dan** pedagang masih BERJUALAN |
| Ambil Sendiri | Pesanan baru lewat O1: barang & jumlah sama, metode AMBIL, tanpa ongkir, `replaces_order_id`. Semua syarat O1 diperiksa ulang. Satu ketukan bila semua barang tersedia & harga sama; bila tidak, pembeli melihat ringkasan yang diperbarui |
| Batas per pembeli | Pesanan pengganti menggantikan pesanan asal (dihitung satu); satu pesanan asal maksimal satu pengganti |
| Tingkat penyelesaian | Penolakan ini tidak dihitung (BR-AMN-06) |

## Pencegahan pesanan fiktif di proses ini

| Risiko | Pencegahan | Aturan |
|---|---|---|
| Pembeli iseng memesan banyak | Maks 3 pesanan menunggu; nomor HP terverifikasi OTP | BR-PSN-07, BR-AMN-01 |
| Pedagang tidak tahu pembeli bisa dipercaya | Rekam jejak pembeli tampil di layar pesanan | UR-AMN-01 |
| Pembeli tidak datang setelah pedagang menyiapkan | Tombol *Tidak Datang* → setelah 2 kali dalam 30 hari pembeli diblokir 7 hari | BR-AMN-03 |
| Pembeli membatalkan setelah bahan disiapkan | Pembeli hanya bisa batal sebelum diterima; setelah itu lewat pedagang | BR-PSN-05 |
| Pedagang mengabaikan / membatalkan sepihak | Pembeli tidak membayar di muka (COD); pembatalan pedagang menurunkan tingkat penyelesaian yang dilihat pembeli; pembeli bisa melapor | BR-AMN-06..08, BP-10 |
| Pesanan diantar yang tidak sanggup diantar | Sakelar "Bisa antar sekarang", *Diantar* disembunyikan di luar radius, dan tawaran ambil sendiri sebagai jalan keluar | BR-PSN-03, 11 |

# BP-08 Pemantauan ketersediaan & barang laris

**Kebutuhan:** UR-LAP-01..03 · **User story:** D5

```mermaid
flowchart TB
    subgraph SY["Sistem"]
        S2(("Mulai: pesanan SELESAI"))
        T2["Tambah jumlah terjual per produk & omzet"]
        T3["Tampilkan: peringkat barang terlaris, daftar produk Tersedia/Habis (+ jumlah stok bila dihitung), jumlah pesanan & omzet"]
        E0((("Selesai")))
    end
    subgraph PD["Pedagang"]
        S1(("Mulai: buka menu Laporan"))
        T1["Pilih periode: hari ini, 7 hari, 30 hari"]
        G2{"Ada produk yang perlu diubah?"}
        C1[["BP-02 geser Tersedia / Habis"]]
        E1((("Selesai")))
    end

    S2 --> T2 --> E0
    S1 --> T1 --> T3 --> G2
    G2 -->|Ya| C1 --> E1
    G2 -->|Tidak| E1
```

**Catatan**
- Barang terlaris dihitung hanya dari pesanan SELESAI, sehingga tetap berfungsi walaupun pedagang tidak menghitung stok.
- *(v1.3)* Periode "hari ini", 7 hari, 30 hari dihitung dengan batas hari pukul 00.00 **waktu setempat lapak** (BR-WKT-03).
- Tampilan berupa daftar peringkat sederhana (nomor, nama produk, jumlah terjual), bukan grafik rumit.

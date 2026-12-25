# BP-02 Kelola katalog & ketersediaan

**Kebutuhan:** UR-KAT-01..05 · **Aturan:** BR-STK-01..04, BR-PO-01

Default yang sederhana: ketersediaan cukup **geser Tersedia / Habis**. Hitung stok angka dan kuota Open PO hanya ada di *Pengaturan lanjutan* dan mati secara default.

```mermaid
flowchart TB
    subgraph PD["Pedagang"]
        S(("Mulai: buka menu Dagangan"))
        G1{"Aksi?"}
        T4["Geser Tersedia / Habis pada produk"]
        T1["Tambah / ubah produk: nama, harga, 1 foto (wajib); satuan, deskripsi (opsional)"]
        G2{"Buka Pengaturan lanjutan?"}
        T2["Nyalakan hitung stok + isi jumlah, atau atur produk tidak ikut Open PO / kuota per hari"]
        T5["Hapus produk, konfirmasi"]
    end
    subgraph SY["Sistem"]
        T6b["Simpan status Tersedia / Habis"]
        T6["Validasi & simpan, kompres foto"]
        G3{"Hitung stok menyala dan stok = 0?"}
        T7["Set status Habis otomatis"]
        T9["Hapus produk (soft delete, riwayat pesanan tetap ada)"]
        E1((("Katalog diperbarui & tampil ke pembeli")))
    end

    S --> G1
    G1 -->|Ubah ketersediaan| T4 --> T6b --> E1
    G1 -->|Tambah / ubah| T1 --> G2
    G2 -->|Tidak| T6
    G2 -->|Ya| T2 --> T6
    G1 -->|Hapus| T5 --> T9 --> E1
    T6 --> G3
    G3 -->|Ya| T7 --> E1
    G3 -->|Tidak| E1
```

**Catatan**
- Status Tersedia/Habis bertahan sampai pedagang mengubahnya (BR-STK-01).
- Menyalakan *Terima Open PO* untuk lapak (default: semua produk ikut, batas H-1 pukul 20.00) ada di menu *Pengaturan Lapak*, satu tombol.
- Admin dapat melakukan semua langkah di atas atas nama pedagang (BP-09).

# BP-02 Kelola katalog & ketersediaan

**Kebutuhan:** UR-KAT-01..05 · **Aturan:** BR-STK-01..04, BR-PO-01

Default yang sederhana: ketersediaan cukup **geser Tersedia / Habis**. Hitung stok angka dan kuota Open PO hanya ada di *Pengaturan lanjutan* dan mati secara default.

```mermaid
flowchart TB
    subgraph PD["Pedagang"]
        S(("Mulai: buka menu Dagangan"))
        G1{"Aksi?"}
        T4["Geser Tersedia / Habis pada produk"]
        T1["Tambah / ubah produk: nama, harga, foto (disarankan, boleh menyusul); satuan, deskripsi (opsional)"]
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
- *(PLAN-02, 2027-01-01)* **Foto boleh menyusul (KPT-136):** produk tanpa foto tetap disimpan dan tampil ke pembeli dengan ilustrasi pengganti; menu Dagangan menandai "Belum ada foto" + pengingat "Tambah foto agar pembeli tertarik". Foto yang ada disajikan ke pembeli sebagai salinan publik yang diperkecil, tanpa EXIF (KPT-158, PLAN-02 AT2-25).
- *(PLAN-02)* **Sembunyikan produk oleh Admin (UR-KAT-07, PLAN-02 AT2-08):** Admin memilih alasan `PRODUK_SEMBUNYI`; produk hilang dari pembeli, pedagang tetap melihatnya berlabel "Disembunyikan Admin: {alasan}" dan tidak bisa menampilkannya kembali sendiri. Atribut, bukan status.
- *(PLAN-02)* Kategori per produk ditunda ke rilis 2 (KPT-137); rilis 1 cukup satu kategori per lapak.

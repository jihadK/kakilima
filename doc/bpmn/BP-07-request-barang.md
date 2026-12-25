# BP-07 Request barang

**Kebutuhan:** UR-REQ-01..06 · **Aturan:** BR-REQ-01..04 · **Status:** Request barang ([STATUS_FLOW §2](STATUS_FLOW.md)), pesanan O3/O4

```mermaid
flowchart TB
    subgraph PB["Pembeli"]
        S(("Mulai: barang tidak ada di katalog, pilih Request Barang"))
        T1["Isi nama barang, jumlah, foto contoh (opsional), waktu, ambil/antar"]
        T2["Batalkan request"]
        T3["Tekan Setuju"]
        T4["Tekan Tidak Jadi"]
    end
    subgraph SY["Sistem"]
        G1{"Tidak diblokir dan request aktif ke pedagang ini kurang dari 3?"}
        E0((("Tidak bisa request; tampilkan alasannya")))
        T5["Simpan, status DIAJUKAN"]
        M1>"🔔 Push ke pedagang: request baru + rekam jejak pembeli"]
        EG1{"⬠ Tunggu jawaban pedagang"}
        TM1(["⏱ request.batas_respons_jam"])
        T6["Status KEDALUWARSA"]
        T7["Status DITOLAK"]
        T8["Status DIBATALKAN"]
        T14["Tambah ke katalog"]
        T9["Status DITAWARKAN"]
        M2>"🔔 Push ke pembeli: ada tawaran harga"]
        EG2{"⬠ Tunggu jawaban pembeli"}
        TM2(["⏱ request.batas_konfirmasi_jam"])
        T10["Status TAWARAN_DITOLAK"]
        T11["Status DIKONFIRMASI, buat pesanan jenis REQUEST"]
        G3{"Untuk hari ini?"}
        T12["Pesanan DIPROSES (Sedang Disiapkan)"]
        T13["Pesanan TERJADWAL, masuk rekap belanja"]
        Mn>"🔔 Notifikasi ke pihak terkait"]
        E1((("Request berakhir")))
    end
    subgraph PD["Pedagang"]
        T15["Tekan Tolak, pilih alasan"]
        T16["Tekan Sanggup, isi harga"]
        G2{"Centang: tambahkan ke katalog?"}
    end
    C1[["SP-01 Serah terima pesanan"]]
    C2[["BP-06: menunggu hari H"]]
    E2((("Selesai / Tidak Datang")))

    S --> G1
    G1 -->|Tidak| E0
    G1 -->|Ya| T1 --> T5 --> M1 --> EG1
    EG1 --> T15 --> T7 --> Mn
    EG1 --> T16 --> G2
    G2 -->|Ya| T14 --> T9
    G2 -->|Tidak| T9
    EG1 --> T2 --> T8 --> Mn
    EG1 --> TM1 --> T6 --> Mn
    T9 --> M2 --> EG2
    EG2 --> T3 --> T11 --> G3
    EG2 --> T4 --> T10 --> Mn
    EG2 --> TM2 --> T6
    G3 -->|Ya| T12 --> C1 --> E2
    G3 -->|Tidak| T13 --> C2
    Mn --> E1
```

**Catatan**
- Pesanan dari request tidak memengaruhi ketersediaan/stok katalog (BR-REQ-04).
- Pembayaran tetap COD saat serah terima.

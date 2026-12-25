# BP-06 Open PO & rekap belanja

**Kebutuhan:** UR-PO-01..10, UR-AMN-01..04 · **Aturan:** BR-PO-01..10, BR-STK-03/04, BR-AMN-02/03, BR-WKT-01..06 (v1.3) · **Status:** O2, O6–O11 ([STATUS_FLOW §1](STATUS_FLOW.md))

*Contoh: hari Senin, pembeli memesan ikan tongkol 1 kg + kangkung 2 ikat ke tukang sayur keliling untuk hari Rabu, diantar ke rumah pukul 07.00–08.00.*

**Ketukan pedagang:** Terima (hari pemesanan) → pada hari H: Siap Diambil / Antar Sekarang → Selesai (atau langsung Selesai).

```mermaid
flowchart TB
    subgraph PB["Pembeli"]
        S(("Mulai: pilih Pesan untuk Hari Lain"))
        T1["Pilih tanggal"]
        T2["Pilih produk & jumlah, jam, ambil/antar, catatan"]
        T3["Periksa ringkasan, bayar COD saat serah terima. Kirim"]
        T4["Batalkan (masih menunggu)"]
        T5["Tekan Batalkan dari pengingat (sebelum batas pemesanan)"]
    end
    subgraph SY["Sistem"]
        G0{"Pembeli tidak diblokir dan memenuhi batas pembeli baru?"}
        E00((("Tidak bisa Open PO; tampilkan alasannya")))
        T6["Tampilkan tanggal tersedia menurut tanggal setempat lapak: mulai besok, maks 7 hari, belum lewat batas pemesanan; jam diberi label zona bila zona pembeli berbeda"]
        T7["Tampilkan produk Open PO (tidak bergantung Tersedia/Habis hari ini) & sisa kuota bila diatur"]
        T8["Buat pesanan OPEN_PO, status MENUNGGU_KONFIRMASI"]
        M1>"🔔 Push ke pedagang: Open PO baru + rekam jejak pembeli"]
        EG{"⬠ Tunggu respons"}
        TM1(["⏱ 12 jam atau 3 jam sebelum serah terima"])
        T9["Status KEDALUWARSA"]
        T10["Status DITOLAK"]
        T11["Status DIBATALKAN"]
        Mn>"🔔 Notifikasi ke pihak terkait"]
        E1((("Open PO berakhir")))
        T12["Status TERJADWAL; kurangi kuota bila diatur"]
        M2>"🔔 Push ke pembeli: Open PO terjadwal"]
        W{"⬠ Menunggu hari H"}
        TM3(["⏱ H-1 pukul 17.00 waktu setempat lapak"])
        M3>"🔔 Pengingat ke pembeli: besok jadi? Tombol Batalkan"]
        TM2(["⏱ Batas pemesanan H-1 pukul 20.00 waktu setempat lapak"])
        T13["Kirim REKAP BELANJA: total per produk + daftar pembeli + rekam jejak"]
        TM4(["⏱ Hari H pukul po.pengingat_pedagang (06.00) waktu setempat lapak"])
        M4>"🔔 Pengingat ke pedagang: daftar Open PO hari ini"]
        T15["Status DIBATALKAN, kembalikan kuota"]
    end
    subgraph PD["Pedagang"]
        T17["Lihat rekam jejak. Tekan Terima"]
        T18["Tekan Tolak, pilih alasan"]
        T19["Belanja & siapkan sesuai rekap"]
        T20["Batalkan dengan alasan"]
    end
    C1[["SP-01 Serah terima pesanan"]]
    E2((("Selesai / Tidak Datang")))

    S --> G0
    G0 -->|Tidak| E00
    G0 -->|Ya| T6 --> T1 --> T7 --> T2 --> T3 --> T8 --> M1 --> EG
    EG --> T17 --> T12 --> M2 --> W
    EG --> T18 --> T10 --> Mn
    EG --> T4 --> T11 --> Mn
    EG --> TM1 --> T9 --> Mn
    Mn --> E1
    W -.-> TM3 --> M3 --> W
    M3 -.-> T5 --> T15
    W -.-> T20 --> T15
    T15 --> Mn
    W -.-> TM2 --> T13 --> T19 --> TM4 --> M4 --> C1 --> E2
```

## Zona waktu (v1.3, BR-WKT)

| Hal | Ketentuan |
|---|---|
| Acuan jam & tanggal | Zona waktu lapak (WIB/WITA/WIT): "besok", hari H, batas pemesanan, pengingat pembeli, rekap belanja, pengingat pedagang, jam serah terima |
| Penyimpanan | Tenggat dihitung dari jam setempat lapak lalu disimpan UTC saat Open PO dibuat |
| Pembeli beda zona | Jam ditampilkan dengan label zona lapak, mis. "Pesan sebelum 20.00 WITA", "Diambil Rabu 07.00–08.00 WITA" |
| Pengingat pembeli | Dikirim pada 17.00 waktu setempat **lapak**, teks menyebut zona bila zona pembeli berbeda |

## Pencegahan pesanan fiktif di proses ini

Open PO paling berisiko bagi pedagang karena pedagang **sudah belanja** sebelum pembeli datang.

| Risiko | Pencegahan | Aturan |
|---|---|---|
| Akun baru memesan banyak lalu menghilang | Pembeli baru maks 1 Open PO aktif, total ≤ Rp100.000 | BR-AMN-02 |
| Pedagang tidak tahu siapa yang bisa dipercaya | Rekam jejak pembeli tampil saat menerima Open PO dan di rekap belanja; pedagang bisa menelepon/WA dulu | UR-AMN-01, UR-PO-09 |
| Pembeli berubah pikiran tapi tidak memberi tahu | Pengingat H-1 pukul 17.00 dengan tombol *Batalkan* tanpa sanksi, **sebelum** rekap belanja dikirim | BR-PO-06, BR-PO-08 |
| Pembeli tidak datang di hari H | *Tidak Datang* dihitung untuk blokir otomatis; pedagang bisa memblokir pembeli dari lapaknya | BR-AMN-03, BR-AMN-04 |
| Pedagang tidak datang / membatalkan sepihak | Pembeli tidak membayar di muka; tingkat penyelesaian turun; pembeli bisa melapor | BR-AMN-06..08, BP-10 |

# SP-01 Sub-proses: Serah terima pesanan

Dipanggil oleh BP-05 (dari status DIPROSES), BP-06 (TERJADWAL, hari H), dan BP-07.
**Kebutuhan:** UR-PSN-06..10, UR-PO-06, UR-PO-10, UR-AMN-07 · **Aturan:** BR-PSN-06, BR-PSN-08, BR-PO-09, BR-AMN-03, BR-AMN-05 · **Status:** O12 (v1.5), O13–O16, tanda tidak datang §1.1 ([STATUS_FLOW §1](STATUS_FLOW.md) v1.5)

```mermaid
flowchart TB
    subgraph PD["Pedagang"]
        S(("Mulai: pesanan Sedang Disiapkan / Terjadwal hari H"))
        G0{"Pembeli sudah di depan gerobak?"}
        G1{"Metode?"}
        T1["Tekan Siap Diambil"]
        T2["Tekan Antar Sekarang, menuju titik antar (Lihat Rute membuka Google Maps)"]
        G2{"Barang diserahkan?"}
        T4["Terima bayaran, tekan Selesai"]
        T5["Tekan Tidak Datang / Tidak Ditemui"]
        Q1["Jawab: Sudah Selesai / Pembeli Tidak Datang"]
    end
    subgraph SY["Sistem"]
        M1>"🔔 Push ke pembeli: siap diambil + lokasi pedagang"]
        TM1(["⏱ pesanan.tunggu_ambil_menit, tombol Tidak Datang aktif"])
        M2>"🔔 Push ke pembeli: sedang diantar, posisi pedagang terlihat"]
        TMQ(["⏱ po.tanya_selesai_jam setelah jam serah terima (Open PO) / pesanan.tanya_selesai_menit setelah diterima (pesanan langsung)"])
        MQ>"🔔 Tanya pedagang: pesanan ini sudah selesai?"]
        T6["Status SELESAI; catat penjualan & rekam jejak pembeli"]
        M3>"🔔 Push ke pembeli: pesanan selesai"]
        E1((("Pesanan SELESAI")))
        T7["Status GAGAL; simpan posisi pedagang; stok kembali bila dihitung"]
        M4>"🔔 Push ke pembeli: ditandai tidak datang + tombol sanggah"]
        TM2(["⏱ amn.batas_sanggah_jam"])
        T8["Hitung tidak datang; blokir otomatis bila mencapai batas"]
        E2((("Pesanan GAGAL")))
        C2[["BP-10 Laporan masalah"]]
    end
    subgraph PB["Pembeli"]
        T9["Datang ke lokasi pedagang / tunggu di titik antar"]
        T10["Bayar tunai / transfer langsung"]
        G3{"Sanggah?"}
        T11["Tekan Saya sudah datang, laporkan"]
    end

    S --> G0
    G0 -->|Ya| T10
    G0 -->|Tidak| G1
    G1 -->|Ambil| T1 --> M1 --> T9 --> G2
    M1 -.-> TM1 -.-> T5
    G1 -->|Antar| T2 --> M2 --> T9
    G2 -->|Ya| T10 --> T4 --> T6 --> M3 --> E1
    G2 -->|Tidak| T5 --> T7 --> M4 --> G3
    G3 -->|Tidak| TM2 --> T8 --> E2
    G3 -->|Ya| T11 --> C2
    S -.-> TMQ --> MQ --> Q1
    Q1 -->|Sudah Selesai| T6
    Q1 -->|Tidak Datang| T7
```

**Catatan**
- Hanya pedagang yang menandai Selesai (Q12). Tidak ada perubahan status otomatis bila pedagang lupa; sistem hanya bertanya (PR-05).
- Selama sanggahan diproses, tanda *Tidak Datang* tidak dihitung untuk blokir (BR-AMN-05).

**Catatan PLAN-04 & PLAN-07 (keputusan 2027-01-02)** — alur di atas tetap; tidak ada status baru.

| Hal | Ketentuan | Rujukan |
|---|---|---|
| Pembeli menelepon minta batal setelah *Siap Diambil* / *Sedang Diantar* | Pedagang menekan tautan kecil **Batalkan pesanan** → alasan "Pembeli minta batal" → DIBATALKAN (O12 diperluas). Tidak perlu menunggu lalu menandai *Tidak Datang*; pembeli tidak mendapat tanda, nilai pedagang tidak turun. Stok kembali, posisi antar dihapus | KPT-178, STATUS_FLOW O12 |
| Pengingat "Sudah selesai?" pesanan langsung | TMQ untuk pesanan langsung = `pesanan.tanya_selesai_menit` (120 mnt) setelah *Terima*, sekali per pesanan; tombol *Tidak Datang* di pengingat hanya bila waktunya sudah boleh [04b] | KPT-180, PLAN-04 AT4-76 |
| Sanggah dari notifikasi | T11 dibuka dari tombol aksi notifikasi "Saya sudah datang, laporkan" (juga dari detail pesanan) | PLAN-07 AT7-37 |
| Keadaan tanda (T7 → T8) | T7 membuat tanda `MASA_SANGGAH`; tanpa sanggah → `BERLAKU` setelah `amn.batas_sanggah_jam` (T8); dengan sanggah → `DISANGGAH` sampai Admin memutuskan `BERLAKU` / `DIHAPUS` (BP-10). Atribut pesanan GAGAL, bukan status | KPT-206, STATUS_FLOW §1.1 |
| Hitung tidak datang (T8) | Hanya tanda `BERLAKU` yang belum terpakai; tanda yang sudah memicu satu blokir tidak dihitung lagi. Blokir kedua dst. masuk tinjauan Admin dan tetap berlaku selama ditinjau | KPT-191, KPT-192 |
| Tingkat penyelesaian | GAGAL (T7) tidak dihitung ke nilai pedagang kecuali tandanya dihapus Admin | KPT-177 |

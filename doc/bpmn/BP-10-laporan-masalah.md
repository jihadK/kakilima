# BP-10 Laporan masalah & sanggahan

**Kebutuhan:** UR-AMN-05..09 · **Aturan:** BR-AMN-03..09 · **Status:** Laporan masalah ([STATUS_FLOW §5](STATUS_FLOW.md))

Tujuan: bila terjadi sengketa (pesanan fiktif, tidak datang, dibatalkan sepihak), **kedua pihak punya jalan untuk membela diri** dan Admin memutuskan berdasarkan bukti yang tercatat otomatis.

```mermaid
flowchart TB
    subgraph PB["Pembeli"]
        S1(("Mulai: Laporkan Masalah pada pesanan, atau sanggah Tidak Datang"))
        P1["Pilih jenis masalah, tulis keterangan singkat, foto (opsional)"]
    end
    subgraph PD["Pedagang"]
        S2(("Mulai: Laporkan pembeli (iseng / alamat palsu)"))
        D1["Pilih alasan, keterangan singkat"]
    end
    subgraph SY["Sistem"]
        Y1["Buat laporan, status DIBUKA; lampirkan riwayat status, waktu, posisi pedagang"]
        G0{"Jenis = sanggah Tidak Datang?"}
        Y2["Tahan hitungan tidak datang pembeli sampai diputuskan"]
        M1>"🔔 Notifikasi ke Admin: laporan baru"]
        Y5["Status SELESAI_DITANGANI; jalankan tindakan"]
        M2>"🔔 Notifikasi hasil ke pelapor & pihak terlapor"]
        E1((("Laporan selesai")))
    end
    subgraph AD["Admin"]
        A1["Tinjau bukti: riwayat status, posisi pedagang, rekam jejak kedua pihak; hubungi bila perlu"]
        G1{"Keputusan"}
        A2["Hapus tanda tidak datang pembeli"]
        A3["Beri peringatan"]
        A4["Blokir pembeli / nonaktifkan pedagang"]
        A5["Tidak ada tindakan"]
    end

    S1 --> P1 --> Y1
    S2 --> D1 --> Y1
    Y1 --> G0
    G0 -->|Ya| Y2 --> M1
    G0 -->|Tidak| M1
    M1 --> A1 --> G1
    G1 --> A2 --> Y5
    G1 --> A3 --> Y5
    G1 --> A4 --> Y5
    G1 --> A5 --> Y5
    Y5 --> M2 --> E1
```

**Bukti otomatis yang tersedia untuk Admin (BR-AMN-09):** waktu setiap perubahan status, pelaku, posisi GPS pedagang saat menekan *Antar Sekarang* / *Tidak Ditemui* / *Selesai*, titik antar pembeli, serta rekam jejak kedua pihak.

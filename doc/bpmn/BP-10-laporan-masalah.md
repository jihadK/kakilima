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

## Catatan PLAN-07 (keputusan 2027-01-02)

Alur di atas tetap; status laporan tetap STATUS_FLOW §5, keadaan tanda tidak datang di STATUS_FLOW §1.1 (atribut pesanan, bukan status). Rincian di [PLAN-07](../project-plan/PLAN-07-anti-fiktif.md).

| Langkah | Ketentuan | Rujukan |
|---|---|---|
| P1 / D1 | Jenis laporan tetap **5** (tanpa "Lainnya"); keluhan lain lewat WhatsApp Admin. Foto opsional **maks. 3**, disimpan **privat** (hanya Admin, URL bertanda tangan). Batas membuat laporan `amn.batas_lapor_hari` (7 hari) sejak pesanan berakhir; sanggah tetap `amn.batas_sanggah_jam` (24 jam) | KPT-195, 196, 197 |
| Y1 | Bukti (riwayat status, posisi, titik antar, event sesi, rekam jejak) **disalin** ke laporan saat dibuat agar tidak hilang oleh retensi 90 hari | AT7-33 |
| Y2 | Sanggah mengubah tanda menjadi `DISANGGAH` seketika. Laporan yang belum diputuskan **tidak pernah** mengaktifkan tanda secara otomatis, berapa lama pun Admin belum memutuskan | KPT-200 |
| M1 | "Notifikasi ke Admin" = badge menu **Laporan** + kartu dashboard (tanpa push/email). Target penanganan **2 × 24 jam**, ditampilkan ke pelapor | KPT-200, K-10 |
| A1 | Status DITANGANI dimulai saat Admin menekan **Saya tangani**; Admin lain melihat nama penangan dan boleh mengambil alih dengan konfirmasi | AT7-40 |
| A2 | Hapus tanda → pesanan dihitung sebagai kegagalan pedagang; blokir otomatis yang dipicu tanda itu dibuka sistem bila sisa tanda pemicu < ambang. Tetapkan tanda → `BERLAKU` + evaluasi blokir | AT7-07, AT7-11 |
| A3 | Peringatan = notifikasi ke terlapor + catatan di rekam jejak versi Admin; tidak memengaruhi blokir otomatis maupun tampilan ke pihak lain | KPT-202 |
| A4 | Blokir pembeli dari keputusan laporan: 7 hari / 30 hari / sampai dibuka. Admin juga boleh memblokir langsung dari Detail pengguna (W07) tanpa laporan | KPT-199 |
| Blokir otomatis | Tanda yang sudah memicu satu blokir **dipakai sekali** (tidak dihitung lagi). Blokir kedua dst. (pembeli **pernah** diblokir) masuk tinjauan Admin dan **tetap berlaku** selama ditinjau | KPT-191, KPT-192 |
| M2 | Pelapor **selalu** diberi tahu hasil. Terlapor **hanya** diberi tahu bila ada tindakan terhadapnya (peringatan / blokir / nonaktif); pedagang tidak diberi tahu saat tanda dihapus | KPT-198 |
| Blokir oleh pedagang | Di luar laporan: pembeli yang diblokir pedagang menerima pesan netral tanpa notifikasi, tidak melihat kontak lapak itu; pedagang bisa membuka sendiri blokirnya | KPT-193, 194, 203 |
| Transparansi | Pembeli melihat catatan tidak datang miliknya (jumlah, kapan hangus, status blokir) di Akun | KPT-204 |
| Retensi | Laporan & bukti disimpan 1 tahun setelah selesai (ringkasan tetap); blokir & peringatan 1 tahun setelah berakhir | KPT-205 |

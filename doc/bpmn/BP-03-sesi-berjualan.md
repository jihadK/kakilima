# BP-03 Sesi berjualan, mode Keliling/Mangkal & pembaruan lokasi

**Kebutuhan:** UR-LOK-01..09, UR-NTF-04 · **Aturan:** BR-LOK-01..11 · **Status:** Sesi berjualan & mode jualan ([STATUS_FLOW §3, §3.1](STATUS_FLOW.md)) · **Versi:** v1.2 (review mockup R11–R15)

Pedagang cukup menekan **Mulai Jualan**. Selama berjualan, mode **Keliling | Mangkal** dapat diganti dengan satu ketukan (kontrol segmen). Tombol sesi: **Istirahat** ↔ **Lanjut**, dan **Berhenti Jualan** (ringkas "Berhenti").

```mermaid
flowchart TB
    subgraph PD["Pedagang"]
        S(("Mulai: tekan Mulai Jualan"))
        P1["Izinkan lokasi saat aplikasi dipakai (sekali saja)"]
        P2["Lembar Jualan di sini?: nama tempat terisi otomatis. Pilih Ya, mangkal di sini atau Saya keliling"]
        P3["Ketuk segmen Keliling atau Mangkal"]
        P4["Lembar Mangkal di sini?: nama tempat terisi otomatis, bisa diubah; patokan dan foto opsional. Tekan Ya, mangkal di sini"]
        P5["Izinkan lokasi sepanjang waktu (sekali, saat pertama memilih Mangkal)"]
        P6["Jawab notifikasi: Mangkal di Sini / Keliling / Berhenti Jualan"]
        P7["Istirahat / Lanjut"]
        P8["Tekan Berhenti Jualan"]
        G9{"Tetap berhenti?"}
    end
    subgraph SY["Sistem"]
        G1{"Akun TERVERIFIKASI?"}
        E0((("Tampilkan pesan: akun masih ditinjau")))
        G2{"Mode awal? (mode sesi terakhir; sesi pertama dari tipe lapak)"}
        G3{"Ada tempat tersimpan dalam radius mangkal?"}
        Y1["Pilih otomatis tempat terdekat, utamakan yang jadwalnya cocok"]
        Y3["Simpan tempat mangkal baru: nama, koordinat, patokan dan foto bila diisi"]
        YM["Mode MANGKAL: posisi = tempat mangkal; GPS berkala berhenti; pasang geofence radius lokasi.mangkal_radius_m"]
        G5{"Pertama kali memilih Mangkal?"}
        Y4["Izin latar ditolak: tanpa geofence; posisi dicek saat aplikasi dibuka dan saat pesanan masuk"]
        YK["Mode KELILING: lepas geofence; kirim posisi tiap 30 detik atau pindah 50 m (foreground service)"]
        Y2["Status BERJUALAN, tampil di peta sesuai mode"]
        M1>"🔔 Notifikasi ke pembeli yang memfavoritkan (rilis 2)"]
        EG{"⬠ Selama sesi berjualan"}
        G7{"Pilih mode?"}
        G4{"Tempat ini sudah tersimpan?"}
        TX(["⏱ Mangkal: keluar radius geofence"])
        N1>"🔔 Heads-up: Anda pindah tempat? [Mangkal di Sini] [Keliling] [Berhenti Jualan]"]
        G8{"⬠ Dijawab dalam lokasi.pindah_sembunyi_menit?"}
        Y5["Sembunyikan pin dari peta dan pencarian, tanpa hukuman; tampil lagi begitu dijawab"]
        TM1(["⏱ Keliling: lokasi.sembunyi_menit tanpa posisi baru"])
        Y6["Sembunyikan dari peta dan pencarian; tampil lagi otomatis saat posisi terkirim"]
        TM2(["⏱ Auto selesai: Keliling sesi.auto_selesai_menit tanpa posisi; Mangkal 60 menit setelah jadwal atau sesi.mangkal_maks_jam"])
        G6{"Ada pesanan aktif?"}
        Y7["Ingatkan: masih ada pesanan"]
        Y8["Status OFFLINE: sembunyikan posisi live, hentikan GPS dan geofence, ingat mode terakhir"]
        E1((("Sesi berakhir")))
    end

    S --> G1
    G1 -->|Tidak| E0
    G1 -->|Ya| P1 --> G2
    G2 -->|Keliling| YK
    G2 -->|Mangkal| G3
    G3 -->|Ya| Y1 --> YM
    G3 -->|Tidak| P2
    P2 -->|Ya, mangkal di sini| Y3
    P2 -->|Saya keliling| YK
    Y3 --> YM
    YM --> G5
    G5 -->|Ya| P5 --> Y2
    P5 -.->|Ditolak| Y4 --> Y2
    G5 -->|Tidak| Y2
    YK --> Y2
    Y2 --> M1 --> EG

    EG -.->|Hanya saat BERJUALAN| P3 --> G7
    G7 -->|Keliling| YK
    G7 -->|Mangkal| G4
    G4 -->|Ya| YM
    G4 -->|Tidak| P4 --> Y3

    EG -.-> TX --> N1 --> G8
    G8 -->|Ya| P6
    G8 -->|Tidak| Y5 --> P6
    P6 -->|Mangkal di Sini| G4
    P6 -->|Keliling| YK
    P6 -->|Berhenti Jualan| G6

    EG -.-> TM1 --> Y6 --> EG
    EG -.-> P7 --> EG
    EG -.-> TM2 --> Y8
    EG -.-> P8 --> G6
    G6 -->|Ya| Y7 --> G9
    G9 -->|Tidak| EG
    G9 -->|Ya| Y8
    G6 -->|Tidak| Y8
    Y8 --> E1
```

## Teks & tombol (sesuai mockup v2.2)

| Keadaan | Teks status | Tombol |
|---|---|---|
| OFFLINE | Tidak berjualan | **Mulai Jualan** (satu tombol besar) |
| BERJUALAN, Keliling | "Sedang keliling · lokasi terkirim baru saja" | Segmen [Keliling \| Mangkal], **Istirahat**, **Berhenti** |
| BERJUALAN, Mangkal | "Sedang mangkal di {nama tempat}" | Segmen [Keliling \| Mangkal], **Istirahat**, **Berhenti** |
| ISTIRAHAT | Istirahat | **Lanjut**, **Berhenti** (segmen tidak ditampilkan) |

## Parameter yang dipakai

| Parameter | Nilai awal | Dipakai |
|---|---|---|
| `lokasi.interval_kirim_detik` / `lokasi.jarak_kirim_meter` | 30 detik / 50 m | Kirim posisi Keliling |
| `lokasi.sembunyi_menit` | 10 menit | Keliling tanpa posisi baru → disembunyikan |
| `lokasi.mangkal_radius_m` | 150 m (min 100) | Geofence Mangkal; jarak pilihan otomatis tempat tersimpan saat Mulai Jualan |
| `lokasi.pindah_sembunyi_menit` | 5 menit | "Anda pindah tempat?" tidak dijawab → disembunyikan |
| `sesi.auto_selesai_menit` | 60 menit | Auto selesai sesi Keliling |
| `sesi.mangkal_maks_jam` | 12 jam | Auto selesai sesi Mangkal di tempat tanpa jadwal |

## Catatan

- Mode jualan adalah **atribut sesi**, bukan status (STATUS_FLOW §3.1). Mengganti mode tidak mengubah pesanan yang sedang berjalan.
- Berlaku untuk semua tipe lapak, termasuk Keduanya. Tipe lapak hanya menentukan mode awal sesi pertama dan label profil.
- Tiga tombol "Anda pindah tempat?" berbobot sama; tidak ada pilihan yang ditonjolkan.
- Menekan *Berhenti Jualan* dari notifikasi membuka aplikasi bila masih ada pesanan aktif (pengingat Y7).
- Bila izin lokasi latar ditolak (Y4) dan pemeriksaan saat aplikasi dibuka / pesanan masuk mendapati posisi di luar radius, pertanyaan "Anda pindah tempat?" tampil sebagai dialog di dalam aplikasi dengan tiga pilihan yang sama.
- Tidak ada penanda "lokasi usang": pedagang yang lokasinya tidak terbaru atau belum menjawab pertanyaan pindah tempat cukup tidak ditampilkan (PR-05).
- Keliling memakai foreground service dengan notifikasi permanen selama BERJUALAN; Mangkal hanya geofence. Pengiriman lokasi berhenti total saat OFFLINE (NFR-03).
- Sesi yang diakhiri sistem/Admin tidak membatalkan pesanan aktif.
- *(v1.3)* Jam jadwal mangkal dan auto-selesai berbasis jadwal memakai **waktu setempat lapak** (BR-WKT-02). Posisi pertama saat Mulai Jualan mengisi zona waktu lapak bila belum ada dan belum dikoreksi Admin.
- *(v1.3)* Setiap Mulai Jualan, sakelar "Bisa antar sekarang" kembali ke pengaturan lapak "Melayani antar" (BR-PSN-03).
- *(v1.3)* Parameter `lokasi.pindah_sembunyi_menit` dan `sesi.mangkal_maks_jam` sudah disetujui (R21).
- Tempat mangkal tersimpan + jadwal (opsional) ditampilkan ke pembeli sebagai "Biasanya di sini" (BP-04).
- *(PLAN-02, 2027-01-01)* **Keliling sementara (KPT-140):** bila mode awal Mangkal tetapi tidak ada tempat tersimpan dalam radius, sesi langsung berjalan sebagai Keliling (pin tampil, lokasi dikirim) sambil lembar "Jualan di sini?" ditampilkan; tidak dijawab / ditutup = tetap Keliling. Mulai Jualan tetap 1 ketukan (STATUS_FLOW §3.1 M0).
- *(PLAN-02)* **Pengingat sebelum auto selesai (KPT-143):** 10 menit sebelum sesi berakhir otomatis, pedagang menerima "Masih berjualan?" dengan [Masih jualan] [Berhenti]; tanpa jawaban sesi diakhiri sistem. Akhir otomatis Mangkal berjadwal = akhir jadwal + `sesi.auto_selesai_menit` (KPT-141); jadwal boleh melewati tengah malam (KPT-142).
- *(PLAN-02)* **Kembali ke radius = tidak pindah (AT2-43):** bila setelah keluar radius pedagang kembali ke dalam radius sebelum menjawab, pertanyaan "Anda pindah tempat?" ditarik otomatis tanpa event jawaban.
- *(PLAN-02)* **Info "Pembeli belum bisa melihat Anda" (KPT-144):** kartu sesi menampilkan baris kuning beserta cara memperbaikinya (Keliling: "Saya di sini sekarang"; Mangkal: jawab "Anda pindah tempat?"). Informasi untuk pedagang sendiri, bukan penanda usang bagi pembeli.
- *(PLAN-02)* Saat Istirahat mode Keliling, HP tetap mengirim lokasi; pin tetap tampil berlabel Istirahat (KPT-149).
- *(PLAN-02)* Admin dapat **Hentikan sesi** tanpa menonaktifkan lapak (KPT-145, BP-09); riwayat event sesi disimpan 90 hari, lokasi berkala tidak dicatat (KPT-146).
- *(PLAN-04, 2027-01-02)* **Pengingat Y7 = lembar H58:** Berhenti dengan pesanan aktif → "Masih ada {n} pesanan belum selesai" [Lihat pesanan] [Tetap Berhenti]; tanpa pesanan aktif tetap 1 ketukan tanpa dialog. Berhenti / Istirahat tidak mengubah pesanan; pesanan yang masih menunggu tetap bisa diterima sampai tenggatnya habis (KPT-176, PLAN-04 AT4-75).
- *(PLAN-04b)* **Mangkal saat mengantar (KPT-181):** selama ada pesanan Sedang Diantar, keluar radius geofence **tidak** memicu "Anda pindah tempat?" dan pin lapak tetap di tempat mangkal; pemeriksaan normal dilanjutkan 10 menit setelah pesanan antar terakhir selesai/batal. Posisi saat mengantar dikirim lewat foreground service yang sama dan hanya terlihat pembeli pesanan itu (PLAN-04 AT4-40..42).

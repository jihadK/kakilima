# BP-01 Registrasi pedagang (dibantu Admin / daftar sendiri)

**Kebutuhan:** UR-AKN-01..05, UR-ADM-03/04 · **Aturan:** BR-AKN-01 · **Status:** Verifikasi pedagang ([STATUS_FLOW §4](STATUS_FLOW.md))

Ada dua jalur. **Jalur A (utama)**: Admin mendaftarkan pedagang, langsung terverifikasi. Cocok untuk pedagang yang awam teknologi, misalnya didatangi petugas di pasar atau lokasi mangkal. **Jalur B**: pedagang mendaftar sendiri dan diverifikasi Admin.

```mermaid
flowchart TB
    subgraph AD["Admin"]
        SA(("Mulai A: Admin menemui / dihubungi pedagang"))
        A1["Isi data pedagang di portal: nomor HP, nama, nama usaha, kategori, keliling/mangkal, foto lapak, titik mangkal, opsi antar"]
        A2["Opsional: isikan katalog awal (nama, harga, foto)"]
        A9["Periksa data & dokumen"]
        G3{"Data valid?"}
        A10["Pilih alasan penolakan"]
    end
    subgraph SY["Sistem"]
        Y1["Buat akun, status TERVERIFIKASI"]
        M0>"🔔 Tampilkan tombol Kirim lewat WhatsApp: wa.me ke nomor pedagang, pesan terisi (tautan Play Store + cara masuk). Admin menekan kirim sendiri"]
        Y0["Isi zona waktu lapak otomatis dari titik mangkal (default WIB bila kosong); Admin bisa koreksi"]
        Y2["Kirim OTP"]
        G1{"OTP benar?"}
        E1((("Pedagang siap Mulai Jualan")))
        Y5["Simpan, status MENUNGGU_VERIFIKASI"]
        M1>"🔔 Notifikasi ke Admin: pedagang baru"]
        Y6["Status TERVERIFIKASI"]
        M2>"🔔 Notifikasi ke pedagang: disetujui"]
        Y7["Status DITOLAK"]
        M3>"🔔 Notifikasi ke pedagang: ditolak + alasan"]
    end
    subgraph PD["Pedagang"]
        P1["Pasang aplikasi, masukkan nomor HP"]
        P2["Masukkan kode OTP"]
        SB(("Mulai B: pedagang pilih Daftar Jadi Pedagang"))
        P3["Isi data minimal: nama usaha, kategori, keliling/mangkal, foto lapak, foto KTP"]
        P8["Perbaiki data"]
    end

    SA --> A1 --> A2 --> Y1 --> Y0 --> M0 --> P1 --> Y2 --> P2 --> G1
    G1 -->|Salah| P2
    G1 -->|Benar| E1
    SB --> P1
    G1 -.->|Jalur B, belum punya profil usaha| P3
    P3 --> Y5 --> M1 --> A9 --> G3
    G3 -->|Ya| Y6 --> M2 --> E1
    G3 -->|Tidak| A10 --> Y7 --> M3 --> P8 --> Y5
```

**Catatan**
- Jalur A tidak memerlukan foto KTP dari aplikasi; Admin bertanggung jawab atas kebenaran data yang diinput. Semua perubahan data oleh Admin dicatat "oleh Admin".
- Setelah login, Admin tetap dapat membantu mengubah katalog, titik mangkal, dan pengaturan lapak (BP-09).
- *(v1.3)* Tautan aplikasi dikirim **manual** oleh Admin lewat wa.me (Q14); tanpa QR code dan tanpa pengiriman otomatis. OTP dikirim lewat WhatsApp dengan cadangan SMS (Q13).
- *(v1.4, Q16/Q19)* Ada dua app. Tautan wa.me jalur A menunjuk ke **app Pedagang**. Jalur B (daftar sendiri) dilakukan di **app Pedagang**: login OTP → belum punya profil → langsung ke langkah pendaftaran. Pembeli di app Pembeli cukup diberi tautan "Jualan di KAKI LIMA" ke Play Store app Pedagang; akun (nomor HP) tetap sama. Alur & status verifikasi tidak berubah.
- *(v1.3)* Zona waktu lapak (WIB/WITA/WIT) diisi otomatis dari titik mangkal; jalur B dari zona HP saat mendaftar lalu diperbarui dari posisi pertama saat Mulai Jualan, kecuali sudah dikoreksi Admin (BR-WKT-01).
- OTP salah berkali-kali dibatasi oleh mekanisme keamanan standar (jeda kirim ulang), tidak menghentikan pendaftaran.
- Pembeli cukup login dengan nomor HP + OTP, tanpa verifikasi Admin.

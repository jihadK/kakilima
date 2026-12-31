# BP-09 Admin: pendampingan, moderasi & monitoring

**Kebutuhan:** UR-ADM-01..10 · **Aturan:** BR-AKN-01/02, tabel 5.1 parameter sistem

```mermaid
flowchart TB
    subgraph AD["Admin"]
        S(("Mulai: login portal admin"))
        G1{"Aksi?"}
        T0["Daftarkan pedagang baru"]
        T1["Verifikasi pedagang yang daftar sendiri"]
        TB["Dampingi pedagang: ubah katalog, titik mangkal, pengaturan lapak"]
        T2["Kelola kategori"]
        T3["Nonaktifkan / aktifkan pengguna, buka blokir"]
        T4["Tangani laporan masalah"]
        T5["Ubah parameter sistem"]
        T6["Lihat laporan & export Excel"]
    end
    subgraph SY["Sistem"]
        T7["Tampilkan dashboard: pedagang aktif, pesanan per status, antrian verifikasi, laporan terbuka, pedagang/pembeli perlu ditinjau"]
        C0[["BP-01 Jalur A"]]
        C1[["BP-01 pemeriksaan Admin"]]
        TBs["Simpan perubahan, catat oleh Admin"]
        M0>"🔔 Notifikasi ke pedagang: data lapak diperbarui Admin"]
        G2{"Pengguna adalah pedagang?"}
        T8["Hentikan sesi berjualan, sembunyikan dari pencarian"]
        M1>"🔔 Notifikasi ke pengguna"]
        C2[["BP-10 Laporan masalah"]]
        G3{"Nilai dalam rentang yang diizinkan?"}
        T9["Simpan parameter + riwayat; berlaku untuk transaksi baru"]
        T10["Tolak, tampilkan rentang yang diizinkan"]
        E1((("Selesai")))
    end

    S --> T7 --> G1
    G1 --> T0 --> C0 --> E1
    G1 --> T1 --> C1 --> E1
    G1 --> TB --> TBs --> M0 --> E1
    G1 --> T2 --> E1
    G1 --> T3 --> G2
    G2 -->|Ya| T8 --> M1
    G2 -->|Tidak| M1
    M1 --> E1
    G1 --> T4 --> C2 --> E1
    G1 --> T5 --> G3
    G3 -->|Ya| T9 --> E1
    G3 -->|Tidak| T10 --> T5
    G1 --> T6 --> E1
```

**Catatan**
- Pedagang yang dinonaktifkan tetap dapat menyelesaikan pesanan aktif (BR-AKN-02).
- *(v1.3)* Pendampingan termasuk mengoreksi **zona waktu lapak**. Portal menampilkan waktu sesuai zona lapak terkait dengan label WIB/WITA/WIT; angka "hari ini" di dashboard memakai zona Admin yang login (BR-WKT-05).
- *(v1.3)* Dashboard: sapaan memakai nama Admin yang login, kolom kanan (profil + tiga cincin + aktivitas) hanya di Dashboard, peta mini statis + "Buka peta" (R20).
- Dashboard menyorot pedagang dengan tingkat penyelesaian rendah (BR-AMN-07) dan pembeli yang terkena blokir berulang (BR-AMN-03).
- *(PLAN-02, 2027-01-01)* **Hentikan sesi (KPT-145):** di Detail pedagang (W05) Admin dapat menghentikan sesi berjualan **tanpa** menonaktifkan lapak (mis. pedagang menelepon karena lupa Berhenti Jualan). Ini S4 dengan pelaku Admin (STATUS_FLOW §3), tercatat audit `session.admin_stop`, pedagang menerima push `SESI_DIHENTIKAN_ADMIN`; pesanan aktif tidak dibatalkan. Langkah ini bagian dari TB (pendampingan), bukan T3.
- *(PLAN-02)* **Notifikasi ringkas M0 (KPT-147):** perubahan Admin pada katalog / tempat & jadwal / pengaturan lapak digabung menjadi satu push `LAPAK_DIPERBARUI_ADMIN` paling sering 1 per 10 menit; item terkait berlabel "Diubah Admin" di app.
- *(PLAN-02)* Nama usaha, kategori, dan tipe lapak hanya diubah lewat Admin (KPT-138); pedagang meminta lewat tombol WhatsApp Admin. Admin juga dapat menyembunyikan produk yang melanggar (UR-KAT-07, BP-02).

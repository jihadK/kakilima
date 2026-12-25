# KAKI LIMA — Proses Bisnis (BPMN)

Diagram ditulis dalam **Mermaid** agar bisa dibaca langsung di VS Code (ekstensi *Markdown Preview Mermaid Support*), GitHub, atau [mermaid.live](https://mermaid.live). Sumber: [USER_REQUIREMENTS.md](../project-plan/USER_REQUIREMENTS.md) v1.2 (v1.2: BP-03 mode Keliling/Mangkal & label Berhenti Jualan, BP-05 layar penuh pesanan baru & alamat pesanan diantar) · v1.3: BP-05 tawaran ambil sendiri & sakelar "Bisa antar sekarang", BP-01 tautan wa.me manual, BP-06/03/08/09 zona waktu lapak.

**Cara cepat melihat semua diagram:** buka `bpmn-viewer.html` di browser. Setelah mengubah file `.md`, buat ulang dengan `node doc/bpmn/build-viewer.mjs`.

## Daftar proses

| ID | Proses | Lane | File |
|---|---|---|---|
| — | Alur status (state machine) semua entitas | — | [STATUS_FLOW.md](STATUS_FLOW.md) |
| BP-01 | Registrasi pedagang (dibantu Admin / daftar sendiri) | Admin, Sistem, Pedagang | [BP-01-registrasi-pedagang.md](BP-01-registrasi-pedagang.md) |
| BP-02 | Kelola katalog & ketersediaan | Pedagang, Sistem | [BP-02-katalog-stok.md](BP-02-katalog-stok.md) |
| BP-03 | Sesi berjualan, mode Keliling/Mangkal & pembaruan lokasi | Pedagang, Sistem | [BP-03-sesi-berjualan.md](BP-03-sesi-berjualan.md) |
| BP-04 | Cari pedagang & lihat katalog | Pembeli, Sistem | [BP-04-cari-pedagang.md](BP-04-cari-pedagang.md) |
| BP-05 | Pesanan langsung (ambil / antar) | Pembeli, Sistem, Pedagang | [BP-05-pesanan-langsung.md](BP-05-pesanan-langsung.md) |
| BP-06 | Open PO & rekap belanja | Pembeli, Sistem, Pedagang | [BP-06-open-po.md](BP-06-open-po.md) |
| BP-07 | Request barang | Pembeli, Sistem, Pedagang | [BP-07-request-barang.md](BP-07-request-barang.md) |
| BP-08 | Pemantauan ketersediaan & barang laris | Pedagang, Sistem | [BP-08-laporan-stok.md](BP-08-laporan-stok.md) |
| BP-09 | Admin: pendampingan, moderasi & monitoring | Admin, Sistem | [BP-09-admin.md](BP-09-admin.md) |
| BP-10 | Laporan masalah & sanggahan (pencegahan pesanan fiktif) | Pembeli, Pedagang, Sistem, Admin | [BP-10-laporan-masalah.md](BP-10-laporan-masalah.md) |
| SP-01 | Sub-proses: Serah terima pesanan (dipakai BP-05, BP-06, BP-07) | Pembeli, Sistem, Pedagang | [SP-01-serah-terima.md](SP-01-serah-terima.md) |

## Legenda notasi

| Bentuk Mermaid | Elemen BPMN |
|---|---|
| `(( Mulai ))` lingkaran | Start event |
| `((( Selesai )))` lingkaran ganda | End event |
| `[ ... ]` kotak | Task |
| `{ ... }` belah ketupat | Exclusive gateway (XOR) |
| `{ ⬠ ... }` | Event-based gateway (menunggu kejadian mana yang lebih dulu) |
| `([ ⏱ ... ])` | Timer event (nilai dari parameter sistem, tabel 5.1) |
| `>🔔 ... ]` | Message / notifikasi push |
| `[[ ... ]]` | Call activity / sub-proses |
| Kotak berlabel (subgraph) | Lane |
| Garis putus-putus | Event yang dapat terjadi kapan saja selama menunggu (boundary/loop) |

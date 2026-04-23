# BPJS FKTP API — Rust

Konversi dari PHP (conf.php + index.php) ke Rust menggunakan Actix-web.

## Persyaratan

- Rust 1.82+ (https://rustup.rs)
- MySQL / MariaDB (database SIMRS Khanza)

## Cara Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

## Konfigurasi

```bash
cp .env.example .env
nano .env   # sesuaikan DB_HOST, DB_USER, dll
```

## Build & Jalankan

```bash
# Development
cargo run

# Production (lebih cepat)
cargo build --release
./target/release/bpjs-api
```

## Endpoint API

| Method | URL | Keterangan |
|--------|-----|------------|
| GET | `/auth` | Ambil JWT token |
| GET | `/antrean/status/{kodepoli}/{tanggal}` | Status antrian poli |
| GET | `/antrean/sisapeserta/{no}/{poli}/{tgl}` | Sisa antrian peserta |
| POST | `/antrean` | Daftar antrian baru |
| PUT | `/antrean/batal` | Batalkan antrian |
| POST | `/peserta` | Daftarkan pasien baru |

## Header yang dibutuhkan

```
x-username: [username dari tabel password_asuransi]
x-password: [password dari tabel password_asuransi]
x-token:    [JWT token dari endpoint /auth]
```

## Kompatibilitas

API ini **100% kompatibel** dengan aplikasi BPJS Mobile JKN.
SIMRS Desktop tidak perlu diubah — tetap baca/tulis langsung ke MySQL.

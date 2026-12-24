# CLI App

[![GitHub Repo](https://img.shields.io/badge/Github-Repo-yellow?logo=github)](https://github.com/rezaariel/CLI-Todo-Rust) [![Study Project](https://img.shields.io/badge/Study-Project-green)](https://github.com/rezaariel/CLI-Todo-Rust)

CLI to-do list sederhana yang saya buat untuk latihan dasar Rust: _parsing_ argumen terminal, _error handling_ pakai `Result` (sengaja tanpa `.unwrap()`), dan simpan data ke file JSON lokal.

## Penggunaan

```bash
cargo run -- add "belajar rust"
cargo run -- list
cargo run -- done 1
cargo run -- delete 1
```

Contoh output:

```text
$ cargo run -- list
[ ] 1.belajar rust

$ cargo run -- done 1
$ cargo run -- list
[x] 1.belajar rust

$ cargo run -- delete 1
$ cargo run -- list
this is empty
```

## Penyimpanan Data

Semua tugas disimpan otomatis di `~/.todos.json` dengan struktur seperti ini:

```json
[
  {
    "id": 1,
    "title": "belajar rust",
    "done": false
  }
]
```

## Crate yang Dipakai

- `clap` — handle argumen & subcommand CLI
- `serde` & `serde_json` — konversi struct `TodoItem` ke/dari JSON
- `dirs` — ambil path folder _home_ di OS masing-masing

## Catatan

Masih ada beberapa hal yang mau dirapikan nanti:

- Pembuatan ID sekarang masih pakai `todos.len() + 1`, jadi bisa bentrok kalau ada item yang dihapus lalu ditambah lagi.
- `add`, `done`, dan `delete` belum mengeluarkan pesan konfirmasi (termasuk kalau ID yang dicari tidak ketemu).
- Pewarnaan status `[x]` / `[ ]` di terminal biar lebih enak dibaca.

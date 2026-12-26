# Plugin Lantun

Plugin untuk [Lantun](https://github.com/abdullpg/lantun), pemutar musik desktop, beserta alat untuk
membuatnya. Folder ini sekaligus **daftar plugin** yang dibaca aplikasi: tanpa server, cukup
[`index.json`](index.json) dan berkas `.zip` di [`dist/`](dist).

| Plugin | Isinya | Izin |
|---|---|---|
| [Senja Studio](plugins/senja-studio) | tema, panel pengaturan, 5 suasana suara, penanda reff di lirik | tanpa internet dan berkas |
| [Info Artis](plugins/artist-info) | info artis dari MusicBrainz | internet (satu situs), tautan, berkas |
| [Sedang Diputar](plugins/now-playing) | salin judul lagu, lewati versi tertentu | pesan, salin, lewati |

## Tujuannya

Lantun tidak perlu memuat semua fitur yang mungkin diinginkan orang. Yang sifatnya selera (tema,
suasana suara, info tambahan, filter lagu) lebih pas jadi plugin: bisa dipasang yang mau, dibuat
siapa saja, dan diperbarui tanpa merilis ulang aplikasinya. Syaratnya satu: plugin tidak boleh jadi
pintu masuk malware. Karena itu ia jalan terkurung, wajib bertanda tangan, dan semua yang menjangkau
luar aplikasi harus kamu setujui dulu.

## Memasang

Di Lantun: **Ctrl+K → Plugin → Jelajah**, pilih, baca izinnya, pasang. Atau unduh `.zip` dari
[`dist/`](dist) lalu **Pasang dari .zip**. Hash tiap berkas ada di [`SHA256SUMS`](SHA256SUMS).

## Apa yang bisa dan tidak bisa dilakukan plugin

Kode plugin adalah modul WebAssembly **tanpa impor sama sekali**: ia tidak bisa menyentuh apa pun
sendiri. Ia menerima satu kejadian, menjawab, lalu dibuang. Aplikasi yang menjalankan jawabannya,
hanya untuk izin yang tertulis di `plugin.json`.

| Izin | Boleh | Kapan |
|---|---|---|
| `toast` | menampilkan pesan, dengan nama plugin di depannya | kapan saja |
| `copy` | menulis ke papan klip | hanya saat Anda menekan tombolnya |
| `skip` | melewati lagu (paling banyak 5 berturut-turut) | kapan saja |
| `player` | jeda, putar, lagu sebelumnya | hanya saat ditekan |
| `audio` | mengatur efek suara aplikasi; limiter pengaman tetap menyala | hanya saat ditekan |
| `lyrics` | membaca lirik yang tampil dan menambah baris di bawahnya | saat lirik tampil |
| `style` | CSS, gambar, font, dan variabel tema | selama aktif |
| `panel` | kontrol sendiri di Settings | saat dibuka |
| `network` | HTTPS ke situs di `hosts` | kapan saja, tercatat |
| `files` | membaca teks yang Anda pilih, menyimpan teks di tempat yang Anda pilih | hanya saat ditekan |
| `links` | meminta membuka halaman `https` | hanya saat ditekan, ditanya tiap kali |

`network`, `files`, dan `links` menjangkau luar aplikasi: Lantun memintanya disetujui tiga langkah,
dan mencatat setiap pemakaiannya di tab **Aktivitas**.

**Tidak akan pernah ada:** menjalankan program, JavaScript, HTML, akses akun atau kuki, atau membaca
berkas tanpa Anda pilih.

## Membuat plugin

Butuh [Rust](https://rustup.rs) dan `rustup target add wasm32-unknown-unknown`. Jalankan dari folder
`@lantun`:

```sh
cargo run -p lantun-pack -- keygen            # sekali saja: kunci tanda tangan Anda
cargo run -p lantun-pack -- new plugin-saya   # kerangka yang langsung jalan, di plugins/
cargo test                                    # tes
cargo run -p lantun-pack -- pack plugin-saya  # build, tanda tangani, jadikan dist/*.zip
cargo run -p lantun-pack -- all               # kemas semua, lalu tulis index.json
```

Kunci disimpan di `~/.lantun/publisher.key`, di luar repo. **Jangan pernah di-commit**, dan simpan
cadangannya: tanpa kunci itu Anda tidak bisa menerbitkan pembaruan, dan orang yang memegangnya bisa
menerbitkan atas nama Anda.

Susunan satu plugin:

```
plugins/nama-plugin/
  plugin.json      identitas dan izin
  Cargo.toml       (kalau berisi kode)
  src/             kode Rust, ikut dikemas agar bisa dibaca
  styles/*.css     (kalau mengubah tampilan)
  assets/          png, jpg, webp, woff2
  README.md, LICENSE
```

`plugin.json`:

```json
{
  "kind": "lantun-plugin",
  "api": 2,
  "id": "nama-plugin",
  "name": "Nama Plugin",
  "version": "1.0.0",
  "description": "Satu kalimat.",
  "author": "Anda",
  "permissions": ["toast", "network"],
  "hosts": ["api.example.com"],
  "styles": []
}
```

Kontraknya ada di [`sdk/src/lib.rs`](sdk/src/lib.rs): `Event` yang masuk, `Reply` yang keluar.
Plugin yang hanya tema (tanpa `Cargo.toml`) dicantumkan di `exclude` pada `Cargo.toml` folder ini.

CSS hanya boleh menunjuk berkas di dalam plugin (`url("assets/x.png")`). `@import`, alamat
internet, `image-set()`, dan sejenisnya ditolak.

## Daftar sendiri, tanpa server

1. Fork atau salin repo ini ke akun GitHub Anda (publik), dan beri nama daftar Anda di `list.json`.
2. Kemas dengan `cargo run -p lantun-pack -- all`.
3. Commit dan push `dist/`, `index.json`, `SHA256SUMS`.
4. Di Lantun: **Plugin → Sumber**, tempel alamat foldernya, misalnya
   `https://github.com/anda/data/tree/main/@lantun`.

Untuk pembaruan: naikkan `version`, kemas, `index`, push. Lantun tidak pernah memperbarui sendiri;
pengguna membaca izinnya lagi, dan hanya menerima pembaruan dari kunci yang sama.

Untuk menarik versi bermasalah dari daftar resmi: tulis hash isinya di `revoked.json`
(`["<hash>"]`), lalu `index` lagi.

## Lisensi

MIT.

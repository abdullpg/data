# Keamanan

## Yang dijaga aplikasi

| Ancaman | Penjagaan |
|---|---|
| Kode plugin menyentuh sistem | WebAssembly tanpa impor; batas kerja (fuel) dan memori |
| Skrip di jendela aplikasi | tidak ada JavaScript/HTML; hanya berkas jenis tertentu yang diterima |
| Zip jahat (path traversal, symlink, bom, nama perangkat Windows) | ditolak sebelum apa pun ditulis |
| Program yang menyamar | isi berkas harus cocok dengan namanya |
| CSS yang mengirim data | dibaca per token; hanya berkas milik plugin yang boleh dirujuk |
| Plugin diganti orang lain | wajib bertanda tangan Ed25519; pembaruan hanya dari kunci yang sama |
| Berkas diubah setelah disetujui | hash seluruh isi diperiksa tiap kali dijalankan |
| Unduhan diganti | hash SHA-256 dari daftar; zip harus cocok dengan izin yang tertulis di daftar |
| Akses ke jaringan lokal | hanya HTTPS ke nama yang disebut; alamat privat diblokir |
| Persetujuan dipalsukan oleh tema | CSS plugin dicabut saat dialog persetujuan; konfirmasi tautan memakai dialog sistem |

## Yang tidak bisa dijaga

- Tanda tangan membuktikan **siapa** pembuatnya, bukan bahwa niatnya baik.
- Plugin yang Anda beri `network` bisa mengirim apa yang dilihatnya ke situs yang disebut.
- Pemindai isi membantu membaca; ia bisa melewatkan sesuatu. Ini bukan antivirus.
- Kode sumber yang ikut dikemas tidak diverifikasi sama dengan modul yang berjalan.
- Celah di mesin WebAssembly, WebView2, atau Lantun sendiri tetap mungkin ada.

Kalau tampilan plugin membuat aplikasi susah dipakai: **Ctrl+Alt+Shift+P** mematikan semua plugin.

## Melapor

Temukan celah? Buka *security advisory* di repo ini, jangan issue publik.

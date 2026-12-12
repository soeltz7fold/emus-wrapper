# emuS

Wrapper desktop untuk [muse.ai](https://muse.ai), dibangun dengan
Tauri v2 (Rust + WebKitGTK). Target pertama Ubuntu, dengan arsitektur yang
disiapkan untuk multiplatform.

> **Disclaimer:** emuS adalah proyek pribadi dan **bukan aplikasi resmi
> Muse atau Meta**. Aplikasi ini hanya membuka muse.ai di jendela
> desktop; semua layanan, akun, dan data tetap milik Muse.

## Status

Dalam pengembangan aktif. Yang sudah terbukti jalan di Ubuntu 24.04:

- Jendela membuka muse.ai, login berhasil dan persisten setelah restart
- Ikon launcher dan taskbar dari foto profil emuS
- Konten remote tidak diberi izin native Tauri (`withGlobalTauri: false`, capability permission kosong)
- Aturan navigasi: muse.ai dan domain login tetap di aplikasi, tautan eksternal membuka browser default
- Single instance dan ukuran jendela diingat setelah restart
- Tray dengan menu Buka emuS, Tutup ke tray, Jalankan saat login, Muat ulang, dan Keluar
- Halaman offline lokal saat muse.ai tidak terjangkau, dengan tombol Coba lagi
- Autostart opsional, bawaan mati, terbukti membuka emuS setelah login GNOME

Uji MVP: chat, side chat, artifact, upload/download, kartu opsi, dan
shortcut terbukti jalan. Zoom hotkey, paste gambar, dan mic masih PR.
RAM aktif sebanding Chrome, belum terbukti lebih ringan.

Rencana berikutnya: keputusan optimasi RAM/CPU dan packaging `.deb`.

## Pengembangan

Prasyarat: Rust stable via rustup, Node.js, dan paket sistem Tauri
untuk Ubuntu (`libwebkit2gtk-4.1-dev` dan kawan-kawan).

```bash
npm install
npm run tauri dev
```

## Lisensi

[Apache-2.0](LICENSE)

Di Linux, DMABUF renderer WebKit dipareuman sacara standar sabab kabukti
leuwih hampang RAM dina mesin uji. Menu tray boga opsi **Suspend pas
nyumput**: sanggeus jendela nyumput 2 menit jeung aktivitas CPU sepi,
proses WebKit dibekukeun sangkan CPU nol; mun masih aya aktivitas,
suspend ditunda. Buka deui ti tray ngahurungkeun deui sacara otomatis.

## Install di Ubuntu

```bash
sudo apt install ./emuS_0.1.0-beta.1_amd64.deb
```

Paket `.deb` masang binary ka `/usr/bin/emus-wrapper`, launcher desktop,
jeung ikon sistem. Dependensi WebKitGTK, GTK, AppIndicator, jeung librsvg
dipasang ku apt.

Status: **beta**. Fitur inti jalan, tapi zoom hotkey, paste gambar ti
clipboard, jeung mic/dictation masih PR anu dipikanyaho di Linux/WebKitGTK.

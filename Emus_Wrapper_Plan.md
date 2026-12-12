# Emus_Wrapper_Plan

Status: **plan disetujui suL 2026-12-12** (termasuk revisi tray/autostart sejak awal, packaging `.deb` saja, repo publik saat stable launch, notifikasi nanti, ikon foto profil emuS, lisensi Apache-2.0). Build/prototipe belum dimulai dan menunggu approval eksplisit suL per tahap (mode plan).
Nama proyek dikunci suL 2026-12-12: **emus-wrapper** (menggantikan sebutan awal mus-native-ubuntu).
Lokasi: `~/DEVELOPMENT/emus-wrapper/` — standalone, tidak berbagi infrastruktur dengan proyek lain.

## Tujuan

emuS di Ubuntu terasa seperti aplikasi sendiri — ikon dan jendela sendiri, tidak campur tab Chrome, lebih ringan RAM-nya — tanpa mengubah kemampuan Mus, karena yang dibuka tetap muse.ai. Sekaligus jadi kendaraan suL belajar Rust dari latar TypeScript, satu konsep per fitur.

MVP harus membuktikan tiga hal. Kalau salah satunya gagal, fitur tambahan tidak ada gunanya:

1. Login awet setelah aplikasi ditutup dan dibuka lagi.
2. Kerja sehari-hari tidak kalah dari Chrome (chat, upload/download, approval, dictation).
3. RAM benar-benar lebih ringan, diukur jujur melawan tab Chrome dalam keadaan yang sama.

## Keputusan yang sudah dikunci

- **Teknologi:** Tauri v2. Core Rust, UI dirender WebView bawaan OS (WebKitGTK di Ubuntu). Bukan Electron (RAM setara Chrome), bukan GTK native dari nol (belum ada jalur API ke agen Mus pribadi).
- **Target pertama:** Ubuntu 24.04, GNOME Wayland, mesin suL sendiri.
- **Multiplatform disiapkan, tidak dikerjakan sekarang.** Arsitektur umum, hindari plugin khusus Linux di core, supaya Android bisa masuk fase berikutnya tanpa rewrite. Kotlin/Android ditunda sambil suL belajar Rust (keputusan 2026-12-12).
- **Nama "native" disimpan** untuk klien native sungguhan kelak. Proyek ini wrapper dan mengaku wrapper.
- **Token tidak berubah** oleh klien apa pun; dihitung di sisi server. Hemat token hanya mungkin dengan klien API sendiri, dan itu bukan Mus yang ini.
- **Skill pendamping:** `rust_development` (dibuat 2026-12-12) — best practice Rust edition 2024, bab Tauri v2, dan cara mengajar suL dari latar TypeScript.
- **Tray dan autostart ada sejak awal** (revisi suL 2026-12-12), sebagai opsi yang bisa diatur, bukan fitur tempelan belakangan.
- **Packaging hanya `.deb`** (revisi suL 2026-12-12). AppImage tidak dipakai — suL kurang sreg, dan untuk target Ubuntu `.deb` memang lebih stabil: terintegrasi package manager, dependensi sistem (WebKitGTK/GTK) dikelola apt, launcher dan ikon terdaftar rapi. AppImage membundel library sendiri yang bisa bentrok dengan library sistem dan integrasi desktopnya manual. Flatpak/Snap juga tidak sekarang: sandbox dan proses store menambah kerumitan yang tidak dibutuhkan wrapper ini. Konsekuensi jujurnya: `.deb` hanya untuk keluarga Debian/Ubuntu; distro lain urusan fase berikutnya (mis. `.rpm`) kalau memang ada kebutuhan.
- **Repo GitHub publik** seperti `stardesk-ubuntu-port` (revisi suL 2026-12-12): rencana `soeltz7fold/emus-wrapper`, tapi **baru dibuat ketika sudah stable launch setidaknya** (MVP terbukti stabil / rilis stabil pertama), bukan sekarang. Folder `.muse/` tetap di luar repo proyek (pola `.git/info/exclude` + script setup lokal), ter-backup lewat muse-docs.
- **Notifikasi nanti saja** (keputusan suL 2026-12-12): bukan MVP, dibahas lagi setelah stabil.
- **Ikon launcher dan tray memakai foto profil emuS saat ini** (keputusan suL 2026-12-12), biar ikonik dan konsisten dengan identitas emuS. Diuji keterbacaannya di ukuran tray kecil (16–24 px); avatar semi-pixel-nya dipertahankan, disederhanakan hanya kalau terbukti tidak terbaca.
- **Lisensi Apache-2.0 dikunci suL 2026-12-12**: tetap permisif seperti MIT, tapi ada perlindungan paten dan klausul merek dagang yang jelas — penting karena proyek ini memakai nama emuS dan harus tegas bukan aplikasi resmi Muse. File `LICENSE` Apache-2.0 dibuat bersama scaffold Tahap 1.

## Scope MVP (ramping)

Wajib ada:

- Shell Tauri v2 membuka muse.ai, judul jendela emuS, ikon sendiri, launcher `.desktop` yang bisa diklik dari GNOME.
- Sesi login awet setelah restart aplikasi; logout manual tetap bekerja dan benar-benar membersihkan sesi.
- Link eksternal membuka browser default. Navigasi di dalam aplikasi dibatasi ke muse.ai dan domain login yang benar-benar dibutuhkan — diuji terhadap alur login asli sebelum diperketat, karena allowlist yang terlalu sempit memutus redirect OAuth.
- Single instance (klik kedua memfokuskan jendela yang ada), jendela mengingat ukuran dan posisi terakhir, zoom Ctrl +/-/0.
- Upload file, download ke folder Downloads, copy-paste termasuk paste gambar, shortcut web (mis. Ctrl+K) tetap jalan.
- Halaman error lokal saat offline dengan tombol retry; pulih tanpa restart aplikasi.
- Izin native nol untuk situs remote. Tidak ada plugin shell/filesystem yang bisa diakses muse.ai.
- **System tray sejak awal:** ikon tray dengan menu Buka emuS dan Keluar; tombol tutup jendela menyembunyikan ke tray (perilaku bisa diatur), Keluar dari tray benar-benar mengakhiri aplikasi. Di GNOME ini bergantung dukungan AppIndicator — di mesin suL systray sudah terbukti jalan (Tailscale). Dependensi `libayatana-appindicator` dinyatakan di paket `.deb`.
- **Autostart sejak awal sebagai opsi:** toggle di menu tray, bawaan mati, pilihan tersimpan dan bertahan setelah restart. Menghidupkan autostart membuat entri autostart desktop; mematikannya menghapus entri itu. Pengaturan lokal (tray, autostart) disimpan di config dir aplikasi, terpisah dari sesi muse.ai.

Bukan scope MVP:

- Android/Kotlin, iOS/Swift, GTK native, mode offline, klien API sendiri, multi-account, build Windows/macOS.
- Global shortcut dan notifikasi desktop — kandidat v0.2 setelah MVP terbukti. Global shortcut di Wayland ada batasannya, jangan menghalangi MVP.
- Packaging selain `.deb` (AppImage/Flatpak/Snap) dan auto-update — `.deb` dibangun setelah MVP terbukti sebagai binary lokal, dibagikan lewat GitHub Releases repo publik, dipasang dengan `apt install ./emus-wrapper_<versi>_amd64.deb` supaya dependensi ikut terpasang. Updater butuh signing key yang tidak boleh masuk git.
- Mengoprek CSS/JS ke dalam muse.ai — rapuh dan risiko keamanan.

## Arsitektur

```text
emus-wrapper (binary Rust, Tauri v2)
├── Core Rust            jendela, aturan navigasi, single instance, state
├── WebView (WebKitGTK)  me-render muse.ai, sesi login di data dir WebView
└── Halaman lokal        error/offline saja, CSP ketat, tanpa izin native
```

- Situs remote tidak mendapat akses IPC Tauri sama sekali (tanpa `remote.urls` di capability mana pun). Di Linux/Android, Tauri tidak bisa membedakan iframe tertanam dari jendela utama, jadi grant remote di platform ini berbahaya.
- Capabilities least privilege: satu izin ditambah hanya saat fitur membuktikan butuh, granular dengan scope, dicabut saat fitur hilang.
- Plugin resmi Tauri lebih dulu (single-instance, window-state, opener). Plugin pihak ketiga diaudit seperti dependensi: maintenance, lisensi, izin yang diminta, dukungan platform.

Struktur folder rencana:

```text
emus-wrapper/
├── Emus_Wrapper_Plan.md     dokumen ini (milik repo proyek)
├── .muse/                  dokumentasi & memori proyek (ter-backup di muse-docs)
├── src/                     halaman lokal (error/offline), HTML/CSS/JS polos
└── src-tauri/               core Rust: Cargo.toml, tauri.conf.json, capabilities/, src/
```

## Persiapan mesin (terverifikasi 2026-12-12)

Kondisi mesin suL saat plan ini ditulis, diperbarui setelah Tahap 0 dikerjakan manual oleh suL 2026-12-12:

- Ubuntu 24.04.5 LTS, GNOME Wayland, RAM 31 GiB, disk bebas 34 GB (88% terpakai — jaga `target/` dan cache build, Android SDK kelak itu besar).
- `rustc`/`cargo` **sudah terpasang manual oleh suL 2026-12-12** via rustup resmi: rustc 1.100.1, cargo 1.100.1, rustfmt 1.11.0-stable, clippy 0.1.100, toolchain aktif `stable-x86_64-unknown-linux-gnu`.
- `libwebkit2gtk-4.1-dev` **sudah terpasang**, `pkg-config --modversion webkit2gtk-4.1` menjawab 2.52.6; `libgtk-3-dev` 3.24.41. Paket sistem Tauri v2 untuk Ubuntu:

  ```bash
  sudo apt update
  sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
    libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
  ```

- Node modern ada via nvm (v22.20.0 dan v24.22.3), tapi PATH non-interaktif menunjuk Node lama v10.16.0 di `/usr/local/bin` — hati-hati saat menjalankan perintah lewat SSH/tmux, pastikan Node nvm yang terpakai.
- Folder proyek belum ada sebelum plan ini; dibuat bersamaan dengan dokumen ini.

Tahap 0 selesai dikerjakan manual oleh suL 2026-12-12 dan terverifikasi. Pin `rust-toolchain.toml` diputuskan suL 2026-12-12: channel `stable` dengan komponen `rustfmt` dan `clippy`, tanpa unduhan toolchain tambahan; versi terpasang saat itu 1.100.1 tercatat di plan ini.

## Tahapan kerja

Setiap tahap: preview dulu, approval suL, eksekusi, verifikasi dengan bukti, lalu penjelasan konsep Rust-nya. Pane CLI `mus:muse` selalu diberi info tujuan pekerjaan sejak awal (aturan suL 2026-12-12).

### Tahap 0 — Persiapan toolchain

Pasang rustup + komponen `rustfmt`/`clippy`, paket sistem Tauri, pin `rust-toolchain.toml`.
Konsep Rust: Cargo, crates, edition. Beres bila: `rustc --version`, `cargo --version`, dan `pkg-config --modversion webkit2gtk-4.1` semua menjawab, dan suL bisa menjelaskan beda `Cargo.toml` vs `package.json`.

### Tahap 1 — Shell dasar

Scaffold Tauri v2 selesai manual oleh suL 2026-12-12 (create-tauri-app 4.7.5, template vanilla-ts, identifier `io.github.soeltz7fold.emus-wrapper`, edition 2024), dipindah ke folder proyek tanpa menimpa plan/dokumentasi, `.gitignore` dilengkapi aturan rahasia, `npm install` bersih 0 vulnerabilities, dan jendela pertama berhasil launch menampilkan template Tauri (bukti screenshot suL). Ukuran build awal: `src-tauri/target/` 3,6 GB, disk bebas tersisa 29 GB. Jendela membuka muse.ai selesai manual oleh suL 2026-12-12: `url https://muse.ai`, judul emuS, 1200x800, `withGlobalTauri: false`, login berhasil di dalam wrapper (bukti screenshot, chat ini tampil di jendela emuS). Catatan jujur RAM: pengukuran PSS proses aplikasi saat dev debug sekitar 1,13 GB (dua WebKitWebProcess 761+253 MB, proses utama 73 MB, network 40 MB) — jauh di atas estimasi awal, perlu diukur ulang saat idle, build release, dan dibandingkan tab Chrome pada chat yang sama sebelum mengklaim lebih ringan. Ikon dari foto profil emuS selesai 2026-12-12: sumber 1024x1024 dari avatar aktif, `tauri icon` menghasilkan semua ukuran, ikon jendela dipasang dari Rust (`set_icon` + feature `image-png`, edit Rust pertama suL), productName emuS, launcher `.desktop` tampil berikon emuS dan ikon taskbar dev akhirnya cocok setelah desktop entry tambahan nama binary/productName dibuat (GNOME Wayland mencocokkan app_id ke nama file .desktop, bukan ikon jendela). Penyempurnaan ikon atas permintaan suL 2026-12-12: sudut rounded radius 225/1024 transparan dan background hawuk haneut (216,213,208) agar tidak mencrang, diganti dengan flood fill dari sudut agar kaos putih karakter tidak ikut berubah. Masalah sinkron ikon yang ditemui dan pelajarannya: (1) file ikon sudah benar rounded tetapi taskbar tetap kotak karena cache ikon GNOME menyimpan ikon lama — diatasi dengan menyalin ikon ke nama file baru `~/.local/share/icons/emus-icon-rounded.png` dan mengarahkan `Icon=` desktop entry ke sana; (2) tiga desktop entry diagnosis membuat launcher emuS muncul tiga — dua dihapus atas keputusan suL, tersisa `emus-wrapper.desktop` untuk dev; (3) saat versi `.deb` dipasang nanti, desktop entry lokal `~/.local/share/applications/emus-wrapper.desktop` dan ikon lokalnya wajib dihapus agar tidak membayangi launcher resmi hasil install sistem. Tes login persisten lolos 2026-12-12: setelah Ctrl+C dan `npm run tauri dev` lagi, muse.ai terbuka otomatis tanpa login ulang. `LICENSE` Apache-2.0 (202 baris) dan README disclaimer selesai manual oleh suL 2026-12-12. Git lokal proyek dibuat manual oleh suL 2026-12-12 dengan `.muse/` di `.git/info/exclude`, identitas commit lokal akun pribadi, daftar staged diverifikasi 77 file tanpa `node_modules/`, `dist/`, `src-tauri/target/`, `.env`, atau file kunci; commit pertama `5781c2c` (`feat: initial emuS desktop wrapper`) dan working tree bersih. Belum ada remote GitHub dan belum ada push. Dengan itu Tahap 1 shell dasar selesai; pengukuran RAM idle/release melawan tab Chrome tetap pekerjaan Tahap 5, bukan klaim yang sudah terbukti.
Konsep Rust: `fn main`, struct + impl, modules. Beres bila: aplikasi terbuka dari launcher GNOME, login berhasil, dan suL bisa menunjuk dari mana judul jendela dan URL berasal lalu mengubahnya sendiri.

### Tahap 2 — Aturan navigasi

Allowlist muse.ai + domain login, link eksternal ke browser default, uji alur login asli.
Konsep Rust: `enum`, `match`, `Option`, `Result`, operator `?`. Beres bila: suL bisa memprediksi URL mana yang tinggal di dalam dan menambahkan domain sendiri; login tidak putus.

Status: selesai manual oleh suL 2026-12-12. Observasi 2A pada login asli menemukan host halaman utama `muse.ai`, `auth.muse.ai`, `www.facebook.com`, `www.instagram.com`, dan `auth.meta.com`; Stripe, pixel Facebook, dan DoubleClick muncul sebagai frame. Karena `on_navigation` Tauri/WebKitGTK tidak membedakan iframe dari halaman utama, policy dipisah: frame http/https diizinkan agar embed tidak rusak, halaman utama diperiksa lewat `on_page_load`, popup eksternal dibuka ke browser default, dan popup muse.ai/auth dibuat sebagai jendela anak dengan handler yang sama. Policy enum di `src-tauri/src/navigation.rs` diuji 4 unit test, `cargo clippy --all-targets --all-features -- -D warnings` bersih, capability permission dikosongkan, command template `greet` dan registrasi plugin opener dipindahkan dari jalur JavaScript. Uji GUI: tautan Example Domain lewat link shim `l.meta.ai` terbuka di Chrome sesuai jumlah klik suL, emuS tidak ikut pindah, lalu logout/login ulang melewati rantai auth dan kembali ke muse.ai. Log hanya mencatat skema + host, tanpa path/query.

### Tahap 3 — Single instance, window state, tray, autostart

Klik kedua memfokuskan jendela lama, ukuran/posisi jendela diingat, ikon tray dengan menu Buka/Keluar dan toggle autostart + perilaku tutup-ke-tray, pengaturan lokal tersimpan.
Konsep Rust: ownership, borrowing, state, registrasi plugin, membaca/menulis config lokal. Beres bila: suL bisa menjelaskan kenapa peluncuran kedua tidak membuat jendela baru, tray dan autostart bekerja di GNOME mesinnya, dan pilihan pengaturan bertahan setelah restart.

Status: selesai manual oleh suL 2026-12-12 dalam tiga checkpoint. 3A single instance + window state (`tauri-plugin-single-instance` 2.5.5, `tauri-plugin-window-state` 2.5.1): peluncuran kedua tidak membuat jendela baru dan ukuran jendela terpulihkan sama; posisi kembali ke tengah karena `.window-state.json` menyimpan x:0,y:0, keterbatasan GNOME Wayland yang tidak memberi posisi absolut ke aplikasi, flag POSITION dipertahankan untuk X11/Windows/macOS. 3B tray + settings: modul `settings.rs` dengan default `close_to_tray: true`, simpan atomik lewat file sementara + rename, 3 unit test; menu tray Buka emuS / Tutup ke tray / Keluar, check/uncheck sesuai perilaku dan bertahan di `settings.json`, Keluar menghentikan aplikasi sungguhan. 3C autostart (`tauri-plugin-autostart` 2.7.0): menu Jalankan saat login, bawaan mati, keadaan centang dibaca dari sistem autostart bukan settings.json; menghidupkan membuat `~/.config/autostart/emuS.desktop` menunjuk binary dev, mematikan menghapusnya, dan setelah logout/login GNOME emuS terbuka otomatis. Clippy `-D warnings` bersih dan total 7 test lolos di tiap checkpoint. Catatan packaging: setelah `.deb` dipasang, toggle autostart harus dimatikan-dihidupkan lagi agar file autostart menunjuk binary sistem, bukan `target/debug`.

### Tahap 4 — Halaman error offline

Halaman lokal + retry, CSP ketat, tanpa izin native.
Konsep: konten lokal vs remote, capabilities. Beres bila: jaringan dimatikan → halaman error muncul → jaringan hidup → retry pulih tanpa restart.

Status: selesai manual oleh suL 2026-12-12 dalam dua checkpoint. 4A halaman offline lokal disajikan Rust lewat protokol khusus `emus://localhost/offline`, tertanam di binary, CSP ketat, tanpa JavaScript dan tanpa izin native; uji GUI membuktikan halaman muncul dan tombol Coba lagi kembali ke home chat. Pelajaran: handler frame juga harus mengizinkan tepat path offline karena `on_navigation` tidak membedakan halaman utama dari iframe, dan field `url_offline` tidak boleh ditambahkan ke `tauri.conf.json` karena ditolak Tauri sebagai unknown field. 4B deteksi keterjangkauan `muse.ai:443` sebelum jendela utama dibuka memilih muse.ai atau halaman offline, menu tray Muat ulang memakai API resmi Tauri, dan tombol Coba lagi melewati jalur lokal `emus://localhost/retry` yang memeriksa jaringan lagi sebelum meta refresh ke muse.ai agar tidak nyangkut di halaman error DNS WebKit; redirect HTTP 302 dari protokol khusus tidak dituruti WebKitGTK, terbukti dari log retry reachable=true tanpa navigasi. Handler protokol dibuat asynchronous dengan thread terpisah setelah uji GUI menunjukkan pemeriksaan DNS di thread utama membuat GNOME menampilkan dialog Force Quit; setelah perbaikan tidak ada Force Quit. Clippy `-D warnings` bersih, 8 test lolos. Bila jaringan putus di tengah chat, emuS tidak memaksa pindah ke halaman offline; muse.ai menangani reconnect sendiri.

### Tahap 5 — Uji bukti MVP

Checklist manual di mesin suL: login awet setelah restart, chat streaming, pindah side chat, buka artifact, upload/download, paste gambar, approval card, dictation/mic, shortcut web, zoom, tray (tutup ke tray, buka lagi, keluar dari tray), autostart hidup/mati, logout bersih.
Ukur RAM: PSS dari `/proc/<pid>/smaps_rollup` untuk seluruh pohon proses, idle setelah login dan saat chat aktif, melawan tab Chrome dalam keadaan sama. Target uji: minimal 30% lebih ringan — target untuk dibuktikan, bukan janji. Metode ditulis bersama angkanya.
Beres bila: tiga bukti MVP di atas lulus atau kegagalannya tercatat jujur dengan sebabnya.

Status: uji Tahap 5 selesai 2026-12-12. Bagian otomatis: clippy bersih, 8 unit test lolos, build release 5 menit 35 detik, binary 6,4 MB, RAM idle segar total PSS 534,6 MB. Checklist manual bersama suL: chat streaming bertahap lolos, pindah side chat lolos, artifact lengkap/tabel jelas/scroll aman, upload file lolos, download ke folder Downloads lolos, kartu opsi bisa diklik, shortcut Ctrl+K membuka dialog. Tiga PR tercatat dan ditunda atas keputusan suL: zoom hotkey (butuh izin core:webview:allow-set-webview-zoom, config zoomHotkeysEnabled false), paste gambar (WebKitGTK 2.52.6 membuang gambar dari paste event), mic/dictation (enable-media-stream mati + handler izin menolak). Pengukuran aktif setelah chat panjang dimuat: emuS release total PSS 928,3 MB dengan CPU sampel 10 detik sekitar 55% (WebKitWebProcess 830,9 MB/42,7%, proses utama 67,0 MB/12,5%); Chrome keseluruhan 982,3 MB PSS dan CPU 28,7% untuk semua tab/prosesnya. Kesimpulan jujur: target minimal 30% lebih ringan dari Chrome TIDAK terbukti; emuS unggul di ukuran binary dan rasa aplikasi desktop, tetapi RAM aktif sebanding dan CPU WebKitGTK lebih tinggi. Optimasi RAM/CPU adalah pekerjaan terpisah yang butuh keputusan suL.

### Tahap 6 — Setelah MVP (belum disetujui)

Kandidat v0.2: notifikasi desktop, global shortcut, packaging `.deb` untuk rilis publik lewat GitHub Releases, auto-update bertanda tangan, lalu Android sebagai fase eksperimen. Masing-masing butuh keputusan suL sendiri. Catatan rilis publik: binary dibangun di Ubuntu 24.04 menargetkan keluarga Debian/Ubuntu modern; kalau kelak ingin mendukung basis lebih tua, build di baseline tertua yang didukung (glibc) lewat CI.

## Gerbang verifikasi

Sebelum pekerjaan Rust disebut beres, jalankan dan laporkan keluaran aslinya:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo build --release
```

Logika yang bisa rusak tanpa GUI (kebijakan navigasi, parsing konfigurasi) diuji unit test. Perilaku GUI diuji manual di mesin suL. `unwrap`/`expect` dilarang di jalur produksi; `unsafe` dilarang tanpa argumen keamanan tertulis dan approval suL.

## Risiko dan mitigasi

- **Login/OAuth di WebView** bisa berbeda dari Chrome (popup, redirect, cookie pihak ketiga). Mitigasi: uji alur login asli di tahap 1–2 sebelum fitur lain; allowlist disesuaikan dari bukti, bukan tebakan.
- **WebKitGTK bukan Chrome**: mic/dictation, paste gambar, download bisa punya quirks. Mitigasi: masuk checklist tahap 5; yang gagal dicatat, tidak ditambal dengan injeksi JS ke muse.ai.
- **muse.ai berubah** di masa depan bisa memutus wrapper. Mitigasi: shell setipis mungkin, tidak bergantung pada struktur DOM muse.ai.
- **Sesi login di data dir WebView**: kalau laptop hilang, sesi ikut. Mitigasi: logout bersih teruji; kunci aplikasi (biometrik/password) kandidat v0.2.
- **Disk 88% terpakai**: `target/` Rust dan cache bisa membengkak. Mitigasi: pantau ukuran, `cargo clean` berkala, Android SDK tidak dipasang sebelum fase Android disetujui.
- **Branding**: aplikasi ini bukan aplikasi resmi Muse. Nama tampil emuS, ikon buatan sendiri, tidak meniru identitas resmi; distribusi publik butuh keputusan dan peninjauan tersendiri.

## Keputusan yang masih terbuka

- Global shortcut masuk v0.2 atau tidak sama sekali. Notifikasi sudah diputuskan: nanti saja, setelah stabil.
- Repo publik `soeltz7fold/emus-wrapper` dibuat saat stable launch setidaknya, setelah `.gitignore` terverifikasi dan akun tujuan dipastikan akun pribadi. Push selalu gerbang konfirmasi suL.

## Aturan kerja proyek ini

- Mode plan: preview/ringkasan dulu, approval eksplisit suL sebelum build/deploy.
- Standalone per proyek: folder, dependensi, dan artefak milik proyek ini sendiri.
- Transparansi CLI: pane `mus:muse` diberi info tujuan sejak awal, diff/isi file ditampilkan sebelum disalin, ringkasan polos di akhir.
- Git hygiene: `.gitignore` diverifikasi sebelum commit pertama; commit lokal boleh sebagai checkpoint dan dilaporkan; push tidak pernah diam-diam.
- Belajar sambil jalan: satu konsep Rust per fitur, dipetakan ke TypeScript, error compiler diterjemahkan dulu baru diperbaiki.

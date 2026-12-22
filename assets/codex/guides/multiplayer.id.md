# Multipemain

Ada empat cara bermain bersama orang lain. Yang membedakannya adalah mesin tempat dunianya berjalan:

| Cara bermain | Tempat dunia berjalan | Cara orang lain bergabung |
|---|---|---|
| **Buka duniaku untuk teman** | Komputermu | Sebuah kode |
| **Server** | Mesin orang yang menjalankannya | Sebuah alamat |
| **Realm** | Mesin rustcraft, untukmu dan anggotamu | Pemiliknya menambahkanmu |
| **Server resmi** | Mesin rustcraft, untuk semua orang | Satu klik |

Semuanya kecuali yang pertama dibuka dari **Multipemain** di menu utama, yang punya dua tab: *Server* dan *Realm*. Server yang menerima siapa saja tidak memerlukan akun; ketiga yang lain memerlukan akun rustcraft.

## Nama dan skin-mu

Tanpa akun kamu bermain sebagai Player, dan dunia main sendirimu menyimpan inventaris dan posisimu, baik kamu masuk akun maupun tidak. Kalau sudah masuk, pemain lain melihat nama akunmu. Tombol dengan namamu di menu utama membuka akunmu.

Tombol **Skin** di bawah model di menu utama memilih salah satu skin bawaan game; menggantinya memerlukan akun. Untuk memakai skin sendiri, jatuhkan PNG 64x64 ke jendela selagi layar Skin terbuka. Pemain lain melihat skin-mu, termasuk yang diimpor.

## Bergabung ke server

1. Buka **Multipemain**, lalu tab *Server*.
2. Tekan **Tambah server** (Ctrl+N), beri nama dan alamatnya: nama host atau alamat IPv4, dengan atau tanpa port, misalnya play.example.com atau 10.0.0.2:8000. Tanpa port, 8000 yang dipakai.
3. Pilih servernya dan tekan **Gabung** (Enter).

Tiap server menampilkan statusnya: *Online* dengan pemainnya (misalnya 3 / 20) dan latensinya, *Offline*, *Host tidak dikenal*, *Alamat salah*, atau *Tidak cocok* (versi game yang lain). Server yang tertulis Offline mungkin tetap bisa dimasuki: bisa jadi ia hanya menyembunyikan port statusnya. Pakai panah Atas dan Bawah untuk memilih server, Del untuk menghapusnya, F5 untuk menyegarkan daftar, dan Esc untuk kembali.

Server hanya dijangkau lewat IPv4.

### Kalau gagal bergabung

| Pesan | Yang harus dilakukan |
|---|---|
| Tidak bisa menjangkau "…" | Server tidak menjawab dalam 10 detik. Periksa apakah ia berjalan dan kedua port UDP-nya terbuka. |
| "…" memakai versi lain | Bergabunglah dengan versi rustcraft yang sama dengan server. |
| "…" penuh | Server tidak punya tempat untuk pemain lain. Coba lagi nanti. |
| "…" menolakmu | Paling sering, pemain dengan namamu sudah ada di server: masuk ke akunmu, atau coba lagi nanti. |
| Namamu tidak diterima | Server menolak nama yang kamu pakai bermain. |
| Koneksi ke "…" terputus, "…" berhenti | Server berhenti menjawab, atau dimatikan. |
| Terputus dari "…" | Server mengeluarkanmu, dan menyebutkan alasannya: kamu dikeluarkan atau diblokir, atau kamu tidak ada di daftar putihnya. |

## Akun

Kamu tidak perlu akun untuk main sendiri atau di server yang menerima siapa saja. Game hanya memintanya saat ada yang memerlukannya: bergabung ke server resmi atau sebuah server, membuka daftar teman, atau mengganti skin-mu. Jendela akun lalu memasukkanmu atau membuat akunnya, dan melanjutkan yang kamu minta. Kamu juga bisa membukanya dari tombol namamu di menu utama:

- **Buat akun**: nama pengguna dari 3 sampai 20 huruf, angka, atau _, dan kata sandi minimal 10 karakter. Game lalu menampilkan **kode pemulihan, sekali saja**. Catat: hanya itu jalan kembali ke akunmu kalau kamu lupa kata sandinya.
- **Masuk**: sebuah sesi bertahan 90 hari setelah terakhir dipakai. Launcher dan rustcraft.dev masuk ke akun yang sama.
- **Lupa kata sandi?**: nama penggunamu, kode pemulihan, dan kata sandi baru.
- **Keluar**, dari jendela yang sama.

Di server yang menerima siapa saja, kamu adalah pemain yang berbeda saat masuk akun dan saat tidak, masing-masing dengan inventaris dan posisinya sendiri.

## Mengundang teman

Sebuah dunia Main Sendiri menampung sampai 4 teman, bahkan saat tidak ada dari kalian yang bisa membuka port, misalnya di jaringan 4G ponsel.

- Di menu game duniamu, buka **Teman** lalu nyalakan **Buka duniaku untuk teman**: kamu mendapat kode seperti K7Q-4PM, yang disalin oleh **Salin kode**. Mematikannya, atau keluar dari dunia, mengakhiri undangan.
- Temanmu menekan **Gabung ke teman** di layar Multipemain dan mengetik kodenya.
- Dunianya tetap di komputermu: ia hanya ada selama kamu bermain. Siapa pun yang punya kodenya bisa bergabung, jadi berikan hanya kepada teman.

## Realm

Realm adalah dunia yang terus dijalankan rustcraft untukmu dan anggotamu: ia tetap ada bahkan saat kamu pergi. Tab *Realm*, setelah kamu masuk, mendaftar realm yang kamu miliki atau ikuti sebagai anggota. Kamu tidak perlu server maupun port terbuka.

- **Gabung** menyalakan realm yang berhenti, menunggunya sampai satu menit, lalu bergabung. Anggota mana pun bisa menyalakan realm.
- Hanya pemilik, operator, dan anggota yang bisa bergabung. Pemilik menambahkan pemain lewat nama pengguna (**Anggota**), menjadikan mereka operator atau anggota biasa lagi, dan menghapus mereka.
- **Buat realm** (nama, seed opsional, mode game, kesulitan, jenis dunia) hanya untuk akun yang diberi hak; tanyakan kepada pengelola server rustcraft.
- **Berhenti** menyimpan dan menghentikan realm. **Hapus** mengeluarkannya dari daftarmu; file-nya disimpan selama 30 hari.
- Realm yang tidak dimainkan siapa pun selama 10 menit menyimpan dan berhenti sendiri. rustcraft menjalankan 3 realm sekaligus: kalau semuanya terpakai, coba lagi nanti.

## Server resmi

**Server resmi**, di bagian atas tab *Server*, adalah server mini-game untuk umum: masuk ke akun rustcraft-mu dulu. Kamu tiba di **Le Brasier**, pulau hijau di atas awan; alas lompat membawamu ke pulau kecil tiap game dan kembali, dengan namanya mengambang tinggi di atasnya. Tiap pulau kecil punya portal gamenya, dan tuan rumahnya menampilkan kartu game itu dengan klik kanan. Lewati sebuah portal, atau ketik */play <game>*.

**Bersama teman.** Ketik */party invite <name>*; temanmu mengetik */party accept*. Yang mengundang memimpin: saat pemimpin memasuki portal, seluruh grup pergi ke game yang sama. Di ruang tunggu, */start* dari semua orang melewati hitungan mundur, dan **Main lagi** di layar hasil membuat kalian tetap bersama.

**Profilmu.** Tekan **J**, atau ketik */profile*: levelmu, serpihanmu, dan rekormu.

**Pemain AI.** Saat sedikit orang yang online, pemain yang dikendalikan AI bisa mengisi game dan meramaikan Le Brasier. Mereka tidak mendapat hadiah dan tidak muncul di peringkat mana pun; hadiahmu sendiri tidak berubah.

| Game | Berdua |
|---|---|
| Replika | Tiru lima model di alasmu sendiri; total terbaik menang. |
| Tembok | Hindari tembok berdampingan; dua ronde yang dimenangkan memenangkan game. |
| Runtuh | Bertahan di atas lantai salju yang runtuh di bawah kakimu, tiga ronde. |
| Labirin | Balapan di lintasan melawan hantu satu sama lain. |
| Celah | Buat jembatan di atas hampa dan jatuhlah ke gawang lawan; pertama mencapai 5. |
| Kandang | Jatuhkan lawan, atau kuasai bagian tengah; terbaik dari 7 ronde. |
| Penurunan | Turun ke Jurang bersama dan naik kembali dengan jarahan. |
| Bed Wars | Jaga kasurmu, belanja di penjual tokomu, seberangi dengan jembatan dan hancurkan kasur lawan; duel markas lawan markas. |
| Skyblock | Kembangkan pulaumu dari sepetak rumput berbentuk L di atas hampa: batu bulat dari generator, tantangan, dan pesanan langit; level tertinggi menang. |

## Menjalankan server sendiri

Arsip rilis untuk Windows dan Linux berisi game dan server khusus berdampingan: bin/rustcraft-server (bin\rustcraft-server.exe di Windows). Biarkan folder data di samping bin. Jalankan dari terminal:

**rustcraft-server --world survival --op YourName**

Opsi --op menjadikanmu operator pertama. Lalu buka **dua port UDP** di firewall dan teruskan di router: port game (8000 secara bawaan) dan port berikutnya (8001), yang menjawab daftar server. Pemain bergabung lewat alamatmu dan port game.

Hentikan server dengan Ctrl+C: ia menyimpan dunia dan para pemain, lalu keluar. Dunia juga disimpan tiap 60 detik dan saat seorang pemain keluar.

### Opsi server

rustcraft-server --help mendaftar semuanya. Seed, jenis dunia, mode game, dan kesulitan hanya berlaku saat dunia dibuat: dunia yang sudah ada mempertahankan miliknya.

| Opsi | Bawaan | Fungsinya |
|---|---|---|
| --port <port> | 8000 | Port UDP game. Daftar server menanyakan status di port + 1. |
| --world <name> | default | Dunia yang dimuat dari saves/<name>, dibuat kalau belum ada. |
| --seed <number> | acak | Seed untuk dunia baru. |
| --world-type <type> | default | Untuk dunia baru: default, large-biomes, archipelago, atau single-biome. |
| --biome <key> | | Bioma untuk dunia berbioma tunggal, misalnya plains. |
| --game-mode <mode> | survival | Mode game para pemain di dunia baru: survival atau creative. |
| --difficulty <level> | normal | Untuk dunia baru: peaceful, easy, normal, atau hard. |
| --max-players <count> | 64 | Pemain terbanyak sekaligus, dari 1 sampai 64. |
| --max-render-distance <chunks> | 64 | Jarak pandang terbesar yang boleh diminta pemain. Nilai tinggi memakan memori server. |
| --op <name> | | Menjadikan pemain ini operator sebelum server mulai. Boleh diulang. |
| --auth <mode> | offline | offline menerima siapa saja dengan nama yang diberikannya; hub hanya menerima pemain yang masuk ke akun rustcraft. |
| --public-address <host[:port]> | | Alamat yang diketik pemain untuk bergabung. Diperlukan dengan --auth hub. |
| --game-folder-path <path> | lihat di bawah | Tempat server menyimpan dunia dan daftarnya. |

Folder game berisi simpanan dan daftar. Secara bawaan letaknya di ~/.local/share/rustcraft di Linux, %APPDATA%\rustcraft di Windows, dan ~/Library/Application Support/rustcraft di macOS. Tiap dunia adalah folder di dalam saves/.

### Dengan Docker

Tiap rilis disertai image server. Dunianya disimpan di volume:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

Argumen setelah nama image menggantikan bawaannya, --world world --port 8000, misalnya --world survival --seed 42 --max-players 8 --op Alice. Log-nya masuk ke docker logs, dan docker stop menyimpan dunia sebelum keluar.

## Operator dan izin

Di server khusus, semua perintah adalah untuk operator, termasuk perintah dari mod, kecuali yang terbuka untuk semua orang: /list, /report, /orders, dan perintah server resmi. Yang lain mendapat jawaban "Kamu harus operator untuk memakai /…". Di dunia main sendiri kamu selalu operator. Perintahnya ada di [[guide:commands|halaman perintah]].

- /op <player> dan /deop <player> menjadikan seorang pemain operator, atau bukan operator lagi.
- /kick <player> [reason] memutus seorang pemain, yang melihat alasannya. /ban <player> [reason] juga menolaknya sampai /pardon <player>.
- /whitelist on hanya mengizinkan pemain di daftar putih, dan para operator, untuk bergabung. /whitelist add, remove, dan list mengelolanya; /whitelist off mengizinkan siapa saja masuk lagi.

Nama dibandingkan tanpa membedakan huruf besar dan kecil. Nama yang mengandung spasi ditulis di antara tanda kutip: /kick "Bad Guy". Server menyimpan daftar-daftar itu di folder game-nya sebagai ops.ron, banned.ron, dan whitelist.ron. Kamu juga bisa mengangkat operator dengan menulis ["name"] di ops.ron selagi server berhenti.

Di server yang dijalankan dengan --auth hub, daftarnya berisi akun, bukan nama: seorang operator tetap operator setelah mengganti namanya. Di sebuah **realm** pemiliknya mengelola anggota dan operator dari tab Realm; di sana, /op, /deop, /ban, /pardon, dan /whitelist hanya menjawab demikian. /kick tetap bekerja.

## Yang dibagi para pemain

- **Waktu dan cuaca** sama untuk semua orang. /time dan /weather mengubahnya untuk seluruh server.
- **Kesulitan** adalah milik dunia.
- **Mode game** adalah milik tiap pemain: /gamemode hanya mengubah milikmu sendiri. Pemain baru mulai dalam mode game dunia itu.
- **Tidur**: malam hanya dilewati setelah semua pemain hidup yang online (di luar penonton mini-game) tidur di [[Bedroll]] pada saat yang sama; obrolan menghitung yang tidur, dan siapa pun bisa bangun sebelum pagi dengan melompat atau mengendap. Tiap pemain punya titik munculnya sendiri.
- **Inventaris, posisi, pengalaman, dan pencapaian** adalah milik tiap pemain, disimpan dunia atas namanya (atau akunnya di server yang meminta akun).
- **Melawan pemain lain**: pukulan, anak panah, baut busur silang, dan kapak lempar melukai pemain lain, kecuali kalau aturan dunia *pvp* mati (secara bawaan aturan ini nyala).
- **Obrolan**: tekan T, ketik, dan tekan Enter. Semua pemain yang online membacanya; jawaban sebuah perintah hanya sampai ke orang yang mengetiknya.

Tiap pemain memilih jarak pandang, dari 1 sampai 64 chunk, di Pengaturan > Video atau dengan O dan P. Server boleh memberi lebih sedikit, sampai batas --max-render-distance miliknya, dan tab Video memberitahukannya.

## Discord

Server Discord resmi hanya berjarak satu klik, dari tautan *discord* di bagian bawah menu utama. Selama Discord terbuka di komputermu, profilmu di sana menunjukkan bahwa kamu bermain rustcraft, dan apakah kamu ada di menu, main sendiri, dalam multipemain, atau di server resmi. Untuk menyembunyikannya: **Pengaturan**, **Tampilan**, "Status Discord".

module: space
# Stasiun orbit

Stasiun adalah markas yang mengitari Bumi. Bangun di ruang terbuka, tinggi di atas tanah, dengan semua blok yang ada di game; dirikan dengan [[OrbitalCore|inti orbit]], dan sejak itu ia berjalan di orbitnya, dengan semua isinya, selagi kamu tinggal di dalamnya. Lihat [[guide:living-in-space|Hidup di angkasa]] untuk udara dan bajunya.

## Mendirikan stasiun

1. Buat [[OrbitalCore|inti orbit]] di tanah: besi, kaca, dan tembaga.
2. Naik ke ruang terbuka, melewati Voûte dan sebelum cincin asteroid, dan bangunlah di sana. Semua yang kamu inginkan di stasiun harus bersentuhan dengan inti, sisi ke sisi, lewat blok lain: dinding, lantai, peti, mesin.
3. Klik kanan intinya. Layar **Dirikan stasiun** meminta nama dan orbit, dan memberi tahu untuk tiap orbit berapa lama satu putaran, secepat apa stasiunnya, dan seberapa besar bagian putaran yang dilaluinya di bayangan Bumi.
4. Tekan **Dirikan**. Semua blok yang tersambung ke inti masuk ke stasiun, dengan isi peti, tungku, dan baterainya. Kamu, pemain lain di sekitarnya, dan kapal di sampingnya ikut, dengan kecepatan yang kamu punya: tampaknya tidak ada yang bergerak, tapi sekarang kamu ada di atas stasiun.

Sebuah stasiun memuat sampai 50 000 blok, dalam 256 blok dari intinya ke tiap sisi. Kalau tidak bisa didirikan, layar menyebutkan alasannya: terlalu dekat dengan tanah, terlalu dekat dengan cincin atau sebuah planet, tidak di ruang terbuka, atau terlalu besar.

## Tiga orbit

- **Rendah**: lingkaran mengelilingi Bumi lewat tempat kamu mendirikannya, dekat dengan bidang khatulistiwa. Makin rendah stasiunnya, makin singkat putarannya.
- **Kutub**: lingkaran lewat tempat yang sama yang melintasi kedua kutub: ia melihat seluruh Bumi berlalu di bawahnya.
- **Tetap**: stasiun berputar bersama Bumi dan tetap di atas tempat yang sama di tanah, di ketinggian berapa pun. Di atas Bumi yang tidak berputar, ia diam.

Bagian bayangan penting bagi [[SolarPanel|panel surya]]: stasiun yang berada di bayangan Bumi tidak mendapat apa-apa darinya. Baterai membuatnya bertahan.

## Tinggal di stasiun

Di dalam stasiunnya, sebuah stasiun adalah dunia biasa: peti, tungku, tanaman, listrik, sinyal, dan mode Arsitek bekerja seperti di tanah. Tidak ada yang berbobot dan tidak ada udara, seperti di mana pun di ruang terbuka: tutup rapat ruangan dan isi dengan udara, pakai baju antariksa di luar, terbang dengan jetpack. Bumi dan matahari berlalu seiring perjalanan stasiun: di kebanyakan orbit Bumi menutupi matahari selama sebagian dari tiap putaran.

Menghancurkan intinya tidak membubarkan stasiun: ia tetap di orbitnya.

## Bobot di stasiun: generator gravitasi

[[GravityGenerator|Generator gravitasi]] memberi ruangan kedap bobot seperti di tanah. Buat dari besi, tembaga, dan [[Battery|baterai]], pasang di dinding ruangan dengan sisi depannya ke dalam, dan beri ia daya.

- Bobotnya selalu menarik ke bawah, ke mana pun stasiunnya bergerak: bangunlah lantai, bukan dinding untuk dipijak.
- Ia memakan 2 kW untuk tiap 1 000 sel ruangannya. Kalau dayanya kurang, bobot di ruangan berkurang sebanding; tanpa daya, tidak ada bobot.
- Ruangannya harus kedap: buka pintu atau hancurkan dinding, dan ruangan itu tidak berbobot sampai ditutup lagi. Di stasiun sebuah ruangan boleh sebesar 32 768 sel, delapan kali lipat dari di tanah atau di ruang terbuka: sebuah aula, sebuah hangar.
- [[GravityCrystal|Kristal gravitasi]] di dekatnya tetap menang atasnya. Pemain, hewan, dan barang jatuh semuanya merasakannya; HUD menunjukkan bobotmu di tempat yang lebih ringan dari di tanah.

## Hangar

Hangar membuat kapal bisa keluar masuk tanpa kehilangan udaranya.

- **Panel hangar** ([[HangarPanel|panel hangar]]) membentuk pintunya. Panel yang tersambung sisi ke sisi adalah satu pintu, berapa pun ukurannya, sampai 1 024 panel. Sinyal pada salah satunya, dari tuas, tombol, atau kawat, menarik semuanya sekaligus: panel yang tertarik adalah bingkai tipis yang bisa dilewati pemain, kapal, dan udara. Saat sinyalnya berhenti, pintunya kembali, tapi tidak pernah menimpa pemain atau kapal: ia menunggu sampai jalannya kosong.
- **Tirai udara** ([[HangarCurtain|tirai udara]]) menahan udara. Sambungkan ke jaringan listrik seperti mesin lain: kalau diberi daya, tiap blok adalah lembaran cahaya samar yang menahan udara ruangan di dalam, sementara pemain, kapal, dan barang bisa melewatinya. Tanpa daya, atau dihentikan sinyal, tirai hanyalah bukaan. Tiap blok memakan 100 W.

Pasang dinding tirai tepat di balik pintu: buka panelnya, dan hangar mempertahankan udaranya selagi kapal terbang melewati tirai. Tutup lagi sebelum dayanya habis.

## Benang

Stasiun tetap berada di atas tempat yang sama di tanah, sepanjang hari: sebuah kabel bisa menghubungkan keduanya, Benang, yang terlihat dari tanah, dari angkasa, dan dari stasiun.

- Pasang [[OrbitalAnchor|jangkar orbit]] di dalam stasiun tetap, dan [[GroundAnchor|jangkar darat]] di tanah tepat di bawahnya, dalam 32 blok mendatar dari tempat yang ada di bawah stasiun. Yang mana pun boleh lebih dulu: yang kedua dipasang merentangkan kabelnya, seberkas cahaya dari tanah ke stasiun.
- Jangkar darat memerlukan langit terbuka: tanpa blok di atasnya sampai puncak dunia, karena kabelnya naik lurus menembus udara. Ia hanya menahan di tanah Bumi, tidak di langit atau di dunia lain.
- Satu stasiun memegang satu benang, dan satu jangkar darat satu stasiun. Stasiun yang mengitari Bumi tidak memegang benang: kabelnya akan menyapu tanah.
- Kalau dipasang di tempat yang tidak ada stasiun tetap di atasnya, jangkar darat memberi tahu di mana yang terdekat berada. Hancurkan salah satu jangkar dan benangnya lenyap sampai dipasang lagi.
- Jangkar orbit menanggung harga seluruh kabel: sebuah inti orbit, blok berlian, dan blok besi.

Setelah kabelnya terentang, ia mengangkut:

- Klik kanan salah satu jangkar dan sebuah kabin naik di Benang ke stasiun, atau turun ke tanah, dalam sekitar setengah menit, melintasi langit dan angkasa tanpa layar pemuatan. Pemain yang berdiri di atas atau tepat di samping jangkar ikut serta, sampai lima orang dalam satu kabin.
- Tidak ada yang turun di tengah jalan: kabin menahanmu dan memberimu udara. Ia melambat di tempat langit berganti angkasa dan saat tiba, dan semua orang diturunkan berdiri di dekat jangkar tujuan, atau di atasnya kalau tidak ada pijakan di sampingnya, tanpa terluka.
- [[ThreadDock|Dermaga benang]] yang dipasang menempel pada jangkar (mengendap untuk menaruh blok padanya) adalah peti dengan dua bagian. Isi dua baris teratasnya berjalan di sepanjang Benang, sampai 64 barang per detik, ke baris terakhir dermaga yang menempel pada jangkar di ujung lain, dan tetap di sana: tidak ada yang di baris itu dikirim kembali. Selama dermaga tujuan penuh, atau tidak ada, barangnya menunggu.

## Kembali

Tinggalkan stasiun dengan terbang keluar darinya, dengan jetpack atau kapal, cukup jauh dari blok-bloknya: kamu kembali di ruang terbuka, masih bergerak bersama stasiun. Dari sana, turunlah ke Bumi seperti dari perjalanan angkasa mana pun. Untuk kembali ke stasiun, terbanglah ke arahnya seperti ke sebuah kapal: begitu dekat dengannya, kamu ada di stasiun lagi.

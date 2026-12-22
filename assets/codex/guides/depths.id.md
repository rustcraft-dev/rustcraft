# Kedalaman

Bawah tanah terbagi menjadi tiga tingkat, masing-masing lebih sulit dari yang di atasnya. Makin dalam kamu turun, makin kuat dan makin banyak musuhnya, dan makin bagus yang mereka jatuhkan. Saat kamu pertama kali mencapai sebuah tingkat, namanya muncul di layar dan kamu meraih sebuah [[page:achievements|pencapaian]].

## Dua jenis dunia

**Dunia baru** itu dalam: batunya berganti menjadi batu kelam di bawah y 0 dan turun sampai batuan dasar di y -64. Dunia yang disimpan sebelum bawah tanah dalam ada tetap **dangkal**, seperti saat dibuat: batuan dasarnya di y 0. Tingkat, lava, dan bijih berada di ketinggian yang berbeda di masing-masing.

| | Dunia baru | Dunia lama |
|---|---|---|
| Batuan dasar | y -64, tidak rata sampai -60 | y 0 |
| Gua terendah | y -59 | y 6 |
| Danau lava | semua gua di y -54 ke bawah | semua gua di y 10 ke bawah |
| [[Gloomrock]] | di bawah y 0, bercampur batu sekitar -2 sampai 0 | tidak ada |
| Bioma gua | y 46 sampai -56 | tidak ada |

Gua terbentuk dalam lantai-lantai yang berjarak sekitar 48 blok. Di bawah y 48 gua membuka jadi ruangan, dan di dunia baru melebar jadi gua besar di bawah y 0. Batuan dasar tidak bisa dihancurkan. Kalau jatuh ke bawah y -114, kamu keluar dari dunia dan mati.

## Tiga tingkat

Sebuah tempat baru dihitung sebagai bawah tanah kalau ada tanah sungguhan di atasnya: air, daun, dan tanaman tidak menutupi langit, jadi dasar danau tidak termasuk tingkat mana pun.

| Tingkat | Dunia baru | Dunia lama | Kekuatan musuh |
|---|---|---|---:|
| Gua | di bawah y 50 | di bawah y 50 | 100% |
| Kedalaman | di bawah y 0 | di bawah y 20 | 150% |
| Tungku | di bawah y -40 | di bawah y 12 | 200% |

### Yang diubah oleh kekuatan

Musuh mempertahankan kekuatan tingkat tempat ia muncul. Kekuatan mengalikan, dibulatkan ke atas:

- nyawanya, kerusakan pukulannya, dan pengalaman yang diberikannya;
- berapa banyak musuh yang bisa ada di sekitarmu sekaligus: 10, lalu 15, lalu 20 dalam 64 blok;
- seberapa sering mereka muncul: satu percobaan tiap 2 detik di Gua, satu ditambah peluang 50% untuk yang kedua di Kedalaman, dua di Tungku;
- berapa kali jarahannya diundi saat kamu membunuhnya: sekali di Gua, sekali ditambah peluang 50% untuk dua kali di Kedalaman, dua kali di Tungku;
- berapa banyak penjaga yang bisa ada di sebuah [[guide:structures|ruang bawah tanah]].

Selain itu, musuh yang kamu bunuh jauh di dalam bisa menjatuhkan bonus:

| Tingkat | Bonus |
|---|---|
| Gua | tidak ada |
| Kedalaman | [[IronIngot]], 1 dari 8 |
| Tungku | [[GoldIngot]], 1 dari 6, dan [[Diamond]], 1 dari 20 |

### Musuh di gua, tingkat demi tingkat

Nyawa, kerusakan satu pukulan pada kesulitan Normal, dan pengalaman:

{{table depths.hostiles | Musuh | Gua | Kedalaman | Tungku | {health} nyawa • {damage} kerusakan • {xp} XP}}

Di bawah atap dan di bawah y 50, musuh yang biasa ditemui adalah [[mob:Gnawer|Pengerat]] (berkelompok 2 sampai 4) dan [[mob:Roller|Penggelinding]]. Mulai dari Kedalaman ke bawah, 1 dari 3 yang muncul adalah [[mob:Cinderling]], yang melempar bara dan membakarmu.

## Bioma gua

Di dunia baru, gua di bawah y 46 termasuk salah satu dari lima bioma, atau tidak termasuk mana pun: dua ada di atas y 0, tiga di bawahnya. Cari yang terdekat dengan /locate dan namanya: limestone_halls, glowworm_grottoes, lush_caves, crystal_caves, atau basalt_galleries (lihat [[guide:commands|perintah]]). Gua-gua di antaranya punya jarum batunya sendiri.

### Aula batu kapur

Dari y 0 sampai 46: aula batu kapur pucat yang berlapis-lapis, dengan jarum batu yang menggantung di langit-langit dan berdiri di lantai, tiang di tempat keduanya bertemu, dan kolam air jernih.

### Gua cacing cahaya

Dari y 0 sampai 46: gua batu sabak yang langit-langitnya digantungi benang biru cacing cahaya, di atas kolam yang tenang.

### Gua subur

Gua lembap yang lantai dan langit-langitnya berlapis [[Moss]], dengan kolam air di lantai, jamur raksasa bercahaya, semak berbunga, dan [[CaveVine|sulur gua]] sepanjang sampai 6 blok yang menggantung dari langit-langit, sebagian dengan lentera yang menerangi gua. [[mob:Mossback|Punggung Lumut]] yang damai merumput di sini; mereka muncul bersama guanya dan menjatuhkan lumut, kadang juga kulit. Lumut memperpanjang ramuan di [[page:alchemy|alembik]], dan sulur gua diracik jadi ramuan lempar racun.

### Gua kristal

Gua berdinding [[Geodestone]], dialiri urat [[Glowcrystal]] yang bercahaya, dengan berkas kristal setinggi pohon dan [[CrystalCluster|gugus kristal]] di lantai dan langit-langit. Kristal sebuah gua berwarna ungu, biru, atau merah mawar. Kristal dan gugusnya bisa dihancurkan dengan apa saja dan memberi [[CrystalShard|pecahan kristal]]. [[mob:Shardling|Kepingan]] menjaga gua-gua ini: sebagian sudah ada saat gua ditemukan, dan yang lain muncul dalam gelap di batu geode. Cahaya kristal mencegah musuh muncul di dekatnya.

### Lorong basal

Hanya di bawah y -18, dekat lava: lorong [[Basalt]] berundak dan bertiang, terbelah oleh urat [[Magma]] yang menyala, dengan kolam lava di lantai. [[mob:Slagcrawler|Perayap Terak]] muncul dalam gelap di basal dan magma; gigitannya membakar. Berdiri di atas magma membakarmu kecuali kamu mengendap. Magma adalah bahan ramuan tahan api.

## Bahaya

- **Lava** memberi 4 kerusakan seketika dan 4 lagi tiap setengah detik selama kamu di dalamnya, membuatmu nyaris merangkak, dan membakarmu selama 15 dtk setelah kamu keluar. Air memadamkannya, tapi tidak selama kamu masih di dalam lava.
- **Api** membakarmu selama 4 dtk, 1 kerusakan per detik. Bara Percik dan gigitan Perayap Terak juga membakar.
- **Air**: kamu punya udara untuk 15 dtk, lalu kehilangan 2 nyawa per detik.
- **Jatuh** memberi 1 kerusakan per blok setelah 3 blok, dan zirah tidak meredamnya.

## Cara bersiap

- **Cahaya.** Sumber cahaya apa pun dalam 8 blok, di tiap sumbu, mencegah musuh muncul: taruh [[Torch]] atau [[Lantern]] sepanjang jalan, dan kamu meninggalkan daerah aman di belakangmu.
- **Zirah.** Tiap poin zirah mengurangi 4% dari pukulan makhluk, anak panah, api, dan lava. Satu set besi penuh mengurangi 60%. Lihat [[page:armour|zirah]] dan [[guide:combat|pertarungan]].
- **Tahan api.** [[FireResistancePotion]] (larutan netral dan magma) menghentikan semua kerusakan api, lava, dan magma selama 3 menit: minumlah sebelum Tungku.
- **Napas air.** [[WaterBreathingPotion]] (larutan netral dan [[Kelp]]) menjaga udaramu tetap penuh selama 3 menit.
- **Penglihatan malam.** [[NightVisionPotion]] (larutan netral dan [[RawGlowfin]]) menerangi dunia selama 3 menit.
- **Air.** [[WaterBucket]] memadamkan tubuhmu yang terbakar. Sumber lava yang tersentuh air berubah jadi obsidian, lava yang mengalir jadi batu bulat. Air juga membunuh Percik.
- **Beliung yang bisa membuka jalan pulang.** Emas dan berlian memerlukan beliung besi; lihat [[guide:ores|bijih]].
- **Titik muncul.** Pakai kasur gulung sebelum turun: kamu kembali ke sana kalau mati. Lihat [[guide:health|nyawa]].

Di bawah sana, setinggi permukaan lava, Induk Bara menunggu di sarangnya. [[DepthsCompass]] menunjuk ke sana. Lihat [[guide:ember-mother|Induk Bara]].

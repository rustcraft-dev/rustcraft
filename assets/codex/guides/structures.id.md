# Bangunan

Dunia menyimpan desa di permukaan, tiga jenis ruang bawah tanah dari permukaan sampai ke lava, tiga bangunan besar yang langka, bangkai kapal di dasar laut dengan harta terkubur di dekatnya, dan sarang Induk Bara. Peti-petinya diisi saat dunia dibuat.

## Cara kerja jarahan

Tiap peti dan tong punya 27 slot. Setiap baris tabelnya diundi sendiri-sendiri: pertama peluangnya, lalu jumlahnya di antara dua angka. Sebuah peti bisa berisi banyak baris atau kosong sama sekali. Isi sebuah wadah ditentukan oleh seed dunia dan posisinya.

## Desa

Ada paling banyak satu desa di tiap daerah 512 x 512 blok, dengan peluang 4 dari 5. Desa memerlukan tanah kering yang cukup datar di bawah ketinggian 76, jauh di dalam bioma yang punya gaya desa, dan jauh dari pohon rimba raksasa. Desa membentang paling jauh 64 blok dari pusatnya.

### Gaya

{{table structures.styles | Gaya | Bioma | Bahan bangunan | Dataran | Dinding papan ek, tiang batang ek, atap jerami; jalan kerikil | Sabana | Dinding tanah padat, tiang dan lantai akasia, atap jerami; jalan kerikil | Gurun | Dinding tanah padat, lantai batu pahat, tiang dan atap bata; jalan pasir | Bersalju | Papan dan batang cemara, atap cemara; jalan kerikil}}

Rimba, pegunungan, duri es, laut, dan sungai tidak punya desa.

### Gedung

Sebuah sumur berdiri di alun-alun di tengah. Jalan keluar dari 2 sampai 4 sisinya, bercabang sampai 5 kali, dengan lampu tiap 9 blok. Sampai 14 gedung berjajar di sepanjangnya:

| Gedung | Seberapa umum | Maksimal per desa |
|---|---:|---:|
| Rumah kecil | 40 | bebas |
| Ladang (tanah garapan dengan gandum hitam) | 15 | 4 |
| Rumah besar | 14 | bebas |
| Lumbung | 10 | 2 |
| Kandang | 9 | 2 |
| Bengkel tempa | 7 | 1 |

"Seberapa umum" adalah bobot undian tiap gedung, dari total 95.

### Kandang

Tiap kandang berisi 2 sampai 4 hewan, dipilih dari yang sesuai gaya desanya:

- Dataran: [[mob:Sheep]], [[mob:Pig]], [[mob:Chicken]], [[mob:Cow]]
- Sabana: [[mob:Cow]], [[mob:Goat]], [[mob:Chicken]]
- Gurun: [[mob:Goat]], [[mob:Chicken]]
- Bersalju: [[mob:Sheep]], [[mob:Rabbit]]

### Penduduk desa

Tiap rumah, kecil atau besar, punya satu penduduk desa. Profesi mereka mengikuti urutan pembangunan rumahnya: [[mob:Farmer]], [[mob:Smith]], [[mob:Cartographer]], [[mob:Fisher]], [[mob:Shepherd]], [[mob:Librarian]], [[mob:Healer]], [[mob:Mason]], lalu mulai lagi, dan tiap rumah dilengkapi stasiun kerja penduduknya. Papan pesanan berdiri di dekat sumur. Mereka berkeliling di sekitar rumah pada siang hari dan masuk pada malam hari. Tidak ada yang bisa melukai mereka dan musuh mengabaikan mereka. Kartografer menjual arah ke ruang bawah tanah terdekat. Lihat [[guide:trading|berdagang]].

### Jarahan desa: bengkel tempa

{{table structures.forge | Barang | Peluang | Jumlah}}

### Jarahan desa: lumbung

{{table structures.granary | Barang | Peluang | Jumlah}}

### Jarahan desa: rumah dan gedung lain

{{table structures.house | Barang | Peluang | Jumlah}}

## Ruang bawah tanah

Tiap daerah 256 x 256 blok bisa menyimpan satu ruang bawah tanah dari tiap jenis. Jarahannya makin bagus makin dalam letaknya. Dunia yang disimpan sebelum ada ruang bawah tanah tidak memilikinya.

| Ruang bawah tanah | Peluang per daerah | Letak | Wadah | Penjaga |
|---|---:|---|---|---|
| Reruntuhan | 50% | Di tanah datar dan kering, di bawah pegunungan, jauh dari desa | 3 peti, 3 tong | 4 [[mob:Bramble]], 3 [[mob:Gnawer]] |
| Makam | 75% | Di balik dinding gua, y 4 sampai 50 (y 20 sampai 50 di dunia lama) | 2 peti, 1 tong | 6 [[mob:Gnawer]] |
| Tempat suci | 60% | Di samping gua dekat lava, y -55 sampai -47 (y 9 sampai 17 di dunia lama) | 3 peti | 4 [[mob:Roller]], 2 [[mob:Cinderling]] |

- **Reruntuhan**: aula tanpa atap dengan dinding yang rusak. Sebuah [[Ladder]] turun ke ruang bawahnya.
- **Makam**: lorong di antara dua deret kuburan, dengan ruangan di belakangnya.
- **Tempat suci**: aula bertiang [[Obsidian]] di antara dua saluran lava, dengan altar di ujungnya. Di sana juga ada sebuah [[GoldBlock]] dan dua [[BronzeBlock]]. Letaknya di [[guide:depths|tingkat Tungku]], jadi penjaganya dua kali lebih kuat.

Daerah yang memuat sarang Induk Bara tidak punya makam dan tempat suci.

### Penjaga biasa

Tiap penjaga punya titiknya sendiri di denah ruang bawah tanah. Ruang bawah tanah terbangun selama ada pemain dalam 36 blok darinya. Tiap 2 detik ia lalu punya peluang 1 dari 4 untuk mengirim penjaga ke salah satu titiknya, lebih besar di tingkat yang lebih dalam (dikali kekuatan tingkatnya).

- Penjaga tidak memerlukan kegelapan, berbeda dari musuh lain.
- Penjaga tidak pernah muncul dalam 8 blok dari pemain, atau di titik yang terlihat oleh pemain.
- Ruang bawah tanah memuat paling banyak 5 musuh sekaligus (lebih sedikit kalau titiknya lebih sedikit), dikali kekuatan tingkatnya.
- Tidak ada yang muncul pada kesulitan Damai.

**Untuk menghentikan penjaga**, taruh [[Torch]], [[Lantern]], atau [[Campfire]] yang menyala dalam 3 blok dari tiap titik, atau isi titiknya dengan blok apa saja.

### Penjaga utama

Selain penjaga biasa, tiap ruang bawah tanah punya penjaga utamanya sendiri di aula besarnya: pertarungan yang tingkatnya di antara musuh biasa dan Induk Bara. Ia muncul begitu ada pemain datang dalam 36 blok, dan nyawanya terlihat pada bar di bagian atas layar selama ia bertarung.

| Ruang bawah tanah | Penjaga utama | Nyawa | Kekuatannya | Yang ditinggalkannya |
|---|---|---:|---|---|
| Reruntuhan | [[mob:Thornwarden]] | 90 | Durinya sangat memperlambat dan meracuni siapa pun yang berdiri dalam 6 blok, tiap 7 detik | [[Thornblade]] |
| Makam | [[mob:HollowKing]] | 70 | Ia muncul dari bayangan di belakang pemain yang tidak bisa dijangkaunya, tiap 6 detik; sentuhannya melemahkan | [[GravediggerMattock]] |
| Tempat suci | [[mob:ObsidianSentinel]] | 120 | Tanah meletus di sekitarnya, melempar dan membakar siapa pun dalam 5 blok, tiap 8 detik; ia melempar bara dari jauh | [[EmberCharm]] |

- Penjaga utama tidak pernah pergi lebih dari 20 blok dari tempat ia muncul: larilah lebih jauh, dan ia kembali lalu memulihkan diri.
- Setelah kalah, ia menjatuhkan barangnya, yang tidak ada di tempat lain, dan tidak pernah kembali ke ruang bawah tanah itu, bahkan setelah dunia dimuat ulang. Tiap ruang bawah tanah punya penjaga utamanya sendiri.
- Kalau dibiarkan sendirian, jauh dari semua pemain, ia pergi dan kembali dengan nyawa utuh.
- Tidak ada yang muncul pada kesulitan Damai.

### Jarahan reruntuhan

{{table structures.ruin | Barang | Peluang | Jumlah}}

### Jarahan makam

{{table structures.crypt | Barang | Peluang | Jumlah}}

### Jarahan tempat suci

{{table structures.sanctuary | Barang | Peluang | Jumlah}}

## Bangunan besar

Lebih langka dan jauh lebih besar daripada ruang bawah tanah, bangunan besar layak dijadikan ekspedisi: kira-kira satu dari 30 sampai 50 daerah 256 x 256 blok memuat satu dari tiap jenis, di tempat medannya cocok. Daerah yang memuatnya tidak punya ruang bawah tanah lain. Masing-masing punya penjaga, penjaga utama sendiri, peti, dan ruang harta berdinding [[Wardstone]], yang tidak bisa dihancurkan apa pun, di balik [[VaultDoor]] yang tidak bisa dibuka tangan mana pun: hanya sinyal dari teka-tekinya yang membukanya. Sebuah tuas di dalam tiap ruang harta membuka pintunya dari dalam. Dunia yang disimpan sebelum bangunan ini ada hanya memilikinya di daerah yang belum dibuat saat itu.

| Bangunan | Letak | Penjaga | Penjaga utama |
|---|---|---|---|
| Kuil terkubur | Di gurun, setengah tertimbun pasir | [[mob:Dunelurker]] | [[mob:Dunecaller]] |
| Benteng runtuh | Di pegunungan, setinggi tiga lantai | [[mob:Gnawer]], [[mob:Roller]], [[mob:Bramble]] | [[mob:IronCastellan]] |
| Kota tenggelam | Di dasar laut, sedalam setidaknya 15 blok | [[mob:Drowner]] | [[mob:Tidecaller]] |

- **Kuil terkubur**: empat obelisk berpuncak emas berdiri di sebuah teras; tangga menuruni sumur ke lorong penuh jebakan. Pelat tekannya memicu pelontar di dinding, yang menembakkan anak panah ke kakimu (berjalanlah di tengah), dan sebuah lubang berkaktus di dasarnya memotong lorong itu. Lalu ada aula besar, dan di dinding belakangnya pintu ruang harta di antara empat tuas, masing-masing di atas pelontar dan di bawah glif. Hanya satu tuas yang membuka pintu: kuil ini memuja matahari, seperti obelisk dan mosaik aulanya. Yang lain menembakkan anak panah.
- **Benteng runtuh**: tembok keliling yang rusak dengan empat menara dan gerbang mengitari halaman, dan sebuah menara utama: aula penjaga, barak di atasnya, dan aula penjaga utama di puncak, dengan tangga di sudutnya. Ruang hartanya menjorok dari belakang aula itu. Pintunya terbuka selama ada yang membebani pelat di ceruk di sampingnya, terlalu rendah untuk dimasuki siapa pun: lemparkan sebuah barang ke dalamnya.
- **Kota tenggelam**: rumah-rumah terendam mengelilingi alun-alun, jalan besar bertiang patah, dan kubah kaca yang masih menyimpan udara. Jalan masuknya adalah lorong terendam di bawah landasannya, dari depan, yang muncul sebagai kolam di tengah lantainya. Di dalam kubah, pintu ruang harta berdiri di antara empat tuas di bawah empat warna; yang benar berwarna sama dengan bintang di alun-alun. Yang lain menuangkan air.

| Penjaga utama | Nyawa | Kekuatannya | Yang ditinggalkannya |
|---|---:|---|---|
| [[mob:Dunecaller]] | 100 | Selama ia bertarung, seekor [[mob:Dunelurker]] bangkit dari tanah di sampingnya tiap 10 detik, selama kurang dari 3 ada di dekatnya; pukulannya memperlambat | [[Sunreaver]] |
| [[mob:IronCastellan]] | 140 | Perisainya menangkis pukulan dari depan; tiap 5 detik ia menghantam dan sangat melemahkan siapa pun dalam 3,5 blok | [[CastellanSignet]] |
| [[mob:Tidecaller]] | 110 | Tiap 7 detik arus bawahnya menyeret siapa pun yang ia lihat dalam 12 blok ke arahnya, dan memperlambatnya | [[TidePearl]] |

### Jarahan kuil terkubur

{{table structures.temple | Barang | Peluang | Jumlah}}

### Jarahan benteng runtuh

{{table structures.fortress | Barang | Peluang | Jumlah}}

### Jarahan kota tenggelam

{{table structures.sunken_city | Barang | Peluang | Jumlah}}

### Jarahan ruang harta

Peti di ruang harta, yang paling kaya di dunia: gulungan pesona langka, berlian, dan kadang [[MotherEmber]].

{{table structures.vault | Barang | Peluang | Jumlah}}

## Bangkai kapal dan harta terkubur

Tiap daerah 320 x 320 blok punya peluang 70% memuat bangkai kapal, di dasar laut sedalam 9 sampai 40 blok. Petinya, di bawah dek buritan, selalu berisi [[TreasureMap]] di samping jarahannya.

Peta itu menuntunmu ke peti yang terkubur 2 blok di bawah tanah, 24 sampai 72 blok dari bangkai kapal, di pantai atau di air dangkal kalau ada di dekatnya. Selama kamu membawa peta itu, tempatnya ditandai dengan silang merah bernama "X" di petamu. Gali di sana untuk menemukan petinya.

### Peti bangkai kapal

{{table structures.shipwreck | Barang | Peluang | Jumlah}}

### Harta terkubur

{{table structures.treasure | Barang | Peluang | Jumlah}}

## Keajaiban laut

Laut di dunia baru juga menyimpan kota kecil terendam, kuburan kapal, lubang biru, terumbu penghalang, dan laut sargasum, masing-masing paling jauh beberapa kilometer dari yang berikutnya. Kota terendam dan kuburan kapal punya peti. Lihat [[guide:seas|laut dan pulau]].

## Sarang Induk Bara

Tiap dunia yang punya ruang bawah tanah punya satu sarang, sebuah gua besar setinggi permukaan lava yang mengelilingi danau lava, tempat bos game ini tidur. [[DepthsCompass]] menunjuk ke sana. Lihat [[guide:ember-mother|Induk Bara]].

## Menemukan bangunan

Ketik /locate diikuti sebuah nama untuk mendapat yang terdekat (lihat [[guide:commands|perintah]]):

| Bangunan | Perintah |
|---|---|
| Desa | /locate village |
| Reruntuhan | /locate ruin |
| Makam | /locate crypt |
| Tempat suci | /locate sanctuary |
| Kuil terkubur | /locate temple |
| Benteng runtuh | /locate fortress |
| Kota tenggelam | /locate sunken_city |
| Bangkai kapal | /locate shipwreck |
| Kota terendam | /locate drowned_town |
| Kuburan kapal | /locate ship_graveyard |

Tanpa perintah, jelajahilah: desa ditambahkan ke titik jalanmu saat kamu datang dalam 48 blok, ruang bawah tanah dalam 8 blok, sarang dalam 40. Kartografer juga menjual arah ke ruang bawah tanah terdekat, dan memberi tahu bangunan besar terdekat kalau ia tahu satu dalam 2048 blok. /locate mencari bangunan besar sampai sejauh 4096 blok.

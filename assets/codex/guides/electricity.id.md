module: rustcraft:electricity
# Listrik

Listrik membawa energi dari mesin yang membuatnya ke mesin yang memakainya. Bakar bahan bakar di [[CombustionGenerator|generator pembakaran]], atau ambil dari matahari, angin, air, dan badai; bentangkan [[PowerCable|kabel listrik]] ke mesinmu; simpan sisanya di [[Battery|baterai]]. Dengannya, [[InductionFurnace|tungku induksi]] melebur tanpa bahan bakar sendiri, [[Drill|bor]] menggali sumur sampai ke dasar dunia, dan [[TeslaCoil|kumparan Tesla]] menjaga markasmu pada malam hari.

Daya dihitung dalam watt (W): yang dibuat atau dipakai sebuah mesin tiap detik. Energi dihitung dalam joule (J): yang disimpan sebuah baterai. Nilai besar memakai awalan: 1 kW adalah 1000 W, 1 kJ adalah 1000 J. Mesin 1 kW yang berjalan satu detik memakai 1 kJ.

Kebanyakan mesin dibuat dengan [[CopperCoil|kumparan tembaga]], delapan kawat tembaga mengelilingi batangan besi.

{{recipe CopperCoil}}

## Jaringan

- Blok listrik yang bersentuhan sisinya tersambung: kabel ke kabel, kabel ke mesin, mesin ke mesin. Tidak ada arah yang bisa salah.
- Semua blok yang tersambung membentuk satu jaringan. Setiap saat, jaringan membagi yang dibuat para penghasilnya kepada para pemakainya.
- Matahari, angin, dan air memberi lebih dulu, gratis. Generator hanya membakar untuk sisanya, dan untuk mengisi baterai.
- Yang tidak dipakai para pemakai mengisi baterai. Kalau penghasil tidak mencukupi, baterai menutup kekurangannya.
- Kalau baterai pun tidak bisa menutupinya, tiap pemakai mendapat bagian yang sama dari yang dimintanya, dan bekerja selambat itu: jaringannya *kekurangan*.
- Energi gratis yang tidak dipakai pemakai dan tidak diambil baterai hilang: turbin tetap berputar.
- Kabel bercahaya selama jaringannya mengalirkan energi.
- Sebuah jaringan bisa sangat besar, tapi tidak tanpa batas: lewat dari 32.768 blok, tidak ada yang mengalir di dalamnya sama sekali.
- Tidak ada yang meledak, terbakar, atau rusak karena salah menyambung kabel.

{{recipe PowerCable}}

## Penghasil

### Generator pembakaran

[[CombustionGenerator]] (1,5 kW): membakar bahan bakar tungku apa pun. Buka (tombol kanan) dan taruh bahan bakar di slotnya, atau biarkan [[Funnel|corong]] di sampingnya mengisinya; corong di atasnya tidak memberinya apa-apa. Sebuah bahan bakar memberi 20 J untuk tiap tick ia akan terbakar di tungku: satu [[Coal|batu bara]] menyimpan 32 kJ, sekitar 21 detik pada daya penuh. Generator hanya membakar untuk energi yang dipakai jaringannya, jadi satu batu bara melebur sama banyak barang di tungku induksi seperti di tungku (8), hanya lebih cepat. Ia bercahaya dan berasap selama membakar.

{{recipe CombustionGenerator}}

### Panel surya

[[SolarPanel]] (150 W): membuat daya dari cahaya siang: daya penuhnya pada tengah hari, lebih sedikit pada pagi dan sore, tidak ada pada malam hari. Hujan membuatnya tinggal separuh, badai petir tinggal seperempat. Ia memerlukan langit terbuka: tanpa blok di atasnya, kaca pun tidak. Ia memeriksa langitnya tiap 5 detik. Enam panel menjalankan satu tungku induksi pada tengah hari.

Di [[guide:space|Hampa]], di atas y 1 500, matahari paling kuat: panel yang melihat langit memberi dua kali daya tengah harinya, 300 W, dalam cuaca apa pun, selama tidak ada planet yang menaunginya. Di dekat Matahari ia memberi lebih banyak, jauh darinya lebih sedikit.

{{recipe SolarPanel}}

### Turbin angin

[[WindTurbine]] (1,2 kW): membuat daya dari angin, yang makin kuat makin tinggi: tidak ada di ketinggian laut (y 62) atau di bawahnya, penuh di 64 blok di atas laut (y 126) dan lebih tinggi, separuhnya di tengah-tengah. Cuaca menentukan seberapa banyak yang didapatnya di sana: 60% dayanya saat cerah, 90% saat hujan, 120% saat badai petir. Embusan pelan menggesernya 20% naik atau turun selama setengah menit.

Rotornya berputar di depan sisi yang menghadapmu saat kamu menaruhnya: piringan beradius 3 blok, selebar 7 blok tanpa sudutnya, mengelilingi sel di depan sisi itu. Jaga piringan itu tetap bebas dari blok, dan dari piringan turbin lain: dua turbin yang berdampingan perlu 7 blok dari satu ke yang lain. Kalau tidak, rotornya tidak bisa berputar: turbin hanya menampilkan porosnya, tidak membuat apa-apa, dan bertuliskan *Terhalang*. Ia memeriksa piringannya tiap 2 detik.

{{recipe WindTurbine}}

### Kincir air

[[WaterWheel]] (sampai 1,28 kW): membuat daya dari air yang bergerak. Porosnya menunjuk ke tempat kamu berdiri saat menaruhnya, dan rodanya, selebar 3 blok, berdiri melintang pada poros itu: dayungnya mencelup ke 8 sel di sekeliling blok kincir, pada bidang roda. Tiap sel yang berisi air mengalir mendapat satu poin, tiap yang berisi air terjun dua; air diam, yaitu sumber, tidak mendapat apa-apa. Satu poin memberi 80 W, jadi air terjun di kedelapan sel memberi 1,28 kW. Ia memeriksa airnya tiap 2 detik.

{{recipe WaterWheel}}

### Penangkal petir

[[LightningRod]] (500 kJ tiap sambaran): menangkap petir. Selama badai petir, sambaran yang jatuh dalam 64 blok dari penangkal yang melihat langit mendarat di penangkal terdekat (lihat [[guide:weather|cuaca]]). Ke-500 kJ-nya langsung masuk ke baterai di jaringan penangkal itu, melebihi 2 kW yang biasanya diterima baterai, sampai batas yang bisa disimpannya; sisanya hilang. Satu sambaran mengisi satu baterai dan seperempat baterai lain: sambungkan penangkal ke dua baterai. Penangkal berpijar selama 5 detik setelah sambaran. Penangkal dengan blok di atasnya, atau yang menerima sinyal, tidak menangkap apa-apa.

{{recipe LightningRod}}

## Penyimpan

[[Battery]] (400 kJ): menerima dan memberi sampai 2 kW. Sisi depannya menunjukkan isinya, dalam empat bar. Kalau penuh, ia menjalankan tungku induksi selama sekitar 8 menit. Kalau dihancurkan, isinya hilang.

{{recipe Battery}}

## Mesin

### Tungku induksi

[[InductionFurnace]] (800 W): tungku tanpa bahan bakar. Pada daya penuh ia melebur satu barang dalam 5 detik dengan 4 kJ, dua kali lebih cepat dari tungku; kalau kekurangan, ia melambat. Dialognya sama dengan tungku, dengan pengukur daya di tempat bahan bakar. Corong di atasnya mengisinya dan corong di bawahnya mengosongkannya, seperti pada tungku; corong di sampingnya tidak memberinya apa-apa. Ia bercahaya selama bekerja.

{{recipe InductionFurnace}}

### Bor

[[Drill]] (2 kW): menggali kolom 3×3 di bawahnya, selapis demi selapis, sampai ke dasar dunia. Di tiap lapis ia lebih dulu menggali delapan sel di sekeliling tengah, dari utara searah jarum jam, lalu tengahnya, tempat ia memasang pipa bor sebelum turun. Satu blok memakan 1 kJ, ditambah 1,5 kJ per poin kekerasannya: tanah 1,75 kJ, batu 3,25 kJ, satu setengah detik pada daya penuh. Selapis batu butuh sekitar 15 detik.

Yang digalinya masuk ke wadah di atas bor, kalau tidak ada ke wadah di sampingnya: utara, timur, selatan, lalu barat. Tanpa wadah di sana, hasilnya jatuh di atas bor. Hancurkan bornya dan pipanya ikut lenyap; pipa itu tidak punya barang dan tidak menjatuhkan apa-apa.

Ia tidak pernah menggali lapisan yang tidak bisa digalinya sampai utuh. Ia berhenti, dan menyebutkan alasannya:

- kalau semua wadahnya penuh: *Penuh*;
- pada air, lava, atau blok di dalam air: *Kebanjiran*;
- pada blok yang tidak bisa dihancurkan apa pun, seperti batuan dasar atau obsidian: *Blok tak bisa dihancurkan*;
- pada blok yang menyimpan sesuatu, seperti peti, tungku, atau mesin listrik: *Menabrak wadah*;
- di tempat yang tidak boleh dirusak ledakan, seperti area yang dilindungi mod, portal, atau di mana pun di dunia tempat ledakan tidak merusak blok: *Terlindung*;
- di dasar dunia: *Mencapai dasar*.

Operator bisa melarang bor: di dunia yang aturan *drilling*-nya mati (*/gamerule drilling false*), bor tidak menggali apa pun dan tidak meminta daya: *Dilarang oleh aturan*.

{{recipe Drill}}

### Kumparan Tesla

[[TeslaCoil]] (2 kW): menjaga markas. Ia mengisi simpanan 2 kJ, dalam satu detik dari kosong. Paling banyak sekali per detik, kalau terisi, ia menyambar makhluk musuh terdekat yang dilihatnya dalam 8 blok dari puncaknya: busur listrik dengan 6 kerusakan (3 hati) dan dorongan kecil, yang menghabiskan simpanannya. Ia tidak pernah menyambar pemain, penduduk desa, makhluk jinak, bos, atau penjaga utama.

{{recipe TeslaCoil}}

## Membawa daya ke tempat jauh

### Tiang listrik dan kabel udara

[[PowerPole|Tiang listrik]] menghantarkan daya seperti kabel, dan menyangga kabel udara. Pegang [[WireSpool|gulungan kawat]] dan pakai pada sebuah tiang, lalu pada tiang lain: sebuah kabel tergantung di antara keduanya, dan menyatukan jaringannya seolah-olah bersentuhan. Tiap kabel memakai satu gulungan.

- Kedua tiang boleh berjarak sampai 32 blok, tanpa benda padat yang menghalangi kabel.
- Satu tiang menyangga paling banyak 4 kabel. Dua tiang yang bersentuhan sudah tersambung.
- Pakai gulungan pada dua tiang yang sudah dihubungkan kabel, dan kabelnya turun: kamu mendapat kembali gulungannya.
- Hancurkan sebuah tiang, dan kabel-kabelnya turun, masing-masing menjatuhkan gulungannya.
- Kabel menghantarkan daya selama chunk kedua tiangnya dimuat.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Pemutus

[[Breaker]] menghantarkan daya seperti kabel selama tertutup. Pakai (tombol kanan) untuk membuka atau menutupnya. Sinyal membukanya selama sinyal itu ada; ia menutup lagi saat sinyalnya hilang, kecuali kamu membukanya dengan tangan. Selama sinyal menahannya terbuka, memakainya hanya membatalkan pembukaan dengan tangan. Pemutus yang terbuka tidak menyambungkan apa pun: ia membelah jaringannya jadi dua, dan tiap sisi berjalan sendiri. Taruh satu di antara satu bagian markasmu dan sisanya, dan tuas di sampingnya mematikan bagian itu.

{{recipe Breaker}}

## Sinyal

Listrik dan sinyal bekerja sama:

- Penghasil atau mesin yang menerima sinyal berhenti: generator berhenti membakar, panel, turbin, atau kincir tidak membuat apa-apa, penangkal tidak menangkap petir, tungku induksi berhenti melebur, bor berhenti menggali, kumparan Tesla berhenti mengisi dan menyambar. [[Lever|Tuas]] di samping generator mematikannya.
- Pemutus yang menerima sinyal terbuka.
- Baterai tidak berhenti. [[Gauge|Pengukur sinyal]] dengan baterai di belakangnya membaca seberapa penuh isinya, seperti ia membaca peti: 0 saat kosong, sampai 15 saat penuh.

## Multimeter

Pegang [[Multimeter]] dan bidik blok listrik dalam jangkauan: sebuah kartu di kanan atas menampilkan yang dibacanya.

- Mesinnya: apa itu, apa yang sedang dilakukannya, daya yang diberikannya (+) atau diambilnya (-), dan energi yang disimpannya.
- Jaringannya: daya yang dibuat, diminta, dan disalurkan, energi yang tersimpan dari kapasitas baterainya, tingkat terpenuhinya (bagian dari permintaan yang disalurkan), dan berapa banyak penghasil, penyimpan, pemakai, dan penghantar yang dimilikinya.
- Grafik 30 detik terakhir: bar untuk yang dibuat, dan tanda untuk yang diminta.

{{recipe Multimeter}}

## Di atas kendaraan

[[guide:vehicles|Kendaraan]] punya jaringannya sendiri. Blok listriknya yang bersentuhan tersambung seperti di dunia, dan bekerja selagi ia berlayar, melaju, atau terbang: kabel, pemutus, baterai, panel surya, generator pembakaran, dan komponen di bawah ini. Jaringan sebuah kendaraan tidak pernah menyatu dengan jaringan dunia, atau kendaraan lain, bahkan di tempat kabelnya bersentuhan: hanya steker kapal yang menyeberangkan daya, satu arah, dari darat ke kapal.

- Turbin angin, kincir air, penangkal petir, bor, kumparan Tesla, tungku induksi, regenerator udara, dan soket darat memerlukan dunia di sekelilingnya: di kendaraan semuanya tidak melakukan apa-apa dan bertuliskan *Tidak di kendaraan*. Gulungan kawat tidak memasang kabel di sana.
- Panel surya di kendaraan memerlukan langit di atasnya, baik di kendaraan maupun di dunia. Ia memberi lebih sedikit saat kendaraan miring, dan tidak memberi apa-apa saat terbalik; di Hampa, dua kali daya tengah harinya, ke mana pun kendaraan menghadap, dan tidak ada di bayangan planet.
- [[CombustionGenerator|Generator pembakaran]] di kendaraan membakar tangki kendaraan, bahan bakar mesinnya, bukan slot sendiri: pakai bahan bakar padanya (tombol kanan) dan bahan bakar itu masuk ke tangki, seperti pada mesin. Selama kendaraan dikemudikan dalam mode Kreatif, ia tidak membakar apa-apa.
- Baterai di kendaraan mempertahankan isinya saat dunia disimpan, dan baterai yang terlepas dalam tabrakan mempertahankan isinya sendiri.
- Kendaraan yang seluruhnya berada di tempat dunia tidak dimuat diam di tempat, begitu juga jaringannya.

### Motor listrik

[[ElectricMotor]] (1 kW): menggerakkan baling-baling dan roda seperti [[VehicleEngine|mesin]], dengan daya di kendaraan sebagai ganti bahan bakar. Ia mengambil sebanyak yang diminta penggeraknya, sampai 1 kW, dan tidak ada saat diam atau selama rem menahan roda; pada daya penuh ia menggerakkan sekuat mesin. Kalau kurang daya, ia menggerakkan selemah itu. Mesin dan motor menggabungkan dayanya: mesin memberi lebih dulu, motor sisanya. Baling-baling di Hampa, tempat tidak ada yang bisa didorongnya, tidak meminta apa-apa.

{{recipe ElectricMotor}}

### Pendorong ion

[[IonThruster]] (3 kW): mendorong kendaraan menjauh dari moncongnya dengan daya saja, sepertiga sekuat [[VehicleThruster|pendorong]], tanpa membakar bahan bakar maupun ergol, dan tanpa memerlukan udara: ia mendorong di Hampa seperti di tanah. Ia mengambil dari 3 kW-nya sebanyak yang diminta gasnya; kalau kurang daya, ia mendorong lebih lemah. Karena lemah, ia dibuat untuk menjelajah Hampa tanpa ergol, dengan matahari dari panelnya: serahkan lepas landas ke [[RocketNozzle|moncong roket]]. Semburannya bercahaya sian selama mendorong.

{{recipe IonThruster}}

### Steker kapal dan soket darat

[[ShipPlug|Steker kapal]] di kendaraan mengisinya dari [[ShoreSocket|soket darat]] yang berdiri di dunia, pada jaringan darat: dermaga, landasan, stasiun.

- Taruh soketnya di tempat kapal berhenti, pada jaringan darat, dan stekernya di kapal di tempat sisi depannya menempel pada soket saat kapal ditambatkan. Steker yang ditaruh pada sebuah blok menghadap menjauh darinya; soket menghadapmu saat kamu menaruhnya.
- Steker tercolok selama kendaraannya beristirahat: berlabuh, atau lebih lambat dari setengah blok per detik. Begitu tercolok, ia baru lepas kalau melewati satu blok per detik. Kalau lepas, tertulis *Tercabut*.
- Dayanya mengalir satu arah, dari darat ke kapal: soket mengambil sampai 4 kW dari jaringannya, dan steker memberikannya ke baterai dan mesin di kapal seperti sebuah generator, lewat penyangga 8 kJ. Di kapal, ia datang setelah matahari dan sebelum generator membakar tangki. Tidak ada yang dibuat atau hilang di jalan. Kapal yang baterainya penuh tidak mengambil apa-apa: soketnya bertuliskan *Penuh*.
- Satu soket mengisi satu steker. Sisi depan keduanya menyala, dengan bunyi klik, selama energi mengalir. Setelah tercabut, steker masih memberikan sisa di penyangganya.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### Di kemudi

Di kemudi kendaraan yang punya baterai, baris di atas hotbar menambahkan isi semuanya bersama-sama, atau memberi tahu bahwa baterainya habis. Dengan motor listrik atau pendorong ion di kendaraan, tertulis *Kurang daya* kalau yang didapat kurang dari separuh yang diminta: baterainya hampir habis.

[[Multimeter|Multimeter]] membaca blok di kendaraan seperti blok di dunia: bidik satu dalam jangkauan, dari atas kendaraan atau dari sampingnya.

## Yang dikatakan sebuah mesin

| Status | Artinya |
|---|---|
| Bekerja | Ia berjalan: penghasil memberi, mesin mendapat semua yang dimintanya, kabel atau pemutus menghantarkan energi. |
| Diam | Tidak ada yang harus dilakukannya: tidak ada yang dilebur, kumparan Tesla terisi dan menunggu, penghasil yang dayanya tidak diperlukan siapa pun, baterai yang tidak menerima maupun memberi, penangkal yang menunggu petir. |
| Kekurangan | Mesin yang mendapat kurang dari yang dimintanya, dan bekerja selambat itu. |
| Dihentikan sinyal | Ia menerima sinyal. |
| Tanpa bahan bakar | Generator yang tidak punya apa-apa untuk dibakar. |
| Tanpa langit | Panel surya atau penangkal petir dengan blok di atasnya. |
| Malam | Panel surya pada malam hari. |
| Tanpa angin | Turbin angin di ketinggian laut atau lebih rendah. |
| Terhalang | Turbin angin yang piringannya berisi blok, atau piringan turbin lain. |
| Tanpa air | Kincir air tanpa air mengalir atau air terjun di sekeliling porosnya. |
| Penuh | Baterai yang menyimpan semua yang bisa disimpannya; bor yang wadahnya penuh; [[AirRegenerator|regenerator udara]] yang ruangannya penuh udara; [[ShoreSocket|soket darat]] yang kapalnya tidak menerima lagi. |
| Kebanjiran | Bor yang mencapai air, lava, atau blok di dalam air. |
| Blok tak bisa dihancurkan | Bor yang mencapai blok yang tidak bisa dihancurkan apa pun. |
| Menabrak wadah | Bor yang mencapai blok yang menyimpan sesuatu. |
| Terlindung | Bor yang mencapai tempat yang tidak boleh dirusak ledakan. |
| Mencapai dasar | Bor di dasar dunia. |
| Mengisi | Baterai yang menerima energi. |
| Mengosongkan | Baterai yang memberi energi. |
| Terbuka | Pemutus yang terbuka. |
| Tidak tersambung | Ia tidak menyentuh blok listrik lain. |
| Jaringan terlalu besar | Jaringannya melewati batas: tidak ada yang mengalir. |
| Tidak di kendaraan | Turbin angin, kincir air, penangkal petir, bor, kumparan Tesla, tungku induksi, regenerator udara, atau soket darat di kendaraan: ia memerlukan dunia di sekelilingnya, dan tidak melakukan apa-apa di sana. |
| Dilarang oleh aturan | Bor di dunia yang aturan *drilling*-nya mati. |
| Tidak kedap | [[AirRegenerator|Regenerator udara]] yang mengembus ke tempat yang bukan ruang kedap: tertutup dinding, di udara terbuka, atau di ruangan yang berlubang. Ia tidak meminta daya. |
| Hanya di kendaraan | [[ShipPlug|Steker kapal]], [[ElectricMotor|motor listrik]], atau [[IonThruster|pendorong ion]] di dunia: ia hanya bekerja di kendaraan, dan tidak melakukan apa-apa di sini. |
| Tercabut | [[ShipPlug|Steker kapal]] yang sisi depannya tidak menempel pada [[ShoreSocket|soket darat]] mana pun, atau soket yang tidak ditempeli steker. Steker hanya tercolok selama kendaraannya beristirahat: berlabuh, atau hampir diam. |

## Perlu diketahui

- Hanya blok di chunk yang dimuat yang ikut serta: jaringan yang masuk ke chunk yang tidak dimuat berjalan tanpa yang ada di sana.
- Air dan lava yang mengalir tidak pernah menghanyutkan blok listrik maupun pipa bor: keduanya berhenti seperti pada dinding.

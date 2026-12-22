# Kendaraan

Perahu, mobil, pesawat, dan kapal udara dibangun blok demi blok, lalu digerakkan oleh fisika: kendaraan mengapung di atas air yang didesak lambungnya, melaju di atas rodanya, terbang dengan sayapnya. Blok apa pun bisa dipakai; beberapa komponen membuatnya bergerak.

## Membangun kendaraan

1. Taruh [[VehicleCore|inti kendaraan]] di tempat kamu ingin mulai: ia lepas dari kisi dunia dan menjadi kendaraan satu blok, berlabuh, supaya tidak jatuh selagi kamu membangun.
2. Taruh blok padanya, dan pada blok yang sudah dipasang di sana: semuanya milik kendaraan, bukan milik dunia. Hancurkan seperti blok biasa.
3. Taruh kemudi di tempat duduk pengemudinya: ia menghadap ke arah depan kendaraan.
4. Pakai intinya (tombol kanan) dengan tangan kosong, atau dengan alat, untuk mengangkat jangkar: kendaraannya jatuh, mengapung, atau menggelinding. Pakai lagi untuk menurunkan jangkar di tempatnya berada. Kamu mendengar rantainya, dan baris di atas hotbar memberi tahu keadaannya. Dengan blok di tangan, tombol kanan menaruhnya pada inti, seperti pada blok mana pun.

Semua komponen dibuat lewat kerajinan: penjelajah barang menunjukkan caranya. Dalam mode Kreatif, */vehicle spawn* meluncurkan kendaraan siap pakai di depanmu: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane*, atau *airship*. */vehicle save <name>* menyimpan kendaraan yang terdekat denganmu sebagai cetak biru, yang diluncurkan lagi oleh */vehicle spawn <name>*.

## Komponennya

| Komponen | Fungsinya |
|---|---|
| Kemudi | Kursi pengemudi; bagian depan kendaraan adalah arah hadapnya |
| Mesin | Memberi tenaga ke baling-baling dan roda; makin banyak mesin, makin besar tenaganya. Membakar bahan bakar |
| Baling-baling | Mendorong searah hadapnya, di udara dan empat kali lebih kuat di air; perlu mesin |
| Roda | Menggelinding di tanah, porosnya searah hadapnya; yang di depan bagian tengah berbelok. Taruh di sudut-sudut lapisan terbawah: roda menahan lambung sedikit di atas tanah |
| Sayap | Pelat datar yang mengangkat dan menstabilkan saat udara atau air mengalir melewatinya |
| Flap | Sayap yang digerakkan pengemudi: kemudi angkat, aileron, atau kemudi arah menurut letaknya |
| Balon | Mengangkat di udara, dan menjaga ketinggian kendaraan |
| Pendorong | Mendorong kuat searah hadapnya, tanpa mesin; membakar bahan bakar dua kali lebih cepat |
| Giroskop | Menjaga kendaraan tetap tegak dan memutarnya pada sumbu tegaknya |

Selagi kamu memegang komponen, kendaraan yang terdekat denganmu menunjukkan bagaimana ia akan bergerak: titik beratnya (emas), arah depannya (putih), arah dorong tiap baling-baling (hijau) dan pendorong (oranye), daya angkat tiap sayap (biru), dan tiap roda.

## Bahan bakar

Mesin dan pendorong membakar yang dibakar tungku: [[Coal|batu bara]], [[Charcoal|arang]], papan, tongkat, ember lava. Pakai bahan bakar pada mesin atau pendorong (tombol kanan) untuk menuang satu ke tangki kendaraan, yang memuat dua puluh batu bara; mengendaplah untuk menaruh blok padanya. Mesin pada tenaga penuh membakar satu batu bara dalam 80 detik, seperti tungku; saat diam atau berlabuh, kendaraan tidak membakar apa-apa. Kalau bahan bakarnya habis, mesin dan pendorongnya berhenti; balon, sayap, dan giroskop tidak memerlukannya. Kendaraan yang diluncurkan */vehicle spawn* datang dengan tangki penuh, dan yang dikemudikan dalam mode Kreatif tidak membakar apa-apa.

## Mengapung

Tiap blok seberat bahannya: papan mengapung, batu dan besi tenggelam. Udara yang terkurung lambung juga dihitung: palka yang berdinding di semua sisi dan hanya terbuka di atas mengapungkan lambung yang berat, sampai sebuah lubang di lantai atau dindingnya memasukkan air.

## Perahu

Perahu bisa dibangun dari modul lambung, masing-masing satu potong lambung utuh selebar 3, 5, atau 7 blok: haluan, bagian lambung sepanjang yang kamu mau, buritan. Taruh yang pertama pada sisi [[AnchorWinch|derek jangkar]], inti perahu (kalau dipakai dengan tangan kosong, ia menurunkan atau mengangkat jangkar, seperti Inti Kendaraan), dan yang berikutnya pada yang sebelumnya. Di atas dek dipasang [[HelmSeat|kursi kemudi]], [[ShipWheel|roda kemudi]], atau [[Wheelhouse|ruang kemudi]], semuanya kemudi yang menghadap ke depan, [[Cabin|kabin dek]], dan [[Lifeboat|sekoci]].

- [[OutboardMotor|Motor tempel]], di papan buritan, adalah mesin dan baling-baling sekaligus: ia membakar bahan bakar dan berputar saat kamu berbelok.
- [[ShipScrew|Baling-baling dan kemudi]], di bawah buritan, mendorong lebih kuat dari baling-baling biasa tapi memerlukan mesin; daun kemudinya hanya membelokkan perahu selama perahu bergerak. [[ShipFunnel|Cerobong kapal]] adalah mesin yang setara tiga mesin.
- [[SailMast|Tiang dan layar utama]] tidak memerlukan bahan bakar: maju mengembangkan layar, dan angin laut menggerakkan perahu, paling baik dengan angin dari samping, sedikit kurang dengan angin dari belakang, dan tidak sama sekali kalau lurus melawannya. Angin berputar perlahan dalam beberapa hari.
- [[Foresail|Cucur dan layar depan]] di haluan membuat semua layar di perahu menarik lebih dekat ke arah angin: perahu yang memilikinya bisa mengarah lebih tinggi sebelum terhenti angin, dan melaju lebih baik saat melawan angin.
- Angin menguat saat hujan, dan bertiup paling kencang saat badai petir. Layar dikurangi satu kali, lalu dua kali, seiring menguatnya angin: layarnya turun sedikit dan mendorong lebih lemah, sehingga perahu di tengah badai berlayar kira-kira sekuat saat angin sedang, dan tetap tegak.
- Di kemudi perahu layar, mawar angin di sudut menunjukkan dari mana angin datang terhadap haluan, seberapa kencang tiupannya, arah layarnya (angin buritan, angin buritan serong, angin samping, angin haluan serong, melawan angin, terhenti angin), seberapa kuat layar menarik di sana, dan berapa kali layar dikurangi. Panji di puncak tiang berkibar mengikuti angin, dan angin menggores air di sekitarmu, makin banyak makin kencang tiupannya.

Pewarna yang dipakai pada lambung, ruang kemudi, kabin dek, cerobong, atau sekoci mengecatnya, satu pewarna tiap modul: pewarna biru memberi biru tua, putih dan abu-abu muda memberi putih, merah, oranye, merah muda, dan magenta memberi merah, hijau dan limau memberi hijau, hitam dan abu-abu memberi hitam, dan cokelat atau kuning mengembalikan kayu berpernis. Lambung menerima warnanya di sisi atas, dengan garis air yang kontras; kabin di dindingnya, dengan lis yang serasi. Cat antiteritip, dek, dan kuningannya tetap seperti semula.

Di bawah dek, perahu bisa punya ruangan. Lambung selebar 5 dan 7 punya bagian berongga: [[HollowHull|bagian palka]], [[HullBulkhead|sekat]] untuk menutup tiap ujung palka, dan [[HullCompanion|tangga dek]], yang lubang terbuka dan tangganya membawamu turun dan naik lagi. Palkanya setinggi 2 blok: berjalanlah di dalamnya, bangun di dalamnya, taruh ranjang, peti, atau ruang mesin di sana. Udara yang dikurungnya mengapungkan perahu setinggi lambung pejal, dan lunas berpemberat di bawahnya menjaga perahu tetap tegak. Air tidak masuk lewat lubang dek, tapi lubang di bawah garis air membanjiri palka.

Di laut lepas, alun bergerak di bawah perahu: perahu naik turun, mengangguk, dan mengoleng bersamanya, perahu kecil lebih dari kapal besar, dan lebih lagi saat hujan dan badai; kolam dan teluk sempit tetap tenang. Perahu yang melaju memercikkan air dari haluannya dan meninggalkan jejak buih yang memudar di belakangnya. Kamu mendengar air menampar lambung, dan lambung kayu berderit saat berayun.

Kapal besar dibangun dari lambung selebar 9: [[GreatBow|haluan besar]], [[GreatHull|bagian lambung besar]], dan [[GreatStern|buritan besar]], dan di bawah dek [[GreatHollowHull|bagian palka besar]], [[GreatBulkhead|sekat besar]], dan [[GreatCompanion|tangga dek besar]], dengan palka setinggi 3 blok. Di atas deknya:

- [[PassengerDeck|Dek penumpang]], selebar tujuh blok dan sepanjang lima, ditumpuk di atap dek di bawahnya: dua atau tiga membentuk dek-dek kapal pesiar. [[ShipBridge|Anjungan]] di puncaknya adalah kemudi, dengan sayap sampai ke sisi kapal.
- [[DeckCrane|Derek dek]]: pakai dengan tangan kosong dan ia mengangkat isi wadah terdekat di darat (peti di dermaga, dalam 10 blok mendatar dan 9 ke bawah) ke wadah terdekat di kapal, sebanyak yang muat; mengendap dan pakai untuk membawa muatannya kembali ke darat. Lengannya berayun keluar, kaitnya turun mengambil muatan dan membawanya ke seberang; ia sibuk selama beberapa detik.
- [[SternRamp|Rampa buritan]] berdiri di buritan sebagai pintu. Pakai untuk menurunkannya: ujungnya turun ke dermaga atau pantai di belakang, atau menggantung di atas air. Kemudikan mobil naik ke sana, berhenti di dek, dan mobilnya ikut bersama kapal, ke mana pun kapal berlayar, sampai kamu mengemudikannya turun. Pakai rampanya lagi untuk menaikkannya, kalau tidak ada yang menghalangi.

*ferry* dan *liner* dibangun begitu: */vehicle spawn ferry*, */vehicle spawn liner*.

## Di bawah laut

Kapal selam dibangun dari lambung tekan, selebar 5 dan sedalam 5: [[PressureBow|haluan kapal selam]], bagian-bagian [[PressureHull|lambung tekan]], [[PressureStern|buritan dan baling-baling kapal selam]] untuk menutup ujungnya, dan di antaranya [[BallastTank|tangki pemberat]]. Tiap bagian memuat ruangan selebar 3 dan setinggi 2 di atas lantai berisi baterai; bagian yang bersambung ujung ke ujung berbagi ruangan itu, dan tangki, haluan, atau buritan menutupnya. [[PortholeHull|Jendela bundar]] membuatmu bisa melihat laut di luar, [[ConningTower|menara komando]] punya menara dan lubang palkanya, dan [[HelmSeat|kursi kemudi]] di lantai ruangan adalah kemudinya. Derek jangkarnya, yaitu intinya, dipasang di dek.

- **Menyelam.** Di kemudi, Mengendap mengisi tangki pemberat: kapalnya makin berat dan turun. Lompat mengosongkannya, dan ia naik. Lepaskan keduanya di bawah permukaan dan ia menjaga kedalamannya: tangkinya mengambil atau mengeluarkan seperlunya, dan siripnya menahannya di ketinggian saat kamu melepas tombol. Di permukaan, tangkinya tetap seperti adanya.
- **Lubang palka.** Pakai menara komando untuk membuka atau menutup lubang palkanya, di belakang menara, di atas tangga yang turun ke ruangan. Ia tidak terbuka di dalam air, dan tangkinya tidak terisi selama ia terbuka: tutup sebelum menyelam.
- **Bernapas.** Udara di ruangan yang tertutup tetap di sana: awaknya bernapas di kedalaman berapa pun, dan melihat laut lewat jendela bundar.
- **Baling-baling.** Motor listrik di buritan setara tiga mesin dan membakar bahan bakar kapal; daun kemudinya membelokkan.
- **Pengukur.** Di kemudi, baris di atas hotbar menunjukkan kedalaman di bawah permukaan dan seberapa penuh tangkinya.
- [[Searchlight|Lampu sorot]] di dek menyorotkan cahaya kuat ke depan selama kapal melaju, kapan saja di dalam air dan pada malam hari di atasnya. Pakai untuk mematikan atau menyalakannya.

[[DivingBell|Lonceng selam]] tergantung dari tiang derek di papan buritan sebuah perahu. Pakai untuk menurunkan loncengnya dengan kabel sampai satu blok di atas dasar, paling dalam 24 blok, dan sekali lagi untuk mengangkatnya. Loncengnya menahan udaranya di kedalaman berapa pun: berenanglah naik ke dalamnya untuk bernapas, atau turunlah lewat kabelnya.

*submarine* dan *tender*, yang membawa lonceng selam, dibangun begitu: */vehicle spawn submarine*, */vehicle spawn tender*. Di arena pamer, keduanya mengapung di atas lubang yang digali cukup dalam untuk menyelam.

## Pelabuhan

Pelabuhan dibangun dari [[QuayStone|batu dermaga]], bertepi [[QuayEdge|tepi dermaga]] di sepanjang air, dengan [[Bollard|bolar]] di atasnya untuk menambatkan kapal.

- **Menambat.** Pakai [[MooringLine|tali tambat]] pada perahu, di tempat kamu ingin mengikatnya, lalu pada bolar atau [[MooringBuoy|pelampung tambat]] dalam 24 blok: seutas tali menghubungkan keduanya. Talinya menggantung kendur selama perahu diam tenang, dan menahannya, tegang, melawan angin, alun, dan mesinnya sendiri. Pakai lagi pada perahu, atau dengan tangan kosong pada tiangnya, untuk melepas dan mengambilnya kembali. Satu perahu menerima sampai delapan tali. Hancurkan bolar atau pelampungnya, dan talinya putus dan jatuh di sana.
- **Pelampung** ditaruh di air: apungannya naik turun mengikuti alun di atasnya.
- [[LighthouseLantern|Lentera mercusuar]] bersinar sepanjang waktu, dan pada malam hari ia menyapukan berkas cahaya berkeliling di atas laut.
- [[Slipway|Landasan luncur]] adalah jalur kayu berpelumas: perahu di atasnya meluncur di sepanjangnya, searah pemasangannya, menjauh dari yang memasangnya, dan masuk ke air di ujungnya.
- [[ShipGantry|Derek kapal]] di pangkal landasan luncur, di samping blok pertamanya atau satu blok di atasnya, hanya membangun perahu, di atas landasan, dari yang kamu bawa dan peti di sampingnya (gratis dalam mode Kreatif), lalu membiarkannya meluncur turun ke air.

Arena pamer kendaraan punya pelabuhan di sepanjang kolamnya: dermaga dengan perahu yang ditambatkan, sebuah pelampung, mercusuar di ujungnya, dan landasan luncur dengan dereknya.

## Mata pencaharian di laut

Laut juga memberi penghidupan:

- [[TrawlWinch|Derek pukat]] di buritan, menghadap ke depan: pakai dengan tangan kosong untuk menebar jaring, dan sekali lagi untuk menariknya. Selama jaringnya terulur di belakang dan perahu melaju di laut lepas, di atas air sedalam paling sedikit 6 blok, ikan laut (kod, makerel) masuk ke peti dan palka di perahu: makin banyak kalau makin cepat menariknya dan makin dalam airnya. Ia tidak menangkap apa-apa saat diam, di kolam dan sungai, atau di perairan dangkal. *trawler* membawa satu.
- [[CrabPot|Bubu kepiting]] yang dipakai di air tenggelam ke dasar, dan sebuah pelampung menandainya. Di bawah air sedalam paling sedikit 3 blok, ia perlahan terisi kepiting dan lobster; pakai pelampungnya untuk mengangkatnya, dan bubunya tetap di bawah, diberi umpan lagi. Ikan laut, kepiting, dan lobster dimasak di tungku.
- [[TradePost|Kantor pelabuhan]] adalah peti yang membagikan kontrak pengiriman: tiap hari, ia terisi [[CargoCrate|peti kargo]] yang ditujukan ke kantor lain yang berjarak paling sedikit 256 blok, sama untuk semua orang. Masukkan ke kantor tujuannya (keterangan peti menyebutkan di mana): ia membayar dengan koin, makin jauh makin banyak. Satu rute memerlukan dua kantor, yang ditaruh pemain.
- [[Lifeboat|Sekoci]] yang dipakai dengan tangan kosong diturunkan di samping kapalnya dan menjadi perahu tersendiri, dengan motor tempel dan kursi: kemudikan ke darat atau ke kapal lain, bawa kembali ke sisi kapal, dan pakai dudukannya yang kosong untuk mengangkatnya ke atas kapal lagi.

## Mengemudi

Duduklah di kemudi dengan tombol kanan, dan tinggalkan dengan **Tinggalkan kemudi** (F).

| Tombol | Di kemudi |
|---|---|
| Maju, Mundur | Gas, maju atau mundur (lebih lambat) |
| Geser kiri, Geser kanan | Berbelok |
| Lompat | Naik: mendaki dengan balon, menukik ke atas dengan sayap; di mobil, yang tidak punya apa pun untuk mendaki, rem |
| Mengendap / terbang turun | Turun, menyelam |

Selama kamu mengemudi, baris di atas hotbar menunjukkan kecepatan, ketinggian, dan sisa bahan bakar. Dalam sudut pandang orang ketiga kamera mengikuti seluruh kendaraan.

Mobil yang tidak ditopang rodanya, misalnya dua di satu sisi atau satu di tiap ujung, bertumpu pada lambungnya: lambungnya terseret di tanah dan mobilnya hampir tidak bergerak. Baris di atas hotbar memberitahukannya; taruh roda di keempat sudutnya.

Sayap yang datar mengangkat seolah-olah sedikit mendongak: pesawat yang dibangun datar lepas landas begitu cukup cepat. Tarik ke atas untuk naik lebih awal.

## Di atas kendaraan

Berjalanlah di dek yang bergerak seperti di tanah: kamu ikut bersamanya, ia berbelok di bawahmu dan pandanganmu ikut berputar. Berjalan keluar dari sisinya, atau biarkan ia terlalu miring, dan kamu kembali ke dunia, dengan kecepatan yang dimilikinya.

## Tabrakan

Makin keras kendaraan menabrak, makin banyak yang hancur, dari titik benturan ke arah dalam:

- **Pendaratan atau senggolan** tidak menghancurkan apa pun.
- **Benturan kasar** merusak modul: satu [[IronIngot|batangan besi]] memperbaiki masing-masing.
- **Benturan keras** melepaskan komponen, yang lebih lunak dulu: kaca dan wol sebelum kayu, kayu sebelum besi. Semuanya tergeletak di tempat jatuhnya: bongkar seperti kendaraan lain, begitu juga isi petinya.
- **Pada kecepatan penuh**, modul pecah menjadi [[HullPlate|pelat lambung]], yang empat di antaranya dilebur kembali jadi satu batangan besi, dan tangki yang masih berisi ergol meledak.

Yang ada di atasnya juga terluka, dan tidak selamat dari tabrakan terkeras. Kaki pendarat menyerap sebagian benturan. Dua kendaraan yang bertabrakan membagi benturannya, dan yang lebih ringan lebih menderita. Di kemudi kapal, sebuah alarm memberi tahu kapan harus mengerem. Kendaraan yang terbelah dua melanjutkan sebagai dua kendaraan, masing-masing dengan kecepatan yang dimilikinya.

Kendaraan menyingkirkan siapa pun yang berdiri di jalannya; lebih cepat dari 6 blok per detik, ia juga melukainya, makin cepat makin parah.

## Perlu diketahui

- Kendaraan berhenti di tempat dunia di sekitarnya tidak dimuat, dan menunggu.
- Kendaraan di dunia disimpan bersamanya, di tempatnya.

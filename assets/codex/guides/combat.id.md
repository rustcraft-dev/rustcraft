# Pertarungan

Sebuah pukulan baru memberi kerusakan penuh setelah senjatamu terisi ulang. Tunggu di antara ayunan, pukul saat jatuh untuk pukulan kritis, dan biarkan zirah serta perisai menahan balasan para makhluk. Semua senjata tercantum di [[page:weapons|halaman senjata]], semua bagian zirah di [[page:armour|halaman zirah]].

## Jarak dekat

Klik kiri makhluk dalam jangkauan untuk memukulnya. Pedang, [[Spear]], gada, dan [[Dagger]] hanya untuk menyerang: senjata ini tidak menghancurkan blok apa pun selain tempat tidur. Kerusakan sebuah pukulan dihitung dalam empat langkah:

1. **Kerusakan senjata**: 1 dengan tangan kosong atau benda apa pun yang bukan senjata, ditambah 1 per level Ketajaman.
2. **Efek**: [[effect:Strength]] menambah 3 per level, [[effect:Weakness]] mengurangi 2 per level, tidak pernah di bawah 1.
3. **Isi ulang**: pukulan penuh memberi semuanya, pukulan yang langsung diayunkan hanya seperlimanya. Di antara keduanya, ia naik menurut kuadrat pengisiannya: terisi setengah memberi 40%.
4. **Pukulan kritis** mengalikan hasilnya dengan 1,5. Tiap pukulan memberi setidaknya 1.

### Senjata dan isi ulang

Menahan tombol membuatmu mengayun lagi begitu senjatanya terisi ulang. Berganti ke barang lain memulai isi ulang dari nol. Tangan kosong terisi ulang dalam 0,4 dtk.

{{table combat.melee | Senjata | Kerusakan | Isi ulang | Kerusakan per detik | Aus per pukulan | Ketahanan | Tidak ada | Tidak pernah aus}}

Pedang memberi 4, kapak 6, dan alat lain 2, ditambah 1 untuk batu atau perunggu, 2 untuk besi, dan 3 untuk berlian; kayu dan emas tidak menambah apa-apa. Beliung mewakili sekop dan cangkul, yang pukulannya sama.

### Pukulan kritis

Pukulan yang terisi setidaknya 90% selagi kamu **jatuh** (di udara, bergerak turun, tidak terbang atau berenang) menjadi kritis: **kerusakan x1,5**. Lompat, lalu pukul saat turun.

### Sapuan

Pukulan pedang yang terisi setidaknya 90% selagi kamu berdiri **di tanah** juga menyapu: semua makhluk lain dalam 2 blok dari sasaran, dan di depanmu, menerima sepertiga kerusakannya (setidaknya 1).

### Jangkauan dan pental

- Kamu menjangkau makhluk **3 blok** dari matamu, atau **5 dengan tombak**.
- Pukulan penuh melempar makhluk ke belakang dengan 6 blok per detik, pukulan terburu-buru setengahnya. Gada melempar 2,2 kali lebih jauh.
- Makhluk yang kamu pukul tidak bisa terluka lagi selama 0,5 dtk, dan hewan yang kamu pukul lari selama 5 dtk.
- Pukulan ke pemain lain dinilai di tempat layarmu menampilkannya, sampai 300 md ke belakang: ping-mu tidak membuatmu meleset dari pemain yang kamu pukul di layar. Apakah ia terluka, menangkis dengan perisai, atau masih kebal dari pukulan sebelumnya dinilai menurut keadaan saat ini, dan pemain yang sejak itu sudah berada di balik dinding atau di luar jangkauan tidak kena.
- Pukulan yang dikonfirmasi server menahan gambar sejenak, lebih lama untuk pukulan kritis, perisai yang dijatuhkan, atau pukulan mematikan, dan memercikkan bunga api di sisi yang terkena: putih, emas untuk pukulan kritis, biru untuk pukulan yang dihentikan perisai, serpihan kayu untuk perisai yang dijatuhkan. Pukulan yang kamu terima menunjukkan arahnya dengan tanda merah di sekitar bidikan. Tiap senjata mendesing saat diayunkan dan meninggalkan jejak bilahnya, dalam warna timmu, dan bunyi pukulan mengikuti zirah yang dikenainya.
- Kulit kayu [[mob:Stumpling]] menangkis pukulan dari depan. Kapak menyingkirkan pertahanannya selama 4 detik, dan kapak memberinya 1,5 kali kerusakan.

### Keausan senjata

Tiap pukulan yang kena membuat pedang, gada, atau [[Dagger]] aus 1, dan alat lain 2: kapak atau beliung yang dipakai sebagai senjata aus dua kali lebih cepat. Tombak dan kapak lempar tidak pernah aus. Perbaiki senjata yang aus di [[Anvil]] (lihat [[page:enchanting|pesona dan landasan]]).

## Pedang bersilang

Aturan /gamerule combat menentukan cara pemain bertarung: **crossed** (bawaan) atau **classic**. Semua yang di atas adalah aturan klasik; dengan pedang bersilang, yang dipakai semua dunia kecuali operator memilih classic, senjata bertarung seperti berikut.

### Irama

- Tidak ada pukulan terburu-buru: klik hanya memukul setelah senjata terisi ulang, selalu dengan kerusakan penuh. Klik yang terlalu cepat sampai 0,15 dtk disimpan, dan memukul begitu bisa.
- Pengukur isi ulang di bawah bidikan berubah menjadi **emas** saat penuh, selama 0,25 dtk: pukulan di jendela itu merangkai. Pukulan ketiga dalam rangkaian adalah **pukulan penutup**: ada ancang-ancang 0,12 dtk yang terlihat oleh lawanmu, ia melempar dua kali lebih jauh dan ke atas, memingsankan lebih lama, dan pukulanmu berikutnya menunggu 0,2 dtk lebih lama.
- Pukulan di udara setelah 0,25 dtk jatuh atau melompat adalah **pukulan udara**: kerusakan x1,25. Kritis dari lompatan tidak ada lagi.

### Pukulan bertenaga

Tahan tombol 0,26 dtk untuk mengisi pukulan bertenaga senjatamu; bilahnya bersinar emas dan semua orang melihatnya. Lepas setelah 0,44 dtk pengisian, total 0,7 dtk ditahan, dan ia memukul begitu senjata terisi ulang (lihat Persenjataan di bawah; pedang **menerjang**: langkah pemain anggar sejauh satu setengah blok di tanah, lalu pukulan berat, kerusakan x1,35, lemparan 8 blok per detik, 45 postur; kalau dilepas di udara, terjangannya batal). Kalau dilepas lebih awal, hanya pukulan pertama yang terjadi. Mengangkat tangkisan saat mengisi adalah **tipuan**: itu memakan 15 posturmu.

Selama mengisi, kamu berjalan dengan sekitar dua pertiga kecepatanmu, kecuali dengan tombak. Senjatamu tertarik ke belakang di tanganmu dan pengukur di bawah bidikan terisi dalam warna kuning sawo; begitu terisi, pengukurnya menjadi emas, senjatanya bergetar, dan terdengar bunyi klik. Selama klikmu menghancurkan blok yang kamu bidik, seperti kapak pada pohon, kamu menambang dan tidak ada yang terisi.

### Pertahanan dan tangkisan

- Tahan tombol pakai dengan pedang, tombak, atau belati dan tanpa perisai di tangan kedua untuk mengangkat **tangkisan**: ia langsung terangkat, **memotong separuh kerusakan** setiap pukulan dari sisi depanmu, yang juga tidak memingsankanmu, dan kamu berjalan dengan sepertiga kecepatanmu. Ia tidak menghentikan tembakan.
- Tangkisan yang diangkat **0,17 dtk atau kurang** sebelum pukulan adalah **tangkisan sempurna**: kerusakannya tetap separuh, tapi tidak ada postur yang hilang, muncul kilatan emas dan bunyi denting, dan penyerangmu terhuyung selama 0,6 dtk. Pukulanmu berikutnya padanya dalam 1,1 dtk adalah **serangan balasan**: kerusakan x1,5.
- Perisai menghentikan seluruh kerusakan. Ia juga langsung terangkat, dan kehilangan postur separuhnya saja. Tangkisan sempurnanya tidak membuat siapa pun terhuyung, tapi mengembalikan anak panah ke arah datangnya.
- Terhadap makhluk pun, tangkisan memotong pukulan separuh dan perisai menghentikannya; tangkisan sempurna membuat makhluk itu menunggu sebelum memukul lagi.

### Postur

Posturmu berisi 100 poin, ditampilkan di bawah pengukur isi ulang selama tidak penuh. Tiap pukulan yang mengenai tangkisanmu mengurasnya: 18 untuk pukulan biasa, 30 untuk pukulan penutup, 45 untuk terjangan, 35 untuk bacokan, 40 untuk hantaman turun atau pukulan berat makhluk; kapak menguras 1,6 kali lebih banyak, dan perisai separuhnya. Dua bacokan kapak mematahkan tangkisan yang penuh: tidak ada senjata lain yang bisa melakukannya dalam dua pukulan. Postur pulih 28 per detik setelah 0,9 dtk tidak menangkis. Pada 0 **tangkisanmu patah**: kamu terhuyung selama 0,95 dtk, pukulan padamu dalam 1,3 dtk menjadi serangan balasan, dan posturmu kembali ke 55. Ini menggantikan perisai yang dijatuhkan selama 5 detik.

### Pingsan sesaat

Pemain yang dipukul pemain lain tidak punya saat kebal: ia malah **pingsan sesaat**, selama 0,23 dtk setelah pukulan biasa, 0,52 dtk setelah pukulan penutup, dan 0,48 dtk setelah pukulan bertenaga. Selagi pingsan atau terhuyung, ia tidak bisa memukul, menangkis, atau meluncur, dan bergerak lambat. Tiap pukulan dalam rangkaian memberi 15% lebih sedikit dari sebelumnya (x0,85, x0,72...), sampai sasarannya kembali ke tanah dan tidak lagi pingsan. Pukulan makhluk, jatuh, dan api tetap memberi saat kebal.

### Pental yang hidup

- Pukulan **menambahkan** dorongannya ke gerakanmu saat itu, bukan menggantikannya: berlari ke arah lawan mengurangi sebagian dorongan, pukulan di udara di atas pukulan lain melempar lebih jauh. Pukulan biasa melempar sekitar satu seperempat blok, pukulan penutup sekitar sembilan. Mengendap tidak lagi memotongnya separuh.
- Saat terlempar, tahan sebuah arah untuk membelokkan lemparan: searah kamu terbang seperlima lebih jauh, berlawanan seperlima lebih pendek, menyilang sedikit ke sisi itu.
- **Bangkit cepat**: saat terlempar, tekan tombol meluncur dan berguling kurang dari 0,22 dtk sebelum mendarat, dan kamu langsung bangkit dalam gulingan, ke arah yang kamu tahan, tidak lagi pingsan, rangkaian pukulannya terputus, dan kebal selama 0,22 dtk. Tidak perlu pelindung lutut. Ini juga memotong separuh kerusakan jatuh, tapi tidak di Celah, tempat tidak ada yang melunakkan jatuh.
- **Terhantam dinding**: kalau terlempar ke dinding lebih cepat dari 6,5 blok per detik (pukulan penutup, pukulan bertenaga, gada), kamu menghantamnya dalam debu dan serpihan: tumbang selama 0,65 dtk, tidak bisa bergerak atau memukul, dan pukulan berikutnya yang kamu terima dalam 1,1 dtk menjadi serangan balasan. Makhluk yang terlempar ke dinding oleh pukulanmu juga terhantam: ia terbaring diam sejenak dan menerima x1,5 dari pukulanmu berikutnya.

### Pukulan momentum

- **Momentum**: pukulan sambil berlari ke arah lawan lebih keras dan melempar lebih jauh, sampai 30%: tidak ada tambahan saat berjalan, makin besar makin cepat kamu mendekatinya, dan penuh mulai 16 blok per detik (luncuran di turunan, lesatan Sayap Badai, ayunan kait). Pukulan dalam 0,4 dtk setelah tendangan dinding mendapat tambahan setidaknya 15%. Pukulan yang mendapat tambahan 10% atau lebih meletup jadi bara hangat dengan debuman lebih berat. Terjangan pedang sudah punya langkahnya sendiri dan tidak mendapat tambahan lagi.
- **Elakan**: di tanah dengan pedang, kapak, tombak, gada, atau belati, tombol meluncur dan berguling melangkah 3 blok (2 dengan belati) ke arah yang kamu tahan, atau ke belakang kalau kamu tidak menahan apa-apa, dan tidak ada pukulan pemain yang mengenaimu selama 0,15 dtk. Kamu bisa mengelak dari posisi menangkis, tidak selagi pingsan, dan sekali tiap 0,65 dtk. Menekan tombolnya sambil berlari tetap membuatmu meluncur, kalau kamu memakai Pelindung Betis Luncur. Tidak perlu aksesori; di tempat luncuran dilarang, elakan juga dilarang.
- **Sapuan kaki**: meluncur ke arah pemain menjatuhkannya, sekali per luncuran: 2 kerusakan, terangkat, dan pingsan selama 0,4 dtk.
- **Hantaman turun**: di udara, setidaknya satu setengah blok di atas tanah, tahan mengendap dan klik dengan senjata jarak dekat: kamu menukik lurus ke bawah dengan 24 blok per detik. Di tempatmu mendarat, gelombang kejut mengguncang semua pemain dan makhluk dalam 2,8 blok: x1,2 kerusakan senjatamu (7 dengan pedang besi), 40 postur dari tangkisan, pingsan 0,56 dtk, terlempar ke atas dan menjauh. Tidak ada tangkisan sempurna untuknya. Setelah itu kamu memulihkan diri selama 0,26 dtk, tidak bisa memukul, menangkis, atau mengelak. Lompatan dari tanah datar terlalu rendah untuk hantaman turun.

### Persenjataan

Tiap senjata punya ketukan, pukulan bertenaga, hantaman turun, dan tombol pakainya sendiri:

- **Pedang**: ringan, ringan, penutup; ditahan, terjangan. Pukulan penuh di tanah juga menyapu pemain di samping sasaran dan di depanmu: masing-masing sepertiganya.
- **Kapak**: ditahan, **bacokan** (kerusakan x1,25, 35 postur, 56 dengan bobot kapak): dua di antaranya mematahkan tangkisan penuh. Hantaman turunnya menghantam tanah, dan menguras tangkisan seperti pukulannya. Tombol pakai **mengait**, bukan menangkis: tangkisan atau perisai yang terangkat di hadapanmu ditarik ke samping selama 1,5 dtk, sekali tiap 2,5 dtk.
- **Tombak**: ketukannya menjangkau 5 blok; ditahan, **serudukan** yang kerusakannya naik bersama kecepatanmu ke arah lawan, sampai dua kali lipat pada 13 blok per detik (satu setengah kali saat berlari). Hantaman turunnya adalah **tukikan**: kerusakan x1,5 dalam 2 blok. Tangkisannya yang panjang mendorong mundur siapa pun yang memukulnya.
- **Gada**: pukulan lambat yang melempar 2,2 kali lebih jauh; ditahan, **gempa** yang mengguncang semua pemain dan makhluk dalam 3 blok dari kakimu (kerusakan x0,8, terlempar ke atas), hanya di tanah. Hantaman turunnya **meremukkan** makin keras dari makin tinggi: +10% per blok jatuh setelah satu setengah blok, sampai dua kali lipat. Ia tidak punya tangkisan (perisai tetap bisa diangkat), tapi kakinya tetap kokoh sepanjang ayunan: dari pengisian sampai 0,35 dtk setelah pukulannya, pukulan yang kamu terima melukai tapi tidak memingsankan atau melemparmu.
- **[[Dagger]]**: cepat (0,3 dtk), ringan, dan **dua kali lebih keras dari belakang**: pukulan dalam 60° dari tepat di belakang lawanmu. Ditahan, ia **dilempar**: kerusakan x1,5 di tempat ia mengena, lalu jatuh di situ sebagai barang, untuk dipungut lagi. Hantaman turunnya sama dengan pedang, dan elakannya melangkah 2 blok.
- **Perisai di tangan**: ketukan **menghantamkan** perisai: kerusakan kecil, dorongan, dan lawan terhuyung 0,25 dtk.
- **Tangan kosong**: ketukan **mendorong**: 1 poin dan dorongan besar, cukup untuk melempar lawan dari tepian.

### Untuk penonton

- **Bar duel**: kalau dua pemain sudah saling memukul dalam jarak 8 blok selama 3 detik, tanpa orang lain dalam pertarungannya, muncul bar di bagian atas layar: nama, nyawa, dan postur masing-masing, dan pukulan yang sudah dirangkainya (mulai 2, dengan jeda paling lama 1,5 dtk di antaranya). Bar itu hilang 4 detik setelah pukulan terakhir. Kamu melihat duelmu sendiri, kalau tidak, duel pemain yang kamu tonton, kalau tidak, yang terdekat dalam 32 blok.
- **Sorotan**: sebaris teks di kiri layar selama 4 detik menyebut siapa melakukan apa kepada siapa: tangkisan sempurna yang disusul serangan balasan dalam 1,5 dtk, tangkisan yang patah, hantaman ke dinding, hantaman turun, dan lempar keluar (pemain yang dipukul dari tepian lalu jatuh 4 blok). Kamu melihat yang melibatkanmu, yang melibatkan pemain yang kamu tonton, dan yang terjadi dalam 32 blok.
- **Kamera duel**: saat kamera penonton sebuah mini-game mengikuti pemain yang sedang berduel, ia membingkai kedua petarung dari samping, mendekat sejenak setelah tangkisan sempurna, dan melambat pada pukulan mematikan.
- **Tayangan ulang kematian**: kalau kamu dikalahkan pemain lain, kamu melihat lagi 3 detik terakhir dari matanya sebelum layar kematian. Lompat atau klik untuk melewatinya.
- **[[mob:TrainingDummy|Boneka latihan]]**: boneka dari telur spawn-nya, di mode Kreatif, yang tidak pernah tumbang dan memberi tahu di atas hotbar kerusakan tiap pukulan dan seberapa tepat iramanya terhadap jendela emas. Mengendap dan klik kanan padanya supaya ia membalas pelan, untuk melatih pertahanan dan tangkisanmu.
- **Duel**: di ruang tunggu Kandang, opsi **Aturan: Duel** mengubah game dua pemain menjadi duel dengan pedang bersilang: terbaik dari 3 ronde, tanpa pental yang membuatmu jatuh dan tanpa tengah yang harus direbut, nyawa yang tidak pulih, dan ronde dimenangkan oleh yang terakhir berdiri, atau, saat waktu habis, oleh yang nyawanya lebih banyak. Panel sampingnya menghitung duel yang dimenangkan tiap pemain.

## Senjata jarak jauh

Tahan tombol pakai (klik kanan) untuk menarik, lepas untuk menembak.

### Busur

[[Bow]] tertarik penuh setelah 1 detik; kalau dilepas sebelum 0,15 dtk, tidak ada yang ditembakkan. Anak panah terbang sampai 42 blok per detik dan jatuh melengkung. Tiap level Kekuatan Busur menambah 1 kerusakan. Tiap tembakan memakai satu [[Arrow]] dan membuat busur aus 1. Selama menarik, kamu berjalan dengan 40% kecepatanmu.

{{table combat.arrows | Tarikan | Kerusakan panah}}

### Busur silang

[[Crossbow]] perlu 1,25 dtk untuk diisi dan hanya menembak setelah terisi penuh. [[Bolt]]-nya selalu memberi **11 kerusakan** dan menembus 2 makhluk sebelum berhenti di yang ketiga.

### Kapak lempar

[[ThrowingAxe]] ditarik ke belakang sampai 0,6 dtk lalu dilempar: 4 kerusakan pada lemparan cepat, 8 pada lemparan penuh. Ia jatuh ke tanah sebagai barang, untuk dipungut lagi. Dalam jarak dekat pukulannya 5 dengan irama kapak.

### Ramuan lempar

[[SplashPoisonPotion]], [[SplashSlownessPotion]], dan [[SplashWeaknessPotion]] dilempar seperti kapak lempar (0,6 dtk untuk lemparan penuh) dan pecah di tempat jatuhnya. Ramuan itu sendiri tidak memberi kerusakan: semua yang berada dalam 4 blok terkena efeknya, penuh di tengah dan separuhnya di tepi. Lihat [[page:alchemy|alkimia]].

Anak panah, baut, dan kapak lempar mengenai pemain maupun makhluk, dan perisai menghentikannya. Dalam mode kreatif, menembak tidak memakan amunisi.

## Perisai

Tahan tombol pakai untuk mengangkat [[Shield]]. Ia perlu 0,25 dtk untuk terangkat, dan selama terangkat kamu berjalan dengan separuh kecepatan dan tidak bisa berlari.

- Ia menghentikan semua pukulan dan tembakan dari **sisi depanmu**, diukur mendatar di tanah.
- Ia aus sebesar kerusakan yang dihentikannya (setidaknya 1 per pukulan): 336 poin seluruhnya.
- Serudukan [[mob:Roller]] atau pukulan [[mob:EmberMother]] menjatuhkannya selama 5 detik.
- Ia hanya bekerja **di tangan**: tangan utama, atau **tangan kedua** selama tangan utama memegang pedang, kapak, tombak, gada, belati, atau tidak memegang apa-apa, jadi kamu bisa bertarung dan bertahan sekaligus. Kalau dibiarkan di tempat lain di hotbar, ia tidak melakukan apa-apa.
- Ia tidak bisa diangkat selama kamu berkuda, menarik busur, atau memegang makanan.

## Zirah

Tiap poin zirah menyerap **4%** dari sebuah pukulan. Tiap level Perlindungan di bagian mana pun menambah 1% lagi. Poin zirah dihitung sampai 20, dan totalnya tidak pernah melewati 90%. Bagian yang terserap di bawah satu poin utuh dibawa ke pukulan berikutnya, jadi pengurangannya tepat dalam jangka panjang.

{{table combat.armour | Bahan | Helm | Pelindung dada | Pelindung kaki | Sepatu bot | Satu set | Diserap | Kulit | Perunggu | Besi | Berlian}}

Satu set berlian penuh dengan Perlindungan III di keempat bagiannya menyerap 76 + 12 = 88% dari sebuah pukulan.

### Ketahanan

Tiap pukulan yang dikurangi zirah membuat semua bagian yang kamu pakai aus 1.

{{table combat.durability | Bahan | Helm | Pelindung dada | Pelindung kaki | Sepatu bot | Kulit | Perunggu | Besi | Berlian}}

### Yang tidak dikurangi zirah

Zirah menyerap pukulan dan lemparan makhluk, anak panah, api, dan lava. Ia **tidak berguna** terhadap jatuh, hampa, tenggelam, kelaparan, atau racun. Lihat [[guide:health|nyawa dan lapar]].

## Makhluk musuh dan kesulitan

Kesulitan dunia mengubah seberapa keras musuh memukul. Pada **Damai** tidak ada musuh. **Mudah** kira-kira memotong pukulan separuh (separuh, ditambah 1), **Sulit** menambah separuh lagi. Di bawah tanah, musuh yang lahir di Kedalaman 1,5 kali lebih kuat dan yang lahir di Tungku dua kali lebih kuat, sebelum kesulitan diterapkan (lihat [[guide:depths|kedalaman]]).

{{table combat.strikes | Makhluk | Mudah | Normal | Sulit}}

Kerusakan satu pukulan di permukaan, dalam poin nyawa (2 per hati), sebelum zirah. Semua makhluk dijelaskan di [[page:creatures|halaman makhluk]].

## Pengalaman

Makhluk yang kamu bunuh meninggalkan orb pengalaman. Hanya musuh, [[mob:Mossback]], dan ikan yang memberinya: hewan lain dan penduduk desa tidak memberi apa-apa. Musuh yang lahir di Kedalaman memberi 1,5 kali lipat, di Tungku dua kali lipat.

{{table combat.experience | Makhluk | Pengalaman}}

Pakai pengalamanmu di [[EngravingTable]] dan [[Anvil]].

## Bertarung di atas pelana

Selama kamu menunggangi [[mob:Horse]], [[mob:Donkey|keledai]], atau [[mob:Mule|bagal]], tungganganmu menerima setengah dari tiap pukulan makhluk yang diarahkan padamu, dibulatkan ke atas, dan kamu menerima sisanya: pukulan 3 melukai tunggangan 2 dan kamu 1. Perisai tidak bisa diangkat di atas pelana. Lihat [[guide:animals|menjinakkan, mengembangbiakkan, dan menunggangi]].

# Perintah

Perintah diketik di obrolan: tekan **T**, atau **/** untuk membuka obrolan dengan garis miring yang sudah tertulis. Selagi kamu mengetik, obrolan menyarankan nama perintah, argumen, dan nama barang: ambil saran dengan **Tab**, berpindah di antaranya dengan **Atas** dan **Bawah**. Baris yang sudah diketahuinya salah menampilkan apa yang akan dijawab server.

## Siapa yang bisa memakainya

- **Di dunia main sendiri** kamu bisa menjalankan semua perintah.
- **Di server**, */list*, */report*, */orders*, dan perintah server resmi (*/party*, */profile*, */workshop*) terbuka untuk semua orang. Semua perintah lain, termasuk yang ditambahkan mod, adalah untuk **operator**; yang lain mendapat "Kamu harus operator untuk memakai /…". Lihat [[guide:multiplayer|multipemain]] untuk menjadi operator.
- Jawaban sebuah perintah hanya sampai ke orang yang mengetiknya.

## Semua perintah

- */time set <dawn|day|noon|dusk|night|midnight|hours>*: melompat maju ke saat berikutnya jam menunjukkan waktu itu; */time add <hours>* melewatkan beberapa jam.
- */give <item> <count> [player]*: memberi barang kepadamu, atau kepada pemain yang disebut.
- */gamemode <survival|creative|adventure|spectator>*: mengubah mode game-mu sendiri.
- */spectator*: menjadikanmu penonton, atau mengembalikanmu ke mode sebelumnya.
- */gamerule <rule> [true|false]*: menyalakan atau mematikan sebuah aturan dunia, atau menyebutkannya.
- */weather <clear|rain|thunder> [seconds]*: mengatur cuaca.
- */difficulty <peaceful|easy|normal|hard>*: mengatur kesulitan dunia.
- */locate <place>*: menemukan bioma, desa, ruang bawah tanah, bangkai kapal, keajaiban laut, atau bioma gua terdekat.
- */tp <x> <y> <z>*: membawamu ke koordinat ini; */tp <player>* membawamu ke seorang pemain.
- */giant <titan|wyrm|behemoth> [size]*: mendatangkan raksasa di depanmu; */giant kill* merobohkan yang terdekat. Lihat [[guide:giants|para raksasa]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*: mengisi kotak di antara dua sudut dengan sebuah blok, atau *air*; */undo* dan */redo* mengurungkan edit terakhirmu dan mengulanginya. Lihat [[guide:architect|mode Arsitek]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: mengubah blok tanpa tanganmu (lihat Membangun, di bawah).
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*: mendatangkan makhluk; */kill <all|hostiles|animals|items|mob|id> [radius] [tame]* menghilangkannya (lihat Makhluk, di bawah).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: berlaku padamu, atau pada seorang pemain (lihat Pemain, di bawah).
- */explode*, */lightning*, */sound*, */title*: untuk pertunjukan (lihat di bawah).
- */find <block> [radius]*: menyebutkan blok terdekat dari satu jenis, sampai 128 blok jauhnya; */seed* menyebutkan seed dunia.
- */agent <on|off>*: di dunia main sendiri, mengizinkan sebuah program di komputermu, agen AI seperti Claude Code, bertindak di duniamu sebagai kamu selagi kamu bermain: melihat di mana kamu berada, membaca blok, membangun, menjalankan perintah, menulis di obrolan. Tiap bangunannya adalah edit yang bisa diurungkan dengan */undo*. Mati sampai kamu menyalakannya; */agent off*, atau keluar dari dunia, mematikannya.
- */claude <message>*: di duniamu sendiri, bicara dengan Claude, yang membangun bersamamu, bermain di sampingmu, atau mengambil alih kendalimu kalau kamu memintanya; */claude* saja membuka utas-utasnya. Perlu Claude Code di komputermu. Lihat [[guide:claude|Claude]].
- */list*: menyebutkan pemain yang online. Terbuka untuk semua orang.
- */report <player> <reason>*: melaporkan seorang pemain ke moderator server resmi. Terbuka untuk semua orang.
- */bug [apa yang salah]*: menyimpan yang diketahui komputer tentang bug yang baru kamu lihat, untuk siapa pun yang akan mencarinya: film menit terakhir, dan di sisi server (milikmu sendiri, dalam pemain tunggal) seluruh permainan sejak dibuka, yang bisa dimainkan ulang langkah demi langkah. Tersimpan di *bug-reports/* dalam folder game dan tidak dikirim ke mana pun. Terbuka untuk semua orang.
- */op <player>*, */deop <player>*: menjadikan seorang pemain operator, atau bukan operator lagi.
- */kick <player> [reason]*: memutus seorang pemain.
- */ban <player> [reason]*, */pardon <player>*: memblokir seorang pemain, atau mencabut blokirnya.
- */track lay <layout>*, */track lift [all]*, */track list*: memasang rel kereta, mengangkatnya, atau mendaftar rel; */train spawn <car>*, */train remove*, */train list*: menaruh gerbong di rel terdekat, menghilangkannya, atau mendaftar kereta. Lihat [[guide:trains|kereta]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <player>*: mengelola daftar putih.
- */transfer <player> <host:port>*: mengirim seorang pemain ke server lain.
- */vehicle <spawn|save|anchor|remove|list> [name]*: meluncurkan kendaraan dari cetak biru di depanmu, menyimpan yang terdekat sebagai cetak biru, melabuhkan atau melepasnya, menghapusnya, atau mendaftar semuanya. Lihat [[guide:vehicles|kendaraan]].
- */station list*, */station tp <station>*, */station found <name> <low|polar|fixed>*, */station unlink <station>*: mendaftar stasiun orbit, membawamu ke salah satunya, mendirikan satu, atau melepas Benangnya. Lihat [[guide:orbital-stations|stasiun orbit]].
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*, */disaster stop*, */disaster list*: memanggil bencana, menghentikannya, atau menyebutkan yang sedang mengamuk. Lihat [[guide:disasters|bencana alam]].
- */orders*, */orders take <number>*, */orders drop <number>*: pesanan di papan desa yang terdekat denganmu. Terbuka untuk semua orang. Lihat [[guide:trading|perdagangan]].
- */reload*: membaca ulang file konten: blok, barang, resep, makhluk.
- */packs*: paket-paket game, mana yang aktif di dunia, versinya, dan keadaan mod-nya; */modules*: modul resmi yang nyala dan mati di dunia, dan pengalamannya.
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*: menulis kotak di antara kedua sudut sebagai peta tersimpan, di *saved_maps/* dalam folder game, untuk disertakan dalam sebuah paket.
- */party*, */profile*, */workshop*: di server resmi (lihat di bawah).

Kata di dalam *<angle brackets>* wajib diisi; *[reason]* boleh dilewatkan. *a|b* berarti salah satu dari kata-kata itu.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

Jumlahnya wajib, dan harus bilangan bulat di atas 0. Barangnya diberikan kepadamu, pemain yang mengetik perintahnya, atau kepada pemain yang kamu sebut setelahnya: */give oak_log 64 Alice*. Yang tidak muat di inventarismu jatuh di kakimu, sampai 36 tumpukan lagi; selebihnya hilang, dan jawabannya menyebutkan berapa banyak.

### Nama barang

Nama sebuah barang adalah nama Inggrisnya dalam huruf kecil, dengan garis bawah sebagai ganti spasi: [[OakLog]] adalah *oak_log*, [[IronIngot]] adalah *iron_ingot*. Huruf besar dan kecil tidak berpengaruh, dan *OakLog* juga bisa. Obrolan menyarankan nama selagi kamu mengetik.

Beberapa barang punya nama perintah yang berbeda dari nama Inggrisnya:

{{table commands.renamed | Barang | Nama perintah}}

Semua barang ada di [[page:items|halaman barang]].

## /time

*/time set day* (atau *noon*) melompat ke tengah hari berikutnya, */time set night* (atau *midnight*) ke tengah malam berikutnya, *dawn* dan *dusk* ke pukul 6 dan 18; sebuah angka adalah jam dalam sehari: */time set 7.5*. */time add 3* melewatkan tiga jam. Jamnya adalah jam di tempat kamu berdiri: di dunia yang bulat tiap tempat punya jamnya sendiri (lihat [[guide:weather|siang, malam, dan cuaca]]). Jam tidak pernah mundur, dan di server waktunya berubah untuk semua orang.

## /weather

*/weather clear*, */weather rain*, atau */weather thunder* memulai cuaca itu selama ia akan bertahan dengan sendirinya, atau selama detik yang kamu sebut (*/weather rain 600*), lalu siklusnya berlanjut seperti biasa. Berlaku untuk seluruh dunia.

## /gamemode

*/gamemode creative*, */gamemode survival*, atau */gamemode adventure* hanya mengubah mode game-mu sendiri. Huruf besar dan kecil tidak berpengaruh. Meninggalkan mode kreatif saat terbang menurunkanmu ke tanah. */spectator* menjadikanmu penonton, yang terbang menembus blok tanpa terlihat dan tidak menyentuh apa pun; kalau diketik lagi, ia mengembalikan mode sebelumnya. Lihat [[guide:game-modes|mode game]].

## /gamerule

*/gamerule hunger false* mematikan sebuah aturan dunia, *true* menyalakannya lagi; */gamerule hunger* menyebutkan keadaannya. Semua aturan kecuali *keep_inventory* nyala di dunia baru, kecuali panel Aturannya mengatur lain, dan dunia menyimpannya saat disimpan.

- *hunger*: makanan berkurang. Kalau mati, makanan tetap penuh.
- *natural_regen*: nyawa pulih sendiri. Kalau mati, hanya ramuan yang memulihkan.
- *fall_damage*: jatuh melukai.
- *mob_spawning*: makhluk datang sendiri. Kalau mati, hanya telur spawn yang mendatangkannya.
- *item_drops*: yang dihancurkan atau dibunuh menjatuhkan barangnya, dan yang mati menjatuhkan miliknya. Kalau mati, tidak ada yang jatuh, dan yang mati menyimpan inventarisnya.
- *keep_inventory*: mati secara bawaan. Kalau nyala, yang mati menyimpan inventaris dan pengalamannya; yang dihancurkan atau dibunuh tetap menjatuhkan barang: */gamerule keep_inventory true*.
- *daylight_cycle*: hari berjalan. Kalau mati, waktu diam di tempat.
- *weather*: cuaca berubah sendiri. Kalau mati, cuaca tetap seperti adanya.
- *pvp*: pemain boleh saling melukai.
- *combat*: cara pemain bertarung dengan senjatanya, *crossed* (adu pedang, bawaannya) atau *classic*: */gamerule combat classic*. Classic memakai aturan lama: pukulan terburu-buru, kritis saat melompat, sesaat kebal setelah tiap kena, dan kapak yang menjatuhkan perisai.
- *derailing*: kereta yang dikemudikan terlalu cepat di tikungan keluar dari [[guide:trains|relnya]], dan menghancurkan yang ditabraknya. Kalau mati, ia tetap di rel.

Satu aturan untuk tiap keluarga gerakan, yang diatur game-game jaringan resmi untuk pemainnya (tanpa panjat tepian di lintasan parkour, tanpa apa pun yang menyelamatkan pemain yang terlempar dari arena):

- *sliding*: luncuran, lompat jauh darinya, dan gulingan. Kalau mati, Meluncur / berguling tidak melakukan apa-apa, dan pendaratan keras langsung melukai.
- *mantling*: tepian setinggi satu atau dua blok bisa dipanjat. Kalau mati, tepian menghentikanmu.
- *wall_kicking*: Lompat di udara ke dinding menendang lepas darinya.
- *gliding*: sayap terbuka. Kalau mati, sayap tidak terbuka, dan layangan yang berjalan melipatnya.
- *flapping*: kekuatan sayap: kepakan, lesatan [[StormWings]], mengambang dengan [[VeilWings]], dan kepakan wyvern yang ditunggangi. Kalau mati, sayap hanya melayang, dan wyvern melayang turun.
- *grappling*: kait rantai atau tambatan cahaya menyangkut. Kalau mati, kait tidak dilempar, dan rantai yang terulur dilepas.
- *ziplining*: pemain bergantung di luncur tali. Kalau mati, kabel tidak tertangkap, dan yang sedang meluncur terlepas.
- *bouncing*: jamur pantul melemparmu kembali ke atas. Kalau mati, tudungnya hanya meredam jatuh.
- *blinking*: rune eter (langkah eter, tiang naik, dan jembatan eter). Kalau mati, tidak ada rune yang dirapal; tiang atau jembatan yang sudah dirapal tetap berjalan sampai selesai.
- *climbing*: [[IceAxe|kapak es]] menancap di dinding. Kalau mati, tidak, dan yang sedang memanjat terlepas.
- *air_jumping*: [[GustAnklet|Gelang Kaki Embusan]] melompat sekali lagi di udara. Kalau mati, menekan Lompat di udara tidak berpengaruh.
- *rocketing*: [[RocketBoots|Sepatu Roket]] mendorong selama Lompat ditahan di udara. Kalau mati, sepatunya tidak mendorong apa pun.
- *slow_falling*: [[DownCape|Jubah Bulu Halus]] menahan jatuh selama Lompat ditahan. Kalau mati, ia tidak menahan apa pun.
- *charged_jumping*: [[SpringSoles|Sol Pegas]] mengisi lompatan selama Mengendap ditahan di tanah, dan meninggikan pantulan. Kalau mati, lompatannya biasa saja.
- *slamming*: [[AnvilHeels|Tumit Landasan]] menghantam ke bawah saat Mengendap ditekan di udara. Kalau mati, tidak.
- *gusting*: [[GustBellows|Puputan Embusan]] mengembus saat tombol aksesori ditekan. Kalau mati, ia tidak mengembus apa pun.
- *dashing*: [[DashBracer|Pelindung Lengan Lesat]] melesat saat tombol aksesori ditekan. Kalau mati, tidak.
- *jetpacking*: [[Jetpack|jetpack]] mendorong dan mengerem di tempat bobotmu ringan. Kalau mati, ia tidak mendorong apa pun.
- *magnetising*: [[MagneticBoots|sepatu magnet]] menahanmu pada yang kamu sentuh saat melayang hanyut. Kalau mati, sepatunya tidak menempel pada apa pun dan terlepas.
- *auto_stepping*: dengan kontrol sentuh, kamu berjalan naik satu blok tanpa melompat. Kalau mati, kamu melompat.
- *finger_aiming*: dengan kontrol sentuh, blok bisa dibidik dengan jari. Kalau mati, semua orang membidik dengan bidikan.

## /difficulty

*/difficulty peaceful*, *easy*, *normal*, atau *hard* mengatur kesulitan dunia. Damai menghapus semua makhluk musuh pada tick berikutnya. Cara kesulitan mengubah kerusakan dari musuh ada di [[guide:combat|halaman pertarungan]].

## /locate

*/locate* menemukan tempat terdekat denganmu dari satu jenis dan menjawab dengan koordinat dan jaraknya, misalnya "Desa terdekat ada di 412 -880, 976 blok jauhnya". Pencarian bisa butuh waktu sebentar; jawabannya datang saat selesai.

| Perintah | Menemukan | Koordinat dari |
|---|---|---|
| */locate biome <biome>* | Sebuah bioma, dalam 4096 blok | Satu kolom di dalamnya (X dan Z) |
| */locate village* | Sebuah desa, dalam 4096 blok | Tengahnya (X dan Z) |
| */locate ruin* | Sebuah reruntuhan, dalam 2048 blok | Pintunya (X, Y, dan Z) |
| */locate crypt* | Sebuah makam, dalam 2048 blok | Pintunya (X, Y, dan Z) |
| */locate sanctuary* | Sebuah tempat suci, dalam 2048 blok | Pintunya (X, Y, dan Z) |
| */locate temple* | Sebuah kuil terkubur, dalam 4096 blok | Jalan masuknya (X, Y, dan Z) |
| */locate fortress* | Sebuah benteng runtuh, dalam 4096 blok | Jalan masuknya (X, Y, dan Z) |
| */locate sunken_city* | Sebuah kota tenggelam, dalam 4096 blok | Jalan masuknya (X, Y, dan Z) |
| */locate shipwreck* | Sebuah bangkai kapal, dalam 2048 blok | Petinya (X, Y, dan Z) |
| */locate drowned_town* | Sebuah kota terendam, dalam 4096 blok | Tempatnya (X, Y, dan Z) |
| */locate ship_graveyard* | Kuburan kapal, dalam 4096 blok | Tempatnya (X, Y, dan Z) |
| */locate blue_hole* | Lubang biru, dalam 4096 blok | Tempatnya (X, Y, dan Z) |
| */locate barrier_reef* | Terumbu penghalang, dalam 4096 blok | Tempatnya (X, Y, dan Z) |
| */locate sargasso_sea* | Laut sargasum, dalam 4096 blok | Tempatnya (X, Y, dan Z) |
| */locate lush_caves* | Gua subur, dalam 2048 blok | Satu titik di dalamnya (X, Y, dan Z) |
| */locate crystal_caves* | Gua kristal, dalam 2048 blok | Satu titik di dalamnya (X, Y, dan Z) |
| */locate basalt_galleries* | Lorong basal, dalam 2048 blok | Satu titik di dalamnya (X, Y, dan Z) |
| */locate limestone_halls* | Aula batu kapur, dalam 2048 blok | Satu titik di dalamnya (X, Y, dan Z) |
| */locate glowworm_grottoes* | Gua cacing cahaya, dalam 2048 blok | Satu titik di dalamnya (X, Y, dan Z) |

- Gua subur, gua kristal, dan lorong basal hanya ada di dunia dalam.
- Dunia yang dibuat tanpa desa atau ruang bawah tanah menjawab bahwa ia tidak punya satu pun.
- Keajaiban laut hanya ada di dunia yang punya laut baru. Lihat [[guide:seas|laut dan pulau]].
- Lihat [[guide:structures|bangunan]] untuk isi desa dan ruang bawah tanah.

### Kunci bioma

*/locate biome* menerima kunci sebuah bioma, misalnya */locate biome jungle*. Bioma yang ditambahkan mod ditulis dengan namespace-nya, misalnya *mymod:name*; milik game dasar juga bisa ditulis *rustcraft:jungle*.

{{table commands.biomes | Bioma | Kunci}}

## /tp

*/tp 412 70 -880* membawamu ke sana, dengan kakimu di ketinggian 70: X atau Z yang bulat adalah tengah bloknya. Koordinat yang ditulis *~* adalah tempatmu berada, dan *~10* atau *~-10* sekian blok darinya: */tp ~ ~50 ~* mengangkatmu 50 blok. Pilih ketinggian di atas tanah, atau kamu mendarat di dalamnya; koordinat yang dijawab */locate* adalah awal yang baik.

*/tp Alice* membawamu ke tempat Alice berdiri, juga di dinding kalau ia berjalan di sana; nama yang mengandung spasi ditulis di antara tanda kutip: */tp "Bad Guy"*.

## Membangun

Perintah ini mengubah blok seperti [[guide:architect|mode Arsitek]], tanpa alatnya: masing-masing adalah satu edit, yang bisa diurungkan dengan */undo*. Koordinat boleh ditulis *~*, seperti untuk */tp*.

- */fill 0 64 0 10 70 10 stone hollow*: setelah bloknya, dalam urutan ini dan masing-masing kalau kamu mau, sel yang diisi (*solid*, *hollow*, *walls*, *outline*), bentuknya (*cuboid*, *cylinder*, *sphere*), dan sel yang boleh berubah (*all*, *empty* untuk yang tidak berisi apa-apa, *blocks* untuk yang berisi sesuatu).
- */setblock ~ ~ ~5 oak_door@south*: memasang satu blok; pintu atau tempat tidur datang utuh.
- */replace 0 64 0 10 70 10 stone glass*: mengganti semua blok satu jenis dengan yang lain di dalam kotak; *air* bisa dipakai di kedua sisi.
- */copy 0 64 0 10 70 10*, lalu */paste 40 64 0 90 skip_air*: menyalin sebuah kotak, lalu memasangnya dengan sudut terendahnya di sana, diputar 90, 180, atau 270 derajat, tanpa sel kosongnya kalau kamu menulis *skip_air*. */cut* menyalin, lalu mengosongkan.
- */stack 0 64 0 10 70 10 east 3*: mengulang sebuah kotak tiga kali ke *north*, *south*, *east*, *west*, *up*, atau *down*.
- */blueprint save hut 0 64 0 10 70 10* menyimpan sebuah kotak di folder game-mu, */blueprint load hut* menyalinnya, siap untuk */paste* di dunia mana pun, dan */blueprint list* menyebutkan semuanya.

Sebuah blok disebut seperti di */give*, dengan arahnya setelah *@* kalau ia punya: *oak_stairs@north*. Beberapa blok yang dipisahkan koma membuat campuran: *stone,stone,cobblestone* adalah dua pertiga batu.

## Makhluk

- */summon sheep*: seekor domba di tempat kamu membidik, atau tepat di depanmu. */summon wolf 3 ~ ~ ~10 tame*: tiga serigala jinak sepuluh blok ke selatan. *baby* membuatnya muda, dan *still* menahannya di tempatnya berdiri. Sampai 64 sekaligus; para bos datang dengan caranya sendiri, dan para raksasa dengan */giant*.
- */kill hostiles*: menghilangkan makhluk musuh dalam 64 blok, atau dalam radius yang kamu beri: */kill sheep 20*. *items* membersihkan yang tergeletak di tanah. Bos, tunggangan yang ditunggangi, dan makhluk jinak tetap ada, dan jawabannya menyebutkan berapa yang disisakan dan mengapa. Untuk menghilangkan juga makhluk jinakmu sendiri, sebut jenisnya dan tambahkan *tame*: */kill wolf 8 tame*. Milik pemain lain selalu tetap ada. Id sebuah makhluk, yang bisa dibaca Claude, hanya menghilangkan yang satu itu.

## Pemain

- */effect swiftness 60 2*: efeknya, detiknya, levelnya, dan seorang pemain kalau bukan untukmu: */effect swiftness 60 2 Alice*. */effect clear* mengakhiri semuanya.
- */heal*: mengembalikan semua nyawa dan makanan.
- */clear dirt*: mengambil sebuah barang darimu, */clear all* semuanya kecuali aksesori yang kamu pakai.
- */enchant sharpness 3*: memantrai barang di tanganmu, pada level tertingginya kalau kamu tidak menyebutkannya.
- */spawnpoint*: kamu kembali ke sini kalau mati, sampai kamu tidur di tempat tidur; */spawnpoint 0 64 0* untuk tempat lain.

## Untuk pertunjukan

- */explode ~ ~ ~20 6*: ledakan dengan kekuatan ini di sana, 4 untuk ledakan TNT, paling besar 12. */undo* tidak memperbaikinya.
- */lightning ~10 ~*: menyambar blok tertinggi di sebuah kolom.
- */sound mob/sheep/cry1*: memutar suara untuk pemain di sekitarmu, dengan volume dari 0 sampai 4 kalau kamu mau.
- */title The gates open | at midnight*: menampilkan judul di semua layar, dan setelah *|* sebaris teks di bawahnya.

## Di server resmi

Perintah ini terbuka untuk semua orang, dan hanya bekerja di server resmi.

- */party invite Alex*: mengundang Alex ke grupmu; Alex menjawab */party accept*. Yang mengundang memimpin: saat pemimpin memasuki portal, seluruh grup pergi ke game yang sama. */party list* menampilkan grup, */party leave* keluar darinya, dan pemimpin bisa mengeluarkan anggota dengan */party kick*.
- */profile*: membuka profilmu: levelmu, serpihanmu, dan rekormu.
- */workshop*: membuka Bengkel kosmetik; */workshop buy <cosmetic>*, */workshop equip <cosmetic>*, dan */workshop unequip <kind>* melakukan hal yang sama dari obrolan.

## /list

*/list* menjawab dengan pemain yang online, dalam urutan abjad: "2 pemain online: Alex, Steve". Siapa saja bisa menjalankannya.

## /report

Di server resmi, */report Alex insults in the chat* mengirim laporan tentang Alex, yang harus sedang online, ke moderatornya; alasannya wajib, sampai 200 karakter. Siapa saja bisa menjalankannya, beberapa kali dalam satu jam. Di tempat lain ia menjawab bahwa perintah ini hanya tersedia di server resmi. Di semua server, obrolan menerima paling banyak 5 pesan dalam 10 detik dari satu pemain.

## Perintah operator

Perintah ini mengatur siapa yang boleh bermain di server khusus.

- */op Alex*, */deop Alex*: menjadikan Alex operator, atau bukan operator lagi.
- */kick Alex too loud*: memutus Alex, yang melihat "Kamu dikeluarkan dari server: too loud".
- */ban Alex griefing*: memutus Alex dan menolaknya sejak saat itu, dengan alasannya. */pardon Alex* mencabut blokirnya.
- */whitelist on* dan */whitelist off*: saat nyala, hanya pemain di daftar putih dan para operator yang bisa bergabung. */whitelist add Alex*, */whitelist remove Alex*, dan */whitelist list* mengelolanya.

Nama dibandingkan tanpa membedakan huruf besar dan kecil. Kecuali untuk */kick*, pemainnya tidak perlu online. Nama yang mengandung spasi ditulis di antara tanda kutip: */ban "Bad Guy"*. Di realm, anggota dikelola dari tab Realm, dan hanya */kick* yang bekerja.

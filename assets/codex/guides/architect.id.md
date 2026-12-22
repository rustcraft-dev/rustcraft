# Mode Arsitek

Mode Arsitek membentuk dunia dengan goresan besar: lantai, dinding, kotak batu, kubah kaca, lubang di bukit, bangunan yang disalin lalu dipasang lagi di tempat lain. Mode ini untuk **operator** dalam mode **Kreatif**: di dunia main sendiri, itu kamu. Tekan **Tab** untuk menyalakan dan mematikannya; panel di kiri atas menampilkan pengaturan dan tombolnya.

Selama mode ini nyala, tombol mouse menggambar alih-alih menghancurkan dan menaruh, dan jangkauannya jauh: sekitar 128 blok.

## Menggambar kotak

- **Klik kanan dua kali** membangun. Klik pertama mulai di sisi yang kamu bidik; gerakkan bidikan dan kotaknya tumbuh di bidang sisi itu, berwarna hijau; klik kedua memasangnya, dengan blok di tanganmu.
- **Klik kiri dua kali** memahat, berwarna merah: blok di dalam kotak menjadi udara.
- **Alt dan dua klik** memilih, berwarna biru, tanpa mengubah apa pun.
- Di antara kedua klik, **roda mouse** mempertebal kotak: ke atas meninggikan bangunan atau memperdalam pahatan, ke bawah sebaliknya. Dengan **Ctrl** ia bergerak 8 blok per takik.
- Tombol mouse yang satunya membatalkan gambar.

Di bawah bidikan, ukuran kotak dan jumlah bloknya muncul selagi kamu menggambar. Satu edit memuat paling banyak 2.097.152 blok: kotak yang lebih besar muncul merah dan ditolak.

## Pilihan

Kotak terakhir yang digambar adalah pilihan, bergaris tepi biru. Bidik salah satu sisinya dan putar roda mouse: sisi itu terdorong keluar atau tertarik masuk, dan sebuah silang menandainya. Lalu, dengan **Alt** dan sebuah huruf:

- **Alt+F** mengisinya dengan blok di tangan, **Alt+D** (atau **Delete**) mengosongkannya.
- **Alt+R** mengganti, di dalamnya, semua blok yang sama dengan yang kamu bidik dengan blok di tangan, atau dengan udara kalau tanganmu kosong.
- **Alt+C** menyalinnya, **Alt+X** memotongnya, **Alt+V** menempel: salinannya mengikuti bidikanmu berwarna oranye, roda mouse memutarnya seperempat putaran setiap kali, klik kanan memasangnya, sebanyak yang kamu mau, dan klik kiri mengakhiri penempelan.
- **Alt+E** menumpuknya: salinannya berbaris ke arah pandanganmu, roda mouse menghitungnya (sampai 64) dan klik kanan memasangnya. Dinding yang diperpanjang, menara yang ditinggikan, sebaris pilar.
- **Alt+Q** melupakan pilihan.

Hurufnya adalah yang tercetak di keyboardmu: di keyboard AZERTY, **Alt+Z** adalah tombol bertanda Z.

## Bentuk, isi, dan masker

- **Alt+S** mengubah bentuk yang digambar di dalam kotak: kotak, silinder yang berdiri tegak, atau bola. Gambarnya menampilkan cincin-cincinnya.
- **Alt+H** mengubah isinya: padat, berongga (kulit setebal satu blok), dinding (tanpa lantai dan langit-langit), atau rusuk (sebuah rangka).
- **Alt+M** mengubah maskernya: di atas semuanya, hanya di udara (yang berdiri tetap ada), atau hanya di atas blok (udara tetap udara: bukit yang dilapisi ulang dengan batu lain).
- **Alt+B** mencampur semua blok di hotbar-mu secara acak, untuk tanah dari batu dan kerikil atau dinding bata yang aus.
- **Alt+A** memilih apakah tempelan juga memasang udaranya, mengosongkan yang ditutupinya (salinan persis, bawaannya), atau membiarkan yang sudah ada.

Memahat dan mengosongkan mengikuti bentuknya, tapi selalu mengosongkan seluruhnya.

## Cetak biru

Cetak biru adalah bangunan yang disimpan dalam file milikmu sendiri, yang bisa kamu pasang di dunia lain mana pun: duniamu yang lain, atau server tempat kamu menjadi operator.

- Pilih bangunannya (**Alt** dan dua klik), lalu **Alt+P** membuka cetak birumu. Ketik nama dan tekan **Enter**: pilihan disimpan apa adanya, dengan arah blok seperti saat berdiri, termasuk udaranya. Papan klip tidak berubah.
- Di dunia lain, **Alt+P**, lalu **Taruh** di samping sebuah cetak biru: ia mengikuti bidikanmu berwarna oranye seperti tempelan, roda mouse memutarnya dan klik kanan memasangnya, sebanyak yang kamu mau. **Alt+Z** mengurungkannya.
- Cetak biru adalah file di folder *blueprints* dalam folder game, dengan namanya sebagai nama file: salin untuk membagikannya ke teman, yang menaruhnya di foldernya sendiri. Ia juga merupakan peta tersimpan, yang bisa dipasang sebuah paket dari folder *maps* miliknya.
- Blok yang tidak ada di dunia tempat kamu memasangnya (dari paket yang tidak dimilikinya) dibiarkan kosong, dan game menyebutkannya. Peti dipasang kosong, dan tidak ada yang disimpan selain blok.

**Hapus** bertanya dulu sebelum menghapus sebuah cetak biru selamanya.

## Urungkan dan ulangi

**Alt+Z** mengurungkan edit terakhirmu, **Alt+Y** mengulanginya. Server menyimpan 32 edit terakhirmu selama kamu berada di dunia; tiap operator hanya mengurungkan miliknya sendiri. Edit besar dipasang selama beberapa detik: panel menunjukkan kemajuannya, dan perintahmu berikutnya menunggu sampai selesai.

## Di obrolan

- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape]* mengisi kotak di antara dua sudut: *~* menandai posisimu sendiri, *~3* tiga blok darinya. *air* mengosongkannya. Contoh: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- */undo* dan */redo* mengurungkan dan mengulangi, seperti **Alt+Z** dan **Alt+Y**.

Lihat [[guide:commands|perintah]] untuk yang lainnya.

# Siang, malam, dan cuaca

Satu hari di rustcraft berlangsung 20 menit: 10 menit malam, lalu 10 menit siang. Sesekali langit mendung dan membawa hujan atau badai petir.

## Hari

Siklusnya dimulai saat matahari terbenam:

| Dalam siklus | Yang terjadi |
|---|---|
| 0 mnt | Matahari terbenam: malam dimulai |
| 5 mnt | Tengah malam |
| 10 mnt | Matahari terbit: siang dimulai |
| 15 mnt | Tengah hari |
| 20 mnt | Matahari terbenam lagi |

Dunia baru dimulai 75 detik setelah matahari terbit, jadi hari pertamamu menyisakan hampir 9 menit sebelum gelap. Lihat [[guide:first-day|hari pertamamu]].

Di dunia yang bulat, tiap tempat punya waktunya sendiri, seperti di Bumi sungguhan: saat di tempatmu tengah hari, di sisi lain planet tengah malam, dan matahari terbit lebih awal makin ke timur kamu pergi. Malam jatuh menurut waktu setempat, untuk musuh, tempat tidur, penduduk desa, dan mesin. Di dekat kutub, matahari tetap rendah sepanjang hari. Dari angkasa kamu melihat sisi siang dan sisi malam planet.

## Kapan musuh muncul

Musuh memerlukan tempat gelap untuk muncul:

- di bawah langit terbuka, hanya pada malam hari;
- di bawah atap atau di bawah tanah, kapan saja;
- dan tidak pernah kalau ada sumber cahaya ([[Torch]], lentera, api unggun, tungku menyala, api, lava…) dalam 8 blok di tiap sumbu.

Pada malam hari, [[mob:Stumpling|Tunggulan]] muncul di rumput, dan di hutan separuhnya adalah [[mob:Bramble|Semak Duri]]. Di atas y 110, separuh yang muncul pada malam hari adalah [[mob:GustOwl|Burung Hantu Angin]]. [[mob:Drowner|Penenggelam]] tidak memerlukan kegelapan: mereka muncul dari air sedalam setidaknya 3 blok, dua kali lebih sering pada malam hari. Saat fajar, Tunggulan masuk kembali ke tanah. Musuh lain tetap ada sampai dibunuh atau kamu pergi jauh (96 blok).

Bertahan hidup dari menit pertama malam sampai fajar memberi *Masih Ada Saat Fajar*, tapi tidak kalau malamnya dilewati dengan tidur.

## Tidur

Pakai [[Bedroll]] untuk menjadikannya titik munculmu, kapan saja. Kalau dipakai pada malam hari, kamu juga tertidur. Begitu semua pemain online tidur, malam langsung berakhir dan matahari terbit.

{{recipe Bedroll}}

Wol warna apa pun menghasilkan kasur gulung dengan warna itu.

## Cuaca

Dunia baru dimulai dengan cuaca cerah. Setelah itu cuaca berubah sendiri:

| Cuaca | Lamanya | Berikutnya |
|---|---|---|
| Cerah | 10 sampai 100 mnt | Hujan (2 dari 3) atau badai petir (1 dari 3) |
| Hujan | 5 sampai 15 mnt | Cerah |
| Badai petir | 5 sampai 15 mnt | Cerah |

### Petir

Selama badai petir, petir menyambar tiap 3 sampai 15 detik, 16 sampai 160 blok dari seorang pemain. Petir terlihat dan terdengar sampai sejauh 1500 blok. Petir kebanyakan hanya pemandangan dan bunyi: ia tidak membakar apa pun. Tapi ia mencari siapa yang melayang dengan [[Elytra]] di bawah langit terbuka, satu dari empat sambaran: sambarannya membakar dua hati, dan kalau kamu selamat, sayapmu berubah menjadi [[StormWings]], terisi penuh. Badai petir mengisi Sayap Badai yang kamu pakai, penuh dalam delapan detik.

### Hujan dan salju

{{table weather.precipitation | Salju turun sebagai ganti hujan di {biomes}. | Tidak ada yang turun di {biomes}. | Di tempat lain turun hujan, dan hujan berubah jadi salju di atas sekitar y 122, di puncak yang tinggi. | dan}}

Hujan dan salju hanyalah tampilan cuaca. Pengaruhnya sama di semua bioma, termasuk gurun, di mana pun sebuah blok hanya punya langit di atasnya.

### Di laut

Gelombang laut lepas naik bersama cuaca: tenang di bawah langit cerah, lebih tinggi saat hujan, sampai satu setengah blok dalam badai petir. Angin juga menguat, dan perahu terguncang keras, tapi tetap bisa dikendalikan. Di dekat pantai airnya lebih tenang. Lihat [[guide:seas|laut dan pulau]].

### Yang dilakukan hujan

Di bawah langit terbuka, selama hujan atau badai:

- hujan memadamkan pemain yang terbakar, kecuali kamu masih di dalam lava;
- hujan memadamkan blok api;
- hujan mengairi tanaman, yang tumbuh dua kali lebih cepat, sama seperti kalau ada air dalam 4 blok. Keduanya sekaligus tidak lebih cepat. Lihat [[guide:farming|bertani]];
- hujan membunuh [[mob:Cinderling|Percik]], yang lalu tidak menjatuhkan apa-apa;
- hujan mengisi [[RainCistern]]. Pakai [[Bucket]] pada tangki yang penuh untuk mendapat [[WaterBucket]]: ada air bahkan di tempat yang tidak punya air;
- hujan memadamkan [[Campfire]]. Nyalakan lagi dengan obor, [[Flint]], atau [[FlintAndSteel]].

## Perintah

Di server, perintah ini memerlukan operator; di dunia Main Sendiri kamu selalu bisa memakainya. Lihat [[guide:commands|perintah]].

| Perintah | Fungsinya |
|---|---|
| /time set day | Memajukan jam ke tengah hari berikutnya |
| /time set night | Memajukan jam ke tengah malam berikutnya |
| /weather clear | Mencerahkan langit |
| /weather rain | Memulai hujan |
| /weather thunder | Memulai badai petir |

Jam hanya bergerak maju. Cuaca yang diatur dengan perintah berlangsung selama cuaca alami sejenisnya.

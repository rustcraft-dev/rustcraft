# Mode game

Sebuah dunia dibuat dengan mode game, kesulitan, dan jenis dunia, semuanya dipilih di dialog **Dunia baru** pada layar Main Sendiri (Ctrl + N). Mode game dan kesulitan bisa diubah nanti dengan perintah; jenis dunia tidak bisa.

## Bertahan Hidup dan Kreatif

Ada empat mode game. Bertahan Hidup adalah bawaannya.

|  | Bertahan Hidup | Kreatif |
|---|---|---|
| Kerusakan | Jatuh, makhluk, api, lava, tenggelam, dan lapar melukaimu | Tidak ada yang melukaimu |
| Lapar dan udara | Makanan berkurang, udara habis di dalam air | Tidak pernah |
| Nyawa | Hanya pulih selama makanan 18 atau lebih | Pulih sendiri, 1 poin tiap 4 dtk |
| Terbang | Tidak | Ya, F atau lompat dua kali menyalakan dan mematikannya; blok menghentikanmu seperti saat berjalan |
| Barang | Ditambang, dibuat, ditemukan | Diambil dari penjelajah barang di samping inventaris |
| Memantrai dan landasan | Memakai level pengalaman | Gratis |
| Busur dan busur silang | Memakai satu anak panah atau baut tiap tembakan | Tidak perlu amunisi |
| Efek dari makhluk | Racun, kelambatan, dan lainnya berlaku | Tidak pernah; ramuan tetap bekerja |
| Mati | Semua yang kamu bawa jatuh | Tidak ada yang jatuh |
| Pencapaian | Diraih | Tidak diraih; hanya waktu bermain yang dihitung |

Dalam mode Kreatif, katalog penjelajah barang memberikan barang: satu klik menaruh satu tumpukan penuh di kursor, klik kanan satu barang, dan Shift + klik satu tumpukan penuh ke inventarismu. Tumpukan yang dijatuhkan kembali ke katalog dimusnahkan. Berpindah dari Kreatif ke Bertahan Hidup saat terbang menurunkanmu kembali ke tanah.

### Petualangan

Mode ketiga, Petualangan, adalah Bertahan Hidup tanpa menghancurkan atau menaruh blok: tanpa ember, api, mencangkul, atau menanam juga. Pintu, tuas, tombol, dan kursi tetap berfungsi. Ini mode untuk peta-peta di jaringan resmi.

### Penonton

Mode keempat, Penonton, membuatmu bisa melihat-lihat tanpa terlihat: kamu selalu terbang, menembus blok, tidak ada yang melihatmu, dan kamu tidak menyentuh apa pun. Kamu tidak menghancurkan, menaruh, atau memakai blok, tidak memukul atau dipukul, dan tidak memungut apa pun; makhluk mengabaikanmu. **/spectator** menyalakannya, dan sekali lagi mengembalikanmu ke mode sebelumnya.

### Mengganti mode

Ketik **/gamemode creative**, **/gamemode survival**, atau **/gamemode adventure** (atau **/gamemode spectator**) di obrolan (T). Perintah ini hanya mengubah modemu sendiri. Di dunia main sendiri kamu selalu bisa memakainya; di server perlu hak operator. Lihat [[guide:commands|Perintah]].

Mode tiap pemain disimpan bersamanya. Mode yang dipilih untuk dunia adalah mode awal bagi pemain baru.

## Kesulitan

Kesulitan adalah milik dunia dan berlaku untuk semua orang di dalamnya. Ia mengubah sekeras apa makhluk musuh memukul, dan apakah mereka ada sama sekali. Normal adalah bawaannya.

| Kesulitan | Fungsinya |
|---|---|
| Damai | Tanpa makhluk musuh. Yang sudah ada di dunia dihapus. Induk Bara tidak pernah bangun. |
| Mudah | Pukulan *d* memberi separuhnya ditambah 1, dibulatkan ke bawah, dan tidak pernah lebih dari *d*. |
| Normal | Pukulan memberi kerusakan penuhnya. |
| Sulit | Pukulan memberi satu setengah kalinya, dibulatkan ke bawah. |

Jadinya pukulan beberapa musuh, dalam poin nyawa (kamu punya 20):

{{table game-modes.blows | Makhluk | Mudah | Normal | Sulit}}

Musuh juga memukul makin keras makin dalam kamu turun: lihat [[guide:depths|Kedalaman]]. Zirah mengurangi pukulan ini (lihat [[page:armour|Zirah]]). Kesulitan tidak mengubah jatuh, api, tenggelam, atau lapar.

Ubah dengan **/difficulty peaceful**, **easy**, **normal**, atau **hard**. Pada Damai, para musuh lenyap pada tick berikutnya.

## Jenis dunia

| Jenis | Seperti apa dunianya |
|---|---|
| Bawaan | Benua, laut, dan semua bioma dengan ukuran biasanya. |
| Bioma besar | Bioma dua kali lebih besar, begitu juga benuanya. |
| Kepulauan | Pulau-pulau yang tersebar di laut luas. |
| Bioma tunggal | Satu bioma di mana-mana. |

Lihat [[page:biomes|bioma]] untuk masing-masing bioma.

Dialog Dunia baru menawarkan Bawaan, Bioma besar, dan Kepulauan. Dunia berbioma tunggal dibuat oleh server khusus, saat server itu membuat dunianya:

**rustcraft-server --world-type single-biome --biome desert**

Bioma disebut dengan kuncinya, misalnya **plains**, **jungle**, atau **ice_spikes**. Opsi server **--world-type**, **--game-mode**, dan **--difficulty** hanya berlaku untuk dunia yang dibuatnya: dunia yang sudah ada mempertahankan miliknya. Lihat [[guide:multiplayer|Multipemain]].

Kolom seed di dialog Dunia baru menerima angka dari 0 sampai 4294967295; kalau dibiarkan kosong, seed-nya acak.

## Lihat juga

- [[guide:first-day|Hari pertamamu]] dalam mode Bertahan Hidup
- [[guide:health|Nyawa dan lapar]]
- [[guide:controls|Kontrol]]

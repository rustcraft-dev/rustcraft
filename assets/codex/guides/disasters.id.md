module: rustcraft:disasters
# Bencana alam

Tiga bencana bisa melanda dunia: tornado, letusan gunung berapi, dan tsunami. Ketiganya benar-benar merusak daratan, dan yang ditinggalkannya menetap: bekas pohon-pohon yang tercabut, gunung baru, pantai pasir jauh di pedalaman. Untuk saat ini hanya operator yang bisa memanggilnya, dengan */disaster*.

## Memanggil bencana

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: memanggil satu di depanmu. Tornado terbentuk sekitar 140 blok jauhnya, gunung berapi sekitar 120.
- *[power]*: dari 1 sampai 5, bawaannya 3. Kekuatan tornado adalah peringkatnya, EF1 sampai EF5.
- *[distance]*: seberapa jauh di depan, dalam blok.
- *[seconds]*: memulainya sekian detik ke dalam, untuk langsung melihat saat yang lebih lanjut.
- */disaster list*: apa yang sedang berlangsung, sudah seberapa jauh berjalan, dan berapa jaraknya.
- */disaster stop*: langsung meredakan semua bencana. Lava mendingin, laut kembali ke tingginya semula, dan yang rusak tetap rusak.

Paling banyak tiga berlangsung sekaligus. Sebuah bar di bagian atas layar menyebutkan yang terdekat. Dunia tanpa modul bencana menolak perintah ini.

## Lima babak tiap bencana

Tiap bencana melewati pertanda, awal, puncak, surut, dan bekas yang ditinggalkannya. Langit menggelap di atasnya, tanah berguncang di dekatnya, dan kamu mendengarnya datang dari jauh.

## Tornado

- Pertanda: awan turun dan berputar di atas tempat ia akan terbentuk.
- Ia menyentuh tanah dan bergerak kembali ke arah tempat kamu memanggilnya, lewat di sampingmu.
- Angin mencabut apa yang dicapainya, yang terlemah lebih dulu: daun, tanaman, dan kaca, lalu kayu dan tanah. Pada EF4 dan EF5 ia juga mengelupas batu. Ia mengikis rumput dari tanah di jalurnya.
- Yang dicabutnya beterbangan mengitari corong dan jatuh lebih jauh, jadi tumpukan blok.
- Ia menarik pemain dan makhluk ke pusatnya dan melempar mereka ke atas. Jauhi jalurnya.

## Letusan

- Pertanda: tanah bergemuruh dan rekahan magma menyala di tempat gunung berapi akan muncul.
- Ledakan membuka lubangnya dan melempar blok, lalu gunungnya membesar, dari basal dan [[Cinder]], dengan kawah di puncaknya.
- Di puncaknya, kolom abu membubung, petir menyambar di dalamnya, bom magma berjatuhan di sekitar, dan sungai lava mengalir menuruni lereng. Lava yang mencapai air berubah jadi obsidian.
- Aliran piroklastik menyapu turun dari kerucut: membakar daun, menghanguskan batang pohon jadi [[CharredLog|kayu hangus]], menyulut yang bisa terbakar, dan membakar siapa pun yang dicapainya.
- [[VolcanicAsh|Abu vulkanik]] turun di daratan sekitar dan menutupinya.
- Pada bekasnya, lava mengeras jadi basal. Gunung barunya menetap.

## Tsunami

- Ia memerlukan laut lepas: sedalam setidaknya 6 blok sepanjang 32 blok, dalam 300 blok. Ia mencari di depanmu dulu, lalu di sekeliling. Tanpa laut lepas, perintahnya ditolak.
- Pertanda: laut surut. Dasarnya terbuka, dengan bangkai kapal dan perahu di atas pasir.
- Lalu gelombangnya datang ke darat. Ia naik ke lembah, mengitari bukit, dan menghancurkan yang dicapainya: makin cepat dan makin dalam airnya, makin banyak yang hancur. Kayu ikut hanyut.
- Di dalam gelombang kamu berenang dan bisa tenggelam, dan arusnya membawamu.
- Arus baliknya menarik air kembali ke laut. Pada bekasnya, pasir menutupi tanah yang sempat terendam, dan air tinggal di cekungan yang cukup dalam untuk menahannya.

## Yang tidak mereka rusak

- Batuan dasar dan blok yang tidak bisa dihancurkan ledakan mana pun.
- Semuanya, kalau aturan *blast_breaking* dimatikan: bencana lalu tidak menghancurkan apa pun, meski gunung berapinya tetap tumbuh.
- Peti dan wadah lain yang mereka hancurkan menjatuhkan isinya.

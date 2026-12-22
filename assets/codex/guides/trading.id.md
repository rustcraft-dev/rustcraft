module: rustcraft:villages
# Penduduk desa dan perdagangan

Tiap desa punya penduduk dengan delapan profesi: petani, pandai besi, kartografer, nelayan, gembala, pustakawan, tabib, dan tukang batu. Mereka membeli barang yang kamu punya banyak dengan [[Coin|Koin]], dan menjual makanan, alat, zirah, wol, buku, ramuan, batu, dan jalan ke ruang bawah tanah terdekat.

## Cara berdagang

- Klik kanan penduduk desa untuk membuka penawarannya.
- Sebuah perdagangan mengambil harganya dari inventarismu dan memberimu barangnya. Perdagangan ditolak kalau kamu tidak bisa membayar.
- Jendela dagang menutup kalau kamu menjauh lebih dari **5 blok**.
- Perdagangan pertamamu memberi pencapaian [[page:achievements|Harga yang Pantas]].

### Koin

Koin adalah satu-satunya uang, dan tidak bisa dibuat. Dapatkan dengan menjual ke penduduk desa, atau temukan: peti bangkai kapal berisi 2 sampai 9 koin separuh dari waktu, peti harta terkubur 8 sampai 24, dan harta pancingan bisa berupa 4 koin. Lihat [[guide:structures|bangunan]] dan [[guide:fishing|memancing]].

### Stok dan isi ulang stok

Tiap penawaran punya stok: berapa kali seorang penduduk melakukannya dalam sehari. Kalau habis, penawarannya menunggu. Semua penduduk mengisi ulang seluruh penawarannya **saat matahari terbit**. Stok dihitung per penduduk, jadi dua pandai besi menjual pedang dua kali lebih banyak.

### Level

Penduduk desa mendapat pengalaman dari tiap perdagangan, lebih banyak untuk penawaran level yang lebih tinggi, dan naik dari **Pemula** ke Magang, Terampil, Ahli, dan **Mahir**. Tiap level membuka penawaran level itu: jendela dagang menampilkan level penduduk, pengalamannya, dan penawaran yang masih terkunci. Urutan penawaran di bawah mengikuti levelnya.

## Penawaran

{{table trading.offers | Kamu memberi | Kamu mendapat | Per hari | Arah ke ruang bawah tanah terdekat}}

### Arah ke ruang bawah tanah

Penawaran terakhir kartografer tidak memberi barang: ia memberitahumu di obrolan letak ruang bawah tanah terdekat, dari jenis apa pun (reruntuhan, makam, atau tempat suci), dicari dalam 2048 blok. Jawabannya menyebutkan jenisnya, jaraknya, salah satu dari delapan arah mata angin, dan untuk makam dan tempat suci, berapa blok ke atas atau ke bawah. Misalnya: *"Ruang bawah tanah terdekat adalah makam, 100 blok ke arah utara, 40 blok di bawah"*.

Di dunia tanpa ruang bawah tanah, jawabannya *"Tidak ada ruang bawah tanah yang diketahui di dunia ini"*. Baca lebih lanjut tentang ruang bawah tanah di [[guide:structures|bangunan]].

## Penduduk desa

- Pada siang hari penduduk desa berjalan di sekitar rumahnya dan beristirahat di sela-selanya. **Pada malam hari ia pulang dan tetap di sana.** Ia berjalan melewati pintu, dan diam di tempat selama berdagang.
- Tidak ada yang bisa melukai penduduk desa: pukulan, anak panah, dan ramuan lempar tidak berpengaruh padanya. Musuh mengabaikan penduduk desa dan hanya memburu pemain.

### Profesi dan stasiun kerja

Tiap rumah kecil atau besar di desa mendapat satu penduduk, yang lahir di dalamnya, dengan stasiun kerjanya. Profesi dibagikan bergiliran menurut urutan pembangunan rumah. Masing-masing punya stasiun kerjanya: bak kompos untuk petani, meja pandai besi untuk pandai besi, meja peta untuk kartografer, pengasap ikan untuk nelayan, alat tenun untuk gembala, meja baca untuk pustakawan, meja obat untuk tabib, dan gergaji batu untuk tukang batu. Gedung lain, seperti bengkel tempa, lumbung, atau ladang, tidak punya penduduk.

### Desa yang bertumbuh

Pada siang hari, dua penduduk yang berdekatan mendapat anak kalau ada tempat tidur di desanya yang tidak ditempati siapa pun, paling sering sekali tiap dua hari untuk masing-masing. Anak itu lahir langsung dewasa, di samping tempat tidur yang kosong, dan mengambil profesi dari stasiun kerja di desa yang belum punya penduduk, atau kalau tidak ada, profesi salah satu orang tuanya. Bangun tempat tidur dan stasiun kerja di sebuah desa, dan desa itu bertumbuh.

## Papan pesanan

Di dekat sumur tiap desa berdiri sebuah papan pesanan. Pakai (klik kanan) untuk membaca tiga pesanan yang dipasangnya hari ini, menyerahkan yang sudah kamu penuhi, dan melihat reputasimu. Ambil pesanan dengan **/orders take <number>** di dekat papan; **/orders** menampilkan daftar pesananmu dan **/orders drop <number>** membuang salah satunya. Kamu memegang paling banyak tiga.

- **Antar**: bawa barangnya ke papan, yang akan mengambilnya.
- **Kalahkan**: kalahkan makhluk dari satu jenis setelah pesanannya diambil.
- **Jelajahi**: pergi ke sebuah tempat, lalu kembali. Obrolan memberi tahu saat kamu sampai.

Pesanan dibayar dengan koin dan **reputasi**. Dengan reputasi 15, lalu 40, papan memasang pesanan yang lebih besar, dengan bayaran lebih baik.

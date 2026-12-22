# Kereta

Jalur kereta milikmu sendiri, di atas rel yang bisa melengkung: pasang jalurnya, taruh lokomotif dan gerbongnya di atasnya, nyalakan apinya, dan kemudikan. Semua orang di dalamnya bisa berjalan-jalan, duduk, tidur, dan memasak selagi daratan berlalu. Kereta ini tidak ada hubungannya dengan [[Rail|rel]] dan kereta tambang, yang tetap seperti biasa.

## Dalam lima menit

- Buat [[TrackLayer|pemasang rel]] dan simpan [[Rail|rel]] di sakumu.
- Dengan pemasang rel di tangan, klik kanan tanah di tempat jalurnya mulai, berjalanlah, klik kanan di tempat tujuannya, dan seterusnya.
- Taruh [[LocomotiveCrate|lokomotif]] di rel, menghadap ke arah berangkatnya, lalu [[CoachCrate|gerbong penumpang]] dekat di belakangnya. Keduanya tersambung sendiri.
- Klik kanan [[SteamBoiler|ketel]] dengan batu bara di tanganmu, beberapa kali.
- Klik kanan [[VehicleHelm|kemudi]] di kabin untuk duduk, dan dorong maju.

## Memasang rel

{{recipe TrackLayer}}

- **Klik kanan** menentukan awalnya. Tiap klik kanan setelahnya melanjutkan rel ke tempat yang kamu bidik, dalam satu lengkungan yang keluar dari rel sebelumnya tanpa patahan. Kamu melihatnya sebelum memasangnya: hijau kalau bisa dipasang, merah kalau tidak, dan baris di atas hotbar menyebutkan alasannya.
- **Klik kiri** membatalkan awalnya. Klik kanan di dekat ujung sebuah rel untuk melanjutkan dari sana. Bidik ujung rel lain untuk menyambungnya: begitulah sebuah putaran ditutup.
- **Mengendap dan klik kanan** mengangkat bagian yang kamu bidik, dan mengembalikan relnya. Rel di bawah kereta tetap ada.
- Satu rel memasang dua blok jalur. Dalam mode kreatif, gratis.
- Satu bagian menanjak paling banyak 4%, yaitu 4 blok dalam 100, dan tikungan beradius paling sedikit 24 blok. Bidik lebih jauh untuk tikungan yang lebih lebar.
- Tanah di bawah rel disiapkan sendiri: dipotong terbuka menembus bukit, ditimbun di atas cekungan, disangga jembatan dengan pilarnya di atas lembah atau air. Tidak ada yang harus dibayar untuk itu, dan tidak ada blok yang keluar. Peti dan blok lain yang menyimpan sesuatu dibiarkan di tempatnya: singkirkan sendiri, karena kereta berhenti di depannya.

## Gerbong-gerbongnya

- [[LocomotiveCrate]]: ketel, dan kabin dengan kemudinya.
- [[CoachCrate]]: kursi di sepanjang lorong.
- [[SleepingCarCrate]]: tempat tidur dan sebuah tungku.
- [[FreightCarCrate]]: peti.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Taruh sebuah gerbong di rel, dengan ruang untuk seluruh panjangnya. Dua gerbong yang bertemu pelan tersambung, dan kamu berjalan dari satu ke yang berikutnya lewat pintu di ujungnya. Klik kanan [[Coupler|penyambung]] dengan tangan kosong untuk melepas gerbong di belakangnya.

Gerbong terbuat dari blok biasa: hancurkan, taruh yang lain, cat ulang semuanya. Peti, tong, tungku, dan tempat tidur berfungsi di dalamnya, selagi kereta berjalan. Kamu bisa tidur melewati malam di tempat tidur di kereta, tapi kamu tidak kembali ke sana setelah mati: saat itu ia sudah jauh.

### Membangun sendiri

- Taruh [[Bogie|bogi]] di rel: itu sudah sebuah gerbong, sepanjang satu blok. Bangunlah di atas dan di sekelilingnya.
- Taruh bogi kedua segaris dengan yang pertama, beberapa blok jauhnya: sekarang gerbongnya menikung dengan keduanya, seperti gerbong panjang.
- [[Coupler|Penyambung]] di tiap ujung, segaris dengan bogi, membuatnya bisa bergabung ke kereta.
- Dengan [[SteamBoiler|ketel]] dan [[VehicleHelm|kemudi]], jadilah lokomotif.
- Jaga lebarnya paling banyak lima blok, atau ia akan bergesekan dengan terowongan.

## Mengemudi

- **Maju, mundur**: satu takik gas lebih banyak, atau lebih sedikit: empat maju, dua mundur.
- **Kiri, kanan**: arah yang diambil di wesel berikutnya.
- **Lompat**: mengerem selama kamu menahannya.
- **Mengendap**: peluit.
- **Tinggalkan kemudi** (F): meninggalkan kursi.

Tiap takik adalah satu kecepatan, 6 blok per detik lebih cepat dari takik sebelumnya. Gas tetap di tempat kamu meninggalkannya: atur, berdirilah, dan berjalan-jalanlah di dalam kereta. Ia mengerem sendiri sebelum ujung rel, sebelum blok di atas rel, dan sebelum gerbong lain. Kalau tidak ada yang memegang kemudi, ia juga melambat di tikungan.

- **Api**: ketel membakar apa pun yang dibakar tungku. Tekanannya butuh sekitar dua puluh detik untuk naik, dan turun saat apinya padam. Makin kuat tarikannya, makin cepat bahan bakarnya habis.
- **Beban**: ketel membagi tenaganya ke semua gerbong. Untuk kereta panjang, atau di tanjakan, pasang dua.
- **Tikungan**: makin tajam tikungannya, makin lambat harus dilalui: 24 blok per detik pada radius 48, 17 pada radius 24. Baris di atas hotbar memperingatkanmu. Seperempat lebih cepat dari itu, dengan seseorang di kemudi, dan keretanya keluar dari rel.

## Keluar dari rel

Kereta yang anjlok terus melaju di atas tanah sebisanya, dan menghancurkan yang ditemuinya. Gerbongnya masih ada: klik kanan masing-masing dengan pemasang rel, di dekat rel, untuk mengembalikannya. Aturan *derailing* mematikan kecelakaan: */gamerule derailing false*.

## Perintah

Untuk para operator: */track lay 100 left 60 90* memasang seratus blok lurus, lalu seperempat lingkaran beradius 60 ke kiri; */track lift* mengangkat bagian terdekat; */train spawn locomotive* menaruh gerbong siap pakai di rel terdekat, dan */train remove* menghilangkan gerbong terdekat.

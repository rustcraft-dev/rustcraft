module: rustcraft:portals
# Pistol portal

[[PortalGun|Pistol portal]] membuka dua portal, satu biru dan satu oranye: masuk ke yang satu dan kamu keluar dari yang lain, dengan kecepatan yang sama, dan kamu bisa melihat menembusnya. Tombol serang menembakkan portal biru, tombol pakai yang oranye.

{{recipe PortalGun}}

## Tempat portal terbuka

Sebuah portal lebarnya 2 blok dan tingginya 3, di dinding, lantai, atau langit-langit. Semua 6 sel dindingnya harus berupa blok penuh yang padat (bukan kaca, daun, atau pelat anti-portal), tanpa benda padat di 6 sel di depannya. Portal menutup kalau dindingnya berubah. Menembakkan warna yang sama lagi memindahkan portalnya.

## Tembakan dekat dan jauh

- **Dekat**: blok dalam 128 blok langsung kena, begitu kamu membidik.
- **Jauh**: lewat dari 128 blok, tembakannya terus terbang, 0,4 sampai 4 detik menurut jaraknya, ke apa pun yang kamu lihat: gunung di cakrawala, planet di langit, Bumi yang dilihat dari bulan. Di tempat jatuhnya, portal yang tidak punya ruang di sisi yang dikenai bergeser ke lantai atau dinding terdekat dalam 8 blok. Blok yang dibidik diberi garis tepi sejauh dunia dimuat di sekitarmu.
- Tembakan jauh yang tidak membuka portal menyebutkan alasannya di atas hotbar: ia terbakar di matahari, tidak ada ruang, dunia di sana belum siap, tempatnya dilindungi, atau pistolnya tidak punya isi daya.

## Isi daya

Dalam mode bertahan hidup, tiap tembakan jauh memakai satu isi daya pistol; tembakan dekat gratis, dan dalam mode kreatif semua tembakan gratis.

- Pistol menampung 8 isi daya, ditunjukkan oleh bar di bawahnya di slotnya dan di keterangannya. Pistol yang baru dibuat kosong.
- Untuk mengisinya, tembakkan ke [[Battery|baterai]] dalam jangkauan tanganmu: pistolnya tersambung dan mengambil isi daya sebanyak yang bisa dibayar energi baterai, 50 kJ per isi daya, dan tidak membuka portal di sana. Baterai penuh mengisi pistol yang kosong. Lihat [[guide:electricity|listrik]] untuk mengisi baterai.
- Isi dayanya tetap di pistol, ke mana pun ia pergi, dan disimpan bersamanya.

## Antardunia

Sebuah portal bisa berada di dunia yang berbeda dari kembarannya: di sebuah planet dan di Bumi, di Bulan dan di planet-planet di langitnya. Lewat portal itu kamu melihat dunia tersebut apa adanya, langitnya, mataharinya, dan malamnya, dan kamu berjalan masuk ke sana, dengan bobot dan udaranya. Makhluk dan barang jatuh juga bisa menyeberang; kendaraan berhenti di dinding portal. Tanah di sekitar portalmu tetap dimuat selama kamu pergi.

## Perlu diketahui

- Tembakan jauh dari pemain yang bukan operator tidak membuka portal dalam 16 blok dari titik muncul sebuah server.
- Game yang pemainnya hanya boleh membangun di zonanya juga membatasi tembakan jauh mereka di sana.
- Seberapa jauh tembakan bisa mencapai diatur oleh aturan *portal_gun_reach* di */gamerule* (0, bawaannya, berarti tanpa batas; 128 untuk tembakan dekat saja), di [[guide:commands|perintah]]. Game jaringan resmi membatasi pistol ke jarak dekat kecuali gamenya menentukan lain.

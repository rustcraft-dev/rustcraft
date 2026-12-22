# Claude: teman, pengaturan, dan biaya

Siapa yang boleh bicara dengan Claude di duniamu, apa yang dilakukannya sendiri, apa yang diingatnya, dan berapa biayanya. Lihat [[guide:claude|Claude]] untuk memulai.

## Teman

Di dunia yang terbuka untuk teman, Claude tetap milikmu. Di panel utas, kamu memberi tiap teman sebuah hak:

| Hak | Yang dilakukan Claude untuknya |
|---|---|
| Tanpa hak | Tidak ada: ia disuruh meminta kepadamu |
| Baca | Menjawabnya, dan melihat dunia |
| Usul | Juga menampilkan hologram, yang hanya bisa kamu terima |
| Bangun | Juga membangun untuknya |

Tiap teman juga punya kuota: 10 pesan per jam dan 1 dolar per hari secara bawaan. Hak dan kuota tersimpan bersama dunia. Teman mengetik */claude* dan pesannya, lalu membaca jawabannya di obrolan. Apa pun haknya, Claude tidak pernah memindahkanmu atau menjalankan perintah operator untuknya.

## Yang dikatakannya sendiri

Setelah kamu bicara dengan Claude dalam satu sesi:

- game memperingatkanmu saat malam hampir tiba atau kamu terluka parah, paling banyak sekali tiap 5 menit;
- Claude bisa memberitahumu bahwa ada makhluk musuh di dekat markasmu, bijih langka yang terbuka di sampingmu, atau teman yang baru masuk, paling banyak sekali tiap 30 menit.

Ia tidak pernah bertindak karena sebuah peringatan. "Jangan peringatkan aku lagi soal malam" mengakhiri satu jenis peringatan.

## Rutinitas

Rutinitas adalah sesuatu yang dilakukan Claude saat waktunya tiba: "tiap sore, nyalakan obor di sekitar markas". Rutinitas juga berjalan di sesi berikutnya, dan memulai Claude sendiri kalau perlu, yang memakan sedikit biaya. Minta Claude melupakannya kalau kamu tidak menginginkannya lagi.

## Yang diingatnya

Claude menyimpan ingatan untuk tiap dunia: tempat yang kamu beri nama, seleramu, pekerjaan yang sedang berjalan, dan apa yang dibangun agennya. Percakapan dilanjutkan dari tempatnya berhenti saat dunia dibuka lagi, dan agen yang berhenti di tengah jalan bisa meneruskan.

Ingatan itu berupa file yang bisa kamu baca dan ubah: *saves/<world>/claude/memory.md*. Di sampingnya, *skills/* menyimpan skrip yang berhasil baik, yang dipakai lagi oleh agennya.

## Berapa biayanya

Claude bekerja lewat Claude Code milikmu sendiri, dan memakai akunnya. Di bawah judul tiap utas, panel menampilkan tokennya dan perkiraan biayanya dalam dolar. Untuk berhemat:

- katakan dengan tepat apa yang kamu mau, dan di mana: tongkatnya membantu;
- minta usulan sebelum bangunan besar;
- hentikan utas yang tidak kamu perlukan lagi, dari panel;
- pilih model yang lebih ringan, atau matikan pengawas, di pengaturan di bawah ini.

## File pengaturan

*agent/claude.json*, di folder game, dibaca tiap kali sebuah utas dimulai:

| Nama | Bawaan | Yang diaturnya |
|---|---|---|
| *models* | lihat file | Model untuk Claude, para agen, dan pengawas |
| *inspection* | *true* | Apakah pengawas memeriksa bangunan besar |
| *inspect_from* | *500* | Jumlah blok paling sedikit dari bangunan yang diperiksa |
| *direct_cells* | *256* | Bangunan terbesar yang dipasang Claude sendiri; 0 menyerahkan semua bangunan ke agen |
| *initiative* | *true* | Apakah ia boleh memperingatkanmu |
| *watch_minutes* | *30* | Jeda menit paling singkat antara dua peringatan Claude |
| *routines* | *true* | Apakah rutinitas berjalan |

Percikan di atas bahumu, para pembangun kecil, dan berkas cahayanya hanya hiasan: **Pengaturan**, **Tampilan**, "Claude di dunia" menyembunyikannya.

## Yang dikirim

Apa yang kamu tulis kepada Claude, dan apa yang dilihatnya dari dunia untuk menjawabmu, dikirim ke Anthropic lewat Claude Code, sama seperti saat kamu memakai Claude Code sendiri.

Selain itu, **Pengaturan**, **Data**, "Laporan Claude" bisa mengirimi pembuat rustcraft kisah permintaanmu, untuk memperbaiki Claude di dalam game: apa yang kamu tulis, apa yang dijawab dan dilakukannya, dan berapa biayanya. Pengaturan ini mati sampai kamu menyalakannya. Pesan temanmu dan obrolan antarpemain tidak pernah dikirim, dan laporannya dihapus setelah 30 hari.

## Program lain

*/agent on* mengizinkan program lain di komputermu, misalnya agen AI milikmu sendiri, bertindak di duniamu sebagai kamu selagi kamu bermain. */agent off*, atau keluar dari dunia, mematikannya. Lihat [[guide:commands|perintah]].

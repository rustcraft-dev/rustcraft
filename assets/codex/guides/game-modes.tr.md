# Oyun modları

Bir dünya bir oyun modu, bir zorluk ve bir dünya türüyle oluşturulur; hepsi Tek oyunculu ekranının **Yeni dünya** penceresinde (Ctrl + N) seçilir. Oyun modu ve zorluk sonradan bir komutla değiştirilebilir; dünya türü değiştirilemez.

## Hayatta kalma ve Yaratıcı

Dört oyun modu vardır. Varsayılanı Hayatta kalma'dır.

|  | Hayatta kalma | Yaratıcı |
|---|---|---|
| Hasar | Düşüşler, yaratıklar, ateş, lav, boğulma ve açlık canını yakar | Hiçbir şey canını yakmaz |
| Açlık ve hava | Yemek azalır, su altında hava biter | Asla |
| Can | Yalnızca yemek 18 ya da üstündeyken geri gelir | Kendiliğinden geri gelir, her 4 sn'de 1 puan |
| Uçmak | Yok | Var, F ya da iki kez zıplamak açıp kapatır; bloklar yürürkenki gibi seni durdurur |
| Eşyalar | Kazılır, üretilir, bulunur | Envanterin yanındaki eşya listesinden alınır |
| Büyüleme ve örs | Deneyim seviyesine mal olur | Ücretsiz |
| Yaylar ve arbaletler | Atış başına bir ok ya da cıvata kullanır | Mühimmat istemez |
| Yaratıkların etkileri | Zehir, yavaşlık ve diğerleri işler | Asla; iksirler yine işler |
| Ölüm | Taşıdığın her şeyi düşürürsün | Hiçbir şey düşürmezsin |
| Başarımlar | Kazanılır | Kazanılmaz; yalnızca oyun süresi sayılır |

Yaratıcı modda eşya listesinin kataloğu eşya verir: bir tık imlece tam bir yığın, sağ tık bir eşya, Shift + tık envanterine tam bir yığın koyar. Kataloğa geri bırakılan bir yığın yok edilir. Uçarken Yaratıcı'dan Hayatta kalma'ya geçmek seni ayaklarının üstüne indirir.

### Macera

Üçüncü mod Macera, blok kırmadığın ve koymadığın bir Hayatta kalma'dır: kova, ateş, toprak sürme ve ekim de yoktur. Kapılar, kollar, düğmeler ve sandalyeler yine çalışır. Resmî ağın haritalarının modudur.

### İzleyici

Dördüncü mod İzleyici, görünmeden çevreye bakmanı sağlar: hep uçarsın, blokların içinden geçersin, kimse seni görmez ve hiçbir şeye dokunmazsın. Blok kırmaz, koymaz, kullanmazsın; vurmaz, vurulmaz, hiçbir şey toplamazsın; yaratıklar seni görmezden gelir. **/spectator** onu açar, yeniden yazınca önceki moduna döndürür.

### Mod değiştirmek

Sohbete (T) **/gamemode creative**, **/gamemode survival** ya da **/gamemode adventure** (veya **/gamemode spectator**) yaz. Yalnızca kendi modunu değiştirir. Tek oyunculu bir dünyada her zaman kullanabilirsin; bir sunucuda operatör yetkisi ister. Bkz. [[guide:commands|Komutlar]].

Her oyuncunun modu onunla birlikte kaydedilir. Dünya için seçilen mod, yeni oyuncuların başladığı moddur.

## Zorluk

Zorluk dünyaya aittir ve içindeki herkes için geçerlidir. Düşman yaratıkların ne kadar sert vurduğunu ve var olup olmadıklarını değiştirir. Varsayılanı Normal'dir.

| Zorluk | Ne yapar |
|---|---|
| Barışçıl | Düşman yaratık yoktur. Dünyada zaten olanlar kaldırılır. Köz Ana asla uyanmaz. |
| Kolay | *d*'lik bir darbe yarısı artı 1 hasar verir, aşağı yuvarlanır ve asla *d*'den fazla olmaz. |
| Normal | Darbeler tam hasarını verir. |
| Zor | Darbeler yarısı kadar fazla hasar verir, aşağı yuvarlanır. |

Bazı düşmanların darbeleri can puanı olarak ne olur (sende 20 vardır):

{{table game-modes.blows | Yaratık | Kolay | Normal | Zor}}

Düşmanlar sen derine indikçe de daha sert vurur: bkz. [[guide:depths|Derinlikler]]. Zırh bu darbeleri azaltır (bkz. [[page:armour|Zırh]]). Zorluk düşüşleri, ateşi, boğulmayı ve açlığı değiştirmez.

Onu **/difficulty peaceful**, **easy**, **normal** ya da **hard** ile değiştir. Barışçıl'da düşmanlar bir sonraki tikte gider.

## Dünya türleri

| Tür | Dünya nasıl görünür |
|---|---|
| Varsayılan | Kıtalar, denizler ve her biyom alışılmış boyutunda. |
| Büyük biyomlar | İki kat büyük biyomlar, kıtalar da onlarla birlikte. |
| Takımada | Geniş bir denize saçılmış adalar. |
| Tek biyom | Her yerde tek bir biyom. |

Her biri için [[page:biomes|biyomlara]] bak.

Yeni dünya penceresi Varsayılan, Büyük biyomlar ve Takımada'yı sunar. Tek biyomlu bir dünyayı, dünyasını oluştururken adanmış bir sunucu yapar:

**rustcraft-server --world-type single-biome --biome desert**

Biyom, **plains**, **jungle** ya da **ice_spikes** gibi anahtarıyla adlandırılır. Sunucunun **--world-type**, **--game-mode** ve **--difficulty** seçenekleri yalnızca onun oluşturduğu bir dünya için geçerlidir: var olan bir dünya kendininkileri korur. Bkz. [[guide:multiplayer|Çok oyunculu]].

Yeni dünya penceresinin tohum alanı 0 ile 4294967295 arasında bir sayı alır; boş bırakılırsa tohum rastgeledir.

## Ayrıca bak

- Hayatta kalma modunda [[guide:first-day|İlk günün]]
- [[guide:health|Can ve açlık]]
- [[guide:controls|Kontroller]]

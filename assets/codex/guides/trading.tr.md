module: rustcraft:villages
# Köylüler ve ticaret

Her köyde sekiz meslekten köylüler vardır: çiftçiler, demirciler, haritacılar, balıkçılar, çobanlar, kütüphaneciler, şifacılar ve duvarcılar. Sende bol olanı [[Coin|para]] karşılığında alır; yiyecek, alet, zırh, yün, kitap, iksir, taş ve en yakın zindanın yolunu satarlar.

## Nasıl takas yapılır

- Tekliflerini açmak için bir köylüyü kullan (sağ tık).
- Bir takas bedelini envanterinden alır ve sana malı verir. Ödeyemezsen reddedilir.
- **5 bloktan** uzağa gidersen takas penceresi kapanır.
- İlk takasın [[page:achievements|Adil Bir Fiyat]] başarımını kazandırır.

### Para

Köylülerin tek ödeme aracı paradır ve hiçbir tarifle üretilmez. Köylülere satış yaparak kazan ya da bul: batık sandıklarında iki seferde bir 2 ile 9, gömülü hazine sandıklarında 8 ile 24 tane vardır, balıkta çıkan bir hazine de 4 para olabilir. Bkz. [[guide:structures|yapılar]] ve [[guide:fishing|balıkçılık]].

### Stok ve yenilenme

Her teklifin bir stoku vardır: bir köylünün onu günde kaç kez yaptığı. Stok bitince teklif bekler. Her köylü bütün tekliflerini **gün doğarken** yeniler. Stok köylü başına sayılır, yani iki demirci iki kat kılıç satar.

### Seviyeler

Bir köylü her takasta deneyim kazanır, üst seviyelerinin tekliflerinde daha çok, ve **Acemi**'den Çırak, Kalfa, Uzman ve **Usta**'ya yükselir. Her seviye kendi tekliflerini açar: takas penceresi köylünün seviyesini, deneyimini ve hâlâ kilitli teklifleri gösterir. Aşağıdaki tekliflerin sırası seviyelerinin sırasıdır.

## Teklifler

{{table trading.offers | Verdiğin | Aldığın | Günde | En yakın zindanın yolu}}

### Bir zindanın yolu

Haritacının son teklifi eşya vermez: 2048 blok içinde aranan en yakın zindanın, hangi türden olursa olsun (harabe, mezar ya da mabet), nerede olduğunu sana sohbette söyler. Yanıt türü, uzaklığı, sekiz yönden birini, mezarlar ve mabetler için de kaç blok yukarıda ya da aşağıda olduğunu verir. Örneğin: *“En yakın zindan bir mezar, kuzey yönünde 100 blok ötede, 40 blok aşağıda”*.

Zindansız bir dünyada yanıt *“Bu dünyada bilinen bir zindan yok”* olur. Zindanlar hakkında daha fazlası [[guide:structures|yapılar]] rehberinde.

## Köylüler

- Gündüz bir köylü evinin çevresinde dolaşır ve yürüyüşler arasında dinlenir. **Gece eve gider ve orada kalır.** Kapılardan geçer ve takas yaparken yerinde durur.
- Hiçbir şey bir köylüye zarar veremez: darbeler, oklar ve sıçrama iksirleri ona dokunmaz. Düşmanlar köylüleri görmezden gelir ve yalnızca oyuncuları avlar.

### Meslekler ve iş istasyonları

Bir köyün her küçük ya da büyük evine, içinde doğan bir köylü ve onun iş istasyonu düşer. Meslekler evlerin yapılış sırasına göre sırayla gelir. Her birinin iş istasyonu vardır: çiftçinin kompost kutusu, demircinin demirci tezgâhı, haritacının harita masası, balıkçının balık tütsüleyicisi, çobanın dokuma tezgâhı, kütüphanecinin okuma masası, şifacının şifa masası ve duvarcının taş testeresi. Demirhane, ambar ya da tarlalar gibi diğer yapıların köylüsü yoktur.

### Büyüyen bir köy

Gündüz, birbirine yakın iki köylü, köylerinde yanında köylü yaşamayan bir yatak varsa çocuk sahibi olur; her biri en çok iki günde bir. Çocuk boş yatağın yanında yetişkin doğar ve köyde köylüsü olmayan bir iş istasyonunun mesleğini, yoksa ebeveynlerinden birininkini alır. Bir köye yataklar ve iş istasyonları yap, köy büyür.

## Sipariş panosu

Her köyün kuyusunun yanında bir sipariş panosu durur. Bugün astığı üç siparişi okumak, tamamladıklarını teslim etmek ve itibarını görmek için onu kullan (sağ tık). Panonun yanında **/orders take <number>** ile bir sipariş al; **/orders** seninkileri listeler, **/orders drop <number>** birinden vazgeçer. En çok üç sipariş tutarsın.

- **Teslim et**: malları panoya getir, pano onları alır.
- **Yen**: siparişi aldıktan sonra bir türden yaratıkları yen.
- **Keşfet**: bir yere git, sonra geri dön. Vardığını sohbet sana söyler.

Bir sipariş para ve **itibar** kazandırır. 15 itibarla, sonra 40 ile panolar daha büyük ve daha iyi ödenen siparişler asar.

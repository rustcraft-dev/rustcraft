# Derinlikler

Yer altı üç katmana ayrılır, her biri bir üsttekinden daha zordur. Ne kadar derine inersen düşmanlar o kadar güçlü ve kalabalık, düşürdükleri de o kadar iyidir. Bir katmana ilk kez ulaştığında adı ekranda belirir ve bir [[page:achievements|başarım]] kazanırsın.

## İki tür dünya

**Yeni bir dünya** derindir: taşı y 0'ın altında kasvet taşına döner ve y -64'teki ana kayaya kadar iner. Derin yer altı gelmeden önce kaydedilmiş bir dünya üretildiği gibi **sığ** kalır: ana kayası y 0'dadır. Katmanlar, lav ve madenler her birinde farklı yüksekliklerdedir.

| | Yeni dünya | Eski dünya |
|---|---|---|
| Ana kaya | y -64, -60'a kadar pürüzlü | y 0 |
| En alttaki mağaralar | y -59 | y 6 |
| Lav gölleri | y -54 ve altındaki her mağara | y 10 ve altındaki her mağara |
| [[Gloomrock]] | y 0'ın altında, -2 ile 0 arasında taşla karışık | yok |
| Mağara biyomları | y 46 ile -56 arası | yok |

Mağaralar yaklaşık 48 blok arayla katlara oyulmuştur. y 48'in altında odalara açılır, yeni bir dünyada y 0'ın altında büyük oyuklara genişlerler. Ana kaya kırılamaz. y -114'ün altına düşersen dünyadan çıkar ve ölürsün.

## Üç katman

Bir yer ancak üstünde gerçek zemin varsa yer altı sayılır: su, yapraklar ve bitkiler gökyüzünü örtmez, yani bir gölün dibi hiçbir katmanda değildir.

| Katman | Yeni dünya | Eski dünya | Düşman gücü |
|---|---|---|---:|
| Mağaralar | y 50'nin altı | y 50'nin altı | %100 |
| Derinlikler | y 0'ın altı | y 20'nin altı | %150 |
| Ocak | y -40'ın altı | y 12'nin altı | %200 |

### Güç neyi değiştirir

Bir düşman belirdiği katmanın gücünü korur. Güç şunları çarpar, yukarı yuvarlanır:

- canını, darbelerinin hasarını ve verdiği deneyimi;
- aynı anda çevrende kaç düşman olabileceğini: 64 blok içinde 10, sonra 15, sonra 20;
- ne sıklıkta belirdiklerini: Mağaralar'da her 2 saniyede bir deneme, Derinlikler'de bir ve %50 şansla ikinci bir deneme, Ocak'ta iki;
- onu öldürünce ganimetinin kaç kez çekildiğini: Mağaralar'da bir kez, Derinlikler'de bir kez ve %50 şansla iki kez, Ocak'ta iki kez;
- bir [[guide:structures|zindanın]] kaç muhafız barındırabileceğini.

Bunun üstüne, derinde öldürülen bir düşman ek bir şey düşürebilir:

| Katman | Ek düşen |
|---|---|
| Mağaralar | yok |
| Derinlikler | [[IronIngot]], 8'de 1 |
| Ocak | [[GoldIngot]], 6'da 1, ve [[Diamond]], 20'de 1 |

### Katman katman mağara düşmanları

Can, Normal zorlukta bir darbenin hasarı ve deneyim:

{{table depths.hostiles | Düşman | Mağaralar | Derinlikler | Ocak | {health} can • {damage} hasar • {xp} deneyim}}

Çatı altında ve y 50'nin altında alışılmış düşmanlar [[mob:Gnawer|Kemirgenler]] (2 ile 4 arası sürüler halinde) ve [[mob:Roller|Yuvarlaklar]]'dır. Derinlikler'den itibaren her 3 doğuştan 1'i bunların yerine, seni tutuşturan közler fırlatan bir [[mob:Cinderling]] olur.

## Mağara biyomları

Yeni bir dünyada y 46'nın altındaki mağaralar beş biyomdan birine aittir ya da hiçbirine: ikisi y 0'ın üstünde, üçü altındadır. En yakınını /locate ve adıyla bul: limestone_halls, glowworm_grottoes, lush_caves, crystal_caves ya da basalt_galleries (bkz. [[guide:commands|komutlar]]). Aralarındaki mağaraların kendi kaya sivrileri vardır.

### Kireçtaşı salonları

y 0 ile 46 arasında: katman katman çökelmiş solgun kireçtaşından salonlar; çatılardan sarkan, zeminde duran sivriler, ikisinin buluştuğu yerde sütunlar ve berrak su birikintileri.

### Ateşböceği mağaraları

y 0 ile 46 arasında: çatılarından ateşböceklerinin mavi iplikleri sarkan, durgun göletlerin üstünde arduvaz mağaralar.

### Yemyeşil mağaralar

Zeminleri ve tavanları [[Moss|yosunla]] kaplı nemli mağaralar; zeminde su birikintileri, parlayan dev mantarlar, çiçek açmış çalılar ve tavanlardan 6 bloğa kadar sarkan [[CaveVine|mağara sarmaşıkları]], bazılarında mağarayı aydınlatan bir fenerle. Barışçıl [[mob:Mossback|Yosunsırtlar]] burada otlar; mağarayla birlikte belirir, yosun ve bazen deri düşürürler. Yosun [[page:alchemy|imbikte]] iksirleri uzatır, mağara sarmaşığından sıçrayan zehir yapılır.

### Kristal mağaralar

Duvarları [[Geodestone|geot taşı]] olan, içinden parlayan [[Glowcrystal|ışık kristali]] damarları geçen, ağaç boyunda kristal demetleri ve zeminle çatıda [[CrystalCluster|kristal kümeleri]] bulunan oyuklar. Bir oyuğun kristali mor, gök mavisi ya da pembedir. Kristaller ve kümeler her şeyle kırılır ve [[CrystalShard|kristal parçası]] verir. Bu mağaraları [[mob:Shardling|Kırıkçıklar]] korur: bazıları mağara bulunduğunda oradadır, karanlıkta geot taşının üstünde başkaları da belirir. Kristallerin ışığı düşmanların yakınlarında belirmesini önler.

### Bazalt galerileri

Yalnızca y -18'in altında, lavın yakınında: parlayan [[Magma]] damarlarının yardığı, basamaklar ve sütunlar halinde [[Basalt|bazalt]] galeriler, zeminde lav birikintileriyle. Karanlıkta bazaltın ve magmanın üstünde [[mob:Slagcrawler|Cürufsürüngenler]] belirir; ısırıkları yakar. Eğilmedikçe magmanın üstünde durmak seni yakar. Magma, ateş direnci iksirinin malzemesidir.

## Tehlikeler

- **Lav** anında 4 hasar, içinde kaldığın her yarım saniyede 4 hasar daha verir, seni sürünecek kadar yavaşlatır ve çıktıktan sonra 15 sn yakar. Su yanmayı söndürür, ama hâlâ lavın içindeyken değil.
- **Ateş** seni 4 sn boyunca yakar, saniyede 1 hasar. Kıvılcık közleri ve Cürufsürüngen ısırıkları da yakar.
- **Su**: 15 sn'lik havan vardır, sonra saniyede 2 can kaybedersin.
- **Düşüşler** 3 bloktan sonra blok başına 1 hasar verir, zırh bunu yumuşatmaz.

## Nasıl hazırlanmalı

- **Işık.** Her eksende 8 blok içindeki herhangi bir ışık kaynağı düşmanların belirmesini önler: ilerledikçe [[Torch|meşale]] ya da [[Lantern|fener]] koy, arkanda güvenli bir yol bırakırsın.
- **Zırh.** Her zırh puanı yaratık darbelerinden, oklardan, ateşten ve lavdan %4 düşer. Tam bir demir takım %60 düşer. Bkz. [[page:armour|zırh]] ve [[guide:combat|dövüş]].
- **Ateş direnci.** [[FireResistancePotion]] (nötr baz ve magma) 3 dakika boyunca bütün ateş, lav ve magma hasarını durdurur: Ocak'tan önce iç.
- **Su altında nefes.** [[WaterBreathingPotion]] (nötr baz ve [[Kelp|deniz yosunu]]) havanı 3 dakika dolu tutar.
- **Gece görüşü.** [[NightVisionPotion]] (nötr baz ve [[RawGlowfin|çiğ ışıkyüzgeç]]) dünyayı 3 dakika aydınlatır.
- **Su.** Bir [[WaterBucket]] yanmayı söndürür. Suyun değdiği bir lav kaynağı obsidyene, akan lav kırıktaşa döner. Su Kıvılcıkları da öldürür.
- **Dönüş yolunu kazabilecek bir kazma.** Altın ve elmas demir kazma ister; bkz. [[guide:ores|madenler]].
- **Bir yeniden doğma noktası.** İnmeden önce bir uyku tulumu kullan: ölürsen orada geri gelirsin. Bkz. [[guide:health|can]].

Aşağıda, lavın hizasında Köz Ana ininde bekler. Yerini bir [[DepthsCompass]] gösterir. Bkz. [[guide:ember-mother|Köz Ana]].

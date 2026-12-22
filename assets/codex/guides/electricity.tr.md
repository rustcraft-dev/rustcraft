module: rustcraft:electricity
# Elektrik

Elektrik, enerjiyi onu üreten makinelerden kullanan makinelere taşır. Bir [[CombustionGenerator|yanmalı jeneratörde]] yakıt yak ya da onu güneşten, rüzgârdan, sudan ve fırtınalardan al; makinelerine [[PowerCable|güç kablosu]] çek; artanı [[Battery|bataryalarda]] sakla. Onunla [[InductionFurnace|indüksiyon ocakları]] kendi yakıtı olmadan eritir, bir [[Drill|matkap]] dünyanın dibine kadar kuyu kazar, bir [[TeslaCoil|Tesla bobini]] de gece üssünü korur.

Güç watt (W) ile sayılır: bir makinenin her saniye ürettiği ya da kullandığı. Enerji joule (J) ile sayılır: bir bataryanın tuttuğu. Büyük değerler bir önek alır: 1 kW 1000 W, 1 kJ 1000 J'dir. Bir saniye çalışan 1 kW'lık bir makine 1 kJ kullanır.

Makinelerin çoğu bir [[CopperCoil|bakır bobinle]] yapılır: bir demir külçenin çevresinde sekiz bakır tel.

{{recipe CopperCoil}}

## Şebekeler

- Bir yüzden değen elektrikli bloklar bağlıdır: kabloya kablo, makineye kablo, makineye makine. Yanlış yapılacak bir yön yoktur.
- Birbirine bağlı bütün bloklar bir şebeke oluşturur. Şebeke her an üreticilerinin ürettiğini tüketicileri arasında paylaştırır.
- Önce güneş, rüzgâr ve su verir, bedava. Jeneratörler yalnızca kalanı karşılamak ve bataryaları şarj etmek için yakar.
- Tüketicilerin kullanmadığı bataryaları şarj eder. Üreticiler yetmeyince farkı bataryalar kapatır.
- Bataryalar bile yetmeyince her tüketici istediğinin aynı oranını alır ve o kadar yavaş çalışır: şebeke *yetersiz besleniyordur*.
- Hiçbir tüketicinin kullanmadığı, hiçbir bataryanın almadığı bedava enerji kaybolur: türbin yine de döner.
- Şebekesi enerji taşırken bir kablo parlar.
- Bir şebeke çok büyük olabilir ama sonsuz değildir: 32.768 bloğu geçince içinde hiçbir şey akmaz.
- Bir bağlantı hatası yüzünden hiçbir şey patlamaz, yanmaz ya da kırılmaz.

{{recipe PowerCable}}

## Üreticiler

### Yanmalı jeneratör

[[CombustionGenerator]] (1,5 kW): her ocak yakıtını yakar. Aç (sağ düğme) ve yakıtı yuvasına koy ya da yanındaki bir [[Funnel|huni]] beslesin; üstündeki huni ona hiçbir şey vermez. Bir yakıt, ocakta yanacağı her tik için 20 J verir: bir [[Coal|kömür]] 32 kJ tutar, tam güçte yaklaşık 21 saniye. Jeneratör yalnızca şebekesinin kullandığı enerji için yakar, yani bir kömür indüksiyon ocağında, ocaktaki kadar eşya (8) eritir, yalnızca daha hızlı. Yanarken parlar ve tüter.

{{recipe CombustionGenerator}}

### Güneş paneli

[[SolarPanel]] (150 W): gün ışığından güç üretir: öğlen gücünün tamamını, sabah ve akşam daha azını, gece hiç. Yağmur yarıya, gök gürültülü fırtına dörtte bire indirir. Açık gökyüzü ister: üstünde hiçbir blok, cam bile olmamalıdır. Gökyüzünü her 5 saniyede denetler. Öğlen altı panel bir indüksiyon ocağını çalıştırır.

y 1 500'ün üstünde, [[guide:space|Boşluk'ta]] güneş en güçlüdür: güneşi gören bir panel her havada öğle gücünün iki katını, 300 W verir, yeter ki bir gezegen onu gölgelemesin. Güneş'e yakınken daha çok, uzakken daha az verir.

{{recipe SolarPanel}}

### Rüzgâr türbini

[[WindTurbine]] (1,2 kW): yükseldikçe artan rüzgârdan güç üretir: deniz yüksekliğinde (y 62) ya da altında hiç, denizin 64 blok üstünde (y 126) ve daha yukarıda tamamını, yarı yolda yarısını. Orada ne kadar alacağını hava durumu belirler: açık havada gücünün %60'ı, yağmurda %90'ı, gök gürültülü fırtınada %120'si. Yavaş esintiler bunu yarım dakika içinde %20 yukarı ya da aşağı oynatır.

Rotoru, koyarken sana bakan yüzün önünde döner: o yüzün önündeki hücrenin çevresinde 3 blok yarıçapında, köşeleri olmadan 7 blok çapında bir disk. O diski bloklardan ve başka bir türbinin diskinden uzak tut: yan yana iki türbinin arasında 7 blok gerekir. Yoksa rotoru dönemez: türbin yalnızca göbeğini gösterir, hiçbir şey üretmez ve *Engellendi* der. Diskini her 2 saniyede denetler.

{{recipe WindTurbine}}

### Su çarkı

[[WaterWheel]] (en çok 1,28 kW): akan sudan güç üretir. Mili koyarken durduğun yeri gösterir, 3 blok çapındaki çarkı da bu mile dik durur: kanatları çarkın düzleminde, bloğunun çevresindeki 8 hücreye dalar. Akan su tutan her hücre bir, düşen su tutan her hücre iki puan verir; durgun su, yani bir kaynak hiç puan vermez. Bir puan 80 W eder, yani sekiz hücrede de düşen su 1,28 kW verir. Suyunu her 2 saniyede denetler.

{{recipe WaterWheel}}

### Paratoner

[[LightningRod]] (yıldırım başına 500 kJ): yıldırımı yakalar. Gök gürültülü fırtınada, gökyüzünü gören bir paratonerin 64 blok yakınına düşecek bir yıldırım bunun yerine böyle en yakın paratonere düşer (bkz. [[guide:weather|hava durumu]]). 500 kJ'si, bir bataryanın normalde aldığı 2 kW'ı aşarak hemen paratonerin şebekesindeki bataryalara, tutabilecekleri kadar gider; kalanı kaybolur. Bir yıldırım bir bataryayı ve bir başkasının çeyreğini doldurur: bir paratoneri ikisine bağla. Paratoner bir yıldırımdan sonra 5 saniye kor gibi parlar. Üstünde blok olan ya da sinyal alan bir paratoner hiçbir şey yakalamaz.

{{recipe LightningRod}}

## Depolama

[[Battery]] (400 kJ): en çok 2 kW alır ve verir. Önü, ne kadar dolu olduğunu dört çubukla gösterir. Doluyken bir indüksiyon ocağını yaklaşık 8 dakika çalıştırır. Kırılınca şarjını kaybeder.

{{recipe Battery}}

## Makineler

### İndüksiyon ocağı

[[InductionFurnace]] (800 W): yakıtsız bir ocak. Tam güçte bir eşyayı 5 saniyede, 4 kJ ile eritir, ocaktan iki kat hızlı; yetersiz beslenince yavaşlar. Penceresi bir ocağınkidir, yakıtın gireceği yerde bir güç göstergesi vardır. Ocakta olduğu gibi üstündeki huni onu doldurur, altındaki boşaltır; yanındaki huni ona hiçbir şey vermez. Çalışırken parlar.

{{recipe InductionFurnace}}

### Matkap

[[Drill]] (2 kW): altındaki 3×3 sütunu, dünyanın dibine kadar katman katman kazar. Her katmanda önce ortanın çevresindeki sekiz hücreyi, kuzeyden başlayarak saat yönünde, sonra inmeden önce matkap borusu koyduğu ortayı kazar. Bir blok 1 kJ, artı sertliğinin her puanı için 1,5 kJ tutar: toprak 1,75 kJ, taş 3,25 kJ, tam güçte bir buçuk saniye. Bir taş katmanı yaklaşık 15 saniye sürer.

Kazdığı, matkabın üstündeki kaba, yoksa yanındaki birine gider: kuzey, doğu, güney, sonra batı. Orada kap yoksa matkabın üstüne düşer. Matkabı kır, borusu da onunla gider; borunun eşyası yoktur ve hiçbir şey düşürmez.

Tamamını kazamayacağı bir katmanı asla kazmaz. Durur ve nedenini söyler:

- kaplarının hepsi doluysa: *Dolu*;
- suda, lavda ya da su altındaki bir blokta: *Su bastı*;
- ana kaya ya da obsidyen gibi hiçbir şeyin kırmadığı bir blokta: *Kırılmaz blok*;
- sandık, ocak ya da elektrikli makine gibi içinde bir şey tutan bir blokta: *Bir kaba çarptı*;
- bir modun korunan alanı, bir portal ya da patlamaların blok kırmadığı bir dünyanın herhangi bir yeri gibi hiçbir patlamanın kıramayacağı bir yerde: *Korumalı*;
- dünyanın dibinde: *Dibe ulaştı*.

Bir operatör matkapları yasaklayabilir: *drilling* kuralı kapalı olan bir dünyada (*/gamerule drilling false*) bir matkap hiçbir şey kazmaz ve güç istemez: *Bir kural yasaklıyor*.

{{recipe Drill}}

### Tesla bobini

[[TeslaCoil]] (2 kW): bir üssü korur. 2 kJ'lik bir depoyu boşken bir saniyede doldurur. Dolunca, saniyede en çok bir kez, tepesinin 8 blok yakınında gördüğü en yakın düşman yaratığa çarpar: 6 hasar (3 kalp) veren ve hafifçe iten, deposunu harcayan bir ark. Asla bir oyuncuya, köylüye, evcil yaratığa, boss'a ya da bekçiye çarpmaz.

{{recipe TeslaCoil}}

## Gücü uzağa taşımak

### Elektrik direkleri ve havai hatlar

Bir [[PowerPole|elektrik direği]] gücü kablo gibi taşır ve havai hatları tutar. Bir [[WireSpool|tel makarasını]] eline al, önce bir direkte, sonra başka bir direkte kullan: aralarına bir hat asılır ve şebekelerini değiyorlarmış gibi birleştirir. Her hat bir makara harcar.

- İki direk en çok 32 blok uzakta olabilir, hattın yolunda katı bir şey olmamalıdır.
- Bir direk en çok 4 hat tutar. Değen iki direk zaten bağlıdır.
- Bir hattın birleştirdiği iki direkte makara kullan, hat iner: makarasını geri alırsın.
- Bir direği kır, hatları iner, her biri makarasını düşürür.
- Bir hat, iki direğinin yığınları da yüklü olduğu sürece güç taşır.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Devre kesiciler

Bir [[Breaker]] kapalıyken gücü kablo gibi taşır. Açmak ya da kapatmak için kullan (sağ düğme). Bir sinyal, sürdüğü sürece onu açar; sinyal gidince yeniden kapanır, onu elle açmadıysan. Sinyal onu açık tutarken kullanmak yalnızca elle açmayı geri alır. Açık bir devre kesici hiçbir şeyi bağlamaz: şebekesini ikiye böler ve her yan kendi başına çalışır. Üssünün bir bölümüyle kalanı arasına bir tane koy, yanındaki bir kol o bölümü kapatır.

{{recipe Breaker}}

## Sinyal

Elektrik ve sinyal birlikte çalışır:

- Sinyal alan bir üretici ya da makine durur: jeneratör yakmayı bırakır; panel, türbin ya da çark hiçbir şey üretmez; paratoner yıldırım yakalamaz; indüksiyon ocağı eritmeyi, matkap kazmayı, Tesla bobini şarj olmayı ve çarpmayı bırakır. Bir jeneratörün yanındaki [[Lever|kol]] onu kapatır.
- Sinyal alan bir devre kesici açılır.
- Bir batarya durmaz. Arkasında batarya olan bir [[Gauge|sinyal göstergesi]], bir sandığı okuduğu gibi onun ne kadar dolu olduğunu okur: boşken 0, doluyken en çok 15.

## Multimetre

Eline bir [[Multimeter|multimetre]] al ve erişimindeki elektrikli bir bloğa nişan al: sağ üstteki bir kart okuduğunu gösterir.

- Makine: ne olduğu, ne yaptığı, verdiği (+) ya da aldığı (-) güç ve tuttuğu enerji.
- Şebekesi: üretilen, istenen ve verilen güç, bataryalarının tutabileceğine göre depolanan enerji, karşılanma (istenenin verilen oranı) ve kaç üreticisi, deposu, tüketicisi ve iletkeni olduğu.
- Son 30 saniyenin grafiği: üretilenin çubukları ve istenenin işaretleri.

{{recipe Multimeter}}

## Araçta

Bir [[guide:vehicles|aracın]] kendi şebekeleri vardır. Değen elektrikli blokları dünyadaki gibi bağlıdır ve araç yüzerken, giderken ya da uçarken çalışır: kablolar, devre kesiciler, bataryalar, güneş panelleri, yanmalı jeneratörler ve aşağıdaki parçalar. Bir aracın şebekeleri, kabloları değse bile asla dünyanınkilerle ya da başka bir aracınkilerle birleşmez: gücü yalnızca bir gemi fişi, tek yönde, kıyıdan gemiye geçirir.

- Rüzgâr türbinleri, su çarkları, paratonerler, matkaplar, Tesla bobinleri, indüksiyon ocakları, hava yenileyiciler ve kıyı prizleri çevrelerinde dünyayı ister: bir araçta hiçbir şey yapmaz ve *Araçlarda olmaz* derler. Bir tel makarası orada hat germez.
- Araçtaki bir güneş paneli hem araçta hem dünyada üstünde gökyüzü ister. Araç eğildikçe daha az, baş aşağıyken hiç vermez; Boşluk'ta araç nasıl dönerse dönsün öğle gücünün iki katını, bir gezegenin gölgesinde ise hiç vermez.
- Araçtaki bir [[CombustionGenerator|yanmalı jeneratör]] kendi yuvasını değil, aracın deposunu, yani motorlarının yakıtını yakar: onda bir yakıt kullan (sağ düğme), motorda olduğu gibi depoya gider. Araç Yaratıcı modda sürülürken hiçbir şey yakmaz.
- Araçtaki bataryalar dünya kaydedilince şarjını korur, bir kazada kopan batarya da kendininkini.
- Tamamı dünyanın yüklü olmadığı yerde olan bir araç durur, şebekeleri de.

### Elektrik motoru

[[ElectricMotor]] (1 kW): pervaneleri ve tekerlekleri bir [[VehicleEngine|motor]] gibi, ama yakıt yerine araçtaki güçle döndürür. Tahrik ne isterse o kadar, en çok 1 kW çeker, boştayken ya da fren tekerlekleri tutarken hiç çekmez; tam güçte bir motor kadar sert iter. Güç yetersizse o kadar zayıf iter. Yakıtlı ve elektrikli motorlar güçlerini birleştirir: önce yakıtlılar, kalanını elektrikliler verir. İtecek bir şey bulamadığı Boşluk'ta bir pervane hiçbir şey istemez.

{{recipe ElectricMotor}}

### İyon iticisi

[[IonThruster]] (3 kW): aracı yalnızca güçle memesinin tersine iter; bir [[VehicleThruster|iticinin]] üçte biri kadar sert, ne yakıt ne ergol yakar, havaya da ihtiyacı yoktur: Boşluk'ta yerdeki gibi iter. 3 kW'ından gazın istediği kadarını çeker; güç yetersizse daha zayıf iter. Zayıftır; Boşluk'ta ergolsüz, panellerinin güneşiyle yol almak için yapılmıştır: kalkışı [[RocketNozzle|roket memelerine]] bırak. İterken jeti camgöbeği parlar.

{{recipe IonThruster}}

### Gemi fişi ve kıyı prizi

Bir araçtaki [[ShipPlug|gemi fişi]], dünyada duran ve kıyının bir şebekesine bağlı bir [[ShoreSocket|kıyı prizinden]] aracı şarj eder: bir rıhtım, bir iniş pisti, bir istasyon.

- Prizi geminin durduğu yere, kıyının şebekesine koy; fişi de gemiye, gemi bağlıyken önünün prize dayanacağı yere. Bir bloğa dayanarak konan fiş ondan uzağa bakar; priz koyarken sana bakar.
- Fiş, aracı dururken takılıdır: demirliyken ya da saniyede yarım bloktan yavaşken. Bir kez takılınca ancak saniyede bir bloğu geçince çıkar. Çıkıkken *Fişten çekili* der.
- Güç tek yönde, kıyıdan gemiye gider: priz şebekesinden en çok 4 kW çeker, fiş de bunu 8 kJ'lik bir ara depodan geçirerek bir jeneratör gibi araçtaki bataryalara ve makinelere verir. Araçta güneşten sonra, jeneratörler depoyu yakmadan önce gelir. Yolda hiçbir şey üretilmez ya da kaybolmaz. Bataryaları dolu bir gemi hiçbir şey çekmez: priz *Dolu* der.
- Bir priz bir fişi besler. Enerji akarken önleri bir tık sesiyle yanar. Fişten çekilince fiş, ara deposunda kalanı yine de verir.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### Dümende

Bataryalı bir aracın dümeninde, hızlı erişim çubuğunun üstündeki satır hepsinin toplam şarjını ekler ya da boş olduklarını söyler. Araçta elektrik motoru ya da iyon iticisi varsa ve istediklerinin yarısından azını aldılarsa *Güç yetersiz* der: bataryalar bitiyordur.

[[Multimeter|Multimetre]] bir aracın bloklarını dünyadakiler gibi okur: araçta ya da yanında, erişimindeki birine nişan al.

## Bir makine ne der

| Durum | Anlamı |
|---|---|
| Çalışıyor | İşliyor: bir üretici veriyor, bir makine istediğinin hepsini alıyor, bir kablo ya da devre kesici enerji taşıyor. |
| Boşta | Yapacak bir şeyi yok: eritilecek bir şey yok, bir Tesla bobini dolmuş bekliyor, bir üreticinin gücüne kimsenin ihtiyacı yok, bir batarya ne alıyor ne veriyor, bir paratoner yıldırımı bekliyor. |
| Yetersiz besleniyor | İstediğinden azını alan ve o kadar yavaş çalışan bir makine. |
| Sinyalle durduruldu | Sinyal alıyor. |
| Yakıt yok | Yakacak bir şeyi olmayan bir jeneratör. |
| Gökyüzü yok | Üstünde blok olan bir güneş paneli ya da paratoner. |
| Gece | Gece bir güneş paneli. |
| Rüzgâr yok | Deniz yüksekliğinde ya da daha aşağıda bir rüzgâr türbini. |
| Engellendi | Diskinde bir blok ya da başka bir türbinin diski olan bir rüzgâr türbini. |
| Su yok | Milinin çevresinde akan ya da düşen su olmayan bir su çarkı. |
| Dolu | Tutabileceğinin hepsini tutan bir batarya; kapları dolu bir matkap; odası havayla dolu bir [[AirRegenerator|hava yenileyici]]; gemisi artık almayan bir [[ShoreSocket|kıyı prizi]]. |
| Su bastı | Suya, lava ya da su altındaki bir bloğa ulaşan bir matkap. |
| Kırılmaz blok | Hiçbir şeyin kırmadığı bir bloğa ulaşan bir matkap. |
| Bir kaba çarptı | İçinde bir şey tutan bir bloğa ulaşan bir matkap. |
| Korumalı | Hiçbir patlamanın kıramayacağı bir yere ulaşan bir matkap. |
| Dibe ulaştı | Dünyanın dibindeki bir matkap. |
| Şarj oluyor | Enerji alan bir batarya. |
| Boşalıyor | Enerji veren bir batarya. |
| Açık | Açık bir devre kesici. |
| Bağlı değil | Başka hiçbir elektrikli bloğa değmiyor. |
| Şebeke çok büyük | Şebekesi sınırı aşmış: hiçbir şey akmıyor. |
| Araçlarda olmaz | Bir araçta rüzgâr türbini, su çarkı, paratoner, matkap, Tesla bobini, indüksiyon ocağı, hava yenileyici ya da kıyı prizi: çevresinde dünyayı ister ve orada hiçbir şey yapmaz. |
| Bir kural yasaklıyor | *drilling* kuralı kapalı bir dünyada bir matkap. |
| Yalıtılmamış | Yalıtılmış hiçbir odaya üflemeyen bir [[AirRegenerator|hava yenileyici]]: önü kapalı, açık havada ya da delikli bir odada. Güç istemez. |
| Yalnızca araçlarda | Dünyada bir [[ShipPlug|gemi fişi]], [[ElectricMotor|elektrik motoru]] ya da [[IonThruster|iyon iticisi]]: yalnızca bir araçta çalışır, burada hiçbir şey yapmaz. |
| Fişten çekili | Önü hiçbir [[ShoreSocket|kıyı prizine]] dayanmayan bir [[ShipPlug|gemi fişi]] ya da kendisine fiş dayanmayan bir priz. Bir fiş yalnızca aracı dururken takılıdır: demirli ya da neredeyse hareketsizken. |

## Bilmekte yarar var

- Yalnızca yüklü yığınların blokları katılır: yüklenmemiş bir yığına uzanan şebeke, orada duranlar olmadan çalışır.
- Akan su ve lav hiçbir elektrikli bloğu ya da matkap borusunu alıp götürmez: önlerinde bir duvar varmış gibi durur.

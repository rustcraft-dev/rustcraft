# Gündüz, gece ve hava durumu

rustcraft'ta bir gün 20 dakika sürer: 10'u gece, sonra 10'u gündüz. Arada bir gökyüzü yağmur ya da gök gürültülü fırtına için kapanır.

## Gün

Döngü gün batımında başlar:

| Döngünün neresi | Ne olur |
|---|---|
| 0 dk | Gün batımı: gece başlar |
| 5 dk | Gece yarısı |
| 10 dk | Gün doğumu: gündüz başlar |
| 15 dk | Öğlen |
| 20 dk | Yeniden gün batımı |

Yeni bir dünya gün doğumundan 75 saniye sonra başlar, yani ilk günün sana karanlıktan önce 9 dakikadan biraz az bırakır. Bkz. [[guide:first-day|ilk günün]].

Yuvarlak bir dünyada her yerin, gerçek Dünya'daki gibi kendi saati vardır: durduğun yerde öğlenken gezegenin öbür yanında gece yarısıdır ve doğuya gittikçe güneş daha erken doğar. Gece her yerin kendi saatine göre çöker: düşmanlar, yataklar, köylüler ve makineler için. Kutupların yakınında güneş bütün gün alçakta kalır. Uzaydan gezegenin gündüz ve gece yanını görürsün.

## Düşmanlar ne zaman çıkar

Bir düşman belirmek için karanlık bir yer ister:

- açık gökyüzü altında yalnızca gece;
- çatı altında ya da yer altında günün her saatinde;
- ve her eksende 8 blok içinde bir ışık kaynağı ([[Torch]], fener, kamp ateşi, yanan ocak, ateş, lav…) varken asla.

Gece çimende [[mob:Stumpling|Kütükçükler]] belirir, ormanlarda ise bunların yarısı yerine [[mob:Bramble|Böğürtlenler]]. y 110'un üstünde gece doğanların yarısı [[mob:GustOwl|Bora Baykuşu]] olur. [[mob:Drowner|Boğucular]] karanlık istemez: en az 3 blok derin sudan yükselirler, geceleri iki kat sık. Şafakta Kütükçükler yere geri batar. Diğer düşmanlar öldürülene ya da sen uzağa (96 blok) gidene kadar kalır.

Bir gecenin ilk dakikasından şafağa kadar hayatta kalmak *Şafakta Hâlâ Buradasın* başarımını kazandırır, ama gece uyuyarak geçirildiyse kazandırmaz.

## Uyumak

Bir [[Bedroll|uyku tulumunu]] günün her saatinde kullanarak yeniden doğma noktan yap. Gece kullanılırsa uykuya da dalarsın. Çevrimiçi her oyuncu uyuyunca gece hemen biter ve güneş doğar.

{{recipe Bedroll}}

Hangi renk yün kullanırsan uyku tulumu o renkte olur.

## Hava durumu

Yeni bir dünya açık havayla başlar. Sonra hava kendiliğinden değişir:

| Hava | Süresi | Ardından gelen |
|---|---|---|
| Açık hava | 10 ile 100 dk | Yağmur (3'te 2) ya da gök gürültülü fırtına (3'te 1) |
| Yağmur | 5 ile 15 dk | Açık hava |
| Gök gürültülü fırtına | 5 ile 15 dk | Açık hava |

### Yıldırım

Gök gürültülü fırtınada her 3 ile 15 saniyede, bir oyuncudan 16 ile 160 blok uzağa yıldırım düşer. 1500 blok uzaktan görülür ve duyulur. Yıldırım çoğunlukla bir görüntü ve bir sestir: hiçbir şeyi tutuşturmaz. Ama açık gökyüzü altında [[Elytra|köz kanatlarıyla]] süzüleni arar, dört yıldırımdan birinde: çarpma iki kalp yakar ve sağ kalırsan kanatların, tam şarjlı [[StormWings|Fırtına kanatlarına]] dönüşmüş olarak çıkar. Gök gürültülü fırtına, taktığın Fırtına kanatlarını şarj eder, sekiz saniyede dolar.

### Yağmur ve kar

{{table weather.precipitation | {biomes} biyomlarında yağmur yerine kar yağar. | {biomes} biyomlarında hiçbir şey yağmaz. | Başka her yerde yağmur yağar ve yaklaşık y 122'nin üstünde, yüksek zirvelerde yağmur kara döner. | ve}}

Yağmur ve kar yalnızca havanın nasıl göründüğüdür. Etkileri, çöller de içinde olmak üzere her biyomda, bir bloğun üstünde gökyüzünden başka bir şey olmayan her yerde aynıdır.

### Denizde

Açık denizin dalgaları havayla büyür: açık gökyüzü altında yumuşak, yağmurda daha yüksek, gök gürültülü fırtınada bir buçuk bloğa kadar. Rüzgâr da sertleşir ve tekneler sertçe yalpalar, ama dümen dinlemeyi sürdürür. Kıyıya yakın su daha durgundur. Bkz. [[guide:seas|denizler ve adalar]].

### Yağmur ne yapar

Açık gökyüzü altında, yağmur yağarken ya da fırtına varken:

- yanan bir oyuncuyu söndürür, hâlâ lavın içindeysen söndürmez;
- ateş bloklarını söndürür;
- ekinleri sular; ekinler 4 blok içinde su varken olduğu gibi iki kat hızlı büyür. İkisi birden daha hızlı değildir. Bkz. [[guide:farming|tarım]];
- [[mob:Cinderling|Kıvılcıkları]] öldürür, o zaman hiçbir şey düşürmezler;
- bir [[RainCistern|yağmur sarnıcını]] doldurur. Dolu birinde bir [[Bucket|kova]] kullanarak [[WaterBucket|su kovası]] al: çevrede hiç su yokken bile su;
- bir [[Campfire|kamp ateşini]] söndürür. Onu bir meşale, [[Flint]] ya da [[FlintAndSteel]] ile yeniden yak.

## Komutlar

Bir sunucuda bunlar operatör ister; tek oyunculu bir dünyada her zaman kullanabilirsin. Bkz. [[guide:commands|komutlar]].

| Komut | Ne yapar |
|---|---|
| /time set day | Saati sonraki öğlene ilerletir |
| /time set night | Saati sonraki gece yarısına ilerletir |
| /weather clear | Gökyüzünü açar |
| /weather rain | Yağmuru başlatır |
| /weather thunder | Gök gürültülü fırtına başlatır |

Saat yalnızca ileri gider. Komutla ayarlanan bir hava, kendi türünün doğal olanı kadar sürer.

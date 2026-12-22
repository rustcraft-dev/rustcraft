# Trenler

Kıvrılan raylar üstünde kendi demiryolun: hattı döşe, üstüne bir lokomotif ve vagonlarını koy, ateşi yak ve sür. Kara geçip giderken trendeki herkes dolaşır, oturur, uyur ve yemek pişirir. Trenlerin, her zamanki gibi süren [[Rail|raylar]] ve maden arabalarıyla ilgisi yoktur.

## Beş dakikada

- Bir [[TrackLayer|ray döşeyici]] yap ve üstünde [[Rail|ray]] bulundur.
- Ray döşeyici elindeyken hattın başladığı yerde zemine sağ tıkla, ilerle, gitmesi gereken yere sağ tıkla ve yinele.
- Raya, çıkacağı yöne bakacak biçimde bir [[LocomotiveCrate|lokomotif]], hemen arkasına bir [[CoachCrate|yolcu vagonu]] koy. Kendiliğinden bağlanırlar.
- Elinde kömürle [[SteamBoiler|buhar kazanına]] birkaç kez sağ tıkla.
- Oturmak için kabindeki [[VehicleHelm|dümene]] sağ tıkla ve ileri it.

## Rayı döşemek

{{recipe TrackLayer}}

- **Sağ tık** başlangıcı koyar. Ondan sonraki her sağ tık rayı nişan aldığın yere, önceki raydan köşe yapmadan ayrılan tek bir yayla uzatır. Onu döşemeden önce görürsün: döşenebilirken yeşil, döşenemezken kırmızı; nedenini hızlı erişim çubuğunun üstündeki satır söyler.
- **Sol tık** başlangıcı iptal eder. Bir rayın ucuna yakın sağ tıklayarak oradan devam et. Birleştirmek için başka bir rayın ucuna nişan al: bir döngü böyle kapanır.
- **Eğilip sağ tık**, nişan aldığın kesimi söker ve raylarını geri verir. Bir trenin altındaki ray yerinde kalır.
- Bir ray, iki blok uzunluğunda yol döşer. Yaratıcı modda bedavadır.
- Bir kesim en çok %4, yani 100 blokta 4 blok tırmanır; bir virajın yarıçapı en az 24 bloktur. Daha geniş bir viraj için daha uzağa nişan al.
- Rayın altındaki kara kendiliğinden hazırlanır: tepeden yarılarak geçilir, çukur doldurulur, vadinin ya da suyun üstünden ayaklarıyla bir köprü taşır. Bunun için hiçbir şey ödenmez ve hiçbir blok düşmez. Sandıklar ve içinde bir şey tutan diğer bloklar yerlerinde bırakılır: onları kendin kaldır, çünkü tren önlerinde durur.

## Vagonlar

- [[LocomotiveCrate]]: bir kazan ve dümeniyle bir kabin.
- [[CoachCrate]]: bir koridor boyunca koltuklar.
- [[SleepingCarCrate]]: yataklar ve bir ocak.
- [[FreightCarCrate]]: sandıklar.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Bir vagonu bütünü sığacak kadar yer olan bir raya koy. Yavaşça buluşan iki vagon bağlanır ve uçlarındaki kapılardan birinden ötekine yürürsün. Arkasındaki vagonları bırakmak için bir [[Coupler|bağlantıya]] boş elle sağ tıkla.

Bir vagon sıradan bloklardan yapılır: onları kır, başkalarını koy, hepsini yeniden boya. Sandıklar, fıçılar, ocaklar ve yataklar içinde, o giderken de çalışır. Trendeki bir yatakta geceyi uyuyarak geçirirsin ama ölünce oraya dönmezsin: o zamana kadar çok uzakta olacaktır.

### Kendininkini yapmak

- Bir raya bir [[Bogie|boji]] koy: o şimdiden bir blok uzunluğunda bir vagondur. Üstüne ve çevresine inşa et.
- İlkiyle aynı hizaya, birkaç blok ötesine ikinci bir boji koy: vagon artık virajları uzun bir vagon gibi ikisiyle alır.
- Her ucunda, bojilerle aynı hizada bir [[Coupler|bağlantı]], bir trene katılmasını sağlar.
- Bir [[SteamBoiler|buhar kazanı]] ve bir [[VehicleHelm|dümenle]] o bir lokomotiftir.
- En çok beş blok genişliğinde tut, yoksa tünellere sürtünür.

## Sürmek

- **İleri, geri**: gaz bir kademe artar ya da azalır: dört ileri, iki geri.
- **Sol, sağ**: sonraki makasta tutulacak yol.
- **Zıpla**: basılı tuttuğun sürece fren yapar.
- **Eğil**: düdük.
- **Dümeni bırak** (F): koltuktan kalkar.

Her kademe bir hızdır, bir öncekinden saniyede 6 blok fazla. Gaz bıraktığın yerde kalır: ayarla, kalk ve trenin içinde bir tur at. Rayın sonundan, üstündeki bir bloktan ve başka vagonlardan önce kendiliğinden frenler. Dümende kimse yokken virajlarda da yavaşlar.

- **Ateş**: kazan, bir ocağın yaktığı her şeyi yakar. Basıncın yükselmesi yirmi saniye kadar sürer, ateş sönünce düşer. Ne kadar sert çekersen yakıt o kadar hızlı biter.
- **Yük**: bir kazan gücünü bütün vagonlara paylaştırır. Uzun bir trende ya da yokuşta iki tane koy.
- **Virajlar**: viraj ne kadar darsa o kadar yavaş alınır: 48 yarıçapta saniyede 24 blok, 24 yarıçapta 17. Hızlı erişim çubuğunun üstündeki satır seni uyarır. Dümende biri varken bunun dörtte bir üstünde tren raydan çıkar.

## Raydan çıkınca

Raydan çıkan bir tren karada gidebildiği gibi gider ve karşılaştığını kırar. Vagonları hâlâ oradadır: geri koymak için her birine, bir rayın yakınında, ray döşeyiciyle sağ tıkla. *derailing* kuralı kazaları kapatır: */gamerule derailing false*.

## Komutlar

Operatörler için: */track lay 100 left 60 90* yüz blok düz, sonra sola 60 yarıçapında bir çeyrek çember döşer; */track lift* en yakın kesimi söker; */train spawn locomotive* en yakın raya hazır bir vagon koyar, */train remove* da en yakın vagonu kaldırır.

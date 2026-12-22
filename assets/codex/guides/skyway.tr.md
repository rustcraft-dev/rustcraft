module: rustcraft:minigames
# Gökyolu

Gökyolu (*La Haute Voie*), resmî ağın 1 ile 16 oyunculuk bir yarışıdır: bir çayırdan göğe dört bölümde tırmanan, her bölümü hareketlerinden birini isteyen ve her kontrol noktasında daha çok teçhizat veren bir parkur. Lobide Labirent'in adacığında, Labirent'inkinin yanındaki kapısından geç ya da */play skyway* yaz.

## Yarış

- Altın başlangıçtan altın bitişe koş. Açık mavi pedler kontrol noktalarıdır: düşünce ulaştığın son kontrol noktasına, teçhizatıyla dönersin.
- İki kontrol noktası arasında her bölümün dinlenme yerleri, normal çizginin zemininde açık mavi beton kareleri vardır: birine ulaş, düşünce oraya dönersin. Bir dinlenme yeri ne teçhizatını, ne sıranı, ne de kapıları değiştirir.
- Her bölümün başlangıcından kontrol noktasına iki çizgisi vardır: bölümün renginde normal çizgi ve mor renkte, daha zor ve daha hızlı uzman çizgisi.
- Bir raunt en çok 10 dakika sürer. Dövüş, açlık ve düşme hasarı yoktur; inşa edecek ya da kıracak bir şey de yoktur.
- Bir raunt her oyuncuya 2 kırık verir, bitirene 5 daha, raundun en iyi süresine de 10 daha.

## Bölümler ve teçhizat

| Bölüm | Hareketleri | Teçhizatın |
|---|---|---|
| 1. La Piste | Koşarak geçilmeyen boşlukların üstünden kayarak uzun atlamalar, kendini üstüne çektiğin iki bloklu duvarlar, yuvarlanarak inilen düşüşler | Yok: teçhizatın bedenin |
| 2. La Cheminée | Duvarlarını teperek tırmanılan bacalar, buz duvarları | Belinde [[IceAxe|buz kazmaları]] |
| 3. Les Îles crochets | Adacıkların altındaki demir çapalardan sallanmalar, zıplatan mantarlar, bir zipline | Ayrıca [[ChainGrapple]] |
| 4. Le Grand Vol | Sıcağı seni kaldıran mangalların, köz halkalarının üstünden uzun bir süzülüş | Ayrıca [[Elytra|kanatlar]] |

- Her kontrol noktası teçhizatını verir ve bitişe kadar sende kalır: kazmalar ilk kontrol noktasından, kanca ikincisinden, kanatlar üçüncüsünden başlayarak. Her biri kendi aksesuar yuvasına takılır: kazmalar pasif bir yuvaya, kanca aksesuar tuşuyla (V) atılan etkin yuvaya, kanatlar sırta.
- Düşmek kontrol noktanın teçhizatını, tırmanma dayanıklılığını ve kanatların çırpışlarını tam olarak geri verir.
- Hareketler her dünyadakilerdir: kayma, uzun atlama, tepme ve yuvarlanma için [[guide:controls|kontroller]], tırmanış için [[guide:ice-axes|buz kazmaları]] rehberine bak.

## Klasik parkur

- Her bölümün elle yapılmış üç modülü vardır: *skyway-00* ile *skyway-80* adlı 81 parkur. Klasik parkur her sunucuda hep aynıdır, *skyway-53*.
- Her parkurun kendi rekorları ve hayaletleri vardır.
- Bir operatör parkuru ve modüllerini görmek için */skyway*, iki raunt arasında başkasını kurmak için */skyway <0-80>* yazar; sunucu yeniden başlayana kadar o kalır.

## İleri rota

Raundu beklerken **Rota** seçeneğini seç: klasik parkur *Klasik* ya da hiç değişmeyen, çok daha uzun rota *İleri*. On üç aşaması, on iki kontrol noktası ve bitişi vardır; her aşama sana kendi teçhizatını ödünç verir ve onun hareketlerini ister; aşamanın başlığı sana ne ödünç verdiğini ve nasıl kullanıldığını söyler. İleri rotada bir raunt en çok 40 dakika sürer ve kendi rekorları, hayaletleri ve madalyaları vardır.

| Aşama | Teçhizatın | Hareketleri |
|---|---|---|
| 1. Les Haies | Yok: bedenin | Kayarak uzun atlamalar, tırmanıp aşmalar, duvar tepmeleri, yuvarlanmalar |
| 2. Les Ressorts | [[SpringSoles|Yaylı taban]] | Bir zıplamanın yetişmediği çıkıntılara fırlamak için eğil, sonra zıpla |
| 3. Les Rafales | [[GustAnklet|Esinti halhalı]] | Boşlukların üstünden ve basamaklara, havada ikinci bir zıplama |
| 4. La Ruée | [[DashBracer|Atılma bilekliği]], esinti halhalı | Havada baktığın yere bir atılma, daha uzağa yetişmek için ikinci bir zıplama |
| 5. Les Crochets | [[ChainGrapple|Zincirli kanca]], esinti halhalı | Çapadan çapaya sallanmalar, çıkıntılara çekilmeler |
| 6. La Paroi | [[IceAxe|Buz kazmaları]] | Tutunulan, tırmanılan ve boydan boya geçilen buz duvarları, birinden ötekine bir sıçrayış |
| 7. Les Fusées | [[RocketBoots|Roket botlar]], esinti halhalı | Roketlerin itişiyle sekmeler, yakıt bitince de havada bir zıplama |
| 8. Le Soufflet | [[GustBellows|Esinti körüğü]], esinti halhalı | Seni baktığın yerden uzağa üfleyen esintiler: duvarlardan ve basamaklardan yukarı, boşlukların üstünden, bir rüzgâr tünelinin içinden |
| 9. La Plongée | [[DownCape|Kuş tüyü pelerin]], [[AnvilHeels|örs topuklar]] | Kaya perdelerinin altında yavaş, yönlü bir düşüş, iğnelere çakılmalar, uzağa süzülen bir sekme |
| 10. La Lumière | [[LightTether|Işık bağı]] | Düşerken bile uzağa yetişen bir kanca |
| 11. Les Tyroliennes | Zincirli kanca, esinti halhalı | Gökten aşağı üç zipline, havada bir yakalayış, sonunda kanca |
| 12. L’Envol | [[Elytra|Köz kanatları]], roket botlar | Bir iskeleden süzülüş, sıcağı seni bir terasa kaldıran kamp ateşleri, dalışta köz pencereleri, son süzülüşe götüren mantarlar |
| 13. La Couronne | Zincirli kanca, kanatlar, esinti halhalı | Kayarak zıplamalar, tepmeli bir baca, havada zıplamaya bağlanan bir kanca zinciri, bir çekiliş, bir zipline, köz bir taçtan altına süzülüş |

- Zipline'larda kabloyu yakalamak için altında sağ tıkla, bırakmak için eğil: düşerken sonraki kabloyu yakalayabilirsin.
- Düşünce aşamanın kontrol noktasına, teçhizatıyla dönersin.

## Madalyalar

Her parkurun referans koşularından gelen kendi madalya süreleri vardır: her modül bir kez normal çizgisinden, bir kez uzman çizgisinden, oyunun kendi hareketiyle yeniden oynattığı girdilerle koşulur.

| Madalya | Süre |
|---|---|
| Köz | Bütün uzman çizgileri, uç uca koşulmuş |
| Altın | Közden yaklaşık dörtte bir daha yavaş |
| Gümüş | Normal çizgiler, beşte iki daha yavaş |
| Bronz | Normal çizgilerin iki katı |

- Aralık 2026'nın parkuru *skyway-53* köz için 40,5 sn, altın için 51,5 sn, gümüş için 58,5 sn ve bronz için 83 sn ister.
- 81 parkurun hepsinde köz 38 ile 44 sn ister, hiçbir bronz 89 sn'yi geçmez.
- İleri rota köz için 3:42, altın için 4:40, gümüş için 5:13 ve bronz için 7:27,5 ister.

## École de l'Élan

Gökyolu'nun kapısının arkasında, Labirent'in adacığındaki bir terasta, École de l'Élan Gökyolu'nun her hareketini süresiz çalıştırır. Her istasyonun kendi dilinde bir tabelası ve ulaşılacak bir altın bloğu vardır:

| İstasyon | Ne yapmalı |
|---|---|
| Kayarak zıplama | Koş, kaymak için Kay / yuvarlan'a bas ve dört blokluk bir hendeğin üstünden kayarken zıpla |
| Tırmanıp aşma | İki blokluk bir duvara koş: üstüne tırmanırsın |
| Yuvarlanma | Seyir terasından beş blok aşağı in ve yere değerken Kay / yuvarlan'a bas |
| Duvar tepmesi | Dört blokluk bir bacaya duvarlarını teperek tırman |
| Buz kazmaları | Altı blok yüksekliğinde bir buz duvarına tırman |
| Zincirli kanca | Beş blokluk bir hendeğin üstünden bir çapaya asılıp sallan |
| Zıplatan mantar | Seyir terasına zıpla |
| Zipline | Seyir terasının kenarında, direğin yanında kabloya sağ tıkla ve terasın üstünden aşağı kay |
| Süzülme | Küçük bir kuleden yolun üstünden altın halkaya süzül |

- Buz kazmaları, kanca ve kanat istasyonları teçhizatını sana verir. Çıkarken École onları geri alır.
- École'den düşersen kapısına geri dönersin.

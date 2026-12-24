# Komutlar

Komutlar sohbete yazılır: **T**'ye ya da sohbeti eğik çizgi yazılmış olarak açmak için **/** tuşuna bas. Yazdıkça sohbet komut adları, argümanlar ve eşya adları önerir: bir öneriyi **Tab** ile al, aralarında **Yukarı** ve **Aşağı** ile gez. Yanlış olduğunu şimdiden bildiği bir satır, sunucunun vereceği yanıtı gösterir.

## Kim kullanabilir

- **Tek oyunculuda** her komutu çalıştırabilirsin.
- **Bir sunucuda** */list*, */report*, */orders* ve resmî sunucunun komutları (*/party*, */profile*, */workshop*) herkese açıktır. Modların ekledikleri dahil diğer her komut **operatörler** içindir; diğerleri “/… kullanmak için operatör olmalısın” yanıtını alır. Operatör olmak için [[guide:multiplayer|çok oyunculu]] rehberine bak.
- Bir komutun yanıtı yalnızca onu yazana gider.

## Bütün komutlar

- */time set <dawn|day|noon|dusk|night|midnight|hours>*: saatin bunu göstereceği bir sonraki ana ileri atlar; */time add <hours>* saatlerin geçmesini sağlar.
- */give <item> <count> [player]*: sana ya da adını verdiğin oyuncuya eşya verir.
- */gamemode <survival|creative|adventure|spectator>*: kendi oyun modunu değiştirir.
- */spectator*: seni izleyici yapar ya da önceki moduna döndürür.
- */gamerule <rule> [true|false]*: dünyanın bir kuralını açar, kapatır ya da söyler.
- */weather <clear|rain|thunder> [seconds]*: hava durumunu ayarlar.
- */difficulty <peaceful|easy|normal|hard>*: dünyanın zorluğunu ayarlar.
- */locate <place>*: en yakın biyomu, köyü, zindanı, batığı, deniz harikasını ya da mağara biyomunu bulur.
- */tp <x> <y> <z>*: seni bu koordinatlara götürür; */tp <player>* bir oyuncuya götürür.
- */giant <titan|wyrm|behemoth> [size]*: önüne bir dev getirir; */giant kill* en yakınını devirir. Bkz. [[guide:giants|devler]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*: iki köşe arasındaki kutuyu bir blokla ya da *air* ile doldurur; */undo* ve */redo* son düzenlemeni geri alır ve yineler. Bkz. [[guide:architect|Mimar modu]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: blokları elini sürmeden değiştirir (aşağıda İnşa bölümüne bak).
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*: yaratık getirir; */kill <all|hostiles|animals|items|mob|id> [radius] [tame]* onları götürür (aşağıda Yaratıklar bölümüne bak).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: sana ya da bir oyuncuya etki eder (aşağıda Oyuncular bölümüne bak).
- */explode*, */lightning*, */sound*, */title*: gösteri içindir (aşağıya bak).
- */find <block> [radius]*: bir türün en yakın bloğunu söyler, en çok 128 blok uzakta; */seed* dünyanın tohumunu söyler.
- */agent <on|off>*: tek oyunculuda, bilgisayarındaki bir programın, örneğin Claude Code gibi bir yapay zekâ ajanının, sen oynarken dünyanda senin adına davranmasına izin verir: nerede olduğunu görür, blokları okur, inşa eder, komut çalıştırır, sohbete yazar. Her inşası, */undo* ile geri alınan bir düzenlemedir. Sen açana kadar kapalıdır; */agent off* ya da dünyadan çıkmak onu kapatır.
- */claude <message>*: kendi dünyanda Claude ile konuşur; Claude seninle inşa eder, yanında oynar ya da istediğinde kontrollerini alır; tek başına */claude* konularını açar. Bilgisayarında Claude Code gerekir. Bkz. [[guide:claude|Claude]].
- */list*: çevrimiçi oyuncuların adlarını verir. Herkese açıktır.
- */report <player> <reason>*: bir oyuncuyu resmî sunucunun moderatörlerine şikâyet eder. Herkese açıktır.
- */bug [ne ters gitti]*: az önce gördüğün bir hata hakkında bilgisayarın bildiklerini, onu arayacak kişi için saklar: son dakikanın filmi ve sunucu tarafında (tek oyunculuda kendi sunucun) açıldığından beri tüm oyun; bu oyun adım adım yeniden oynatılabilir. Oyun klasöründeki *bug-reports/* içine konur ve hiçbir yere gönderilmez. Herkese açıktır.
- */op <player>*, */deop <player>*: bir oyuncuyu operatör yapar ya da operatörlükten çıkarır.
- */kick <player> [reason]*: bir oyuncunun bağlantısını keser.
- */ban <player> [reason]*, */pardon <player>*: bir oyuncuyu yasaklar ya da yasağı kaldırır.
- */track lay <layout>*, */track lift [all]*, */track list*: demiryolu hattı döşer, söker ya da hatları listeler; */train spawn <car>*, */train remove*, */train list*: en yakın hatta bir vagon koyar, kaldırır ya da trenleri listeler. Bkz. [[guide:trains|trenler]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <player>*: beyaz listeyi yönetir.
- */transfer <player> <host:port>*: bir oyuncuyu başka bir sunucuya gönderir.
- */vehicle <spawn|save|anchor|remove|list> [name]*: önünde bir plandan araç oluşturur, en yakınını plan olarak kaydeder, demirler ya da serbest bırakır, kaldırır ya da listeler. Bkz. [[guide:vehicles|araçlar]].
- */station list*, */station tp <station>*, */station found <name> <low|polar|fixed>*, */station unlink <station>*: yörünge istasyonlarını listeler, seni birine götürür, bir tane kurar ya da ipini bırakır. Bkz. [[guide:orbital-stations|yörünge istasyonları]].
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*, */disaster stop*, */disaster list*: bir afet çağırır, durdurur ya da neyin kasıp kavurduğunu söyler. Bkz. [[guide:disasters|afetler]].
- */orders*, */orders take <number>*, */orders drop <number>*: sana en yakın köy panosunun siparişleri. Herkese açıktır. Bkz. [[guide:trading|ticaret]].
- */reload*: içerik dosyalarını yeniden okur: bloklar, eşyalar, tarifler, yaratıklar.
- */packs*: oyunun paketleri, dünyada hangilerinin açık olduğu, sürümleri ve modlarının durumu; */modules*: dünyada açık ve kapalı olan resmî modüller ve dünyanın deneyimi.
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*: iki köşe arasındaki kutuyu, bir paketle dağıtılmak üzere kayıtlı harita olarak oyun klasöründeki *saved_maps/* içine yazar.
- */party*, */profile*, */workshop*: resmî sunucuda (aşağıya bak).

*<açılı parantez>* içindeki sözcükler zorunludur; *[reason]* atlanabilir. *a|b* sözcüklerden biri demektir.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

Sayı zorunludur ve 0'dan büyük bir tam sayı olmalıdır. Eşyalar komutu yazan sana ya da ardından adını verdiğin oyuncuya gider: */give oak_log 64 Alice*. Envanterine sığmayan en çok 36 yığın daha ayaklarının dibine düşer; bunun ötesi kaybolur ve yanıt kaç tane olduğunu söyler.

### Eşya adları

Bir eşyanın adı, küçük harflerle ve boşluk yerine alt çizgiyle yazılmış İngilizce adıdır: [[OakLog]] *oak_log*, [[IronIngot]] *iron_ingot* olur. Büyük küçük harf fark etmez, *OakLog* da çalışır. Sen yazdıkça sohbet adları önerir.

Birkaç eşyanın komut adı, gördüğün addan farklıdır:

{{table commands.renamed | Eşya | Komut adı}}

Bütün eşyalar [[page:items|eşyalar sayfasındadır]].

## /time

*/time set day* (ya da *noon*) bir sonraki öğleye, */time set night* (ya da *midnight*) bir sonraki gece yarısına, *dawn* ve *dusk* saat 6 ve 18'e atlar; bir sayı günün bir saatidir: */time set 7.5*. */time add 3* üç saatin geçmesini sağlar. Saat, durduğun yerinkidir: yuvarlak bir dünyada her yerin kendi saati vardır (bkz. [[guide:weather|gündüz, gece ve hava durumu]]). Saat asla geri gitmez ve bir sunucuda zaman herkes için değişir.

## /weather

*/weather clear*, */weather rain* ya da */weather thunder* o havayı kendiliğinden süreceği kadar ya da söylediğin saniye kadar (*/weather rain 600*) başlatır, sonra döngü her zamanki gibi sürer. Bütün dünya için geçerlidir.

## /gamemode

*/gamemode creative*, */gamemode survival* ya da */gamemode adventure* yalnızca kendi oyun modunu değiştirir. Büyük küçük harf fark etmez. Uçarken yaratıcıdan çıkmak seni yere indirir. */spectator* seni izleyici yapar: blokların içinden görünmeden uçar, hiçbir şeye dokunmazsın; yeniden yazılınca önceki modunu geri verir. Bkz. [[guide:game-modes|oyun modları]].

## /gamerule

*/gamerule hunger false* dünyanın bir kuralını kapatır, *true* yeniden açar; */gamerule hunger* durumunu söyler. Yeni bir dünyada *keep_inventory* dışındaki her kural açıktır, Kurallar paneli başka türlü ayarlamadıysa; dünya kaydedilince kuralları da saklar.

- *hunger*: yemek azalır. Kapalıyken dolu kalır.
- *natural_regen*: can kendiliğinden geri gelir. Kapalıyken yalnızca iksirler iyileştirir.
- *fall_damage*: düşüşler can yakar.
- *mob_spawning*: yaratıklar kendiliğinden gelir. Kapalıyken onları yalnızca çağırma yumurtaları getirir.
- *item_drops*: kırılan ya da öldürülen şey eşyalarını, ölenler kendininkileri düşürür. Kapalıyken hiçbir şey düşmez, ölenler envanterini korur.
- *keep_inventory*: varsayılan olarak kapalıdır. Açıkken ölenler envanterini ve deneyimini korur; kırılan ya da öldürülen şey yine düşürür: */gamerule keep_inventory true*.
- *daylight_cycle*: gün geçer. Kapalıyken günün saati durur.
- *weather*: hava kendiliğinden değişir. Kapalıyken olduğu gibi kalır.
- *pvp*: oyuncular birbirine zarar verebilir.
- *combat*: oyuncuların silahlarıyla nasıl dövüştüğü, *crossed* (çapraz kılıçlar, varsayılan) ya da *classic* (klasik): */gamerule combat classic*. Klasik eski kuralları korur: aceleci darbeler, zıplayarak kritik vuruşlar, her darbeden sonra dokunulmaz bir an ve bir kalkanı düşüren balta.
- *derailing*: virajda fazla hızlı sürülen bir tren [[guide:trains|raylarından]] çıkar ve önüne geleni kırar. Kapalıyken raylarda kalır.

Her hareket ailesi için bir kural vardır; resmî ağın oyunları bunları kendileri için ayarlar (parkur pistinde tırmanıp aşma yok, arenadan atılan bir oyuncuyu kurtaran hiçbir şey yok):

- *sliding*: kayma, ondan çıkan uzun atlama ve yuvarlanma. Kapalıyken Kay / yuvarlan hiçbir şey yapmaz ve sert bir iniş hemen can yakar.
- *mantling*: bir ya da iki blok yüksekliğindeki çıkıntıya tırmanılır. Kapalıyken çıkıntı seni durdurur.
- *wall_kicking*: havada bir duvara karşı Zıpla, duvardan teper.
- *gliding*: kanatlar açılır. Kapalıyken açılmaz, süzülen kanatlar da katlanır.
- *flapping*: kanatların güçleri: çırpışlar, [[StormWings|Fırtına kanatlarının]] atılışı, [[VeilWings|Peçe kanatlarıyla]] asılı kalma ve binilen bir vivernin kanat vuruşları. Kapalıyken kanatlar yalnızca süzülür, vivern de süzülerek iner.
- *grappling*: zincirli kancanın ya da ışık bağının kancası takılır. Kapalıyken atılmaz, atılmış zincir de bırakılır.
- *ziplining*: oyuncular zipline'lara asılır. Kapalıyken kablo tutulmaz, asılı olan bırakır.
- *bouncing*: zıplatan mantarlar seni yeniden yukarı fırlatır. Kapalıyken şapkaları yalnızca düşüşü karşılar.
- *blinking*: esir rünleri (esir adımı, yükselen sütun ve esir köprüsü). Kapalıyken hiçbir rün kullanılamaz; zaten çıkmış bir sütun ya da köprü süresini tamamlar.
- *climbing*: [[IceAxe|buz kazmaları]] duvarlara saplanır. Kapalıyken saplanmaz, tırmanan da bırakır.
- *air_jumping*: [[GustAnklet|Esinti halhalı]] havada bir kez daha zıplatır. Kapalıyken havada Zıpla'ya basmak bunu yapmaz.
- *rocketing*: [[RocketBoots|Roket botlar]] havada Zıpla basılı tutulurken iter. Kapalıyken hiçbir şey itmez.
- *slow_falling*: [[DownCape|Kuş tüyü pelerin]] Zıpla basılı tutulurken düşüşü yavaşlatır. Kapalıyken yavaşlatmaz.
- *charged_jumping*: [[SpringSoles|Yaylı taban]] yerde Eğil basılı tutulurken bir zıplama yükler ve sekmeyi yükseltir. Kapalıyken zıplama düz bir zıplamadır.
- *slamming*: [[AnvilHeels|Örs topuklar]] havada Eğil'e basınca çakılır. Kapalıyken çakılmaz.
- *gusting*: [[GustBellows|Esinti körüğü]] aksesuar tuşuna basınca üfler. Kapalıyken hiçbir şey üflemez.
- *dashing*: [[DashBracer|Atılma bilekliği]] aksesuar tuşuna basınca atılır. Kapalıyken atılmaz.
- *jetpacking*: [[Jetpack|jetpack]] ağırlığının az olduğu yerde iter ve frenler. Kapalıyken hiçbir şey itmez.
- *magnetising*: [[MagneticBoots|mıknatıslı botlar]] seni sürüklenip değdiğin şeye tutar. Kapalıyken hiçbir şey tutmaz ve bırakır.
- *auto_stepping*: dokunmatik kontrollerle bir bloğa zıplamadan çıkarsın. Kapalıyken zıplarsın.
- *finger_aiming*: dokunmatik kontrollerle bloklara parmakla nişan alınabilir. Kapalıyken herkes nişangâhla nişan alır.

## /difficulty

*/difficulty peaceful*, *easy*, *normal* ya da *hard* dünyanın zorluğunu ayarlar. Barışçıl, bir sonraki tikte her düşman yaratığı kaldırır. Zorluğun düşmanların hasarını nasıl değiştirdiği [[guide:combat|dövüş sayfasındadır]].

## /locate

*/locate* bir türün sana en yakın yerini bulur ve koordinatlarıyla uzaklığını yanıtlar, örneğin “En yakın köy 412 -880 konumunda, 976 blok uzakta”. Arama biraz sürebilir; yanıt bitince gelir.

| Komut | Ne bulur | Hangi koordinatları verir |
|---|---|---|
| */locate biome <biome>* | 4096 blok içinde bir biyom | Bir sütununu (X ve Z) |
| */locate village* | 4096 blok içinde bir köy | Merkezini (X ve Z) |
| */locate ruin* | 2048 blok içinde bir harabe | Kapısını (X, Y ve Z) |
| */locate crypt* | 2048 blok içinde bir mezar | Kapısını (X, Y ve Z) |
| */locate sanctuary* | 2048 blok içinde bir mabet | Kapısını (X, Y ve Z) |
| */locate temple* | 4096 blok içinde bir gömülü tapınak | Girişini (X, Y ve Z) |
| */locate fortress* | 4096 blok içinde bir yıkık kale | Girişini (X, Y ve Z) |
| */locate sunken_city* | 4096 blok içinde bir batık şehir | Girişini (X, Y ve Z) |
| */locate shipwreck* | 2048 blok içinde bir batık | Sandığını (X, Y ve Z) |
| */locate drowned_town* | 4096 blok içinde bir sular altında kasaba | Yerini (X, Y ve Z) |
| */locate ship_graveyard* | 4096 blok içinde bir gemi mezarlığı | Yerini (X, Y ve Z) |
| */locate blue_hole* | 4096 blok içinde bir mavi delik | Yerini (X, Y ve Z) |
| */locate barrier_reef* | 4096 blok içinde bir set resifi | Yerini (X, Y ve Z) |
| */locate sargasso_sea* | 4096 blok içinde bir sargasso denizi | Yerini (X, Y ve Z) |
| */locate lush_caves* | 2048 blok içinde yemyeşil mağaralar | İçlerinde bir nokta (X, Y ve Z) |
| */locate crystal_caves* | 2048 blok içinde kristal mağaralar | İçlerinde bir nokta (X, Y ve Z) |
| */locate basalt_galleries* | 2048 blok içinde bazalt galerileri | İçlerinde bir nokta (X, Y ve Z) |
| */locate limestone_halls* | 2048 blok içinde kireçtaşı salonları | İçlerinde bir nokta (X, Y ve Z) |
| */locate glowworm_grottoes* | 2048 blok içinde ateşböceği mağaraları | İçlerinde bir nokta (X, Y ve Z) |

- Yemyeşil mağaralar, kristal mağaralar ve bazalt galerileri yalnızca derin dünyalarda bulunur.
- Köysüz ya da zindansız oluşturulmuş bir dünya, hiç olmadığını yanıtlar.
- Deniz harikaları yalnızca yeni denizlere sahip dünyalarda bulunur. Bkz. [[guide:seas|denizler ve adalar]].
- Köylerin ve zindanların içinde ne olduğu için [[guide:structures|yapılar]] rehberine bak.

### Biyom anahtarları

*/locate biome* bir biyomun anahtarını alır, örneğin */locate biome jungle*. Bir modun eklediği biyom ad alanıyla yazılır, *mymod:name* gibi; temel oyununkiler de *rustcraft:jungle* biçiminde yazılabilir.

{{table commands.biomes | Biyom | Anahtar}}

## /tp

*/tp 412 70 -880* seni oraya, ayakların 70 yüksekliğinde olacak şekilde götürür: tam sayı bir X ya da Z, bloğunun ortasıdır. *~* olarak yazılan bir koordinat bulunduğun yerdir, *~10* ya da *~-10* oradan o kadar blok ötesi: */tp ~ ~50 ~* seni 50 blok yükseltir. Zeminin üstünde bir yükseklik seç, yoksa içine düşersin; */locate* yanıtındaki koordinatlar iyi bir başlangıçtır.

*/tp Alice* seni Alice'in durduğu yere götürür, bir duvarda yürüyorsa duvara da; boşluklu bir ad tırnak içine yazılır: */tp "Bad Guy"*.

## İnşa

Bu komutlar blokları [[guide:architect|Mimar modu]] gibi, ama onun araçları olmadan değiştirir: her biri */undo* ile geri alınan tek bir düzenlemedir. Koordinatlar */tp* için olduğu gibi *~* ile yazılabilir.

- */fill 0 64 0 10 70 10 stone hollow*: bloktan sonra, bu sırayla ve istersen her biri: doldurulan hücreler (*solid*, *hollow*, *walls*, *outline*), şekil (*cuboid*, *cylinder*, *sphere*) ve değişebilecek hücreler (*all*, hiçbir şey tutmayanlar için *empty*, bir şey tutanlar için *blocks*).
- */setblock ~ ~ ~5 oak_door@south*: tek bir blok koyar; bir kapı ya da yatak bütün olarak gelir.
- */replace 0 64 0 10 70 10 stone glass*: bir kutudaki bir türün her bloğunu başkasıyla değiştirir; *air* iki tarafta da olur.
- */copy 0 64 0 10 70 10*, sonra */paste 40 64 0 90 skip_air*: bir kutuyu kopyalar, sonra en alt köşesi orada olacak şekilde serer; 90, 180 ya da 270 derece döndürülür, *skip_air* dersen boş hücreleri atlanır. */cut* kopyalar, sonra boşaltır.
- */stack 0 64 0 10 70 10 east 3*: bir kutuyu *north*, *south*, *east*, *west*, *up* ya da *down* yönünde üç kez yineler.
- */blueprint save hut 0 64 0 10 70 10* bir kutuyu oyun klasöründe saklar, */blueprint load hut* onu herhangi bir dünyada */paste* için hazır kopyalar, */blueprint list* adlarını verir.

Bir blok */give* içindeki gibi adlandırılır; yönü varsa bir *@* işaretinden sonra yazılır: *oak_stairs@north*. Virgülle ayrılmış birkaçı bir karışım yapar: *stone,stone,cobblestone* üçte iki taştır.

## Yaratıklar

- */summon sheep*: nişan aldığın yere ya da hemen önüne bir koyun. */summon wolf 3 ~ ~ ~10 tame*: on blok güneyde üç evcil kurt. *baby* yavru yapar, *still* durduğu yerde tutar. Aynı anda en çok 64; boss'lar kendi yollarıyla, devler */giant* ile gelir.
- */kill hostiles*: 64 blok ya da verdiğin yarıçap içindeki düşman yaratıkları götürür: */kill sheep 20*. *items* yerde duranları temizler. Boss'lar, binicisi olan binekler ve evcil yaratıklar kalır; yanıt kaçının neden esirgendiğini söyler. Kendi evcil yaratıklarını da götürmek için türünü yaz ve *tame* ekle: */kill wolf 8 tame*. Başka oyuncularınkiler hep kalır. Claude'un okuyabildiği bir yaratık kimliği yalnızca o yaratığı götürür.

## Oyuncular

- */effect swiftness 60 2*: etki, saniyesi, seviyesi ve senin için değilse bir oyuncu: */effect swiftness 60 2 Alice*. */effect clear* hepsini bitirir.
- */heal*: bütün canı ve yemeği geri verir.
- */clear dirt*: senden bir eşyayı alır, */clear all* taktığın aksesuarlar dışında her şeyi.
- */enchant sharpness 3*: elindeki eşyayı büyüler, seviye söylemezsen en yüksek seviyesinde.
- */spawnpoint*: bir yatakta uyuyana kadar ölünce buraya dönersin; başka bir yer için */spawnpoint 0 64 0*.

## Gösteri için

- */explode ~ ~ ~20 6*: orada bu güçte bir patlama; TNT'ninki 4, en çok 12. */undo* onu onarmaz.
- */lightning ~10 ~*: bir sütunun en yüksek bloğuna yıldırım düşürür.
- */sound mob/sheep/cry1*: çevrendeki oyunculara bir ses çalar, istersen 0 ile 4 arası bir ses düzeyiyle.
- */title The gates open | at midnight*: her ekranda bir başlık, *|* işaretinden sonra da altında bir satır gösterir.

## Resmî sunucuda

Bunlar herkese açıktır ve yalnızca resmî sunucuda çalışır.

- */party invite Alex*: Alex'i grubuna davet eder; Alex */party accept* ile yanıtlar. Davet eden liderdir: lider bir portaldan geçince bütün grup aynı oyuna gider. */party list* grubu gösterir, */party leave* gruptan çıkar, lider de bir üyeyi */party kick* ile atabilir.
- */profile*: profilini açar: seviyen, kırıkların ve rekorların.
- */workshop*: kozmetiklerin Atölyesi'ni açar; */workshop buy <cosmetic>*, */workshop equip <cosmetic>* ve */workshop unequip <kind>* aynı işi sohbetten yapar.

## /list

*/list* çevrimiçi oyuncuları alfabetik sırayla yanıtlar: “2 oyuncu çevrimiçi: Alex, Steve”. Herkes çalıştırabilir.

## /report

Resmî sunucuda */report Alex insults in the chat*, çevrimiçi olması gereken Alex hakkında moderatörlere bir şikâyet gönderir; gerekçe zorunludur, en çok 200 karakter. Herkes saatte birkaç kez çalıştırabilir. Başka yerde yalnızca resmî sunucuda kullanılabildiğini yanıtlar. Her sunucuda sohbet, bir oyuncudan 10 saniyede en çok 5 mesaj alır.

## Operatör komutları

Bunlar adanmış bir sunucuda kimin oynayabileceğini yönetir.

- */op Alex*, */deop Alex*: Alex'i operatör yapar ya da operatörlükten çıkarır.
- */kick Alex too loud*: Alex'in bağlantısını keser; Alex “Sunucudan atıldın: too loud” yazısını görür.
- */ban Alex griefing*: Alex'in bağlantısını keser ve ondan sonra gerekçesiyle birlikte girişini reddeder. */pardon Alex* yasağı kaldırır.
- */whitelist on* ve */whitelist off*: açıkken yalnızca beyaz listedeki oyuncular ve operatörler katılabilir. */whitelist add Alex*, */whitelist remove Alex* ve */whitelist list* onu yönetir.

Adlar büyük küçük harfe bakılmadan karşılaştırılır. */kick* dışında oyuncunun çevrimiçi olması gerekmez. Boşluk içeren bir ad tırnak içine yazılır: */ban "Bad Guy"*. Bir realm'de üyeler bunun yerine Realm'ler sekmesinden yönetilir ve yalnızca */kick* çalışır.

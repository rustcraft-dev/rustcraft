# Çok oyunculu

Başkalarıyla oynamanın dört yolu var. Onları ayıran, dünyanın hangi makinede çalıştığıdır:

| Oynama yolu | Dünyanın çalıştığı yer | Başkaları nasıl katılır |
|---|---|---|
| **Dünyamı arkadaşlara aç** | Senin bilgisayarın | Bir kodla |
| **Sunucu** | Onu işletenin makinesi | Bir adresle |
| **Realm** | Sen ve üyelerin için rustcraft'ın makineleri | Sahibi seni ekler |
| **Resmî sunucu** | Herkes için rustcraft'ın makineleri | Tek tıkla |

İlki dışında hepsine ana menüdeki **Çok oyunculu** ekranından ulaşılır; iki sekmesi vardır: *Sunucular* ve *Realm'ler*. Herkesi alan sunucular hesap istemez; diğer üçü için rustcraft hesabı gerekir.

## Adın ve kostümün

Hesabın yoksa Player adıyla oynarsın; tek oyunculu dünyaların, giriş yapmış ol ya da olma, envanterini ve konumunu saklar. Giriş yapınca diğer oyuncular hesabının adını görür. Ana menüde adını taşıyan düğme hesabını açar.

Ana menüdeki modelin altında duran **Kostüm** düğmesi, oyunla gelen kostümlerden birini seçer; değiştirmek hesap ister. Kendininkini giymek için Kostüm ekranı açıkken pencereye 64x64 bir PNG bırak. Diğer oyuncular, içe aktardığın da olsa kostümünü görür.

## Bir sunucuya katılmak

1. **Çok oyunculu** ekranını, sonra *Sunucular* sekmesini aç.
2. **Sunucu ekle**'ye (Ctrl+N) bas, bir ad ve adresini yaz: portlu ya da portsuz bir sunucu adı ya da IPv4 adresi, örneğin play.example.com ya da 10.0.0.2:8000. Port yoksa 8000 kullanılır.
3. Sunucuyu seç ve **Katıl**'a (Enter) bas.

Her sunucu durumunu gösterir: oyuncularıyla (3 / 20 gibi) ve gecikmesiyle *Çevrimiçi*, *Çevrimdışı*, *Bilinmeyen sunucu*, *Hatalı adres* ya da *Uyumsuz* (oyunun başka bir sürümü). Çevrimdışı görünen bir sunucuya yine de katılabilirsin: yalnızca durum portunu gizliyor olabilir. Yukarı ve Aşağı oklarıyla sunucu seç, Del ile kaldır, F5 ile listeyi yenile, Esc ile geri dön.

Sunuculara yalnızca IPv4 üzerinden ulaşılır.

### Katılamayınca

| Mesaj | Ne yapmalı |
|---|---|
| "…" sunucusuna ulaşılamıyor | Sunucu 10 saniye içinde yanıt vermedi. Çalıştığını ve iki UDP portunun da açık olduğunu denetle. |
| "…" başka bir sürüm çalıştırıyor | Sunucuyla aynı rustcraft sürümüyle katıl. |
| "…" dolu | Sunucuda başka bir oyuncuya yer yok. Sonra yeniden dene. |
| "…" seni reddetti | Çoğu zaman senin adını taşıyan bir oyuncu zaten sunucudadır: hesabına giriş yap ya da sonra yeniden dene. |
| Adın kabul edilmiyor | Sunucu, oynadığın adı reddetti. |
| "…" bağlantısı koptu, "…" durdu | Sunucu yanıt vermeyi bıraktı ya da kapandı. |
| "…" bağlantısı kesildi | Sunucu seni çıkardı ve nedenini söylüyor: atıldın, yasaklandın ya da beyaz listesinde değilsin. |

## Hesaplar

Tek başına ya da herkesi alan bir sunucuda oynamak için hesap gerekmez. Oyun hesabı yalnızca bir şey ona ihtiyaç duyunca ister: resmî sunucuya ya da bir sunucuya katılırken, arkadaşları açarken ya da kostümünü değiştirirken. O zaman hesap penceresi giriş yapmanı ya da hesap oluşturmanı sağlar ve istediğin şeye devam eder. Onu ana menüde adını taşıyan düğmeden de açabilirsin:

- **Hesap oluştur**: 3 ile 20 arası harf, rakam ya da _ içeren bir kullanıcı adı ve en az 10 karakterlik bir şifre. Oyun sonra **bir kez kurtarma kodu** gösterir. Onu bir yere yaz: şifreni unutursan hesabına dönmenin tek yolu odur.
- **Giriş yap**: bir oturum, son kullanımından sonra 90 gün sürer. Launcher ve rustcraft.dev aynı hesaba giriş yapar.
- **Şifreni mi unuttun?**: kullanıcı adın, kurtarma kodun ve yeni bir şifre.
- **Çıkış yap**, aynı pencereden.

Herkesi alan bir sunucuda, giriş yapınca ve yapmayınca iki ayrı oyuncusundur; her birinin kendi envanteri ve konumu vardır.

## Arkadaş davet etmek

Tek oyunculu bir dünya, telefonun 4G'sinde olduğu gibi hiçbiriniz port açamasa bile en çok 4 arkadaş alır.

- Dünyanın oyun menüsünde **Arkadaşlar** ekranını aç ve **Dünyamı arkadaşlara aç** seçeneğini etkinleştir: K7Q-4PM gibi bir kod alırsın, **Kodu kopyala** onu kopyalar. Onu kapatmak ya da dünyadan çıkmak daveti bitirir.
- Arkadaşların Çok oyunculu ekranında **Bir arkadaşa katıl**'a basar ve kodu yazar.
- Dünya senin bilgisayarında kalır: yalnızca sen oynarken vardır. Koda sahip herkes katılabilir, onu yalnızca arkadaşlarına ver.

## Realm'ler

Realm, rustcraft'ın sen ve üyelerin için çalışır tuttuğu bir dünyadır: sen yokken bile oradadır. Giriş yaptıktan sonra *Realm'ler* sekmesi sahibi ya da üyesi olduğun realm'leri listeler. Ne sunucuya ne de açık porta ihtiyacın var.

- **Katıl**, durmuş bir realm'i başlatır, en çok bir dakika bekler ve katılır. Bir realm'i her üye başlatabilir.
- Yalnızca sahibi, operatörler ve üyeler katılabilir. Sahibi oyuncuları kullanıcı adıyla ekler (**Üyeler**), onları operatör ya da yeniden üye yapar ve çıkarır.
- **Realm oluştur** (ad, isteğe bağlı tohum, oyun modu, zorluk, dünya türü) yalnızca bu hak verilmiş hesaplar içindir; rustcraft'ın sunucularını işletenlere sor.
- **Durdur**, realm'i kaydedip durdurur. **Sil** onu listenden çıkarır; dosyaları 30 gün saklanır.
- 10 dakika boyunca kimsenin oynamadığı bir realm kendiliğinden kaydedilir ve durur. rustcraft aynı anda 3 realm çalıştırır: hepsi doluysa sonra yeniden dene.

## Resmî sunucu

*Sunucular* sekmesinin en üstündeki **Resmî sunucu**, herkese açık mini oyun sunucusudur: önce rustcraft hesabına giriş yap. Bulutların üstünde yeşil bir ada olan **Le Brasier**'ye varırsın; zıplatma pedleri seni her oyunun adacığına götürür ve geri getirir, oyunun adı adacığın yükseklerinde süzülür. Her adacıkta oyununun portalı vardır; ev sahibine sağ tıklarsan oyunun kartını gösterir. Bir portaldan geç ya da */play <game>* yaz.

**Bir arkadaşla.** */party invite <name>* yaz; arkadaşın */party accept* yazar. Davet eden liderdir: lider bir portala girince bütün grup aynı oyuna gider. Bekleme odasında herkesin */start* yazması geri sayımı atlar, sonuçlardaki **Yeniden oyna** da sizi bir arada tutar.

**Profilin.** **J**'ye bas ya da */profile* yaz: seviyen, kırıkların ve rekorların.

**Yapay zekâ oyuncuları.** Çevrimiçi az kişi olunca yapay zekânın yönettiği oyuncular oyunları doldurabilir ve Le Brasier'yi canlandırabilir. Ödül kazanmazlar ve hiçbir sıralamada görünmezler; senin ödüllerin değişmez.

| Oyun | İki kişiyle |
|---|---|
| Replika | Kendi alanında beş modeli kopyala; en iyi toplam kazanır. |
| Duvar | Duvarlardan yan yana sakının; iki raunt kazanan oyunu alır. |
| Çöküş | Ayağının altında ufalanan kar zeminlerde yukarıda kal, üç raunt. |
| Labirent | Parkurda birbirinizin hayaletine karşı yarışın. |
| Geçit | Boşluğun üstüne köprü kur ve rakibinin kalesine atla; 5'e ilk ulaşan kazanır. |
| Kafes | Rakibini aşağı düşür ya da ortayı tut; 7 raundun çoğunu alan kazanır. |
| İniş | Uçurum'a birlikte inin ve ganimetle geri tırmanın. |
| Bed Wars | Yatağını koru, satıcından alışveriş yap, karşıya köprü kur ve onlarınkini kır; üsse karşı üs, bir düello. |
| Skyblock | Boşluğun üstünde L biçiminde bir çimenden adanı büyüt: üretecin kırıktaşı, görevler ve göğün siparişleri; en yüksek seviye kazanır. |

## Kendi sunucunu çalıştırmak

Windows ve Linux için sürüm arşivi oyunu ve adanmış sunucuyu yan yana taşır: bin/rustcraft-server (Windows'ta bin\rustcraft-server.exe). data klasörünü bin'in yanında tut. Onu bir terminalden başlat:

**rustcraft-server --world survival --op YourName**

--op seçeneği seni ilk operatör yapar. Sonra güvenlik duvarında **iki UDP portu** aç ve yönlendiricide yönlendir: oyun portu (varsayılan 8000) ve sunucu listesine yanıt veren bir sonraki (8001). Oyuncular senin adresinden ve oyun portundan katılır.

Sunucuyu Ctrl+C ile durdur: dünyayı ve oyuncuları kaydeder, sonra çıkar. Dünya ayrıca her 60 saniyede ve bir oyuncu ayrılınca kaydedilir.

### Sunucu seçenekleri

rustcraft-server --help hepsini listeler. Tohum, dünya türü, oyun modu ve zorluk yalnızca dünya oluşturulurken geçerlidir: var olan bir dünya kendininkileri korur.

| Seçenek | Varsayılan | Ne yapar |
|---|---|---|
| --port <port> | 8000 | Oyunun UDP portu. Sunucu listesi durumu port + 1'den sorar. |
| --world <name> | default | saves/<name> içinden yüklenecek dünya, yoksa oluşturulur. |
| --seed <number> | rastgele | Yeni bir dünyanın tohumu. |
| --world-type <type> | default | Yeni bir dünya için: default, large-biomes, archipelago ya da single-biome. |
| --biome <key> | | single-biome bir dünyanın biyomu, örneğin plains. |
| --game-mode <mode> | survival | Yeni bir dünyanın oyuncularının oyun modu: survival ya da creative. |
| --difficulty <level> | normal | Yeni bir dünya için: peaceful, easy, normal ya da hard. |
| --max-players <count> | 64 | Aynı anda en çok kaç oyuncu, 1 ile 64 arası. |
| --max-render-distance <chunks> | 64 | Bir oyuncunun isteyebileceği en büyük görüş mesafesi. Yüksek değerler sunucuya bellek harcatır. |
| --op <name> | | Sunucu başlamadan bu oyuncuyu operatör yapar. Yinelenebilir. |
| --auth <mode> | offline | offline herkesi verdiği adla alır; hub yalnızca rustcraft hesabına giriş yapmış oyuncuları alır. |
| --public-address <host[:port]> | | Oyuncuların katılmak için yazdığı adres. --auth hub ile gerekir. |
| --game-folder-path <path> | aşağıya bak | Sunucunun kayıtlarını ve listelerini tuttuğu yer. |

Oyun klasörü kayıtları ve listeleri tutar. Varsayılan olarak Linux'ta ~/.local/share/rustcraft, Windows'ta %APPDATA%\rustcraft, macOS'ta ~/Library/Application Support/rustcraft klasörüdür. Her dünya saves/ altında bir klasördür.

### Docker ile

Her sürüm sunucunun bir imajıyla gelir. Dünya birime yazılır:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

İmaj adından sonraki argümanlar varsayılan --world world --port 8000 yerine geçer, örneğin --world survival --seed 42 --max-players 8 --op Alice. Günlük kayıtları docker logs'a gider, docker stop da çıkmadan önce dünyayı kaydeder.

## Operatörler ve izinler

Adanmış bir sunucuda, modların komutları da içinde olmak üzere her komut operatörler içindir; yalnızca /list, /report, /orders ve resmî sunucunun komutları herkese açıktır. Başkaları “/… kullanmak için operatör olmalısın” yanıtını alır. Tek oyunculuda her zaman operatörsün. Komutlar [[guide:commands|komutlar sayfasında]].

- /op <player> ve /deop <player> bir oyuncuyu operatör yapar ya da operatörlükten çıkarır.
- /kick <player> [reason] bir oyuncunun bağlantısını keser, oyuncu nedenini görür. /ban <player> [reason] ayrıca /pardon <player> yazılana kadar onu içeri almaz.
- /whitelist on yalnızca beyaz listedeki oyuncuların ve operatörlerin katılmasına izin verir. /whitelist add, remove ve list onu yönetir; /whitelist off yeniden herkesi içeri alır.

Adlar büyük küçük harfe bakılmadan karşılaştırılır. Boşluklu bir ad tırnak içine yazılır: /kick "Bad Guy". Sunucu listeleri oyun klasöründe ops.ron, banned.ron ve whitelist.ron olarak tutar. Sunucu kapalıyken ops.ron içine ["name"] yazarak da birini operatör yapabilirsin.

--auth hub ile başlatılan bir sunucuda listeler ad değil hesap tutar: bir operatör adını değiştirse de operatör kalır. Bir **realm**'de üyeleri ve operatörleri sahibi Realm'ler sekmesinden yönetir; orada /op, /deop, /ban, /pardon ve /whitelist yalnızca bunu söyler. /kick yine çalışır.

## Oyuncular neyi paylaşır

- **Saat ve hava durumu** herkes için aynıdır. /time ve /weather onları bütün sunucu için değiştirir.
- **Zorluk** dünyaya aittir.
- **Oyun modu** her oyuncuya aittir: /gamemode yalnızca seninkini değiştirir. Yeni oyuncular dünyanın oyun modunda başlar.
- **Uyumak**: bir gece ancak çevrimiçi ve hayatta olan her oyuncu (bir mini oyunun izleyicileri dışında) aynı anda bir [[Bedroll|uyku tulumunda]] uyursa atlanır; sohbet uyuyanları sayar, her biri zıplayarak ya da eğilerek sabahtan önce kalkabilir. Her oyuncunun kendi yeniden doğma noktası vardır.
- **Envanter, konum, deneyim ve başarımlar** her oyuncunun kendisinindir; dünya onları adıyla (hesap isteyen bir sunucuda hesabıyla) saklar.
- **Diğer oyuncularla dövüşmek**: darbeler, oklar, arbalet cıvataları ve fırlatılan baltalar diğer oyunculara zarar verir; dünya kuralı *pvp* kapalıysa vermez (varsayılan olarak açıktır).
- **Sohbet**: T'ye bas, yaz ve Enter'a bas. Çevrimiçi her oyuncu okur; bir komutun yanıtı yalnızca onu yazana gider.

Her oyuncu görüş mesafesini 1 ile 64 yığın arasında, Ayarlar > Görüntü'den ya da O ve P ile seçer. Bir sunucu daha azını verebilir, en çok --max-render-distance kadar; Görüntü sekmesi bunu söyler.

## Discord

Resmî Discord sunucusu bir tık uzakta, ana menünün altındaki *discord* bağlantısında. Bilgisayarında Discord açıkken oradaki profilin rustcraft oynadığını ve menülerde mi, tek başına mı, çok oyunculuda mı yoksa resmî sunucuda mı olduğunu gösterir. Gizlemek için: **Ayarlar**, **Arayüz**, “Discord durumu”.

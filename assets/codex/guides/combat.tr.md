# Dövüş

Bir darbe tam hasarını ancak silahın yeniden dolduğunda verir. Savuruşlar arasında bekle, kritik vuruş için düşerken vur, yaratıkların karşılığını da zırhla kalkan karşılasın. Bütün silahlar [[page:weapons|silahlar sayfasında]], bütün zırh parçaları [[page:armour|zırh sayfasında]] listelenir.

## Yakın dövüş

Erişimindeki bir yaratığa vurmak için sol tıkla. Kılıç, [[Spear]], topuz ve [[Dagger]] yalnızca vurur: yatak dışında hiçbir bloğu kırmaz. Bir darbenin hasarı dört adımda oluşur:

1. **Silahın hasarı**: çıplak elle ya da silah olmayan herhangi bir şeyle 1, artı her Keskinlik seviyesi için 1.
2. **Etkiler**: [[effect:Strength]] seviye başına 3 ekler, [[effect:Weakness]] seviye başına 2 götürür, ama asla 1'in altına inmez.
3. **Dolum**: tam dolu bir darbe hepsini verir, hemen savrulan bir darbe yalnızca beşte birini. Arada, dolumun karesiyle artar: yarı dolum %40 verir.
4. **Kritik vuruş** sonucu 1,5 ile çarpar. Her darbe en az 1 hasar verir.

### Silahlar ve dolum

Düğmeyi basılı tutmak, silah yeniden dolar dolmaz bir daha savurur. Başka bir eşyaya geçmek dolumu sıfırdan başlatır. Çıplak el 0,4 sn'de dolar.

{{table combat.melee | Silah | Hasar | Dolum | Saniyede hasar | Darbe başına aşınma | Dayanıklılık | Yok | Hiç aşınmaz}}

Kılıçlar 4, baltalar 6, diğer aletler 2 hasar verir; taş ya da bronz için 1, demir için 2, elmas için 3 eklenir; tahta ve altın bir şey eklemez. Kazma, aynı vuran kürekle çapanın da yerine geçer.

### Kritik vuruşlar

En az %90 dolmuşken ve sen **düşerken** (havada, aşağı inerken; uçmuyor, yüzmüyorken) vurulan darbe kritiktir: **x1,5 hasar**. Zıpla, sonra inerken vur.

### Süpürmeler

En az %90 dolmuşken ve sen **yerdeyken** vurulan bir kılıç darbesi süpürür de: hedefin 2 blok yakınında ve önünde duran diğer her yaratık hasarın üçte birini (en az 1) alır.

### Erişim ve geri itme

- Yaratıklara gözlerinden **3 blok**, **mızrakla 5 blok** uzağa kadar erişirsin.
- Tam bir darbe yaratığı saniyede 6 blokla geri savurur, aceleci bir darbe bunun yarısıyla. Topuz 2,2 kat uzağa savurur.
- Vurduğun bir yaratık 0,5 sn boyunca yeniden hasar alamaz, vurduğun bir hayvan da 5 sn boyunca kaçar.
- Başka bir oyuncuya vurulan darbe, ekranının onu gösterdiği yere göre değerlendirilir, en çok 300 ms geriye: ekranda vurduğun oyuncuyu ping'in yüzünden ıskalamazsın. Hasar alıp almadığı, kalkanla savuşturup savuşturmadığı ya da bir önceki darbeden hâlâ korunup korunmadığı ise şu anki duruma göre belirlenir; o zamandan beri bir duvarın arkasına ya da erişiminin dışına çıkmış bir oyuncuya vurulmaz.
- Sunucunun onayladığı bir darbe görüntüyü bir an tutar; kritik bir darbede, düşürülen bir kalkanda ya da öldüren darbede daha uzun. Vurulan yanda da kıvılcımlar çıkar: beyaz, kritik darbe için altın, kalkanın durdurduğu darbe için mavi, düşürülen kalkan için tahta kıymıkları. Yediğin bir darbe, yönünü nişangâhın çevresinde kırmızı bir işaretle gösterir. Her silah savrulurken vınlar ve namlusunun izini takımının renginde bırakır, her darbe de indiği zırhın sesini verir.
- [[mob:Stumpling]] kabuğuyla önden gelen darbeleri savuşturur. Bir balta savunmasını 4 saniyeliğine kenara iter, ayrıca baltalar ona hasarlarının 1,5 katını verir.

### Silahların aşınması

İsabet eden her darbe kılıcı, topuzu ya da [[Dagger|hançeri]] 1, diğer her aleti 2 aşındırır: silah olarak kullanılan balta ya da kazma iki kat hızlı aşınır. Mızrak ve fırlatma baltası hiç aşınmaz. Aşınan silahları [[Anvil|örste]] onar (bkz. [[page:enchanting|büyüleme ve örs]]).

## Çapraz kılıçlar

/gamerule combat kuralı oyuncuların nasıl dövüşeceğini seçer: **crossed** (çapraz kılıçlar, varsayılan) ya da **classic** (klasik). Yukarıdakilerin hepsi klasik kurallardır; bir operatör klasiği seçmedikçe her dünyanın kullandığı çapraz kılıçlarda silahlar şöyle dövüşür.

### Ritim

- Aceleci darbe yoktur: bir tık yalnızca silah yeniden dolduğunda, her zaman tam hasarla vurur. En çok 0,15 sn erken gelen bir tık saklanır ve olabildiği anda vurur.
- Nişangâhın altındaki dolum göstergesi dolunca 0,25 sn **altın** rengine döner: o pencerede vurulan darbe zincirlenir. Zincirin üçüncü darbesi bir **bitiriştir**: rakibinin görebildiği 0,12 sn'lik bir hazırlığı vardır, iki kat uzağa ve yukarı savurur, daha uzun sersemletir ve bir sonraki darben 0,2 sn daha bekler.
- 0,25 sn düştükten ya da zıpladıktan sonra havada vurulan darbe **hava darbesidir**: x1,25 hasar. Zıplayarak kritik vurmak artık yoktur.

### Tutulan darbe

Silahının tutulan darbesini yüklemek için düğmeyi 0,26 sn basılı tut; namlu herkes için altın gibi parlar. 0,44 sn yükledikten, yani toplam 0,7 sn tuttuktan sonra bırak, silah dolmuşsa vurur (aşağıdaki Silahlık bölümüne bak; kılıç **hamle yapar**: yerde bir buçuk blokluk bir eskrimci adımı, sonra ağır bir darbe, x1,35 hasar, saniyede 8 blokla savurma, 45 duruş; havada bırakırsan hamle yapılmaz). Daha erken bırakırsan yalnızca ilk darbe vurmuş olur. Yüklerken savunmanı kaldırmak bir **aldatmadır**: 15 duruşa mal olur.

Yüklerken, mızrak dışında, hızının yaklaşık üçte ikisiyle yürürsün. Silahın elinde geri çekilir, nişangâhın altındaki gösterge kehribar rengiyle dolar; yük tamamlanınca gösterge altına döner, silah titrer ve bir tık sesi duyulur. Tıkın nişan aldığın bloğu kırıyorsa, ağaçtaki balta gibi, kazarsın ve hiçbir şey yüklenmez.

### Savunma ve savuşturma

- **Savunmanı** kaldırmak için kılıç, mızrak ya da hançerle, yedek elinde kalkan yokken kullanma düğmesini basılı tut: hemen kalkar, ön yarından gelen her darbenin **hasarını yarıya indirir**, o darbeler seni sersemletmez ve hızının üçte biriyle yürürsün. Atışları durdurmaz.
- Bir darbeden **0,17 sn ya da daha az** önce kaldırılan savunma **kusursuz savuşturmadır**: hasar yine yarıdır, ama duruş kaybı yoktur, altın bir parıltı ve bir çınlama olur, sana vuran da 0,6 sn sendeler. 1,1 sn içinde ona vuracağın sonraki darbe bir **karşı darbedir**: x1,5 hasar.
- Kalkan hasarın tamamını durdurur. O da hemen kalkar ve yarısı kadar duruş kaybeder. Kusursuz savuşturması kimseyi sendeletmez, ama bir oku geldiği yöne geri yollar.
- Yaratıklara karşı da savunma darbeyi yarıya indirir, kalkan durdurur; kusursuz savuşturma yaratığı yeniden vurmadan önce bekletir.

### Duruş

Duruşun 100 puandır ve dolu olmadığı sürece dolum göstergesinin altında görünür. Savunmanın karşıladığı her darbe onu azaltır: düz bir darbe 18, bitiriş 30, hamle 45, yarma 35, dalış ya da bir yaratığın ağır darbesi 40; balta 1,6 kat fazla, kalkanda ise yarısı kadar götürür. İki balta yarması tam bir savunmayı kırar: başka hiçbir silah bunu iki darbede yapamaz. 0,9 sn savunmasız kaldıktan sonra saniyede 28 geri gelir. 0'da **savunman kırılır**: 0,95 sn sendelersin, 1,3 sn içinde sana vurulan darbe bir karşı darbe olur ve duruşun 55'e döner. Bu, bir kalkanın düşürüldüğü 5 saniyenin yerini alır.

### Sersemleme

Başka bir oyuncunun vurduğu oyuncunun dokunulmaz olduğu bir an yoktur: bunun yerine **sersemler**; düz bir darbeden sonra 0,23 sn, bitirişten sonra 0,52 sn, tutulan darbeden sonra 0,48 sn. Sersemlemişken ya da sendelerken vuramaz, savunamaz, kayamaz ve yavaş hareket eder. Zincirdeki her darbe bir öncekinden %15 az hasar verir (x0,85, x0,72...), hedef yeniden yere basana ve sersemliği geçene kadar. Yaratıkların darbeleri, düşüşler ve ateş hâlâ dokunulmaz bir an bırakır.

### Canlı geri itme

- Bir darbe, itişini zaten yaptığın hareketin yerine koymaz, ona **ekler**: rakibine doğru koşmak itişin bir kısmını götürür, havada üst üste gelen darbe daha uzağa savurur. Düz bir darbe yaklaşık bir çeyrek fazlasıyla bir blok, bitiriş yaklaşık dokuz blok savurur. Eğilmek artık onu yarıya indirmez.
- Savrulurken savruluşu bükmek için bir yön tut: o yönde beşte bir daha uzağa, tersine beşte bir daha kısa, yana doğru ise biraz o yana uçarsın.
- **Toparlanma**: savrulurken inmeden 0,22 sn'den az önce kayma ve yuvarlanma tuşuna bas; tuttuğun yöne bir yuvarlanmayla hemen ayağa kalkarsın, sersemliğin geçer, darbe zinciri biter ve 0,22 sn dokunulmaz olursun. Dizlik gerekmez. Düşüşü de yarıya indirir, ama düşüşü hiçbir şeyin yumuşatmadığı Geçit'te değil.
- **Duvara çarpma**: saniyede 6,5 bloktan hızlı bir duvara savrulursan (bitiriş, tutulan darbe, topuz) toz ve kıymık içinde duvara yapışırsın: 0,65 sn yerdesindir, ne kıpırdayabilir ne vurabilirsin ve 1,1 sn içinde yiyeceğin sonraki darbe bir karşı darbe olur. Darbelerinin duvara savurduğu yaratıklar da çarpar: bir an kıpırdamadan yatar ve sonraki darbenden x1,5 alırlar.

### Momentum vuruşları

- **Momentum**: rakibine doğru koşarken vurulan darbe %30'a kadar daha sert vurur ve daha uzağa savurur: yürürken hiç, ona ne kadar hızlı gidersen o kadar çok, saniyede 16 bloktan itibaren tamamı (yokuş aşağı kayış, Fırtına kanatlarının atılışı, kancanın sallanışı). Bir duvar tepmesinden sonraki 0,4 sn içindeki darbe en az %15 kazanır. %10 ya da daha çok kazanan bir darbe sıcak közler saçar ve daha tok bir ses çıkarır. Kılıcın hamlesi kendi adımıdır, fazladan bir şey kazanmaz.
- **Sıyrılma**: yerde, elinde kılıç, balta, mızrak, topuz ya da hançer varken kayma ve yuvarlanma tuşu tuttuğun yöne, hiçbir şey tutmuyorsan geriye 3 blok (hançerle 2) adım attırır ve 0,15 sn boyunca hiçbir oyuncunun darbesi sana değmez. Savunmadayken sıyrılabilirsin, sersemlemişken sıyrılamazsın; 0,65 sn'de bir kez. Kayma tozlukları takılıyken koşarak tuşa basmak yine kaydırır. Aksesuar gerekmez; kaymanın yasak olduğu yerde sıyrılma da yasaktır.
- **Süpürme**: bir oyuncuya kayarak çarpmak ayaklarını yerden keser, her kayışta bir kez: 2 hasar, havaya kalkar ve 0,4 sn sersemler.
- **Dalış**: havada, yerden en az bir buçuk blok yüksekte, eğilmeyi basılı tutup yakın dövüş silahıyla tıkla: saniyede 24 blokla dümdüz aşağı dalarsın. İndiğin yerde bir şok dalgası 2,8 blok içindeki her oyuncuyu ve yaratığı sarsar: silahının hasarının x1,2'si (demir kılıçla 7), savunmadan 40 duruş, 0,56 sn sersemlik, yukarı ve uzağa savurma. Hiçbir savunma onu kusursuz savuşturamaz. Sonra 0,26 sn toparlanırsın; vuramaz, savunamaz, sıyrılamazsın. Düz yerden bir zıplama dalmak için fazla alçaktır.

### Silahlık

Her silahın kendi dokunuşu, tutulan darbesi, dalışı ve kullanma düğmesi vardır:

- **Kılıç**: hafif, hafif, bitiriş; tutulunca hamle. Yerde vurulan tam bir darbe, hedefin yanındaki ve önündeki oyuncuları da süpürür: her birine üçte biri.
- **Balta**: tutulunca **yarma** (x1,25 hasar, 35 duruş, baltanın ağırlığıyla 56): ikisi tam bir savunmayı kırar. Dalışı yere vuruştur ve savunmayı darbeleri kadar azaltır. Kullanma düğmesi savunmak yerine **kancalar**: karşındaki kaldırılmış bir savunma ya da kalkan 1,5 sn kenara çekilir, 2,5 sn'de bir kez.
- **Mızrak**: dokunuşlar 5 bloğa erişir; tutulunca, hasarı rakibe doğru hızınla artan bir **hücum**: saniyede 13 blokta iki katına kadar (koşarken bir buçuk kat). Dalışı bir **pikedir**: 2 blok içinde x1,5 hasar. Uzun savunması ona vuranı geri iter.
- **Topuz**: 2,2 kat uzağa savuran yavaş darbeler; tutulunca, ayaklarının 3 blok çevresindeki her oyuncuyu ve yaratığı sarsan bir **deprem** (x0,8 hasar, yukarı savurur), yalnızca yerdeyken. Dalışı yükseldikçe daha sert **ezer**: bir buçuk bloktan sonra düşülen blok başına %10 fazla, en çok iki katı. Savunması yoktur (kalkan yine kalkar), ama savuruşu boyunca ayakta kalır: yüklemeye başlamandan darbesinden 0,35 sn sonrasına kadar yediğin darbeler canını yakar, ama seni ne sersemletir ne savurur.
- **[[Dagger]]**: hızlı (0,3 sn), hafif ve **arkadan iki kat sert**: rakibinin tam arkasının 60° içinden gelen darbe. Tutulunca **fırlatılır**: indiği yerde x1,5 hasar verir ve yeniden alınmak üzere olduğu gibi oraya düşer. Dalışı kılıcınkidir, sıyrılması 2 blok adım atar.
- **Elde kalkan**: dokunuş **kalkanla vurur**: az hasar, bir itiş ve rakip 0,25 sn sendeler.
- **Çıplak el**: dokunuş **iter**: 1 puan ve bir rakibi kenardan atmaya yetecek büyük bir itiş.

### Seyirciler için

- **Düello çubukları**: iki oyuncu birbirine 8 blok içinde, dövüşlerine kimse karışmadan 3 saniye boyunca karşılıklı vurduysa ekranın üstüne çubuklar gelir: her birinin adı, canı ve duruşu, bir de zincirlediği darbeler (2'den itibaren, aralarında en çok 1,5 sn olacak şekilde). Son alışverişten 4 saniye sonra giderler. Kendi düellonu, yoksa izlediğin oyuncununkini, o da yoksa 32 blok içindeki en yakınını görürsün.
- **Öne çıkanlar**: ekranın solunda 4 saniye duran bir satır, kimin kime ne yaptığını yazar: 1,5 sn içinde karşı darbeyle yanıtlanan bir kusursuz savuşturma, kırılan bir savunma, duvara bir çarpma, bir dalış ve bir dışarı atma (kenardan vurulup 4 blok düşen oyuncu). İçinde olduklarını, izlediğin oyuncununkileri ve 32 blok içindekileri görürsün.
- **Düello kamerası**: bir mini oyunun izleyici kamerası düellodaki bir oyuncuyu izlerken iki dövüşçüyü yandan kadraja alır, kusursuz bir savuşturmadan sonra bir an yaklaşır ve öldüren darbede yavaşlar.
- **Ölüm kamerası**: başka bir oyuncu seni yenince, ölüm ekranından önce son 3 saniyeyi onun gözünden yeniden görürsün. Atlamak için zıpla ya da tıkla.
- **[[mob:TrainingDummy|Antrenman Mankeni]]**: Yaratıcı modda çağırma yumurtasından çıkan, asla düşmeyen ve hızlı erişim çubuğunun üstünde her darbenin hasarını ve altın pencerenin ritmini nasıl tuttuğunu söyleyen bir manken. Savunmanı ve savuşturmanı çalışmak için ona yavaşça karşılık verdirmek istersen eğil ve sağ tıkla.
- **Düello**: Kafes'in bekleme odasındaki **Kurallar: Düello** seçeneği iki kişilik bir oyunu çapraz kılıçlarla bir düelloya çevirir: 3 raundun çoğunu alan kazanır; seni düşürecek geri itme yok, ele geçirilecek merkez yok, can geri gelmez ve her raundu ayakta kalan son kişi ya da süre bitince canı daha çok olan kazanır. Yan paneli her oyuncunun kazandığı düelloları sayar.

## Menzilli silahlar

Germek için kullanma düğmesini (sağ tık) basılı tut, atmak için bırak.

### Yay

Bir [[Bow]] 1 saniyede tam gerilir; 0,15 sn'den önce bırakılırsa hiçbir şey atmaz. Ok saniyede en çok 42 blokla uçar ve bir eğriyle düşer. Her Yay Gücü seviyesi 1 hasar ekler. Her atış bir [[Arrow]] harcar ve yayı 1 aşındırır. Gererken hızının %40'ıyla yürürsün.

{{table combat.arrows | Germe | Ok hasarı}}

### Arbalet

[[Crossbow]] 1,25 sn'de dolar ve yalnızca tam doluyken atar. [[Bolt|Cıvatası]] her zaman **11 hasar** verir ve üçüncüsünde durmadan önce 2 yaratığı deler.

### Fırlatma baltası

[[ThrowingAxe]] en çok 0,6 sn geriye alınır ve fırlatılır: hızlı atışta 4, tam atışta 8 hasar. Yeniden alınmak üzere olduğu gibi yere düşer. Yakın dövüşte bir balta temposuyla 5 vurur.

### Sıçrama iksirleri

[[SplashPoisonPotion]], [[SplashSlownessPotion]] ve [[SplashWeaknessPotion]] fırlatma baltası gibi atılır (tam atış 0,6 sn) ve indikleri yerde patlar. Kendileri hasar vermez: 4 blok içindeki herkes etkiyi alır, merkezde tamamını, kenarda yarısını. Bkz. [[page:alchemy|simya]].

Oklar, cıvatalar ve fırlatılan baltalar yaratıklar gibi oyunculara da vurur, bir kalkan onları durdurur. Yaratıcı modda atış mühimmat harcamaz.

## Kalkan

[[Shield|Kalkanı]] kaldırmak için kullanma düğmesini basılı tut. Kalkması 0,25 sn sürer; kalkmışken yarı hızda yürürsün ve koşamazsın.

- Yatay düzlemde ölçülen **ön yarından** gelen her darbeyi ve atışı durdurur.
- Durdurduğu hasar kadar aşınır (darbe başına en az 1): toplam 336 puan.
- Bir [[mob:Roller|Yuvarlak'ın]] hücumu ya da [[mob:EmberMother|Köz Ana'nın]] darbesi onu 5 saniyeliğine düşürür.
- Yalnızca **bir eldeyken** işler: ana elde ya da ana el kılıç, balta, mızrak, topuz, hançer tutarken veya boşken **yedek elde**; böylece hem dövüşür hem korunursun. Hızlı erişim çubuğunda başka bir yerde bırakılırsa hiçbir şey yapmaz.
- Binekteyken, yay gererken ya da yemek tutarken kaldırılamaz.

## Zırh

Her zırh puanı bir darbenin **%4**'ünü emer. Herhangi bir parçadaki her Koruma seviyesi %1 daha ekler. Zırh puanları 20'ye kadar sayılır, toplam da asla %90'ı geçmez. Tam puanın altında kalan emilim sonraki darbeye aktarılır, yani uzun vadede azalma tam hesaplanır.

{{table combat.armour | Malzeme | Miğfer | Göğüslük | Tozluk | Botlar | Tam takım | Emilen | Deri | Bronz | Demir | Elmas}}

Dört parçasında da Koruma III olan tam bir elmas takım bir darbenin 76 + 12 = %88'ini emer.

### Dayanıklılık

Zırhın azalttığı her darbe, giydiğin her parçayı 1 aşındırır.

{{table combat.durability | Malzeme | Miğfer | Göğüslük | Tozluk | Botlar | Deri | Bronz | Demir | Elmas}}

### Zırhın azaltmadıkları

Zırh yaratıkların darbelerini ve attıklarını, okları, ateşi ve lavı emer. Düşüşe, boşluğa, boğulmaya, açlığa ya da zehre karşı **hiçbir şey** yapmaz. Bkz. [[guide:health|can ve açlık]].

## Düşman yaratıklar ve zorluk

Dünyanın zorluğu düşmanların ne kadar sert vurduğunu değiştirir. **Barışçıl**'da hiç düşman yoktur. **Kolay** bir darbeyi kabaca yarıya indirir (yarısı artı 1), **Zor** yarısı kadar daha ekler. Yer altında, zorluk uygulanmadan önce, Derinlikler'de doğan bir düşman 1,5 kat, Ocak'ta doğan iki kat güçlüdür (bkz. [[guide:depths|derinlikler]]).

{{table combat.strikes | Yaratık | Kolay | Normal | Zor}}

Yüzeyde tek bir darbenin zırhtan önceki hasarı, can puanı olarak (kalp başına 2). Her yaratık [[page:creatures|yaratıklar sayfasında]] anlatılır.

## Deneyim

Öldürdüğün bir yaratık bir deneyim küresi bırakır. Yalnızca düşmanlar, [[mob:Mossback]] ve balıklar deneyim verir: diğer hayvanlar ve köylüler vermez. Derinlikler'de doğan düşmanlar 1,5 kat, Ocak'ta doğanlar iki kat verir.

{{table combat.experience | Yaratık | Deneyim}}

Deneyimi [[EngravingTable|oyma masasında]] ve [[Anvil|örste]] harca.

## Binekte savaşa girmek

Bir [[mob:Horse|ata]], [[mob:Donkey|eşeğe]] ya da [[mob:Mule|katıra]] binerken, bir yaratığın sana yönelttiği her darbenin yukarı yuvarlanan yarısını bineğin, kalanını sen alırsın: 3'lük bir darbe bineğe 2, sana 1 hasar verir. Eyerdeyken kalkan kaldırılamaz. Bkz. [[guide:animals|evcilleştirme, çiftleştirme ve binme]].

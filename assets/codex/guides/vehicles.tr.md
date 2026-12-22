# Araçlar

Tekneler, arabalar, uçaklar ve hava gemileri blok blok yapılır, sonra fizikle hareket eder: bir araç gövdesinin ittiği suda yüzer, tekerleklerinde gider, kanatlarında uçar. İçine her blok girebilir; onu yürüten birkaç parçadır.

## Bir araç yapmak

1. Başlamak istediğin yere bir [[VehicleCore|araç çekirdeği]] koy: dünyanın ızgarasından ayrılır ve tek bloklu bir araç olur; sen inşa ederken düşmesin diye çapası atılıdır.
2. Ona ve üstüne konan bloklara dayayarak blok koy: onlar dünyanın değil, aracındır. Herhangi bir blok gibi kırılırlar.
3. Sürücünün oturacağı yere bir dümen koy: aracın ilerisine bakar.
4. Çapayı kaldırmak için çekirdeği (sağ düğme) boş elle ya da bir aletle kullan: araç düşer, yüzer ya da yuvarlanır. Çapayı olduğu yere atmak için yeniden kullan. Zinciri duyarsın ve hızlı erişim çubuğunun üstündeki bir satır hangisi olduğunu söyler. Elinde blok varken sağ düğme, her bloktaki gibi onu çekirdeğe dayayarak koyar.

Her parça üretilir: eşya tarayıcısı nasıl olduğunu gösterir. Yaratıcı modda */vehicle spawn* önünde hazır bir araç çıkarır: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* ya da *airship*. */vehicle save <name>* sana en yakın aracı plan olarak saklar, */vehicle spawn <name>* onu yeniden çıkarır.

## Parçalar

| Parça | Ne yapar |
|---|---|
| Dümen | Sürücünün koltuğu; aracın ilerisi onun baktığı yerdir |
| Motor | Pervanelere ve tekerleklere güç verir; daha çok motor, daha çok güç. Yakıt yakar |
| Pervane | Baktığı yönde, havada iter, suda dört kat sert; bir motor ister |
| Tekerlek | Yerde döner, dingili baktığı yöndedir; ortanın önündekiler yön verir. Onları alt katmanın köşelerine koy: gövdeyi yerden biraz yukarıda tutarlar |
| Kanat | Üstünden hava ya da su akınca kaldıran ve dengeleyen düz bir levha |
| Flap | Sürücünün çevirdiği bir kanat: durduğu yere göre irtifa dümeni, kanatçık ya da istikamet dümeni |
| Balon | Havada kaldırır ve aracın yüksekliğini korur |
| İtici | Motorsuz, baktığı yönde sertçe iter; yakıtı iki kat hızlı yakar |
| Jiroskop | Aracı dik tutar ve dikey ekseninde döndürür |

Elinde bir parça tutarken sana en yakın araç nasıl hareket edeceğini gösterir: kütle merkezi (altın), ilerisi (beyaz), her pervanenin (yeşil) ve iticinin (turuncu) ittiği yön, her kanadın kaldırması (mavi) ve her tekerlek.

## Yakıt

Motorlar ve iticiler bir ocağın yaktığını yakar: [[Coal|kömür]], [[Charcoal|odun kömürü]], tahta, çubuk, lav kovası. Aracın yirmi kömür alan deposuna bir tane koymak için bir motorda ya da iticide bir yakıt kullan (sağ düğme); bunun yerine ona bir blok dayamak için eğil. Tam güçteki bir motor bir kömürü ocak gibi 80 saniyede yakar; boştayken ya da çapası atılıyken bir araç hiçbir şey yakmaz. Yakıt bitince motorları ve iticileri durur; balonlar, kanatlar ve jiroskoplar yakıt istemez. */vehicle spawn* ile çıkarılan bir araç dolu depoyla gelir, Yaratıcı modda sürülen de hiçbir şey yakmaz.

## Yüzmek

Her blok malzemesi kadar ağırdır: tahta yüzer, taş ve demir batar. Gövdenin kapattığı hava da sayılır: her yanı duvarla çevrili, yalnızca üstü açık bir ambar ağır bir gövdeyi yüzdürür, tabanında ya da duvarlarında bir delik suyu içeri alana kadar.

## Tekneler

Bir tekne, her biri 3, 5 ya da 7 blok genişliğinde bütün bir gövde parçası olan gövde modüllerinden yapılabilir: bir pruva, istediğin uzunlukta bölümler, bir kıç. İlkini teknenin çekirdeği olan bir [[AnchorWinch|çapa ırgatının]] yanına dayayarak koy (boş elle kullanılınca, Araç çekirdeği gibi çapayı atar ya da kaldırır), sonrakileri de bir öncekine. Güverteye bir [[HelmSeat|dümen koltuğu]], bir [[ShipWheel|gemi dümeni]] ya da bir [[Wheelhouse|dümen evi]], ki hepsi ileri bakan dümenlerdir, bir [[Cabin|güverte köşkü]] ve [[Lifeboat|cankurtaran sandalları]] konur.

- Ayna kıçtaki bir [[OutboardMotor|dıştan takma motor]], bir arada motor ve pervanedir: yakıt yakar ve sen dümen kırdıkça döner.
- Kıçın altındaki bir [[ShipScrew|pervane ve dümen]], sıradan bir pervaneden sert iter ama motor ister; dümeni tekneyi yalnızca hareket ederken döndürür. Bir [[ShipFunnel|baca]] üç motor değerinde bir motordur.
- Bir [[SailMast|direk ve ana yelken]] yakıt istemez: ileri yelkeni açar ve tekneyi deniz rüzgârı sürer; en iyi rüzgâr yandan geldiğinde, pupada biraz daha az, tam rüzgâra karşı ise hiç. Rüzgâr birkaç günde yavaşça çepeçevre döner.
- Pruvadaki [[Foresail|cıvadra ve flok yelkenleri]], bir flok ve bir velena, teknedeki her yelkenin rüzgâra daha yakın çalışmasını sağlar: onlarla bir tekne, rüzgârda kilitlenmeden önce daha dik çıkar ve orsada daha iyi gider.
- Rüzgâr yağmurda sertleşir, en sert de gök gürültülü fırtınada eser. Rüzgâr sertleştikçe yelkenlere önce bir, sonra ikinci camadan vurulur: biraz iner ve daha az iterler, böylece fırtınadaki bir tekne güzel bir esintideki kadar sert gider ve devrilmez.
- Yelkenli bir teknenin dümeninde, köşedeki rüzgâr gülü rüzgârın pruvaya göre nereden geldiğini, ne kadar sert estiğini, seyir yönünü (pupa, geniş apaz, apaz, dar apaz, orsa, rüzgârda kilitli), yelkenlerin orada ne kadar çektiğini ve vurulan camadanları gösterir. Direğin tepesindeki flama rüzgârla dalgalanır, rüzgâr da çevrendeki suya çizgiler çeker; ne kadar sert eserse o kadar çok.

Bir gövdede, dümen evinde, güverte köşkünde, bacada ya da cankurtaran sandalında kullanılan bir boya onu boyar, modül başına bir boya: mavi boyalar lacivert, beyaz ve açık gri beyaz; kırmızı, turuncu, pembe ve macenta kırmızı; yeşil ve limon yeşili yeşil; siyah ve gri siyah verir; kahverengi ya da sarı da vernikli ahşabı geri getirir. Gövdeler rengi bordalarında, ondan ayrılan bir su hattı şeridiyle alır; köşkler ise duvarlarında, uyumlu bir pervazla. Zehirli boya, güverteler ve pirinç aksam olduğu gibi kalır.

Güvertenin altında bir teknenin odaları olabilir. 5 ve 7 genişliğindeki gövdelerin içi boş parçaları vardır: [[HollowHull|ambar bölümleri]], bir ambarın her ucunu kapatan bir [[HullBulkhead|perde]] ve açık ağzı ile merdiveni seni aşağı indirip geri çıkaran bir [[HullCompanion|kaporta merdiveni]]. Ambar 2 blok yüksekliğindedir: içinde yürü, inşa et, ranzalar, sandıklar ya da bir makine dairesi koy. Kapattığı hava tekneyi dolu bir gövde kadar yüksekte yüzdürür, altındaki ağırlıklı omurga da tekneyi dik tutar. Ambar ağzından su girmez, ama su çizgisinin altındaki bir delik ambarı su bastırır.

Açık denizde teknelerin altından dalgalar geçer: onlarla yükselip alçalır, baş kıç yapar ve yalpalarlar; küçük bir tekne büyük bir gemiden, yağmurda ve fırtınada daha da çok; göletler ve dar koylar durgun kalır. Yol alan bir tekne pruvasından su serpintisi saçar ve arkasında solan bir köpük izi bırakır. Suyun gövdeye çarpışını, ahşap bir gövdenin de sallandıkça gıcırdadığını duyarsın.

Büyük gemiler 9 genişliğindeki gövdelerden yapılır: bir [[GreatBow|büyük pruva]], [[GreatHull|büyük gövde]] bölümleri ve bir [[GreatStern|büyük kıç]]; güvertenin altında da [[GreatHollowHull|büyük ambar bölümleri]], bir [[GreatBulkhead|büyük perde]] ve bir [[GreatCompanion|büyük kaporta merdiveni]]; ambarları 3 blok yüksekliğindedir. Güvertelerinde:

- Yedi blok genişliğinde ve beş uzunluğunda bir [[PassengerDeck|yolcu güvertesi]], altındakinin çatısına istiflenir: iki ya da üç tanesi bir transatlantiğin katlarını oluşturur. Tepesindeki bir [[ShipBridge|kaptan köşkü]] dümendir, kanatları geminin bordalarına kadar uzanır.
- Bir [[DeckCrane|güverte vinci]]: boş elle kullan, kıyıdaki en yakın kabın (rıhtımda, yatayda 10 ve aşağıda 9 blok içinde bir sandık) içindekini gemideki en yakın kaba, sığdığı kadar kaldırır; yükü kıyıya geri indirmek için eğilip kullan. Kolu dışarı döner, kancası yüke iner ve onu getirir; birkaç saniye meşgul olur.
- Bir [[SternRamp|kıç rampası]] kıçta bir kapı gibi durur. İndirmek için kullan: ucu arkadaki rıhtıma ya da kıyıya iner ya da suyun üstünde asılı kalır. Bir arabayı ondan yukarı sür, güvertede dur; araba, sen onu indirene kadar gemi nereye giderse onunla gider. Kaldırmak için, yolunda bir şey yoksa rampayı yeniden kullan.

*ferry* ve *liner* böyle yapılmıştır: */vehicle spawn ferry*, */vehicle spawn liner*.

## Denizin altında

Bir denizaltı, 5 genişliğinde ve 5 derinliğinde basınç gövdelerinden yapılır: bir [[PressureBow|denizaltı pruvası]], [[PressureHull|basınç gövdesi]] bölümleri, sonu kapatan bir [[PressureStern|denizaltı kıçı ve pervanesi]] ve aralarında [[BallastTank|safra tankları]]. Her bölümde, bir batarya zemininin üstünde 3 genişliğinde ve 2 yüksekliğinde bir oda vardır; uç uca gelen bölümler onu paylaşır, bir tank, pruva ya da kıç onu kapatır. [[PortholeHull|Lombozlar]] denizi seyretmeni sağlar, bir [[ConningTower|kule]] yelkeni ve kapağı taşır, odanın zeminindeki bir [[HelmSeat|dümen koltuğu]] da dümendir. Çekirdeği olan ırgat güverteye konur.

- **Dalmak.** Dümende Eğil safra tanklarını doldurur: tekne ağırlaşır ve iner. Zıpla onları boşaltır, tekne yükselir. Yüzeyin altında ikisini de bırak, derinliğini korur: tankları gereken suyu alır ya da verir, dalış kanatları da onu bıraktığın yükseklikte tutar. Yüzeyde tanklar olduğu gibi kalır.
- **Kapak.** Yelkenin arkasında, odaya inen bir merdivenin üstündeki kapağı açmak ya da kapatmak için kuleyi kullan. Suyun altında açılmaz, açıkken de tanklar dolmaz: dalmadan önce kapat.
- **Nefes almak.** Kapalı odanın havası orada kalır: mürettebat her derinlikte nefes alır ve denizi lombozlardan görür.
- **Pervane.** Kıçın elektrik motoru üç motor değerindedir ve teknenin yakıtını yakar; dümen palası yön verir.
- **Gösterge.** Dümende hızlı erişim çubuğunun üstündeki satır yüzeyin altındaki derinliği ve tankların ne kadar dolu olduğunu verir.
- Güvertedeki bir [[Searchlight|projektör]], tekne yol alırken ileri güçlü bir ışık atar; suyun altında her saatte, üstünde geceleri. Kapatmak ya da açmak için kullan.

Bir [[DivingBell|dalış çanı]], bir teknenin ayna kıçındaki bir mataforadan sarkar. Çanı kablosuyla dibin bir blok üstüne, en çok 24 blok aşağıya indirmek için kullan, yukarı çekmek için yeniden. Çan her derinlikte havasını korur: nefes almak için içine yüz ya da kablosundan aşağı in.

*submarine* ve bir dalış çanı taşıyan *tender* böyle yapılmıştır: */vehicle spawn submarine*, */vehicle spawn tender*. Sergi alanında, içine dalınacak kadar derin kazılmış bir çukurun üstünde yüzerler.

## Liman

Bir liman [[QuayStone|rıhtım taşından]] yapılır, su boyunca [[QuayEdge|rıhtım kenarıyla]] çevrilir ve üstünde bağlanmak için [[Bollard|babalar]] vardır.

- **Bağlamak.** Bir [[MooringLine|palamarı]] teknede, bağlanmasını istediğin yerde, sonra 24 blok içindeki bir babada ya da [[MooringBuoy|bağlama şamandırasında]] kullan: onları bir halat birleştirir. Tekne sakin dururken gevşek sarkar, onu rüzgâra, dalgaya ve kendi motorlarına karşı gerilerek tutar. Çözüp geri almak için palamarı teknede yeniden kullan ya da direği boş elle kullan. Bir tekne en çok sekiz palamar alır. Babayı ya da şamandırayı kır, palamarları kopar ve oraya düşer.
- **Şamandıralar** suya konur: yüzer kısımları üstlerinde dalgayla oynar.
- Bir [[LighthouseLantern|deniz feneri lambası]] hep yanar, geceleri de ışığını denizin üstünde çepeçevre gezdirir.
- Bir [[Slipway|kızak]] yağlanmış ahşap bir yoldur: üstündeki tekne, konduğu yönde, onu koyandan uzağa doğru kayar ve ucundan suya iner.
- Bir kızağın başında, ilk bloğunun yanında ya da bir blok üstünde duran bir [[ShipGantry|gemi iskelesi]], kızağın üstünde yalnızca tekne yapar; üstünde taşıdığından ve yanındaki sandıklardan alır (Yaratıcı modda bedava), sonra onları suya kaydırır.

Araçların sergi alanında havzası boyunca bir liman vardır: tekneler bağlı bir rıhtım, bir şamandıra, ucunda bir deniz feneri ve iskelesiyle bir kızak.

## Denizin meslekleri

Deniz geçim de sağlar:

- Kıçta, ileri bakan bir [[TrawlWinch|trol vinci]]: ağı salmak için boş elle, toplamak için yeniden kullan. Ağ kıçtan süzülürken ve tekne açık denizde, en az 6 blok suyun üstünde yol alırken, teknedeki sandıklara ve ambarlara deniz balığı (morina, uskumru) girer: ne kadar hızlı çekerse ve su ne kadar derinse o kadar çok. Dururken, göletlerde ve nehirlerde ya da sığlıklarda hiçbir şey tutmaz. *trawler* bir tane taşır.
- Suda kullanılan bir [[CrabPot|yengeç sepeti]] dibe batar ve bir şamandıra yerini gösterir. En az 3 blok suyun altında yavaşça yengeç ve ıstakozla dolar; toplamak için şamandırayı kullan, sepet yeniden yemlenmiş olarak aşağıda kalır. Deniz balığı, yengeç ve ıstakoz ocakta pişer.
- Bir [[TradePost|liman ofisi]], teslimat sözleşmeleri veren bir sandıktır: her gün, en az 256 blok uzaktaki başka ofislere gidecek, herkes için aynı olan [[CargoCrate|kargo sandıklarıyla]] dolar. Onları gidecekleri ofise koy (nereye olduğunu sandığın bilgi kutusu söyler): para öder, ne kadar uzaksa o kadar çok. Bir rota, oyuncuların koyduğu iki ofis ister.
- Boş elle kullanılan bir [[Lifeboat|cankurtaran sandalı]] gemisinin yanına indirilir ve dıştan takma motoru ve koltuğuyla kendi başına bir tekne olur: onu kıyıya ya da başka bir gemiye sür, yanına geri getir ve yeniden gemiye çekmek için boş yatağını kullan.

## Sürmek

Sağ düğmeyle dümene otur, **Dümeni bırak** (F) ile kalk.

| Tuş | Dümende |
|---|---|
| İleri git, Geri git | Gaz, ileri ya da geri (daha yavaş) |
| Sola git, Sağa git | Yön ver |
| Zıpla | Yüksel: balonla tırman, kanatla burnu kaldır; tırmanacak bir şeyi olmayan arabada fren |
| Eğil / aşağı uç | Alçal, dal |

Sürerken hızlı erişim çubuğunun üstündeki bir satır hızı, yüksekliği ve kalan yakıtı söyler. Üçüncü şahısta kamera bütün aracı izler.

Tekerlekleri onu taşımayan, iki tekeri tek yanda ya da birer uçta olan bir araba gövdesinin üstüne oturur: gövde yerde sürünür ve araba zar zor hareket eder. Hızlı erişim çubuğunun üstündeki satır bunu söyler; dört köşesine tekerlek koy.

Düz bir kanat, biraz yukarı eğikmiş gibi kaldırır: düz yapılmış bir uçak yeterince hızlanınca kalkar. Daha erken tırmanmak için burnu kaldır.

## Araçta

Hareket eden bir güvertede yerdeki gibi yürü: onunla gidersin, altında döner, görüşün de onunla döner. Yanından yürüyüp in ya da fazla yatmasına izin ver, araçtaki hızla yeniden dünyadasındır.

## Kazalar

Bir araç ne kadar sert çarparsa, çarptığı yerden içeri doğru o kadar çoğu kırılır:

- **Bir iniş ya da hafif bir çarpma** hiçbir şeyi kırmaz.
- **Sert bir darbe** modülleri bozar: her birini bir [[IronIngot|demir külçe]] onarır.
- **Çok sert bir darbe** parçaları koparır, önce yumuşak olanları: ahşaptan önce cam ve yün, demirden önce ahşap. Düştükleri yerde kalırlar: onları, sandıklarının tuttuğuyla birlikte, herhangi bir araç gibi sök.
- **Tam hızda** modüller [[HullPlate|gövde plakalarına]] parçalanır; dördü eriyip yeniden bir demir külçe olur, içinde hâlâ ergol olan bir tank da patlar.

Araçtakiler de zarar görür ve en sert kazadan sağ çıkmazlar. İniş bacakları darbenin bir kısmını alır. Buluşan iki araç darbeyi paylaşır, hafif olan daha çok zarar görür. Bir geminin dümeninde bir alarm ne zaman frenleyeceğini söyler. İkiye bölünen bir araç, her biri sahip olduğu hızla iki araç olarak yoluna devam eder.

Bir araç yolunda duranı kenara iter; saniyede 6 bloktan hızlıyken onlara zarar da verir, ne kadar hızlıysa o kadar çok.

## Bilmekte yarar var

- Bir araç, çevresinde dünyanın yüklü olmadığı yerde durur ve bekler.
- Dünyadaki bir araç onunla birlikte, yerinde kaydedilir.

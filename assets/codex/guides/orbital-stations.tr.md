module: space
# Yörünge istasyonları

İstasyon, Dünya'nın çevresinde dönen bir üstür. Onu açık uzayda, yerin çok üstünde, oyunun bütün bloklarıyla inşa et; bir [[OrbitalCore|yörünge çekirdeğiyle]] kur, o andan sonra sen içinde yaşarken her şeyiyle birlikte yörüngesinde yol alır. Hava ve giysi için [[guide:living-in-space|Uzayda yaşamak]] rehberine bak.

## Bir istasyon kurmak

1. Yerde bir [[OrbitalCore|yörünge çekirdeği]] üret: demir, cam ve bakır.
2. Voûte'yi geçip asteroit halkasına varmadan açık uzaya çık ve orada inşa et. İstasyonda istediğin her şey çekirdeğe, başka bloklar aracılığıyla yüz yüze değmelidir: duvarlar, zeminler, sandıklar, makineler.
3. Çekirdeğe sağ tıkla. **İstasyon kur** ekranı bir ad ve bir yörünge ister; her yörünge için bir turun ne kadar sürdüğünü, istasyonun ne kadar hızlı gittiğini ve her turun ne kadarını Dünya'nın gölgesinde geçirdiğini söyler.
4. **Kur**'a bas. Çekirdeğe bağlı her blok, sandıkların, ocakların ve bataryaların tuttuğuyla birlikte istasyona girer. Sen, çevresindeki diğer oyuncular ve yanındaki gemiler de sahip olduğunuz hızla onunla gidersiniz: hiçbir şey kıpırdamamış gibidir, ama artık içeridesin.

Bir istasyon, çekirdeğinin her yanında 256 blok içinde en çok 50 000 blok tutar. Kurulamadığı yerde ekran nedenini söyler: yere çok yakın, halkaya ya da bir gezegene çok yakın, açık uzayda değil ya da çok büyük.

## Üç yörünge

- **Alçak**: onu kurduğun yerden geçen, ekvator düzlemine yakın, Dünya'nın çevresinde bir çember. İstasyon ne kadar alçaksa turu o kadar kısadır.
- **Kutupsal**: aynı yerden geçen ve iki kutbun da üstünden aşan bir çember: bütün Dünya'nın altından geçtiğini görür.
- **Sabit**: istasyon Dünya ile döner ve hangi yükseklikte olursa olsun yerin aynı noktasının üstünde kalır. Dönmeyen bir Dünya'nın üstünde kıpırdamadan durur.

Gölge payı [[SolarPanel|güneş panelleri]] için önemlidir: Dünya'nın gölgesindeki bir istasyon onlardan hiçbir şey alamaz. O süreyi bataryalar kurtarır.

## İçeride yaşamak

İçeride bir istasyon sıradan bir dünyadır: sandıklar, ocaklar, ekinler, güç, sinyal ve Mimar modu yerdeki gibi çalışır. Açık uzayın her yerinde olduğu gibi hiçbir şeyin ağırlığı ve hiç hava yoktur: odaları yalıt ve doldur, dışarıda giysi giy, jetpack ile uç. İstasyon yol aldıkça Dünya ve güneş geçip gider: çoğu yörüngede Dünya her turun bir bölümünde güneşi gizler.

Çekirdeği kırmak istasyonu dağıtmaz: yörüngesinde kalır.

## İçeride ağırlık: yerçekimi üreteci

Bir [[GravityGenerator|yerçekimi üreteci]] yalıtılmış bir odaya yerin ağırlığını verir. Demir, bakır ve bir [[Battery|bataryadan]] üret, yüzü içeri dönük olarak odanın bir duvarına koy ve güçle besle.

- İstasyon hangi yöne giderse gitsin ağırlığı hep aşağı çeker: üstünde durmak için duvar değil zemin yap.
- Odasının her 1 000 hücresi için 2 kW alır. Az beslenince oda orantılı olarak daha hafif olur; beslenmeyince hiç ağırlık olmaz.
- Oda yalıtılmış olmalıdır: bir kapı açar ya da bir duvar kırarsan yeniden kapanana kadar odada ağırlık olmaz. Bir istasyonda bir oda 32 768 hücreye kadar olabilir, yerde ya da açık uzayda olabileceğinin sekiz katı: bir salon, bir hangar.
- Yakındaki bir [[GravityCrystal|yerçekimi kristali]] yine de ona üstün gelir. Oyuncular, hayvanlar ve yerdeki eşyalar onu hisseder; HUD, yerdekinden az olduğu yerde ne kadar çektiğini gösterir.

## Hangarlar

Bir hangar, havasını kaybetmeden gemileri içeri ve dışarı bırakır.

- Kapısını **hangar panelleri** ([[HangarPanel|hangar paneli]]) yapar. Yüz yüze birleşen paneller, boyutu ne olursa olsun tek bir kapıdır, en çok 1 024 panel. Herhangi birine gelen bir sinyal, bir kol, bir düğme ya da bir tel hepsini birden geri çeker: çekilmiş bir panel, oyuncuların, gemilerin ve havanın geçtiği ince bir çerçevedir. Sinyal durunca kapı geri gelir, ama asla bir oyuncunun ya da geminin üstüne değil: yol açılana kadar bekler.
- **Hava perdeleri** ([[HangarCurtain|hava perdesi]]) havayı tutar. Onları herhangi bir makine gibi bir güç şebekesine bağla: beslenince her blok, oyuncular, gemiler ve eşyalar içinden geçerken odanın havasını içeride tutan soluk bir ışık levhasıdır. Güçsüz ya da sinyalle durdurulmuş bir perde yalnızca bir açıklıktır. Her blok 100 W alır.

Kapının hemen içine bir perde duvarı ser: panelleri aç, bir gemi perdenin içinden uçarken hangar havasını korur. Güç kesilmeden onları yeniden kapat.

## İp

Sabit bir istasyon bütün gün yerin aynı noktasının üstünde asılıdır: onları bir kablo birleştirebilir; yerden, uzaydan ve istasyondan görünen İp.

- Sabit bir istasyonun içine bir [[OrbitalAnchor|yörünge çapası]], tam altındaki yere, üstünde asılı olduğu noktadan yatayda 32 blok içinde bir [[GroundAnchor|zemin çapası]] koy. Hangisi önce konursa konsun: ikinci konan kabloyu, yerden istasyona bir ışık çizgisini gerer.
- Zemin çapası açık gökyüzü ister: dünyanın tepesine kadar üstünde blok olmamalıdır, çünkü kablo havada dümdüz yukarı gider. Yalnızca Dünya'nın zemininde tutar, gökte ya da başka bir dünyada değil.
- Bir istasyon tek bir ip, bir zemin çapası da tek bir istasyon tutar. Dünya'nın çevresinde dönen bir istasyon ip tutmaz: kablosu yeri süpürürdü.
- Üstünde sabit bir istasyon olmayan yere konunca zemin çapası en yakınının nerede olduğunu söyler. Çapalardan birini kır, yeniden konana kadar ip yok olur.
- Yörünge çapası bütün kablonun bedelidir: bir yörünge çekirdeği, elmas bloklar ve demir bloklar.

Kablo gerilince taşır:

- Çapalardan birine sağ tıkla, bir kabin yükleme ekranı olmadan gökyüzünden ve uzaydan geçerek yaklaşık yarım dakikada İp'ten istasyona çıkar ya da yere iner. Çapanın üstünde ya da hemen yanında duran oyuncular da biner, bir kabinde en çok beş kişi.
- Kimse yarı yolda inemez: kabin seni tutar ve sana hava verir. Gökyüzünün uzaya yer verdiği yerde ve varırken yavaşlar; herkes öbür çapanın yanında, yanında tutacak bir şey yoksa üstünde, ayakta ve zarar görmeden bırakılır.
- Bir çapaya dayanarak konan bir [[ThreadDock|ip durağı]] (ona blok dayamak için eğil) iki bölümlü bir sandıktır. Üst iki sırasında ne varsa İp boyunca, saniyede en çok 64 eşya, öbür uçtaki çapaya dayalı durakların son sırasına gider ve orada kalır: o sıradaki hiçbir şey geri gönderilmez. Uzak durak doluyken ya da yokken mallar bekler.

## Geri dönmek

İstasyondan bir jetpack ya da gemiyle, bloklarından yeterince uzağa uçarak ayrıl: istasyonla birlikte hareket etmeyi sürdürerek açık uzaya dönmüş olursun. Oradan her uzay yolculuğundaki gibi Dünya'ya in. İstasyona dönmek için bir gemiye gider gibi ona uç: yeterince yaklaşınca yeniden içeridesin.

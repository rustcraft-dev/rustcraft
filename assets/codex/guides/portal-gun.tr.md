module: rustcraft:portals
# Portal tabancası

[[PortalGun]] biri mavi, biri turuncu iki portal açar: birine gir, hızını koruyarak ötekinden çıkarsın ve içlerinden karşıyı görürsün. Saldırı düğmesi mavi portalı, kullanma düğmesi turuncu olanı atar.

{{recipe PortalGun}}

## Bir portal nerede açılır

Bir portal 2 blok genişliğinde ve 3 yüksekliğindedir; duvara, zemine ya da tavana açılır. Duvardaki 6 hücresi katı tam bloklar olmalı (cam, yaprak ya da portal geçirmez kaplama değil), önündeki 6 hücrede katı bir şey bulunmamalıdır. Duvarı değişirse portal kapanır. Bir rengi yeniden atmak portalını taşır.

## Yakın ve uzak atışlar

- **Yakın**: 128 blok içindeki bir blok, nişan aldığın gibi hemen vurulur.
- **Uzak**: 128 bloktan sonra atış, uzunluğuna göre 0,4 ile 4 saniye boyunca gördüğün şeye uçar: ufuktaki bir dağa, gökyüzündeki bir gezegene, bir aydan görülen Dünya'ya. Vardığı yüzde yeri olmayan bir portal, 8 blok içindeki en yakın zemine ya da duvara oturur. Nişan aldığın blok, dünya çevrende ne kadar uzağa yüklüyse o kadar uzağa dek çerçevelenir.
- Portal açmayan bir uzak atış nedenini hızlı erişim çubuğunun üstünde söyler: güneşte yandı, yer yoktu, oradaki dünya hazır değildi, yer korumalı ya da tabancanın şarjı yoktu.

## Şarjlar

Hayatta kalma modunda her uzak atış tabancanın bir şarjını harcar; yakın atışlar bedavadır, Yaratıcı modda ise her atış.

- Tabanca 8 şarj tutar; yuvasında altındaki çubuk ve bilgi kutusu bunu gösterir. Yeni yapılmış bir tabancada şarj yoktur.
- Şarj etmek için onu elinin erişimindeki bir [[Battery|bataryaya]] ateşle: tabanca bataryaya takılır, enerjisinin yettiği kadar şarj alır, şarj başına 50 kJ, ve orada portal açmaz. Dolu bir batarya boş bir tabancayı doldurur. Bataryaları doldurmak için [[guide:electricity|elektrik]] rehberine bak.
- Şarjlar tabanca nereye giderse gitsin onda kalır ve onunla kaydedilir.

## Dünyalar arasında

Bir portal, ikizinden başka bir dünyada durabilir: biri bir gezegende, biri Dünya'da; biri Ay'da, biri göğündeki gezegenlerde. İçinden o dünyayı orada olduğu gibi, göğüyle, güneşiyle ve gecesiyle görürsün ve içinden yürüyerek onun ağırlığına ve havasına geçersin. Yaratıklar ve yerdeki eşyalar da geçer; araçlar portalın duvarında durur. Sen uzaktayken portallarının çevresindeki zemin yüklü kalır.

## Bilmekte yarar var

- Operatör olmayan bir oyuncunun uzak atışı, bir sunucunun doğuş noktasının 16 blok yakınında portal açmaz.
- Oyuncularının yalnızca kendi bölgelerinde inşa edebildiği bir oyun, uzak atışlarını da orada tutar.
- Uzak atışların ne kadar uzağa gittiği */gamerule* komutunun *portal_gun_reach* kuralıdır (varsayılan 0 sınırsız; 128 yalnızca yakın atış), bkz. [[guide:commands|komutlar]]. Resmî ağın oyunları, oyun başka bir şey demedikçe tabancayı yakında tutar.

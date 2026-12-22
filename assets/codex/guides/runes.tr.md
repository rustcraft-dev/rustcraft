module: rustcraft:magic
# Rünler

Esir rünleri, parlayan bir simge kazınmış taş tabletlerdir. Birini envanterin etkin aksesuar yuvasına tak ve geçiş büyüsünü yapmak için aksesuar tuşuna (V) bas: havada bir adım, seni kaldıran bir ışık sütunu ya da boşluğun üstünde bir ışık köprüsü. Elde tutulan bir rün hiçbir şey yapmaz: sağ düğme, etkin yuva boşsa onu oraya koyar. Rün bir aksesuardır: hiç aşınmaz ve yeniden kullanılmadan önce bir an dinlenir; hızlı erişim çubuğunun yanındaki yuvası bunu gösterir.

## Esir kırıkları

Her rün ve [[LightTether]] [[EtherShard|esir kırıklarından]] yapılır: bir [[Feather]] çevresinde dört [[CrystalShard|kristal parçası]] iki tane verir. Kristal parçaları, kristal mağaralardaki [[Glowcrystal|ışık kristalinden]] gelir.

{{recipe EtherShard}}

## Üç rün

| Rün | Ne yapar | Dinlenme |
|---|---|---|
| [[EtherStepRune]] | Seni göz açıp kapayana dek bakış yönünde 5 blok ilerletir | 1,2 sn |
| [[RisingColumnRune]] | Ayaklarının altında 6 saniyeliğine bir ışık sütunu yükseltir | 10 sn |
| [[EtherBridgeRune]] | 5 saniye boyunca boşluğun üstünde ayaklarının altına ışık levhaları döşer | 8 sn |

### Esir adımı rünü

{{recipe EtherStepRune}}

- Baktığın yere, yukarı ve aşağı da, 5 blok ilerlersin ve hızını korursun: düşerken atılan adım düşmeye, koşarken atılan adım koşmaya devam eder.
- Duvarın önünde durur ve asla bir portaldan geçmez. Duvara dayalıyken kullanılmaz ve dinlenmeye girmez.
- Tuşu basılı tutarsan bir kez kullanılır: sonraki adım için yeniden bas.
- Aşağı bir adım düşüşünün yüksekliğine eklenir; yukarı bir adım ondan hiçbir şey eksiltmez.

### Yükselen sütun rünü

{{recipe RisingColumnRune}}

- Sütun, onu çağırdığın yerde, çevrende 2 blok ve 20 blok yüksekliğinde, 6 saniye durur ve tepesine doğru solar.
- İçinde yürümek seni saniyede yaklaşık 6 blok kaldırır. Yavaşça inmek için eğil. İçinde düşmek asla zarar vermez.
- Süzülerek içine girersen bir termik gibi seni kaldırır ve kanatlarına çırpışlarını geri verir.
- Sütununa yalnızca sen değil, herkes binebilir.

### Esir köprüsü rünü

{{recipe EtherBridgeRune}}

- 5 saniye boyunca, boşluğun üstünde nereye yürürsen yürü, köprüyü kurduğun yükseklikte ayaklarının altına bir ışık levhası döşenir: bir uçurumun üstüne yürü, seni taşır.
- Her levha sen ayrıldıktan 3 saniye sonra söner. Üstünde kalırsan o da kalır.
- Zıplayınca yine köprüye inersin; levha asla bir bloğun içine değil, yalnızca havaya döşenir.
- Levhalar kazılamaz ve alınamaz, hiçbir kayıt da onları saklamaz.

## Işık bağı

{{recipe LightTether}}

[[ChainGrapple|Zincirli kancanın]] ışıktan yapılmış hâli. Aynı biçimde etkin yuvaya takılır, aksesuar tuşuyla atılır ve kullanılır (bkz. [[guide:controls|kontroller]]), kuralları da aynıdır; ama ışını zincirin 18 bloğuna karşı **28 blok** uzağa kadar tutunur. Zincir kadar hızlı çeker.

## Bilmekte yarar var

- Sütun ve köprü dünyanın yukarısına göre durur: bir [[GravityCrystal|yerçekimi kristalinin]] çekimi altında kullanılmazlar ve dinlenmeye girmezler. Esir adımı, çekim ne olursa olsun işler.
- Yaratıcı modda uçarken hiçbir rün kullanılmaz.
- Sunucular ve resmî ağın oyunları rünleri kapatabilir: */gamerule* komutunun *blinking* kuralı, bkz. [[guide:commands|komutlar]]. Önceden çağrılmış bir sütun ya da köprü süresini tamamlar.

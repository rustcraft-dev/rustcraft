module: rustcraft:disasters
# Doğal afetler

Dünyayı üç afet vurabilir: bir hortum, bir yanardağ patlaması ve bir tsunami. Araziyi gerçekten kırarlar ve bıraktıkları kalır: sökülmüş ağaçlardan bir yara izi, yeni bir dağ, karanın içlerinde bir kumsal. Şimdilik onları yalnızca bir operatör */disaster* ile çağırır.

## Birini çağırmak

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: önünde bir tane çağırır. Hortum yaklaşık 140, yanardağ yaklaşık 120 blok uzakta oluşur.
- *[power]*: 1 ile 5 arası, varsayılan 3. Bir hortumun gücü derecesidir, EF1 ile EF5 arası.
- *[distance]*: blok olarak ne kadar önde olacağı.
- *[seconds]*: daha sonraki bir anı hemen görmek için onu o kadar saniye ilerisinden başlatır.
- */disaster list*: neyin koptuğu, ne kadar ilerlediği ve ne kadar uzakta olduğu.
- */disaster stop*: her afeti hemen yatıştırır. Lav soğur, deniz seviyesine döner, kırılan kırık kalır.

Aynı anda en çok üçü kopar. Ekranın üstündeki bir çubuk en yakınının adını verir. Afetler modülü olmayan bir dünya komutu reddeder.

## Beş perdede her biri

Her afet bir alametten, bir yükselişten, bir doruktan, bir dinişten ve ardında kalan bir izden geçer. Üstünde gökyüzü kararır, yakınında yer sarsılır ve geldiğini uzaktan duyarsın.

## Hortum

- Alamet: bulutlar alçalır ve oluşacağı yerin üstünde döner.
- Yere değer ve yanından geçerek onu çağırdığın yere doğru yönelir.
- Rüzgâr ulaştığını söker, en zayıftan başlayarak: yapraklar, bitkiler ve cam, sonra odun ve toprak. EF4 ve EF5'te taşı da söker. Yolundaki çimeni yerden kazır.
- Söktükleri huninin çevresinde uçar ve ileride blok yığınları olarak yere düşer.
- Oyuncuları ve yaratıkları merkezine çeker ve yukarı fırlatır. Yolundan uzak dur.

## Yanardağ patlaması

- Alamet: yer gürler, yanardağın yükseleceği yerde magma çatlakları parlar.
- Bir patlama bacayı açar ve bloklar saçar, sonra bazalttan ve [[Cinder|cüruftan]] dağ kabarır, tepesinde bir kraterle.
- Doruğunda bir kül sütunu yükselir, içinde yıldırımlar çakar, çevreye magma bombaları yağar ve yamaçlardan lav nehirleri akar. Suya ulaşan lav obsidyene döner.
- Piroklastik akıntılar koniden aşağı hücum eder: yaprakları yakar, kütükleri [[CharredLog|kömürleşmiş kütüğe]] çevirir, yanabilen şeyleri tutuşturur ve ulaştıkları herkesi yakarlar.
- [[VolcanicAsh|Volkanik kül]] çevredeki araziye yağar ve üstünde kalır.
- İzinde lav bazalt kabuğuna döner. Yeni dağ kalır.

## Tsunami

- Açık deniz ister: 300 blok içinde, 32 blok boyunca en az 6 blok derinlik. Önce önüne, sonra her yana bakar. Açık deniz yoksa reddedilir.
- Alamet: deniz çekilir. Deniz tabanı çıplak kalır, batıklar ve tekneler kumun üstündedir.
- Sonra dalga karaya çıkar. Vadilere tırmanır, tepelerin çevresinden dolaşır ve ulaştığını kırar: su ne kadar hızlı ve derinse o kadar çok kırar. Odun onunla birlikte yüzer gider.
- Dalganın içinde yüzersin ve boğulabilirsin, akıntı da seni taşır.
- Geri çekilen su denize döner. İzinde, bastığı toprağı kum örter ve su, onu tutacak kadar derin çukurlarda kalır.

## Neyi esirgerler

- Ana kayayı ve hiçbir patlamanın kırmadığı blokları.
- *blast_breaking* kuralı kapalıyken her şeyi: afetler o zaman hiçbir şey kırmaz, ama yanardağ yine de büyür.
- Kırdıkları sandıklar ve diğer kaplar içindekini düşürür.

# Mimar modu

Mimar modu dünyayı iri hamlelerle şekillendirir: bir zemin, bir duvar, taştan bir kutu, camdan bir kubbe, tepede bir delik, kopyalanıp ötede yeniden konan bir yapı. **Yaratıcı** moddaki **operatörler** içindir: tek oyunculu bir dünyada bu sensin. Açıp kapatmak için **Tab**'a bas; sol üstteki bir panel ayarlarını ve tuşlarını gösterir.

Açıkken fare düğmeleri kırıp koymak yerine çizer ve uzağa erişir: yaklaşık 128 blok.

## Kutu çizmek

- **İki kez sağ tık** inşa eder. İlk tık nişan aldığın yüzden başlar; nişanı oynat, kutu o yüzün düzleminde yeşil olarak büyür; ikinci tık onu elindeki blokla serer.
- **İki kez sol tık** kırmızı olarak oyar: kutunun blokları hava olur.
- **Alt ve iki tık**, hiçbir şeyi değiştirmeden mavi olarak seçer.
- İki tık arasında **tekerlek** kutuyu kalınlaştırır: yukarı inşayı yükseltir ya da oymayı derinleştirir, aşağı ters yöne gider. **Ctrl** ile her adımda 8 blok gider.
- Öbür düğme çizimi bırakır.

Çizerken nişangâhın altında kutunun boyutu ve blok sayısı görünür. Bir düzenleme en çok 2.097.152 blok tutar: daha büyük bir kutu kırmızı görünür ve reddedilir.

## Seçim

Çizilen son kutu seçimdir, mavi çerçeveyle gösterilir. Yüzlerinden birine nişan al ve tekerleği çevir: o yüz dışarı itilir ya da içeri çekilir, bir çarpı da onu işaretler. Sonra **Alt** ve bir harfle:

- **Alt+F** onu eldeki blokla doldurur, **Alt+D** (ya da **Delete**) temizler.
- **Alt+R**, içinde nişan aldığın bloğa benzeyen her bloğu eldeki blokla, elin boşsa havayla değiştirir.
- **Alt+C** kopyalar, **Alt+X** keser, **Alt+V** yapıştırır: kopya turuncu olarak nişanını izler, tekerlek onu çeyrek çeyrek döndürür, sağ tık istediğin kadar koyar, sol tık yapıştırmayı bitirir.
- **Alt+E** yığar: kopyaları baktığın yönde dizilir, tekerlek onları sayar (en çok 64) ve sağ tık serer. Daha uzun bir duvar, daha yüksek bir kule, bir sıra sütun.
- **Alt+Q** seçimi kaldırır.

Harfler klavyenin üstünde yazanlardır: AZERTY klavyede **Alt+Z**, Z yazan tuştur.

## Şekiller, dolgular ve maskeler

- **Alt+S** kutunun içine çizilen şekli değiştirir: kutu, dik duran bir silindir ya da küre. Çizim halkalarını gösterir.
- **Alt+H** dolguyu değiştirir: dolu, içi boş (bir blok kalınlığında kabuk), duvarlar (zemin ve tavan yok) ya da kenarlar (bir çerçeve).
- **Alt+M** maskeyi değiştirir: her şeyin üstüne, yalnızca havaya (duran kalır) ya da yalnızca blokların üstüne (hava hava kalır: başka bir taşla yeniden kaplanan tepe).
- **Alt+B** hızlı erişim çubuğundaki bütün blokları rastgele karıştırır; taş ve çakıldan bir zemin ya da aşınmış tuğladan bir duvar için.
- **Alt+A**, yapıştırmanın havasını da serip örttüğünü boşaltacağını mı (birebir kopya, varsayılan) yoksa orada olanı bırakacağını mı seçer.

Oymak ve temizlemek şekli kullanır, ama her zaman tamamını boşaltır.

## Planlar

Plan, kendi dosyanda sakladığın ve başka her dünyaya koyabildiğin bir yapıdır: başka bir dünyana ya da operatör olduğun bir sunucuya.

- Yapıyı seç (**Alt** ve iki tık), sonra **Alt+P** planlarını açar. Bir ad yaz ve **Enter**'a bas: seçim olduğu gibi kaydedilir, bloklar durdukları yöne dönük, hava dahil. Pano değişmez.
- Başka bir dünyada **Alt+P**, sonra bir planın yanındaki **Koy**: bir yapıştırma gibi turuncu olarak nişanını izler, tekerlek döndürür, sağ tık istediğin kadar koyar. **Alt+Z** onu geri alır.
- Bir plan, oyun klasörünün *blueprints* klasöründe, adı dosya adı olan bir dosyadır: bir arkadaşınla paylaşmak için kopyala, o da kendininkine koysun. Ayrıca bir paketin *maps* klasöründen yerleştirebileceği kayıtlı bir haritadır.
- Koyduğun dünyada bulunmayan bloklar (onda olmayan bir paketinkiler) boş bırakılır ve oyun adlarını yazar. Sandıklar boş konur ve bloklardan başka hiçbir şey saklanmaz.

**Sil**, bir planı kalıcı olarak kaldırmadan önce sorar.

## Geri almak ve yinelemek

**Alt+Z** son düzenlemeni geri alır, **Alt+Y** yineler. Sunucu sen dünyada kaldığın sürece son 32 düzenlemeni saklar; her operatör yalnızca kendininkileri geri alır. Büyük bir düzenleme birkaç saniyede serilir: panel ne kadar ilerlediğini gösterir, sonraki emirlerin onu bekler.

## Sohbette

- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape]* iki köşe arasındaki kutuyu doldurur: *~* kendi konumunu, *~3* ondan üç blok ötesini belirtir. *air* temizler. Örnek: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- */undo* ve */redo*, **Alt+Z** ve **Alt+Y** gibi geri alır ve yineler.

Diğerleri için [[guide:commands|komutlar]] rehberine bak.

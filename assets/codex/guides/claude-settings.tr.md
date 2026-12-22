# Claude: arkadaşlar, ayarlar ve maliyet

Dünyanda kimin Claude ile konuşabileceği, kendiliğinden ne yaptığı, neyi hatırladığı ve kaça mal olduğu. Başlamak için [[guide:claude|Claude]] rehberine bak.

## Arkadaşlar

Arkadaşlara açık bir dünyada Claude senin kalır. Konuların çekmecesinden her arkadaşına bir yetki verirsin:

| Yetki | Claude onlar için ne yapar |
|---|---|
| Yetki yok | Hiçbir şey: sana sormaları söylenir |
| Okuma | Onlara yanıt verir ve dünyaya bakar |
| Öneri | Ayrıca hologramlar gösterir, onları yalnızca sen kabul edersin |
| İnşa | Onlar için inşa da eder |

Her arkadaşın bir kotası da vardır: varsayılan olarak saatte 10 mesaj ve günde 1 dolar. Yetkiler ve kotalar dünyayla birlikte saklanır. Arkadaşlar */claude* ve mesajlarını yazar, yanıtı sohbette okur. Yetkileri ne olursa olsun Claude onlar için seni asla yerinden oynatmaz, operatör komutu da çalıştırmaz.

## Kendiliğinden söyledikleri

Bir oturumda Claude ile bir kez konuştuktan sonra:

- gece çökmek üzereyken ya da ağır yaralıyken oyun seni uyarır, en çok 5 dakikada bir;
- Claude sana üssünün yakınında düşman bir yaratık olduğunu, yanında nadir bir madenin açıkta durduğunu ya da bir arkadaşının geldiğini söyleyebilir, en çok 30 dakikada bir.

Bir uyarı için asla harekete geçmez. “Beni gece için uyarmayı bırak” bir uyarı türünü bitirir.

## Rutinler

Rutin, Claude'un vakti gelince yaptığı bir şeydir: “her akşam üssün çevresindeki meşaleleri yak”. Sonraki oturumlarda da işler ve gerekirse Claude'u kendiliğinden başlatır, bunun da küçük bir maliyeti vardır. Artık istemiyorsan Claude'dan onu unutmasını iste.

## Hatırladıkları

Claude her dünya için bir hafıza tutar: ad verdiğin yerler, zevklerin, süren işler ve ajanlarının inşa ettikleri. Dünya yeniden açılınca konuşma kaldığı yerden sürer, yarıda durdurulan bir ajan da devam edebilir.

Hafıza, okuyup düzenleyebileceğin bir dosyadır: *saves/<world>/claude/memory.md*. Yanındaki *skills/* klasöründe iyi çalışmış betikler durur, ajanları onları yeniden kullanır.

## Maliyeti

Claude senin kendi Claude Code'un üzerinden çalışır ve onun hesabını kullanır. Çekmece, her konunun başlığının altında token sayısını ve dolar olarak tahmini maliyetini gösterir. Daha az harcamak için:

- tam olarak ne istediğini ve nerede istediğini söyle: asa yardımcı olur;
- büyük bir inşadan önce öneri iste;
- artık gerekmeyen bir konuyu çekmeceden durdur;
- aşağıdaki ayarlardan daha hafif modeller seç ya da denetçiyi kapat.

## Ayar dosyası

Oyun klasöründeki *agent/claude.json*, her konu başladığında okunur:

| Ad | Varsayılan | Neyi ayarlar |
|---|---|---|
| *models* | dosyaya bak | Claude'un, ajanların ve denetçinin modeli |
| *inspection* | *true* | Büyük inşalara bir denetçinin bakıp bakmayacağı |
| *inspect_from* | *500* | Denetlenen bir inşanın en az blok sayısı |
| *direct_cells* | *256* | Claude'un kendisinin yaptığı en büyük inşa; 0 her inşayı bir ajana verir |
| *initiative* | *true* | Seni uyarıp uyaramayacağı |
| *watch_minutes* | *30* | Claude'un iki uyarısı arasındaki en az dakika |
| *routines* | *true* | Rutinlerin çalışıp çalışmayacağı |

Omzunun üstündeki kıvılcım, küçük inşaatçılar ve ışınlar yalnızca gösteriştir: **Ayarlar**, **Arayüz**, “Dünyada Claude” onları gizler.

## Neler gönderilir

Claude'a yazdıkların ve sana yanıt vermek için dünyada gördükleri, Claude Code'u kendin kullandığındaki gibi Claude Code üzerinden Anthropic'e gider.

Bunun dışında **Ayarlar**, **Veriler**, “Claude raporları”, oyundaki Claude'u geliştirmek için rustcraft'ı yapanlara isteklerinin hikâyesini gönderebilir: ne yazdığını, ne yanıtladığını ve yaptığını, kaça mal olduğunu. Sen açana kadar kapalıdır. Arkadaşlarının mesajları ve oyuncular arasındaki sohbet asla gönderilmez, raporlar da 30 gün sonra silinir.

## Başka programlar

*/agent on*, bilgisayarındaki başka bir programın, örneğin kendi yapay zekâ ajanının, sen oynarken dünyanda senin adına davranmasına izin verir. */agent off* ya da dünyadan çıkmak bunu kapatır. Bkz. [[guide:commands|komutlar]].

module: rustcraft:air_mobility
# Ağırlıksızlık

Dünyanın çok üstünde, hiçbir şeyin çekmediği Boşluk uzanır; içinde de seni dünyanın ağırlığından daha azıyla çeken Pâle ve gezegenler vardır: bkz. [[guide:space|Voûte ve Boşluk]]. Bazı oyunlar ve sunucular ağırlıksız odalar da kurar.

## Sürüklenmek

Neredeyse hiç ağırlığının olmadığı yerde sürüklenirsin. HUD bunu sol üstte, durum etkilerinin altında söyler: dünyanınkine oranla ağırlığın, *Ağırlıksız* ya da botların seni tuttuğu.

- Hızını korursun: seni çarptığın şeyden başka hiçbir şey yavaşlatmaz.
- Asla yere düşmez ve düşme hasarı almazsın.
- Yürüme tuşları hiçbir şey yapmaz. Hangi yanından olursa olsun bir bloğa dokunurken Zıpla'ya bas, yürüme hızıyla bakış yönünde kendini ondan itersin.
- Yerdeki eşyalar durdukları yerde yüzer; oklar dümdüz uçar.

## Jetpack

[[Jetpack|Jetpack]] kanatların yerine sırta takılır. Yalnızca ağırlığının az, dünyanınkinin yarısı ya da daha azı olduğu yerde iter: Boşluk'ta, ağırlıksız bir odada, Pâle'de; dünyanın zemininde asla.

| Tuş | İtiş |
|---|---|
| İleri git, Geri git | Bakış yönünde |
| Sola git, Sağa git | Yanlara |
| Zıpla, Eğil | Ayaklarına göre yukarı ve aşağı |
| Tuş yok | Sönümleyiciler seni durana kadar frenler |

- Sönümleyiciler başlangıçta açıktır. Kapatıp sürüklenmek için tuşlarına (kontrollerde *Sönümleyiciler (jetpack, gemi)*) bas; HUD onları göstergenin yanında gösterir.
- İterek ve frenleyerek harcanan otuz saniyelik yakıt. Hızlı erişim çubuğunun sağının üstündeki gösterge kalanı gösterir; dünyanın ağırlığının olduğu yerde dururken ya da mıknatıslı botlar seni tutarken beş saniyede yeniden dolar.
- Diğerleri alevlerini görür ve tıslamasını duyar.

{{recipe Jetpack}}

## Mıknatıslı botlar

[[MagneticBoots|Mıknatıslı botlar]] pasif bir yuvaya takılır. Sürüklendiğin ya da Pâle'deki gibi ağırlığının dünyanınkinin yarısı ya da daha azı olduğu yerde herhangi bir yanınla bir bloğa dokun, tok bir sesle ona yapışırlar: o yüz zeminin olur ve görüş seninle dönerken üstünde tam ağırlığınla yürürsün.

- Ayaklarının altındaki blok durduğu sürece tutarlar: kenarından yürüyüp çık, bırakırlar ve yürüdüğün hızla sürüklenmeyi sürdürürsün.
- Zıpla'ya basmak da bırakır: yüzden bir zıplama, sonra sürüklenirsin. Seni yakaladıkları sırada jetpack'in yukarısı için basılı tutulan Zıpla bırakmaz: yeniden bas.
- Dünyanın ağırlığına dönünce bırakırlar.

{{recipe MagneticBoots}}

## Bilmekte yarar var

- İkisi de yalnızca uzayda bulunan bir madenden, meteor demirinden yapılır: bkz. [[MeteoricIronIngot|meteor demiri]].
- Sunucular ve resmî ağın oyunları onları kapatabilir: */gamerule* komutunun *jetpacking* ve *magnetising* kuralları, bkz. [[guide:commands|komutlar]].

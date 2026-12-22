# Életerő és éhség

Túlélő módban **10 szíved** (20 életerőpont) és **10 combnyi** ételed (20 pont) van. Az étel adja vissza az életerőt, és minden, amit csinálsz, lassan fogyasztja. Kreatívban nem kapsz sebzést, és sosem éhezel meg.

## Életerő

Az életerő magától tér vissza, **4 másodpercenként 1 pont**, de csak amíg az ételed legalább **18** (9 teli comb). Minden így gyógyult pont 6 kimerültségbe kerül, tehát a teli éhségsávot a gyógyulás üríti a leggyorsabban. 18 étel alatt csak a főzetek és az ételhatások gyógyítanak.

- A [[HealingPotion|gyógyulás főzete]] szintenként 4 pontot ad azonnal; a [[RegenerationPotion|regeneráció főzete]] fokozatosan gyógyít.
- A [[FishChowder|halászlé]] 10 mp II. szintű [[effect:Regeneration|Regenerációt]] ad, a [[GrilledGlowfin|grillezett fényúszó]] 8 mp I. szintű [[effect:Regeneration|Regenerációt]]. Lásd: [[page:effects|állapothatások]].

### Sebezhetetlenség

Egy találat után **0,5 másodpercig** a következők nem fognak rajtad. Az űr, az éhezés és a méreg nem vár: azok ilyenkor is sebeznek.

## Éhség

Az éhségnek két része van. Az **étel** a combok sora, amelyet látsz. A **telítettség** egy rejtett tartalék fölötte, amely előbb fogy el. Induláskor és újraéledéskor teli étellel és 5 telítettséggel kezdesz.

Az erőfeszítéseid **kimerültségként** adódnak össze. Minden 4 kimerültség 1 pont telítettséget vesz el, vagy ha az már elfogyott, 1 pont ételt.

| Amit csinálsz | Kimerültség |
|---|---:|
| Futás a földön | 0,1 blokkonként |
| Mozgás vízben vagy lávában | 0,01 blokkonként |
| Ugrás | 0,05 |
| Ugrás futás közben | 0,2 |
| Egy blokk kitörése | 0,005 |
| Egy lényt eltaláló ütés | 0,1 |
| Kapott sebzés | 0,1 találatonként |
| 1 pont életerő gyógyulása | 6 |

A séta semmibe sem kerül, ahogy a repülés sem. 40 blokknyi futás egy pont telítettségbe vagy ételbe kerül.

### Futás és éhezés

- A futáshoz **legalább 7 étel** kell: 6-nál vagy kevesebbnél (3 comb) nem megy.
- **Étel nélkül** éhezel: 4 másodpercenként 1 sebzés. Az éhezés **megölhet**.

## Evés

Fogd kézbe az ételt, és tartsd lenyomva a használat gombot (jobb klikk) 1,6 másodpercig: használatonként egy tárgy. Ha a vége előtt elengeded, semmit sem ettél meg.

- Teli éhségsávval nem ehetsz, hacsak az étel hatást is nem ad.
- Az étel legfeljebb 20 lehet. A telítettség is nő, de sosem az ételed fölé: akkor egyél, amikor alacsony a sávod, hogy semmi ne vesszen kárba.
- A levesek és raguk, például a [[MushroomSoup|gombaleves]], visszaadják a [[Bowl|tálat]].
- A [[MilkBucket|tejesvödör]] minden állapothatást eltüntet, és visszaadja a [[Bucket|vödröt]]. Hatás nélkül nem iható meg.

Hogy melyik étel mennyit ad vissza, az az [[page:food|étel oldalán]] van.

## Esés

A legfeljebb 3 blokkos esés nem árt. Azon felül **blokkonként 1 pontot** kapsz, a legközelebbi blokkra kerekítve, tehát egy 23 blokkos esés teli életerőről megöl. A páncél nem tompítja a földet érést. A Hágóban az esés két és félszer annyira fáj: 12 blokk már öl.

{{table health.falls | Esés (blokk) | Sebzés | Szív | Mind a 10}}

- Ha vízbe érkezel, [[Ladder|létrára]] mászol vagy repülsz, az esés nulláról indul.
- [[mob:Horse|Lóháton]] 3 blokkal kevesebbnek számít az esés.
- Az esés az állatokat és az ellenséges lényeket is úgy sebzi, mint téged, kivéve a [[mob:Cat|macskát]] és a [[mob:Chicken|csirkét]]. A hátas, amelyen ülsz, ugyanannyi sebzést kap, mint te.
- Ha [[KneePads|térdvédőt]] viselsz, és épp földet éréskor, kicsivel előtte vagy utána megnyomod a Csúszás / gurulás gombot, előre **gurulsz**: a biztonságos 3 blokkon felüliek félannyit számítanak, és a gurulás az esés egy részét sebességgé alakítja. Lásd: [[guide:controls|Irányítás]].
- Ha egy lény találata után 3 másodpercen belül halálosat esel, azt a lényt hibáztatja a játék: „lelökött egy párkányról”.

## Levegő és fulladás

**15 másodpercig** tartod vissza a lélegzeted, amit 10, egyenként 1,5 mp-es buborék mutat. A levegő csak addig fogy, amíg a *szemed* vízben vagy lávában van, és 2,5 mp alatt visszajön, ha újra lélegzel. Levegő nélkül **másodpercenként 2 sebzést** kapsz.

A [[WaterBreathingPotion|vízlégzés főzete]] megállítja a levegő fogyását. Lopakodva lejjebb kerül a szemed, így olyan felszín alá is bukhat a fejed, amely fölött különben lélegeznél.

## Tűz, láva és magma

| Forrás | Sebzés | Utána égsz |
|---|---|---|
| Tűzhöz érsz | 1 azonnal, aztán másodpercenként 1, amíg égsz | Legalább 4 mp-ig |
| Láva | 4 azonnal, aztán 0,5 mp-enként 4, amíg benne vagy | Legalább 15 mp-ig |
| [[Magma]] | Mint a tűznél, amíg lopakodás nélkül állsz rajta | Legalább 4 mp-ig |

- A láva a sebességed 30 %-ára is lelassít.
- A víz eloltja a tüzet, és a szabad ég alatt a fejedre hulló eső is. Amíg lávában vagy, egyik sem segít.
- A páncél csökkenti a tűz és a láva sebzését.
- A [[FireResistancePotion|tűzállóság főzete]] megvéd a tűztől, a lávától és a magmától.

## Az űr

Ha **Y -114** alá zuhansz, 50 blokkal a világ alja alá, túlélő módban azonnal meghalsz, bármennyi életerőd és páncélod van. Kreatívban egyszerűen visszakerülsz a világ kezdőpontjára.

## Halál

A halál képernyője megmondja, mi végzett veled:

| Ok | Üzenet |
|---|---|
| Esés | Túl nagyot estél |
| Esés egy lény találata után 3 mp-en belül | Egy … lelökött egy párkányról |
| Egy lény | Egy … végzett veled |
| Nyílvessző | … lelőtt, vagy Eltalált egy nyíl |
| Tűz vagy égés | Lángra kaptál |
| Láva | Lávában próbáltál úszni |
| Elfogyott levegő | Elfogyott a levegőd |
| Elfogyott étel | Éhen haltál |
| Az űr | Kiestél a világból |

A méreg önmagában sosem öl: 1 pont életerőnél megáll.

### Amit elejtesz

- Mindent, ami nálad volt: a leltár minden helyét, a páncélodat, a barkácsrácsot és a kurzorodon lévő köteget. **5 percig** ott hever, ahol meghaltál, aztán eltűnik.
- Az összes tapasztalatod elvész. A **felét** érő gömb, legfeljebb 400 pont, ott marad, ahol meghaltál.
- A halálod helyét útpont jelöli a térképeden.
- Kreatívban semmi sem esik le.

## Újraéledés és a hálózsák

Teli életerővel, teli étellel, 5 telítettséggel és teli levegővel térsz vissza, már nem égsz, és nincs rajtad állapothatás.

A [[Bedroll|hálózsákodnál]] éledsz újra, ha már használtál egyet, különben a világ kezdőpontján. A hálózsák két blokk hosszú ágy, a párnája tőled távolabb esik. Ha használod, akár nappal, akár éjjel, az lesz az újraéledési pontod („Újraéledési pont beállítva”). Ha azóta összetörték, a világ kezdőpontjára kerülsz, és a játék ezt meg is mondja.

Éjjel vagy zivatarban a hálózsák használatakor le is fekszel, hacsak nincs a közelben szörny, vagy nem alszik benne más játékos, és ahogy elalszol, a képernyő feketébe sötétül. Ugorj vagy lopakodj, ha reggel előtt felkelnél; egy sérülés is felébreszt. Ha minden élő online játékos alszik, az idő napkeltére ugrik, a vihar eloszlik, és mindenki az ágya mellett kel fel. Az átaludt éjszaka nem számít a „Hajnalban is itt” eredménybe.

## Tippek

- Harc előtt tartsd az ételt legalább 18-on, különben nem gyógyulsz az ütések között.
- A sült hús jóval többet ér a nyersnél: süsd meg egy [[page:smelting|kemencében]].
- Mély zuhanás helyett önts le vizet, vagy mássz le létrán, ne ugorj. Lásd még a páncélról: [[guide:combat|harc]], és a lávatavakról: [[guide:depths|a mélység]].

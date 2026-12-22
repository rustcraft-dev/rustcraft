# Nappal, éjszaka és időjárás

A rustcraftban egy nap 20 percig tart: 10 perc éjszaka, aztán 10 perc nappal. Időnként beborul az ég, és eső vagy zivatar jön.

## A nap

A ciklus napnyugtakor kezdődik:

| A cikluson belül | Mi történik |
|---|---|
| 0 perc | Napnyugta: kezdődik az éjszaka |
| 5 perc | Éjfél |
| 10 perc | Napkelte: kezdődik a nappal |
| 15 perc | Dél |
| 20 perc | Újra napnyugta |

Egy új világ 75 másodperccel napkelte után indul, tehát az első napodon valamivel kevesebb mint 9 perced van sötétedésig. Lásd: [[guide:first-day|az első napod]].

Kerek világban minden helynek saját napszaka van, mint az igazi Földön: amikor nálad dél van, a bolygó túloldalán éjfél, és minél keletebbre mész, annál korábban kel fel a nap. Az éj helyenként a saját órája szerint száll le, az ellenséges lényeknek, az ágyaknak, a falusiaknak és a gépeknek is. A sarkok közelében a nap egész nap alacsonyan jár. Az űrből látod a bolygó nappali és éjszakai oldalát.

## Mikor jönnek elő az ellenségek

Egy ellenséges lénynek sötét hely kell a megjelenéshez:

- szabad ég alatt csak éjjel;
- tető alatt vagy a föld alatt a nap bármely szakában;
- és sosem, ha minden tengely mentén 8 blokkon belül van egy fényforrás ([[Torch|fáklya]], lámpás, tábortűz, égő kemence, tűz, láva…).

Éjjel [[mob:Stumpling|Tönkikék]] jelennek meg a füvön, az erdőben pedig a felük [[mob:Bramble|Szederinda]] lesz helyette. y 110 felett az éjszakai megjelenések fele [[mob:GustOwl|Szélbagoly]]. A [[mob:Drowner|Fullasztóknak]] nem kell sötétség: legalább 3 blokk mély vízből emelkednek ki, éjjel kétszer olyan gyakran. Hajnalban a Tönkikék visszasüllyednek a földbe. A többi ellenség addig marad, amíg meg nem ölik, vagy messzire nem mész (96 blokk).

Ha egy éjszaka első percétől hajnalig életben maradsz, megkapod a *Hajnalban is itt* eredményt, de nem, ha az éjszakát átaludtad.

## Alvás

Használj egy [[Bedroll|hálózsákot]], hogy az legyen az újraéledési pontod, a nap bármely szakában. Éjjel használva el is alszol. Ha minden online játékos alszik, az éjszaka azonnal véget ér, és felkel a nap.

{{recipe Bedroll}}

Bármilyen színű gyapjúból olyan színű hálózsák lesz.

## Időjárás

Egy új világ derült éggel indul. Aztán az időjárás magától változik:

| Időjárás | Meddig tart | Mi jön utána |
|---|---|---|
| Derült | 10–100 perc | Eső (3-ból 2) vagy zivatar (3-ból 1) |
| Eső | 5–15 perc | Derült |
| Zivatar | 5–15 perc | Derült |

### Villámlás

Zivatarban 3–15 másodpercenként csap le egy villám, 16–160 blokkra egy játékostól. Akár 1500 blokkról is látszik és hallatszik. A villám többnyire csak látvány és hang: semmit sem gyújt fel. De ha valaki szabad ég alatt [[Elytra|Parázsszárnnyal]] siklik, négy villámból egy őt keresi: két szívet éget, és ha túléled, a szárnyad [[StormWings|Viharszárnnyá]] változva kerül ki belőle, teljesen feltöltve. A zivatar feltölti a viselt Viharszárnyat, nyolc másodperc alatt teljesen.

### Eső és hó

{{table weather.precipitation | Eső helyett hó esik itt: {biomes}. | Semmi sem esik itt: {biomes}. | Mindenhol máshol eső esik, és nagyjából y 122 felett, a magas csúcsokon, hóvá válik. | és}}

Az eső és a hó csak az időjárás látványa. A hatásai minden biomban ugyanazok, a sivatagban is, mindenhol, ahol egy blokk fölött csak az ég van.

### A tengeren

A nyílt tenger hullámzása az időjárással nő: derült ég alatt lágy, esőben magasabb, zivatarban akár másfél blokk. A szél is megélénkül, és a csónakok erősen bukdácsolnak és dülöngélnek, de kormányozhatók maradnak. A part közelében nyugodtabb a víz. Lásd: [[guide:seas|tengerek és szigetek]].

### Mit tesz az eső

Szabad ég alatt, amíg esik vagy zivatar van:

- eloltja az égő játékost, hacsak nem lávában van;
- eloltja a tűzblokkokat;
- megöntözi a terményeket, amelyek kétszer olyan gyorsan nőnek, akárcsak 4 blokkon belüli vízzel. A kettő együtt sem gyorsabb. Lásd: [[guide:farming|gazdálkodás]];
- megöli a [[mob:Cinderling|Hamvacskákat]], amelyek ilyenkor semmit sem ejtenek;
- megtölti az [[RainCistern|esővízgyűjtőt]]. Használj egy [[Bucket|vödröt]] egy telin, és [[WaterBucket|vizesvödröt]] kapsz: víz ott is, ahol a közelben sincs;
- eloltja a [[Campfire|tábortüzet]]. Gyújtsd újra fáklyával, [[Flint|kovakővel]] vagy [[FlintAndSteel|kova és acél]] segítségével.

## Parancsok

Szerveren operátor kell hozzájuk; egyjátékos világban mindig használhatod őket. Lásd: [[guide:commands|parancsok]].

| Parancs | Mit csinál |
|---|---|
| /time set day | Előreviszi az órát a következő délre |
| /time set night | Előreviszi az órát a következő éjfélre |
| /weather clear | Kitisztítja az eget |
| /weather rain | Esőt indít |
| /weather thunder | Zivatart indít |

Az óra csak előre megy. A paranccsal beállított időjárás addig tart, ameddig a magától jövő.

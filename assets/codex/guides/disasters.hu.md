module: rustcraft:disasters
# Természeti katasztrófák

Három katasztrófa sújthat le a világra: tornádó, vulkánkitörés és cunami. Tényleg összetörik a tájat, és amit hagynak, az megmarad: kitépett fák sebhelye, új hegy, messze a szárazföldön egy homokos part. Egyelőre csak egy operátor hívhatja őket a */disaster* paranccsal.

## Hogyan hívj egyet

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: eléd hív egyet. A tornádó nagyjából 140 blokkra alakul ki, a vulkán 120-ra.
- *[erő]*: 1-től 5-ig, alapból 3. A tornádó ereje a besorolása, EF1-től EF5-ig.
- *[távolság]*: milyen messze előtted, blokkban.
- *[másodperc]*: ennyi másodperccel a kezdete utánról indítja, hogy azonnal egy későbbi pillanatot láss.
- */disaster list*: mi tombol, hol tart, és milyen messze van.
- */disaster stop*: egyszerre minden katasztrófát lecsillapít. A láva kihűl, a tenger visszaáll a szintjére, ami pedig összetört, összetörve marad.

Egyszerre legfeljebb három tombolhat. A képernyő tetején egy sáv a legközelebbit nevezi meg. A katasztrófák modulja nélküli világ elutasítja a parancsot.

## Mindegyik öt felvonásban

Minden katasztrófának van előjele, erősödése, tetőpontja, csillapodása és sebhelye, az utóhatása. Fölötte elsötétül az ég, a közelében reng a föld, és messziről hallod, hogy jön.

## A tornádó

- Az előjel: a felhők leereszkednek, és forogni kezdenek a hely fölött, ahol ki fog alakulni.
- Földet ér, és visszafelé indul oda, ahonnan hívtad, melletted elhaladva.
- A szél letépi, amit elér, először a leggyengébbet: lombot, növényeket és üveget, aztán fát és talajt. EF4-en és EF5-ön a követ is lehántja. Az útjában lekoptatja a füvet a földről.
- Amit letép, a tölcsér körül repül, és odébb hullik vissza, blokkhalmokként.
- A magja felé húzza a játékosokat és a lényeket, és feldobja őket. Ne állj az útjába.

## A kitörés

- Az előjel: morajlik a föld, és magmarepedések izzanak ott, ahol a vulkán emelkedni fog.
- Egy robbanás megnyitja a kürtőt és blokkokat szór, aztán megdagad a hegy, bazaltból és [[Cinder|salakból]], a tetején kráterrel.
- A tetőponton hamuoszlop emelkedik, villámok csapkodnak benne, magmabombák hullanak körben, és lávafolyók futnak le a lejtőkön. A vizet érő lávából obszidián lesz.
- Piroklasztikus árak rohannak le a kúpon: elégetik a lombot, a rönköket [[CharredLog|elszenesedett rönkké]] égetik, meggyújtják, ami éghető, és megégetnek mindenkit, akit elérnek.
- A környékre [[VolcanicAsh|vulkáni hamu]] hullik, és ott is marad.
- A sebhelyén a láva bazalttá kérgesedik. Az új hegy megmarad.

## A cunami

- Nyílt tenger kell hozzá: legalább 6 blokk mély, 32 blokkon át, 300 blokkon belül. Először előtted keresi, aztán körben mindenhol. Nyílt tenger nélkül nem indul el.
- Az előjel: a tenger visszahúzódik. A tengerfenék szárazon marad, roncsokkal és csónakokkal a homokon.
- Aztán a hullám partot ér. Felfut a völgyekben, megkerüli a dombokat, és összetöri, amit elér: minél gyorsabb és mélyebb a víz, annál többet. A fát elsodorja.
- A hullámban úszol, meg is fulladhatsz, és az áramlat visz magával.
- A visszaáramlás visszahúzza a vizet a tengerbe. A sebhelyén homok borítja az elárasztott talajt, a víz pedig ott marad, ahol elég mély a mélyedés.

## Amit megkímélnek

- Az alapkövet és azokat a blokkokat, amelyeket robbanás nem tör.
- Mindent, ha a *blast_breaking* szabály ki van kapcsolva: ilyenkor a katasztrófák semmit sem törnek, bár a vulkán akkor is megnő.
- Az összetört ládák és más tárolók kiszórják, ami bennük volt.

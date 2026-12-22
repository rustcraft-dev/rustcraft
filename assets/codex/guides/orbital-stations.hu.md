module: space
# Űrállomások

Az állomás olyan bázis, amely a Föld körül kering. Építsd fel a nyílt űrben, magasan a talaj felett, a játék bármelyik blokkjából; alapítsd meg egy [[OrbitalCore|keringő maggal]], és onnantól a pályáján utazik, mindennel, ami benne van, miközben a fedélzetén élsz. A levegőről és a ruháról lásd: [[guide:living-in-space|Élet az űrben]].

## Állomás alapítása

1. Barkácsolj a földön egy [[OrbitalCore|keringő magot]]: vas, üveg és réz.
2. Menj fel a nyílt űrbe, a Voûte-on túl és az aszteroidagyűrű előtt, és építkezz ott. Mindennek, amit az állomásban akarsz, oldalával a maghoz kell érnie, más blokkokon át: falaknak, padlóknak, ládáknak, gépeknek.
3. Kattints jobb gombbal a magra. Az **Állomás alapítása** képernyő egy nevet és egy pályát kér, és minden pályánál megmondja, meddig tart egy fordulat, milyen gyorsan halad az állomás, és mennyi időt tölt minden fordulatból a Föld árnyékában.
4. Nyomd meg az **Alapítást**. A maghoz kapcsolódó minden blokk az állomásba kerül, azzal együtt, ami a ládákban, kemencékben és akkumulátorokban van. Te, a körülötte lévő többi játékos és a mellette lévő hajók is vele mennek, a korábbi sebességükkel: úgy tűnik, semmi sem mozdul, de már a fedélzeten vagy.

Egy állomásba legfeljebb 50 000 blokk fér, a magjától minden irányban 256 blokkon belül. Ahol nem alapítható, ott a képernyő megmondja, miért: túl közel a talajhoz, túl közel a gyűrűhöz vagy egy bolygóhoz, nem a nyílt űrben van, vagy túl nagy.

## A három pálya

- **Alacsony**: kör a Föld körül azon a helyen át, ahol megalapítottad, közel az egyenlítő síkjához. Minél alacsonyabban van az állomás, annál rövidebb a fordulata.
- **Poláris**: kör ugyanazon a helyen át, mindkét sark felett: az egész Föld elvonul alatta.
- **Rögzített**: az állomás a Földdel fordul, és a talaj ugyanazon pontja felett marad, bármilyen magasan. Egy nem forgó Föld felett mozdulatlanul áll.

Az árnyék aránya a [[SolarPanel|napelemeknek]] számít: a Föld árnyékában egy állomás semmit sem kap belőlük. Az akkumulátorok átsegítik rajta.

## Élet a fedélzeten

A belsejében az állomás a megszokott világ: a ládák, kemencék, termények, az energia, a jel és az Építész mód úgy működnek, mint a földön. Semminek sincs súlya, és nincs levegő, ahogy a nyílt űrben mindenhol: zárj le helyiségeket és töltsd fel őket, viselj odakint űrruhát, repülj rakétahátizsákkal. Az állomás útja közben a Föld és a nap elvonul melletted: a legtöbb pályán a Föld minden fordulat egy részében eltakarja a napot.

A mag összetörése nem szünteti meg az állomást: a pályáján marad.

## Súly a fedélzeten: a gravitációs generátor

Egy [[GravityGenerator|gravitációs generátor]] egy lezárt helyiségnek a talaj súlyát adja. Barkácsold vasból, rézből és egy [[Battery|akkumulátorból]], tedd a helyiség falába, befelé fordítva, és lásd el energiával.

- A súlya mindig lefelé húz, bárhogy is halad az állomás: padlót építs, ne falat, és azon állj.
- A helyisége minden 1 000 cellájára 2 kW kell neki. Ha kevesebbet kap, a helyiségben arányosan kisebb a súly; energia nélkül semennyi.
- A helyiségnek zártnak kell lennie: nyiss egy ajtót vagy törj ki egy falat, és a helyiségben nincs súly, amíg újra be nem zárod. Egy állomáson egy helyiség akár 32 768 cellás is lehet, nyolcszor akkora, mint a földön vagy a nyílt űrben: egy csarnok, egy hangár.
- Egy közeli [[GravityCrystal|gravitációs kristály]] erősebb nála. A játékosok, az állatok és az eldobott tárgyak is érzik; a HUD mutatja, mennyi a súlyod, ahol kisebb, mint a földön.

## Hangárok

A hangár úgy enged be és ki hajókat, hogy nem veszíti el a levegőjét.

- **A hangárpanelek** ([[HangarPanel|hangárpanel]]) adják az ajtaját. Az oldalukkal egymáshoz érő panelek egyetlen ajtót alkotnak, bármekkorát, legfeljebb 1 024 panelig. Egy jel bármelyikükön, egy kar, egy gomb vagy egy huzal, egyszerre behúzza mindet: a behúzott panel vékony keret, amelyen játékosok, hajók és a levegő átmennek. Amikor a jel megszűnik, az ajtó visszatér, de sosem egy játékosra vagy egy hajóra: megvárja, amíg szabad az út.
- **A légfüggönyök** ([[HangarCurtain|légfüggöny]]) tartják a levegőt. Kösd őket egy hálózatra, mint bármelyik gépet: energiával minden blokk halvány fénylepel, amely bent tartja a helyiség levegőjét, miközben játékosok, hajók és tárgyak átmennek rajta. Energia nélkül, vagy ha a jel leállítja, a függöny csak egy nyílás. Minden blokk 100 W-ot vesz fel.

Tegyél egy függönyfalat közvetlenül az ajtó mögé: nyisd ki a paneleket, és a hangár megtartja a levegőjét, miközben egy hajó átrepül a függönyön. Zárd vissza őket, mielőtt elfogy az energia.

## A Fonal

Egy rögzített állomás egész nap a talaj ugyanazon pontja felett lóg: egy kábel összekötheti őket, a Fonal, amely a földről, az űrből és az állomásról is látszik.

- Tegyél egy [[OrbitalAnchor|keringő horgonyt]] egy rögzített állomásba, és egy [[GroundAnchor|talajhorgonyt]] a talajra pontosan alá, vízszintesen legfeljebb 32 blokkra attól a ponttól, amely felett lóg. Bármelyik lehet az első: a másodiknak lerakott feszíti ki a kábelt, egy fényvonalat a talajtól az állomásig.
- A talajhorgonynak szabad ég kell: egyetlen blokk sem lehet felette a világ tetejéig, mert a kábel egyenesen felfelé megy a levegőn át. Csak a Föld talaján tart, az égben vagy egy másik világon nem.
- Egy állomás egy fonalat tart, egy talajhorgony egy állomást. A Föld körül keringő állomás egyet sem: a kábele végigsöpörné a talajt.
- Ha olyan helyre teszed, amely felett nem lóg rögzített állomás, a talajhorgony megmondja, hol lóg a legközelebbi. Törd össze bármelyik horgonyt, és a fonal eltűnik, amíg újra le nem rakod.
- A keringő horgony az egész kábel árát viseli: egy keringő mag, gyémánttömbök és vastömbök.

Ha a kábel ki van feszítve, szállít:

- Kattints jobb gombbal bármelyik horgonyra, és egy fülke felmegy a Fonalon az állomásra, vagy lejön rajta a földre, nagyjából fél perc alatt, az égen és az űrön át, betöltőképernyő nélkül. A horgonyon vagy közvetlenül mellette álló játékosok is utaznak, fülkénként legfeljebb öten.
- Félúton senki sem száll ki: a fülke megtart, és levegőt ad. Lelassít ott, ahol az ég átadja a helyét az űrnek, és érkezéskor is, és mindenkit sértetlenül, állva tesz le a túlsó horgony mellé, vagy rá, ha mellette semmi sem tartja meg.
- Egy horgonyhoz tett [[ThreadDock|fonalmegálló]] (lopakodj, ha blokkot tennél hozzá) kétrészes láda. Ami a felső két sorában van, másodpercenként legfeljebb 64 tárggyal végigmegy a Fonalon, a másik végén lévő horgonyhoz tett megállók utolsó sorába, és ott marad: abból a sorból semmi sem megy vissza. Amíg a túlsó megálló tele van, vagy nincs is, az áru vár.

## Visszatérés

Az állomást úgy hagyod el, hogy kirepülsz belőle, rakétahátizsákkal vagy hajóval, elég messzire a blokkjaitól: újra a nyílt űrben vagy, és még az állomással mozogsz. Onnan úgy mész le a Földre, mint bármelyik űrutazásról. Ha visszatérnél az állomásra, repülj oda, mint egy hajóhoz: ha elég közel vagy, újra a fedélzetén vagy.

module: rustcraft:portals
# Portálfegyver

A [[PortalGun|portálfegyver]] két portált nyit, egy kéket és egy narancssárgát: lépj be az egyikbe, és a másikból jössz ki, a sebességedet megtartva, és át is látsz rajtuk. Az ütés gomb a kék portált lövi ki, a használat gomb a narancssárgát.

{{recipe PortalGun}}

## Hol nyílik portál

Egy portál 2 blokk széles és 3 magas, falon, padlón vagy mennyezeten. A mögötte lévő 6 cellának tömör, teljes blokknak kell lennie (nem üveg, lomb vagy portálálló borítás), és az előtte lévő 6-ban nem lehet semmi tömör. A portál bezárul, ha a fala megváltozik. Ha újra kilősz egy színt, a portálja átkerül.

## Közeli és távoli lövések

- **Közeli**: egy 128 blokkon belüli blokkot azonnal eltalálsz, ahogy célzol.
- **Távoli**: 128 blokkon túl a lövés továbbrepül, a hosszától függően 0,4–4 másodpercig, bármihez, amit látsz: egy hegyhez a láthatáron, egy bolygóhoz az égen, a Földhöz egy holdról nézve. Ahol becsapódik, ott a portál, ha az eltalált oldalon nincs helye, a legközelebbi padlóra vagy falra ugrik 8 blokkon belül. A megcélzott blokk körvonala addig látszik, ameddig a világ be van töltve körülötted.
- Ha egy távoli lövés nem nyit portált, a gyorssáv felett kiírja, miért: elégett a napban, nem volt hely, az ottani világ még nem volt kész, a hely védett, vagy a fegyverben nem volt töltet.

## Töltetek

Túlélő módban minden távoli lövés egy töltetet visz el a fegyverből; a közeli lövések ingyen vannak, kreatívban pedig mind.

- A fegyverbe 8 töltet fér, amelyet a helyén az alatta lévő csík és a buboréka mutat. Egy frissen készült fegyver üres.
- A feltöltéséhez lőj vele egy [[Battery|akkumulátorra]], amelyet a kezeddel is elérsz: a fegyver rácsatlakozik, annyi töltetet vesz fel, amennyit az akkumulátor energiája fedez, töltetenként 50 kJ-ért, és ott nem nyit portált. Egy teli akkumulátor egy üres fegyvert teljesen feltölt. Az akkumulátorok töltéséről lásd: [[guide:electricity|elektromosság]].
- A töltetek a fegyverben maradnak, bárhová kerül, és vele együtt mentődnek.

## Világok között

Egy portál állhat más világban, mint a párja: egy bolygón és a Földön, a Holdon és az égbolt bolygóin. Rajta át azt a világot úgy látod, ahogy ott van, az egével, a napjával és az éjszakájával, és átlépve oda érkezel, az ottani súlyba és levegőre. A lények és az eldobott tárgyak is átjutnak; a járművek megállnak a portál falánál. A portáljaid körüli föld akkor is betöltve marad, ha messze jársz.

## Jó tudni

- Aki nem operátor, annak a távoli lövése nem nyit portált egy szerver kezdőpontjától 16 blokkon belül.
- Ahol a játékosok csak a saját területükön építhetnek, ott a távoli lövéseik is csak oda jutnak.
- Hogy meddig érnek a távoli lövések, azt a */gamerule* *portal_gun_reach* szabálya adja meg (0, az alapértelmezett: nincs határ; 128: csak közeli lövések), lásd: [[guide:commands|parancsok]]. A hivatalos hálózat játékaiban a fegyver csak közelre lő, hacsak a játék mást nem mond.

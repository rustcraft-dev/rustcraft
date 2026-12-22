# Építmények

A világ felszínén falvak vannak, a felszíntől a láváig háromféle kazamata, három ritka nagy építmény, a tengerfenéken hajóroncsok, a közelükben elásott kinccsel, és a Parázsanya barlangja. A ládáik akkor telnek meg, amikor a világ létrejön.

## Hogyan működik a zsákmány

Minden ládának és hordónak 27 helye van. A táblázatának minden sora külön sorsolódik: előbb az esély, aztán egy darabszám a két szám között. Egy ládában lehet sok sor vagy egy sem. Hogy mi van egy tárolóban, azt a világ magja és a tároló helye határozza meg.

## Falvak

Minden 512 x 512 blokkos területen legfeljebb egy falu van, 5-ből 4 eséllyel. A falunak száraz, eléggé sík föld kell 76-os magasság alatt, jócskán egy olyan biomon belül, amelynek van falustílusa, távol a dzsungel óriásfáitól. A közepétől legfeljebb 64 blokkra ér.

### Stílusok

{{table structures.styles | Stílus | Biomok | Miből épül | Síksági | Tölgyfa deszka falak, tölgyfa rönk oszlopok, nádtető; sóderutcák | Szavannai | Döngölt föld falak, akácfa oszlopok és padlók, nádtető; sóderutcák | Sivatagi | Döngölt föld falak, faragott kő padlók, tégla oszlopok és tetők; homokutcák | Havas | Lucfenyő deszka és rönk, lucfenyő tető; sóderutcák}}

Dzsungelben, hegységben, jégtüskék közt, tengeren és folyón nincs falu.

### Épületek

A középső téren egy kút áll. 2–4 oldaláról utcák indulnak, legfeljebb 5-ször elágazva, 9 blokkonként egy lámpával. Legfeljebb 14 épület szegélyezi őket:

| Épület | Milyen gyakori | Legtöbb falunként |
|---|---:|---:|
| Kis ház | 40 | bármennyi |
| Szántóföld (művelt föld rozzsal) | 15 | 4 |
| Nagy ház | 14 | bármennyi |
| Magtár | 10 | 2 |
| Karám | 9 | 2 |
| Kovácsműhely | 7 | 1 |

A „Milyen gyakori” az a súly, amellyel az épület kisorsolódik, összesen 95-ből.

### Karámok

Minden karámban 2–4 állat van, a falu stílusának állataiból:

- Síksági: [[mob:Sheep]], [[mob:Pig]], [[mob:Chicken]], [[mob:Cow]]
- Szavannai: [[mob:Cow]], [[mob:Goat]], [[mob:Chicken]]
- Sivatagi: [[mob:Goat]], [[mob:Chicken]]
- Havas: [[mob:Sheep]], [[mob:Rabbit]]

### Falusiak

Minden házban, kicsiben és nagyban, egy falusi lakik. A mesterségük a házak építési sorrendjét követi: [[mob:Farmer]], [[mob:Smith]], [[mob:Cartographer]], [[mob:Fisher]], [[mob:Shepherd]], [[mob:Librarian]], [[mob:Healer]], [[mob:Mason]], aztán elölről, minden házban a falusi munkahelyével. A kútnál rendelőtábla áll. Nappal az otthonuk körül járkálnak, éjjel bemennek. Semmi sem sebezheti őket, és az ellenséges lények nem törődnek velük. A térképész útbaigazítást árul a legközelebbi kazamatához. Lásd: [[guide:trading|kereskedés]].

### Falusi zsákmány: kovácsműhely

{{table structures.forge | Tárgy | Esély | Darab}}

### Falusi zsákmány: magtár

{{table structures.granary | Tárgy | Esély | Darab}}

### Falusi zsákmány: házak és más épületek

{{table structures.house | Tárgy | Esély | Darab}}

## Kazamaták

Minden 256 x 256 blokkos területen lehet egy-egy kazamata mindegyik fajtából. Minél mélyebben vannak, annál jobb a zsákmányuk. A kazamaták előtt mentett világokban nincs egy sem.

| Kazamata | Esély területenként | Hol | Tárolók | Őrök |
|---|---:|---|---|---|
| Rom | 50 % | Sík, száraz földön, a hegyek alatt, falvaktól távol | 3 láda, 3 hordó | 4 [[mob:Bramble]], 3 [[mob:Gnawer]] |
| Kripta | 75 % | Egy barlangfalból nyílik, y 4–50 (régi világban y 20–50) | 2 láda, 1 hordó | 6 [[mob:Gnawer]] |
| Szentély | 60 % | Egy láva melletti barlangból nyílik, y -55 és -47 között (régi világban y 9–17) | 3 láda | 4 [[mob:Roller]], 2 [[mob:Cinderling]] |

- **Rom**: tető nélküli csarnok, törött falakkal. Egy [[Ladder|létra]] visz le a pincébe.
- **Kripta**: egy hajó két sírsor között, mögötte egy kamrával.
- **Szentély**: [[Obsidian|obszidiánoszlopos]] csarnok két lávacsatorna között, a végén oltárral. Egy [[GoldBlock|aranytömb]] és két [[BronzeBlock|bronztömb]] is van benne. A [[guide:depths|Kemence szintjén]] fekszik, ezért az őrei kétszer olyan erősek.

Azon a területen, ahol a Parázsanya barlangja van, nincs kripta és szentély.

### Őrök

Minden őrnek megvan a maga helye a kazamata tervében. A kazamata ébren van, amíg egy játékos 36 blokkon belül van. Ekkor 2 másodpercenként 4-ből 1 eséllyel küld egy őrt valamelyik helyére, a mélyebb szinteken gyakrabban (a szint erejével szorozva).

- Az őröknek nem kell sötétség, a többi ellenséggel ellentétben.
- Őr sosem jelenik meg egy játékostól 8 blokkon belül, sem ott, ahol egy játékos látja a helyet.
- Egy kazamatában egyszerre legfeljebb 5 ellenség van (kevesebb, ha kevesebb a hely), a szint erejével szorozva.
- Békésen semmi sem jelenik meg.

**Ha meg akarod állítani az őröket**, tegyél [[Torch|fáklyát]], [[Lantern|lámpást]] vagy égő [[Campfire|tábortüzet]] minden helytől 3 blokkon belülre, vagy töltsd be a helyet bármilyen blokkal.

### Fő őrök

A közönséges őrein kívül minden kazamatának van egy saját fő őre a nagycsarnokban: nehézségben a közönséges ellenségek és a Parázsanya között. Akkor jelenik meg, amikor egy játékos 36 blokkon belülre ér, és harc közben az életerejét egy sáv mutatja a képernyő tetején.

| Kazamata | Fő őr | Életerő | A képessége | Amit hagy |
|---|---|---:|---|---|
| Rom | [[mob:Thornwarden]] | 90 | 7 másodpercenként a tövisei erősen lelassítják és megmérgezik, aki 6 blokkon belül áll | [[Thornblade]] |
| Kripta | [[mob:HollowKing]] | 70 | 6 másodpercenként az árnyékból egy olyan játékos mögé lép, akit nem ér el; az érintése legyengít | [[GravediggerMattock]] |
| Szentély | [[mob:ObsidianSentinel]] | 120 | 8 másodpercenként kitör körülötte a talaj, feldobja és megégeti, aki 5 blokkon belül van; messziről parazsat dobál | [[EmberCharm]] |

- A fő őr sosem megy 20 blokknál messzebb onnan, ahol megjelent: fuss ennél távolabb, és visszamegy gyógyulni.
- Legyőzve elejti a tárgyát, amely sehol máshol nem található, és soha többé nem tér vissza abba a kazamatába, újratöltés után sem. Minden kazamatának saját fő őre van.
- Ha magára hagyják, minden játékostól távol, elmegy, és teljes életerővel tér vissza.
- Békésen semmi sem jelenik meg.

### Romok zsákmánya

{{table structures.ruin | Tárgy | Esély | Darab}}

### Kripták zsákmánya

{{table structures.crypt | Tárgy | Esély | Darab}}

### Szentélyek zsákmánya

{{table structures.sanctuary | Tárgy | Esély | Darab}}

## Nagy építmények

A kazamatáknál ritkább és sokkal nagyobb építmények, megérnek egy expedíciót: nagyjából 30–50 darab 256 x 256 blokkos területből egyen van egy-egy mindegyik fajtából, ahol a tája van. Ahol ilyen áll, ott nincs más kazamata. Mindegyiknek vannak őrei, saját fő őre, ládái, és egy [[Wardstone|óvókővel]] falazott kincstára, amelyet semmi sem tör össze, egy [[VaultDoor|páncélajtó]] mögött, amelyet kézzel nem lehet kinyitni: csak a rejtvénye jele nyitja. Minden kincstárban egy kar belülről nyitja az ajtaját. Az előttük mentett világban csak azokon a területeken vannak, amelyek még nem jöttek létre.

| Építmény | Hol | Őrök | Fő őr |
|---|---|---|---|
| Eltemetett templom | A sivatagban, félig a homok alatt | [[mob:Dunelurker]] | [[mob:Dunecaller]] |
| Romos erőd | A hegyeken, három emelet magas | [[mob:Gnawer]], [[mob:Roller]], [[mob:Bramble]] | [[mob:IronCastellan]] |
| Elsüllyedt város | A tengerfenéken, legalább 15 blokk mélyen | [[mob:Drowner]] | [[mob:Tidecaller]] |

- **Eltemetett templom**: egy teraszon négy, arannyal koronázott obeliszk áll; egy lépcső vezet le egy kútban a csapdák folyosójára. A nyomólapjai a falban lévő kilökőket hozzák működésbe, amelyek a lábadra lőnek (középen menj), és egy kaktuszos fenekű verem szeli át. Aztán jön a nagycsarnok, a hátsó falán a páncélajtó négy kar között, mindegyik egy kilökő fölött és egy jel alatt. Csak egy kar nyitja az ajtót: a templom a napot tiszteli, ahogy az obeliszkjei és a csarnok mozaikja is. A többi nyilakat lő ki.
- **Romos erőd**: romos várfal négy toronnyal és egy kapuházzal az udvar körül, és egy öregtorony: az őrterem, fölötte a körlet, legfelül pedig a fő őr csarnoka, a sarkában egy felvezető létrával. A kincstár a csarnok hátuljából nyúlik ki. Az ajtaja addig nyitva van, amíg valami nehezedik a mellette lévő fülke nyomólapjára, amelyhez senki sem fér be: dobj bele egy tárgyat.
- **Elsüllyedt város**: elárasztott házak egy tér körül, törött oszlopok sugárútja, és egy üvegkupola, amely megtartja a levegőjét. A bejárata egy elárasztott folyosó a talapzata alatt, elölről, amely a padlója közepén, egy medencében bukkan fel. A kupolában a páncélajtó négy kar között áll, négy szín alatt; a jó az, amelyik a téren lévő csillag színe. A többi vizet önt.

| Fő őr | Életerő | A képessége | Amit hagy |
|---|---:|---|---|
| [[mob:Dunecaller]] | 100 | Harc közben 10 másodpercenként egy [[mob:Dunelurker]] emelkedik ki mellette a földből, amíg 3-nál kevesebb van a közelben; az ütései lelassítanak | [[Sunreaver]] |
| [[mob:IronCastellan]] | 140 | A pajzsa elhárítja az elölről jövő ütéseket; 5 másodpercenként ellöki és erősen legyengíti, aki 3,5 blokkon belül van | [[CastellanSignet]] |
| [[mob:Tidecaller]] | 110 | 7 másodpercenként a sodrása magához húzza, akit 12 blokkon belül lát, és lelassítja | [[TidePearl]] |

### Az eltemetett templom zsákmánya

{{table structures.temple | Tárgy | Esély | Darab}}

### A romos erőd zsákmánya

{{table structures.fortress | Tárgy | Esély | Darab}}

### Az elsüllyedt város zsákmánya

{{table structures.sunken_city | Tárgy | Esély | Darab}}

### A kincstár zsákmánya

A kincstárak ládái a világ leggazdagabbjai: a ritka bűvölések tekercsei, gyémánt, és néha egy [[MotherEmber|Anyaparázs]].

{{table structures.vault | Tárgy | Esély | Darab}}

## Hajóroncsok és elásott kincs

Minden 320 x 320 blokkos területen 70 % eséllyel van egy hajóroncs, 9–40 blokk mély tengerfenéken. A tat fedélzete alatti ládájában a zsákmányon kívül mindig van egy [[TreasureMap|kincses térkép]].

A térkép egy ládához vezet, amely 2 blokkal a föld alatt van elásva, 24–72 blokkra a roncstól, ha van a közelben, parton vagy sekély vízben. Amíg nálad van a térkép, a helyet a térképeiden egy „X” nevű piros kereszt jelöli. Áss ott, és megtalálod a ládát.

### Hajóroncs ládája

{{table structures.shipwreck | Tárgy | Esély | Darab}}

### Elásott kincs

{{table structures.treasure | Tárgy | Esély | Darab}}

## A tenger csodái

Az új világok tengerei vízbe fúlt településeket, hajótemetőket, kék lyukakat, korallgátakat és hínártengereket is rejtenek, egymástól legfeljebb néhány kilométerre. A vízbe fúlt településeken és a hajótemetőkben ládák is vannak. Lásd: [[guide:seas|tengerek és szigetek]].

## A Parázsanya barlangja

Minden világban, ahol vannak kazamaták, egy ilyen barlang van: hatalmas üreg a láva szintjén, egy lávató körül, ahol a játék főellensége alszik. Egy [[DepthsCompass|mélységiránytű]] mutat rá. Lásd: [[guide:ember-mother|a Parázsanya]].

## Hogyan találsz építményeket

Írd be a /locate parancsot egy névvel, és megkapod a legközelebbit (lásd: [[guide:commands|parancsok]]):

| Építmény | Parancs |
|---|---|
| Falu | /locate village |
| Rom | /locate ruin |
| Kripta | /locate crypt |
| Szentély | /locate sanctuary |
| Eltemetett templom | /locate temple |
| Romos erőd | /locate fortress |
| Elsüllyedt város | /locate sunken_city |
| Hajóroncs | /locate shipwreck |
| Vízbe fúlt település | /locate drowned_town |
| Hajótemető | /locate ship_graveyard |

Parancsok nélkül fedezz fel: egy falu akkor kerül az útpontjaid közé, amikor 48 blokkon belülre érsz, egy kazamata 8 blokkon belül, a barlang 40-en belül. A térképész is árul útbaigazítást a legközelebbi kazamatához, és a legközelebbi nagy építményről is szól, ha 2048 blokkon belül tud egyről. A /locate egy nagy építményt legfeljebb 4096 blokkra keres.

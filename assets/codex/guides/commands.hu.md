# Parancsok

A parancsokat a csevegésbe írod: nyomd meg a **T**-t, vagy a **/** jelet, és a csevegés már beírt perjellel nyílik meg. Írás közben a csevegés parancsneveket, paramétereket és tárgyneveket javasol: a **Tab** elfogadja a javaslatot, a **Felfelé** és a **Lefelé** lépked köztük. Ha egy sorról már tudni, hogy hibás, a csevegés megmutatja, mit válaszolna a szerver.

## Ki használhatja őket

- **Egyjátékosban** minden parancsot futtathatsz.
- **Szerveren** a */list*, a */report*, az */orders* és a hivatalos szerver parancsai (*/party*, */profile*, */workshop*) mindenkié. Minden más parancs, a modok által hozzáadottak is, az **operátoroké**; a többiek ezt kapják: „Operátornak kell lenned a /… használatához”. Hogyan lehetsz az, arról lásd: [[guide:multiplayer|többjátékos mód]].
- Egy parancs válaszát csak az látja, aki beírta.

## Az összes parancs

- */time set <dawn|day|noon|dusk|night|midnight|óra>*: előreugrik addig, amikor az óra legközelebb ezt mutatja; a */time add <óra>* eltelni hagy ennyi órát.
- */give <tárgy> <darab> [játékos]*: tárgyakat ad neked vagy a megnevezett játékosnak.
- */gamemode <survival|creative|adventure|spectator>*: a saját játékmódodat váltja.
- */spectator*: nézővé tesz, vagy visszaadja az előző módodat.
- */gamerule <szabály> [true|false]*: be- vagy kikapcsolja a világ egy szabályát, vagy megmondja az állását.
- */weather <clear|rain|thunder> [másodperc]*: beállítja az időjárást.
- */difficulty <peaceful|easy|normal|hard>*: beállítja a világ nehézségét.
- */locate <hely>*: megkeresi a legközelebbi biomot, falut, kazamatát, hajóroncsot, tengeri csodát vagy barlangi biomot.
- */tp <x> <y> <z>*: ezekre a koordinátákra visz; a */tp <játékos>* egy játékoshoz visz.
- */giant <titan|wyrm|behemoth> [méret]*: óriást hoz eléd; a */giant kill* a legközelebbit teríti le. Lásd: [[guide:giants|az óriások]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <blokk> [fill] [shape] [cells]*: két sarok közti dobozt tölt ki egy blokkal vagy *air* (levegő) értékkel; az */undo* visszavonja, a */redo* újra elvégzi az utolsó szerkesztésedet. Lásd: [[guide:architect|az Építész mód]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: a kezed nélkül változtatja a blokkokat (lásd lent: Építés).
- */summon <lény> [darab] [x] [y] [z] [baby|tame|still]*: lényeket hoz; a */kill <all|hostiles|animals|items|lény|id> [sugár] [tame]* eltünteti őket (lásd lent: Lények).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: rád vagy egy játékosra hatnak (lásd lent: Játékosok).
- */explode*, */lightning*, */sound*, */title*: a látványért (lásd lent).
- */find <blokk> [sugár]*: megmondja, hol a legközelebbi ilyen blokk, legfeljebb 128 blokkra; a */seed* a világ magját mondja meg.
- */agent <on|off>*: egyjátékosban engedi, hogy a gépeden futó program, egy MI-ügynök, például a Claude Code, játék közben a nevedben cselekedjen a világodban: látja, hol vagy, olvassa a blokkokat, épít, parancsokat futtat, ír a csevegésbe. Minden építése egy szerkesztés, amelyet az */undo* visszavon. Amíg be nem kapcsolod, ki van kapcsolva; az */agent off* vagy a világ elhagyása kikapcsolja.
- */claude <üzenet>*: a saját világodban Claude-hoz szól, aki veled épít, melletted játszik, vagy ha kéred, átveszi az irányítást; magában a */claude* a szálait nyitja meg. Ehhez Claude Code kell a gépedre. Lásd: [[guide:claude|Claude]].
- */list*: felsorolja az online játékosokat. Mindenkié.
- */report <játékos> <ok>*: jelent egy játékost a hivatalos szerver moderátorainak. Mindenkié.
- */bug [mi romlott el]*: megőrzi, amit a számítógép egy épp látott hibáról tud, annak, aki majd keresi: az utolsó perc filmjét, a szerver oldalán pedig (egyjátékos módban ez a tiéd) az egész játékot a megnyitása óta, amely lépésről lépésre újra lejátszható. A játék mappájának *bug-reports/* mappájába kerül, és sehová sem küldi el. Mindenkié.
- */op <játékos>*, */deop <játékos>*: operátorrá tesz egy játékost, vagy elveszi ezt a jogát.
- */kick <játékos> [ok]*: lecsatlakoztat egy játékost.
- */ban <játékos> [ok]*, */pardon <játékos>*: kitilt egy játékost, vagy feloldja a tiltását.
- */track lay <elrendezés>*, */track lift [all]*, */track list*: sínpályát fektet, felszedi, vagy felsorolja a pályákat; */train spawn <kocsi>*, */train remove*, */train list*: kocsit tesz a legközelebbi sínre, elveszi, vagy felsorolja a vonatokat. Lásd: [[guide:trains|a vonatok]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <játékos>*: az engedélylistát kezeli.
- */transfer <játékos> <host:port>*: egy másik szerverre küld egy játékost.
- */vehicle <spawn|save|anchor|remove|list> [név]*: tervrajzból elindít előtted egy járművet, tervrajzként menti a legközelebbit, lehorgonyozza vagy elengedi, eltávolítja, vagy felsorolja őket. Lásd: [[guide:vehicles|a járművek]].
- */station list*, */station tp <állomás>*, */station found <név> <low|polar|fixed>*, */station unlink <állomás>*: felsorolja az űrállomásokat, az egyikhez visz, alapít egyet, vagy elengedi a Fonalát. Lásd: [[guide:orbital-stations|az űrállomások]].
- */disaster <tornado|eruption|tsunami> [erő] [távolság] [másodperc]*, */disaster stop*, */disaster list*: katasztrófát hív, leállítja, vagy megmondja, mi tombol. Lásd: [[guide:disasters|a katasztrófák]].
- */orders*, */orders take <szám>*, */orders drop <szám>*: a hozzád legközelebbi falusi tábla rendelései. Mindenkié. Lásd: [[guide:trading|kereskedés]].
- */reload*: újraolvassa a tartalomfájlokat: blokkokat, tárgyakat, recepteket, lényeket.
- */packs*: a játék csomagjai, melyik van bekapcsolva a világban, a verzióik és a modjaik állapota; */modules*: a világ be- és kikapcsolt hivatalos moduljai, és az élménye.
- */savemap <név> <x1> <y1> <z1> <x2> <y2> <z2>*: a két sarok közti dobozt mentett térképként írja ki a játék mappájának *saved_maps/* mappájába, hogy egy csomag vihesse.
- */party*, */profile*, */workshop*: a hivatalos szerveren (lásd lent).

A *<csúcsos zárójelben>* lévő szavak kötelezők; az *[ok]* elhagyható. Az *a|b* azt jelenti: a szavak egyike.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

A darabszám kötelező, és 0-nál nagyobb egész szám. A tárgyakat te kapod, aki a parancsot beírta, vagy az a játékos, akit utána megnevezel: */give oak_log 64 Alice*. Ami nem fér a leltáradba, a lábadhoz esik, legfeljebb további 36 köteg; az ezen felüli elvész, és a válasz megmondja, mennyi.

### Tárgynevek

Egy tárgy neve az angol neve kisbetűvel, szóköz helyett aláhúzással: a [[OakLog]] neve *oak_log*, a [[IronIngot]] neve *iron_ingot*. A kis- és nagybetű nem számít, és az *OakLog* is működik. A csevegés írás közben javasol neveket.

Néhány tárgy parancsneve eltér attól a névtől, amelyet látsz:

{{table commands.renamed | Tárgy | Parancsnév}}

Minden tárgy a [[page:items|tárgyak oldalán]] van.

## /time

A */time set day* (vagy *noon*) a következő délre ugrik, a */time set night* (vagy *midnight*) a következő éjfélre, a *dawn* és a *dusk* 6 és 18 órára; egy szám a nap órája: */time set 7.5*. A */time add 3* három órát hagy eltelni. Az óra ott számít, ahol állsz: kerek világban minden helynek saját órája van (lásd: [[guide:weather|nappal, éjszaka és időjárás]]). Az óra sosem megy vissza, és szerveren mindenkinek megváltozik az idő.

## /weather

A */weather clear*, a */weather rain* vagy a */weather thunder* elindítja azt az időjárást, annyi időre, ameddig magától tartana, vagy a megadott másodpercekre (*/weather rain 600*), aztán a ciklus a megszokott módon folytatódik. Az egész világra vonatkozik.

## /gamemode

A */gamemode creative*, a */gamemode survival* vagy a */gamemode adventure* csak a saját játékmódodat váltja. A kis- és nagybetű nem számít. Ha repülés közben lépsz ki a kreatívból, leszállsz. A */spectator* nézővé tesz: láthatatlanul repülsz át a blokkokon, és semmihez sem érsz hozzá; újra beírva visszaadja az előző módodat. Lásd: [[guide:game-modes|játékmódok]].

## /gamerule

A */gamerule hunger false* kikapcsolja a világ egy szabályát, a *true* visszakapcsolja; a */gamerule hunger* megmondja az állását. A *keep_inventory* kivételével új világban minden szabály be van kapcsolva, hacsak a Szabályok panelen másképp nem állítottad, és mentéskor a világ megőrzi őket.

- *hunger*: az étel fogy. Kikapcsolva tele marad.
- *natural_regen*: az életerő magától visszatér. Kikapcsolva csak a főzetek gyógyítanak.
- *fall_damage*: az esés sebez.
- *mob_spawning*: a lények maguktól jönnek. Kikapcsolva csak az idézőtojások hozzák őket.
- *item_drops*: ami összetörik vagy meghal, elejti a tárgyait, és a halottak is a sajátjukat. Kikapcsolva semmi sem esik le, és a halottak megtartják a leltárukat.
- *keep_inventory*: alapból kikapcsolva. Bekapcsolva a halottak megtartják a leltárukat és a tapasztalatukat; ami összetörik vagy meghal, továbbra is ejt: */gamerule keep_inventory true*.
- *daylight_cycle*: telik a nap. Kikapcsolva a napszak egy helyben áll.
- *weather*: az időjárás magától változik. Kikapcsolva olyan marad, amilyen.
- *pvp*: a játékosok sebezhetik egymást.
- *combat*: hogyan harcolnak a játékosok a fegyvereikkel, *crossed* (keresztező pengék, az alapértelmezett) vagy *classic*: */gamerule combat classic*. A klasszikus a régi szabályokat tartja: elsietett ütések, ugrásos kritikus találatok, minden találat után egy sebezhetetlen pillanat, és a fejsze leveri a pajzsot.
- *derailing*: a kanyarban túl gyorsan hajtott vonat letér a [[guide:trains|sínről]], és összetöri, ami az útjába kerül. Kikapcsolva a sínen marad.

Mozdulatcsaládonként egy szabály van, amelyet a hivatalos hálózat játékai maguknak állítanak be (parkourpályán nincs felhúzódás, arénából kilökött játékost semmi sem ment meg):

- *sliding*: a csúszás, a belőle ugrott nagy ugrás és a gurulás. Kikapcsolva a Csúszás / gurulás semmit sem csinál, és a kemény landolás azonnal sebez.
- *mantling*: felhúzódás egy egy-két blokk magas párkányra. Kikapcsolva a párkány megállít.
- *wall_kicking*: a levegőben egy falnak ugorva elrúgod magad tőle.
- *gliding*: kinyílnak a szárnyak. Kikapcsolva nem, siklás közben pedig összecsukódnak.
- *flapping*: a szárnyak képességei: a csapások, a [[StormWings|Viharszárny]] rohama, a [[VeilWings|Fátyolszárny]] lebegése és a meglovagolt viverna szárnycsapásai. Kikapcsolva a szárnyak csak siklanak, a viverna pedig lefelé siklik.
- *grappling*: a láncos csáklya vagy a fénykötél horga megkapaszkodik. Kikapcsolva nem dobható ki, a kint lévő lánc pedig elenged.
- *ziplining*: a játékosok felakaszkodnak a kötélpályákra. Kikapcsolva a kábel nem fogható meg, aki rajta van, elengedi.
- *bouncing*: az ugrógombák visszadobnak. Kikapcsolva a kalapjuk csak felfogja az esést.
- *blinking*: az éterrúnák (az éterlépés, az emelkedő oszlop és az éterhíd). Kikapcsolva egy rúna sem sül el; a már megidézett oszlop vagy híd végigfut.
- *climbing*: a [[IceAxe|jégcsákányok]] beleakadnak a falakba. Kikapcsolva nem, és aki mászik, elengedi.
- *air_jumping*: a [[GustAnklet|széllökés-bokaperec]] még egyet ugrik a levegőben. Kikapcsolva az Ugrás a levegőben nem ugrik.
- *rocketing*: a [[RocketBoots|rakétacsizma]] tol, amíg a levegőben tartod az Ugrást. Kikapcsolva nem tol.
- *slow_falling*: a [[DownCape|pehelyköpeny]] fékezi az esést, amíg tartod az Ugrást. Kikapcsolva nem fékez.
- *charged_jumping*: a [[SpringSoles|rugós talp]] ugrást tölt, amíg a földön tartod a Lopakodást, és magasabbra pattan. Kikapcsolva az ugrás sima ugrás.
- *slamming*: az [[AnvilHeels|üllősarok]] becsapódik, ha a levegőben megnyomod a Lopakodást. Kikapcsolva nem.
- *gusting*: a [[GustBellows|széllökés-fújtató]] fúj a kiegészítő gombra. Kikapcsolva nem fúj.
- *dashing*: a [[DashBracer|rohamkarvédő]] rohan a kiegészítő gombra. Kikapcsolva nem.
- *jetpacking*: a [[Jetpack|rakétahátizsák]] tol és fékez, ahol kevés a súlyod. Kikapcsolva nem tol.
- *magnetising*: a [[MagneticBoots|mágnescsizma]] odatart ahhoz, aminek nekisodródsz. Kikapcsolva semmit sem fog meg, és elenged.
- *auto_stepping*: érintésvezérléssel ugrás nélkül fellépsz egy blokkra. Kikapcsolva ugranod kell.
- *finger_aiming*: érintésvezérléssel ujjal célozhatod meg a blokkokat. Kikapcsolva mindenki a célkereszttel céloz.

## /difficulty

A */difficulty peaceful*, *easy*, *normal* vagy *hard* beállítja a világ nehézségét. A békés a következő ütemben minden ellenséges lényt eltávolít. Hogy a nehézség hogyan változtatja az ellenségek sebzését, az a [[guide:combat|harc oldalán]] van.

## /locate

A */locate* megkeresi a hozzád legközelebbi ilyen helyet, és a koordinátáival meg a távolságával válaszol, például: „A legközelebbi falu: 412 -880, 976 blokkra”. A keresés eltarthat egy pillanatig; a válasz akkor jön, amikor kész.

| Parancs | Mit keres | Minek a koordinátái |
|---|---|---|
| */locate biome <biom>* | Egy biom, 4096 blokkon belül | Egy oszlopa (X és Z) |
| */locate village* | Egy falu, 4096 blokkon belül | A közepe (X és Z) |
| */locate ruin* | Egy rom, 2048 blokkon belül | Az ajtaja (X, Y és Z) |
| */locate crypt* | Egy kripta, 2048 blokkon belül | Az ajtaja (X, Y és Z) |
| */locate sanctuary* | Egy szentély, 2048 blokkon belül | Az ajtaja (X, Y és Z) |
| */locate temple* | Egy eltemetett templom, 4096 blokkon belül | A bejárata (X, Y és Z) |
| */locate fortress* | Egy romos erőd, 4096 blokkon belül | A bejárata (X, Y és Z) |
| */locate sunken_city* | Egy elsüllyedt város, 4096 blokkon belül | A bejárata (X, Y és Z) |
| */locate shipwreck* | Egy hajóroncs, 2048 blokkon belül | A ládája (X, Y és Z) |
| */locate drowned_town* | Egy vízbe fúlt település, 4096 blokkon belül | A helye (X, Y és Z) |
| */locate ship_graveyard* | Egy hajótemető, 4096 blokkon belül | A helye (X, Y és Z) |
| */locate blue_hole* | Egy kék lyuk, 4096 blokkon belül | A helye (X, Y és Z) |
| */locate barrier_reef* | Egy korallgát, 4096 blokkon belül | A helye (X, Y és Z) |
| */locate sargasso_sea* | Egy hínártenger, 4096 blokkon belül | A helye (X, Y és Z) |
| */locate lush_caves* | Buja barlangok, 2048 blokkon belül | Egy pontjuk (X, Y és Z) |
| */locate crystal_caves* | Kristálybarlangok, 2048 blokkon belül | Egy pontjuk (X, Y és Z) |
| */locate basalt_galleries* | Bazalttárnák, 2048 blokkon belül | Egy pontjuk (X, Y és Z) |
| */locate limestone_halls* | Mészkőcsarnokok, 2048 blokkon belül | Egy pontjuk (X, Y és Z) |
| */locate glowworm_grottoes* | Világítóférgek barlangjai, 2048 blokkon belül | Egy pontjuk (X, Y és Z) |

- Buja barlangok, kristálybarlangok és bazalttárnák csak mély világokban vannak.
- A falvak vagy kazamaták nélkül létrehozott világ azt válaszolja, hogy nincs benne ilyen.
- A tenger csodái csak azokban a világokban vannak, amelyekben az új tengerek megvannak. Lásd: [[guide:seas|tengerek és szigetek]].
- Hogy mit rejtenek a falvak és a kazamaták, arról lásd: [[guide:structures|építmények]].

### Biomkulcsok

A */locate biome* egy biom kulcsát várja, például */locate biome jungle*. A mod által hozzáadott biomot a névterével írd, például *mymod:name*; az alapjátéké így is írható: *rustcraft:jungle*.

{{table commands.biomes | Biom | Kulcs}}

## /tp

A */tp 412 70 -880* oda visz, a lábad 70-es magasságban: az egész X vagy Z a blokk közepét jelenti. A *~* koordináta az, ahol vagy, a *~10* vagy *~-10* pedig ennyi blokkra onnan: a */tp ~ ~50 ~* 50 blokkal feljebb visz. Válassz a talaj feletti magasságot, különben beleérkezel; a */locate* által adott koordináták jó kiindulópontok.

A */tp Alice* oda visz, ahol Alice áll, akár egy falra is, ha azon jár; a szóközös név idézőjelbe kerül: */tp "Bad Guy"*.

## Építés

Ezek a parancsok úgy változtatják a blokkokat, mint az [[guide:architect|Építész mód]], de az eszközei nélkül: mindegyik egy szerkesztés, amelyet az */undo* visszavon. A koordináták *~* jellel is írhatók, mint a */tp* esetén.

- */fill 0 64 0 10 70 10 stone hollow*: a blokk után, ebben a sorrendben és egyenként elhagyhatóan, a kitöltött mezők (*solid*, *hollow*, *walls*, *outline*), a forma (*cuboid*, *cylinder*, *sphere*) és a változtatható mezők (*all*, *empty* az üresekre, *blocks* azokra, amelyekben van valami).
- */setblock ~ ~ ~5 oak_door@south*: egy blokkot rak le; az ajtó vagy az ágy egészben jön.
- */replace 0 64 0 10 70 10 stone glass*: egy dobozban az egyik fajta minden blokkját egy másikra cseréli; az *air* mindkét oldalon működik.
- */copy 0 64 0 10 70 10*, aztán */paste 40 64 0 90 skip_air*: lemásol egy dobozt, aztán oda teszi le a legalsó sarkával, 90, 180 vagy 270 fokkal elforgatva, az üres mezői nélkül, ha azt írod, hogy *skip_air*. A */cut* másol, aztán kiürít.
- */stack 0 64 0 10 70 10 east 3*: háromszor megismétel egy dobozt a megadott irányba: *north*, *south*, *east*, *west*, *up* vagy *down*.
- A */blueprint save hut 0 64 0 10 70 10* a játék mappájába ment egy dobozt, a */blueprint load hut* lemásolja, készen a */paste* parancsra bármelyik világban, a */blueprint list* pedig felsorolja őket.

A blokkot úgy nevezd meg, mint a */give* parancsnál, az irányával egy *@* után, ha van: *oak_stairs@north*. Több, vesszővel elválasztott blokk keveréket ad: a *stone,stone,cobblestone* kétharmad részt kő.

## Lények

- */summon sheep*: egy juh oda, ahová célzol, vagy épp eléd. */summon wolf 3 ~ ~ ~10 tame*: három szelíd farkas tíz blokkal délebbre. A *baby* kölyökké teszi, a *still* egy helyben tartja. Egyszerre legfeljebb 64; a főellenségek a maguk módján jönnek, az óriások pedig a */giant* paranccsal.
- */kill hostiles*: eltünteti a 64 blokkon vagy a megadott sugáron belüli ellenséges lényeket: */kill sheep 20*. Az *items* a földön heverő tárgyakat takarítja el. A főellenségek, a hátasok lovassal és a szelíd lények maradnak, és a válasz megmondja, hányat kímélt meg és miért. Ha a saját szelíd lényeidet is el akarod tüntetni, nevezd meg a fajtájukat, és írd mögé, hogy *tame*: */kill wolf 8 tame*. Más játékosokéi mindig maradnak. Egy lény azonosítója, amelyet Claude ki tud olvasni, csak azt az egyet tünteti el.

## Játékosok

- */effect swiftness 60 2*: a hatás, a másodpercei, a szintje, és egy játékos, ha nem neked szól: */effect swiftness 60 2 Alice*. Az */effect clear* mindet megszünteti.
- */heal*: visszaadja az összes életerőt és ételt.
- */clear dirt*: elvesz tőled egy tárgyat, a */clear all* mindent, a viselt kiegészítőidet kivéve.
- */enchant sharpness 3*: megbűvöli a kezedben lévő tárgyat, szint nélkül a legmagasabbra.
- */spawnpoint*: ha meghalsz, ide térsz vissza, amíg nem alszol egy ágyban; */spawnpoint 0 64 0* egy másik helyhez.

## A látványért

- */explode ~ ~ ~20 6*: ekkora erejű robbanás ott, 4 egy TNT-é, legfeljebb 12. Az */undo* nem hozza helyre.
- */lightning ~10 ~*: egy oszlop legmagasabb blokkjába csap.
- */sound mob/sheep/cry1*: hangot játszik le a körülötted lévő játékosoknak, ha szeretnéd, 0 és 4 közötti hangerővel.
- */title The gates open | at midnight*: címet mutat minden képernyőn, a *|* után pedig egy sort alatta.

## A hivatalos szerveren

Ezek mindenkié, és csak a hivatalos szerveren működnek.

- */party invite Alex*: meghívja Alexet a csapatodba; Alex így válaszol: */party accept*. Aki meghívott, az a vezető: ha a vezető belép egy portálba, az egész csapat ugyanabba a játékba megy. A */party list* a csapatot mutatja, a */party leave* kilép belőle, a vezető pedig */party kick* paranccsal kirúghat egy tagot.
- */profile*: megnyitja a profilodat: a szintedet, a szilánkjaidat és a rekordjaidat.
- */workshop*: megnyitja a kozmetikumok Műhelyét; a */workshop buy <kozmetikum>*, a */workshop equip <kozmetikum>* és a */workshop unequip <fajta>* ugyanezt teszi a csevegésből.

## /list

A */list* az online játékosokat adja, ábécérendben: „2 játékos online: Alex, Steve”. Bárki futtathatja.

## /report

A hivatalos szerveren a */report Alex insults in the chat* jelentést küld Alexről, akinek online kell lennie, a moderátoroknak; az ok kötelező, legfeljebb 200 karakter. Bárki futtathatja, óránként néhányszor. Máshol azt válaszolja, hogy csak a hivatalos szerveren érhető el. A csevegés minden szerveren legfeljebb 5 üzenetet fogad el egy játékostól 10 másodperc alatt.

## Operátori parancsok

Ezekkel dől el, ki játszhat egy dedikált szerveren.

- */op Alex*, */deop Alex*: operátorrá teszi Alexet, vagy elveszi ezt a jogát.
- */kick Alex too loud*: lecsatlakoztatja Alexet, aki ezt látja: „Kirúgtak a szerverről: too loud”.
- */ban Alex griefing*: lecsatlakoztatja Alexet, és onnantól nem engedi be, az okot is közölve. A */pardon Alex* feloldja a tiltást.
- */whitelist on* és */whitelist off*: bekapcsolva csak az engedélylistán lévő játékosok és az operátorok csatlakozhatnak. A */whitelist add Alex*, a */whitelist remove Alex* és a */whitelist list* kezeli.

A nevekben a kis- és nagybetű nem számít. A */kick* kivételével a játékosnak nem kell online lennie. A szóközös név idézőjelbe kerül: */ban "Bad Guy"*. Realmen a tagokat a Realmek fülön kezeled, és csak a */kick* működik.

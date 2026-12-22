# Vozidla

Lodě, auta, letadla a vzducholodě se staví blok po bloku a pak se pohybují podle fyziky: vozidlo plave na vodě, kterou jeho trup vytlačí, jede na kolech, letí na křídlech. Může v něm být kterýkoli blok; do pohybu ho uvede pár dílů.

## Stavba

1. Polož [[VehicleCore|jádro vozidla]] tam, kde chceš začít: opustí mřížku světa a stane se vozidlem o jednom bloku, zakotveným, aby při stavbě nespadlo.
2. Pokládej bloky k němu a k blokům na něm: patří vozidlu, ne světu. Rozbíjej je jako každý jiný blok.
3. Dej kormidlo tam, kde sedí řidič: je otočené dopředu ve směru vozidla.
4. Použij jádro (pravé tlačítko) s prázdnou rukou nebo s nástrojem a zvedneš kotvu: vozidlo spadne, plave nebo se rozjede. Dalším použitím ji spustíš tam, kde je. Uslyšíš řetěz a řádek nad lištou řekne, co se stalo. S blokem v ruce ho pravé tlačítko položí k jádru jako ke každému bloku.

Všechny díly se vyrábějí: jak, ukáže prohlížeč předmětů. V tvořivém režimu před tebe */vehicle spawn* vypustí hotové vozidlo: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* nebo *airship*. */vehicle save <name>* uloží nejbližší vozidlo jako plán a */vehicle spawn <name>* ho vypustí znovu.

## Díly

| Díl | Co dělá |
|---|---|
| Kormidlo | Místo řidiče; předek vozidla je tam, kam míří |
| Motor | Dává sílu vrtulím a kolům; víc motorů, víc síly. Spaluje palivo |
| Vrtule | Tlačí ve směru, kam míří, ve vzduchu, a ve vodě čtyřikrát silněji; potřebuje motor |
| Kolo | Jede po zemi, osa míří stejným směrem jako kolo; kola před středem zatáčejí. Dej je do rohů spodní vrstvy: drží trup kousek nad zemí |
| Křídlo | Plochá deska, která nese a stabilizuje, když přes ni proudí vzduch nebo voda |
| Klapka | Křídlo, které řidič natáčí: podle místa výškovka, křidélko nebo směrovka |
| Balon | Zvedá ve vzduchu a drží výšku vozidla |
| Tryska | Silně tlačí ve směru, kam míří, bez motoru; spaluje palivo dvakrát rychleji |
| Gyroskop | Drží vozidlo rovně a otáčí ho kolem svislé osy |

Když držíš díl, nejbližší vozidlo ukazuje, jak se bude pohybovat: těžiště (zlaté), předek (bílý), směr, kterým tlačí každá vrtule (zeleně) a tryska (oranžově), vztlak každého křídla (modře) a každé kolo.

## Palivo

Motory a trysky spalují to, co pec: [[Coal|uhlí]], [[Charcoal|dřevěné uhlí]], prkna, klacky, kbelík lávy. Použij palivo na motor nebo trysku (pravé tlačítko) a naliješ jedno do nádrže vozidla, která pojme dvacet uhlí; při plížení k nim místo toho položíš blok. Motor na plný výkon spálí uhlí za 80 sekund, jako pec; naprázdno nebo zakotvené vozidlo nespaluje nic. Bez paliva se motory a trysky zastaví; balony, křídla a gyroskopy žádné nepotřebují. Vozidlo vypuštěné příkazem */vehicle spawn* má plnou nádrž a vozidlo řízené v tvořivém režimu nespaluje nic.

## Plavání

Každý blok váží tolik co jeho materiál: prkna plavou, kámen a železo klesají. Počítá se i vzduch uzavřený trupem: podpalubí se zdmi ze všech stran, otevřené jen nahoře, unese těžký trup, dokud dírou v podlaze nebo ve zdi nezačne téct voda.

## Lodě

Loď se dá postavit z modulů trupu, každý je celý kus trupu široký 3, 5 nebo 7 bloků: příď, tolik sekcí, kolik chceš, a záď. První přilož k boku [[AnchorWinch|kotevního rumpálu]], jádra lodi (použitý s prázdnou rukou spouští nebo zvedá kotvu jako jádro vozidla), a další vždycky k předchozímu. Na palubu patří [[HelmSeat|kormidelní sedadlo]], [[ShipWheel|lodní kormidlo]] nebo [[Wheelhouse|kormidelna]], všechna kormidla čelem dopředu, [[Cabin|palubní nástavba]] a [[Lifeboat|záchranné čluny]].

- [[OutboardMotor|Přívěsný motor]] na zrcadle zádi je motor i vrtule v jednom: spaluje palivo a při zatáčení se natáčí.
- [[ShipScrew|Lodní šroub a kormidlo]] pod zádí tlačí silněji než vrtule, ale potřebuje motory; jeho kormidlo loď otáčí, jen když se pohybuje. [[ShipFunnel|Komín]] je motor, který vydá za tři.
- [[SailMast|Stěžeň a hlavní plachta]] palivo nepotřebují: pohyb dopředu plachtu napne a loď žene mořský vítr, nejlíp z boku, o něco méně zezadu a vůbec ne přímo proti němu. Vítr se během několika dní pomalu stáčí dokola.
- [[Foresail|Čelen a přední plachty]] na přídi, kosatka a stěhovka, dovolí všem plachtám na lodi táhnout ostřeji proti větru: loď s nimi vypluje výš, než se dostane do mrtvého úhlu, a ostře proti větru pluje líp.
- V dešti vítr sílí a nejvíc fouká za bouřky. Jak sílí, plachty se zkrátí jednou a pak podruhé: trochu klesnou a táhnou méně, takže loď v bouři pluje asi tak rychle jako v dobrém větru a nepřevrátí se.
- U kormidla lodi s plachtami ukazuje větrná růžice v rohu, odkud vítr fouká vůči přídi, jak silně, kurz k větru (Zadní vítr, Zadoboční vítr, Boční vítr, Ostrý boční vítr, Ostře proti větru, V mrtvém úhlu), jak moc plachty v tom směru táhnou a kolikrát jsou zkrácené. Vlajka na vrcholu stěžně vlaje po větru a vítr kreslí na vodě kolem tebe pruhy, tím víc, čím silněji fouká.

Barvivo použité na trup, kormidelnu, nástavbu, komín nebo záchranný člun ho obarví, jedno barvivo na modul: modrá barviva dají námořnickou modř, bílé a světle šedé bílou, červené, oranžové, růžové a purpurové červenou, zelené a limetkové zelenou, černé a šedé černou a hnědé nebo žluté vrátí lakované dřevo. Trupy se barví na bocích, s pruhem u vodorysky, který se od barvy odlišuje; nástavby na stěnách, se sladěným lemováním. Nátěr pod vodou, paluby a mosaz zůstanou, jak jsou.

Pod palubou může mít loď místnosti. Trupy široké 5 a 7 mají duté díly: [[HollowHull|sekce podpalubí]], [[HullBulkhead|přepážku]] na uzavření každého konce podpalubí a [[HullCompanion|průlez]], jehož otevřený poklop a žebřík tě dostanou dolů a zase nahoru. Podpalubí je 2 bloky vysoké: choď v něm, stav v něm, dej do něj palandy, truhly nebo strojovnu. Vzduch, který uzavírá, nese loď stejně vysoko jako plný trup a zatížený kýl pod ním ji drží rovně. Poklopem voda nevteče, ale díra pod čarou ponoru podpalubí zaplaví.

Na otevřeném moři běží pod loděmi vlny: lodě se s nimi zvedají, houpou a naklánějí, malá víc než velká, a v dešti a bouři ještě víc; jezírka a úzké zátoky zůstávají klidné. Plující loď rozstřikuje od přídě vodu a nechává za sebou pěnovou brázdu, která postupně mizí. Slyšíš pleskání vody o trup a dřevěný trup, jak při houpání vrže.

Velké lodě se staví z trupů širokých 9: [[GreatBow|velká příď]], [[GreatHull|sekce velkého trupu]] a [[GreatStern|velká záď]] a v podpalubí [[GreatHollowHull|velké sekce podpalubí]], [[GreatBulkhead|velká přepážka]] a [[GreatCompanion|velký průlez]], s podpalubím vysokým 3 bloky. Na jejich palubách:

- [[PassengerDeck|Paluba pro cestující]] s kajutami, sedm bloků široká a pět dlouhá, se staví na střechu té pod ní: dvě nebo tři tvoří paluby zaoceánské lodi. Navrchu je kormidlem [[ShipBridge|můstek]], jehož křídla sahají až k bokům lodi.
- [[DeckCrane|Palubní jeřáb]]: použij ho s prázdnou rukou a přenese, co je v nejbližší nádobě na břehu (v truhle na nábřeží, do 10 bloků vodorovně a 9 dolů), do nejbližší nádoby na palubě, kolik se vejde; použij ho při plížení a náklad vrátí na břeh. Rameno se vychýlí, hák sjede pro náklad a přenese ho; pár sekund mu to trvá.
- [[SternRamp|Záďová rampa]] stojí na zádi jako vrata. Použitím ji spustíš: konec dosedne na nábřeží nebo břeh za lodí, nebo visí nad vodou. Vyjeď po ní autem, zastav na palubě a auto popluje s lodí kamkoli, dokud s ním nevyjedeš ven. Dalším použitím rampu zvedneš, když jí nic nestojí v cestě.

Takhle jsou postavené *ferry* a *liner*: */vehicle spawn ferry*, */vehicle spawn liner*.

## Pod mořem

Ponorka se staví z tlakových trupů, 5 širokých a 5 hlubokých: [[PressureBow|příď ponorky]], sekce [[PressureHull|tlakového trupu]], [[PressureStern|záď a šroub ponorky]] na závěr a mezi nimi [[BallastTank|balastní nádrže]]. Každá sekce má místnost širokou 3 a vysokou 2 nad podlahou s bateriemi; sekce za sebou ji sdílejí a uzavírá ji nádrž, příď nebo záď. [[PortholeHull|Okny]] se díváš na moře, [[ConningTower|velitelská věž]] nese nástavbu a poklop a [[HelmSeat|kormidelní sedadlo]] na podlaze místnosti je kormidlo. Rumpál, tedy jádro, patří na palubu.

- **Ponoření.** U kormidla Plížení zaplaví balastní nádrže: loď ztěžkne a klesá. Skok je vyfoukne a loď stoupá. Pusť pod hladinou obojí a loď drží hloubku: nádrže naberou nebo vypustí, co je potřeba, a hloubková kormidla ji drží tam, kde jsi klávesy pustil. Na hladině zůstanou nádrže, jak jsou.
- **Poklop.** Použij velitelskou věž a otevřeš nebo zavřeš její poklop, za nástavbou, nad žebříkem do místnosti. Pod vodou se neotevře a dokud je otevřený, nádrže se nezaplaví: před ponorem ho zavři.
- **Dýchání.** Vzduch v uzavřené místnosti zůstává: posádka dýchá v jakékoli hloubce a okny vidí moře.
- **Šroub.** Elektromotor v zádi vydá za tři motory a spaluje palivo lodi; zatáčí se kormidlem.
- **Ukazatel.** U kormidla ukazuje řádek nad lištou hloubku pod hladinou a jak jsou nádrže plné.
- [[Searchlight|Světlomet]] na palubě vrhá za plavby dopředu silný paprsek, pod vodou v kteroukoli hodinu a nad ní v noci. Použitím ho vypneš nebo zapneš.

[[DivingBell|Potápěčský zvon]] visí z jeřábku na zrcadle zádi. Použitím ho na laně spustíš až blok nad dno, nejvýš 24 bloků hluboko, a dalším použitím vytáhneš. Zvon si drží vzduch v jakékoli hloubce: vplav do něj zespodu a nadechni se, nebo slez po jeho laně.

Takhle jsou postavené *submarine* a *tender*, která nese potápěčský zvon: */vehicle spawn submarine*, */vehicle spawn tender*. Na předváděcí ploše plavou nad jámou vykopanou dost hluboko na ponor.

## Přístav

Přístav se staví z bloku [[QuayStone]], podél vody lemovaného [[QuayEdge|hranou nábřeží]], s [[Bollard|úvazníky]] na uvazování lodí.

- **Uvázání.** Použij [[MooringLine|kotevní lano]] na loď tam, kde ho chceš uvázat, a pak na úvazník nebo [[MooringBuoy|kotvicí bóji]] do 24 bloků: spojí je lano. Když loď klidně leží, visí volně, a napnuté ji drží proti větru, vlnám i vlastním motorům. Použij ho znovu na loď, nebo s prázdnou rukou na sloupek, a lano odvážeš a vezmeš si ho zpátky. Loď unese až osm lan. Rozbij úvazník nebo bóji a jejich lana se uvolní a spadnou tam.
- **Bóje** se dávají do vody: jejich plovák se nad nimi houpe na vlnách.
- [[LighthouseLantern|Lucerna majáku]] svítí pořád a v noci krouží její paprsek nad mořem.
- [[Slipway|Skluz]] je namazaná dřevěná dráha: loď na něm klouže ve směru, kterým byl položený, pryč od toho, kdo ho položil, a z konce sjede do vody.
- [[ShipGantry|Lodní portál]] na začátku skluzu, vedle jeho prvního bloku nebo bloku nad ním, staví jen lodě, přímo na skluzu, z toho, co máš u sebe, a z truhel vedle něj (v tvořivém režimu zadarmo), a pak je nechá sklouznout do vody.

Předváděcí plocha vozidel má podél nádrže přístav: nábřeží s uvázanými loděmi, bóji, na konci maják a skluz s portálem.

## Mořská řemesla

Moře tě i uživí:

- [[TrawlWinch|Vlečný jeřáb]] na zádi, čelem dopředu: použij ho s prázdnou rukou a spustí síť, a znovu, aby ji vytáhl. Dokud se síť táhne za zádí a loď pluje po otevřeném moři, nad vodou hlubokou aspoň 6 bloků, padají do truhel a nákladových prostorů na palubě mořské ryby (treska, makrela): tím víc, čím rychleji táhne a čím hlubší je voda. Nic nechytí, když loď stojí, v jezírkách a řekách ani nad mělčinami. Má ho *trawler*.
- [[CrabPot|Past na kraby]] použitá na vodě klesne ke dnu a označí ji bóje. Pod aspoň 3 bloky vody se pomalu plní kraby a humry; použij bóji a vytáhneš úlovek, past zůstane dole s novou návnadou. Mořské ryby, krabi a humři se pečou v peci.
- [[TradePost|Přístavní úřad]] je truhla, která rozdává zakázky na doručení: každý den se plní [[CargoCrate|nákladními bednami]] pro jiné úřady vzdálené aspoň 256 bloků, pro všechny stejnými. Vlož je do úřadu, pro který jsou určené (řekne to popisek bedny): zaplatí mincemi, tím víc, čím je dál. Trasa potřebuje dva úřady postavené hráči.
- [[Lifeboat|Záchranný člun]] použitý s prázdnou rukou se spustí vedle své lodi a stane se samostatným člunem s přívěsným motorem a sedadlem: dojeď s ním na břeh nebo k jiné lodi, vrať se k boku a použij jeho prázdné uložení, a zase ho zvedneš na palubu.

## Řízení

Ke kormidlu si sedneš pravým tlačítkem a opustíš ho klávesou **Opustit kormidlo** (F).

| Klávesa | U kormidla |
|---|---|
| Pohyb dopředu, Pohyb dozadu | Tah vpřed, nebo vzad (pomaleji) |
| Pohyb doleva, Pohyb doprava | Zatáčení |
| Skok | Nahoru: stoupání na balonech, zvednutí na křídlech; u auta, které stoupat nemá čím, brzda |
| Plížit se / letět dolů | Klesání, střemhlav dolů |

Při řízení ukazuje řádek nad lištou rychlost, výšku a zbylé palivo. Ve třetí osobě kamera sleduje celé vozidlo.

Auto, které jeho kola neunesou, dvě na jedné straně nebo jedno na každém konci, leží na trupu: ten se šoupe po zemi a auto se sotva hýbe. Řekne to řádek nad lištou; dej kola do čtyř rohů.

Vodorovné křídlo nese, jako by bylo trochu zvednuté: letadlo postavené rovně vzlétne, jakmile jede dost rychle. Přitáhni nahoru a stoupáš dřív.

## Na palubě

Po palubě v pohybu chodíš jako po zemi: pohybuješ se s ní, otáčí se pod tebou a pohled se otáčí s ní. Sejdi přes její bok nebo ji nech moc naklonit a jsi zase ve světě, s rychlostí, kterou měla.

## Havárie

Čím tvrději vozidlo narazí, tím víc se ho rozbije, od místa nárazu dovnitř:

- **Přistání nebo ťuknutí** nerozbije nic.
- **Drsný náraz** rozbije moduly: každý opraví [[IronIngot|železný ingot]].
- **Tvrdý náraz** utrhne díly, nejdřív ty měkčí: sklo a vlnu před dřevem, dřevo před železem. Zůstanou ležet, kde spadnou: rozeber je jako každé vozidlo, i to, co je v jejich truhlách.
- **V plné rychlosti** se moduly roztrhnou na [[HullPlate|pláty trupu]], ze kterých se čtyři dají přetavit zpátky na železný ingot, a nádrž, ve které ještě je ergol, vybuchne.

Zraní to i ty na palubě a nejtvrdší havárii nepřežijí. Část nárazu ztlumí přistávací nohy. Dvě vozidla, která se srazí, si náraz rozdělí a lehčí utrpí víc. U kormidla lodi řekne alarm, kdy brzdit. Vozidlo rozříznuté vedví pokračuje jako dvě vozidla, každé s rychlostí, kterou mělo.

Vozidlo odstrčí každého, kdo mu stojí v cestě; nad 6 bloků za sekundu ho i zraní, tím víc, čím je rychlejší.

## Dobré vědět

- Vozidlo se zastaví tam, kde kolem něj není načtený svět, a čeká.
- Vozidlo ve světě se ukládá s ním, na svém místě.

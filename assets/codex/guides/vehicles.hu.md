# Járművek

Csónakokat, autókat, repülőket és léghajókat blokkról blokkra építesz, aztán a fizika mozgatja őket: a jármű úszik a vízen, amelyet a törzse kiszorít, gurul a kerekein, repül a szárnyain. Bármilyen blokk belekerülhet; néhány alkatrésztől indul el.

## Hogyan építs egyet

1. Tegyél le egy [[VehicleCore|járműmagot]], ahol kezdeni akarod: elhagyja a világ rácsát, és egyblokkos, lehorgonyzott jármű lesz belőle, hogy építés közben ne essen le.
2. Tegyél hozzá blokkokat, és azokhoz is továbbiakat: ezek a járműéi, nem a világéi. Ugyanúgy töröd ki őket, mint bármelyik blokkot.
3. Tegyél egy kormányállást oda, ahol a vezető ül: a jármű eleje felé néz.
4. Használd a magot (jobb gomb) üres kézzel vagy egy eszközzel, hogy felhúzd a horgonyt: a jármű leesik, úszik vagy gurul. Használd újra, hogy ott, ahol van, leereszd. Hallod a láncot, és a gyorssáv feletti sor megmondja, melyik történt. Ha blokk van a kezedben, a jobb gomb a maghoz teszi, mint bármelyik blokkhoz.

Minden alkatrész barkácsolható: a tárgyböngésző megmutatja, hogyan. Kreatívban a */vehicle spawn* egy kész járművet tesz eléd: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* vagy *airship*. A */vehicle save <név>* tervrajzként megőrzi a hozzád legközelebbi járművet, amelyet a */vehicle spawn <név>* újra elindít.

## Az alkatrészek

| Alkatrész | Mit csinál |
|---|---|
| Kormányállás | A vezető ülése; a jármű eleje arra van, amerre néz |
| Motor | Erőt ad a légcsavaroknak és a kerekeknek; több motor, több erő. Tüzelőt éget |
| Légcsavar | Arra tol, amerre néz, levegőben és vízben négyszer erősebben; motor kell hozzá |
| Kerék | Gurul a földön, a tengelye az iránya mentén áll; a középtől előrébb lévők kormányoznak. Tedd őket a legalsó réteg sarkaira: kissé a föld felett tartják a törzset |
| Szárny | Lapos lemez, amely emel és stabilizál, ha levegő vagy víz áramlik rajta |
| Fékszárny | Olyan szárny, amelyet a vezető mozgat: magassági kormány, csűrő vagy oldalkormány, attól függően, hol van |
| Ballon | Emel a levegőben, és tartja a jármű magasságát |
| Tolóhajtómű | Erősen tol arra, amerre néz, motor nélkül; kétszer olyan gyorsan égeti a tüzelőt |
| Giroszkóp | Egyenesen tartja a járművet, és elfordítja a függőleges tengelye körül |

Amíg egy alkatrészt a kezedben tartasz, a legközelebbi jármű megmutatja, hogyan fog mozogni: a tömegközéppontját (arany), az elejét (fehér), merre tol minden légcsavar (zöld) és tolóhajtómű (narancssárga), az egyes szárnyak emelését (kék) és az összes kereket.

## Tüzelő

A motorok és a tolóhajtóművek azt égetik, amit egy kemence: [[Coal|szenet]], [[Charcoal|faszenet]], deszkát, botot, lávásvödröt. Használj egy tüzelőt egy motoron vagy tolóhajtóművön (jobb gomb), hogy beletöltsd a jármű tartályába, amelybe húsz szén fér; ha inkább blokkot tennél hozzá, lopakodj. A teljes erővel járó motor 80 másodperc alatt éget el egy szenet, mint egy kemence; üresjáratban vagy lehorgonyozva a jármű semmit sem éget. Ha kifogy a tüzelő, a motorjai és a tolóhajtóművei leállnak; a ballonoknak, szárnyaknak és giroszkópoknak nem kell. A */vehicle spawn* paranccsal indított jármű tele tartállyal jön, a Kreatívban vezetett pedig semmit sem éget.

## Úszás

Minden blokk annyit nyom, amennyit az anyaga: a deszka úszik, a kő és a vas elsüllyed. A törzs által bezárt levegő is számít: egy minden oldalról körülzárt, csak felül nyitott raktér a nehéz törzset is fenntartja, amíg egy lyuk a fenekén vagy a falán be nem engedi a vizet.

## Csónakok és hajók

Hajót törzsmodulokból is építhetsz, mindegyik egy 3, 5 vagy 7 blokk széles, egész törzsdarab: egy orr, annyi szakasz, amennyit csak akarsz, és egy tat. Tedd az elsőt egy [[AnchorWinch|horgonycsörlő]] oldalához, ez a hajó magja (üres kézzel használva leereszti vagy felhúzza a horgonyt, mint egy járműmag), a következőket pedig mindig az előzőhöz. A fedélzetre [[HelmSeat|kormányülés]], [[ShipWheel|hajókormány]] vagy [[Wheelhouse|kormányállás]] kerül, mind előre nézve, meg [[Cabin|fedélzeti felépítmény]] és [[Lifeboat|mentőcsónakok]].

- A [[OutboardMotor|külmotor]] a tattükrön motor és hajócsavar egyben: tüzelőt éget, és kormányzáskor elfordul.
- A [[ShipScrew|hajócsavar és kormánylapát]] a tat alatt erősebben tol, mint egy légcsavar, de motorok kellenek hozzá; a kormánylapátja csak menet közben fordítja a hajót. Egy [[ShipFunnel|kémény]] három motorral ér fel.
- Az [[SailMast|árboc és nagyvitorla]] nem kér tüzelőt: az Előre felhúzza a vitorlát, és a tengeri szél hajtja a hajót, legjobban oldalszélben, kicsit gyengébben hátszélben, egyenesen széllel szemben pedig egyáltalán nem. A szél néhány nap alatt lassan körbefordul.
- Az [[Foresail|orrárboc és orrvitorlák]] az orrnál, vagyis két orrvitorla, a hajó minden vitorláját közelebb engedik a szélhez: egy ilyen hajó élesebben fordulhat a szélbe, mielőtt megáll, és éles szélben jobban megy.
- A szél esőben megélénkül, zivatarban a legerősebb. Ahogy erősödik, a vitorlák egyszer, aztán még egyszer reffelnek: kissé lejjebb jönnek és kevésbé húznak, így egy hajó viharban nagyjából úgy fut, mint jó szélben, és talpon marad.
- Vitorlás hajó kormányánál a sarokban lévő szélrózsa mutatja, honnan jön a szél az orrhoz képest, milyen erősen fúj, a vitorlázási irányt (hátszél, bő hátszél, oldalszél, éles oldalszél, éles szél, széllel szemben), mennyire húznak ott a vitorlák, és hányszor vannak reffelve. Az árboccsúcson a lobogó a széllel leng, és a szél csíkokat húz körülötted a vízen, annál többet, minél erősebb.

Ha festéket használsz egy törzsön, kormányálláson, fedélzeti felépítményen, kéményen vagy mentőcsónakon, befested, modulonként egy festékkel: a kék festékek tengerkéket adnak, a fehér és a világosszürke fehéret, a piros, a narancssárga, a rózsaszín és a bíbor pirosat, a zöld és a világoszöld zöldet, a fekete és a szürke feketét, a barna vagy a sárga pedig visszaadja a lakkozott fát. A törzsek a vízvonal feletti részükön kapják a színt, egy elütő vízvonalcsíkkal; a felépítmények a falukon, hozzá illő szegéllyel. Az algagátló festék, a fedélzetek és a rézrészek nem változnak.

A fedélzet alatt helyiségek is lehetnek. Az 5 és 7 széles törzseknek vannak üreges darabjai: [[HollowHull|raktérszakaszok]], egy [[HullBulkhead|válaszfal]], amely lezárja a raktér két végét, és egy [[HullCompanion|lejáró]], amelynek nyitott fedélzeti nyílása és létrája levisz és felhoz. A raktér 2 blokk magas: járkálj benne, építs bele, rendezz be ott ágyakat, ládákat vagy egy gépházat. A bezárt levegője ugyanolyan magasan tartja a hajót, mint a tömör törzs, az alatta lévő súlyozott tőke pedig egyenesen tartja. A fedélzeti nyíláson nem jön be víz, de egy vízvonal alatti lyuk elárasztja a rakteret.

Kint a nyílt tengeren hullámzás fut a hajók alatt: emelkednek, bukdácsolnak és dülöngélnek vele, egy kis csónak jobban, mint egy nagy hajó, esőben és viharban még jobban; a tavak és a szűk öblök nyugodtak maradnak. A haladó hajó permetet csap fel az orránál, és elhalványuló habcsíkot húz maga után. Hallod a törzsnek csapódó vizet, és a fatörzs nyikorgását, ahogy ring.

A nagy hajók a 9 széles törzsekből épülnek: egy [[GreatBow|óriás hajóorr]], [[GreatHull|óriás hajótestek]] és egy [[GreatStern|óriás tat]], a fedélzet alatt pedig [[GreatHollowHull|óriás raktérszakaszok]], egy [[GreatBulkhead|óriás válaszfal]] és egy [[GreatCompanion|óriás lejáró]], 3 blokk magas raktérrel. A fedélzetükön:

- Az [[PassengerDeck|utasfedélzet]], hét blokk széles és öt hosszú, az alatta lévő tetejére kerül: kettő-három adja ki egy óceánjáró fedélzeteit. A legtetején egy [[ShipBridge|parancsnoki híd]] a kormány, a szárnyai a hajó oldaláig érnek.
- A [[DeckCrane|fedélzeti daru]]: használd üres kézzel, és amit a legközelebbi parti tároló tartalmaz (egy láda a rakparton, 10 blokkon belül vízszintesen és 9-en belül lefelé), azt átemeli a legközelebbi fedélzeti tárolóba, amennyi belefér; lopakodva használd, hogy a rakományt visszategye a partra. A gémje kifordul, a horga lemegy a rakományért és áthozza; néhány másodpercig dolgozik vele.
- A [[SternRamp|tatrámpa]] ajtóként áll a taton. Használd, hogy leereszd: a vége a rakpartra vagy a mögötte lévő partra ér, vagy a víz fölé lóg. Hajts fel rajta egy autóval, állj meg a fedélzeten, és az autó a hajóval utazik, bárhová is megy, amíg le nem hajtasz róla. Használd újra a rámpát, hogy felhúzd, ha semmi sincs az útjában.

A komp (*ferry*) és az óceánjáró (*liner*) így épül: */vehicle spawn ferry*, */vehicle spawn liner*.

## A tenger alatt

A tengeralattjáró nyomásálló törzsekből épül, 5 széles és 5 mély: egy [[PressureBow|tengeralattjáró-orr]], [[PressureHull|nyomásálló törzs]] szakaszok, a végén egy [[PressureStern|tengeralattjáró-tat és csavar]], köztük pedig [[BallastTank|ballaszttartályok]]. Minden szakaszban egy 3 széles és 2 magas helyiség van, akkumulátorokból álló padló felett; az egymáshoz tett szakaszoké közös, egy tartály, az orr vagy a tat pedig lezárja. A [[PortholeHull|hajóablakokon]] át kilátsz a tengerre, a [[ConningTower|parancsnoki toronyban]] van a búvónyílás, és a helyiség padlóján egy [[HelmSeat|kormányülés]] a kormány. A horgonycsörlője, a mag, a fedélzetre kerül.

- **Merülés.** A kormánynál a Lopakodás elárasztja a ballaszttartályokat: a hajó nehezebb lesz és lemerül. Az Ugrás kifújja őket, és felemelkedik. Engedd el mindkettőt a felszín alatt, és tartja a mélységét: a tartályai annyi vizet vesznek fel vagy engednek ki, amennyi kell, a merülőkormányai pedig azon a magasságon tartják, ahol elengedted. A felszínen a tartályok úgy maradnak, ahogy vannak.
- **A búvónyílás.** Használd a parancsnoki tornyot, hogy kinyisd vagy bezárd a torony mögötti búvónyílást, amely alatt létra visz le a helyiségbe. Víz alatt nem nyílik, és amíg nyitva van, a tartályok nem árasztódnak el: merülés előtt zárd be.
- **Légzés.** A lezárt helyiség levegője bent marad: a legénység bármilyen mélyen lélegzik, és az ablakokon át látja a tengert.
- **A hajócsavar.** A tat villanymotorja három motorral ér fel, és a hajó tüzelőjét égeti; a kormánylapát kormányoz.
- **A mérő.** A kormánynál a gyorssáv feletti sor mutatja, milyen mélyen vagy a felszín alatt, és mennyire vannak tele a tartályok.
- A fedélzeten egy [[Searchlight|fényszóró]] erős fénysugarat vet előre, amíg a hajó halad: víz alatt bármikor, felette éjjel. Használd, hogy ki- vagy bekapcsold.

A [[DivingBell|búvárharang]] egy darun lóg a hajó tatján. Használd, hogy a kábelén a fenék fölötti egy blokkig leengedd, legfeljebb 24 blokk mélyre, és újra, hogy felhúzd. A harang bármilyen mélyen megtartja a levegőjét: ússz fel bele levegőt venni, vagy mássz le a kábelén.

A tengeralattjáró (*submarine*) és a búvárharangot vivő kísérőhajó (*tender*) így épül: */vehicle spawn submarine*, */vehicle spawn tender*. A bemutatótéren egy elég mély gödör felett úsznak, hogy merülni lehessen velük.

## A kikötő

A kikötő [[QuayStone|rakpartkőből]] épül, a víz mentén [[QuayEdge|rakpartszegéllyel]], rajta [[Bollard|kikötőbakokkal]] a kikötéshez.

- **Kikötés.** Használj egy [[MooringLine|kikötőkötelet]] a hajón, ott, ahol rögzíteni akarod, aztán egy kikötőbakon vagy egy [[MooringBuoy|kikötőbóján]] 24 blokkon belül: egy kötél köti össze őket. Lazán lóg, amíg a hajó nyugodtan áll, és megfeszülve tartja a széllel, a hullámzással és a saját motorjaival szemben. Használd újra a hajón, vagy üres kézzel a bakon, hogy eloldd és visszavedd. Egy hajó legfeljebb nyolc kötelet visel el. Törd össze a bakot vagy a bóját, és a kötelei elszakadnak és ott leesnek.
- **A bóják** a vízbe kerülnek: az úszójuk a fölöttük futó hullámokon ring.
- A [[LighthouseLantern|világítótorony-lámpás]] mindig világít, éjjel pedig fénysugárral pásztázza körbe a tengert.
- A [[Slipway|sólya]] zsírozott gerendapálya: a rajta lévő hajó végigcsúszik rajta abba az irányba, amerre lerakták, a lerakójától elfelé, és a végén a vízbe.
- A [[ShipGantry|hajódaru]] egy sólya felső végén, az első blokkja mellett vagy egy blokkal felette, csak hajókat épít, a sólyára, abból, ami nálad van, és a mellette lévő ládákból (Kreatívban ingyen), aztán lecsúsztatja őket a vízbe.

A járművek bemutatóterén kikötő is van a medence mentén: egy rakpart kikötött hajókkal, egy bója, a végén egy világítótorony, és egy sólya a hajódarujával.

## Tengeri mesterségek

A tengerből meg is lehet élni:

- A [[TrawlWinch|vonóhálócsörlő]] a tatra kerül, előre nézve: használd üres kézzel, hogy kivesd a hálót, és újra, hogy behúzd. Amíg a háló mögötted úszik, és a hajó a nyílt tengeren halad, legalább 6 blokk mély víz felett, tengeri halak (tőkehal, makréla) kerülnek a fedélzeti ládákba és rakterekbe: annál több, minél gyorsabban vontatod és minél mélyebb a víz. Állva, tavakban és folyókban vagy a sekélyes felett semmit sem fog. A *trawler* hajón van egy.
- A vízen használt [[CrabPot|rákcsapda]] a fenékre süllyed, és egy bója jelzi. Legalább 3 blokk víz alatt lassan megtelik rákokkal és homárokkal; használd a bóját, hogy kiemeld, és a csapda újra felcsalizva lent marad. A tengeri halak, a rákok és a homárok kemencében süthetők meg.
- A [[TradePost|kikötői hivatal]] egy láda, amely szállítási megbízásokat ad: minden nap megtelik [[CargoCrate|rakományládákkal]], amelyek más, legalább 256 blokkra lévő hivataloknak szólnak, mindenkinek ugyanazok. Tedd őket abba a hivatalba, ahová szólnak (a láda buboréka megmondja, hol van): érmékkel fizet, annál többel, minél messzebb volt. Egy útvonalhoz két, játékosok által lerakott hivatal kell.
- Az üres kézzel használt [[Lifeboat|mentőcsónak]] leereszkedik a hajója mellé, és önálló csónak lesz belőle, külmotorral és egy üléssel: menj vele partra vagy egy másik hajóhoz, hozd vissza a hajó mellé, és használd az üres csónaktartóját, hogy újra felhúzd a fedélzetre.

## Vezetés

Ülj a kormányhoz a jobb gombbal, és hagyd el **A kormány elhagyása** gombbal (F).

| Gomb | A kormánynál |
|---|---|
| Előre, Hátra | Gáz, előre vagy hátra (lassabban) |
| Balra, Jobbra | Kormányzás |
| Ugrás | Emelkedés: ballonnal feljebb, szárnnyal felhúzás; autón, amelynek nincs mivel emelkednie, ez a fék |
| Lopakodás / repülés le | Süllyedés, merülés |

Vezetés közben a gyorssáv feletti sor mutatja a sebességet, a magasságot és a maradék tüzelőt. Külső nézetben a kamera az egész járművet követi.

Az az autó, amelyet nem tartanak meg a kerekei, például kettő az egyik oldalon vagy egy-egy a két végén, a törzsén fekszik: a törzse a földön húzódik, és az autó alig mozdul. A gyorssáv feletti sor szól is; tegyél kereket mind a négy sarkára.

A vízszintes szárny úgy emel, mintha kissé felfelé dőlne: egy laposra épített repülő is felszáll, ha elég gyorsan megy. Húzd fel, ha hamarabb emelkednél.

## A fedélzeten

A mozgó fedélzeten úgy jársz, mint a földön: vele mész, elfordul alattad, és a nézeted vele fordul. Lépj le az oldaláról, vagy hagyd, hogy túlságosan megdőljön, és újra a világban vagy, azzal a sebességgel, amellyel ment.

## Ütközések

Minél erősebben ütközik egy jármű, annál több törik el belőle, az ütközés helyétől befelé:

- **Egy leszállás vagy egy koccanás** semmit sem tör el.
- **Egy durva ütés** elrontja a modulokat: mindegyiket egy [[IronIngot|vasrúd]] javítja meg.
- **Egy kemény** alkatrészeket tép le, a puhábbakat előbb: üveget és gyapjút a fa előtt, fát a vas előtt. Ott hevernek, ahová estek: szedd szét őket, mint bármelyik járművet, és azt is, ami a ládáikban van.
- **Teljes sebességnél** a modulok [[HullPlate|törzslemezekké]] robbannak szét, amelyekből négy újra egy vasrúddá olvasztható, és az a tartály, amelyben még van ergol, felrobban.

A fedélzeten lévők is megsérülnek, és a legdurvább ütközést nem élik túl. A leszállólábak felfogják az ütés egy részét. Két összeütköző jármű osztozik rajta, és a könnyebb jár rosszabbul. Egy hajó kormányánál riasztás szól, mikor fékezz. A kettévágott jármű két járműként megy tovább, mindkettő azzal a sebességgel, amellyel ment.

A jármű félrelöki, aki az útjában áll; másodpercenként 6 blokknál gyorsabban meg is sebzi, annál jobban, minél gyorsabb.

## Jó tudni

- A jármű megáll ott, ahol nincs betöltve körülötte a világ, és vár.
- A világban lévő jármű a világgal együtt mentődik, a helyén.

# Příkazy

Příkazy se píšou do chatu: stiskni **T**, nebo **/**, které otevře chat rovnou s lomítkem. Při psaní chat napovídá názvy příkazů, argumenty a názvy předmětů: návrh přijmeš klávesou **Tab** a mezi návrhy se pohybuješ šipkami **nahoru** a **dolů**. U řádku, o kterém už ví, že je špatně, ukáže, co by odpověděl server.

## Kdo je může používat

- **V režimu Jeden hráč** můžeš spustit každý příkaz.
- **Na serveru** jsou */list*, */report*, */orders* a příkazy oficiálního serveru (*/party*, */profile*, */workshop*) přístupné všem. Všechny ostatní, i ty přidané mody, jsou jen pro **operátory**; ostatní dostanou „Pro /… musíš být operátor“. Jak se jím stát, najdeš v průvodci [[guide:multiplayer|hra více hráčů]].
- Odpověď na příkaz uvidí jen ten, kdo ho napsal.

## Všechny příkazy

- */time set <dawn|day|noon|dusk|night|midnight|hours>*: přeskočí dopředu na nejbližší chvíli, kdy to hodiny ukážou; */time add <hours>* nechá uplynout hodiny.
- */give <item> <count> [player]*: dá předměty tobě, nebo uvedenému hráči.
- */gamemode <survival|creative|adventure|spectator>*: změní tvůj vlastní herní režim.
- */spectator*: přepne tě na diváka, nebo zpátky do režimu, který jsi měl.
- */gamerule <rule> [true|false]*: zapne nebo vypne pravidlo světa, nebo řekne, jak je nastavené.
- */weather <clear|rain|thunder> [seconds]*: nastaví počasí.
- */difficulty <peaceful|easy|normal|hard>*: nastaví obtížnost světa.
- */locate <place>*: najde nejbližší biom, vesnici, kobku, vrak lodi, mořský div nebo jeskynní biom.
- */tp <x> <y> <z>*: přenese tě na tyto souřadnice; */tp <player>* tě přenese k hráči.
- */giant <titan|wyrm|behemoth> [size]*: přivolá před tebe obra; */giant kill* skolí nejbližšího. Viz [[guide:giants|obři]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*: vyplní kvádr mezi dvěma rohy blokem, nebo *air*; */undo* a */redo* vrátí tvou poslední úpravu a provedou ji znovu. Viz [[guide:architect|režim Architekt]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: mění bloky bez tvých rukou (viz Stavění níže).
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*: přivolá tvory; */kill <all|hostiles|animals|items|mob|id> [radius] [tame]* je odstraní (viz Tvorové níže).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: působí na tebe, nebo na hráče (viz Hráči níže).
- */explode*, */lightning*, */sound*, */title*: pro efekt (viz níže).
- */find <block> [radius]*: řekne, kde je nejbližší blok daného druhu, do 128 bloků; */seed* řekne semínko světa.
- */agent <on|off>*: v režimu Jeden hráč dovolí programu na tvém počítači, agentovi AI, jako je Claude Code, jednat v tvém světě za tebe, zatímco hraješ: vidět, kde jsi, číst bloky, stavět, spouštět příkazy, psát do chatu. Každá jeho stavba je úprava, kterou vrátí */undo*. Vypnuté, dokud to nezapneš; */agent off* nebo odchod ze světa to zase vypne.
- */claude <message>*: ve tvém vlastním světě mluví s Claudem, který s tebou staví, hraje vedle tebe, nebo na požádání převezme tvoje řízení; samotné */claude* otevře jeho vlákna. Potřebuje na tvém počítači Claude Code. Viz [[guide:claude|Claude]].
- */list*: vypíše připojené hráče. Přístupný všem.
- */report <player> <reason>*: nahlásí hráče moderátorům oficiálního serveru. Přístupný všem.
- */bug [co se pokazilo]*: uchová, co počítač ví o chybě, kterou jsi právě viděl, pro toho, kdo ji bude hledat: film poslední minuty a na straně serveru (tvého vlastního ve hře pro jednoho) celou hru od jejího otevření, kterou lze krok za krokem přehrát znovu. Uloží se do *bug-reports/* ve složce hry a nikam se neposílá. Přístupný všem.
- */op <player>*, */deop <player>*: udělá z hráče operátora, nebo mu práva odebere.
- */kick <player> [reason]*: odpojí hráče.
- */ban <player> [reason]*, */pardon <player>*: dá hráči ban, nebo ho zruší.
- */track lay <layout>*, */track lift [all]*, */track list*: položí železniční trať, sebere ji, nebo tratě vypíše; */train spawn <car>*, */train remove*, */train list*: postaví vůz na nejbližší trať, odstraní ho, nebo vypíše vlaky. Viz [[guide:trains|vlaky]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <player>*: spravuje whitelist.
- */transfer <player> <host:port>*: pošle hráče na jiný server.
- */vehicle <spawn|save|anchor|remove|list> [name]*: vypustí před tebou vozidlo podle plánu, uloží nejbližší jako plán, zakotví ho nebo uvolní, odstraní ho, nebo vozidla vypíše. Viz [[guide:vehicles|vozidla]].
- */station list*, */station tp <station>*, */station found <name> <low|polar|fixed>*, */station unlink <station>*: vypíše orbitální stanice, přenese tě na některou, založí novou, nebo pustí její Vlákno. Viz [[guide:orbital-stations|orbitální stanice]].
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*, */disaster stop*, */disaster list*: přivolá katastrofu, zastaví ji, nebo řekne, co právě řádí. Viz [[guide:disasters|katastrofy]].
- */orders*, */orders take <number>*, */orders drop <number>*: zakázky z tabule nejbližší vesnice. Přístupný všem. Viz [[guide:trading|obchod]].
- */reload*: znovu načte soubory obsahu: bloky, předměty, recepty, tvory.
- */packs*: balíčky hry, které z nich má svět zapnuté, jejich verze a stav jejich modů; */modules*: oficiální moduly, které má svět zapnuté a vypnuté, a jeho zážitek.
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*: zapíše kvádr mezi dvěma rohy jako uloženou mapu do *saved_maps/* ve složce hry, aby ji mohl nějaký balíček obsahovat.
- */party*, */profile*, */workshop*: na oficiálním serveru (viz níže).

Slova v *<špičatých závorkách>* jsou povinná; *[reason]* můžeš vynechat. *a|b* znamená jedno z těch slov.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

Počet je povinný a musí to být celé číslo větší než 0. Předměty dostaneš ty, kdo příkaz napsal, nebo hráč, kterého za ně připíšeš: */give oak_log 64 Alice*. Co se ti nevejde do inventáře, spadne ti k nohám, nejvýš dalších 36 hromádek; cokoli navíc se ztratí a odpověď řekne, kolik toho bylo.

### Názvy předmětů

Názvem předmětu je jeho anglický název malými písmeny s podtržítky místo mezer: [[OakLog]] je *oak_log*, [[IronIngot]] je *iron_ingot*. Na velikosti písmen nezáleží, funguje i *OakLog*. Chat názvy při psaní napovídá.

Pár předmětů má v příkazech jiný název než ten, který vidíš:

{{table commands.renamed | Předmět | Název v příkazu}}

Všechny předměty jsou na stránce [[page:items|předměty]].

## /time

*/time set day* (nebo *noon*) skočí na nejbližší poledne, */time set night* (nebo *midnight*) na nejbližší půlnoc, *dawn* a *dusk* na 6 a 18 hodin; číslo znamená hodinu dne: */time set 7.5*. */time add 3* nechá uplynout tři hodiny. Počítá se hodina tam, kde stojíš: na kulatém světě má každé místo svou (viz [[guide:weather|den, noc a počasí]]). Hodiny se nikdy nevrací a na serveru se čas změní všem.

## /weather

*/weather clear*, */weather rain* nebo */weather thunder* spustí dané počasí na dobu, po kterou by trvalo samo, nebo na tolik sekund, kolik řekneš (*/weather rain 600*), a pak cyklus pokračuje jako obvykle. Platí pro celý svět.

## /gamemode

*/gamemode creative*, */gamemode survival* nebo */gamemode adventure* změní jen tvůj vlastní herní režim. Na velikosti písmen nezáleží. Když za letu opustíš tvořivý režim, postaví tě to na zem. */spectator* tě přepne na diváka, který neviděně létá skrz bloky a ničeho se nedotkne; napiš ho znovu a vrátí ti předchozí režim. Viz [[guide:game-modes|herní režimy]].

## /gamerule

*/gamerule hunger false* pravidlo světa vypne, *true* ho zase zapne; */gamerule hunger* řekne, jak je nastavené. V novém světě jsou zapnutá všechna pravidla kromě *keep_inventory*, pokud je jeho panel Pravidla nenastavil jinak, a svět si je při uložení pamatuje.

- *hunger*: jídla ubývá. Vypnuté: zůstává plné.
- *natural_regen*: zdraví se vrací samo. Vypnuté: léčí jen lektvary.
- *fall_damage*: pády bolí.
- *mob_spawning*: tvorové se objevují sami. Vypnuté: přivolají je jen spawnovací vejce.
- *item_drops*: z toho, co rozbiješ nebo zabiješ, padají předměty a mrtví upustí svoje. Vypnuté: nepadá nic a mrtvým inventář zůstane.
- *keep_inventory*: ve výchozím stavu vypnuté. Zapnuté: mrtvým zůstane inventář i zkušenosti; z rozbitého a zabitého předměty padají dál: */gamerule keep_inventory true*.
- *daylight_cycle*: den plyne. Vypnuté: denní doba stojí.
- *weather*: počasí se samo mění. Vypnuté: zůstává, jaké je.
- *pvp*: hráči si mohou ubližovat.
- *combat*: jak hráči bojují zbraněmi, *crossed* (zkřížené čepele, výchozí) nebo *classic*: */gamerule combat classic*. Klasický boj drží stará pravidla: uspěchané údery, kritické zásahy ze skoku, chvilka nezranitelnosti po každém zásahu a sekera, která srazí štít.
- *derailing*: vlak, který jede v zatáčce moc rychle, opustí [[guide:trains|koleje]] a rozbije, co potká. Vypnuté: drží se jich.

Každá skupina pohybů má jedno pravidlo a hry oficiální sítě si je nastavují pro sebe (žádné vyšvihnutí na parkourové trati, nic, co zachrání hráče sraženého z arény):

- *sliding*: skluz, dlouhý skok z něj a kotoul. Vypnuté: Skluz / kotoul nedělá nic a tvrdý dopad bolí hned.
- *mantling*: na římsu vysokou jeden nebo dva bloky vylezeš. Vypnuté: zastaví tě.
- *wall_kicking*: Skok ve vzduchu u zdi tě od ní odrazí.
- *gliding*: křídla se otevřou. Vypnuté: neotevřou se a při plachtění se složí.
- *flapping*: schopnosti křídel: mávnutí, výpad [[StormWings|Bouřných křídel]], vznášení [[VeilWings|Křídel Závoje]] a mávání wyverny, na které letíš. Vypnuté: křídla jen plachtí a wyverna klouže dolů.
- *grappling*: hák řetězového háku nebo světelného poutka se zachytí. Vypnuté: nehodí se a vyhozený řetěz se pustí.
- *ziplining*: hráči se věší na lanovky. Vypnuté: lana se nezachytíš a kdo na něm visí, pustí se.
- *bouncing*: skákací houby tě vymrští zpátky nahoru. Vypnuté: jejich klobouky jen ztlumí pád.
- *blinking*: éterové runy (éterový krok, stoupající sloup a éterový most). Vypnuté: žádná runa se nesešle; už seslaný sloup nebo most doběhne.
- *climbing*: [[IceAxe|cepíny]] se zakousnou do zdí. Vypnuté: nezakousnou a kdo šplhá, pustí se.
- *air_jumping*: [[GustAnklet|Nákotník poryvů]] skočí ve vzduchu ještě jednou. Vypnuté: Skok ve vzduchu nic neudělá.
- *rocketing*: [[RocketBoots|Raketové boty]] táhnou, když ve vzduchu držíš Skok. Vypnuté: netlačí nic.
- *slow_falling*: [[DownCape|Prachový plášť]] brzdí pád, dokud držíš Skok. Vypnuté: nebrzdí nic.
- *charged_jumping*: [[SpringSoles|Pérové podrážky]] nabíjejí skok, když na zemi držíš Plížení, a zvyšují odraz. Vypnuté: skok je obyčejný.
- *slamming*: [[AnvilHeels|Kovadlinové podpatky]] tě po stisku Plížení ve vzduchu srazí dolů. Vypnuté: nesrazí.
- *gusting*: [[GustBellows|Měch poryvů]] po stisku klávesy doplňku foukne. Vypnuté: nefouká.
- *dashing*: [[DashBracer|Náramek výpadu]] po stisku klávesy doplňku vyrazí. Vypnuté: nevyrazí.
- *jetpacking*: [[Jetpack|jetpack]] táhne a brzdí tam, kde málo vážíš. Vypnuté: netlačí nic.
- *magnetising*: [[MagneticBoots|magnetické boty]] tě udrží na tom, k čemu připluješ. Vypnuté: ničeho se nechytí a pustí tě.
- *auto_stepping*: s dotykovým ovládáním vyjdeš na blok bez skoku. Vypnuté: musíš skočit.
- *finger_aiming*: s dotykovým ovládáním lze na bloky mířit prstem. Vypnuté: všichni míří zaměřovačem.

## /difficulty

*/difficulty peaceful*, *easy*, *normal* nebo *hard* nastaví obtížnost světa. Při mírumilovné zmizí v dalším ticku všichni nepřátelští tvorové. Jak obtížnost mění poškození od nepřátel, najdeš na stránce [[guide:combat|boj]].

## /locate

*/locate* najde nejbližší místo daného druhu a odpoví jeho souřadnicemi a vzdáleností, třeba „Nejbližší vesnice je na 412 -880, vzdálenost 976 bloků“. Hledání může chvíli trvat, odpověď přijde, až skončí.

| Příkaz | Najde | Souřadnice čeho |
|---|---|---|
| */locate biome <biome>* | Biom do 4096 bloků | Sloupec v něm (X a Z) |
| */locate village* | Vesnici do 4096 bloků | Její střed (X a Z) |
| */locate ruin* | Ruinu do 2048 bloků | Její dveře (X, Y a Z) |
| */locate crypt* | Kryptu do 2048 bloků | Její dveře (X, Y a Z) |
| */locate sanctuary* | Svatyni do 2048 bloků | Její dveře (X, Y a Z) |
| */locate temple* | Zasypaný chrám do 4096 bloků | Vchod dovnitř (X, Y a Z) |
| */locate fortress* | Padlou pevnost do 4096 bloků | Vchod dovnitř (X, Y a Z) |
| */locate sunken_city* | Potopené město do 4096 bloků | Vchod dovnitř (X, Y a Z) |
| */locate shipwreck* | Vrak lodi do 2048 bloků | Jeho truhlu (X, Y a Z) |
| */locate drowned_town* | Zatopené městečko do 4096 bloků | Jeho místo (X, Y a Z) |
| */locate ship_graveyard* | Hřbitov lodí do 4096 bloků | Jeho místo (X, Y a Z) |
| */locate blue_hole* | Modrou díru do 4096 bloků | Její místo (X, Y a Z) |
| */locate barrier_reef* | Bariérový útes do 4096 bloků | Jeho místo (X, Y a Z) |
| */locate sargasso_sea* | Sargasové moře do 4096 bloků | Jeho místo (X, Y a Z) |
| */locate lush_caves* | Bujné jeskyně do 2048 bloků | Místo v nich (X, Y a Z) |
| */locate crystal_caves* | Krystalové jeskyně do 2048 bloků | Místo v nich (X, Y a Z) |
| */locate basalt_galleries* | Čedičové galerie do 2048 bloků | Místo v nich (X, Y a Z) |
| */locate limestone_halls* | Vápencové síně do 2048 bloků | Místo v nich (X, Y a Z) |
| */locate glowworm_grottoes* | Světluščí sluje do 2048 bloků | Místo v nich (X, Y a Z) |

- Bujné jeskyně, krystalové jeskyně a čedičové galerie existují jen v hlubokých světech.
- Svět vytvořený bez vesnic nebo kobek odpoví, že žádné nemá.
- Mořské divy existují jen ve světech s novými moři. Viz [[guide:seas|moře a ostrovy]].
- Co vesnice a kobky skrývají, najdeš v průvodci [[guide:structures|stavby]].

### Klíče biomů

*/locate biome* chce klíč biomu, třeba */locate biome jungle*. Biom přidaný modem se píše i s jmenným prostorem, třeba *mymod:name*; biomy základní hry jdou psát i jako *rustcraft:jungle*.

{{table commands.biomes | Biom | Klíč}}

## /tp

*/tp 412 70 -880* tě přenese na dané místo, nohama do výšky 70: celé X nebo Z znamená střed bloku. Souřadnice *~* je tam, kde jsi, a *~10* nebo *~-10* o tolik bloků dál: */tp ~ ~50 ~* tě zvedne o 50 bloků. Zvol výšku nad zemí, jinak skončíš uvnitř ní; dobrý začátek jsou souřadnice, které vrátí */locate*.

*/tp Alice* tě přenese tam, kde stojí Alice, třeba i na stěnu, pokud po ní zrovna chodí; jméno s mezerami patří do uvozovek: */tp "Bad Guy"*.

## Stavění

Tyto příkazy mění bloky stejně jako [[guide:architect|režim Architekt]], jen bez jeho nástrojů: každý je jedna úprava, kterou vrátí */undo*. Souřadnice jde psát i pomocí *~*, jako u */tp*.

- */fill 0 64 0 10 70 10 stone hollow*: za blokem můžeš v tomto pořadí přidat, které buňky se vyplní (*solid*, *hollow*, *walls*, *outline*), tvar (*cuboid*, *cylinder*, *sphere*) a které buňky se smí změnit (*all*, *empty* pro ty prázdné, *blocks* pro ty, ve kterých něco je).
- */setblock ~ ~ ~5 oak_door@south*: položí jeden blok; dveře nebo postel přijdou celé.
- */replace 0 64 0 10 70 10 stone glass*: v kvádru vymění každý blok jednoho druhu za jiný; *air* funguje na obou místech.
- */copy 0 64 0 10 70 10* a pak */paste 40 64 0 90 skip_air*: zkopíruje kvádr a pak ho položí nejnižším rohem na dané místo, otočený o 90, 180 nebo 270 stupňů, a se *skip_air* bez prázdných buněk. */cut* zkopíruje a pak vyprázdní.
- */stack 0 64 0 10 70 10 east 3*: zopakuje kvádr třikrát směrem *north*, *south*, *east*, *west*, *up* nebo *down*.
- */blueprint save hut 0 64 0 10 70 10* uloží kvádr do tvé složky hry, */blueprint load hut* ho zkopíruje, aby šel v jakémkoli světě vložit pomocí */paste*, a */blueprint list* plány vypíše.

Blok se jmenuje stejně jako u */give*, a pokud má natočení, píše se za *@*: *oak_stairs@north*. Několik bloků oddělených čárkami tvoří mix: *stone,stone,cobblestone* jsou dvě třetiny kamene.

## Tvorové

- */summon sheep*: ovce tam, kam míříš, nebo kousek před tebou. */summon wolf 3 ~ ~ ~10 tame*: tři ochočení vlci deset bloků na jih. *baby* z tvora udělá mládě a *still* ho nechá na místě. Najednou nejvýš 64; bossové přicházejí po svém a obři příkazem */giant*.
- */kill hostiles*: odstraní nepřátelské tvory do 64 bloků, nebo do poloměru, který zadáš: */kill sheep 20*. *items* uklidí, co leží na zemi. Bossové, zvířata s jezdcem a ochočení tvorové zůstanou a odpověď řekne, kolik jich bylo ušetřeno a proč. Když chceš odstranit i vlastní ochočené tvory, uveď jejich druh a přidej *tame*: */kill wolf 8 tame*. Ti, kteří patří jiným hráčům, zůstanou vždy. ID tvora, které umí přečíst Claude, odstraní jen toho jednoho.

## Hráči

- */effect swiftness 60 2*: efekt, jeho sekundy, úroveň a hráč, pokud není pro tebe: */effect swiftness 60 2 Alice*. */effect clear* je všechny ukončí.
- */heal*: vrátí celé zdraví i jídlo.
- */clear dirt*: vezme ti daný předmět, */clear all* všechno kromě doplňků, které máš na sobě.
- */enchant sharpness 3*: očaruje předmět v tvé ruce, na nejvyšší úroveň, pokud žádnou neuvedeš.
- */spawnpoint*: až umřeš, vrátíš se sem, dokud se nevyspíš v posteli; */spawnpoint 0 64 0* nastaví jiné místo.

## Pro efekt

- */explode ~ ~ ~20 6*: výbuch dané síly na daném místě, 4 odpovídá TNT, nejvýš 12. */undo* ho nespraví.
- */lightning ~10 ~*: udeří do nejvyššího bloku sloupce.
- */sound mob/sheep/cry1*: přehraje zvuk hráčům kolem tebe, volitelně s hlasitostí od 0 do 4.
- */title The gates open | at midnight*: ukáže na všech obrazovkách titulek a za *|* řádek pod ním.

## Na oficiálním serveru

Tyto příkazy jsou přístupné všem a fungují jen na oficiálním serveru.

- */party invite Alex*: pozve hráče Alex do tvé skupiny; Alex odpoví */party accept*. Vede ten, kdo pozval: když vůdce vejde do portálu, jde do stejné hry celá skupina. */party list* skupinu ukáže, */party leave* ji opustí a vůdce může člena vyhodit pomocí */party kick*.
- */profile*: otevře tvůj profil: úroveň, střepy a rekordy.
- */workshop*: otevře Dílnu s kosmetikou; */workshop buy <cosmetic>*, */workshop equip <cosmetic>* a */workshop unequip <kind>* dělají totéž z chatu.

## /list

*/list* odpoví připojenými hráči v abecedním pořadí: „2 hráči online: Alex, Steve“. Spustit ho může kdokoli.

## /report

Na oficiálním serveru pošle */report Alex insults in the chat* jeho moderátorům hlášení o hráči Alex, který musí být online; důvod je povinný, nejvýš 200 znaků. Spustit ho může kdokoli, několikrát za hodinu. Jinde odpoví, že je dostupný jen na oficiálním serveru. Na každém serveru přijme chat od hráče nejvýš 5 zpráv za 10 sekund.

## Příkazy operátorů

Určují, kdo smí hrát na dedikovaném serveru.

- */op Alex*, */deop Alex*: udělá z hráče Alex operátora, nebo mu práva odebere.
- */kick Alex too loud*: odpojí hráče Alex, který uvidí „Byl jsi vyhozen ze serveru: too loud“.
- */ban Alex griefing*: odpojí hráče Alex a od té chvíle ho odmítá, i s důvodem. */pardon Alex* ban zruší.
- */whitelist on* a */whitelist off*: když je zapnutý, připojí se jen hráči z whitelistu a operátoři. Spravuje se příkazy */whitelist add Alex*, */whitelist remove Alex* a */whitelist list*.

Na velikosti písmen ve jménech nezáleží. Kromě */kick* nemusí být hráč online. Jméno s mezerami patří do uvozovek: */ban "Bad Guy"*. Na realmu se členové místo toho spravují na kartě Realmy a funguje jen */kick*.

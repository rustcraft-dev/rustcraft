# Commando's

Commando's typ je in de chat: druk op **T**, of op **/** om de chat te openen met de schuine streep al getypt. Terwijl je typt, stelt de chat namen van commando's, argumenten en voorwerpen voor: neem een suggestie over met **Tab**, loop erdoorheen met **Omhoog** en **Omlaag**. Weet de chat al dat een regel fout is, dan toont die wat de server zou antwoorden.

## Wie ze mag gebruiken

- **In singleplayer** kun je elk commando uitvoeren.
- **Op een server** staan */list*, */report*, */orders* en de commando's van de officiële server (*/party*, */profile*, */workshop*) open voor iedereen. Elk ander commando, ook die van mods, is voor **operators**; de rest krijgt "Je moet operator zijn om /… te gebruiken". Zie [[guide:multiplayer|multiplayer]] om er een te worden.
- Het antwoord op een commando gaat alleen naar wie het typte.

## Alle commando's

- */time set <dawn|day|noon|dusk|night|midnight|hours>*: springt vooruit naar de volgende keer dat de klok dat aangeeft; */time add <hours>* laat uren voorbijgaan.
- */give <item> <count> [player]*: geeft voorwerpen aan jou, of aan de genoemde speler.
- */gamemode <survival|creative|adventure|spectator>*: verandert je eigen spelmodus.
- */spectator*: maakt je toeschouwer, of geeft je de modus terug die je had.
- */gamerule <rule> [true|false]*: zet een regel van de wereld aan of uit, of zegt hoe hij staat.
- */weather <clear|rain|thunder> [seconds]*: stelt het weer in.
- */difficulty <peaceful|easy|normal|hard>*: stelt de moeilijkheid van de wereld in.
- */locate <place>*: vindt het dichtstbijzijnde bioom, dorp, scheepswrak, zeewonder of grotbioom, of de dichtstbijzijnde kerker.
- */tp <x> <y> <z>*: brengt je naar deze coördinaten; */tp <player>* brengt je naar een speler.
- */giant <titan|wyrm|behemoth> [size]*: zet een reus voor je neer; */giant kill* velt de dichtstbijzijnde. Zie [[guide:giants|de reuzen]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*: vult het kader tussen twee hoeken met een blok, of met *air*; */undo* en */redo* maken je laatste bewerking ongedaan en doen haar opnieuw. Zie [[guide:architect|de Architect-modus]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: veranderen de blokken zonder je handen (zie Bouwen, hieronder).
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*: brengt wezens; */kill <all|hostiles|animals|items|mob|id> [radius] [tame]* haalt ze weg (zie Wezens, hieronder).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: werken op jou, of op een speler (zie Spelers, hieronder).
- */explode*, */lightning*, */sound*, */title*: voor de show (zie hieronder).
- */find <block> [radius]*: noemt het dichtstbijzijnde blok van een soort, tot 128 blokken ver; */seed* noemt de seed van de wereld.
- */agent <on|off>*: laat in singleplayer een programma op je computer, een AI-agent zoals Claude Code, in je wereld handelen als jou terwijl je speelt: zien waar je bent, de blokken lezen, bouwen, commando's uitvoeren, in de chat schrijven. Elk van zijn bouwwerken is een bewerking die */undo* ongedaan maakt. Uit tot je het aanzet; */agent off*, of de wereld verlaten, zet het uit.
- */claude <message>*: praat in een eigen wereld met Claude, dat met je bouwt, naast je speelt of je besturing overneemt als je dat vraagt; alleen */claude* opent zijn draden. Je hebt er Claude Code op je computer voor nodig. Zie [[guide:claude|Claude]].
- */list*: noemt de spelers die online zijn. Open voor iedereen.
- */report <player> <reason>*: meldt een speler bij de moderators van de officiële server. Open voor iedereen.
- */bug [wat er misging]*: bewaart wat de computer weet van een bug die je net zag, voor wie hem gaat zoeken: de film van de laatste minuut, en aan de kant van de server (die van jezelf, als je alleen speelt) het hele spel sinds het openen, dat stap voor stap opnieuw afgespeeld kan worden. Het komt in *bug-reports/* van de spelmap en wordt nergens heen gestuurd. Open voor iedereen.
- */op <player>*, */deop <player>*: maakt een speler operator, of neemt dat weer af.
- */kick <player> [reason]*: verbreekt de verbinding van een speler.
- */ban <player> [reason]*, */pardon <player>*: verbant een speler, of heft de ban op.
- */track lay <layout>*, */track lift [all]*, */track list*: legt een spoor, haalt het op of noemt de sporen; */train spawn <car>*, */train remove*, */train list*: zet een wagon op het dichtstbijzijnde spoor, haalt hem weg of noemt de treinen. Zie [[guide:trains|de treinen]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <player>*: beheert de whitelist.
- */transfer <player> <host:port>*: stuurt een speler naar een andere server.
- */vehicle <spawn|save|anchor|remove|list> [name]*: zet een voertuig vanaf een bouwtekening voor je neer, bewaart het dichtstbijzijnde als bouwtekening, verankert het of maakt het los, haalt het weg, of noemt ze. Zie [[guide:vehicles|de voertuigen]].
- */station list*, */station tp <station>*, */station found <name> <low|polar|fixed>*, */station unlink <station>*: noemt de ruimtestations, brengt je naar een ervan, sticht er een, of laat zijn draad los. Zie [[guide:orbital-stations|de ruimtestations]].
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*, */disaster stop*, */disaster list*: roept een ramp op, legt die stil, of zegt wat er woedt. Zie [[guide:disasters|de rampen]].
- */orders*, */orders take <number>*, */orders drop <number>*: de opdrachten van het dichtstbijzijnde dorpsbord. Open voor iedereen. Zie [[guide:trading|handelen]].
- */reload*: leest de inhoudsbestanden opnieuw: blokken, voorwerpen, recepten, wezens.
- */packs*: de packs van het spel, welke ervan in de wereld aanstaan, hun versies en de staat van hun mods; */modules*: de officiële modules die in de wereld aan- en uitstaan, en haar ervaring.
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*: schrijft het kader tussen de twee hoeken weg als opgeslagen kaart, in *saved_maps/* van de spelmap, zodat een pack haar kan meeleveren.
- */party*, */profile*, */workshop*: op de officiële server (zie hieronder).

Woorden tussen *<punthaken>* zijn verplicht; *[reason]* mag je weglaten. *a|b* betekent een van de woorden.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

Het aantal is verplicht, en moet een geheel getal boven 0 zijn. De voorwerpen gaan naar jou, de speler die het commando typte, of naar de speler die je erachter noemt: */give oak_log 64 Alice*. Wat niet in je inventaris past, valt aan je voeten, tot nog eens 36 stapels; alles daarboven is weg, en het antwoord zegt hoeveel.

### Namen van voorwerpen

De naam van een voorwerp is zijn Engelse naam in kleine letters, met liggende streepjes in plaats van spaties: [[OakLog]] is *oak_log*, [[IronIngot]] is *iron_ingot*. Hoofdletters maken niet uit, en *OakLog* werkt ook. De chat stelt namen voor terwijl je typt.

Een paar voorwerpen hebben in commando's een andere naam dan die je ziet:

{{table commands.renamed | Voorwerp | Naam in commando's}}

Elk voorwerp staat op de [[page:items|voorwerpenpagina]].

## /time

*/time set day* (of *noon*) springt naar de volgende middag, */time set night* (of *midnight*) naar de volgende middernacht, *dawn* en *dusk* naar 6 en 18 uur; een getal is een uur van de dag: */time set 7.5*. */time add 3* laat drie uur voorbijgaan. Het uur is dat van waar je staat: op een ronde wereld heeft elke plek haar eigen tijd (zie [[guide:weather|dag, nacht en weer]]). De klok gaat nooit terug, en op een server verandert de tijd voor iedereen.

## /weather

*/weather clear*, */weather rain* of */weather thunder* begint dat weer, zo lang als het vanzelf zou duren of zoveel seconden als je zegt (*/weather rain 600*), en daarna gaat de cyclus gewoon verder. Het geldt voor de hele wereld.

## /gamemode

*/gamemode creative*, */gamemode survival* of */gamemode adventure* verandert alleen je eigen spelmodus. Hoofdletters maken niet uit. Verlaat je Creatief terwijl je vliegt, dan land je. */spectator* maakt je toeschouwer: je vliegt ongezien door blokken heen en raakt niets aan; typ het nog eens en je krijgt de modus terug die je had. Zie [[guide:game-modes|spelmodi]].

## /gamerule

*/gamerule hunger false* zet een regel van de wereld uit, *true* weer aan; */gamerule hunger* zegt hoe hij staat. Elke regel behalve *keep_inventory* staat aan in een nieuwe wereld, tenzij het Regels-paneel het anders instelde, en de wereld bewaart ze als ze wordt opgeslagen.

- *hunger*: voedsel gaat omlaag. Uit: het blijft vol.
- *natural_regen*: gezondheid komt vanzelf terug. Uit: alleen drankjes genezen.
- *fall_damage*: vallen doet pijn.
- *mob_spawning*: wezens komen vanzelf. Uit: alleen spawneieren brengen ze.
- *item_drops*: wat gebroken of gedood wordt, laat zijn voorwerpen vallen, en de doden die van hen. Uit: er valt niets, en wie doodgaat houdt zijn inventaris.
- *keep_inventory*: standaard uit. Aan: wie doodgaat houdt zijn inventaris en zijn ervaring; wat gebroken of gedood wordt, laat nog steeds dingen vallen: */gamerule keep_inventory true*.
- *daylight_cycle*: de dag gaat voorbij. Uit: het tijdstip staat stil.
- *weather*: het weer verandert vanzelf. Uit: het blijft zoals het is.
- *pvp*: spelers mogen elkaar pijn doen.
- *combat*: hoe spelers met hun wapens vechten, *crossed* (gekruiste klingen, de standaard) of *classic*: */gamerule combat classic*. Klassiek houdt de oude regels: gehaaste klappen, voltreffers uit een sprong, een onaantastbaar moment na elke treffer, en een bijl die een schild neerslaat.
- *derailing*: een trein die te snel door een bocht gaat, loopt van zijn [[guide:trains|rails]] en breekt wat hij tegenkomt. Uit: hij blijft erop.

Eén regel per soort beweging, die de spellen van het officiële netwerk voor zichzelf instellen (niet optrekken op een parcours, niets wat een speler redt die uit een arena geslagen wordt):

- *sliding*: het glijden, de verre sprong eruit en het rollen. Uit: Glijden / rollen doet niets, en een harde landing doet meteen pijn.
- *mantling*: je klimt op een richel van een of twee blokken hoog. Uit: ze houdt je tegen.
- *wall_kicking*: Springen in de lucht tegen een muur zet je ertegen af.
- *gliding*: de vleugels gaan open. Uit: dat doen ze niet, en wie zweeft, ziet ze dichtgaan.
- *flapping*: de krachten van de vleugels: de vleugelslagen, de uitval van de [[StormWings]], het stilhangen van de [[VeilWings]], en de vleugelslagen van een bereden wyvern. Uit: de vleugels zweven alleen, en een wyvern zweeft omlaag.
- *grappling*: de haak van een kettinghaak of een lichtlijn grijpt vast. Uit: hij wordt niet geworpen, en een uitgeworpen ketting laat los.
- *ziplining*: de spelers hangen aan de tokkelbanen. Uit: een kabel pak je niet vast, en wie eraan hangt, laat los.
- *bouncing*: de stuiterpaddenstoelen gooien je weer omhoog. Uit: hun hoeden vangen alleen de val op.
- *blinking*: de etherrunen (de etherstap, de lichtzuil en de etherbrug). Uit: geen rune werkt; een zuil of brug die er al staat, maakt haar tijd vol.
- *climbing*: de [[IceAxe|ijsbijlen]] bijten in muren. Uit: dat doen ze niet, en wie klimt, laat los.
- *air_jumping*: de [[GustAnklet|Windstootenkelband]] springt nog eens in de lucht. Uit: een druk op Springen in de lucht doet dat niet.
- *rocketing*: de [[RocketBoots|Raketlaarzen]] duwen zolang je in de lucht Springen ingedrukt houdt. Uit: ze duwen niets.
- *slow_falling*: de [[DownCape|Donzen cape]] houdt een val tegen zolang je Springen ingedrukt houdt. Uit: hij houdt niets tegen.
- *charged_jumping*: de [[SpringSoles|Veerzolen]] laden een sprong zolang je op de grond Sluipen ingedrukt houdt, en maken een stuit hoger. Uit: de sprong is een gewone.
- *slamming*: de [[AnvilHeels|Aambeeldhakken]] smakken omlaag bij een druk op Sluipen in de lucht. Uit: dat doen ze niet.
- *gusting*: de [[GustBellows|Windstootblaasbalg]] blaast bij een druk op de accessoiretoets. Uit: hij blaast niets.
- *dashing*: de [[DashBracer|Uitvalarmband]] schiet vooruit bij een druk op de accessoiretoets. Uit: dat doet hij niet.
- *jetpacking*: de [[Jetpack|jetpack]] duwt en remt waar je weinig weegt. Uit: hij duwt niets.
- *magnetising*: de [[MagneticBoots|magneetlaarzen]] houden je vast aan waar je tegenaan drijft. Uit: ze pakken niets en laten los.
- *auto_stepping*: met de aanraakbesturing loop je een blok op zonder te springen. Uit: je springt.
- *finger_aiming*: met de aanraakbesturing kun je met een vinger op de blokken mikken. Uit: iedereen mikt met het vizier.

## /difficulty

*/difficulty peaceful*, *easy*, *normal* of *hard* stelt de moeilijkheid van de wereld in. Met *peaceful* verdwijnt elk vijandig wezen bij de volgende tick. Hoe de moeilijkheid de schade van vijandige wezens verandert, staat op de [[guide:combat|gevechtspagina]].

## /locate

*/locate* vindt de plek van een soort die het dichtst bij je is, en antwoordt met de coördinaten en de afstand, bijvoorbeeld "Het dichtstbijzijnde dorp is op 412 -880, 976 blokken weg". Zoeken kan even duren; het antwoord komt als het klaar is.

| Commando | Vindt | De coördinaten van |
|---|---|---|
| */locate biome <biome>* | Een bioom, binnen 4096 blokken | Een kolom ervan (X en Z) |
| */locate village* | Een dorp, binnen 4096 blokken | Het midden (X en Z) |
| */locate ruin* | Een ruïne, binnen 2048 blokken | De deur (X, Y en Z) |
| */locate crypt* | Een crypte, binnen 2048 blokken | De deur (X, Y en Z) |
| */locate sanctuary* | Een heiligdom, binnen 2048 blokken | De deur (X, Y en Z) |
| */locate temple* | Een begraven tempel, binnen 4096 blokken | De ingang (X, Y en Z) |
| */locate fortress* | Een gevallen vesting, binnen 4096 blokken | De ingang (X, Y en Z) |
| */locate sunken_city* | Een verzonken stad, binnen 4096 blokken | De ingang (X, Y en Z) |
| */locate shipwreck* | Een scheepswrak, binnen 2048 blokken | De kist (X, Y en Z) |
| */locate drowned_town* | Een verdronken stadje, binnen 4096 blokken | De plek (X, Y en Z) |
| */locate ship_graveyard* | Een scheepskerkhof, binnen 4096 blokken | De plek (X, Y en Z) |
| */locate blue_hole* | Een blauw gat, binnen 4096 blokken | De plek (X, Y en Z) |
| */locate barrier_reef* | Een barrièrerif, binnen 4096 blokken | De plek (X, Y en Z) |
| */locate sargasso_sea* | Een sargassozee, binnen 4096 blokken | De plek (X, Y en Z) |
| */locate lush_caves* | Weelderige grotten, binnen 2048 blokken | Een plek erin (X, Y en Z) |
| */locate crystal_caves* | Kristalgrotten, binnen 2048 blokken | Een plek erin (X, Y en Z) |
| */locate basalt_galleries* | Basaltgangen, binnen 2048 blokken | Een plek erin (X, Y en Z) |
| */locate limestone_halls* | Kalksteenzalen, binnen 2048 blokken | Een plek erin (X, Y en Z) |
| */locate glowworm_grottoes* | Gloeiwormgrotten, binnen 2048 blokken | Een plek erin (X, Y en Z) |

- Weelderige grotten, kristalgrotten en basaltgangen bestaan alleen in diepe werelden.
- Een wereld die zonder dorpen of kerkers gemaakt is, antwoordt dat ze er geen heeft.
- De zeewonderen bestaan alleen in werelden met de nieuwe zeeën. Zie [[guide:seas|zeeën en eilanden]].
- Zie [[guide:structures|bouwwerken]] voor wat er in dorpen en kerkers te vinden is.

### Sleutels van biomen

*/locate biome* neemt de sleutel van een bioom, zoals */locate biome jungle*. Een bioom van een mod schrijf je met zijn naamruimte, zoals *mymod:name*; die van het basisspel kun je ook schrijven als *rustcraft:jungle*.

{{table commands.biomes | Bioom | Sleutel}}

## /tp

*/tp 412 70 -880* brengt je daarheen, met je voeten op hoogte 70: een hele X of Z is het midden van zijn blok. Een coördinaat geschreven als *~* is waar je bent, en *~10* of *~-10* zoveel blokken ervandaan: */tp ~ ~50 ~* tilt je 50 blokken op. Kies een hoogte boven de grond, anders kom je erin terecht; de coördinaten die */locate* geeft, zijn een goed begin.

*/tp Alice* brengt je naar waar Alice staat, ook op een muur als Alice daarop loopt; een naam met spaties zet je tussen aanhalingstekens: */tp "Bad Guy"*.

## Bouwen

Deze commando's veranderen de blokken zoals de [[guide:architect|Architect-modus]] dat doet, zonder het gereedschap ervan: elk is één bewerking, die */undo* ongedaan maakt. Coördinaten mag je schrijven met *~*, net als bij */tp*.

- */fill 0 64 0 10 70 10 stone hollow*: na het blok, in deze volgorde en elk alleen als je wilt, de cellen die gevuld worden (*solid*, *hollow*, *walls*, *outline*), de vorm (*cuboid*, *cylinder*, *sphere*) en de cellen die mogen veranderen (*all*, *empty* voor die waar niets in zit, *blocks* voor die waar iets in zit).
- */setblock ~ ~ ~5 oak_door@south*: zet één blok neer; een deur of een bed komt in zijn geheel.
- */replace 0 64 0 10 70 10 stone glass*: verandert in een kader elk blok van een soort in een ander; *air* werkt aan beide kanten.
- */copy 0 64 0 10 70 10*, dan */paste 40 64 0 90 skip_air*: kopieert een kader en legt het neer met de laagste hoek daar, gedraaid met 90, 180 of 270 graden, en zonder de lege cellen als je *skip_air* zegt. */cut* kopieert en maakt dan leeg.
- */stack 0 64 0 10 70 10 east 3*: herhaalt een kader drie keer naar *north*, *south*, *east*, *west*, *up* of *down*.
- */blueprint save hut 0 64 0 10 70 10* bewaart een kader in je spelmap, */blueprint load hut* kopieert het, klaar om in elke wereld neer te zetten met */paste*, en */blueprint list* noemt ze.

Een blok noem je zoals bij */give*, met de richting na een *@* als het er een heeft: *oak_stairs@north*. Meerdere, gescheiden door komma's, vormen een mengsel: *stone,stone,cobblestone* is twee derde steen.

## Wezens

- */summon sheep*: een schaap waar je op mikt, of vlak voor je. */summon wolf 3 ~ ~ ~10 tame*: drie tamme wolven tien blokken naar het zuiden. *baby* maakt het jong, en *still* houdt het waar het staat. Hoogstens 64 tegelijk; de eindbazen komen op hun eigen manier, en de reuzen met */giant*.
- */kill hostiles*: haalt de vijandige wezens weg binnen 64 blokken, of binnen de straal die je geeft: */kill sheep 20*. *items* ruimt op wat er op de grond ligt. Eindbazen, rijdieren met een ruiter en tamme wezens blijven, en het antwoord zegt hoeveel er gespaard zijn en waarom. Wil je ook je eigen tamme wezens weghalen, noem dan hun soort en voeg *tame* toe: */kill wolf 8 tame*. Die van andere spelers blijven altijd. De id van een wezen, die Claude kan lezen, haalt alleen dat ene weg.

## Spelers

- */effect swiftness 60 2*: het effect, de seconden, het niveau, en een speler als het niet voor jou is: */effect swiftness 60 2 Alice*. */effect clear* stopt ze allemaal.
- */heal*: geeft alle gezondheid en voedsel terug.
- */clear dirt*: neemt een voorwerp van je af, */clear all* alles behalve de accessoires die je draagt.
- */enchant sharpness 3*: betovert het voorwerp in je hand, op zijn hoogste niveau als je er geen noemt.
- */spawnpoint*: hier kom je terug als je doodgaat, tot je in een bed slaapt; */spawnpoint 0 64 0* voor een andere plek.

## Voor de show

- */explode ~ ~ ~20 6*: een ontploffing daar met deze kracht, 4 voor die van TNT, hoogstens 12. */undo* herstelt haar niet.
- */lightning ~10 ~*: treft het hoogste blok van een kolom.
- */sound mob/sheep/cry1*: speelt een geluid voor de spelers om je heen, met een volume van 0 tot 4 als je wilt.
- */title The gates open | at midnight*: toont een titel op elk scherm, en na de *|* een regel eronder.

## Op de officiële server

Deze staan open voor iedereen, en werken alleen op de officiële server.

- */party invite Alex*: nodigt Alex uit in je groep; Alex antwoordt met */party accept*. Wie uitnodigde, leidt: neemt de leider een portaal, dan gaat de hele groep naar hetzelfde spel. */party list* toont de groep, */party leave* verlaat haar, en de leider kan een lid eruit zetten met */party kick*.
- */profile*: opent je profiel: je niveau, je scherven en je records.
- */workshop*: opent de Werkplaats met cosmetica; */workshop buy <cosmetic>*, */workshop equip <cosmetic>* en */workshop unequip <kind>* doen hetzelfde vanuit de chat.

## /list

*/list* antwoordt met de spelers die online zijn, op alfabet: "2 spelers online: Alex, Steve". Iedereen kan het gebruiken.

## /report

Op de officiële server stuurt */report Alex insults in the chat* een melding over Alex, die online moet zijn, naar de moderators; de reden is verplicht, tot 200 tekens. Iedereen kan het gebruiken, een paar keer per uur. Elders antwoordt het dat het alleen op de officiële server beschikbaar is. Op elke server neemt de chat van een speler hoogstens 5 berichten per 10 seconden aan.

## Operatorcommando's

Hiermee beheer je wie er op een dedicated server mag spelen.

- */op Alex*, */deop Alex*: maakt Alex operator, of niet meer.
- */kick Alex too loud*: verbreekt de verbinding van Alex, die te zien krijgt "Je bent van de server gezet: too loud".
- */ban Alex griefing*: verbreekt de verbinding van Alex en weigert Alex voortaan, met de reden. */pardon Alex* heft de ban op.
- */whitelist on* en */whitelist off*: staat ze aan, dan kunnen alleen de spelers op de whitelist en de operators binnenkomen. */whitelist add Alex*, */whitelist remove Alex* en */whitelist list* beheren haar.

Bij namen tellen hoofdletters niet mee. Behalve voor */kick* hoeft de speler niet online te zijn. Een naam met spaties zet je tussen aanhalingstekens: */ban "Bad Guy"*. In een realm beheer je de leden via het tabblad Realms, en werkt alleen */kick*.

module: rustcraft:electricity
# Elektriciteit

Elektriciteit brengt energie van de machines die haar maken naar de machines die haar gebruiken. Verbrand brandstof in een [[CombustionGenerator|verbrandingsgenerator]], of haal haar uit de zon, de wind, het water en de stormen; leg [[PowerCable|stroomkabels]] naar je machines; bewaar wat overblijft in [[Battery|batterijen]]. Ermee smelten [[InductionFurnace|inductieovens]] zonder eigen brandstof, graaft een [[Drill|boor]] een schacht tot op de bodem van de wereld, en bewaakt een [[TeslaCoil|teslaspoel]] 's nachts je basis.

Vermogen tel je in watt (W): wat een machine per seconde maakt of gebruikt. Energie tel je in joule (J): wat een batterij bevat. Grote waarden krijgen een voorvoegsel: 1 kW is 1000 W, 1 kJ is 1000 J. Een machine van 1 kW die een seconde draait, gebruikt 1 kJ.

De meeste machines maak je met een [[CopperCoil|koperspoel]], acht koperdraden rond een ijzeren staaf.

{{recipe CopperCoil}}

## Netwerken

- Elektrische blokken die elkaar met een zijde raken, zijn verbonden: kabel met kabel, kabel met machine, machine met machine. Er is geen richting die je fout kunt doen.
- Alle blokken die met elkaar verbonden zijn, vormen een netwerk. Elk moment verdeelt het netwerk wat zijn producenten maken over zijn verbruikers.
- De zon, de wind en het water geven eerst, gratis. Generatoren branden alleen voor de rest, en om de batterijen te laden.
- Wat de verbruikers niet gebruiken, laadt de batterijen. Komen de producenten tekort, dan vullen de batterijen het verschil aan.
- Kunnen zelfs de batterijen het niet dekken, dan krijgt elke verbruiker hetzelfde deel van wat hij vraagt, en werkt hij zoveel langzamer: het netwerk heeft een *tekort*.
- Gratis energie die geen verbruiker gebruikt en geen batterij opneemt, is verloren: een turbine draait toch.
- Een kabel gloeit zolang zijn netwerk energie vervoert.
- Een netwerk kan heel groot zijn, maar niet eindeloos: voorbij 32.768 blokken stroomt er helemaal niets meer.
- Niets ontploft, brandt of gaat stuk door een fout in de bedrading.

{{recipe PowerCable}}

## Producenten

### Verbrandingsgenerator

[[CombustionGenerator]] (1,5 kW): verbrandt elke ovenbrandstof. Open hem (rechterknop) en leg de brandstof in zijn vak, of laat een [[Funnel|trechter]] aan zijn zijkant hem voeden; een trechter erboven geeft hem niets. Een brandstof geeft 20 J voor elke tick dat ze in een oven zou branden: een stuk [[Coal|steenkool]] bevat 32 kJ, ongeveer 21 seconden op vol vermogen. De generator brandt alleen voor de energie die zijn netwerk gebruikt, dus een stuk steenkool smelt in een inductieoven evenveel voorwerpen als in een oven (8), alleen sneller. Hij gloeit en rookt terwijl hij brandt.

{{recipe CombustionGenerator}}

### Zonnepaneel

[[SolarPanel]] (150 W): maakt stroom van het daglicht: al zijn vermogen om twaalf uur 's middags, minder in de ochtend en de avond, niets 's nachts. Regen halveert het, onweer brengt het terug tot een kwart. Het heeft de open hemel nodig: geen blok erboven, zelfs geen glas. Het controleert zijn hemel elke 5 seconden. Zes panelen houden rond het middaguur een inductieoven draaiend.

In de [[guide:space|Leegte]], boven y 1 500, is de zon het sterkst: een paneel dat de hemel ziet, geeft er het dubbele van zijn middagvermogen, 300 W, in elk weer, zolang er geen planeet voor hangt. Dicht bij de zon geeft het meer, ver ervandaan minder.

{{recipe SolarPanel}}

### Windturbine

[[WindTurbine]] (1,2 kW): maakt stroom van de wind, die met de hoogte toeneemt: niets op zeeniveau (y 62) of eronder, alles vanaf 64 blokken boven de zee (y 126), de helft halverwege. Het weer bepaalt hoeveel ze daar krijgt: 60% van haar vermogen bij helder weer, 90% bij regen, 120% bij onweer. Trage vlagen laten dat in een halve minuut 20% stijgen of dalen.

Haar rotor draait voor de zijde die naar jou keek toen je haar plaatste: een schijf met een straal van 3 blokken, 7 blokken breed zonder de hoeken, rond de cel voor die zijde. Houd die schijf vrij van blokken, en van de schijf van een andere turbine: twee turbines naast elkaar hebben 7 blokken van de ene tot de andere nodig. Anders kan de rotor niet draaien: de turbine toont alleen haar naaf, maakt niets en meldt *Geblokkeerd*. Ze controleert haar schijf elke 2 seconden.

{{recipe WindTurbine}}

### Waterrad

[[WaterWheel]] (tot 1,28 kW): maakt stroom van bewegend water. De as wijst naar waar je stond toen je het plaatste, en het rad, 3 blokken breed, staat dwars op die as: de schoepen dompelen in de 8 cellen rond het blok van het rad, in het vlak van het rad. Elke cel met stromend water telt voor één punt, elke cel met vallend water voor twee; stilstaand water, een bron, telt niet. Een punt geeft 80 W, dus vallend water in alle acht cellen geeft 1,28 kW. Het controleert zijn water elke 2 seconden.

{{recipe WaterWheel}}

### Bliksemafleider

[[LightningRod]] (500 kJ per inslag): vangt de bliksem. Tijdens onweer slaat een bliksem die binnen 64 blokken van een afleider met zicht op de hemel zou inslaan, in op de dichtstbijzijnde van die afleiders (zie [[guide:weather|het weer]]). De 500 kJ gaan meteen naar de batterijen van zijn netwerk, voorbij de 2 kW die een batterij anders opneemt, tot ze vol zijn; de rest is verloren. Eén inslag vult een batterij en een kwart van een andere: verbind een afleider met twee ervan. De afleider gloeit na een inslag 5 seconden heet na. Een afleider met een blok erboven, of een die het signaal ontvangt, vangt niets.

{{recipe LightningRod}}

## Opslag

[[Battery]] (400 kJ): neemt en geeft tot 2 kW. Op de voorkant zie je in vier streepjes hoe vol ze is. Vol houdt ze een inductieoven ongeveer 8 minuten draaiend. Breek je haar, dan verliest ze haar lading.

{{recipe Battery}}

## Machines

### Inductieoven

[[InductionFurnace]] (800 W): een oven zonder brandstof. Op vol vermogen smelt hij een voorwerp in 5 seconden voor 4 kJ, twee keer zo snel als een oven; bij een tekort gaat hij langzamer. Zijn venster is dat van een oven, met een vermogensmeter waar de brandstof zou liggen. Een trechter erboven vult hem en een trechter eronder leegt hem, net als bij een oven; een trechter aan de zijkant geeft hem niets. Hij gloeit terwijl hij werkt.

{{recipe InductionFurnace}}

### Boor

[[Drill]] (2 kW): graaft de kolom van 3×3 onder zich, laag voor laag, tot op de bodem van de wereld. In elke laag graaft hij eerst de acht cellen rond het midden, vanaf het noorden met de klok mee, en dan het midden, waar hij een boorpijp legt voor hij verder zakt. Een blok kost 1 kJ, plus 1,5 kJ per punt hardheid: aarde 1,75 kJ, steen 3,25 kJ, anderhalve seconde op vol vermogen. Een laag steen duurt ongeveer 15 seconden.

Wat hij opgraaft, gaat in de container boven op de boor, anders in een ernaast: noord, oost, zuid en dan west. Is daar geen container, dan valt het boven op de boor. Breek de boor en zijn pijp gaat mee; de pijp bestaat niet als voorwerp en laat niets vallen.

Hij graaft nooit een laag die hij niet helemaal kan graven. Hij stopt, en zegt waarom:

- als zijn containers allemaal vol zijn: *Vol*;
- bij water, lava of een blok onder water: *Overstroomd*;
- bij een blok dat niets kan breken, zoals bodemgesteente of obsidiaan: *Onbreekbaar blok*;
- bij een blok waar iets in zit, zoals een kist, een oven of een elektrische machine: *Raakte een container*;
- op een plek waar geen ontploffing iets mag breken, zoals het beschermde gebied van een mod, een portaal, of overal in een wereld waar ontploffingen geen blokken breken: *Afgeschermd*;
- op de bodem van de wereld: *Bodem bereikt*.

Een operator kan de boren verbieden: in een wereld waar de regel *drilling* uitstaat (*/gamerule drilling false*), graaft een boor niets en vraagt hij geen stroom: *Verboden door een regel*.

{{recipe Drill}}

### Teslaspoel

[[TeslaCoil]] (2 kW): bewaakt een basis. Hij laadt een voorraad van 2 kJ, vanaf leeg in een seconde. Eenmaal geladen treft hij, hoogstens één keer per seconde, het dichtstbijzijnde vijandige wezen dat hij binnen 8 blokken van zijn top ziet: een vlamboog voor 6 schade (3 hartjes) en een klein duwtje, wat zijn voorraad opmaakt. Hij treft nooit een speler, een dorpeling, een getemd wezen, een eindbaas of een wachter.

{{recipe TeslaCoil}}

## Stroom ver weg brengen

### Stroompalen en bovenleidingen

Een [[PowerPole|stroompaal]] geleidt stroom zoals een kabel, en draagt bovenleidingen. Houd een [[WireSpool|draadspoel]] vast en gebruik haar op een paal, en dan op een andere: er hangt een leiding tussen, die hun netwerken verbindt alsof ze elkaar raakten. Elke leiding kost een spoel.

- De twee palen mogen tot 32 blokken uit elkaar staan, met niets massiefs in de weg van de leiding.
- Een paal draagt hoogstens 4 leidingen. Twee palen die elkaar raken, zijn al verbonden.
- Gebruik een spoel op twee palen met een leiding ertussen, en de leiding komt naar beneden: je krijgt haar spoel terug.
- Breek een paal, en zijn leidingen komen naar beneden, elk met haar spoel.
- Een leiding geleidt stroom zolang de chunks van beide palen geladen zijn.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Stroomonderbrekers

Een [[Breaker]] geleidt stroom zoals een kabel zolang hij gesloten is. Gebruik hem (rechterknop) om hem te openen of te sluiten. Een signaal opent hem zolang het duurt; hij sluit weer als het signaal weg is, tenzij je hem met de hand had geopend. Zolang het signaal hem openhoudt, maakt gebruiken alleen een opening met de hand ongedaan. Een open onderbreker verbindt niets: hij knipt zijn netwerk in tweeën, en elke kant draait op zichzelf. Zet er een tussen een deel van je basis en de rest, en een hendel ernaast schakelt dat deel uit.

{{recipe Breaker}}

## Het signaal

Elektriciteit en het signaal werken samen:

- Een producent of een machine die het signaal ontvangt, stopt: een generator brandt niet meer, een paneel, een turbine of een rad maakt niets, een afleider vangt geen bliksem, een inductieoven smelt niet meer, een boor graaft niet meer, een teslaspoel laadt en treft niet meer. Een [[Lever|hendel]] naast een generator zet hem uit.
- Een onderbreker die het signaal ontvangt, gaat open.
- Een batterij stopt niet. Een [[Gauge|signaalmeter]] met een batterij erachter leest hoe vol ze is, zoals hij een kist leest: 0 als ze leeg is, tot 15 als ze vol is.

## De multimeter

Houd een [[Multimeter]] vast en mik op een elektrisch blok binnen bereik: een kaart rechtsboven toont wat hij meet.

- De machine: wat ze is, wat ze doet, het vermogen dat ze geeft (+) of neemt (-), en de energie die ze bevat.
- Haar netwerk: het vermogen dat gemaakt, gevraagd en geleverd wordt, de opgeslagen energie van wat de batterijen kunnen bevatten, de voldoening (het deel van het gevraagde dat geleverd is), en hoeveel producenten, opslag, verbruikers en geleiders het heeft.
- Een grafiek van de laatste 30 seconden: de balken van wat gemaakt is, en de streepjes van wat gevraagd is.

{{recipe Multimeter}}

## Aan boord

Een [[guide:vehicles|voertuig]] heeft zijn eigen netwerken. Zijn elektrische blokken die elkaar raken, zijn verbonden zoals in de wereld, en werken terwijl het vaart, rijdt of vliegt: kabels, onderbrekers, batterijen, zonnepanelen, verbrandingsgeneratoren, en de onderdelen hieronder. De netwerken van een voertuig sluiten nooit aan op die van de wereld of van een ander voertuig, zelfs niet waar hun kabels elkaar raken: alleen een scheepsstekker brengt stroom over, in één richting, van de wal naar het schip.

- Windturbines, waterraden, bliksemafleiders, boren, teslaspoelen, inductieovens, luchtregeneratoren en walstopcontacten hebben de wereld om zich heen nodig: op een voertuig doen ze niets en melden ze *Niet op voertuigen*. Een draadspoel hangt daar geen leiding op.
- Een zonnepaneel aan boord heeft de hemel boven zich nodig, op het voertuig en in de wereld. Het geeft minder naarmate het voertuig overhelt, en niets ondersteboven; in de Leegte het dubbele van zijn middagvermogen, hoe het voertuig ook gedraaid is, en niets in de schaduw van een planeet.
- Een [[CombustionGenerator|verbrandingsgenerator]] aan boord brandt op de tank van het voertuig, de brandstof van de motoren, en niet op een eigen vak: gebruik er een brandstof op (rechterknop) en ze gaat in de tank, zoals bij een motor. Zolang het voertuig in Creatief bestuurd wordt, verbrandt hij niets.
- Batterijen aan boord houden hun lading als de wereld wordt opgeslagen, en een batterij die bij een botsing losscheurt, houdt de hare.
- Een voertuig dat helemaal ligt waar de wereld niet geladen is, staat stil, en zijn netwerken ook.

### Elektromotor

[[ElectricMotor]] (1 kW): drijft de propellers en wielen aan zoals een [[VehicleEngine|motor]], op de stroom aan boord in plaats van op brandstof. Hij trekt zoveel als de aandrijving vraagt, tot 1 kW, en niets bij stilstand of terwijl de rem de wielen vasthoudt; op vol vermogen drijft hij even hard aan als een motor. Komt hij stroom tekort, dan drijft hij zoveel zwakker aan. Motoren en elektromotoren bundelen hun kracht: de motoren geven eerst, de elektromotoren de rest. Een propeller in de Leegte, waar hij zich nergens tegen kan afzetten, vraagt niets.

{{recipe ElectricMotor}}

### Ionenmotor

[[IonThruster]] (3 kW): duwt het voertuig van zijn straalpijp weg op stroom alleen, een derde zo hard als een [[VehicleThruster|stuwer]], zonder brandstof of ergol te verbranden, en zonder lucht nodig te hebben: hij duwt in de Leegte net als op de grond. Hij trekt zoveel van zijn 3 kW als het gas vraagt; bij te weinig stroom duwt hij zwakker. Zwak als hij is, is hij gemaakt om zonder ergol door de Leegte te kruisen, op de zon van je panelen: laat het opstijgen over aan de [[RocketNozzle|raketstraalpijpen]]. Zijn straal gloeit cyaan terwijl hij duwt.

{{recipe IonThruster}}

### Scheepsstekker en walstopcontact

Een [[ShipPlug|scheepsstekker]] op een voertuig laadt het vanuit een [[ShoreSocket|walstopcontact]] dat in de wereld staat, op een netwerk aan wal: een kade, een landingsplaats, een station.

- Zet het stopcontact waar het schip ligt, op het netwerk van de wal, en de stekker op het schip waar zijn voorkant tegen het stopcontact ligt als het schip is afgemeerd. Een stekker die je tegen een blok zet, kijkt ervan weg; een stopcontact kijkt naar jou als je het plaatst.
- De stekker zit erin zolang zijn voertuig rust: verankerd, of langzamer dan een half blok per seconde. Zit hij erin, dan gaat hij er pas uit boven een blok per seconde. Eruit is hij *Losgekoppeld*.
- De stroom gaat één kant op, van de wal naar het schip: het stopcontact trekt tot 4 kW uit zijn netwerk, en de stekker geeft die aan de batterijen en machines aan boord zoals een generator dat zou doen, via een buffer van 8 kJ. Aan boord komt hij na de zon en voordat de generatoren de tank verbranden. Onderweg komt er niets bij en gaat er niets verloren. Een schip met volle batterijen trekt niets: het stopcontact meldt *Vol*.
- Eén stopcontact voedt één stekker. Hun voorkanten lichten op, met een klik, zolang er energie stroomt. Losgekoppeld geeft de stekker nog wat er in zijn buffer over is.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### Aan het roer

Aan het roer van een voertuig met batterijen toont de regel boven de hotbar ook hun lading, allemaal samen, of dat ze leeg zijn. Met elektromotoren of ionenmotoren aan boord staat er *Te weinig stroom* als ze minder dan de helft kregen van wat ze vroegen: de batterijen raken op.

De [[Multimeter|multimeter]] leest de blokken van een voertuig zoals die van de wereld: mik op een ervan binnen bereik, aan boord of ernaast.

## Wat een machine meldt

| Status | Betekenis |
|---|---|
| Werkt | Ze draait: een producent geeft, een machine krijgt alles wat ze vraagt, een kabel of een onderbreker vervoert energie. |
| Inactief | Ze heeft niets te doen: niets te smelten, een teslaspoel die geladen wacht, een producent wiens stroom niemand nodig heeft, een batterij die neemt noch geeft, een afleider die op de bliksem wacht. |
| Tekort | Een machine die minder krijgt dan ze vraagt, en zoveel langzamer werkt. |
| Gestopt door het signaal | Ze ontvangt het signaal. |
| Geen brandstof | Een generator die niets te verbranden heeft. |
| Geen hemel | Een zonnepaneel of een bliksemafleider met een blok erboven. |
| Nacht | Een zonnepaneel 's nachts. |
| Geen wind | Een windturbine op zeeniveau of lager. |
| Geblokkeerd | Een windturbine met een blok in haar schijf, of de schijf van een andere turbine. |
| Geen water | Een waterrad zonder stromend of vallend water rond zijn as. |
| Vol | Een batterij die niet meer kan bevatten; een boor met volle containers; een [[AirRegenerator|luchtregenerator]] waarvan de ruimte vol lucht is; een [[ShoreSocket|walstopcontact]] waarvan het schip niets meer opneemt. |
| Overstroomd | Een boor die water, lava of een blok onder water bereikte. |
| Onbreekbaar blok | Een boor die een blok bereikte dat niets kan breken. |
| Raakte een container | Een boor die een blok bereikte waar iets in zit. |
| Afgeschermd | Een boor op een plek waar geen ontploffing iets mag breken. |
| Bodem bereikt | Een boor op de bodem van de wereld. |
| Laadt op | Een batterij die energie opneemt. |
| Ontlaadt | Een batterij die energie geeft. |
| Open | Een open onderbreker. |
| Niet verbonden | Ze raakt geen ander elektrisch blok. |
| Netwerk te groot | Haar netwerk is over de grens: er stroomt niets. |
| Niet op voertuigen | Een windturbine, een waterrad, een bliksemafleider, een boor, een teslaspoel, een inductieoven, een luchtregenerator of een walstopcontact op een voertuig: het heeft de wereld om zich heen nodig, en doet daar niets. |
| Verboden door een regel | Een boor in een wereld waar de regel *drilling* uitstaat. |
| Niet afgesloten | Een [[AirRegenerator|luchtregenerator]] die niet in een afgesloten ruimte blaast: ingemetseld, in de open lucht, of in een ruimte met een gat. Hij vraagt geen stroom. |
| Alleen op voertuigen | Een [[ShipPlug|scheepsstekker]], een [[ElectricMotor|elektromotor]] of een [[IonThruster|ionenmotor]] in de wereld: die werkt alleen op een voertuig, en doet hier niets. |
| Losgekoppeld | Een [[ShipPlug|scheepsstekker]] waarvan de voorkant tegen geen [[ShoreSocket|walstopcontact]] ligt, of een stopcontact waar geen stekker tegenaan ligt. Een stekker zit er alleen in zolang zijn voertuig rust: verankerd, of bijna stil. |

## Goed om te weten

- Alleen de blokken van geladen chunks doen mee: een netwerk dat tot in een niet-geladen chunk reikt, draait zonder wat daar staat.
- Stromend water en lava spoelen nooit een elektrisch blok of de pijp van een boor weg: ze stoppen ertegen als tegen een muur.

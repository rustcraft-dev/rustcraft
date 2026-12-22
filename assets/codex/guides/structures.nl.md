# Bouwwerken

De wereld herbergt dorpen aan de oppervlakte, drie soorten kerkers van de oppervlakte tot aan de lava, drie zeldzame grote bouwwerken, scheepswrakken op de zeebodem met een schat in de buurt, en het hol van de Gloedmoeder. Hun kisten worden gevuld als de wereld wordt gegenereerd.

## Hoe de buit werkt

Elke kist en elk vat heeft 27 vakken. Elke rij van zijn tabel wordt apart geworpen: eerst de kans, dan een aantal tussen de twee getallen. Een kist kan veel rijen bevatten, of geen enkele. Wat een kist bevat, ligt vast door de seed van de wereld en zijn plek.

## Dorpen

In elk gebied van 512 x 512 blokken ligt hoogstens één dorp, met een kans van 4 op 5. Een dorp heeft droog, vrij vlak land nodig onder hoogte 76, ruim binnen een bioom dat een dorpsstijl heeft, ver van reusachtige junglebomen. Het reikt hoogstens 64 blokken van zijn midden.

### Stijlen

{{table structures.styles | Stijl | Biomen | Gebouwd van | Vlakte | Muren van eikenhouten planken, palen van eikenstammen, rieten daken; grindstraten | Savanne | Muren van stampaarde, palen en vloeren van acacia, rieten daken; grindstraten | Woestijn | Muren van stampaarde, vloeren van gehouwen steen, palen en daken van baksteen; zandstraten | Besneeuwd | Sparrenhouten planken en stammen, sparrenhouten daken; grindstraten}}

Jungles, bergen, ijspieken, zeeën en rivieren hebben geen dorpen.

### Gebouwen

In het midden staat een put op een plein. Van 2 tot 4 kanten ervan lopen straten naar buiten, die tot 5 keer vertakken, met een lamp om de 9 blokken. Langs die straten staan tot 14 gebouwen:

| Gebouw | Hoe algemeen | Hoogstens per dorp |
|---|---:|---:|
| Klein huis | 40 | onbeperkt |
| Veld (geploegde grond met rogge) | 15 | 4 |
| Groot huis | 14 | onbeperkt |
| Graanschuur | 10 | 2 |
| Hok | 9 | 2 |
| Smidse | 7 | 1 |

"Hoe algemeen" is het gewicht waarmee elk gebouw wordt getrokken, op 95.

### Hokken

Elk hok bevat 2 tot 4 dieren, gekozen uit die van de stijl van het dorp:

- Vlakte: [[mob:Sheep]], [[mob:Pig]], [[mob:Chicken]], [[mob:Cow]]
- Savanne: [[mob:Cow]], [[mob:Goat]], [[mob:Chicken]]
- Woestijn: [[mob:Goat]], [[mob:Chicken]]
- Besneeuwd: [[mob:Sheep]], [[mob:Rabbit]]

### Dorpelingen

Elk huis, klein of groot, heeft één dorpeling. Hun beroepen volgen de volgorde waarin de huizen gebouwd zijn: [[mob:Farmer]], [[mob:Smith]], [[mob:Cartographer]], [[mob:Fisher]], [[mob:Shepherd]], [[mob:Librarian]], [[mob:Healer]], [[mob:Mason]], en dan opnieuw, elk huis met de werkplek van zijn dorpeling. Bij de put staat een opdrachtenbord. Overdag wandelen ze rond hun huis en 's nachts gaan ze naar binnen. Niets kan ze pijn doen en vijandige wezens negeren ze. De cartograaf verkoopt de weg naar de dichtstbijzijnde kerker. Zie [[guide:trading|handelen]].

### Buit in dorpen: smidse

{{table structures.forge | Voorwerp | Kans | Aantal}}

### Buit in dorpen: graanschuur

{{table structures.granary | Voorwerp | Kans | Aantal}}

### Buit in dorpen: huizen en andere gebouwen

{{table structures.house | Voorwerp | Kans | Aantal}}

## Kerkers

Elk gebied van 256 x 256 blokken kan één kerker van elke soort bevatten. Hoe dieper ze liggen, hoe beter hun buit. Werelden van voordat er kerkers bestonden, hebben er geen.

| Kerker | Kans per gebied | Waar | Kisten en vaten | Bewakers |
|---|---:|---|---|---|
| Ruïne | 50% | Op vlak, droog land, onder de bergen, ver van dorpen | 3 kisten, 3 vaten | 4 [[mob:Bramble]], 3 [[mob:Gnawer]] |
| Crypte | 75% | Aan een grotwand, y 4 tot 50 (y 20 tot 50 in een oude wereld) | 2 kisten, 1 vat | 6 [[mob:Gnawer]] |
| Heiligdom | 60% | Aan een grot bij de lava, y -55 tot -47 (y 9 tot 17 in een oude wereld) | 3 kisten | 4 [[mob:Roller]], 2 [[mob:Cinderling]] |

- **Ruïne**: een zaal zonder dak met gebroken muren. Een [[Ladder]] gaat naar een kelder.
- **Crypte**: een schip tussen twee rijen graven, met een kamer erachter.
- **Heiligdom**: een zaal met zuilen van [[Obsidian]] tussen twee lavakanalen, met aan het eind een altaar. Er staan ook een [[GoldBlock]] en twee keer een [[BronzeBlock]]. Het ligt in de [[guide:depths|laag de Oven]], dus zijn bewakers zijn twee keer zo sterk.

Het gebied met het hol van de Gloedmoeder heeft geen crypte en geen heiligdom.

### Bewakers

Elke bewaker heeft zijn eigen plek in het plan van de kerker. Een kerker ontwaakt zolang er een speler binnen 36 blokken is. Om de 2 seconden is er dan 1 kans op 4 dat er een bewaker op een van zijn plekken verschijnt, meer in de diepere lagen (maal de kracht van de laag).

- Bewakers hebben geen duisternis nodig, anders dan andere vijandige wezens.
- Een bewaker verschijnt nooit binnen 8 blokken van een speler, en ook niet waar een speler de plek kan zien.
- Een kerker bevat hoogstens 5 vijandige wezens tegelijk (minder als hij minder plekken heeft), maal de kracht van de laag.
- Op Vredig verschijnt er niets.

**Om de bewakers te stoppen** zet je een [[Torch]], een [[Lantern]] of een brandend [[Campfire]] binnen 3 blokken van elke plek, of vul je de plek met een blok.

### Wachters

Naast zijn bewakers heeft elke kerker een eigen wachter in zijn grote zaal: een gevecht tussen dat met gewone vijandige wezens en dat met de Gloedmoeder in. Hij verschijnt zodra een speler binnen 36 blokken komt, en zijn gezondheid staat in een balk bovenaan het scherm terwijl hij vecht.

| Kerker | Wachter | Gezondheid | Zijn kracht | Hij laat achter |
|---|---|---:|---|---|
| Ruïne | [[mob:Thornwarden]] | 90 | Zijn doornen vertragen flink en vergiftigen wie binnen 6 blokken staat, elke 7 seconden | [[Thornblade]] |
| Crypte | [[mob:HollowKing]] | 70 | Hij stapt elke 6 seconden uit de schaduw achter een speler die hij niet kan bereiken; zijn aanraking verzwakt | [[GravediggerMattock]] |
| Heiligdom | [[mob:ObsidianSentinel]] | 120 | De grond barst om hem heen open en gooit en verbrandt wie binnen 5 blokken is, elke 8 seconden; hij slingert gloeiende stukken van ver | [[EmberCharm]] |

- Een wachter gaat nooit verder dan 20 blokken van waar hij verscheen: ren verder, en hij gaat terug en geneest.
- Versla je hem, dan laat hij zijn voorwerp vallen, dat je nergens anders vindt, en komt hij nooit terug in die kerker, ook niet na herladen. Elke kerker heeft zijn eigen wachter.
- Laat je hem met rust, ver van elke speler, dan gaat hij weg en komt hij heel terug.
- Op Vredig verschijnt er niets.

### Buit in ruïnes

{{table structures.ruin | Voorwerp | Kans | Aantal}}

### Buit in crypten

{{table structures.crypt | Voorwerp | Kans | Aantal}}

### Buit in heiligdommen

{{table structures.sanctuary | Voorwerp | Kans | Aantal}}

## Grote bouwwerken

De grote bouwwerken zijn zeldzamer en veel groter dan de kerkers, en een expeditie waard: ongeveer één op de 30 tot 50 gebieden van 256 x 256 blokken bevat er een van elke soort, waar het land ervoor ligt. Een gebied met zo'n bouwwerk heeft geen andere kerker. Elk heeft zijn bewakers, een eigen wachter, kisten, en een kluis ommuurd met [[Wardstone]], dat niets breekt, achter een [[VaultDoor]] die geen hand opent: alleen het signaal van haar puzzel doet dat. Een hendel in elke kluis opent de deur van binnenuit. Een wereld die ervoor is opgeslagen, heeft ze alleen in de gebieden die ze nog niet had gegenereerd.

| Bouwwerk | Waar | Bewakers | Wachter |
|---|---|---|---|
| Begraven tempel | In de woestijn, half onder het zand | [[mob:Dunelurker]] | [[mob:Dunecaller]] |
| Gevallen vesting | In de bergen, drie verdiepingen hoog | [[mob:Gnawer]], [[mob:Roller]], [[mob:Bramble]] | [[mob:IronCastellan]] |
| Verzonken stad | Op de zeebodem, minstens 15 blokken diep | [[mob:Drowner]] | [[mob:Tidecaller]] |

- **Begraven tempel**: vier obelisken met een gouden top staan op een terras; een trap daalt door een schacht naar een gang vol vallen. De drukplaten daar zetten de uitwerpers in de muren in werking, die pijlen op je benen schieten (loop door het midden), en een kuil met cactussen op de bodem kruist de gang. Dan komt de grote zaal, en aan de achterwand de kluisdeur tussen vier hendels, elk boven een uitwerper en onder een teken. Maar één hendel opent de deur: de tempel eert de zon, zoals zijn obelisken en het mozaïek van de zaal ook doen. De andere schieten pijlen.
- **Gevallen vesting**: een vervallen ringmuur met vier torens en een poortgebouw rond een binnenplaats, en een donjon: de wachtzaal, de kazerne erboven, en bovenaan de zaal van de wachter, met een ladder in de hoek ernaartoe. De kluis steekt uit de achterkant van die zaal. De deur gaat open zolang er iets op de plaat in de nis ernaast drukt, die te laag is om in te stappen: gooi er een voorwerp in.
- **Verzonken stad**: ondergelopen huizen rond een plein, een laan van gebroken zuilen, en een glazen koepel die zijn lucht houdt. De ingang is een ondergelopen gang onder het voetstuk, aan de voorkant, die uitkomt in een bad in het midden van de vloer. In de koepel staat de kluisdeur tussen vier hendels onder vier kleuren; de juiste is de kleur van de ster van het plein. Uit de andere stroomt water.

| Wachter | Gezondheid | Zijn kracht | Hij laat achter |
|---|---:|---|---|
| [[mob:Dunecaller]] | 100 | Terwijl hij vecht, rijst elke 10 seconden een [[mob:Dunelurker]] naast hem uit de grond op, zolang er minder dan 3 in de buurt zijn; zijn klappen vertragen | [[Sunreaver]] |
| [[mob:IronCastellan]] | 140 | Zijn schild pareert de klappen van voren; elke 5 seconden slaat hij wie binnen 3,5 blokken is weg en verzwakt hij die flink | [[CastellanSignet]] |
| [[mob:Tidecaller]] | 110 | Elke 7 seconden sleurt haar onderstroom wie ze binnen 12 blokken ziet naar haar toe, en vertraagt die | [[TidePearl]] |

### Buit in de begraven tempel

{{table structures.temple | Voorwerp | Kans | Aantal}}

### Buit in de gevallen vesting

{{table structures.fortress | Voorwerp | Kans | Aantal}}

### Buit in de verzonken stad

{{table structures.sunken_city | Voorwerp | Kans | Aantal}}

### Buit in kluizen

De kisten van de kluizen zijn de rijkste van de wereld: de rollen van de zeldzame betoveringen, diamanten, en soms een [[MotherEmber]].

{{table structures.vault | Voorwerp | Kans | Aantal}}

## Scheepswrakken en begraven schatten

Elk gebied van 320 x 320 blokken heeft 70% kans op een scheepswrak, op een zeebodem van 9 tot 40 blokken diep. In zijn kist, onder het dek van de achtersteven, zit naast de buit altijd een [[TreasureMap]].

De kaart leidt naar een kist die 2 blokken onder de grond begraven ligt, 24 tot 72 blokken van het wrak, op een oever of in ondiep water als dat in de buurt is. Zolang je de kaart bij je hebt, staat de plek op je kaarten aangegeven met een rood kruis met de naam "X". Graaf daar om de kist te vinden.

### Kist in een scheepswrak

{{table structures.shipwreck | Voorwerp | Kans | Aantal}}

### Begraven schat

{{table structures.treasure | Voorwerp | Kans | Aantal}}

## De wonderen van de zee

De zeeën van nieuwe werelden verbergen ook verdronken stadjes, scheepskerkhoven, blauwe gaten, barrièreriffen en sargassozeeën, elk hoogstens een paar kilometer van de volgende. De verdronken stadjes en de kerkhoven hebben kisten. Zie [[guide:seas|zeeën en eilanden]].

## Het hol van de Gloedmoeder

Elke wereld met kerkers heeft één hol, een grote grot op lavahoogte rond een lavameer, waar de eindbaas van het spel slaapt. Een [[DepthsCompass]] wijst ernaar. Zie [[guide:ember-mother|de Gloedmoeder]].

## Bouwwerken vinden

Typ /locate gevolgd door een naam om de dichtstbijzijnde te krijgen (zie [[guide:commands|commando's]]):

| Bouwwerk | Commando |
|---|---|
| Dorp | /locate village |
| Ruïne | /locate ruin |
| Crypte | /locate crypt |
| Heiligdom | /locate sanctuary |
| Begraven tempel | /locate temple |
| Gevallen vesting | /locate fortress |
| Verzonken stad | /locate sunken_city |
| Scheepswrak | /locate shipwreck |
| Verdronken stadje | /locate drowned_town |
| Scheepskerkhof | /locate ship_graveyard |

Zonder commando's ga je op verkenning: een dorp komt bij je waypoints als je er binnen 48 blokken komt, een kerker binnen 8 blokken, het hol binnen 40. De cartograaf verkoopt ook de weg naar de dichtstbijzijnde kerker, en vertelt over het dichtstbijzijnde grote bouwwerk als hij er een kent binnen 2048 blokken. /locate zoekt een groot bouwwerk tot 4096 blokken ver.

# De diepten

De ondergrond is in drie lagen verdeeld, elke zwaarder dan die erboven. Hoe dieper je gaat, hoe sterker en talrijker de vijandige wezens, en hoe beter wat ze laten vallen. De eerste keer dat je een laag bereikt, verschijnt haar naam op het scherm en verdien je een [[page:achievements|prestatie]].

## Twee soorten wereld

Een **nieuwe wereld** is diep: het steen gaat onder y 0 over in somberrots en loopt door tot het bodemgesteente op y -64. Een wereld die is opgeslagen voordat de diepe ondergrond erbij kwam, blijft **ondiep**, zoals ze gemaakt is: bodemgesteente op y 0. De lagen, de lava en de ertsen liggen in elk op andere hoogten.

| | Nieuwe wereld | Oude wereld |
|---|---|---|
| Bodemgesteente | y -64, ruw tot -60 | y 0 |
| Laagste grotten | y -59 | y 6 |
| Lavameren | elke grot op y -54 en lager | elke grot op y 10 en lager |
| [[Gloomrock]] | onder y 0, gemengd met steen rond -2 tot 0 | geen |
| Grotbiomen | y 46 tot -56 | geen |

Grotten zijn uitgehakt op verdiepingen die zo'n 48 blokken uit elkaar liggen. Onder y 48 komen ze uit op kamers, en in een nieuwe wereld worden ze onder y 0 grote holtes. Bodemgesteente kun je niet breken. Val je onder y -114, dan verlaat je de wereld en ga je dood.

## De drie lagen

Een plek telt alleen als ondergronds met echte grond erboven: water, bladeren en planten verbergen de hemel niet, dus de bodem van een meer ligt niet in een laag.

| Laag | Nieuwe wereld | Oude wereld | Kracht van vijandige wezens |
|---|---|---|---:|
| De grotten | onder y 50 | onder y 50 | 100% |
| De diepten | onder y 0 | onder y 20 | 150% |
| De Oven | onder y -40 | onder y 12 | 200% |

### Wat kracht verandert

Een vijandig wezen houdt de kracht van de laag waarin het verscheen. Kracht vermenigvuldigt, naar boven afgerond:

- zijn gezondheid, de schade van zijn klappen en de ervaring die het geeft;
- hoeveel vijandige wezens er tegelijk om je heen kunnen zijn: 10, dan 15, dan 20 binnen 64 blokken;
- hoe vaak ze verschijnen: één poging per 2 seconden in de grotten, één plus 50% kans op een tweede in de diepten, twee in de Oven;
- hoe vaak er om zijn buit geloot wordt als je het doodt: één keer in de grotten, één keer plus 50% kans op twee keer in de diepten, twee keer in de Oven;
- hoeveel bewakers een [[guide:structures|kerker]] kan bevatten.

Daarbovenop kan een wezen dat je diep onder de grond doodt een bonus laten vallen:

| Laag | Bonusbuit |
|---|---|
| De grotten | geen |
| De diepten | [[IronIngot]], 1 op 8 |
| De Oven | [[GoldIngot]], 1 op 6, en [[Diamond]], 1 op 20 |

### De vijandige wezens van de grotten, laag per laag

Gezondheid, schade van een klap op moeilijkheid Normaal, en ervaring:

{{table depths.hostiles | Vijandig wezen | De grotten | De diepten | De Oven | {health} GP • {damage} schade • {xp} XP}}

Onder een dak en onder y 50 zijn de gewone vijandige wezens [[mob:Gnawer|Knagers]] (in roedels van 2 tot 4) en [[mob:Roller|Rollers]]. Vanaf de diepten is 1 op 3 in plaats daarvan een [[mob:Cinderling]], die gloed gooit die je in brand zet.

## Grotbiomen

In een nieuwe wereld horen de grotten onder y 46 bij een van vijf biomen, of bij geen enkele: twee liggen boven y 0, drie eronder. Vind de dichtstbijzijnde met /locate en de naam: limestone_halls, glowworm_grottoes, lush_caves, crystal_caves of basalt_galleries (zie [[guide:commands|commando's]]). De grotten ertussen hebben hun eigen rotsspitsen.

### Kalksteenzalen

Van y 0 tot 46: zalen van bleke, in lagen afgezette kalksteen, met spitsen die aan de daken hangen en op de vloeren staan, zuilen waar er twee elkaar raakten, en poelen met helder water.

### Gloeiwormgrotten

Van y 0 tot 46: grotten van lei waarvan de daken vol hangen met de blauwe draden van gloeiwormen, boven stille poelen.

### Weelderige grotten

Vochtige grotten bekleed met [[Moss|mos]] op vloeren en plafonds, met waterpoelen in de vloer, reusachtige gloeiende paddenstoelen, struiken in bloei, en [[CaveVine|grotranken]] tot 6 blokken lang die aan de plafonds hangen, sommige met een lantaarn die de grot verlicht. Vreedzame [[mob:Mossback|Mosruggen]] grazen hier; ze verschijnen samen met de grot en laten mos en soms leer vallen. Met mos werken drankjes langer in de [[page:alchemy|distilleerkolf]], en van grotrank brouw je werpdrankjes van gif.

### Kristalgrotten

Holtes met wanden van [[Geodestone]], doorsneden door aders van gloeiend [[Glowcrystal]], met bundels kristal zo hoog als bomen en [[CrystalCluster|kristalclusters]] op de vloer en het dak. Het kristal van een holte is violet, azuur of roze. Kristallen en clusters breken met alles en geven [[CrystalShard|kristalscherven]]. [[mob:Shardling|Scherflingen]] bewaken deze grotten: een paar zijn er al als je de grot vindt, en er verschijnen er meer in het donker op geodesteen. De gloed van de kristallen houdt vijandige wezens ervan af vlakbij te verschijnen.

### Basaltgangen

Alleen onder y -18, dicht bij de lava: gangen van [[Basalt]] in treden en zuilen, doorkliefd door aders van gloeiend [[Magma]], met lavapoelen in de vloer. [[mob:Slagcrawler|Slakkenkruipers]] verschijnen in het donker op basalt en magma; hun beet brandt. Op magma staan verbrandt je, tenzij je sluipt. Magma is het ingrediënt van het drankje van vuurbestendigheid.

## Gevaren

- **Lava** doet meteen 4 schade en nog eens 4 elke halve seconde dat je erin blijft, vertraagt je tot kruipen, en laat je 15 s branden nadat je eruit bent. Water dooft het branden, maar niet zolang je nog in de lava zit.
- **Vuur** laat je 4 s branden, 1 schade per seconde. De gloed van Sintellingen en de beet van Slakkenkruipers branden ook.
- **Water**: je hebt 15 s lucht, daarna verlies je 2 gezondheid per seconde.
- **Vallen** doet 1 schade per blok voorbij 3, en een harnas verzacht dat niet.

## Hoe je je voorbereidt

- **Licht.** Elke lichtbron binnen 8 blokken, langs elke as, houdt vijandige wezens tegen: zet onderweg een [[Torch]] of [[Lantern]] neer, en je laat veilige grond achter je.
- **Harnas.** Elk punt harnas haalt 4% af van klappen van wezens, pijlen, vuur en lava. Een volledig ijzeren harnas haalt er 60% af. Zie [[page:armour|harnas]] en [[guide:combat|gevecht]].
- **Vuurbestendigheid.** Het [[FireResistancePotion]] (neutrale basis en magma) houdt 3 minuten lang alle schade van vuur, lava en magma tegen: drink het voor de Oven.
- **Onderwaterademen.** Het [[WaterBreathingPotion]] (neutrale basis en [[Kelp]]) houdt je lucht 3 minuten vol.
- **Nachtzicht.** Het [[NightVisionPotion]] (neutrale basis en [[RawGlowfin]]) maakt de wereld 3 minuten lichter.
- **Water.** Een [[WaterBucket]] dooft het branden. Een lavabron die door water geraakt wordt, verandert in obsidiaan, stromende lava in keisteen. Water doodt ook Sintellingen.
- **Een houweel waarmee je de weg terug kunt hakken.** Voor goud en diamanten heb je een ijzeren houweel nodig; zie [[guide:ores|ertsen]].
- **Een respawnpunt.** Gebruik een slaapmat voor je afdaalt: daar kom je terug als je doodgaat. Zie [[guide:health|gezondheid]].

Beneden, ter hoogte van de lava, wacht de Gloedmoeder in haar hol. Een [[DepthsCompass]] wijst ernaartoe. Zie [[guide:ember-mother|de Gloedmoeder]].

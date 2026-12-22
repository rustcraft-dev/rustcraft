# Spelmodi

Een wereld maak je met een spelmodus, een moeilijkheid en een wereldtype, die je allemaal kiest in het venster **Nieuwe wereld** van het scherm Singleplayer (Ctrl + N). De spelmodus en de moeilijkheid kun je later met een commando veranderen, het wereldtype niet.

## Overleven en Creatief

Er zijn vier spelmodi. Overleven is de standaard.

|  | Overleven | Creatief |
|---|---|---|
| Schade | Vallen, wezens, vuur, lava, verdrinking en honger doen je pijn | Niets doet je pijn |
| Honger en lucht | Voedsel daalt, lucht raakt op onder water | Nooit |
| Gezondheid | Komt alleen terug als je voedsel op 18 of hoger staat | Komt vanzelf terug, 1 punt per 4 s |
| Vliegen | Nee | Ja, F of twee keer springen zet het aan of uit; blokken houden je tegen zoals te voet |
| Voorwerpen | Gehakt, gemaakt, gevonden | Uit de voorwerpenlijst naast de inventaris |
| Betoveren en het aambeeld | Kosten ervaringsniveaus | Gratis |
| Bogen en kruisbogen | Verbruiken een pijl of bout per schot | Hebben geen munitie nodig |
| Effecten van wezens | Gif, traagheid en andere werken op je | Nooit; drankjes werken wel |
| Dood | Je laat alles vallen wat je draagt | Je laat niets vallen |
| Prestaties | Te verdienen | Niet te verdienen; alleen de speeltijd telt |

In Creatief geeft de catalogus van de voorwerpenlijst je voorwerpen: een klik legt een volle stapel op de cursor, een rechtsklik één voorwerp, en Shift + klik een volle stapel in je inventaris. Een stapel die je op de catalogus teruglegt, wordt vernietigd. Schakel je vliegend van Creatief naar Overleven, dan sta je weer op je voeten.

### Avontuur

Een derde modus, Avontuur, is Overleven waarin je geen blokken breekt of plaatst: ook geen emmers, vuur, schoffelen of planten. Deuren, hendels, knoppen en stoelen werken gewoon. Het is de modus van de maps van het officiële netwerk.

### Toeschouwer

Een vierde modus, Toeschouwer, laat je ongezien rondkijken: je vliegt altijd, dwars door blokken, niemand ziet je en je raakt niets aan. Je breekt, plaatst of gebruikt geen blokken, slaat niet en wordt niet geslagen, en raapt niets op; wezens negeren je. **/spectator** zet hem aan, en nog een keer brengt je terug naar de modus die je had.

### Van modus wisselen

Typ **/gamemode creative**, **/gamemode survival** of **/gamemode adventure** (of **/gamemode spectator**) in de chat (T). Het verandert alleen je eigen modus. In een singleplayerwereld kan het altijd; op een server heb je operatorrechten nodig. Zie [[guide:commands|Commando's]].

De modus van elke speler wordt met die speler opgeslagen. In de modus die voor de wereld is gekozen, beginnen nieuwe spelers.

## Moeilijkheid

De moeilijkheid hoort bij de wereld en geldt voor iedereen erin. Ze bepaalt hoe hard vijandige wezens slaan, en of ze er überhaupt zijn. Normaal is de standaard.

| Moeilijkheid | Wat ze doet |
|---|---|
| Vredig | Geen vijandige wezens. Die er al zijn, verdwijnen. De Gloedmoeder wordt nooit wakker. |
| Makkelijk | Een klap van *d* doet de helft plus 1, naar beneden afgerond, en nooit meer dan *d*. |
| Normaal | Klappen doen hun volle schade. |
| Moeilijk | Klappen doen anderhalf keer zoveel, naar beneden afgerond. |

Wat er van de klappen van een paar vijandige wezens wordt, in punten gezondheid (je hebt er 20):

{{table game-modes.blows | Wezen | Makkelijk | Normaal | Moeilijk}}

Vijandige wezens slaan ook harder naarmate je dieper komt: zie [[guide:depths|De diepten]]. Een harnas verzacht die klappen (zie [[page:armour|Harnas]]). De moeilijkheid verandert niets aan vallen, vuur, verdrinking of honger.

Verander haar met **/difficulty peaceful**, **easy**, **normal** of **hard**. Op Vredig zijn de vijandige wezens bij de volgende tick weg.

## Wereldtypes

| Type | Hoe de wereld eruitziet |
|---|---|
| Standaard | Continenten, zeeën en alle biomen op hun gewone grootte. |
| Grote biomen | Biomen die twee keer zo groot zijn, en de continenten met ze mee. |
| Archipel | Eilanden verspreid over een wijde zee. |
| Eén bioom | Overal hetzelfde bioom. |

Zie [[page:biomes|de biomen]] voor elk ervan.

Het venster Nieuwe wereld biedt Standaard, Grote biomen en Archipel. Een wereld met één bioom maak je met een dedicated server, wanneer die zijn wereld aanmaakt:

**rustcraft-server --world-type single-biome --biome desert**

Het bioom noem je bij zijn sleutel, zoals **plains**, **jungle** of **ice_spikes**. De opties **--world-type**, **--game-mode** en **--difficulty** van de server gelden alleen voor een wereld die hij aanmaakt: een bestaande wereld houdt de hare. Zie [[guide:multiplayer|Multiplayer]].

In het veld Seed van het venster Nieuwe wereld vul je een getal van 0 tot 4294967295 in; laat je het leeg, dan is de seed willekeurig.

## Zie ook

- [[guide:first-day|Je eerste dag]] in Overleven
- [[guide:health|Gezondheid en honger]]
- [[guide:controls|Besturing]]

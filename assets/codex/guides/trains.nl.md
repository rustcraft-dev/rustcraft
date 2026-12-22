# Treinen

Een eigen spoorlijn, met rails die buigen: leg de lijn, zet er een locomotief met rijtuigen op, steek het vuur aan en rijd. Iedereen aan boord loopt rond, zit, slaapt en kookt terwijl het land voorbijtrekt. Treinen hebben niets te maken met [[Rail|rails]] en mijnkarren, die blijven werken zoals altijd.

## In vijf minuten

- Maak een [[TrackLayer|spoorlegger]] en houd [[Rail|rails]] bij je.
- Klik met de spoorlegger in je hand met rechts op de grond waar de lijn begint, loop door, klik met rechts waar ze heen moet, en nog eens.
- Zet een [[LocomotiveCrate|locomotief]] op het spoor, met zijn neus in de richting waarin hij moet vertrekken, en dan een [[CoachCrate|rijtuig]] er vlak achter. Ze koppelen vanzelf.
- Klik een paar keer met rechts op de [[SteamBoiler|stoomketel]] met steenkool in je hand.
- Klik met rechts op het [[VehicleHelm|roer]] in de cabine om te gaan zitten, en duw naar voren.

## Het spoor leggen

{{recipe TrackLayer}}

- **Rechtsklik** zet het begin. Elke rechtsklik daarna legt het spoor door tot waar je mikt, in één boog die zonder hoek aansluit op het spoor ervoor. Je ziet het voordat je het legt: groen als het kan, rood als het niet kan, en de regel boven de hotbar zegt waarom.
- **Linksklik** haalt het begin weg. Klik met rechts bij het eind van een spoor om daar verder te gaan. Mik op het eind van een ander spoor om erop aan te sluiten: zo sluit je een lus.
- **Sluip en klik met rechts** neemt het stuk op waarop je mikt, en geeft de rails terug. Een spoor onder een trein blijft liggen.
- Eén rail legt twee blokken spoor. In Creatief kost het niets.
- Een stuk stijgt hoogstens 4%, dat is 4 blokken op 100, en een bocht heeft een straal van minstens 24 blokken. Mik verder voor een ruimere bocht.
- Het land wordt vanzelf klaargemaakt onder het spoor: ingegraven door een heuvel, opgevuld boven een kuil, op een brug met pijlers over een dal of water. Je betaalt er niets voor, en er komt geen blok uit. Kisten en andere blokken met inhoud blijven staan: haal ze zelf weg, want een trein stopt ervoor.

## De wagons

- [[LocomotiveCrate]]: een stoomketel, en een cabine met een roer.
- [[CoachCrate]]: zitplaatsen langs een gangpad.
- [[SleepingCarCrate]]: bedden en een oven.
- [[FreightCarCrate]]: kisten.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Zet een krat op een spoor, met ruimte voor de hele wagon. Twee wagons die elkaar langzaam raken, koppelen, en je loopt van de ene naar de andere door de deuren aan hun uiteinden. Klik met een lege hand met rechts op een [[Coupler|koppelstuk]] om de wagons erachter los te laten.

Een wagon bestaat uit gewone blokken: breek ze, plaats andere, verf hem helemaal over. Kisten, vaten, ovens en bedden werken aan boord, ook als hij rijdt. Je slaapt de nacht door in een bed aan boord, maar na je dood kom je er niet terug: tegen die tijd is het ver weg.

### Zelf bouwen

- Zet een [[Bogie|draaistel]] op een spoor: het is al een wagon, van één blok lang. Bouw erop en eromheen.
- Zet een tweede draaistel in lijn met het eerste, een paar blokken verder: de wagon neemt de bochten nu op beide, zoals een lange wagon.
- Met een [[Coupler|koppelstuk]] aan elk eind, in lijn met de draaistellen, kan hij aan een trein.
- Met een [[SteamBoiler|stoomketel]] en een [[VehicleHelm|roer]] is het een locomotief.
- Houd hem hoogstens vijf blokken breed, anders schuurt hij langs de tunnels.

## Rijden

- **Vooruit, achteruit**: één stand gas meer of minder: vier vooruit, twee achteruit.
- **Links, rechts**: de kant die je bij de volgende wissel op gaat.
- **Springen**: remt zolang je hem ingedrukt houdt.
- **Sluipen**: de fluit.
- **Het roer verlaten** (F): verlaat de stoel.

Elke stand is een snelheid, 6 blokken per seconde meer dan de vorige. Het gas blijft staan waar je het laat: zet het, sta op en loop een rondje door de trein. Hij remt vanzelf voor het eind van het spoor, voor een blok erop en voor andere wagons. Zit er niemand aan het roer, dan remt hij ook af voor de bochten.

- **Het vuur**: de stoomketel verbrandt alles wat een oven verbrandt. De druk doet er zo'n twintig seconden over om op te lopen, en zakt als het vuur uitgaat. Hoe harder je trekt, hoe sneller de brandstof opgaat.
- **De last**: een ketel verdeelt zijn kracht over alle wagons. Zet er twee bij een lange trein, of op een helling.
- **De bochten**: hoe scherper de bocht, hoe langzamer je hem neemt: 24 blokken per seconde bij een straal van 48, 17 bij een straal van 24. De regel boven de hotbar waarschuwt je. Ga je een kwart sneller dan dat, met iemand aan het roer, dan loopt de trein uit de rails.

## Uit de rails

Een trein die ontspoort, rijdt over het land door zo goed als hij kan, en breekt wat hij tegenkomt. Zijn wagons zijn er nog: klik er met de spoorlegger met rechts op, dicht bij een spoor, om elk terug te zetten. De regel *derailing* zet ongelukken uit: */gamerule derailing false*.

## Commando's

Voor de operators: */track lay 100 left 60 90* legt honderd blokken recht, en dan een kwartcirkel met een straal van 60 naar links; */track lift* neemt het dichtstbijzijnde stuk op; */train spawn locomotive* zet een kant-en-klare wagon op het dichtstbijzijnde spoor, en */train remove* haalt de dichtstbijzijnde wagon weg.

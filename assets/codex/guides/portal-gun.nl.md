module: rustcraft:portals
# Portaalgeweer

Het [[PortalGun|portaalgeweer]] opent twee portalen, een blauw en een oranje: loop het ene in en je komt uit het andere, met je snelheid, en je kijkt erdoorheen. De aanvalsknop schiet het blauwe portaal, de gebruiksknop het oranje.

{{recipe PortalGun}}

## Waar een portaal opengaat

Een portaal is 2 blokken breed en 3 hoog, op een muur, een vloer of een plafond. De 6 vakken muur eronder moeten massieve volle blokken zijn (geen glas, bladeren of portaalbestendige beplating), met niets massiefs in de 6 vakken ervoor. Een portaal sluit als zijn muur verandert. Schiet je een kleur nog eens, dan verhuist zijn portaal.

## Dichtbij en ver schieten

- **Dichtbij**: een blok binnen 128 blokken raak je meteen, waar je mikt.
- **Ver**: voorbij 128 blokken vliegt het schot door, 0,4 tot 4 seconden naargelang de afstand, naar alles wat je ziet: een berg aan de horizon, een planeet aan de hemel, de aarde gezien vanaf een maan. Heeft een portaal geen ruimte op de zijde die het raakt, dan verspringt het naar de dichtstbijzijnde vloer of muur binnen 8 blokken. Het blok waarop je mikt, krijgt een omlijning zo ver als de wereld om je heen geladen is.
- Een ver schot dat geen portaal opent, zegt boven de hotbar waarom: het is in de zon verbrand, er was geen ruimte, de wereld daar was niet klaar, de plek is beschermd, of het geweer had geen lading.

## Ladingen

In Overleven kost elk ver schot één lading van het geweer; schoten dichtbij zijn gratis, en in Creatief is elk schot dat.

- Het geweer bevat 8 ladingen, te zien aan de balk eronder in zijn vak en aan zijn beschrijving. Een vers geweer heeft er geen.
- Laden doe je door het op een [[Battery|batterij]] binnen handbereik te schieten: het geweer sluit zich aan en neemt zoveel ladingen als de energie van de batterij kan betalen, 50 kJ per lading, en opent daar geen portaal. Een volle batterij vult een leeg geweer. Zie [[guide:electricity|stroom]] om batterijen te vullen.
- De ladingen blijven op het geweer, waar het ook heen gaat, en worden ermee opgeslagen.

## Tussen werelden

Een portaal kan in een andere wereld staan dan zijn tweeling: op een planeet en op de aarde, op de maan en op de planeten aan haar hemel. Erdoorheen zie je die wereld zoals ze daar is, haar hemel, haar zon en haar nacht, en je loopt er zo in, met haar gewicht en haar lucht. Wezens en gevallen voorwerpen gaan er ook door; voertuigen stoppen bij de muur van het portaal. De grond rond je portalen blijft geladen terwijl je weg bent.

## Goed om te weten

- Een ver schot van een speler die geen operator is, opent geen portaal binnen 16 blokken van het spawnpunt van een server.
- Een spel waarin de spelers alleen in hun eigen zones mogen bouwen, houdt ook hun verre schoten daar.
- Hoe ver de verre schoten gaan, is de regel *portal_gun_reach* van */gamerule* (0, de standaard, voor geen grens; 128 voor alleen schoten dichtbij), bij de [[guide:commands|commando's]]. De spellen van het officiële netwerk houden het geweer dichtbij, tenzij het spel iets anders zegt.

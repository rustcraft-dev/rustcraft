module: rustcraft:villages
# Dorpelingen en handel

Elk dorp heeft dorpelingen van acht beroepen: boeren, smeden, cartografen, vissers, herders, bibliothecarissen, genezers en metselaars. Ze kopen voor [[Coin|munten]] wat jij in overvloed hebt, en verkopen eten, gereedschap, harnas, wol, boeken, drankjes, steen, en de weg naar de dichtstbijzijnde kerker.

## Zo handel je

- Gebruik een dorpeling (rechtermuisknop) om zijn aanbod te openen.
- Een ruil haalt de prijs uit je inventaris en geeft je de waren. Kun je niet betalen, dan wordt hij geweigerd.
- Het handelsvenster sluit als je meer dan **5 blokken** weggaat.
- Je eerste ruil levert de prestatie [[page:achievements|Een eerlijke prijs]] op.

### Munten

Munten zijn het enige geld, en je kunt ze niet maken. Verdien ze door aan dorpelingen te verkopen, of vind ze: kisten in scheepswrakken bevatten er de helft van de keren 2 tot 9, kisten met een begraven schat 8 tot 24, en een visschat kan uit 4 munten bestaan. Zie [[guide:structures|bouwwerken]] en [[guide:fishing|vissen]].

### Voorraad en aanvullen

Elk aanbod heeft een voorraad: hoeveel keer een dorpeling het op een dag doet. Is ze op, dan wacht het aanbod. Elke dorpeling vult al zijn aanbiedingen aan **bij zonsopgang**. De voorraad telt per dorpeling, dus twee smeden verkopen twee keer zoveel zwaarden.

### Niveaus

Een dorpeling krijgt bij elke ruil ervaring, meer voor het aanbod van zijn hogere niveaus, en klimt van **Beginner** naar Leerling, Gezel, Expert en **Meester**. Elk niveau ontgrendelt het aanbod van dat niveau: het handelsvenster toont het niveau van de dorpeling, zijn ervaring en het aanbod dat nog vergrendeld is. De volgorde van het aanbod hieronder is die van de niveaus.

## Het aanbod

{{table trading.offers | Je geeft | Je krijgt | Per dag | De weg naar de dichtstbijzijnde kerker}}

### De weg naar een kerker

Het laatste aanbod van de cartograaf geeft geen voorwerp: hij vertelt je in de chat waar de dichtstbijzijnde kerker is, van welke soort ook (ruïne, crypte of heiligdom), gezocht binnen 2048 blokken. Het antwoord noemt de soort, de afstand, een van de acht windrichtingen, en voor crypten en heiligdommen hoeveel blokken hoger of lager. Bijvoorbeeld: *"De dichtstbijzijnde kerker is een crypte, 100 blokken naar het noorden, 40 blokken lager"*.

In een wereld zonder kerkers is het antwoord *"Er is geen kerker bekend in deze wereld"*. Meer over kerkers lees je in [[guide:structures|bouwwerken]].

## Dorpelingen

- Overdag wandelt een dorpeling rond zijn huis en rust hij tussen de wandelingen. **'s Nachts gaat hij naar huis en blijft daar.** Hij loopt door deuren, en staat stil terwijl hij handelt.
- Niets kan een dorpeling pijn doen: klappen, pijlen en werpdrankjes laten hem met rust. Vijandige wezens negeren dorpelingen en jagen alleen op spelers.

### Beroepen en werkplekken

Elk klein of groot huis van een dorp krijgt één dorpeling, die erin geboren is, met zijn werkplek. De beroepen komen om de beurt, in de volgorde waarin de huizen gebouwd zijn. Elk heeft zijn werkplek: de compostbak van de boer, de smidsbank van de smid, de kaarttafel van de cartograaf, de visroker van de visser, het weefgetouw van de herder, de leeslessenaar van de bibliothecaris, de kruidentafel van de genezer en de steenzaag van de metselaar. Andere gebouwen, zoals de smidse, de graanschuur of de velden, hebben geen dorpeling.

### Een dorp dat groeit

Overdag krijgen twee dorpelingen die dicht bij elkaar zijn een kind als er in hun dorp een bed staat waar geen dorpeling bij woont, hoogstens eens per twee dagen elk. Het kind wordt volwassen geboren, naast het vrije bed, en neemt het beroep van een werkplek in het dorp die een dorpeling mist, en anders dat van een ouder. Bouw bedden en werkplekken in een dorp, en het groeit.

## Het opdrachtenbord

Bij de put van elk dorp staat een opdrachtenbord. Gebruik het (rechtermuisknop) om de drie opdrachten van vandaag te lezen, in te leveren wat je hebt volbracht, en je reputatie te zien. Neem een opdracht aan met **/orders take <number>** bij het bord; **/orders** toont die van jou en **/orders drop <number>** geeft er een op. Je hebt er hoogstens drie.

- **Leveren**: breng de waren naar het bord, dat ze aanneemt.
- **Verslaan**: versla wezens van een soort nadat je de opdracht hebt aangenomen.
- **Verkennen**: ga naar een plek en kom dan terug. De chat zegt wanneer je er bent.

Een opdracht betaalt munten en **reputatie**. Met 15 reputatie, en daarna 40, tonen de borden grotere opdrachten, die beter betalen.

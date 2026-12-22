# De Architect-modus

De Architect-modus vormt de wereld in grote streken: een vloer, een muur, een doos van steen, een koepel van glas, een gat in een heuvel, een gebouw dat je kopieert en verderop weer neerzet. Hij is voor **operators** in **Creatief**: in singleplayer ben jij dat. Druk op **Tab** om hem aan en uit te zetten; een paneel linksboven toont de instellingen en de toetsen.

Zolang hij aanstaat, tekenen de muisknoppen in plaats van te breken en te plaatsen, en reikt hij ver: zo'n 128 blokken.

## Een kader tekenen

- **Twee keer rechtsklikken** bouwt. De eerste klik begint op de zijde waar je op mikt; verplaats je vizier en het kader groeit in het groen over het vlak van die zijde; de tweede klik legt het neer, met het blok in je hand.
- **Twee keer linksklikken** hakt uit, in het rood: de blokken van het kader worden lucht.
- **Alt en twee klikken** selecteert, in het blauw, zonder iets te veranderen.
- Tussen de twee klikken maakt het **wieltje** het kader dikker: omhoog maakt een bouwsel hoger of een uitholling dieper, omlaag gaat de andere kant op. Met **Ctrl** gaat het 8 blokken per tik.
- De andere knop laat de tekening vallen.

Onder het vizier zie je tijdens het tekenen de maat van het kader en het aantal blokken. Een bewerking bevat hoogstens 2.097.152 blokken: een groter kader kleurt rood en wordt geweigerd.

## De selectie

Het laatst getekende kader is de selectie, met een blauwe omtrek. Mik op een van de zijden en draai aan het wieltje: die zijde schuift naar buiten of naar binnen, en een kruis markeert haar. Dan, met **Alt** en een letter:

- **Alt+F** vult haar met het blok in je hand, **Alt+D** (of **Delete**) maakt haar leeg.
- **Alt+R** vervangt in de selectie elk blok zoals dat waar je op mikt door het blok in je hand, of door lucht als je hand leeg is.
- **Alt+C** kopieert haar, **Alt+X** knipt haar uit, **Alt+V** plakt: de kopie volgt je vizier in het oranje, het wieltje draait haar een kwartslag per keer, een rechtsklik legt haar neer, zo vaak je wilt, en een linksklik stopt met plakken.
- **Alt+E** stapelt haar: kopieën komen op een rij in je kijkrichting, het wieltje telt ze (tot 64) en een rechtsklik legt ze neer. Een langere muur, een hogere toren, een rij zuilen.
- **Alt+Q** vergeet de selectie.

De letters zijn die op je toetsen: op een AZERTY-toetsenbord is **Alt+Z** de toets met de Z.

## Vormen, vullingen en maskers

- **Alt+S** verandert de vorm die in het kader getekend wordt: een doos, een rechtopstaande cilinder of een bol. De tekening toont de ringen.
- **Alt+H** verandert de vulling: massief, hol (een schil van één blok dik), muren (geen vloer en geen plafond) of randen (een geraamte).
- **Alt+M** verandert het masker: over alles, alleen in de lucht (wat er staat, blijft) of alleen over blokken (de lucht blijft lucht: een heuvel met een nieuwe laag van een andere steen).
- **Alt+B** mengt alle blokken van je hotbar door elkaar, voor een bodem van steen en grind of een muur van versleten bakstenen.
- **Alt+A** kiest of plakken ook de lucht neerlegt, en zo leegmaakt wat eronder ligt (een exacte kopie, de standaard), of laat staan wat er is.

Uithakken en leegmaken nemen de vorm over, maar maken haar altijd helemaal leeg.

## Bouwtekeningen

Een bouwtekening is een bouwwerk in een eigen bestand, dat je in elke andere wereld kunt neerzetten: een andere wereld van jou, of een server waar je operator bent.

- Selecteer het bouwwerk (**Alt** en twee klikken), dan opent **Alt+P** je bouwtekeningen. Typ een naam en druk op **Enter**: de selectie wordt opgeslagen zoals ze is, blokken gedraaid zoals ze staan, lucht inbegrepen. Het klembord verandert niet.
- In een andere wereld: **Alt+P**, dan **Plaatsen** naast een bouwtekening. Ze volgt je vizier in het oranje net als bij plakken, het wieltje draait haar en een rechtsklik legt haar neer, zo vaak je wilt. **Alt+Z** maakt het ongedaan.
- Een bouwtekening is een bestand in de map *blueprints* van de spelmap, met haar naam als bestandsnaam: kopieer het om het met een vriend te delen, die het in zijn eigen map zet. Het is ook een opgeslagen kaart, die een pack vanuit zijn map *maps* kan neerzetten.
- Blokken die niet bestaan in de wereld waar je haar neerzet (die van een pack dat ontbreekt), blijven leeg, en het spel noemt ze. Kisten komen er leeg in te staan, en er wordt niets anders bewaard dan blokken.

**Verwijderen** vraagt het eerst voor een bouwtekening voorgoed verdwijnt.

## Ongedaan maken en opnieuw

**Alt+Z** maakt je laatste bewerking ongedaan, **Alt+Y** doet haar opnieuw. De server bewaart je laatste 32 bewerkingen zolang je in de wereld blijft; elke operator maakt alleen de eigen bewerkingen ongedaan. Een grote bewerking wordt in een paar seconden gelegd: het paneel toont hoe ver ze is, en je volgende opdrachten wachten erop.

## In de chat

- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape]* vult het kader tussen twee hoeken: *~* staat voor je eigen positie, *~3* voor drie blokken ervandaan. *air* maakt het leeg. Voorbeeld: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- */undo* en */redo* maken ongedaan en doen opnieuw, zoals **Alt+Z** en **Alt+Y**.

Zie [[guide:commands|commando's]] voor de rest.

# Claude: vrienden, instellingen en kosten

Wie er in je wereld met Claude mag praten, wat het uit zichzelf doet, wat het onthoudt en wat het kost. Zie [[guide:claude|Claude]] om te beginnen.

## Vrienden

In een wereld die voor vrienden openstaat, blijft Claude van jou. In de lade met de draden geef je elke vriend een recht:

| Recht | Wat Claude voor die vriend doet |
|---|---|
| Geen recht | Niets: de vriend krijgt te horen dat hij het jou moet vragen |
| Lezen | Antwoorden, en naar de wereld kijken |
| Voorstellen | Ook hologrammen tonen, die alleen jij accepteert |
| Bouwen | Ook bouwen |

Elke vriend heeft ook een quotum: standaard 10 berichten per uur en 1 dollar per dag. Rechten en quota blijven bij de wereld. Vrienden typen */claude* en hun bericht, en lezen het antwoord in de chat. Welk recht ze ook hebben, Claude verplaatst jou nooit voor hen en voert geen operatorcommando voor hen uit.

## Wat het uit zichzelf zegt

Zodra je in een sessie met Claude hebt gepraat:

- waarschuwt het spel je als de nacht bijna valt of als je zwaargewond bent, hoogstens eens per 5 minuten;
- kan Claude je vertellen dat er een vijandig wezen bij je basis is, dat er een zeldzaam erts open en bloot naast je ligt, of dat er een vriend binnenkwam, hoogstens eens per 30 minuten.

Bij een waarschuwing doet het zelf nooit iets. "Waarschuw me niet meer voor de nacht" zet één soort uit.

## Routines

Een routine is iets wat Claude doet als het zover is: "steek elke avond de fakkels rond de basis aan". Ze werkt ook in latere sessies, en start Claude zo nodig vanzelf, wat een beetje kost. Vraag Claude om haar te vergeten als je haar niet meer wilt.

## Wat het onthoudt

Claude houdt van elke wereld een geheugen bij: de plekken die je een naam geeft, je smaak, het werk dat loopt en wat zijn agents gebouwd hebben. Het gesprek gaat verder waar het stopte als de wereld weer opengaat, en een agent die halverwege gestopt is, kan verdergaan.

Het geheugen is een bestand dat je kunt lezen en aanpassen: *saves/<world>/claude/memory.md*. Ernaast staan in *skills/* de scripts die goed werkten, die zijn agents opnieuw gebruiken.

## Wat het kost

Claude werkt via je eigen Claude Code, en gebruikt het account daarvan. Onder de titel van elke draad toont de lade de tokens en een schatting van de kosten in dollars. Om minder uit te geven:

- zeg precies wat je wilt, en waar: de staf helpt daarbij;
- vraag om een voorstel voor een groot bouwwerk;
- stop een draad die je niet meer nodig hebt, vanuit de lade;
- kies lichtere modellen, of zet de inspecteur uit, in de instellingen hieronder.

## Het instellingenbestand

*agent/claude.json*, in de spelmap, wordt gelezen telkens als er een draad begint:

| Naam | Standaard | Wat het instelt |
|---|---|---|
| *models* | zie het bestand | Het model van Claude, van de agents en van de inspecteur |
| *inspection* | *true* | Of een inspecteur naar de grote bouwwerken kijkt |
| *inspect_from* | *500* | Vanaf hoeveel blokken een bouwwerk wordt geïnspecteerd |
| *direct_cells* | *256* | Het grootste bouwwerk dat Claude zelf neerzet; 0 geeft elk bouwwerk aan een agent |
| *initiative* | *true* | Of het je mag waarschuwen |
| *watch_minutes* | *30* | Het minste aantal minuten tussen twee waarschuwingen van Claude |
| *routines* | *true* | Of de routines draaien |

De vonk boven je schouder, de kleine bouwers en de lichtstralen zijn alleen voor de sier: **Instellingen**, **Interface**, "Claude in de wereld" verbergt ze.

## Wat er wordt verstuurd

Wat je aan Claude schrijft, en wat het van de wereld ziet om je te antwoorden, gaat via Claude Code naar Anthropic, net als wanneer je Claude Code zelf gebruikt.

Los daarvan kan **Instellingen**, **Gegevens**, "Claude-rapporten" de makers van rustcraft het verloop van je vragen sturen, om Claude in het spel te verbeteren: wat je schreef, wat het antwoordde en deed, en wat het kostte. Het staat uit tot je het aanzet. De berichten van je vrienden en de chat tussen spelers worden nooit verstuurd, en de rapporten worden na 30 dagen gewist.

## Andere programma's

*/agent on* laat een ander programma op je computer, zoals een eigen AI-agent, in je wereld handelen als jou terwijl je speelt. */agent off*, of de wereld verlaten, zet het uit. Zie [[guide:commands|commando's]].

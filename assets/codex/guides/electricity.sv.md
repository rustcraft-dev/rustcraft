module: rustcraft:electricity
# Elektricitet

Elektricitet för energi från maskinerna som gör den till maskinerna som använder den. Bränn bränsle i en [[CombustionGenerator|förbränningsgenerator]], eller ta den från solen, vinden, vattnet och åskvädren; dra [[PowerCable|elkablar]] till dina maskiner; spara det som blir över i [[Battery|batterier]]. Med den smälter [[InductionFurnace|induktionsugnar]] utan eget bränsle, en [[Drill|borr]] gräver ett schakt ner till världens botten, och en [[TeslaCoil|teslaspole]] vaktar din bas på natten.

Effekt räknas i watt (W): vad en maskin gör eller använder varje sekund. Energi räknas i joule (J): vad ett batteri rymmer. Stora värden får ett prefix: 1 kW är 1000 W, 1 kJ är 1000 J. En maskin på 1 kW som går i en sekund använder 1 kJ.

De flesta maskiner görs med en [[CopperCoil|kopparspole]], åtta koppartrådar runt en järntacka.

{{recipe CopperCoil}}

## Nät

- Elektriska block som rör vid varandra med en sida är anslutna: kabel till kabel, kabel till maskin, maskin till maskin. Det finns ingen riktning att göra fel.
- Alla block som är anslutna till varandra bildar ett nät. Varje ögonblick fördelar nätet det producenterna gör mellan förbrukarna.
- Solen, vinden och vattnet ger först, gratis. Generatorer bränner bara för resten, och för att ladda batterierna.
- Det förbrukarna inte använder laddar batterierna. När producenterna inte räcker till täcker batterierna skillnaden.
- När inte ens batterierna räcker får varje förbrukare samma andel av det den begär, och arbetar så mycket långsammare: nätet *svälter*.
- Gratis energi som ingen förbrukare använder och inget batteri tar emot går förlorad: ett vindkraftverk snurrar ändå.
- En kabel glöder medan dess nät flyttar energi.
- Ett nät kan vara mycket stort, men inte oändligt: över 32 768 block flödar ingenting alls i det.
- Ingenting exploderar, brinner eller går sönder av ett kopplingsfel.

{{recipe PowerCable}}

## Producenter

### Förbränningsgenerator

[[CombustionGenerator]] (1,5 kW): bränner vilket ugnsbränsle som helst. Öppna den (höger knapp) och lägg bränslet på dess plats, eller låt en [[Funnel|tratt]] vid sidan mata den; en tratt ovanför ger den ingenting. Ett bränsle ger 20 J för varje tick det skulle brinna i en ugn: ett [[Coal|kol]] rymmer 32 kJ, ungefär 21 sekunder vid full effekt. Generatorn bränner bara för energin dess nät använder, så ett kol smälter lika många föremål i en induktionsugn som i en ugn (8), bara snabbare. Den glöder och ryker medan den brinner.

{{recipe CombustionGenerator}}

### Solpanel

[[SolarPanel]] (150 W): gör ström av dagsljuset: full effekt mitt på dagen, mindre på morgonen och kvällen, inget på natten. Regn halverar den, ett åskväder ger en fjärdedel. Den behöver öppen himmel: inget block ovanför, inte ens glas. Den kontrollerar sin himmel var 5:e sekund. Sex paneler driver en induktionsugn mitt på dagen.

I [[guide:space|Tomrummet]], över y 1 500, är solen starkast: en panel som ser himlen ger dubbelt sin middagseffekt, 300 W, i alla väder, så länge ingen planet skuggar den. Nära solen ger den mer, långt från den mindre.

{{recipe SolarPanel}}

### Vindkraftverk

[[WindTurbine]] (1,2 kW): gör ström av vinden, som ökar med höjden: inget i höjd med havet (y 62) eller under det, allt 64 block över havet (y 126) och högre, hälften halvvägs. Vädret avgör hur mycket det får där: 60% av sin effekt i klart väder, 90% i regn, 120% i åskväder. Långsamma byar flyttar det 20% upp eller ner under en halv minut.

Rotorn snurrar framför sidan som var vänd mot dig när du placerade det: en skiva med 3 blocks radie, 7 block tvärs över utan hörnen, runt cellen framför den sidan. Håll skivan fri från block, och från ett annat vindkraftverks skiva: två bredvid varandra behöver 7 block från det ena till det andra. Annars kan rotorn inte snurra: vindkraftverket visar bara sitt nav, gör ingenting och säger *Blockerad*. Det kontrollerar sin skiva var 2:a sekund.

{{recipe WindTurbine}}

### Vattenhjul

[[WaterWheel]] (upp till 1,28 kW): gör ström av vatten i rörelse. Axeln pekar mot där du stod när du placerade det, och hjulet, 3 block tvärs över, står vinkelrätt mot axeln: dess skovlar doppar i de 8 cellerna runt hjulets block, i hjulets plan. Var och en av dem som rymmer rinnande vatten ger en poäng, var och en som rymmer fallande vatten två; stilla vatten, en källa, ger inget. En poäng ger 80 W, så fallande vatten i alla åtta cellerna ger 1,28 kW. Det kontrollerar sitt vatten var 2:a sekund.

{{recipe WaterWheel}}

### Åskledare

[[LightningRod]] (500 kJ per nedslag): fångar blixten. Under ett åskväder landar ett nedslag inom 64 block från en åskledare som ser himlen på den närmaste sådana i stället (se [[guide:weather|vädret]]). Dess 500 kJ går direkt in i batterierna i åskledarens nät, förbi de 2 kW ett batteri annars tar emot, upp till det de rymmer; resten går förlorad. Ett nedslag fyller ett batteri och en fjärdedel av ett till: anslut en åskledare till två av dem. Åskledaren glöder het i 5 sekunder efter ett nedslag. En åskledare med ett block ovanför, eller en som tar emot signalen, fångar ingenting.

{{recipe LightningRod}}

## Lagring

[[Battery]] (400 kJ): tar emot och ger upp till 2 kW. Framsidan visar hur fullt det är, i fyra streck. Fullt driver det en induktionsugn i ungefär 8 minuter. Förstört förlorar det sin laddning.

{{recipe Battery}}

## Maskiner

### Induktionsugn

[[InductionFurnace]] (800 W): en ugn utan bränsle. Vid full effekt smälter den ett föremål på 5 sekunder för 4 kJ, dubbelt så snabbt som en ugn; svälter den går det långsammare. Dess fönster är en ugns, med en effektmätare där bränslet skulle ligga. En tratt ovanför fyller den och en tratt under tömmer den, som för en ugn; en tratt vid sidan ger den ingenting. Den glöder medan den arbetar.

{{recipe InductionFurnace}}

### Borr

[[Drill]] (2 kW): gräver pelaren på 3×3 under sig, ett lager i taget, ner till världens botten. I varje lager gräver den först de åtta cellerna runt mitten, från norr medurs, sedan mitten, där den lägger ett borrör innan den går ner. Ett block kostar 1 kJ, plus 1,5 kJ per poäng av dess hårdhet: jord 1,75 kJ, sten 3,25 kJ, en och en halv sekund vid full effekt. Ett lager sten tar ungefär 15 sekunder.

Det den gräver går in i behållaren ovanpå borren, annars i en bredvid: norr, öster, söder, sedan väster. Utan behållare där faller det ovanpå borren. Bryt borren så försvinner röret med den; röret har inget föremål och tappar ingenting.

Den gräver aldrig ett lager den inte kan gräva helt. Den stannar, och säger varför:

- när alla dess behållare är fulla: *Full*;
- vid vatten, lava eller ett block under vatten: *Översvämmad*;
- vid ett block inget bryter, som urberg eller obsidian: *Okrossbart block*;
- vid ett block som rymmer något, som en kista, en ugn eller en elektrisk maskin: *Träffade en behållare*;
- vid en plats ingen explosion får bryta, som en modds skyddade område, en portal, eller var som helst i en värld där explosioner inte bryter block: *Skärmad*;
- vid världens botten: *Nådde botten*.

En operatör kan förbjuda borrarna: i en värld där regeln *drilling* är av (*/gamerule drilling false*) gräver en borr ingenting och begär ingen ström: *Förbjuden av en regel*.

{{recipe Drill}}

### Teslaspole

[[TeslaCoil]] (2 kW): vaktar en bas. Den laddar ett lager på 2 kJ, på en sekund från tomt. Högst en gång i sekunden slår den, när den är laddad, den närmaste fientliga varelse den ser inom 8 block från sin topp: en ljusbåge för 6 skada (3 hjärtan) och en liten knuff, som tömmer lagret. Den slår aldrig en spelare, en bybo, en tämjd varelse, en boss eller en väktare.

{{recipe TeslaCoil}}

## Föra ström långt

### Elstolpar och luftledningar

En [[PowerPole|elstolpe]] leder ström som en kabel gör, och håller luftledningar. Håll en [[WireSpool|kabelrulle]] och använd den på en stolpe, sedan på en annan: en ledning hänger mellan dem och förenar deras nät som om de rörde vid varandra. Varje ledning tar en rulle.

- De två stolparna får stå upp till 32 block från varandra, utan något fast i ledningens väg.
- En stolpe håller högst 4 ledningar. Två stolpar som rör vid varandra är redan anslutna.
- Använd en rulle på två stolpar som en ledning förenar så tas ledningen ner: du får tillbaka rullen.
- Bryt en stolpe så faller dess ledningar, och var och en tappar sin rulle.
- En ledning leder ström medan båda stolparnas chunkar är laddade.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Brytare

En [[Breaker|brytare]] leder ström som en kabel gör medan den är sluten. Använd den (höger knapp) för att öppna eller sluta den. En signal öppnar den så länge den varar; den sluts igen när signalen upphör, om du inte öppnat den för hand. Medan signalen håller den öppen tar det bara tillbaka en öppning för hand att använda den. En öppen brytare ansluter ingenting: den delar sitt nät i två, och varje sida går för sig. Sätt en mellan en del av din bas och resten, så stänger en spak bredvid den av den delen.

{{recipe Breaker}}

## Signalen

Elektriciteten och signalen arbetar ihop:

- En producent eller en maskin som tar emot signalen stannar: en generator slutar bränna, en panel, ett vindkraftverk eller ett hjul gör ingenting, en åskledare fångar ingen blixt, en induktionsugn slutar smälta, en borr slutar gräva, en teslaspole slutar ladda och slå. En [[Lever|spak]] bredvid en generator stänger av den.
- En brytare som tar emot signalen öppnas.
- Ett batteri stannar inte. En [[Gauge|signalmätare]] med ett batteri bakom sig läser av hur fullt det är, som den läser av en kista: 0 när det är tomt, upp till 15 när det är fullt.

## Multimetern

Håll en [[Multimeter]] och sikta på ett elektriskt block inom räckhåll: ett kort uppe till höger visar vad den läser av.

- Maskinen: vad den är, vad den gör, effekten den ger (+) eller tar (-), och energin den rymmer.
- Dess nät: effekten som produceras, begärs och levereras, energin som lagras av det batterierna rymmer, täckningen (andelen av det begärda som levererats), och hur många producenter, lager, förbrukare och ledare det har.
- En graf över de senaste 30 sekunderna: staplarna för det som producerats, och markeringarna för det som begärts.

{{recipe Multimeter}}

## Ombord

Ett [[guide:vehicles|fordon]] har egna nät. Dess elektriska block som rör vid varandra är anslutna som i världen, och går medan det seglar, rullar eller flyger: kablar, brytare, batterier, solpaneler, förbränningsgeneratorer, och delarna nedan. Ett fordons nät förenas aldrig med världens, eller med ett annat fordons, ens där deras kablar rör vid varandra: bara en skeppskontakt för över ström, åt ett håll, från land till skeppet.

- Vindkraftverk, vattenhjul, åskledare, borrar, teslaspolar, induktionsugnar, luftåtervinnare och landuttag behöver världen omkring sig: på ett fordon gör de ingenting och säger *Inte på fordon*. En kabelrulle spänner ingen ledning där.
- En solpanel ombord behöver himlen ovanför sig, på fordonet och i världen. Den ger mindre när fordonet lutar, och inget upp och ner; i Tomrummet dubbelt sin middagseffekt, hur fordonet än är vänt, och inget i skuggan av en planet.
- En [[CombustionGenerator|förbränningsgenerator]] ombord bränner ur fordonets tank, dess motorers bränsle, och inte ur en egen plats: använd ett bränsle på den (höger knapp) så går det till tanken, som på en motor. Medan fordonet körs i kreativt läge bränner den ingenting.
- Batterier ombord behåller sin laddning när världen sparas, och ett batteri som slits loss i en krasch behåller sin.
- Ett fordon som helt och hållet är där världen inte är laddad står stilla, dess nät också.

### Elmotor

[[ElectricMotor]] (1 kW): driver propellrarna och hjulen som en [[VehicleEngine|motor]] gör, på strömmen ombord i stället för bränsle. Den drar så mycket drivningen begär, upp till 1 kW, och inget på tomgång eller medan bromsen håller hjulen; vid full effekt driver den lika hårt som en motor. Med för lite ström driver den så mycket svagare. Motorer och elmotorer slår ihop sin kraft: motorerna ger först, elmotorerna resten. En propeller i Tomrummet, där den inte har något att ta spjärn mot, begär ingenting.

{{recipe ElectricMotor}}

### Jonmotor

[[IonThruster]] (3 kW): skjuter fordonet bort från sitt munstycke på bara ström, en tredjedel så hårt som en [[VehicleThruster|styrraket]], utan att bränna vare sig bränsle eller ergol, och utan att behöva luft: den fungerar i Tomrummet som på marken. Den drar så mycket av sina 3 kW som gaspådraget begär; med för lite ström blir den svagare. Svag som den är är den gjord för att resa i Tomrummet utan ergol, på solen i sina paneler: lämna starten åt [[RocketNozzle|raketmunstyckena]]. Dess stråle glöder cyan medan den arbetar.

{{recipe IonThruster}}

### Skeppskontakt och landuttag

En [[ShipPlug|skeppskontakt]] på ett fordon laddar det från ett [[ShoreSocket|landuttag]] som står i världen, på ett nät i land: en kaj, en landningsplatta, en station.

- Sätt uttaget där skeppet vilar, på landets nät, och kontakten på skeppet där dess framsida vilar mot uttaget när skeppet är förtöjt. En kontakt placerad mot ett block vetter bort från det; ett uttag vetter mot dig när du placerar det.
- Kontakten är inkopplad medan dess fordon vilar: ankrat, eller långsammare än ett halvt block i sekunden. När den väl är i går den ur först över ett block i sekunden. Ur är den *Urkopplad*.
- Strömmen går åt ett håll, från land till skeppet: uttaget drar upp till 4 kW från sitt nät, och kontakten ger det till batterierna och maskinerna ombord som en generator skulle, genom en buffert på 8 kJ. Ombord kommer den efter solen och före att generatorerna bränner ur tanken. Inget uppstår eller går förlorat på vägen. Ett skepp med fulla batterier drar inget: uttaget säger *Full*.
- Ett uttag matar en kontakt. Deras framsidor tänds, med ett klick, medan energi flödar. Urkopplad ger kontakten ändå det som är kvar i bufferten.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### Vid rodret

Vid rodret på ett fordon med batterier visar raden över snabbraden också deras laddning, alla tillsammans, eller säger att batteriet är slut. Med elmotorer eller jonmotorer ombord säger den *Ont om ström* när de fått mindre än hälften av det de begärt: batterierna håller på att ta slut.

[[Multimeter|Multimetern]] läser av ett fordons block som världens: sikta på ett inom räckhåll, ombord eller bredvid.

## Vad en maskin säger

| Status | Betydelse |
|---|---|
| Arbetar | Den går: en producent ger, en maskin får allt den begär, en kabel eller en brytare leder energi. |
| Vilande | Den har inget att göra: inget att smälta, en teslaspole som är laddad och väntar, en producent vars ström ingen behöver, ett batteri som varken tar eller ger, en åskledare som väntar på blixten. |
| Svälter | En maskin som får mindre än den begär, och arbetar så mycket långsammare. |
| Stoppad av signalen | Den tar emot signalen. |
| Inget bränsle | En generator utan något att bränna. |
| Ingen himmel | En solpanel eller en åskledare med ett block ovanför. |
| Natt | En solpanel på natten. |
| Ingen vind | Ett vindkraftverk i höjd med havet eller lägre. |
| Blockerad | Ett vindkraftverk vars skiva rymmer ett block, eller ett annat vindkraftverks skiva. |
| Inget vatten | Ett vattenhjul utan rinnande eller fallande vatten runt axeln. |
| Full | Ett batteri som rymmer allt det kan; en borr vars behållare är fulla; en [[AirRegenerator|luftåtervinnare]] vars rum är fullt av luft; ett [[ShoreSocket|landuttag]] vars skepp inte tar emot mer. |
| Översvämmad | En borr som nått vatten, lava eller ett block under vatten. |
| Okrossbart block | En borr som nått ett block inget bryter. |
| Träffade en behållare | En borr som nått ett block som rymmer något. |
| Skärmad | En borr som nått en plats ingen explosion får bryta. |
| Nådde botten | En borr vid världens botten. |
| Laddar | Ett batteri som tar emot energi. |
| Laddar ur | Ett batteri som ger energi. |
| Öppen | En öppen brytare. |
| Inte ansluten | Den rör inte vid något annat elektriskt block. |
| Nätet är för stort | Dess nät är över gränsen: ingenting flödar. |
| Inte på fordon | Ett vindkraftverk, ett vattenhjul, en åskledare, en borr, en teslaspole, en induktionsugn, en luftåtervinnare eller ett landuttag på ett fordon: den behöver världen omkring sig, och gör ingenting där. |
| Förbjuden av en regel | En borr i en värld där regeln *drilling* är av. |
| Inte tätad | En [[AirRegenerator|luftåtervinnare]] som inte blåser in i något tätat rum: inmurad, i det fria, eller i ett rum med ett hål. Den begär ingen ström. |
| Bara på fordon | En [[ShipPlug|skeppskontakt]], en [[ElectricMotor|elmotor]] eller en [[IonThruster|jonmotor]] i världen: den fungerar bara på ett fordon, och gör ingenting här. |
| Urkopplad | En [[ShipPlug|skeppskontakt]] vars framsida inte vilar mot något [[ShoreSocket|landuttag]], eller ett uttag som ingen kontakt vilar mot. En kontakt är inkopplad bara medan dess fordon vilar: ankrat, eller nästan stilla. |

## Bra att veta

- Bara blocken i laddade chunkar deltar: ett nät som sträcker sig in i en chunk som inte är laddad går utan det som står där.
- Rinnande vatten och lava spolar aldrig bort ett elektriskt block eller en borrs rör: de stannar mot dem som mot en vägg.

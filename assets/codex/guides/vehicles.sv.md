# Fordon

Båtar, bilar, flygplan och luftskepp byggs block för block och rörs sedan av fysiken: ett fordon flyter på vattnet som skrovet tränger undan, rullar på sina hjul, flyger på sina vingar. Vilket block som helst kan ingå i ett; några delar får det att röra sig.

## Bygga ett

1. Placera en [[VehicleCore|fordonskärna]] där du vill börja: den lämnar världens rutnät och blir ett fordon på ett block, ankrat, så att det inte faller medan du bygger.
2. Placera block mot den, och mot blocken som placerats på den: de är fordonets, inte världens. Bryt dem som vilka block som helst.
3. Sätt en styrplats där föraren sitter: den vetter mot fordonets framåt.
4. Använd kärnan (höger knapp) med tom hand, eller ett verktyg, för att lyfta ankaret: fordonet faller, flyter eller rullar. Använd den igen för att fälla ankaret där det är. Du hör kedjan, och en rad ovanför snabbraden säger vilket det är. Med ett block i handen placerar höger knapp det mot kärnan, som mot vilket block som helst.

Alla delar tillverkas: föremålsbläddraren visar hur. I kreativt läge ställer */vehicle spawn* fram ett färdigt fordon framför dig: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* eller *airship*. */vehicle save <name>* sparar fordonet närmast dig som en ritning, som */vehicle spawn <name>* ställer fram igen.

## Delarna

| Del | Vad den gör |
|---|---|
| Styrplats | Förarens plats; fordonets framåt är dit den vetter |
| Motor | Ger kraft till propellrarna och hjulen; fler motorer, mer kraft. Bränner bränsle |
| Propeller | Driver på åt det håll den vetter, i luften och fyra gånger hårdare i vatten; kräver en motor |
| Hjul | Rullar på marken, med axeln åt det håll det vetter; de framför mitten styr. Sätt dem i det nedersta lagrets hörn: de håller skrovet en bit ovanför marken |
| Vinge | En platt skiva som lyfter och stadgar när luft eller vatten strömmar över den |
| Klaff | En vinge som föraren vrider: höjdroder, skevroder eller sidoroder beroende på var den sitter |
| Ballong | Lyfter i luften, och håller fordonets höjd |
| Styrraket | Driver på hårt åt det håll den vetter, utan motor; bränner bränsle dubbelt så fort |
| Gyroskop | Håller fordonet upprätt och vrider det kring sitt upp |

Medan du håller en del visar fordonet närmast dig hur det kommer att röra sig: dess tyngdpunkt (guld), dess framåt (vitt), hållet som varje propeller (grönt) och styrraket (orange) driver på åt, varje vinges lyft (blått) och varje hjul.

## Bränsle

Motorer och styrraketer bränner det en ugn eldar: [[Coal|kol]], [[Charcoal|träkol]], plankor, pinnar, en hink lava. Använd ett bränsle på en motor eller en styrraket (höger knapp) för att hälla ett i fordonets tank, som rymmer tjugo kol; smyg för att i stället placera ett block mot den. En motor på full kraft bränner ett kol på 80 sekunder, som en ugn; på tomgång eller ankrat bränner ett fordon ingenting. När bränslet är slut stannar dess motorer och styrraketer; ballonger, vingar och gyroskop behöver inget. Ett fordon som ställts fram med */vehicle spawn* kommer med full tank, och ett som körs i kreativt läge bränner ingenting.

## Flyta

Varje block väger så mycket som sitt material: plankor flyter, sten och järn sjunker. Luft som skrovet stänger in räknas också: ett lastrum med väggar på alla sidor och öppet bara uppåt får ett tungt skrov att flyta, tills ett hål i golvet eller väggarna släpper in vattnet.

## Båtar

En båt kan byggas av skrovmoduler, var och en en hel bit skrov som är 3, 5 eller 7 block bred: en för, sektioner så länge du vill, en akter. Sätt den första mot sidan av ett [[AnchorWinch|ankarspel]], båtens kärna (använt tomhänt fäller eller lyfter det ankaret, som en fordonskärna gör), och de följande mot den före. På däcket sätter du ett [[HelmSeat|styrsäte]], en [[ShipWheel|skeppsratt]] eller en [[Wheelhouse|styrhytt]], alla vända framåt, ett [[Cabin|däckshus]] och [[Lifeboat|livbåtar]].

- En [[OutboardMotor|utombordsmotor]], på akterspegeln, är motor och propeller i ett: den bränner bränsle och vrids när du styr.
- En [[ShipScrew|propeller med roder]], under aktern, ger mer kraft än en vanlig propeller men kräver motorer; dess roder vrider båten bara medan den rör sig. En [[ShipFunnel|skorsten]] är en motor värd tre.
- En [[SailMast|mast med storsegel]] behöver inget bränsle: framåt sätter seglet, och havsvinden driver båten, bäst med vinden från sidan, lite mindre när den länsar, och inte alls rakt mot vinden. Vinden vrider sig långsamt runt under några dagar.
- Ett [[Foresail|bogspröt med försegel]] i fören, en fock och ett stagsegel, låter alla segel ombord gå högre mot vinden: en båt med ett sådant kommer högre innan den hamnar i vindögat, och går bättre bidevind.
- Vinden friskar i när det regnar, och blåser som hårdast i åskväder. Seglen tar ett rev, sedan ett andra, när den ökar: de sänks lite och driver mindre, så att en båt i storm seglar ungefär lika hårt som i god bris, och håller sig på rätt köl.
- Vid rodret på en båt med segel visar vindrosen i hörnet varifrån vinden kommer i förhållande till fören, hur hårt den blåser, seglingskursen (länsar, slör, halvvind, kryss bidevind, bidevind, i vindögat), hur mycket seglen drar där, och reven som tagits. Vimpeln i masttoppen fladdrar med vinden, och vinden strimmar vattnet runt dig, mer ju hårdare den blåser.

Ett färgämne använt på ett skrov, en styrhytt, ett däckshus, en skorsten eller en livbåt målar det, ett färgämne per modul: blå färgämnen ger marinblått, vitt och ljusgrått ger vitt, rött, orange, rosa och magenta ger rött, grönt och limegrönt ger grönt, svart och grått ger svart, och brunt eller gult ger tillbaka fernissat trä. Skrov tar färgen på sidorna ovanför vattnet, med en vattenlinjerand som sticker ut mot den; hus på väggarna, med lister som passar. Bottenfärgen, däcken och mässingen förblir som de är.

Under däck kan en båt ha rum. De 5 och 7 block breda skroven har ihåliga delar: [[HollowHull|lastrumssektioner]], ett [[HullBulkhead|skott]] som stänger varje ände av ett lastrum, och en [[HullCompanion|kajuttrappa]], vars öppna lucka och stege tar dig ner och upp igen. Lastrummet är 2 block högt: gå i det, bygg i det, inred det med kojer, kistor eller ett maskinrum. Luften som stängs in får båten att flyta lika högt som ett helt skrov, och den tyngda kölen under håller båten upprätt. Inget vatten kommer in genom luckan, men ett hål under vattenlinjen översvämmar lastrummet.

Ute på öppet hav går en dyning under båtarna: de häver sig, stampar och rullar med den, en liten båt mer än ett stort skepp, och ännu mer i regn och storm; dammar och smala vikar förblir lugna. En båt på väg kastar skum från fören och lämnar ett kölvatten av skum som tonar bort bakom den. Du hör vattnet slå mot skrovet, och ett träskrov knaka när det gungar.

Stora skepp byggs av de 9 block breda skroven: en [[GreatBow|stor för]], [[GreatHull|stora skrovsektioner]] och en [[GreatStern|stor akter]], och under däck [[GreatHollowHull|stora lastrumssektioner]], ett [[GreatBulkhead|stort skott]] och en [[GreatCompanion|stor kajuttrappa]], vars lastrum är 3 block högt. På deras däck:

- Ett [[PassengerDeck|passagerardäck]], sju block brett och fem långt, staplas på taket av det under: två eller tre blir en oceanångares däck. En [[ShipBridge|kommandobrygga]] överst är styrplatsen, med vingar ut till skeppets sidor.
- En [[DeckCrane|däckskran]]: använd den tomhänt så lyfter den det som närmaste behållare i land rymmer (en kista på kajen, inom 10 block i sidled och 9 neråt) till närmaste behållare ombord, så mycket som får plats; smyg och använd den för att föra lasten tillbaka i land. Dess arm svänger ut, kroken går ner efter lasten och för över den; den är upptagen några sekunder.
- En [[SternRamp|akterramp]] står i aktern som en dörr. Använd den för att sänka den: dess ände kommer ner på kajen eller stranden bakom, eller hänger över vattnet. Kör upp en bil på den och stanna på däcket, så åker bilen med skeppet, vart det än seglar, tills du kör av den. Använd rampen igen för att höja den, om inget står i vägen.

*ferry* och *liner* är byggda så: */vehicle spawn ferry*, */vehicle spawn liner*.

## Under havet

En ubåt byggs av tryckskrov, 5 breda och 5 djupa: en [[PressureBow|ubåtsför]], sektioner av [[PressureHull|tryckskrov]], en [[PressureStern|ubåtsakter med propeller]] som avslutar raden, och mellan dem [[BallastTank|ballasttankar]]. Varje sektion har ett rum 3 brett och 2 högt över ett golv av batterier; sektioner ände mot ände delar det, och en tank, fören eller aktern stänger det. [[PortholeHull|Ventiler]] låter dig se ut i havet, ett [[ConningTower|ubåtstorn]] bär luckan, och ett [[HelmSeat|styrsäte]] på rummets golv är styrplatsen. Dess ankarspel, kärnan, sitter på däck.

- **Dyka.** Vid rodret fyller Smyg ballasttankarna: båten blir tyngre och sjunker. Hoppa blåser dem, och den stiger. Släpp båda under ytan så håller den sitt djup: dess tankar tar in eller släpper ut det den behöver, och dess djuproder håller den på höjden där du släppte. Vid ytan förblir tankarna som de är.
- **Luckan.** Använd ubåtstornet för att öppna eller stänga dess lucka, akter om tornet, över en stege ner i rummet. Den öppnas inte under vattnet, och tankarna fylls inte medan den är öppen: stäng den innan du dyker.
- **Andas.** Luften i det stängda rummet stannar där: besättningen andas på alla djup, och ser havet genom ventilerna.
- **Propellern.** Akterns elmotor är värd tre motorer och bränner båtens bränsle; rodret styr.
- **Mätaren.** Vid rodret visar raden ovanför snabbraden djupet under ytan och hur fulla tankarna är.
- En [[Searchlight|strålkastare]] på däck kastar en stark ljuskägla framåt medan båten är på väg, under vattnet när som helst och över det på natten. Använd den för att släcka eller tända den.

En [[DivingBell|dykarklocka]] hänger från en dävert på en båts akterspegel. Använd den för att sänka klockan i sin kabel till ett block över botten, högst 24 block ner, och igen för att hissa upp den. Klockan behåller sin luft på alla djup: simma upp i den för att andas, eller klättra ner för dess kabel.

*submarine* och *tender*, som bär en dykarklocka, är byggda så: */vehicle spawn submarine*, */vehicle spawn tender*. På utställningsområdet flyter de över en grop som är tillräckligt djup att dyka i.

## Hamnen

En hamn byggs av [[QuayStone|kajsten]], kantad med [[QuayEdge|kajkant]] längs vattnet, med [[Bollard|pollare]] på att förtöja vid.

- **Förtöja.** Använd en [[MooringLine|förtöjningslina]] på en båt, där du vill ha den fast, sedan på en pollare eller en [[MooringBuoy|förtöjningsboj]] inom 24 block: ett rep förenar dem. Det hänger slakt medan båten ligger stilla, och håller den, spänt, mot vinden, dyningen och dess egna motorer. Använd linan igen på båten, eller tom hand på pollaren, för att kasta loss och ta tillbaka den. En båt tar upp till åtta linor. Förstör pollaren eller bojen, så lossnar dess linor och faller där.
- **Bojar** sätts i vattnet: deras flöte rider på dyningen ovanför dem.
- En [[LighthouseLantern|fyrlykta]] lyser hela tiden, och på natten sveper den en stråle runt över havet.
- En [[Slipway|slip]] är en smord bana av timmer: en båt på den glider längs den, åt det håll den lades, bort från den som lade den, och ut över änden i vattnet.
- En [[ShipGantry|skeppsportal]] vid början av en slip, bredvid dess första block eller ett block ovanför, bygger bara båtar, på slipen, av det du bär och kistorna bredvid (i kreativt läge gratis), och låter dem sedan glida ner i vattnet.

Fordonens utställningsområde har en hamn längs sin bassäng: en kaj med förtöjda båtar, en boj, en fyr i änden och en slip med sin portal.

## Havets yrken

Havet ger också ett levebröd:

- En [[TrawlWinch|trålgalge]] i aktern, vänd framåt: använd den tomhänt för att lägga ut nätet, och igen för att hala in det. Medan nätet släpar akterut och båten gör fart på öppet hav, över minst 6 block vatten, går havsfisk (torsk, makrill) in i kistorna och lastrummen ombord: mer ju snabbare den drar och ju djupare vattnet är. Den tar ingenting stillaliggande, i dammar och floder, eller över grund. *trawler* har en.
- En [[CrabPot|krabbtina]] använd på vattnet sjunker till botten, och en boj märker ut den. Under minst 3 block vatten fylls den långsamt med krabbor och humrar; använd bojen för att hala in den, så ligger tinan kvar, betad på nytt. Havsfisk, krabbor och humrar tillagas i en ugn.
- Ett [[TradePost|hamnkontor]] är en kista som delar ut leveranskontrakt: varje dag fylls den med [[CargoCrate|fraktlådor]] på väg till andra kontor minst 256 block bort, desamma för alla. Lägg dem i kontoret de ska till (lådans beskrivning säger var): det betalar i mynt, mer ju längre bort. En rutt kräver två kontor, placerade av spelare.
- En [[Lifeboat|livbåt]] använd tomhänt sänks ner bredvid sitt skepp och blir en egen båt, med utombordare och en plats: kör den i land eller till ett annat skepp, ta den tillbaka längs sidan, och använd dess tomma klossar för att hissa ombord den igen.

## Köra

Sätt dig vid styrplatsen med höger knapp, och lämna den med **Lämna rodret** (F).

| Tangent | Vid rodret |
|---|---|
| Gå framåt, Gå bakåt | Gas, framåt eller back (långsammare) |
| Gå åt vänster, Gå åt höger | Styr |
| Hoppa | Uppåt: stig på ballonger, dra upp på vingar; i en bil, som inte har något att stiga med, bromsen |
| Smyg / flyg ner | Sjunk, dyk |

Medan du kör visar en rad ovanför snabbraden farten, höjden och bränslet som är kvar. I tredje person följer kameran hela fordonet.

En bil vars hjul inte bär den, två på ena sidan eller ett i varje ände, vilar på sitt skrov: skrovet släpar i marken och bilen rör sig knappt. Raden ovanför snabbraden säger det; sätt hjul i dess fyra hörn.

En plan vinge lyfter som om den lutade lite uppåt: ett flygplan byggt platt lyfter när det går tillräckligt fort. Dra upp för att stiga tidigare.

## Ombord

Gå på ett däck i rörelse som på marken: du följer med det, det vrider sig under dig och din vy vrids med det. Går du över kanten, eller låter det luta för mycket, är du i världen igen, med farten det hade.

## Krascher

Ju hårdare ett fordon slår i, desto mer av det går sönder, från där det slog i och inåt:

- **En landning eller en stöt** bryter ingenting.
- **En hård stöt** sätter moduler ur funktion: en [[IronIngot|järntacka]] lagar var och en.
- **En ännu hårdare** sliter loss delar, de mjukare först: glas och ull före trä, trä före järn. De ligger där de faller: plocka isär dem som vilket fordon som helst, även det deras kistor rymmer.
- **I full fart** spricker moduler till [[HullPlate|skrovplåtar]], av vilka fyra smälts tillbaka till en järntacka, och en tank som fortfarande har ergol exploderar.

De ombord skadas också, och överlever inte den hårdaste kraschen. Landningsben tar upp en del av stöten. Två fordon som möts delar på den, och det lättare drabbas värst. Vid rodret på ett skepp säger ett larm när du ska bromsa. Ett fordon som delas i två fortsätter som två fordon, vart och ett med farten det hade.

Ett fordon knuffar undan den som står i vägen; snabbare än 6 block i sekunden skadar det dem också, mer ju fortare det går.

## Bra att veta

- Ett fordon stannar där världen inte är laddad runt det, och väntar.
- Ett fordon i världen sparas med den, på sin plats.

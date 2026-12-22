# Kontroller

rustcraft spelas med tangentbord och mus. Alla tangenter nedan är standard: alla utom Esc kan ändras i inställningarna, och varje handling kan ha två tangenter.

## Mus

| Knapp | Vad den gör |
|---|---|
| Vänster knapp | Bryt blocket du siktar på (håll in), eller slå en varelse. Hålls den inne svingar den igen så snart vapnet har laddat om. |
| Höger knapp | Använd: placera ett block, öppna en kista, en ugn eller en [[CraftingTable|arbetsbänk]], ät, prata med en bybo, spänn en [[Bow|pilbåge]], höj en [[Shield|sköld]], häng från en linbana, kliv upp på en häst, i en båt eller på en tämjd wyvern, mata en wyvern, sitt på en stol. |
| Vänster Shift + höger knapp | Placera ett block mot en kista, en ugn eller ett annat block du kunde ha öppnat, i stället för att öppna det. På din egen [[mob:Donkey|åsna]] eller [[mob:Mule|mula]] öppnar det kistan på ryggen. |
| Hjul | Välj nästa eller föregående plats i snabbraden. Det går runt från den sista platsen till den första. |

## Tangenter

### Rörelse

| Handling | Standardtangent |
|---|---|
| Gå framåt | W eller Pil upp |
| Gå bakåt | S eller Pil ned |
| Gå åt vänster | A eller Pil vänster |
| Gå åt höger | D eller Pil höger |
| Hoppa | Mellanslag |
| Springa | Vänster Ctrl |
| Glid / rulla | Z |
| Växla flygning | F, eller hoppa två gånger |
| Flyg upp | Mellanslag |
| Smyg / flyg ner | Vänster Shift |
| Använd tillbehör | V |
| Lämna rodret | F |
| Trollformelhjul | R |

### Gränssnitt

| Handling | Standardtangent |
|---|---|
| Paus | Esc |
| Förråd | E |
| Släpp föremål | Q |
| Byt hand | X |
| Chatt | T |
| FPS-räknare | F8 |
| Karta | M |
| Zooma in kartan | = |
| Zooma ut kartan | - |

### Vy

| Handling | Standardtangent |
|---|---|
| Kameravy | F5 |
| Zoom | C |
| Sänk renderingsavstånd | O |
| Höj renderingsavstånd | P |

### Felsökning

| Handling | Standardtangent |
|---|---|
| Felsökningsvy | F3 |
| Chunkgränser | F4 |
| Blockets trådram | F6 |
| Raycast-felsökning | F7 |
| Ladda om chunkar | F10 |

### Vad några av dem gör

- **Springa**: tryck på den medan du går framåt, eller tryck snabbt två gånger på framåttangenten; du springer så länge du fortsätter framåt. Du kan inte springa med 6 mat eller mindre.
- **Hoppa** (Mellanslag) fungerar fortfarande en tiondels sekund efter att du gått över en kant, och ett hopp tryckt strax innan du landar utförs så fort du rör marken. Bär du [[CramponSoles|broddsulorna]] och trycker i luften mot en vägg **sparkar** det dig upp och bort från den, två gånger innan du rör marken igen. Bär du [[GripGloves|greppvantarna]] och springer eller hoppar in i en kant ett eller två block hög med plats ovanpå **klättrar** du upp på den av dig själv, och behåller en del av din fart. Bär du [[Elytra|vingarna]] på ryggen öppnar ett tryck under ett fall dem, och ett tryck under glidflygningen **flaxar** med dem, uppåt och framåt, tre gånger innan du landar eller rider på en termik (se [[Elytra]]). [[StormWings|Stormvingarna]] flaxar likadant; [[VeilWings|slöjvingarna]] flaxar inte: håll in Hoppa medan du glidflyger med dem för att **sväva**, tre sekunder innan du landar.
- **Smyg** (Vänster Shift): du går långsamt och kan inte falla över en kant, inte ens om du trycker medan du springer. Samma tangent simmar neråt i vatten, flyger neråt i kreativt läge, tar dig av en häst eller ur en båt, och får dig att resa dig från en stol. Vid rodret på ett [[guide:vehicles|fordon]] eller ett skepp tar den dig neråt, och **Lämna rodret** (F) tar dig därifrån. När du glidflyger på [[StormWings|stormvingarna]] med full laddning **rusar** den rakt dit du tittar.
- **Glid / rulla** (Z): bär du [[KneePads|knäskydden]] och trycker precis när du landar från ett fall som skadar **rullar** den dig framåt: fallet skadar hälften så mycket, och du springer vidare snabbare än vanligt. Bär du [[SlideGreaves|glidbenskenorna]] och trycker medan du springer **glider** du: lågt, och du behåller din fart i ungefär en sekund, längre i en nerförsbacke, tills du släpper, smyger eller saktar in till gång; till skillnad från att smyga kan en glidning ta dig över en kant. Hoppa ur en glidning för ett **långt hopp**, en tiondel snabbare. På marken med ett närstridsvapen i handen och ingen glidning att börja gör den ett **undansteg**: ett snabbt steg åt sidan, se [[guide:combat|strid]].
- **Använd tillbehör** (V) använder det du bär på den aktiva tillbehörsplatsen i förrådet, som visas bredvid snabbraden med sin tangent: en änterhake eller en runa. En änterhake, en runa eller isyxorna i handen gör ingenting; höger knapp sätter dem på deras plats, om den platsen är ledig.
- **Kedjeänterhake**: bär du en [[ChainGrapple|kedjeänterhake]] på den aktiva platsen kastar Använd tillbehör dess krok dit du tittar; den fastnar i det första fasta blocket inom 18 block (eller, om din blick inte träffar något, i den närmaste punkten strax bredvid), och en markering med avståndet sitter på punkten den skulle fastna i. Kroken håller av sig själv, och du svingar under den. Håll in tangenten så drar kedjan dig in; släpp tangenten så håller kedjan dig där du är. Gå framåt, åt vänster och åt höger knuffar svingen ditåt de leder, Gå bakåt dämpar den, Smyg släpper ut kedja. Hoppa släpper taget, med ett litet skutt, och du flyger vidare med svingens fart, och kan öppna dina vingar därifrån. [[LightTether|Ljuslinan]], dess senare version, följer samma regler och når 28 block.
- **Runor**: bär du en eterruna på den aktiva platsen kastar Använd tillbehör den, och dess plats bredvid snabbraden visar när den vilar: [[EtherStepRune]] flyttar dig 5 block dit du tittar, [[RisingColumnRune]] reser en pelare av ljus som lyfter dig, [[EtherBridgeRune]] lägger plattor av ljus under dina fötter över tomheten. Se [[guide:runes|runorna]].
- **Isyxor**: bär du [[IceAxe|isyxorna]] på en passiv tillbehörsplats, håll in Hoppa i luften och tryck dig mot vilken vägg som helst, så hugger du in i den och klättrar: Gå framåt klättrar, Gå bakåt går neråt, Gå åt vänster och åt höger går längs den, Smyg (eller ingen tangent) hänger stilla, och Hoppa sparkar dig bort från den. Klättringen tar av din uthållighet, mätaren ovanför snabbradens högra del, som bara marken ger tillbaka; tar den slut glider du neråt och släpper sedan. Se [[guide:ice-axes|isyxorna]].
- **Wyverner**: i Avgrunden, mata en wyvern med tre lyktfrukter så är den din; höger knapp tar dig sedan upp på den. Gå framåt flyger den dit du tittar, uppåt eller neråt, Hoppa slår med dess vingar, Smyg flyger den neråt, och tar dig av på marken. Se [[guide:wyverns|wyvernerna]].
- **Linbana**: en [[ZiplineCable|linbanekabel]] använd på en [[ZiplinePost|linbanestolpe]], sedan på en annan stolpe upp till 48 block bort och inom synhåll från dess topp, spänner en kabel mellan dem. Under en kabel hänger höger knapp dig i den: du glider av din egen tyngd, snabbare nerför, långsammare uppför, tills du stannar och glider tillbaka; en plan kabel håller dig stilla. Gå framåt och bakåt drar dig längs den för hand, åt det håll du tittar. Hoppa eller Smyg släpper taget med glidningens fart, in i en glidflygning eller en sving. Du stannar vid stolparna, och släpper när en stolpe bryts.
- **Studssvamp**: landa på den röda hatten på en av djungelns jättesvampar, en [[BounceMushroomCap|studssvamphatt]], så kastar den dig ungefär 14 block upp, högre ju högre du föll ifrån, och du behåller din fart i sidled; fallet skadar aldrig. Ett hopp på en hatt studsar också, och det gör även den som glidflyger. Håll in Smyg när du landar för att stanna på den.
- **Vindfloder**: högt på himlen, runt molnen, flyter långa rör av vind över världen, ritade som strimmor som rusar längs dem. Glidflyg in i en så bär den dig med ungefär 18 block i sekunden, bär upp din vikt och håller dig mot dess mitt; du hör dånet medan du är inne i den. De är likadana i alla världar med samma frö, och det finns inga i det officiella nätverkets kartor.
- **Rörelsemängd**: fart du får av en glidflygning, en portal, en träff, en rullning eller en sving behålls i luften och när du landar. Marken bromsar ner den till vanlig springfart inom ungefär en sekund, snabbare om du går emot den; i gångfart glider ingenting.
- Servrar och det officiella nätverkets spel kan stänga av rörelser: se */gamerule* bland [[guide:commands|kommandona]].
- **Växla flygning** (F) fungerar bara i [[guide:game-modes|kreativt läge]]; två snabba tryck på Hoppa växlar den också, som i Minecraft. Mellanslag både hoppar och flyger upp: de två handlingarna delar tangent med avsikt.
- **Byt hand** (X) byter det du håller mot det i din andra hand, den vänstra: håll en fackla där medan du gräver, och högerklicka med hackan för att placera den. I det öppna förrådet byter X över en plats den platsen mot andra handen.
- **Släpp föremål** (Q) kastar ett föremål av det du håller; med Ctrl hela högen.
- **Kameravy** (F5) går från första person till tredje person bakom dig, sedan framför dig, och sedan tillbaka till första person.
- **Zoom** (C) zoomar in medan du håller den inne.
- **Chatt** (T) är också där kommandon skrivs, efter ett /. Medan du skriver ett tar Tab förslaget som visas, och Pil upp och Pil ned väljer ett annat. Se [[guide:commands|Kommandon]].
- **Paus** (Esc) öppnar spelmenyn: inställningar, dina framsteg och prestationer, spara och lämna.

## Snabbraden

Snabbraden är raden med 9 platser längst ner på skärmen. Det den valda platsen rymmer är det du använder. Siffertangenterna 1 till 9 väljer en plats, och mushjulet stegar genom dem. Föremålets namn visas ovanför snabbraden en stund när du byter plats. Siffertangenterna är fasta: de kan inte bytas.

Ditt förråd har 36 platser totalt: de 9 i snabbraden och 27 till ovanför dem.

## I förrådet

| Gest | Vad den gör |
|---|---|
| Vänsterklick | Ta upp eller lägg ner en hel hög. |
| Högerklick | Ta upp en halv hög (avrundat uppåt), eller lägg ner ett föremål av högen du håller. |
| Dra en hög du håller över platser | Med vänster knapp fördelas den jämnt; med höger läggs ett föremål på varje plats. |
| Dubbelklick | Samla alla högar av det föremålet på markören. Med Shift flyttas alla. |
| Shift + klick | Flytta högen till den andra delen av förrådet, eller till rustningsplatsen den passar på. På ett tillverkningsresultat tillverkas så många du kan. |
| 1-9 över en plats | Byt den mot den platsen i snabbraden. Över ett tillverkningsresultat hamnar det på den platsen. |
| Q över en plats | Kasta ut ett föremål; Ctrl + Q hela högen. |
| Klicka utanför panelen med en hög i handen | Med vänster knapp kastas högen ut; med höger ett föremål. |

**Förrådsjusteringar**, på som standard, lägger till två gester: Shift + dra flyttar varje hög du sveper över, och att vrida på hjulet över en hög flyttar dess föremål ett i taget. De kan stängas av på fliken Kontroller.

Föremålsbläddraren bredvid förrådet har egna tangenter, över ett föremål: R visar dess recept, U dess användningar, A bokmärker det, och Ctrl + klick fyller tillverkningsrutnätet med dess recept. I ett smalt fönster är bläddraren en låda som B öppnar och stänger.

## Föremålsbläddraren

| Tangent | Vad den gör |
|---|---|
| / eller Ctrl + F, med förrådet öppet | Sök bland föremålen. Pil ned går till första träffen, Enter agerar på den (Shift + Enter: som ett Shift + klick), Esc rensar eller lämnar sökningen. |
| R, U över vilken föremålsplats som helst | Dess recept, dess användningar. I bläddraren i överlevnad visar vänsterklick recepten, högerklick användningarna. Esc går tillbaka. |
| A över vilken föremålsplats som helst | Bokmärk föremålet, eller ta bort det. |
| + Fyll rutnätet | Fyll tillverkningsrutnätet med receptet som visas (Shift: så många gånger som möjligt), eller lägg ut spöket av ett recept du saknar ingredienser till. |
| B | Öppna eller stäng bläddrarens låda, i ett litet fönster. |

I kreativt läge tar ett vänsterklick på ett föremål en hög, ett högerklick ett till, Shift + klick lägger en hög i förrådet, och ett vänsterklick på listan eller papperskorgen förstör högen du håller.

## Utan mus i förrådet

Pilarna flyttar mellan platserna, Enter tar eller lägger en hög, Mellanslag tar hälften eller lägger ett, och Shift + Enter flyttar högen mellan packningen och snabbraden.

## Chatt, journal och karta

| Tangent | Vad den gör |
|---|---|
| T | Öppna chatten. / öppnar den med snedstrecket skrivet. |
| Enter, Esc | Skicka, stäng. |
| Pil upp, Pil ned i chatten | Hämta tillbaka meddelanden du skickat. |
| Page Up, Page Down, hjulet | Rulla chatten. |
| F1 | Öppna eller stäng journalen: dina framsteg, Codex, kartan och världens regler. |
| M | Öppna eller stäng världskartan, en flik i journalen. = och -, eller hjulet, zoomar; dra för att flytta den; Mellanslag centrerar den på dig. |

Minikartan visas eller döljs i Inställningar > Gränssnitt.

## På en pekskärm

Pekkontrollerna visas vid första beröringen, och försvinner vid första tangenten eller musknappen. Inställningar > Kontroller visar då deras inställningar i stället för tangenterna.

| Handling | Fingrar |
|---|---|
| Gå | Vänster tumme, var som helst till vänster: ju längre den förs, desto snabbare. |
| Springa | För den förbi ringen; dra tillbaka för att gå. |
| Kliva upp på ett block | Gå in i det (Inställningar > Kontroller > Klättra på block), eller Hoppa. |
| Titta | Dra till höger, eller från Bryt, Använd och Hoppa medan de hålls inne. |
| Bryta, slå | Håll in Bryt (Slå med ett vapen), eller håll ett finger stilla på världen. |
| Använda, placera, prata | Använd (knappen säger vad den gör), eller ett tryck på världen. |
| Välja en plats | Tryck på den. |
| Släppa ett föremål, högen | Tryck på, eller håll in, Släpp, under Mer. |
| Zooma | Sära två fingrar till höger, eller Zoom under Mer. |
| Öppna kartan | Tryck på minikartan. |
| Flytta en hög till kistan, väskan eller snabbraden | Flytta, tryck sedan på högen. |
| Halv hög | Håll ett finger på den. |

Sikte är Hårkors som standard: varje tryck verkar på det som är mitt på skärmen. Med Finger bryter eller placerar ett tryck vid blocket under fingret, med ett verktyg, ett block eller en tom hand; ett vapen behåller hårkorset, och det gör även alla i spelen mot andra spelare.

## Byta en tangent

Öppna **Inställningar** från huvudmenyn eller från spelmenyn (Esc), och gå till fliken **Kontroller**. Handlingarna står i fyra grupper, Rörelse, Gränssnitt, Vy och Felsökning, var och en med en **Primär** och en **Sekundär** tangent.

1. Klicka på en tangentplats, eller markera den och tryck på Enter eller Mellanslag. Den visar ”Tryck på en tangent...”.
2. Tryck på den nya tangenten. Esc avbryter. Shift, Ctrl och Alt kan också användas.
3. För att tömma en plats högerklickar du på den, eller trycker på Delete eller Backsteg på den.

Ändringar sparas direkt. En tangent får vara knuten till två handlingar, men båda raderna visar den i rött med en varning, och det gör även en tangent som också väljer en plats i snabbraden. Sökfältet högst upp (Ctrl + F) hittar handlingar efter namn, grupp eller tangent. **Återställ till standard**, bredvid Tillbaka, ger alla handlingar deras standardtangenter igen när du har bekräftat.

Samma flik har reglaget **Muskänslighet** och omkopplaren **Förrådsjusteringar**. Musknapparna kan inte bytas.

## Se också

- [[guide:first-day|Din första dag]]
- [[guide:combat|Strid]]: slag, omladdning, kritiska träffar och sköldar.
- [[guide:commands|Kommandon]]

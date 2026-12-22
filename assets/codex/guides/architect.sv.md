# Arkitektläget

Arkitektläget formar världen i stora drag: ett golv, en vägg, en låda av sten, en kupol av glas, ett hål i en kulle, en byggnad som kopieras och läggs igen längre bort. Det är till för **operatörer** i **kreativt läge**: i enspelarläget är det du. Tryck på **Tab** för att slå på och av det; en panel uppe till vänster visar dess inställningar och tangenter.

Medan det är på ritar musknapparna i stället för att bryta och placera, och det når långt: ungefär 128 block.

## Rita en låda

- **Två högerklick** bygger. Det första klicket börjar på sidan du siktar på; flytta siktet så växer lådan över den sidans plan, i grönt; det andra klicket lägger den, med blocket i din hand.
- **Två vänsterklick** gröper ur, i rött: lådans block blir luft.
- **Alt och två klick** markerar, i blått, utan att ändra något.
- Mellan de två klicken gör **hjulet** lådan tjockare: uppåt höjer ett bygge eller fördjupar en urgröpning, nedåt går åt andra hållet. Med **Ctrl** flyttar det 8 block per steg.
- Den andra knappen släpper det du ritar.

Under hårkorset visas lådans storlek och antal block medan du ritar. En redigering rymmer högst 2 097 152 block: en större låda visas i rött och avvisas.

## Markeringen

Den senast ritade lådan är markeringen, med blå kontur. Sikta på en av dess sidor och vrid hjulet: sidan skjuts ut eller dras in, och ett kors markerar den. Sedan, med **Alt** och en bokstav:

- **Alt+F** fyller den med blocket i handen, **Alt+D** (eller **Delete**) rensar den.
- **Alt+R** ersätter, inom den, varje block likt det du siktar på med blocket i handen, eller med luft när handen är tom.
- **Alt+C** kopierar den, **Alt+X** klipper ut den, **Alt+V** klistrar in: kopian följer ditt sikte i orange, hjulet vrider den ett kvarts varv i taget, ett högerklick lägger den, så många gånger du vill, och ett vänsterklick avslutar.
- **Alt+E** staplar den: kopior av den radas upp åt det håll du tittar, hjulet räknar dem (upp till 64) och ett högerklick lägger dem. En längre mur, ett högre torn, en rad pelare.
- **Alt+Q** glömmer markeringen.

Bokstäverna är de som står på ditt tangentbord: på ett AZERTY-tangentbord är **Alt+Z** tangenten märkt Z.

## Former, fyllningar och masker

- **Alt+S** byter formen som ritas i lådan: en låda, en stående cylinder eller en sfär. Ritningen visar dess ringar.
- **Alt+H** byter fyllning: massiv, ihålig (ett skal ett block tjockt), väggar (inget golv och inget tak) eller kanter (en ram).
- **Alt+M** byter mask: över allt, bara i luften (det som står blir kvar), eller bara över block (luften förblir luft: en kulle klädd i en ny sten).
- **Alt+B** blandar alla block i din snabbrad, slumpvis, för en mark av sten och grus eller en mur av slitet tegel.
- **Alt+A** väljer om en inklistring också lägger sin luft och tömmer det den täcker (en exakt kopia, standard), eller lämnar det som finns där.

Att gröpa ur och rensa följer formen men tömmer alltid hela den.

## Ritningar

En ritning är ett bygge sparat i en egen fil, som du kan lägga i vilken annan värld som helst: en annan av dina världar, eller en server där du är operatör.

- Markera bygget (**Alt** och två klick), så öppnar **Alt+P** dina ritningar. Skriv ett namn och tryck på **Enter**: markeringen sparas som den är, med blocken vända som de står, luften inräknad. Urklippet ändras inte.
- I en annan värld, **Alt+P** och sedan **Placera** bredvid en ritning: den följer ditt sikte i orange som en inklistring gör, hjulet vrider den och ett högerklick lägger den, så många gånger du vill. **Alt+Z** ångrar det.
- En ritning är en fil i mappen *blueprints* i spelmappen, med sitt namn som filnamn: kopiera den för att dela den med en vän, som lägger den i sin. Den är också en sparad karta, som ett paket kan placera från sin mapp *maps*.
- Block som världen du lägger den i inte har (de från ett paket den saknar) lämnas tomma, och spelet nämner dem. Kistor läggs tomma, och inget annat än block sparas.

**Radera** frågar innan en ritning tas bort för gott.

## Ångra och göra om

**Alt+Z** ångrar din senaste redigering, **Alt+Y** gör om den. Servern sparar dina senaste 32 redigeringar medan du är kvar i världen; varje operatör ångrar bara sina egna. En stor redigering läggs under några sekunder: panelen visar hur långt den kommit, och dina nästa kommandon väntar på den.

## I chatten

- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape]* fyller lådan mellan två hörn: *~* står för din egen position, *~3* för tre block från den. *air* rensar den. Exempel: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- */undo* och */redo* ångrar och gör om, som **Alt+Z** och **Alt+Y**.

Se [[guide:commands|kommandon]] för de andra.

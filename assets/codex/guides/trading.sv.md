module: rustcraft:villages
# Bybor och byteshandel

Varje by har bybor med åtta yrken: bönder, smeder, kartografer, fiskare, herdar, bibliotekarier, helare och murare. De köper det du har gott om för [[Coin|mynt]], och säljer mat, verktyg, rustning, ull, böcker, drycker, sten, och vägen till närmaste fängelsehåla.

## Så handlar du

- Använd en bybo (högerklick) för att öppna dess erbjudanden.
- En handel tar det den kostar ur ditt förråd och ger dig varorna. Den nekas om du inte kan betala.
- Handelsfönstret stängs om du rör dig mer än **5 block** bort.
- Din första handel ger dig prestationen [[page:achievements|Ett rimligt pris]].

### Mynt

Mynt är de enda pengarna, och går inte att tillverka. Tjäna dem genom att sälja till bybor, eller hitta dem: skeppsvrakens kistor rymmer 2 till 9 hälften av gångerna, begravda skattkistor 8 till 24, och en skatt från fisket kan vara 4 mynt. Se [[guide:structures|byggnader]] och [[guide:fishing|fiske]].

### Lager och påfyllning

Varje erbjudande har ett lager: hur många gånger en bybo gör det på en dag. När det är slut får erbjudandet vänta. Alla bybor fyller på alla sina erbjudanden **vid soluppgången**. Lagret räknas per bybo, så två smeder säljer dubbelt så många svärd.

### Nivåer

En bybo får erfarenhet av varje handel, mer för erbjudandena på högre nivåer, och stiger från **Nybörjare** till Lärling, Gesäll, Expert och **Mästare**. Varje nivå låser upp den nivåns erbjudanden: handelsfönstret visar bybons nivå, dess erfarenhet, och erbjudandena som fortfarande är låsta. Erbjudandena nedan står i nivåernas ordning.

## Erbjudandena

{{table trading.offers | Du ger | Du får | Per dag | Vägen till närmaste fängelsehåla}}

### Vägen till en fängelsehåla

Kartografens sista erbjudande ger inget föremål: det berättar i chatten var närmaste fängelsehåla ligger, av vilken sort som helst (ruin, krypta eller helgedom), inom 2048 block. Svaret nämner sorten, avståndet, ett av åtta väderstreck, och för kryptor och helgedomar hur många block upp eller ner. Till exempel: *”Närmaste fängelsehåla är en krypta, 100 block åt norr, 40 block ner”*.

I en värld utan fängelsehålor blir svaret *”Ingen fängelsehåla är känd i den här världen”*. Läs mer om fängelsehålor under [[guide:structures|byggnader]].

## Bybor

- På dagen går en bybo omkring vid sitt hem och vilar mellan promenaderna. **På natten går den hem och stannar där.** Den går genom dörrar, och står stilla medan den handlar.
- Inget kan skada en bybo: slag, pilar och kastdrycker rör den inte. Fiender bryr sig inte om bybor och jagar bara spelare.

### Yrken och arbetsstationer

Varje litet eller stort bostadshus i en by får en bybo, född där inne, med sin arbetsstation. Yrkena går i tur och ordning efter hur husen byggs. Vart och ett har sin arbetsstation: bondens kompostlåda, smedens smedbänk, kartografens sjökortsbord, fiskarens fiskrökeri, herdens vävstol, bibliotekariens läspulpet, helarens läkebord och murarens stensåg. Andra hus, som smedjan, magasinet eller åkrarna, har ingen bybo.

### En by som växer

På dagen får två bybor nära varandra ett barn när en säng i deras by saknar en bybo som bor vid den, högst en gång varannan dag var. Barnet föds fullvuxet, bredvid den lediga sängen, och tar yrket från en arbetsstation i byn som saknar en bybo, annars en förälders. Bygg sängar och arbetsstationer i en by, så växer den.

## Beställningstavlan

Vid varje bys brunn står en beställningstavla. Använd den (högerklick) för att läsa de tre order den har idag, lämna in dem du uppfyllt, och se ditt rykte. Ta en order med **/orders take <number>** vid tavlan; **/orders** listar dina och **/orders drop <number>** släpper en. Du kan ha högst tre.

- **Leverera**: ta varorna till tavlan, som tar emot dem.
- **Besegra**: besegra varelser av en sort efter att ordern tagits.
- **Utforska**: bege dig till en plats, och kom sedan tillbaka. Chatten säger när du är framme.

En order betalar mynt och **rykte**. Med 15 i rykte, och sedan 40, har tavlorna större order, som är bättre betalda.

# Hälsa och hunger

I överlevnad har du **10 hjärtan** (20 poäng hälsa) och **10 kycklingklubbor** mat (20 poäng). Mat är det som ger hälsan tillbaka, och allt du gör förbrukar den långsamt. I kreativt läge tar du ingen skada och blir aldrig hungrig.

## Hälsa

Hälsan kommer tillbaka av sig själv, **1 poäng var 4:e sekund**, men bara medan din mat är **18 eller mer** (9 fulla kycklingklubbor). Varje poäng som läks så kostar 6 utmattning, så läkning är det som tömmer en full matmätare snabbast. Under 18 mat läker inget dig utom drycker och mateffekter.

- En [[HealingPotion]] ger 4 poäng på en gång per nivå; en [[RegenerationPotion]] läker över tid.
- [[FishChowder]] ger [[effect:Regeneration]] II i 10 s, [[GrilledGlowfin]] [[effect:Regeneration]] I i 8 s. Se [[page:effects|statuseffekter]].

### Oberörbarhet

Efter en träff ignorerar du de följande i **0,5 sekunder**. Tomheten under världen, svält och gift väntar inte: de skadar dig även då.

## Hunger

Hungern har två delar. **Mat** är raden av kycklingklubbor du ser. **Mättnad** är en dold reserv ovanpå den, som förbrukas först. Du börjar, och återuppstår, med full mat och 5 mättnad.

Dina ansträngningar läggs ihop som **utmattning**. Varje 4 utmattning tar 1 poäng mättnad, eller 1 poäng mat när mättnaden är slut.

| Vad du gör | Utmattning |
|---|---:|
| Springa på marken | 0,1 per block |
| Röra dig i vatten eller lava | 0,01 per block |
| Hoppa | 0,05 |
| Hoppa medan du springer | 0,2 |
| Bryta ett block | 0,005 |
| Ett slag som träffar en varelse | 0,1 |
| Ta skada | 0,1 per träff |
| Läka 1 poäng hälsa | 6 |

Att gå kostar inget, och inte att flyga heller. Att springa 40 block kostar en poäng mättnad eller mat.

### Springa och svälta

- Du behöver **7 mat eller mer** för att springa: vid 6 eller mindre (3 kycklingklubbor) går det inte.
- Med **ingen mat alls** svälter du: 1 skada var 4:e sekund. Svälten **kan döda dig**.

## Äta

Håll maten i handen och håll in användknappen (högerklick) i 1,6 sekunder: ett föremål per gång. Släpper du innan slutet äts inget.

- Du kan inte äta med full matmätare, om inte maten också ger en effekt.
- Maten går upp till 20. Mättnaden stiger, men aldrig över din mat: ät när mätaren är låg för att få behålla allt.
- Soppor och grytor som [[MushroomSoup|svampsoppa]] ger tillbaka sin [[Bowl|skål]].
- En [[MilkBucket|mjölkhink]] tar bort alla statuseffekter och ger tillbaka sin [[Bucket|hink]]. Den går inte att dricka när du inte har någon effekt.

Vad varje mat ger tillbaka står på [[page:food|matsidan]].

## Fall

Ett fall på 3 block eller mindre gör ingen skada. Utöver det tar du **1 poäng per block**, avrundat till närmaste block, så ett fall på 23 block dödar dig från full hälsa. Rustning mildrar inte en landning. I Passet skadar ett fall två och en halv gånger så mycket: 12 block dödar.

{{table health.falls | Fall (block) | Skada | Hjärtan | Alla 10}}

- Att landa i vatten, klättra på en [[Ladder|stege]] eller flyga nollställer fallet.
- Rider du på en [[mob:Horse|häst]] räknas 3 block bort från ditt fall.
- Djuren och de fientliga varelserna skadas av ett fall som du, utom [[mob:Cat|katten]] och [[mob:Chicken|hönan]]. Riddjuret du rider på tar samma skada som du.
- Bär du [[KneePads|knäskydden]] och trycker på Glid / rulla precis när du landar, strax före eller efter, **rullar** du framåt: blocken utöver de 3 säkra räknas till hälften, och rullningen gör en del av fallet till fart. Se [[guide:controls|Kontroller]].
- Ett dödligt fall inom 3 sekunder efter en varelses träff skylls på den varelsen: ”knuffade dig över en kant”.

## Luft och drunkning

Du kan hålla andan i **15 sekunder**, vilket visas som 10 bubblor på 1,5 s var. Luften tar bara slut medan dina *ögon* är i vatten eller lava, och kommer tillbaka på 2,5 s när du andas igen. Utan luft kvar tar du **2 skada varje sekund**.

En [[WaterBreathingPotion|vattenandningsdryck]] hindrar luften från att ta slut. Att smyga sänker dina ögon, så det kan hamna under en yta som du annars skulle andas ovanför.

## Eld, lava och magma

| Källa | Skada | Brinner efteråt |
|---|---|---|
| Att röra eld | 1 direkt, sedan 1 varje sekund medan du brinner | Minst 4 s |
| Lava | 4 direkt, sedan 4 var 0,5 s medan du är i den | Minst 15 s |
| [[Magma]] | Som att röra eld, medan du står på den utan att smyga | Minst 4 s |

- Lava saktar också ner dig till 30% av din fart.
- Att röra vatten släcker elden, och det gör även regn på huvudet under öppen himmel. Inget av det fungerar medan du fortfarande är i lavan.
- Rustning minskar faktiskt skada från eld och lava.
- En [[FireResistancePotion|eldmotståndsdryck]] gör dig immun mot eld, lava och magma.

## Tomheten under världen

Faller du under **Y -114**, 50 block under världens botten, dör du direkt i överlevnad, oavsett hälsa och rustning. I kreativt läge förs du bara tillbaka till världens startpunkt.

## Döden

Dödsskärmen säger vad som dödade dig:

| Orsak | Meddelande |
|---|---|
| Ett fall | Du slog i marken för hårt |
| Ett fall inom 3 s efter en varelses träff | En … knuffade dig över en kant |
| En varelse | En … fick dig |
| En pil | … sköt dig, eller En pil fick dig |
| Eld eller brand | Du gick upp i lågor |
| Lava | Du försökte simma i lava |
| Ingen luft | Du fick slut på luft |
| Ingen mat | Du svalt ihjäl |
| Tomheten under världen | Du föll ut ur världen |

Enbart gift dödar aldrig: det stannar vid 1 poäng hälsa.

### Vad du tappar

- Allt du bar: varje plats i förrådet, din rustning, tillverkningsrutnätet och högen på din markör. Det ligger där du dog i **5 minuter** och försvinner sedan.
- All din erfarenhet går förlorad. Ett klot värt **hälften av den**, högst 400 poäng, blir kvar där du dog.
- Platsen för din död markeras som en vägpunkt på din karta.
- I kreativt läge tappas inget.

## Återuppståndelsen och sovsäcken

Du kommer tillbaka med full hälsa, full mat, 5 mättnad och full luft, utan att brinna och utan statuseffekter.

Du återuppstår vid din [[Bedroll|sovsäck]] om du har använt en, annars vid världens startpunkt. En sovsäck är en säng som är två block lång, med kudden bort från dig. Använder du den, på dagen eller natten, blir den din återuppståndelsepunkt (”Återuppståndelsepunkt satt”). Har den gått sönder sedan dess hamnar du vid världens startpunkt, och får veta det.

På natten eller i ett åskväder lägger du dig också i sovsäcken när du använder den, om inte ett monster är nära eller en annan spelare sover i den, och skärmen tonar till svart när du somnar. Hoppa eller smyg för att gå upp före morgonen; blir du skadad vaknar du också. När alla levande spelare online sover går tiden till soluppgången, ovädret drar bort och alla går upp bredvid sin säng. En natt som sovits bort räknas inte till prestationen ”Kvar i gryningen”.

## Tips

- Håll maten på 18 eller mer före en strid, annars läker du inte mellan slagen.
- Stekt kött mättar mycket mer än rått kött: tillaga det i en [[page:smelting|ugn]].
- Häll vatten nerför ett högt stup, eller klättra ner för en stege, hellre än att hoppa. Se också [[guide:combat|strid]] för rustning och [[guide:depths|djupen]] för lavasjöarna.

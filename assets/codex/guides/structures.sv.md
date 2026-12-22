# Byggnader

Världen rymmer byar på ytan, tre sorters fängelsehålor från ytan ner till lavan, tre sällsynta stora byggnader, skeppsvrak på havsbotten med skatter begravda i närheten, och Glödmoderns lya. Deras kistor fylls när världen skapas.

## Så fungerar bytet

Varje kista och tunna har 27 platser. Varje rad i dess tabell slås för sig: först chansen, sedan ett antal mellan de två talen. En kista kan rymma många rader eller ingen. Vad en behållare rymmer bestäms av världens frö och dess plats.

## Byar

Det finns högst en by i varje område på 512 x 512 block, med 4 chanser på 5. En by behöver torr, ganska platt mark under höjd 76, en bra bit in i en biom som har en bystil, och långt från jätteträd i djungeln. Den når högst 64 block från sitt mitt.

### Stilar

{{table structures.styles | Stil | Biomer | Byggd av | Slätt | Väggar av ekplankor, stolpar av ekstock, halmtak; grusgator | Savann | Väggar av stampad jord, stolpar och golv av akacia, halmtak; grusgator | Öken | Väggar av stampad jord, golv av huggen sten, stolpar och tak av tegel; sandgator | Snöig | Granplankor och granstockar, grantak; grusgator}}

Djungler, berg, isspiror, hav och floder har inga byar.

### Hus

En brunn står på ett torg i mitten. Gator går ut från 2 till 4 av dess sidor och förgrenar sig upp till 5 gånger, med en lampa var 9:e block. Upp till 14 hus kantar dem:

| Hus | Hur vanligt | Högst per by |
|---|---:|---:|
| Litet hus | 40 | hur många som helst |
| Åker (brukad jord med råg) | 15 | 4 |
| Stort hus | 14 | hur många som helst |
| Magasin | 10 | 2 |
| Inhägnad | 9 | 2 |
| Smedja | 7 | 1 |

”Hur vanligt” är vikten som varje hus lottas med, av 95.

### Inhägnader

Varje inhägnad rymmer 2 till 4 djur, valda bland dem som hör till byns stil:

- Slätt: [[mob:Sheep]], [[mob:Pig]], [[mob:Chicken]], [[mob:Cow]]
- Savann: [[mob:Cow]], [[mob:Goat]], [[mob:Chicken]]
- Öken: [[mob:Goat]], [[mob:Chicken]]
- Snöig: [[mob:Sheep]], [[mob:Rabbit]]

### Bybor

Varje bostadshus, litet eller stort, har en bybo. Deras yrken följer ordningen husen byggdes i: [[mob:Farmer]], [[mob:Smith]], [[mob:Cartographer]], [[mob:Fisher]], [[mob:Shepherd]], [[mob:Librarian]], [[mob:Healer]], [[mob:Mason]], sedan om igen, och varje hus har sin bybos arbetsstation. En beställningstavla står vid brunnen. De strövar runt sitt hem på dagen och går in på natten. Inget kan skada dem, och fiender bryr sig inte om dem. Kartografen säljer vägbeskrivningar till närmaste fängelsehåla. Se [[guide:trading|byteshandel]].

### Byte i byar: smedjan

{{table structures.forge | Föremål | Chans | Antal}}

### Byte i byar: magasinet

{{table structures.granary | Föremål | Chans | Antal}}

### Byte i byar: bostadshus och andra hus

{{table structures.house | Föremål | Chans | Antal}}

## Fängelsehålor

Varje område på 256 x 256 block kan rymma en fängelsehåla av varje sort. Deras byte blir bättre ju djupare de ligger. Världar som sparats innan fängelsehålor fanns har inga.

| Fängelsehåla | Chans per område | Var | Behållare | Vakter |
|---|---:|---|---|---|
| Ruin | 50 % | På platt, torr mark, nedanför bergen, långt från byar | 3 kistor, 3 tunnor | 4 [[mob:Bramble|Taggrankor]], 3 [[mob:Gnawer|Gnagare]] |
| Krypta | 75 % | Intill en grottvägg, y 4 till 50 (y 20 till 50 i en gammal värld) | 2 kistor, 1 tunna | 6 [[mob:Gnawer|Gnagare]] |
| Helgedom | 60 % | Intill en grotta vid lavan, y -55 till -47 (y 9 till 17 i en gammal värld) | 3 kistor | 4 [[mob:Roller|Rullare]], 2 [[mob:Cinderling|Asklingar]] |

- **Ruin**: en sal utan tak med trasiga väggar. En [[Ladder|stege]] går ner till en källare.
- **Krypta**: ett långskepp mellan två rader av gravar, med en kammare bakom.
- **Helgedom**: en sal med pelare av [[Obsidian|obsidian]] mellan två rännor av lava, med ett altare längst in. Den rymmer också ett [[GoldBlock|guldblock]] och två [[BronzeBlock|bronsblock]]. Den ligger i [[guide:depths|skiktet Ugnen]], så dess vakter är dubbelt så starka.

Området som rymmer Glödmoderns lya har varken krypta eller helgedom.

### Vakter

Varje vakt har sin egen plats i fängelsehålans plan. En fängelsehåla är vaken medan en spelare är inom 36 block från den. Var 2:a sekund har den då 1 chans på 4 att skicka en vakt till en av sina platser, fler i de djupare skikten (gånger skiktets styrka).

- Vakter behöver inget mörker, till skillnad från andra fiender.
- En vakt dyker aldrig upp inom 8 block från en spelare, eller där en spelare kan se platsen.
- En fängelsehåla rymmer högst 5 fiender samtidigt (färre om den har färre platser), gånger skiktets styrka.
- Inget uppstår på Fridfull.

**För att stoppa vakterna**, sätt en [[Torch|fackla]], en [[Lantern|lykta]] eller en tänd [[Campfire|lägereld]] inom 3 block från varje plats, eller fyll platsen med vilket block som helst.

### Väktare

Utöver sina vakter rymmer varje fängelsehåla en egen väktare i sin stora sal: en strid någonstans mellan de vanliga fienderna och Glödmodern. Den dyker upp när en spelare kommer inom 36 block, och dess hälsa visas i en mätare högst upp på skärmen medan den slåss.

| Fängelsehåla | Väktare | Hälsa | Dess kraft | Den lämnar |
|---|---|---:|---|---|
| Ruin | [[mob:Thornwarden]] | 90 | Dess törnen saktar ner kraftigt och förgiftar den som står inom 6 block, var 7:e sekund | [[Thornblade]] |
| Krypta | [[mob:HollowKing]] | 70 | Den kliver ut ur skuggorna bakom en spelare den inte når, var 6:e sekund; dess beröring försvagar | [[GravediggerMattock]] |
| Helgedom | [[mob:ObsidianSentinel]] | 120 | Marken får utbrott runt den, och kastar och bränner den som är inom 5 block, var 8:e sekund; den slungar glöd på avstånd | [[EmberCharm]] |

- En väktare går aldrig längre än 20 block från där den dök upp: spring längre bort, så går den tillbaka och läker.
- Besegrad tappar den sitt föremål, som inte finns någon annanstans, och kommer aldrig tillbaka till den fängelsehålan, inte ens efter en omladdning. Varje fängelsehåla har sin egen väktare.
- Lämnad ensam, långt från alla spelare, försvinner den och kommer tillbaka oskadd.
- Inget dyker upp på Fridfull.

### Byte i ruiner

{{table structures.ruin | Föremål | Chans | Antal}}

### Byte i kryptor

{{table structures.crypt | Föremål | Chans | Antal}}

### Byte i helgedomar

{{table structures.sanctuary | Föremål | Chans | Antal}}

## Stora byggnader

De stora byggnaderna är sällsyntare och mycket större än fängelsehålorna, och väl värda en expedition: ungefär ett område på 256 x 256 block av 30 till 50 rymmer en av varje sort, där dess landskap finns. Ett område som rymmer en har ingen annan fängelsehåla. Var och en har sina vakter, en egen väktare, kistor, och ett valv murat av [[Wardstone|vaktsten]], som inget bryter, bakom en [[VaultDoor|valvdörr]] som ingen hand öppnar: bara signalen från dess gåta gör det. En spak inne i varje valv öppnar dess dörr inifrån. En värld som sparats före dem har dem bara i områdena den inte hade skapat än.

| Byggnad | Var | Vakter | Väktare |
|---|---|---|---|
| Begravt tempel | I öknen, halvt under sanden | [[mob:Dunelurker]] | [[mob:Dunecaller]] |
| Fallen fästning | På bergen, tre våningar hög | [[mob:Gnawer]], [[mob:Roller]], [[mob:Bramble]] | [[mob:IronCastellan]] |
| Sjunken stad | På havsbotten, minst 15 block djupt | [[mob:Drowner]] | [[mob:Tidecaller]] |

- **Begravt tempel**: fyra obelisker med guldtopp står på en terrass; en trappa går ner genom en brunn till en korridor av fällor. Tryckplattorna utlöser utkastarna i väggarna, som skjuter pilar mot dina ben (gå i mitten), och en grop med kaktus på botten korsar den. Sedan den stora salen, och på dess bakre vägg valvdörren mellan fyra spakar, var och en ovanför en utkastare och under en glyf. Bara en spak öppnar dörren: templet ärar solen, precis som dess obelisker och mosaiken i salen. De andra skjuter pilar.
- **Fallen fästning**: en raserad ringmur med fyra torn och ett porthus runt en borggård, och ett kärntorn: vaktsalen, barackerna ovanför den, och väktarens sal högst upp, med en stege i hörnet. Valvet skjuter ut från den salens baksida. Dess dörr öppnas medan något tynger plattan i nischen bredvid, för låg för att någon ska kunna kliva in: kasta in ett föremål i den.
- **Sjunken stad**: översvämmade hus runt ett torg, en allé av brutna pelare, och en kupol av glas som behåller sin luft. Vägen in är en översvämmad gång under dess podium, från framsidan, som kommer upp som en bassäng mitt i golvet. I kupolen står valvdörren mellan fyra spakar under fyra färger; den rätta har samma färg som stjärnan på torget. De andra släpper in vatten.

| Väktare | Hälsa | Dess kraft | Den lämnar |
|---|---:|---|---|
| [[mob:Dunecaller]] | 100 | Medan den slåss reser sig en [[mob:Dunelurker]] ur marken bredvid den var 10:e sekund, så länge färre än 3 är nära; dess slag saktar ner | [[Sunreaver]] |
| [[mob:IronCastellan]] | 140 | Dess sköld parerar slagen framifrån; var 5:e sekund stöter den bort och försvagar kraftigt den som är inom 3,5 block | [[CastellanSignet]] |
| [[mob:Tidecaller]] | 110 | Var 7:e sekund drar dess underström den som den ser inom 12 block till sig, och saktar ner dem | [[TidePearl]] |

### Byte i begravda tempel

{{table structures.temple | Föremål | Chans | Antal}}

### Byte i fallna fästningar

{{table structures.fortress | Föremål | Chans | Antal}}

### Byte i sjunkna städer

{{table structures.sunken_city | Föremål | Chans | Antal}}

### Byte i valv

Valvens kistor, världens rikaste: de sällsynta förtrollningarnas skriftrullar, diamanter, och ibland en [[MotherEmber|moderglöd]].

{{table structures.vault | Föremål | Chans | Antal}}

## Skeppsvrak och begravda skatter

Varje område på 320 x 320 block har 70 % chans att rymma ett skeppsvrak, på en havsbotten 9 till 40 block djupt ner. Dess kista, under akterdäck, rymmer alltid en [[TreasureMap|skattkarta]] utöver sitt byte.

Kartan leder till en kista begravd 2 block under marken, 24 till 72 block från vraket, på en strand eller på grunt vatten om det finns i närheten. Medan du bär kartan är platsen markerad med ett rött kors som heter ”X” på dina kartor. Gräv där för att hitta kistan.

### Skeppsvrakets kista

{{table structures.shipwreck | Föremål | Chans | Antal}}

### Begravd skatt

{{table structures.treasure | Föremål | Chans | Antal}}

## Havets under

Haven i nya världar gömmer också dränkta städer, skeppskyrkogårdar, blå hål, barriärrev och sargassohav, vart och ett högst några kilometer från nästa. De dränkta städerna och kyrkogårdarna har kistor. Se [[guide:seas|hav och öar]].

## Glödmoderns lya

Varje värld med fängelsehålor har en lya, en stor grottsal i höjd med lavan runt en sjö av lava, där spelets boss sover. En [[DepthsCompass|djupkompass]] pekar dit. Se [[guide:ember-mother|Glödmodern]].

## Hitta byggnader

Skriv /locate följt av ett namn för att få den närmaste (se [[guide:commands|kommandon]]):

| Byggnad | Kommando |
|---|---|
| By | /locate village |
| Ruin | /locate ruin |
| Krypta | /locate crypt |
| Helgedom | /locate sanctuary |
| Begravt tempel | /locate temple |
| Fallen fästning | /locate fortress |
| Sjunken stad | /locate sunken_city |
| Skeppsvrak | /locate shipwreck |
| Dränkt stad | /locate drowned_town |
| Skeppskyrkogård | /locate ship_graveyard |

Utan kommandon får du utforska: en by läggs till bland dina vägpunkter när du kommer inom 48 block från den, en fängelsehåla inom 8 block, lyan inom 40. Kartografen säljer också vägbeskrivningar till närmaste fängelsehåla, och berättar om den närmaste stora byggnaden om hen vet en inom 2048 block. /locate söker efter en stor byggnad upp till 4096 block bort.

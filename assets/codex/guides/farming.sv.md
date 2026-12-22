# Odling

Tre grödor växer på brukad jord: [[Rye|råg]], [[Carrot|morot]] och [[Potato|potatis]]. De mättar dig, matar dina djur, och går att sälja till bonden i byn. Bärbuskar och trädplantor växer på vanlig mark.

## Skaffa frön

Bryt högt gräs. Det är den enda vilda källan till råg, morötter och potatis; åkrar och magasin i byar har också råg (se [[guide:structures|byggnader]]).

{{table farming.grass | Högt gräs tappar | Chans}}

## Bruka och plantera

1. Använd en jordhacka på [[Dirt|jord]], [[Grass|gräs]], [[Podzol|podsol]] eller [[Peat|torv]] utan något ovanpå. Det blir brukad jord, och hackan slits med 1. Vilken jordhacka som helst duger: trä, sten, brons, järn, guld eller diamant.
2. Använd råg, en morot eller en potatis på den brukade jorden för att plantera den. Morötter och potatisar planteras i stället för att ätas när du siktar på brukad jord.

{{recipe WoodenHoe}}

Bryter du brukad jord får du tillbaka jord.

## Tillväxt

Grödor växer bara nära en spelare: inom 4 chunkar, eller ditt renderingsavstånd om det är mindre. Varje stadium har en chans att gå vidare vid varje slumpmässig tick i sitt block, som kommer ungefär en gång var 51:a sekund. Tiderna nedan är genomsnitt uträknade från de chanserna; en enskild gröda kan gå mycket snabbare eller långsammare.

{{table farming.crops | Gröda | Stadier | Genomsnittlig tid | Bevattnad | Mogen skörd | {minutes} min}}

{{table farming.stage | Ett stadium tar ungefär {minutes} minuter, hälften så lång tid när grödan är bevattnad. Bryter du en gröda innan den är mogen får du tillbaka 1 frö, så inget går förlorat.}}

### Bevattning

En bevattnad gröda växer **dubbelt så snabbt**. En gröda är bevattnad när antingen:

- regn faller på den (den ser himlen medan det regnar eller snöar), eller
- vatten finns inom **4 block** från dess jord längs båda riktningarna på marken, i höjd med jorden eller ett block ovanför.

Båda tillsammans gör den inte ännu snabbare. Ett dike med vatten mitt genom en åker som är 9 block bred bevattnar hela. Se [[guide:weather|vädret]] för hur ofta det regnar.

### Kompost

{{recipe Compost}}

Använd [[Compost|kompost]] på en växt. En kompost:

- flyttar upp en gröda ett stadium,
- får en bärbuske att mogna,
- eller får en trädplanta att växa till sitt träd direkt, hälften av gångerna.

[[Fiber]] kommer från högt gräs och från vass.

## Vad du gör med skörden

- Tre råg blir ett [[RyeBread|rågbröd]].
- Baka potatis till [[BakedPotato|bakad potatis]] i en [[page:smelting|ugn]].
- Mata kor, får, getter och hönor med råg; grisar, kaniner och hästar med morötter; grisar med potatis. Se [[guide:animals|djur]].
- Sälj den till en bonde: 12 råg, 10 morötter eller 10 potatisar för ett mynt. Se [[guide:trading|byteshandel]].

{{recipe RyeBread}}

## Bärbuskar

Vilda [[BerryBush|bärbuskar]] växer i skogar som inte är varma, och på tundran. Bryt en för att ta med den, och plantera den på vilken jord som helst (jord, gräs, podsol, mycel, grov jord, torv) eller på brukad jord. Den mognar av sig själv på ungefär 4,3 minuter i genomsnitt (eller direkt med kompost). Använd en mogen buske för att plocka 2 [[Berries|bär]]; sedan börjar den om. Bryter du en buske får du busken, inte dess bär.

## Trädplantor och träd

- Bryter du löv får du deras planta 1 gång på 12.
- [[OakLeaves|Eklöv]] ger också en [[AppleSapling|äppelplanta]] 1 gång på 60.
- [[AppleLeaves|Äppellöv]] ger ett [[Apple|äpple]] 1 gång på 4 när de bryts. Då och då faller också ett äpple av sig självt från äppellöv med luft under.

Plantera en trädplanta på vilken jord som helst (jord, gräs, podsol, mycel, grov jord, torv) eller på brukad jord. Har den plats växer den till ett träd på ungefär 5 minuter i genomsnitt, eller direkt hälften av gångerna med kompost.

| Planta | Växer till |
|---|---|
| [[OakSapling]] | En ek, stam 3 till 5 block |
| [[SpruceSapling]] | Ett barrträd, stam 6 till 9 block |
| [[WillowSapling]] | En pil vars löv hänger ner mot marken |
| [[AcaciaSapling]] | Ekens form, i akacia |
| [[BirchSapling]] | En smal björk, stam 6 till 8 block |
| [[DarkOakSapling]] | En bred mörk ek på en stam av 2 x 2 stockar; en mindre på en enda stock där det inte finns plats bredvid plantan |
| [[MapleSapling]] | En lönn med bred, rund krona |
| [[LarchSapling]] | En hög, smal lärk, stam 9 till 13 block |
| [[AppleSapling]] | Ekens form, ekstockar med äppellöv |
| [[JungleSapling]] | Ett djungelträd |

## Vass

[[Reed|Vass]] växer vilt på sand vid havet. Den växer inte ut igen och sprider sig inte; bryt den för [[Fiber|fiber]]. Det finns inget sockerrör.

## Regncistern

{{recipe RainCistern}}

En [[RainCistern|regncistern]] under öppen himmel fylls när det regnar. Använd en [[Bucket|hink]] på en full för att få en [[WaterBucket|vattenhink]], och en vattenhink på en tom för att fylla den. Den ger dig vatten att ta med till en åker långt från alla sjöar.

# Dag, natt och väder

Ett dygn i rustcraft varar i 20 minuter: 10 av natt, sedan 10 av dag. Då och då mulnar himlen till regn eller åskväder.

## Dygnet

Cykeln börjar vid solnedgången:

| In i cykeln | Vad som händer |
|---|---|
| 0 min | Solnedgång: natten börjar |
| 5 min | Midnatt |
| 10 min | Soluppgång: dagen börjar |
| 15 min | Mitt på dagen |
| 20 min | Solnedgång igen |

En ny värld börjar 75 sekunder efter soluppgången, så din första dag ger dig lite mindre än 9 minuter före mörkret. Se [[guide:first-day|din första dag]].

På en rund värld har varje plats sin egen tid på dygnet, som på den riktiga jorden: när det är mitt på dagen där du står är det midnatt på andra sidan planeten, och solen går upp tidigare ju längre österut du kommer. Natten faller efter varje plats egen timme, för fienderna, sängarna, byborna och maskinerna. Nära polerna står solen lågt hela dagen. Från rymden ser du planetens dagsida och nattsida.

## När fienderna kommer fram

En fiende behöver en mörk plats för att dyka upp:

- under öppen himmel bara på natten;
- under tak eller under jord när som helst på dygnet;
- och aldrig med en ljuskälla (en [[Torch|fackla]], en lykta, en lägereld, en tänd ugn, eld, lava…) inom 8 block längs varje axel.

På natten dyker [[mob:Stumpling|Stubblingar]] upp på gräs, och i skogen är hälften av dem [[mob:Bramble|Taggrankor]] i stället. Över y 110 är hälften av nattens fiender [[mob:GustOwl|Byugglor]]. [[mob:Drowner|Dränkare]] behöver inget mörker: de stiger upp ur vatten som är minst 3 block djupt, dubbelt så ofta på natten. I gryningen sjunker Stubblingarna ner i marken igen. De andra fienderna stannar tills de dödas eller du går långt bort (96 block).

Håller du dig vid liv från en natts första minut till gryningen får du *Kvar i gryningen*, men inte om natten sovits bort.

## Sova

Använd en [[Bedroll|sovsäck]] för att göra den till din återuppståndelsepunkt, när som helst på dygnet. Använd på natten får den dig också att somna. När alla spelare online sover tar natten slut direkt och solen går upp.

{{recipe Bedroll}}

Ull i vilken färg som helst ger en sovsäck i den färgen.

## Väder

En ny värld börjar med klart väder. Sedan växlar vädret av sig självt:

| Väder | Varar | Kommer sedan |
|---|---|---|
| Klart | 10 till 100 min | Regn (2 på 3) eller ett åskväder (1 på 3) |
| Regn | 5 till 15 min | Klart |
| Åskväder | 5 till 15 min | Klart |

### Blixtar

Under ett åskväder slår blixten ner var 3:e till 15:e sekund, 16 till 160 block från en spelare. Den syns och hörs upp till 1500 block bort. Blixten är mest en syn och ett ljud: den tänder inget. Men den söker sig till den som glidflyger på [[Elytra|Glödvingarna]] under öppen himmel, ett nedslag av fyra: blixten bränner bort två hjärtan, och överlever du har dina vingar förvandlats till [[StormWings|Stormvingarna]], fulladdade. Ett åskväder laddar Stormvingarna du bär, fulla på åtta sekunder.

### Regn och snö

{{table weather.precipitation | Snö faller i stället för regn i {biomes}. | Inget faller i {biomes}. | Överallt annars regnar det, och regnet övergår i snö över ungefär y 122, på de höga topparna. | och}}

Regn och snö är bara hur vädret ser ut. Dess effekter är desamma i alla biomer, öknar inräknade, överallt där ett block bara har himmel ovanför sig.

### Till havs

Det öppna havets dyning växer med vädret: mild under klar himmel, högre i regn, upp till ett och ett halvt block i åskväder. Vinden friskar i också, och båtar stampar och rullar hårt, men de går fortfarande att styra. Nära stranden är vattnet lugnare. Se [[guide:seas|hav och öar]].

### Vad regnet gör

Under öppen himmel, medan det regnar eller åskar:

- släcker det en spelare som brinner, om du inte fortfarande är i lava;
- släcker det eldblock;
- vattnar det grödor, som växer dubbelt så snabbt, precis som med vatten inom 4 block. Båda tillsammans går inte snabbare. Se [[guide:farming|odling]];
- dödar det [[mob:Cinderling|Asklingar]], som då inte tappar något;
- fyller det en [[RainCistern|regncistern]]. Använd en [[Bucket|hink]] på en full för att få en [[WaterBucket|vattenhink]]: vatten även där det inte finns något i närheten;
- släcker det en [[Campfire|lägereld]]. Tänd den igen med en fackla, en [[Flint|flinta]] eller [[FlintAndSteel|flinta och stål]].

## Kommandon

På en server kräver de här en operatör; i en enspelarvärld kan du alltid använda dem. Se [[guide:commands|kommandon]].

| Kommando | Vad det gör |
|---|---|
| /time set day | Flyttar klockan framåt till nästa mitt på dagen |
| /time set night | Flyttar klockan framåt till nästa midnatt |
| /weather clear | Får himlen att klarna |
| /weather rain | Startar regn |
| /weather thunder | Startar ett åskväder |

Klockan går bara framåt. Ett väder som ställts in med kommando varar lika länge som ett naturligt av samma sort.

# Djupen

Underjorden är delad i tre skikt, vart och ett hårdare än det ovanför. Ju djupare du går, desto starkare och fler blir de fientliga varelserna, och desto bättre det de tappar. Första gången du når ett skikt visas dess namn på skärmen och du får en [[page:achievements|prestation]].

## Två sorters världar

En **ny värld** är djup: stenen övergår i dystersten under y 0 och går ner till urberget vid y -64. En värld som sparades innan den djupa underjorden kom förblir **grund**, som den skapades: urberg vid y 0. Skikten, lavan och malmerna ligger på olika höjder i var och en.

| | Ny värld | Gammal värld |
|---|---|---|
| Urberg | y -64, ojämnt upp till -60 | y 0 |
| Lägsta grottorna | y -59 | y 6 |
| Lavasjöar | varje grotta vid y -54 och nedanför | varje grotta vid y 10 och nedanför |
| [[Gloomrock]] | under y 0, blandad med sten runt -2 till 0 | ingen |
| Grottbiomer | y 46 till -56 | inga |

Grottorna är uthuggna i våningar med ungefär 48 block emellan. Under y 48 öppnar de sig i kammare, och i en ny värld vidgas de till stora grottsalar under y 0. Urberg går inte att bryta. Faller du under y -114 lämnar du världen och dör.

## De tre skikten

En plats räknas som under jord bara om det finns riktig mark över den: vatten, löv och växter döljer inte himlen, så botten av en sjö ligger inte i något skikt.

| Skikt | Ny värld | Gammal värld | Fienders styrka |
|---|---|---|---:|
| Grottorna | under y 50 | under y 50 | 100 % |
| Djupen | under y 0 | under y 20 | 150 % |
| Ugnen | under y -40 | under y 12 | 200 % |

### Vad styrkan ändrar

En fientlig varelse behåller styrkan från skiktet där den uppstod. Styrkan multiplicerar, avrundat uppåt:

- dess hälsa, skadan av dess slag och erfarenheten den ger;
- hur många fientliga varelser som får finnas runt dig samtidigt: 10, sedan 15, sedan 20 inom 64 block;
- hur ofta de uppstår: ett försök var 2:a sekund i Grottorna, ett plus 50 % chans på ett andra i Djupen, två i Ugnen;
- hur många gånger dess byte slås när du dödar den: en gång i Grottorna, en gång plus 50 % chans på två i Djupen, två gånger i Ugnen;
- hur många vakter en [[guide:structures|fängelsehåla]] får ha.

Utöver det kan en varelse du dödar djupt nere tappa en bonus:

| Skikt | Bonus |
|---|---|
| Grottorna | ingen |
| Djupen | [[IronIngot]], 1 på 8 |
| Ugnen | [[GoldIngot]], 1 på 6, och [[Diamond]], 1 på 20 |

### Grottornas fiender, skikt för skikt

Hälsa, skada av ett slag på svårighetsgraden Normal, och erfarenhet:

{{table depths.hostiles | Fiende | Grottorna | Djupen | Ugnen | {health} hälsa • {damage} skada • {xp} erf.}}

Under tak och under y 50 är de vanliga fienderna [[mob:Gnawer|Gnagare]] (i flockar om 2 till 4) och [[mob:Roller|Rullare]]. Från Djupen och neråt är 1 av 3 i stället en [[mob:Cinderling]], som kastar glöd som sätter eld på dig.

## Grottbiomer

I en ny värld hör grottorna under y 46 till en av fem biomer, eller till ingen: två ligger över y 0, tre under. Hitta den närmaste med /locate och dess namn: limestone_halls, glowworm_grottoes, lush_caves, crystal_caves eller basalt_galleries (se [[guide:commands|kommandon]]). Grottorna däremellan har egna spiror av berg.

### Kalkstenssalar

Från y 0 till 46: salar av blek kalksten i lager, med spiror som hänger från taken och står på golven, pelare där två av dem mötts, och pölar av klart vatten.

### Lysmaskgrottor

Från y 0 till 46: grottor av skiffer vars tak är fulla av lysmaskarnas blå trådar, över stilla pölar.

### Frodiga grottor

Fuktiga grottor klädda med [[Moss|mossa]] på golv och tak, med vattenpölar i golvet, jättelika lysande svampar, buskar i blom, och [[CaveVine|grottrankor]] upp till 6 block långa som hänger från taken, några av dem med en lykta som lyser upp grottan. Fridfulla [[mob:Mossback|Mossryggar]] betar här; de uppstår med grottan och tappar mossa och ibland läder. Mossa får drycker att vara längre vid [[page:alchemy|destillerkolven]], och av grottranka bryggs kastdryck med gift.

### Kristallgrottor

Grottsalar med väggar av [[Geodestone|geodsten]], genomkorsade av ådror av lysande [[Glowcrystal|glödkristall]], med kärvar av kristall höga som träd och [[CrystalCluster|kristallklungor]] på golvet och i taket. Kristallen i en grottsal är violett, azurblå eller rosa. Kristaller och klungor bryts med vad som helst och ger [[CrystalShard|kristallskärvor]]. [[mob:Shardling|Skärvlingar]] vaktar de här grottorna: några är där när grottan hittas, och fler uppstår i mörkret på geodsten. Kristallernas sken hindrar fientliga varelser från att uppstå nära dem.

### Basaltgångar

Bara under y -18, nära lavan: gångar av [[Basalt|basalt]] i trappsteg och pelare, kluvna av ådror av glödande [[Magma|magma]], med lavapölar i golvet. [[mob:Slagcrawler|Slaggkrypare]] uppstår i mörkret på basalt och magma; deras bett bränner. Att stå på magma bränner dig om du inte smyger. Magma är ingrediensen i eldmotståndsdrycken.

## Faror

- **Lava** gör 4 skada direkt och 4 till varje halv sekund du är kvar i den, saktar ner dig till krypfart, och låter dig brinna i 15 s efter att du tagit dig ur. Vatten släcker elden, men inte medan du fortfarande är i lavan.
- **Eld** låter dig brinna i 4 s, 1 skada i sekunden. Asklingarnas glöd och Slaggkryparnas bett bränner också.
- **Vatten**: du har luft i 15 s, sedan förlorar du 2 hälsa i sekunden.
- **Fall** gör 1 skada per block bortom 3, och rustning mildrar dem inte.

## Hur du förbereder dig

- **Ljus.** En ljuskälla inom 8 block, längs varje axel, hindrar fientliga varelser från att uppstå: placera en [[Torch]] eller [[Lantern]] allt eftersom, så lämnar du trygg mark bakom dig.
- **Rustning.** Varje rustningspoäng tar bort 4 % av varelsers slag, pilar, eld och lava. En hel järnrustning tar bort 60 %. Se [[page:armour|rustning]] och [[guide:combat|strid]].
- **Eldmotstånd.** [[FireResistancePotion|Eldmotståndsdrycken]] (neutral bas och magma) stoppar all skada från eld, lava och magma i 3 minuter: drick den före Ugnen.
- **Vattenandning.** [[WaterBreathingPotion|Vattenandningsdrycken]] (neutral bas och [[Kelp|kelp]]) håller din luft full i 3 minuter.
- **Mörkerseende.** [[NightVisionPotion|Mörkerseendedrycken]] (neutral bas och [[RawGlowfin|rå glödfena]]) gör världen ljusare i 3 minuter.
- **Vatten.** En [[WaterBucket]] släcker eld på dig. En lavakälla som vatten rör vid blir obsidian, rinnande lava blir kullersten. Vatten dödar också Asklingar.
- **En hacka som klarar vägen tillbaka.** Guld och diamanter kräver en järnhacka; se [[guide:ores|malmer]].
- **En återuppståndelsepunkt.** Använd en sovsäck innan du går ner: du kommer tillbaka vid den om du dör. Se [[guide:health|hälsa]].

Nere i höjd med lavan väntar Glödmodern, i sin lya. En [[DepthsCompass]] pekar dit. Se [[guide:ember-mother|Glödmodern]].

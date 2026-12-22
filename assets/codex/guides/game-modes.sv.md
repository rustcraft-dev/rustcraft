# Spellägen

En värld skapas med ett spelläge, en svårighetsgrad och en världstyp, som alla väljs i dialogen **Ny värld** på skärmen Enspelare (Ctrl + N). Spelläget och svårighetsgraden kan ändras senare med ett kommando; världstypen kan det inte.

## Överlevnad och kreativt läge

Det finns fyra spellägen. Överlevnad är standard.

|  | Överlevnad | Kreativt läge |
|---|---|---|
| Skada | Fall, varelser, eld, lava, drunkning och hunger skadar dig | Ingenting skadar dig |
| Hunger och luft | Maten sjunker, luften tar slut under vatten | Aldrig |
| Hälsa | Kommer bara tillbaka medan maten är 18 eller mer | Kommer tillbaka av sig själv, 1 poäng var 4 s |
| Flygning | Nej | Ja, F eller två hopp växlar den; block stoppar dig som till fots |
| Föremål | Bryts, tillverkas, hittas | Tas från föremålsbläddraren bredvid förrådet |
| Förtrollning och städet | Kostar erfarenhetsnivåer | Gratis |
| Bågar och armborst | Använder en pil eller en bult per skott | Behöver ingen ammunition |
| Effekter från varelser | Gift, långsamhet och andra verkar | Aldrig; drycker fungerar ändå |
| Död | Du tappar allt du bär | Du tappar inget |
| Prestationer | Går att få | Går inte att få; bara speltiden räknas |

I kreativt läge ger katalogen i föremålsbläddraren föremål: ett klick lägger en full hög på markören, ett högerklick ett föremål, och Shift + klick en full hög i ditt förråd. En hög som släpps tillbaka på katalogen förstörs. Byter du från kreativt läge till överlevnad medan du flyger hamnar du på fötter igen.

### Äventyr

Ett tredje läge, Äventyr, är överlevnad där du varken bryter eller placerar block: inga hinkar, ingen eld, ingen jordbearbetning eller plantering heller. Dörrar, spakar, knappar och stolar fungerar ändå. Det är läget i det officiella nätverkets kartor.

### Åskådare

Ett fjärde läge, Åskådare, låter dig se dig omkring osedd: du flyger alltid, genom block, ingen ser dig, och du rör ingenting. Du varken bryter, placerar eller använder block, slår inte och blir inte slagen, och plockar inte upp något; varelser bryr sig inte om dig. **/spectator** slår på det, och en gång till tar dig tillbaka till läget du hade innan.

### Byta läge

Skriv **/gamemode creative**, **/gamemode survival** eller **/gamemode adventure** (eller **/gamemode spectator**) i chatten (T). Det ändrar bara ditt eget läge. I en enspelarvärld kan du alltid använda det; på en server kräver det operatörsrättigheter. Se [[guide:commands|Kommandon]].

Varje spelares läge sparas med spelaren. Läget som valts för världen är det nya spelare börjar i.

## Svårighetsgrad

Svårighetsgraden hör till världen och gäller alla i den. Den ändrar hur hårt fientliga varelser slår, och om de finns över huvud taget. Normal är standard.

| Svårighetsgrad | Vad den gör |
|---|---|
| Fridfull | Inga fientliga varelser. De som redan finns i världen tas bort. Glödmodern vaknar aldrig. |
| Lätt | Ett slag på *d* gör hälften av det plus 1, avrundat neråt, och aldrig mer än *d*. |
| Normal | Slag gör full skada. |
| Svår | Slag gör hälften så mycket till, avrundat neråt. |

Vad några fienders slag blir, i hälsopoäng (du har 20):

{{table game-modes.blows | Varelse | Lätt | Normal | Svår}}

Fiender slår också hårdare ju djupare du går: se [[guide:depths|Djupen]]. Rustning mildrar de här slagen (se [[page:armour|Rustning]]). Svårighetsgraden ändrar inte fall, eld, drunkning eller hunger.

Ändra den med **/difficulty peaceful**, **easy**, **normal** eller **hard**. På Fridfull försvinner fienderna på nästa tick.

## Världstyper

| Typ | Hur världen ser ut |
|---|---|
| Standard | Kontinenter, hav och alla biomer i sin vanliga storlek. |
| Stora biomer | Dubbelt så stora biomer, och kontinenterna med dem. |
| Arkipelag | Öar utspridda över ett vidsträckt hav. |
| En enda biom | En och samma biom överallt. |

Se [[page:biomes|biomerna]] för var och en av dem.

Dialogen Ny värld erbjuder Standard, Stora biomer och Arkipelag. En värld med en enda biom skapas av en dedikerad server, när den skapar sin värld:

**rustcraft-server --world-type single-biome --biome desert**

Biomen anges med sin nyckel, som **plains**, **jungle** eller **ice_spikes**. Serverns alternativ **--world-type**, **--game-mode** och **--difficulty** gäller bara en värld den skapar: en befintlig värld behåller sina egna. Se [[guide:multiplayer|Flerspelare]].

Fröfältet i dialogen Ny värld tar ett tal från 0 till 4294967295; lämnas det tomt blir fröet slumpmässigt.

## Se också

- [[guide:first-day|Din första dag]] i överlevnad
- [[guide:health|Hälsa och hunger]]
- [[guide:controls|Kontroller]]

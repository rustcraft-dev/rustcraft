# Den, noc a počasí

Den v rustcraftu trvá 20 minut: 10 minut noci a pak 10 minut dne. Tu a tam se obloha zatáhne a přijde déšť nebo bouřka.

## Den

Cyklus začíná západem slunce:

| Čas v cyklu | Co se děje |
|---|---|
| 0 min | Západ slunce: začíná noc |
| 5 min | Půlnoc |
| 10 min | Východ slunce: začíná den |
| 15 min | Poledne |
| 20 min | Zase západ slunce |

Nový svět začíná 75 sekund po východu slunce, takže první den máš do tmy necelých 9 minut. Viz [[guide:first-day|tvůj první den]].

Na kulatém světě má každé místo vlastní denní dobu, jako na skutečné Zemi: když máš ty poledne, je na druhé straně planety půlnoc, a čím dál na východ jdeš, tím dřív slunce vychází. Noc padá podle hodiny každého místa, pro nepřátele, postele, vesničany i stroje. U pólů se slunce celý den drží nízko. Z vesmíru vidíš denní i noční stranu planety.

## Kdy vylézají nepřátelé

Nepřítel potřebuje tmavé místo, aby se objevil:

- pod širým nebem jen v noci;
- pod střechou nebo pod zemí v kteroukoli denní dobu;
- a nikdy, když je do 8 bloků v každém směru zdroj světla ([[Torch]], lucerna, táborák, zapálená pec, oheň, láva…).

V noci se na trávě objevují [[mob:Stumpling|Pařízci]] a v lesích jsou místo nich z poloviny [[mob:Bramble|Ostružiníci]]. Nad y 110 tvoří polovinu nočních nepřátel [[mob:GustOwl|sovy poryvů]]. [[mob:Drowner|Utopenci]] tmu nepotřebují: vynořují se z vody hluboké aspoň 3 bloky, v noci dvakrát častěji. Za svítání se Pařízci propadnou zpátky do země. Ostatní nepřátelé zůstanou, dokud je nezabiješ nebo neodejdeš daleko (96 bloků).

Kdo zůstane naživu od první minuty noci do úsvitu, získá *Za úsvitu stále tady*, ale ne, když noc prospí.

## Spánek

Použij [[Bedroll]] a nastavíš si u něj místo oživení, v kteroukoli denní dobu. V noci přitom i usneš. Jakmile spí všichni připojení hráči, noc hned skončí a vyjde slunce.

{{recipe Bedroll}}

Z vlny jakékoli barvy je spacák v té barvě.

## Počasí

Nový svět začíná s jasnou oblohou. Pak se počasí mění samo:

| Počasí | Trvá | Potom přijde |
|---|---|---|
| Jasno | 10 až 100 min | Déšť (2 ze 3) nebo bouřka (1 ze 3) |
| Déšť | 5 až 15 min | Jasno |
| Bouřka | 5 až 15 min | Jasno |

### Blesky

Za bouřky udeří blesk každých 3 až 15 sekund, 16 až 160 bloků od hráče. Je vidět a slyšet až na 1500 bloků. Většinou je jen na pohled a na poslech: nic nezapálí. Vyhledává ale toho, kdo pod širým nebem plachtí na křídlech [[Elytra]], jednou ze čtyř: blesk popálí za dvě srdce, a když to přežiješ, vyjdou z něj tvoje křídla proměněná v [[StormWings]], plně nabitá. Bouřná křídla, která máš na sobě, bouřka nabije za osm sekund.

### Déšť a sníh

{{table weather.precipitation | Sníh místo deště padá v biomech: {biomes}. | Nic nepadá v biomech: {biomes}. | Všude jinde prší a zhruba nad y 122, na vysokých vrcholcích, přechází déšť ve sníh. | a}}

Déšť a sníh jsou jen vzhled počasí. Účinky má stejné ve všech biomech, i v pouštích, všude, kde má blok nad sebou jen nebe.

### Na moři

Vlny na otevřeném moři rostou s počasím: pod jasnou oblohou jsou mírné, za deště vyšší a za bouřky až blok a půl vysoké. Zesílí i vítr a loďky se silně kolébají, ale pořád se dají ovládat. U břehu je voda klidnější. Viz [[guide:seas|moře a ostrovy]].

### Co dělá déšť

Pod širým nebem za deště nebo bouřky:

- uhasí hořícího hráče, pokud není pořád v lávě;
- uhasí bloky ohně;
- zavlaží plodiny, které pak rostou dvakrát rychleji, stejně jako s vodou do 4 bloků. Obojí najednou růst víc nezrychlí. Viz [[guide:farming|pěstování]];
- zabíjí [[mob:Cinderling|Škvárky]], ze kterých pak nic nepadne;
- plní [[RainCistern|dešťovou nádrž]]. Použij na plnou [[Bucket]] a máš [[WaterBucket]]: vodu i tam, kde jinak žádná není;
- uhasí [[Campfire|táborák]]. Zapálíš ho znovu pochodní, pazourkem ([[Flint]]) nebo předmětem [[FlintAndSteel]].

## Příkazy

Na serveru na ně potřebuješ operátora, ve světě pro jednoho hráče je můžeš použít vždy. Viz [[guide:commands|příkazy]].

| Příkaz | Co dělá |
|---|---|
| /time set day | Posune hodiny dopředu na nejbližší poledne |
| /time set night | Posune hodiny dopředu na nejbližší půlnoc |
| /weather clear | Vyjasní oblohu |
| /weather rain | Spustí déšť |
| /weather thunder | Spustí bouřku |

Hodiny jdou jen dopředu. Počasí nastavené příkazem trvá stejně dlouho jako přirozené počasí téhož druhu.

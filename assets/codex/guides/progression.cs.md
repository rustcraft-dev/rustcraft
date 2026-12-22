# Postup hrou

V rustcraftu nejsou úrovně, které by se musely pracně nahánět: sílíš tím, že si vyrábíš lepší
nástroje a zbroj, a lepší materiály leží hlouběji. Příběh končí na dně světa, v doupěti, kde žije
[[mob:EmberMother]]. Tahle stránka je mapou té cesty a každý krok odkazuje na průvodce, který ho
popisuje.

## Stupně nástrojů

Každý nástroj existuje ze všech materiálů. Krumpáč vytěží rudu, jen když má dost vysoký stupeň:
s nižším se blok rozbije a nic z něj nevypadne. Rychlost říká, kolikrát rychleji než holou rukou
nástroj rozbíjí bloky, na které je dělaný.

{{table progression.tools | Stupeň | Vyrobeno z | Krumpáč vytěží | Rychlost | Použití | Poškození mečem | Kámen, uhlí, měď | + cín, železo | + zlato, diamant | + obsidián | Libovolná prkna | Libovolná dlažba}}

Zlato je zvláštní případ: je to nejrychlejší nástroj ze všech, ale vydrží jen 32 použití a vytěží
jen to, co dřevo. Bronz je mezistupeň mezi kamenem a železem: těží stejné rudy jako kámen, ale
vydrží déle a kope rychleji. Každý krumpáč také vytěží všechno, co stupně pod ním.

Všechny předměty najdeš na stránkách [[page:tools|Nástroje]] a [[page:weapons|Zbraně]], a kde
která ruda leží, v průvodci [[guide:ores|Rudy]].

## Stupně zbroje

Každý bod zbroje ubere 4 % z úderů tvorů, šípů, ohně a lávy. Pády, utonutí, hlad a jed jí
projdou. Pokaždé, když zbroj zmírní úder, opotřebuje se každý její díl o 1.

{{table progression.armour | Materiál | Helma | Kyrys | Kalhoty | Boty | Celá sada | Pohlcené údery | Kůže | Bronz | Železo | Diamant | {points} b., {durability} | {points} b., {durability}}}

Každé políčko udává body zbroje a odolnost dílu. [[Leather]] je z krav. Zlatá zbroj neexistuje.
Viz [[page:armour|Zbroj]].

## Cesta krok za krokem

### 1. Dřevo a kámen

Tvůj první den: kmeny, pracovní stůl, dřevěný krumpáč, pak kamenné nástroje a [[Furnace]]. Pec
taví jeden předmět za 10 sekund a začíná u ní každý kov. Drž se průvodce
[[guide:first-day|Tvůj první den]].

### 2. Bronz

[[CopperOre]] je běžná od výšky 96 dolů a vytěží ji jakýkoli krumpáč. [[TinOre]] potřebuje
kamenný krumpáč. Obě rudy přetav a pak v mřížce inventáře smíchej 3 měděné ingoty a 1 cínový na
4 bronzové ingoty.

{{recipe BronzeIngot}}

Z bronzu jsou první kovové nástroje a zbroj.

### 3. Železo

[[IronOre]] potřebuje kamenný nebo bronzový krumpáč a leží od výšky 72 dolů po -24. Železo ti
otevře kbelík, štít, lucernu a [[Anvil|kovadlinu]] a železný krumpáč vytěží zlato i diamant.

### 4. Do hlubin

Podzemí se dělí na tři stupně. Čím hlubší, tím jsou nepřátelé silnější: víc zdraví, tvrdší údery,
je jich víc a mají lepší kořist. Když poprvé dorazíš na nový stupeň, ukáže se na obrazovce jeho
jméno.

| Stupeň | Pod výškou | Síla nepřátel | Co tam je |
|---|---:|---:|---|
| Jeskyně | 50 | 100 % | Uhlí, měď, cín, železo; krypty |
| Hlubiny | 0 | 150 % | Šerokámen, zlato, biomy hlubokých jeskyní, Škvárci |
| Výheň | -40 | 200 % | Diamant, lávová jezera od -54, svatyně, doupě |

Stupeň platí, jen když máš nad hlavou skálu: hluboké mořské dno není podzemí. Ve světě
vytvořeném dřív, než hluboké podzemí vzniklo, začínají Hlubiny pod 20 a Výheň pod 12. Viz
[[guide:depths|Hlubiny]].

### 5. Zlato a diamant

[[GoldOre]] leží od -8 dolů po -60, většina pod -32. [[DiamondOre]] leží pod 16, ale najdeš ji
hlavně pod -42, ve Výhni. Obě potřebují železný krumpáč. Z diamantu jsou nejlepší nástroje
a zbroj a spolu se zlatem i kompas hlubin.

### 6. Očarování

Na rytecký stůl potřebuješ diamant a [[Obsidian]], který vytěží jen diamantový krumpáč. Obsidián
vzniká tam, kde se voda setká se zdrojem lávy.

{{recipe EngravingTable}}

Očarování stojí úrovně zkušeností: 3 za úroveň I, dalších 5 za II a dalších 8 za III. Samotný
stůl zvládne úroveň I. [[Bookshelf|Knihovny]] dva bloky od něj, ve stejné výšce nebo o jednu výš
a bez ničeho pevného mezi nimi, ho pozvednou na úroveň II od 5 a na III od 12 knihoven, a s 20
stojí každá úroveň o jednu míň. Vzácná očarování (krádež života, žnutí, plamen, drancování) se
učí ze svitků, které se najdou jen v kobkách, jeden svitek za úroveň. Viz
[[page:enchanting|Očarování]].

### 7. Alchymie

Alembik vaří lektvary: léčení, noční vidění, dýchání pod vodou, odolnost vůči ohni, rychlost,
sílu, regeneraci a taky vrhací lektvary. Do Výhně si vezmi odolnost vůči ohni.

{{recipe Alembic}}

Viz [[page:alchemy|Alchymie]].

### 8. Kompas hlubin

Čtyři zlaté ingoty kolem diamantu. Ukazuje k doupěti Matky žhavců, jedinému ve světě, a roztočí
se, když stojíš v jeho středu.

{{recipe DepthsCompass}}

### 9. Doupě

Doupě je obrovská jeskyně v úrovni lávy a Matka žhavců v ní spí na ostrově uprostřed lávového
jezera. Když vejdeš, probudí se. Má 200 zdraví (a 80 navíc za každého dalšího hráče), hází uhlíky,
přivolává Škvárky ([[mob:Cinderling]]) a od poloviny zdraví na tebe útočí rozběhem. Po porážce
upustí Žhavé srdce a láva v doupěti se promění v obsidián. Připrav si diamantovou výbavu
a odolnost vůči ohni: viz [[guide:ember-mother|Matka žhavců]].

### 10. Žárokovaná výbava

Poražená Matka navíc jednou za svět zanechá deset až dvanáct kusů [[MotherEmber|Mateřského
žáru]]: dost na zakalení celé sady. Dej na [[Anvil|kovadlinu]] do prvního políčka diamantový
nástroj nebo díl zbroje a do druhého Mateřský žár a za 5 úrovní z něj bude žárokovaný. Nechá si
opotřebení, očarování i jméno, vydrží dvakrát tolik a nikdy neshoří v lávě ani v ohni (z lávy
vyplave). Celá sada žárokované zbroje odvrátí polovinu toho, co z ohně a lávy projde. Opravuje se
diamanty.

## Cestou

- [[guide:structures|Stavby]]: vesnice, ruiny, krypty a svatyně skrývají kov, nástroje
  a diamanty.
- [[guide:trading|Obchod]]: vesničané prodávají železné nástroje a zbroj za [[Coin|mince]].
- [[guide:farming|Pěstování]] a [[guide:animals|Zvířata]]: stálý přísun jídla, kůže a vlny.
- [[guide:combat|Boj]]: luky, štíty, kritické zásahy.

## Úspěchy

22 úspěchů sleduje stejnou cestu a hra je v tomto pořadí i vypisuje. Získávají se jen v režimu
Přežití. Otevřeš je z herního menu (Esc), pod položkou Postup. Viz
[[page:achievements|Úspěchy]].

{{table progression.achievements | **{title}**: {goal}}}

Prospaná noc se do úspěchu *Za úsvitu stále tady* nepočítá: musíš být naživu od začátku noci až
do úsvitu. *Poslední žhavec* dostane každý hráč, který je v doupěti, když Matka žhavců padne,
a *Zakaleno v jejím ohni* se získá za první kus diamantové výbavy zakalený jejím žárem.

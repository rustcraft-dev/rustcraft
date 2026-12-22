# Stavby

Svět skrývá vesnice na povrchu, tři druhy kobek od povrchu až po lávu, tři vzácné velké stavby, vraky lodí na mořském dně s pokladem zakopaným poblíž a doupě Matky žhavců. Jejich truhly se naplní při vytváření světa.

## Jak funguje kořist

Každá truhla a sud má 27 políček. Každý řádek její tabulky se losuje zvlášť: nejdřív šance, pak počet mezi oběma čísly. Truhla může mít řádků hodně, nebo žádný. Co je uvnitř, určuje semínko světa a její poloha.

## Vesnice

V každé oblasti 512 x 512 bloků je nejvýš jedna vesnice, se šancí 4 z 5. Vesnice potřebuje suchou, celkem rovnou půdu pod výškou 76, dost hluboko v biomu, který má svůj styl vesnic, a daleko od obřích stromů džungle. Od svého středu sahá nejvýš 64 bloků.

### Styly

{{table structures.styles | Styl | Biomy | Postaveno z | Plains | Zdi z dubových prken, sloupy z dubových kmenů, doškové střechy; štěrkové ulice | Savanna | Zdi z dusané hlíny, akáciové sloupy a podlahy, doškové střechy; štěrkové ulice | Desert | Zdi z dusané hlíny, podlahy z tesaného kamene, cihlové sloupy a střechy; pískové ulice | Snowy | Smrková prkna a kmeny, smrkové střechy; štěrkové ulice}}

V džunglích, horách, ledových ostnech, mořích ani řekách vesnice nejsou.

### Budovy

Uprostřed je náměstí se studnou. Z 2 až 4 jeho stran vybíhají ulice, které se větví až 5krát, s lampou každých 9 bloků. Stojí podél nich až 14 budov:

| Budova | Jak častá | Nejvíc ve vesnici |
|---|---:|---:|
| Malý dům | 40 | kolikkoli |
| Pole (zoraná půda s žitem) | 15 | 4 |
| Velký dům | 14 | kolikkoli |
| Sýpka | 10 | 2 |
| Ohrada | 9 | 2 |
| Kovárna | 7 | 1 |

„Jak častá“ je váha, se kterou se budova losuje, z celkových 95.

### Ohrady

V každé ohradě jsou 2 až 4 zvířata, vybraná z těch, která patří ke stylu vesnice:

- Pláně: [[mob:Sheep]], [[mob:Pig]], [[mob:Chicken]], [[mob:Cow]]
- Savana: [[mob:Cow]], [[mob:Goat]], [[mob:Chicken]]
- Poušť: [[mob:Goat]], [[mob:Chicken]]
- Zasněžená: [[mob:Sheep]], [[mob:Rabbit]]

### Vesničané

V každém domě, malém i velkém, bydlí jeden vesničan. Povolání jdou v pořadí, v jakém se domy stavěly: [[mob:Farmer]], [[mob:Smith]], [[mob:Cartographer]], [[mob:Fisher]], [[mob:Shepherd]], [[mob:Librarian]], [[mob:Healer]], [[mob:Mason]] a pak znovu od začátku, každý dům s pracovištěm svého vesničana. U studny stojí tabule zakázek. Ve dne se procházejí kolem domova a v noci jdou dovnitř. Nic jim nemůže ublížit a nepřátelé si jich nevšímají. Kartograf prodává cestu k nejbližší kobce. Viz [[guide:trading|obchod]].

### Kořist ve vesnici: kovárna

{{table structures.forge | Předmět | Šance | Počet}}

### Kořist ve vesnici: sýpka

{{table structures.granary | Předmět | Šance | Počet}}

### Kořist ve vesnici: domy a ostatní budovy

{{table structures.house | Předmět | Šance | Počet}}

## Kobky

V každé oblasti 256 x 256 bloků může být jedna kobka od každého druhu. Čím hlouběji leží, tím lepší je kořist. Světy uložené dřív, než kobky existovaly, žádné nemají.

| Kobka | Šance na oblast | Kde | Truhly a sudy | Stráže |
|---|---:|---|---|---|
| Ruina | 50 % | Na rovné suché zemi, pod horami, daleko od vesnic | 3 truhly, 3 sudy | 4 [[mob:Bramble]], 3 [[mob:Gnawer]] |
| Krypta | 75 % | Za stěnou jeskyně, y 4 až 50 (ve starém světě y 20 až 50) | 2 truhly, 1 sud | 6 [[mob:Gnawer]] |
| Svatyně | 60 % | U jeskyně s lávou, y -55 až -47 (ve starém světě y 9 až 17) | 3 truhly | 4 [[mob:Roller]], 2 [[mob:Cinderling]] |

- **Ruina**: síň bez střechy s rozbitými zdmi. Do sklepa vede [[Ladder]].
- **Krypta**: chrámová loď mezi dvěma řadami hrobek a za ní komora.
- **Svatyně**: síň s [[Obsidian|obsidiánovými]] sloupy mezi dvěma kanály lávy, na konci oltář. Je v ní i jeden [[GoldBlock]] a dva [[BronzeBlock|bronzové bloky]]. Leží ve [[guide:depths|Výhni]], takže její stráže jsou dvakrát silnější.

V oblasti s doupětem Matky žhavců není krypta ani svatyně.

### Stráže

Každá stráž má v plánu kobky své místo. Kobka je vzhůru, dokud je hráč do 36 bloků od ní. Každé 2 sekundy má pak šanci 1 ze 4, že na jedno ze svých míst pošle stráž, na hlubších stupních větší (násobí se silou stupně).

- Stráže na rozdíl od ostatních nepřátel nepotřebují tmu.
- Stráž se nikdy neobjeví do 8 bloků od hráče ani tam, kde by hráč to místo viděl.
- V kobce je najednou nejvýš 5 nepřátel (méně, když má míst méně), násobeno silou stupně.
- Na mírumilovné obtížnosti se neobjeví nic.

**Jak stráže zastavit**: dej do 3 bloků od každého místa [[Torch|pochodeň]], [[Lantern|lucernu]] nebo zapálený [[Campfire|táborák]], nebo to místo vyplň jakýmkoli blokem.

### Strážci

Kromě stráží má každá kobka v hlavní síni vlastního strážce: souboj mezi běžnými nepřáteli a Matkou žhavců. Objeví se, jakmile hráč přijde na 36 bloků, a dokud bojuje, ukazuje jeho zdraví pruh nahoře na obrazovce.

| Kobka | Strážce | Zdraví | Jeho síla | Co zanechá |
|---|---|---:|---|---|
| Ruina | [[mob:Thornwarden]] | 90 | Jeho trny každých 7 sekund silně zpomalí a otráví toho, kdo stojí do 6 bloků | [[Thornblade]] |
| Krypta | [[mob:HollowKing]] | 70 | Každých 6 sekund vystoupí ze stínů za hráčem, na kterého nedosáhne; jeho dotek oslabuje | [[GravediggerMattock]] |
| Svatyně | [[mob:ObsidianSentinel]] | 120 | Každých 8 sekund kolem něj vybuchne země, odhodí a popálí toho, kdo je do 5 bloků; zdálky vrhá uhlíky | [[EmberCharm]] |

- Strážce nikdy nejde dál než 20 bloků od místa, kde se objevil: uteč za tu hranici, vrátí se a vyléčí.
- Po porážce upustí svůj předmět, který se nikde jinde nenajde, a do té kobky se už nevrátí, ani po novém načtení. Každá kobka má svého strážce.
- Když zůstane sám, daleko od všech hráčů, zmizí a vrátí se s plným zdravím.
- Na mírumilovné obtížnosti se neobjeví nic.

### Kořist v ruině

{{table structures.ruin | Předmět | Šance | Počet}}

### Kořist v kryptě

{{table structures.crypt | Předmět | Šance | Počet}}

### Kořist ve svatyni

{{table structures.sanctuary | Předmět | Šance | Počet}}

## Velké stavby

Velké stavby jsou vzácnější a mnohem větší než kobky a stojí za výpravu: od každého druhu je jedna zhruba ve 30 až 50 oblastech 256 x 256 bloků, tam, kde pro ni je vhodný terén. V oblasti s velkou stavbou není žádná jiná kobka. Každá má své stráže, vlastního strážce, truhly a trezor, jehož zdi jsou z bloku [[Wardstone]], který nic nerozbije, za [[VaultDoor|dveřmi trezoru]], které žádná ruka neotevře: to dokáže jen signál z jejich hádanky. Páka uvnitř každého trezoru otevře dveře zevnitř. Svět uložený dřív, než existovaly, je má jen v oblastech, které ještě nebyly vytvořené.

| Stavba | Kde | Stráže | Strážce |
|---|---|---|---|
| Zasypaný chrám | V poušti, napůl pod pískem | [[mob:Dunelurker]] | [[mob:Dunecaller]] |
| Padlá pevnost | V horách, tři patra vysoká | [[mob:Gnawer]], [[mob:Roller]], [[mob:Bramble]] | [[mob:IronCastellan]] |
| Potopené město | Na mořském dně, aspoň 15 bloků hluboko | [[mob:Drowner]] | [[mob:Tidecaller]] |

- **Zasypaný chrám**: na terase stojí čtyři obelisky se zlatými vrcholy; schodiště klesá šachtou do chodby plné pastí. Nášlapné desky v ní spouštějí vyhazovače ve zdech, které ti střílejí šípy na nohy (jdi prostředkem), a chodbu přetíná jáma s kaktusy na dně. Pak přijde velká síň a na její zadní zdi dveře trezoru mezi čtyřmi pákami, každá nad vyhazovačem a pod glyfem. Dveře otevře jen jedna páka: chrám uctívá slunce, stejně jako jeho obelisky a mozaika v síni. Ostatní střílejí šípy.
- **Padlá pevnost**: pobořená hradba se čtyřmi věžemi a branou kolem nádvoří a hlavní věž: strážnice, nad ní ubikace a nahoře síň strážce, v rohu vede žebřík. Trezor vyčnívá ze zadní strany téhle síně. Jeho dveře jsou otevřené, dokud něco tíží desku ve výklenku vedle nich, který je moc nízký, aby do něj někdo vstoupil: hoď do něj předmět.
- **Potopené město**: zatopené domy kolem náměstí, alej rozbitých sloupů a skleněná kupole, která si drží vzduch. Dovnitř vede zepředu zatopená chodba pod jejím podstavcem, která ústí jako bazén uprostřed podlahy. V kupoli jsou dveře trezoru mezi čtyřmi pákami pod čtyřmi barvami; správná je barva hvězdy na náměstí. Ostatní pustí vodu.

| Strážce | Zdraví | Jeho síla | Co zanechá |
|---|---:|---|---|
| [[mob:Dunecaller]] | 100 | Dokud bojuje, vynoří se vedle něj každých 10 sekund ze země [[mob:Dunelurker]], pokud jsou poblíž méně než 3; jeho údery zpomalují | [[Sunreaver]] |
| [[mob:IronCastellan]] | 140 | Jeho štít vykrývá údery zepředu; každých 5 sekund odrazí a silně oslabí toho, kdo je do 3,5 bloku | [[CastellanSignet]] |
| [[mob:Tidecaller]] | 110 | Její spodní proud každých 7 sekund přitáhne každého, koho vidí do 12 bloků, a zpomalí ho | [[TidePearl]] |

### Kořist v zasypaném chrámu

{{table structures.temple | Předmět | Šance | Počet}}

### Kořist v padlé pevnosti

{{table structures.fortress | Předmět | Šance | Počet}}

### Kořist v potopeném městě

{{table structures.sunken_city | Předmět | Šance | Počet}}

### Kořist v trezorech

Truhly trezorů jsou nejbohatší na světě: svitky vzácných očarování, diamanty a občas [[MotherEmber]].

{{table structures.vault | Předmět | Šance | Počet}}

## Vraky lodí a zakopané poklady

V každé oblasti 320 x 320 bloků je se šancí 70 % vrak lodi, na mořském dně hlubokém 9 až 40 bloků. V jeho truhle pod palubou na zádi je kromě kořisti vždycky [[TreasureMap]].

Mapa vede k truhle zakopané 2 bloky pod zemí, 24 až 72 bloků od vraku, na břehu nebo v mělké vodě, když jsou poblíž. Dokud máš mapu u sebe, označuje to místo na tvých mapách červený křížek s názvem „X“. Kopej tam a truhlu najdeš.

### Truhla ve vraku

{{table structures.shipwreck | Předmět | Šance | Počet}}

### Zakopaný poklad

{{table structures.treasure | Předmět | Šance | Počet}}

## Mořské divy

Moře nových světů skrývají i zatopená městečka, hřbitovy lodí, modré díry, bariérové útesy a sargasová moře, od jednoho k dalšímu je to nejvýš pár kilometrů. V městečkách a na hřbitovech jsou truhly. Viz [[guide:seas|moře a ostrovy]].

## Doupě Matky žhavců

Každý svět s kobkami má jedno doupě, velkou jeskyni v úrovni lávy kolem lávového jezera, kde spí boss hry. Ukazuje k němu [[DepthsCompass]]. Viz [[guide:ember-mother|Matka žhavců]].

## Jak stavby najít

Napiš /locate a název a dozvíš se, kde je ta nejbližší (viz [[guide:commands|příkazy]]):

| Stavba | Příkaz |
|---|---|
| Vesnice | /locate village |
| Ruina | /locate ruin |
| Krypta | /locate crypt |
| Svatyně | /locate sanctuary |
| Zasypaný chrám | /locate temple |
| Padlá pevnost | /locate fortress |
| Potopené město | /locate sunken_city |
| Vrak lodi | /locate shipwreck |
| Zatopené městečko | /locate drowned_town |
| Hřbitov lodí | /locate ship_graveyard |

Bez příkazů se vydej na průzkum: vesnice se přidá mezi tvoje body na mapě, když se k ní dostaneš na 48 bloků, kobka na 8 a doupě na 40. Kartograf navíc prodává cestu k nejbližší kobce a řekne ti i o nejbližší velké stavbě, pokud o nějaké do 2048 bloků ví. /locate hledá velkou stavbu až do 4096 bloků.

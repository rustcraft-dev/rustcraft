module: rustcraft:magic
# Runy

Éterové runy jsou kamenné destičky s vyrytým zářícím glyfem. Dej si jednu do aktivního políčka doplňku v inventáři a klávesou doplňku (V) sešleš její kouzlo: krok vzduchem, sloup světla, který tě zvedne, nebo most ze světla nad prázdnem. V ruce runa nedělá nic: pravé tlačítko ji dá do aktivního políčka, pokud je volné. Runa je doplněk: nikdy se neopotřebuje a mezi dvěma sesláními chvíli odpočívá, což ukazuje její políčko vedle lišty.

## Éterové střepy

Každá runa i [[LightTether]] se vyrábí z [[EtherShard|éterových střepů]]: čtyři [[CrystalShard|krystalové střepy]] kolem [[Feather|pera]] dají dva. Krystalové střepy dává [[Glowcrystal]] v krystalových jeskyních.

{{recipe EtherShard}}

## Tři runy

| Runa | Co dělá | Odpočinek |
|---|---|---|
| [[EtherStepRune]] | V mžiku tě přenese o 5 bloků ve směru pohledu | 1,2 s |
| [[RisingColumnRune]] | Vztyčí ti u nohou na 6 sekund sloup světla | 10 s |
| [[EtherBridgeRune]] | 5 sekund ti nad prázdnem pokládá pod nohy desky světla | 8 s |

### Runa éterového kroku

{{recipe EtherStepRune}}

- Přeneseš se o 5 bloků tam, kam se díváš, i nahoru a dolů, a rychlost ti zůstane: krok z pádu padá dál, krok z běhu běží dál.
- Před zdí se zastaví a nikdy neprojde portálem. Těsně u zdi se runa nesešle a neodpočívá.
- Podržením klávesy ji sešleš jen jednou: pro další krok ji stiskni znovu.
- Krok dolů se počítá do výšky pádu; krok nahoru z ní nic neubere.

### Runa stoupajícího sloupu

{{recipe RisingColumnRune}}

- Sloup stojí tam, kde ho sešleš, je 2 bloky široký do všech stran a 20 vysoký, trvá 6 sekund a směrem nahoru se vytrácí.
- Když do něj vejdeš, zvedá tě asi 6 bloků za sekundu. Plížením pomalu klesáš. Pád v něm nikdy nebolí.
- Když do něj vplachtíš, zvedne tě jako termika a vrátí křídlům jejich mávnutí.
- Tvým sloupem se může svézt kdokoli, nejen ty.

### Runa éterového mostu

{{recipe EtherBridgeRune}}

- 5 sekund se ti všude, kudy jdeš nad prázdnem, pokládá pod nohy deska světla, ve výšce, ze které jsi most seslal: vykroč nad rokli a udrží tě.
- Každá deska zmizí 3 sekundy poté, co z ní sejdeš. Dokud na ní stojíš, zůstává.
- Skokem dopadneš zase na most; deska se nikdy nepoloží do bloku, jen do vzduchu.
- Desky nejde vytěžit ani sebrat a žádné uložení si je nepamatuje.

## Světelné poutko

{{recipe LightTether}}

[[ChainGrapple]] přetvořený ze světla. Nosí se v aktivním políčku, hází a používá se stejně, klávesou doplňku (viz [[guide:controls|ovládání]]) a podle stejných pravidel, ale jeho paprsek se zachytí až na **28 bloků**, řetěz jen na 18. Přitahuje stejně rychle jako řetěz.

## Dobré vědět

- Sloup i most stojí podle směru nahoru, který platí ve světě: v tahu [[GravityCrystal|gravitačního krystalu]] se nesešlou a neodpočívají. Éterový krok funguje v jakémkoli tahu.
- Když létáš v tvořivém režimu, žádná runa se nesešle.
- Servery a hry oficiální sítě mohou runy vypnout: pravidlo *blinking* příkazu */gamerule*, viz [[guide:commands|příkazy]]. Už seslaný sloup nebo most doběhne.

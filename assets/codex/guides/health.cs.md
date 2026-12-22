# Zdraví a hlad

V přežití máš **10 srdcí** (20 bodů zdraví) a **10 stehýnek** jídla (20 bodů). Zdraví ti vrací jídlo a to zase pomalu ubývá vším, co děláš. V tvořivém režimu ti nic neublíží a nikdy nemáš hlad.

## Zdraví

Zdraví se vrací samo, **1 bod každé 4 sekundy**, ale jen když máš jídla **18 nebo víc** (9 plných stehýnek). Každý takto vyléčený bod stojí 6 vyčerpání, takže plný ukazatel jídla nejrychleji vyprázdní právě léčení. Pod 18 tě vyléčí už jen lektvary a efekty jídla.

- [[HealingPotion]] vrátí hned 4 body za úroveň; [[RegenerationPotion]] léčí postupně.
- [[FishChowder]] dá efekt [[effect:Regeneration]] II na 10 s, [[GrilledGlowfin]] [[effect:Regeneration]] I na 8 s. Viz [[page:effects|stavové efekty]].

### Nezranitelnost

Po zásahu tě další **0,5 sekundy** nic nezraní. Prázdnota, vyhladovění a jed nečekají: zraní tě i tehdy.

## Hlad

Hlad má dvě části. **Jídlo** je řada stehýnek, kterou vidíš. **Nasycení** je skrytá zásoba navíc, která se spotřebuje jako první. Začínáš, a po oživení pokračuješ, s plným jídlem a nasycením 5.

Námaha se sčítá jako **vyčerpání**. Každá 4 vyčerpání seberou 1 bod nasycení, a když nasycení dojde, 1 bod jídla.

| Co děláš | Vyčerpání |
|---|---:|
| Sprint po zemi | 0,1 za blok |
| Pohyb ve vodě nebo v lávě | 0,01 za blok |
| Skok | 0,05 |
| Skok při sprintu | 0,2 |
| Rozbití bloku | 0,005 |
| Úder, který zasáhne tvora | 0,1 |
| Utržené poškození | 0,1 za zásah |
| Vyléčení 1 bodu zdraví | 6 |

Chůze nestojí nic a létání taky ne. Sprint na 40 bloků stojí jeden bod nasycení nebo jídla.

### Sprint a vyhladovění

- Na sprint potřebuješ **jídlo 7 nebo víc**: při 6 a méně (3 stehýnka) to nejde.
- **Úplně bez jídla** hladovíš: 1 poškození každé 4 sekundy. Hlad tě **může zabít**.

## Jak jíst

Vezmi jídlo do ruky a drž tlačítko použití (pravé tlačítko) 1,6 sekundy: každé použití sní jeden kus. Když pustíš dřív, nesníš nic.

- S plným ukazatelem jídla jíst nemůžeš, pokud jídlo nedává i nějaký efekt.
- Jídlo se doplní nejvýš na 20. Nasycení roste taky, ale nikdy nad jídlo: jez, až ti ukazatel klesne, a využiješ ho celé.
- Polévky a dušené maso, třeba [[MushroomSoup]], ti vrátí [[Bowl|misku]].
- [[MilkBucket]] zruší všechny stavové efekty a vrátí [[Bucket]]. Když žádný efekt nemáš, vypít nejde.

Kolik které jídlo doplní, najdeš na stránce [[page:food|jídlo]].

## Pády

Pád z 3 bloků a méně neublíží. Nad to dostaneš **1 bod za blok**, zaokrouhleno na nejbližší blok, takže pád z 23 bloků tě zabije i s plným zdravím. Zbroj dopad nezmírní. V Průsmyku bolí pád dvaapůlkrát víc: zabije 12 bloků.

{{table health.falls | Pád (bloky) | Poškození | Srdce | Všech 10}}

- Dopad do vody, šplhání po [[Ladder|žebříku]] nebo létání počítání pádu vynuluje.
- Jízda na koni ([[mob:Horse]]) ubere z pádu 3 bloky.
- Zvířata a nepřátelští tvorové si pádem ublíží stejně jako ty, jen [[mob:Cat]] a [[mob:Chicken]] ne. Jízdní zvíře dostane stejné poškození jako ty.
- S [[KneePads|Chrániči kolen]] tě Skluz / kotoul stisknutý přesně při dopadu, o chlup dřív nebo později, **překulí** vpřed: bloky nad bezpečné 3 se počítají napůl a kotoul promění část pádu v rychlost. Viz [[guide:controls|Ovládání]].
- Smrtelný pád do 3 sekund po zásahu tvorem se připíše tomu tvorovi: „tě shodil z okraje“.

## Vzduch a utonutí

Dech zadržíš na **15 sekund**, ukazuje je 10 bublin po 1,5 s. Vzduch ubývá, jen když máš ve vodě nebo v lávě *oči*, a po nadechnutí se za 2,5 s vrátí. Bez vzduchu dostáváš **2 poškození každou sekundu**.

S [[WaterBreathingPotion|Lektvarem dýchání pod vodou]] vzduch neubývá. Plížení ti sníží oči, takže se můžeš dostat hlavou pod hladinu, nad kterou bys jinak dýchal.

## Oheň, láva a magma

| Zdroj | Poškození | Hoření potom |
|---|---|---|
| Dotyk ohně | 1 hned, pak 1 každou sekundu, dokud hoříš | Aspoň 4 s |
| Láva | 4 hned, pak 4 každých 0,5 s, dokud v ní jsi | Aspoň 15 s |
| [[Magma]] | Jako dotyk ohně, dokud na ní stojíš a neplížíš se | Aspoň 4 s |

- Láva tě navíc zpomalí na 30 % rychlosti.
- Dotyk vody oheň uhasí a stejně tak déšť na hlavu pod širým nebem. Dokud jsi v lávě, nefunguje ani jedno.
- Poškození ohněm a lávou zbroj zmírní.
- S [[FireResistancePotion|Lektvarem odolnosti vůči ohni]] ti oheň, láva ani magma neublíží.

## Prázdnota

Pád pod **Y -114**, 50 bloků pod dno světa, tě v přežití hned zabije, ať máš zdraví a zbroj jakékoli. V tvořivém režimu tě hra prostě vrátí na spawn světa.

## Smrt

Obrazovka smrti řekne, co tě zabilo:

| Příčina | Zpráva |
|---|---|
| Pád | Dopadl jsi na zem příliš tvrdě |
| Pád do 3 s po zásahu tvorem | … tě shodil z okraje |
| Tvor | Dostal tě … |
| Šíp | Zastřelil tě …, nebo Dostal tě šíp |
| Oheň nebo hoření | Shořel jsi |
| Láva | Zkusil jsi plavat v lávě |
| Bez vzduchu | Došel ti vzduch |
| Bez jídla | Umřel jsi hlady |
| Prázdnota | Vypadl jsi ze světa |

Samotný jed nikdy nezabije: zastaví se na 1 bodu zdraví.

### Co upustíš

- Všechno, co neseš: každé políčko inventáře, zbroj, výrobní mřížku i hromádku na kurzoru. Leží to tam, kde jsi umřel, **5 minut** a pak zmizí.
- Přijdeš o všechny zkušenosti. Kulička v hodnotě **poloviny z nich**, nejvýš 400 bodů, zůstane na místě smrti.
- Místo tvé smrti se na mapě označí bodem.
- V tvořivém režimu neupustíš nic.

## Oživení a spacák

Vrátíš se s plným zdravím, plným jídlem, nasycením 5 a plným vzduchem, už nehoříš a nemáš žádné stavové efekty.

Oživíš se u svého [[Bedroll|spacáku]], pokud jsi nějaký použil, jinak na spawnu světa. Spacák je postel dlouhá dva bloky, polštář je na vzdálenějším konci. Když ho ve dne nebo v noci použiješ, nastavíš si u něj místo oživení („Místo oživení nastaveno“). Pokud ho mezitím někdo rozbil, vrátíš se na spawn světa a hra ti to řekne.

V noci nebo za bouřky tě použití spacáku i uloží ke spánku, pokud není poblízku příšera nebo v něm nespí jiný hráč, a obrazovka se při usínání zatmí. Skokem nebo plížením vstaneš před ránem; zranění tě probudí taky. Jakmile spí všichni živí připojení hráči, čas se posune na východ slunce, bouřka se rozplyne a všichni vstanou vedle svých postelí. Prospaná noc se do úspěchu „Za úsvitu stále tady“ nepočítá.

## Tipy

- Před bojem měj jídlo na 18 nebo výš, jinak se mezi údery nevyléčíš.
- Pečené maso zasytí mnohem víc než syrové: upeč ho v [[page:smelting|peci]].
- Do hluboké jámy raději neskákej: vylij do ní vodu nebo slez po žebříku. O zbroji viz také [[guide:combat|boj]], o lávových jezerech [[guide:depths|hlubiny]].

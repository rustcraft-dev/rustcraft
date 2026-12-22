module: rustcraft:portals
# Portálová pistole

[[PortalGun]] otevírá dva portály, modrý a oranžový: vejdeš do jednoho a vyjdeš z druhého, rychlost ti zůstane a je skrz ně vidět. Tlačítko útoku střílí modrý portál, tlačítko použití oranžový.

{{recipe PortalGun}}

## Kde se portál otevře

Portál je 2 bloky široký a 3 vysoký, na zdi, podlaze nebo stropě. Všech 6 buněk zdi pod ním musí být pevné plné bloky (ne sklo, listí ani obložení odolné proti portálům) a v 6 buňkách před ním nesmí být nic pevného. Když se jeho zeď změní, portál se zavře. Další výstřel stejné barvy portál přesune.

## Blízké a daleké výstřely

- **Blízko**: blok do 128 bloků zasáhneš hned, jak zamíříš.
- **Daleko**: za 128 bloky letí výstřel dál, podle délky 0,4 až 4 sekundy, k čemukoli, co vidíš: k hoře na obzoru, k planetě na obloze, k Zemi viděné z měsíce. Když v místě dopadu není na zasažené stěně pro portál místo, přichytí se na nejbližší podlahu nebo zeď do 8 bloků. Zaměřený blok je obtažený tak daleko, jak je svět kolem tebe načtený.
- Daleký výstřel, který žádný portál neotevře, nad lištou řekne proč: shořel ve slunci, nebylo tam místo, svět tam nebyl připravený, místo je chráněné, nebo pistole neměla náboj.

## Náboje

V přežití stojí každý daleký výstřel jeden náboj pistole; blízké výstřely jsou zdarma a v tvořivém režimu jsou zdarma všechny.

- Pistole pojme 8 nábojů, ukazuje je proužek pod ní v políčku a její popisek. Právě vyrobená nemá žádný.
- Nabiješ ji výstřelem do [[Battery|baterie]] na dosah ruky: pistole se zapojí a vezme si tolik nábojů, kolik energie baterie zaplatí, 50 kJ za náboj, a žádný portál tam neotevře. Plná baterie naplní prázdnou pistoli. Jak baterie nabít, najdeš v průvodci [[guide:electricity|elektřina]].
- Náboje zůstávají v pistoli, ať jde kamkoli, a ukládají se s ní.

## Mezi světy

Portál může stát v jiném světě než jeho dvojče: na planetě a na Zemi, na Měsíci a na planetách jeho oblohy. Vidíš skrz něj ten svět takový, jaký tam je, s jeho oblohou, sluncem i nocí, a projdeš do něj, pod jeho váhu a do jeho vzduchu. Projdou i tvorové a odhozené předměty; vozidla se zastaví o zeď portálu. Okolí tvých portálů zůstává načtené, i když jsi pryč.

## Dobré vědět

- Daleký výstřel hráče, který není operátor, neotevře portál do 16 bloků od spawnu serveru.
- Hra, ve které hráči smějí stavět jen ve svých zónách, tam drží i jejich daleké výstřely.
- Jak daleko daleké výstřely doletí, určuje pravidlo *portal_gun_reach* příkazu */gamerule* (0, výchozí, bez omezení; 128 jen blízké výstřely), viz [[guide:commands|příkazy]]. Hry oficiální sítě drží pistoli jen nablízko, pokud hra neříká jinak.

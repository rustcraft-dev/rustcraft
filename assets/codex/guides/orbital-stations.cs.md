module: space
# Orbitální stanice

Stanice je základna, která obíhá Zemi. Postav ji v otevřeném vesmíru, vysoko nad zemí, z kterýchkoli bloků hry; založ ji [[OrbitalCore|orbitálním jádrem]] a od té chvíle putuje po své oběžné dráze se vším, co v ní je, zatímco ty žiješ na palubě. O vzduchu a skafandru čti v průvodci [[guide:living-in-space|Život ve vesmíru]].

## Založení stanice

1. Vyrob na zemi [[OrbitalCore|orbitální jádro]]: železo, sklo a měď.
2. Vydej se do otevřeného vesmíru, za Voûte a před prstenec asteroidů, a stav tam. Všechno, co ve stanici chceš, se musí dotýkat jádra, stěnou ke stěně, přes ostatní bloky: zdi, podlahy, truhly, stroje.
3. Klikni na jádro pravým tlačítkem. Obrazovka **Založit stanici** se zeptá na název a oběžnou dráhu a u každé dráhy řekne, jak dlouho trvá oběh, jak rychle stanice letí a jak velkou část každého oběhu stráví ve stínu Země.
4. Stiskni **Založit**. Každý blok spojený s jádrem se stane součástí stanice, i s tím, co je v truhlách, pecích a bateriích. Ty, ostatní hráči kolem i lodě vedle letíte s ní, rychlostí, jakou jste měli: jako by se nic nepohnulo, ale teď jsi na palubě.

Stanice pojme až 50 000 bloků, do 256 bloků od jádra na každou stranu. Když ji založit nejde, obrazovka řekne proč: moc blízko země, moc blízko prstence nebo planety, mimo otevřený vesmír, nebo příliš velká.

## Tři oběžné dráhy

- **Nízká**: kružnice kolem Země přes místo, kde jsi ji založil, blízko roviny rovníku. Čím níž stanice je, tím kratší má oběh.
- **Polární**: kružnice přes stejné místo, která vede nad oběma póly: vidí pod sebou projít celou Zemi.
- **Stacionární**: stanice se otáčí se Zemí a zůstává nad stejným místem povrchu, v jakékoli výšce. Nad Zemí, která se neotáčí, stojí na místě.

Podíl stínu je důležitý pro [[SolarPanel|solární panely]]: stanice ve stínu Země z nich nedostává nic. Překlenou ho baterie.

## Život na palubě

Uvnitř je stanice obyčejný svět: truhly, pece, plodiny, energie, signál i režim Architekt fungují jako na zemi. Nic neváží a není tu vzduch, jako všude v otevřeném vesmíru: utěsni místnosti a naplň je, venku nos skafandr a létej s jetpackem. Země a slunce se při letu stanice pohybují kolem: na většině drah zakryje Země slunce na část každého oběhu.

Rozbití jádra stanici nezruší: na své dráze zůstane.

## Váha na palubě: generátor gravitace

[[GravityGenerator|Generátor gravitace]] dá utěsněné místnosti váhu jako na zemi. Vyrob ho ze železa, mědi a [[Battery|baterie]], dej ho do zdi místnosti čelem dovnitř a napájej ho.

- Jeho váha táhne vždycky dolů, ať stanice letí kamkoli: stav podlahy, ne zdi, na kterých bys stál.
- Odebírá 2 kW na každých 1 000 buněk místnosti. Když dostává málo, váží se v místnosti úměrně méně; bez napájení nic.
- Místnost musí být utěsněná: otevři dveře nebo rozbij zeď a dokud ji zase neuzavřeš, neváží se v ní nic. Ve stanici může mít místnost až 32 768 buněk, osmkrát víc než na zemi nebo v otevřeném vesmíru: sál, hangár.
- [[GravityCrystal|Gravitační krystal]] poblíž má pořád přednost. Cítí ji hráči, zvířata i odhozené předměty; když vážíš méně než na zemi, HUD ukazuje kolik.

## Hangáry

Hangár pouští lodě dovnitř a ven a neztratí přitom vzduch.

- **Hangárové panely** ([[HangarPanel|hangárový panel]]) tvoří jeho vrata. Panely spojené stěnou ke stěně jsou jedna vrata jakékoli velikosti, až 1 024 panelů. Signál na kterémkoli z nich, páka, tlačítko nebo drát, je zatáhne všechny najednou: zatažený panel je úzký rám, kterým projdou hráči, lodě i vzduch. Když signál skončí, vrata se vrátí, ale nikdy na hráče nebo loď: počkají, až bude volno.
- **Vzduchové clony** ([[HangarCurtain|vzduchová clona]]) drží vzduch. Připoj je k elektrické síti jako každý stroj: napájený blok je slabá světelná plocha, která drží vzduch v místnosti, zatímco hráči, lodě a předměty jí projdou. Bez energie nebo zastavená signálem je clona jen otvor. Každý blok odebírá 100 W.

Polož stěnu z clon hned za vrata: otevři panely a hangár si vzduch podrží, i když clonou proletí loď. Zavři je, než dojde energie.

## Vlákno

Stálá stanice visí celý den nad stejným místem povrchu: spojit je může kabel, Vlákno, které je vidět ze země, z vesmíru i ze stanice.

- Polož [[OrbitalAnchor|orbitální kotvu]] dovnitř stálé stanice a [[GroundAnchor|pozemní kotvu]] na zem přímo pod ni, do 32 bloků vodorovně od místa, nad kterým visí. Začít můžeš kteroukoli z nich: druhá položená kabel napne, čáru světla od země ke stanici.
- Pozemní kotva potřebuje volnou oblohu: žádný blok nad sebou až po vrchol světa, protože kabel vede rovně vzhůru vzduchem. Drží jen na povrchu Země, ne na obloze ani v jiném světě.
- Stanice má jedno vlákno a pozemní kotva jednu stanici. Stanice, která Zemi obíhá, žádné nemá: její kabel by smýkal po zemi.
- Pozemní kotva položená tam, kde žádná stálá stanice nevisí, řekne, kde visí ta nejbližší. Rozbij kteroukoli kotvu a vlákno je pryč, dokud ji znovu nepoložíš.
- Orbitální kotva stojí celý kabel: orbitální jádro, diamantové bloky a železné bloky.

Napnutý kabel vozí:

- Klikni pravým tlačítkem na kteroukoli kotvu a kabina vystoupá po Vlákně ke stanici, nebo po něm sjede na zem, asi za půl minuty, nebem i vesmírem a bez načítací obrazovky. Hráči, kteří stojí na kotvě nebo hned vedle ní, jedou s tebou, až pět v jedné kabině.
- Nikdo nevystoupí v půlce: kabina tě drží a dává ti vzduch. Zpomalí tam, kde obloha přechází ve vesmír, a při příjezdu, a každého bez zranění vysadí vedle kotvy na druhém konci, nebo na ni, když vedle není na čem stát.
- [[ThreadDock|Nástupiště Vlákna]] položené ke kotvě (blok k ní přiložíš při plížení) je truhla ze dvou částí. Co je v horních dvou řadách, putuje po Vlákně, až 64 předmětů za sekundu, do poslední řady nástupišť u kotvy na druhém konci a tam zůstane: z téhle řady se nic neposílá zpátky. Když je nástupiště na druhém konci plné nebo tam žádné není, náklad čeká.

## Cesta zpátky

Ze stanice odletíš jetpackem nebo lodí dost daleko od jejích bloků: jsi zpátky v otevřeném vesmíru a pořád se pohybuješ se stanicí. Odtud sestup na Zemi jako z každé cesty do vesmíru. Ke stanici se vrátíš tak, že k ní doletíš jako k lodi: jakmile jsi u ní blízko, jsi zase na palubě.

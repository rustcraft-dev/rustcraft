module: rustcraft:electricity
# Elektřina

Elektřina přenáší energii ze strojů, které ji vyrábějí, ke strojům, které ji spotřebují. Spaluj palivo ve [[CombustionGenerator|spalovacím generátoru]], nebo ji ber ze slunce, větru, vody a bouřek; veď ke strojům [[PowerCable|napájecí kabely]]; co zbude, uchovej v [[Battery|bateriích]]. Díky ní [[InductionFurnace|indukční pece]] taví bez vlastního paliva, [[Drill|vrták]] vykope šachtu až na dno světa a [[TeslaCoil|Teslova cívka]] ti v noci hlídá základnu.

Výkon se počítá ve wattech (W): kolik stroj každou sekundu vyrobí nebo spotřebuje. Energie se počítá v joulech (J): kolik je v baterii. Velké hodnoty mají předponu: 1 kW je 1000 W, 1 kJ je 1000 J. Stroj s 1 kW spotřebuje za sekundu běhu 1 kJ.

Většina strojů se vyrábí s [[CopperCoil|měděnou cívkou]], osmi měděnými dráty kolem železného ingotu.

{{recipe CopperCoil}}

## Sítě

- Elektrické bloky, které se dotýkají stěnou, jsou spojené: kabel s kabelem, kabel se strojem, stroj se strojem. Žádný směr se nedá splést.
- Všechny vzájemně spojené bloky tvoří síť. Síť v každé chvíli rozdělí to, co její zdroje vyrobí, mezi spotřebiče.
- Nejdřív dávají slunce, vítr a voda, zadarmo. Generátory spalují jen na zbytek a na nabíjení baterií.
- Co spotřebiče nevyužijí, nabíjí baterie. Když zdroje nestačí, rozdíl doplní baterie.
- Když nestačí ani baterie, dostane každý spotřebič stejný podíl toho, co žádá, a pracuje o to pomaleji: síť má *nedostatek energie*.
- Volná energie, kterou žádný spotřebič nevyužije a žádná baterie nevezme, se ztratí: turbína se točí i tak.
- Kabel svítí, dokud jeho sítí proudí energie.
- Síť může být hodně velká, ale ne nekonečná: nad 32 768 bloků v ní neproudí vůbec nic.
- Kvůli chybě v zapojení nic nevybuchne, neshoří ani se nerozbije.

{{recipe PowerCable}}

## Zdroje

### Spalovací generátor

[[CombustionGenerator]] (1,5 kW): spálí každé palivo do pece. Otevři ho (pravé tlačítko) a dej palivo do jeho políčka, nebo ho nech plnit [[Funnel|trychtýřem]] z boku; trychtýř nad ním mu nedá nic. Palivo dá 20 J za každý tick, který by hořelo v peci: jedno [[Coal|uhlí]] má 32 kJ, tedy asi 21 sekund na plný výkon. Generátor spaluje jen na energii, kterou jeho síť využije, takže jedno uhlí roztaví v indukční peci stejně předmětů jako v obyčejné (8), jen rychleji. Při hoření svítí a kouří.

{{recipe CombustionGenerator}}

### Solární panel

[[SolarPanel]] (150 W): vyrábí energii z denního světla: v poledne plný výkon, ráno a večer méně, v noci nic. Déšť ho sníží na polovinu, bouřka na čtvrtinu. Potřebuje volnou oblohu: žádný blok nad sebou, ani sklo. Oblohu kontroluje každých 5 sekund. Šest panelů utáhne v poledne indukční pec.

V [[guide:space|Prázdnotě]], nad y 1 500, je slunce nejsilnější: panel, který vidí oblohu, dává dvojnásobek poledního výkonu, 300 W, za každého počasí, dokud ho nestíní planeta. Blízko Slunce dává víc, daleko od něj méně.

{{recipe SolarPanel}}

### Větrná turbína

[[WindTurbine]] (1,2 kW): vyrábí energii z větru, který sílí s výškou: ve výšce moře (y 62) nebo níž nic, 64 bloků nad mořem (y 126) a výš všechno, na půli cesty polovinu. Kolik tam dostane, určuje počasí: 60 % výkonu za jasna, 90 % za deště, 120 % za bouřky. Pomalé poryvy to během půl minuty posouvají o 20 % nahoru nebo dolů.

Její rotor se točí před stěnou, která se na tebe dívala při pokládání: kruh o poloměru 3 bloky, 7 bloků napříč bez rohů, kolem buňky před tou stěnou. Nech ten kruh volný, bez bloků i bez kruhu jiné turbíny: dvě turbíny vedle sebe potřebují 7 bloků od jedné ke druhé. Jinak se rotor nemůže točit: turbína ukazuje jen střed, nic nevyrábí a hlásí *Zablokováno*. Svůj kruh kontroluje každé 2 sekundy.

{{recipe WindTurbine}}

### Vodní kolo

[[WaterWheel]] (až 1,28 kW): vyrábí energii z tekoucí vody. Osa míří tam, kde jsi stál při pokládání, a kolo o průměru 3 bloky stojí napříč k ní: jeho lopatky se noří do 8 buněk kolem bloku kola, v jeho rovině. Každá buňka s tekoucí vodou má jeden bod, s padající vodou dva; stojatá voda, pramen, nemá nic. Bod dává 80 W, takže padající voda ve všech osmi buňkách dá 1,28 kW. Vodu kontroluje každé 2 sekundy.

{{recipe WaterWheel}}

### Hromosvod

[[LightningRod]] (500 kJ za úder): chytá blesky. Za bouřky dopadne blesk vylosovaný do 64 bloků od hromosvodu, který vidí oblohu, na nejbližší takový hromosvod (viz [[guide:weather|počasí]]). Jeho 500 kJ jde naráz do baterií v síti hromosvodu, nad 2 kW, které baterie bere jinak, až do jejich kapacity; zbytek se ztratí. Jeden úder naplní baterii a čtvrtinu další: připoj k hromosvodu dvě. Po úderu je hromosvod 5 sekund rozžhavený. Hromosvod s blokem nad sebou nebo takový, který dostává signál, nic nechytí.

{{recipe LightningRod}}

## Úložiště

[[Battery]] (400 kJ): přijímá i dává až 2 kW. Na přední straně čtyřmi dílky ukazuje, jak je plná. Plná utáhne indukční pec asi 8 minut. Když ji rozbiješ, o náboj přijde.

{{recipe Battery}}

## Stroje

### Indukční pec

[[InductionFurnace]] (800 W): pec bez paliva. Na plný výkon roztaví předmět za 5 sekund a 4 kJ, dvakrát rychleji než pec; při nedostatku energie zpomalí. Okno má stejné jako pec, jen s ukazatelem energie místo paliva. Trychtýř nad ní ji plní a trychtýř pod ní vyprazdňuje, jako u pece; trychtýř z boku jí nedá nic. Při práci svítí.

{{recipe InductionFurnace}}

### Vrták

[[Drill]] (2 kW): kope pod sebou sloup 3×3, vrstvu po vrstvě, až na dno světa. V každé vrstvě vykope nejdřív osm buněk kolem středu, od severu po směru hodinových ručiček, pak střed, kam před sestupem položí vrtnou trubku. Blok stojí 1 kJ a k tomu 1,5 kJ za bod své tvrdosti: hlína 1,75 kJ, kámen 3,25 kJ, tedy sekundu a půl na plný výkon. Vrstva kamene zabere asi 15 sekund.

Co vykope, jde do kontejneru na vrtáku, jinak do některého vedle něj: na severu, východě, jihu a pak na západě. Když tam žádný není, padá to na vrták. Rozbij vrták a jeho trubka zmizí s ním; trubka není předmět a nic z ní nevypadne.

Nikdy nekope vrstvu, kterou nemůže vykopat celou. Zastaví se a řekne proč:

- když jsou všechny jeho kontejnery plné: *Plné*;
- u vody, lávy nebo bloku pod vodou: *Zatopeno*;
- u bloku, který nic nerozbije, jako podloží nebo obsidián: *Nerozbitný blok*;
- u bloku, který něco obsahuje, jako truhla, pec nebo elektrický stroj: *Narazilo na kontejner*;
- na místě, které nesmí rozbít výbuch, třeba v chráněné oblasti modu, u portálu nebo kdekoli ve světě, kde výbuchy bloky nerozbíjejí: *Odstíněno*;
- na dně světa: *Dosaženo dna*.

Operátor může vrtáky zakázat: ve světě s vypnutým pravidlem *drilling* (*/gamerule drilling false*) vrták nic nekope a neřekne si o energii: *Zakázáno pravidlem*.

{{recipe Drill}}

### Teslova cívka

[[TeslaCoil]] (2 kW): hlídá základnu. Nabíjí si zásobu 2 kJ, z prázdna za sekundu. Nabitá nejvýš jednou za sekundu zasáhne nejbližšího nepřátelského tvora, kterého vidí do 8 bloků od svého vrcholu: oblouk za 6 poškození (3 srdce) a malé odstrčení, na které zásobu spotřebuje. Nikdy nezasáhne hráče, vesničana, ochočeného tvora, bosse ani strážce.

{{recipe TeslaCoil}}

## Vedení energie na dálku

### Sloupy a nadzemní vedení

[[PowerPole|Sloup vedení]] vede energii jako kabel a nese nadzemní vedení. Vezmi [[WireSpool|cívku drátu]] a použij ji na jeden sloup a pak na druhý: visí mezi nimi vedení a jejich sítě jsou spojené, jako by se dotýkaly. Každé vedení stojí jednu cívku.

- Oba sloupy můžou být od sebe až 32 bloků a vedení nesmí stát v cestě nic pevného.
- Sloup unese nejvýš 4 vedení. Dva sloupy, které se dotýkají, už spojené jsou.
- Použij cívku na dva sloupy, které spojuje vedení, a vedení se sundá: cívka se ti vrátí.
- Rozbij sloup a jeho vedení spadnou, z každého vypadne jeho cívka.
- Vedení přenáší energii, dokud jsou načtené chunky obou sloupů.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Jističe

Zavřený [[Breaker]] vede energii jako kabel. Použitím (pravé tlačítko) ho otevřeš nebo zavřeš. Signál ho otevře, dokud trvá; když skončí, jistič se zase zavře, pokud jsi ho neotevřel rukou. Dokud ho drží otevřený signál, použití jen zruší otevření rukou. Otevřený jistič nic nespojuje: rozdělí síť na dvě a každá strana běží sama. Dej jeden mezi část základny a zbytek a páka vedle něj tu část vypne.

{{recipe Breaker}}

## Signál

Elektřina a signál spolupracují:

- Zdroj nebo stroj, který dostává signál, se zastaví: generátor přestane spalovat, panel, turbína nebo kolo nic nevyrábí, hromosvod nechytá blesky, indukční pec netaví, vrták nekope a Teslova cívka se nenabíjí ani neútočí. [[Lever|Páka]] vedle generátoru ho vypne.
- Jistič, který dostane signál, se otevře.
- Baterie se nezastaví. [[Gauge|Měřič signálu]] s baterií za sebou čte, jak je plná, stejně jako u truhly: 0, když je prázdná, až 15, když je plná.

## Multimetr

Vezmi do ruky [[Multimeter]] a zamiř na elektrický blok na dosah: karta vpravo nahoře ukáže, co naměří.

- Stroj: co to je, co dělá, výkon, který dává (+) nebo bere (-), a energii, kterou má.
- Jeho síť: vyrobený, požadovaný a dodaný výkon, uloženou energii z toho, co baterie pojmou, pokrytí (jaký podíl požadovaného se dodal) a kolik má zdrojů, úložišť, spotřebičů a vodičů.
- Graf posledních 30 sekund: sloupce toho, co se vyrobilo, a značky toho, co se požadovalo.

{{recipe Multimeter}}

## Na palubě

[[guide:vehicles|Vozidlo]] má vlastní sítě. Jeho elektrické bloky, které se dotýkají, jsou spojené jako ve světě a běží, když pluje, jede nebo letí: kabely, jističe, baterie, solární panely, spalovací generátory a díly níže. Sítě vozidla se nikdy nespojí se sítěmi světa ani jiného vozidla, ani když se jejich kabely dotýkají: energii přenese jen lodní zástrčka, jedním směrem, z břehu na loď.

- Větrné turbíny, vodní kola, hromosvody, vrtáky, Teslovy cívky, indukční pece, regenerátory vzduchu a břehové zásuvky potřebují svět kolem sebe: na vozidle nic nedělají a hlásí *Ne na vozidlech*. Cívka drátu tam žádné vedení nenatáhne.
- Solární panel na palubě potřebuje nad sebou oblohu, na vozidle i ve světě. Když se vozidlo naklání, dává méně, a vzhůru nohama nic; v Prázdnotě dvojnásobek poledního výkonu, ať je vozidlo natočené jakkoli, a ve stínu planety nic.
- [[CombustionGenerator|Spalovací generátor]] na palubě spaluje z nádrže vozidla, tedy palivo jeho motorů, a ne z vlastního políčka: použij na něj palivo (pravé tlačítko) a jde do nádrže, jako u motoru. Když vozidlo řídí hráč v tvořivém režimu, nespaluje nic.
- Baterie na palubě si při uložení světa nechají náboj a baterie utržená při havárii si nechá ten svůj.
- Vozidlo, které je celé tam, kde svět není načtený, stojí, a jeho sítě také.

### Elektromotor

[[ElectricMotor]] (1 kW): pohání vrtule a kola jako [[VehicleEngine|motor]], ale energií z paluby místo paliva. Bere tolik, kolik pohon žádá, nejvýš 1 kW, a naprázdno nebo když brzda drží kola nic; na plný výkon táhne stejně silně jako motor. Když má málo energie, táhne o to slaběji. Motory a elektromotory svou sílu sčítají: nejdřív dávají motory, zbytek elektromotory. Vrtule v Prázdnotě, kde se nemá o co opřít, si neřekne o nic.

{{recipe ElectricMotor}}

### Iontový motor

[[IonThruster]] (3 kW): tlačí vozidlo směrem od svého ústí jen energií, třetinovou silou proti [[VehicleThruster|trysce]], nespaluje palivo ani ergol a nepotřebuje vzduch: v Prázdnotě tlačí stejně jako na zemi. Ze svých 3 kW bere tolik, kolik žádá jeho tah; s málem energie tlačí slaběji. Je slabý a dělaný na plavbu Prázdnotou bez ergolu, na slunce ze svých panelů: start nech na [[RocketNozzle|raketových tryskách]]. Při tahu jeho proud svítí azurově.

{{recipe IonThruster}}

### Lodní zástrčka a břehová zásuvka

[[ShipPlug|Lodní zástrčka]] na vozidle ho nabíjí z [[ShoreSocket|břehové zásuvky]], která stojí ve světě na síti břehu: v doku, na přistávací ploše, na stanici.

- Zásuvku dej tam, kde loď stojí, na síť břehu, a zástrčku na loď tak, aby se její přední strana u uvázané lodi opírala o zásuvku. Zástrčka položená proti bloku míří od něj; zásuvka je při položení čelem k tobě.
- Zástrčka je zapojená, dokud její vozidlo odpočívá: je zakotvené, nebo pomalejší než půl bloku za sekundu. Zapojená vypadne až nad jeden blok za sekundu. Vypojená hlásí *Odpojeno*.
- Energie jde jedním směrem, z břehu na loď: zásuvka odebírá ze své sítě až 4 kW a zástrčka je přes zásobník 8 kJ dává bateriím a strojům na palubě, jako by to byl generátor. Na palubě přichází na řadu po slunci a dřív, než generátory začnou spalovat nádrž. Cestou se nic nevyrobí ani neztratí. Loď s plnými bateriemi neodebírá nic: zásuvka hlásí *Plné*.
- Jedna zásuvka napájí jednu zástrčku. Dokud proudí energie, jejich čela se s cvaknutím rozsvítí. Vypojená zástrčka dá ještě to, co zbylo v jejím zásobníku.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### U kormidla

U kormidla vozidla s bateriemi přidává řádek nad lištou jejich nabití, všech dohromady, nebo řekne, že jsou vybité. S elektromotory nebo iontovými motory na palubě hlásí *Málo energie*, když dostaly méně než polovinu toho, co žádaly: baterie docházejí.

[[Multimeter|Multimetr]] čte bloky vozidla stejně jako bloky světa: zamiř na některý na dosah, z paluby nebo zvenku.

## Co stroj hlásí

| Stav | Význam |
|---|---|
| V provozu | Běží: zdroj dává, stroj dostává všechno, co žádá, kabel nebo jistič přenáší energii. |
| Nečinné | Nemá co dělat: nic k tavení, Teslova cívka nabitá a čekající, zdroj, jehož energii nikdo nepotřebuje, baterie, která nebere ani nedává, hromosvod čekající na blesk. |
| Nedostatek energie | Stroj, který dostává méně, než žádá, a pracuje o to pomaleji. |
| Zastaveno signálem | Dostává signál. |
| Bez paliva | Generátor, který nemá co spalovat. |
| Bez oblohy | Solární panel nebo hromosvod s blokem nad sebou. |
| Noc | Solární panel v noci. |
| Bez větru | Větrná turbína ve výšce moře nebo níž. |
| Zablokováno | Větrná turbína, v jejímž kruhu je blok nebo kruh jiné turbíny. |
| Bez vody | Vodní kolo, které kolem osy nemá tekoucí ani padající vodu. |
| Plné | Baterie, která víc nepojme; vrták s plnými kontejnery; [[AirRegenerator|regenerátor vzduchu]], jehož místnost je plná vzduchu; [[ShoreSocket|břehová zásuvka]], jejíž loď už víc nebere. |
| Zatopeno | Vrták, který narazil na vodu, lávu nebo blok pod vodou. |
| Nerozbitný blok | Vrták, který narazil na blok, který nic nerozbije. |
| Narazilo na kontejner | Vrták, který narazil na blok, který něco obsahuje. |
| Odstíněno | Vrták, který narazil na místo, které nesmí rozbít výbuch. |
| Dosaženo dna | Vrták na dně světa. |
| Nabíjí se | Baterie, která bere energii. |
| Vybíjí se | Baterie, která dává energii. |
| Otevřeno | Otevřený jistič. |
| Nepřipojeno | Nedotýká se žádného jiného elektrického bloku. |
| Síť je příliš velká | Jeho síť překročila limit: nic neproudí. |
| Ne na vozidlech | Větrná turbína, vodní kolo, hromosvod, vrták, Teslova cívka, indukční pec, regenerátor vzduchu nebo břehová zásuvka na vozidle: potřebuje svět kolem sebe a tady nic nedělá. |
| Zakázáno pravidlem | Vrták ve světě s vypnutým pravidlem *drilling*. |
| Neutěsněno | [[AirRegenerator|Regenerátor vzduchu]], který nefouká do žádné utěsněné místnosti: je zazděný, pod širým nebem nebo v místnosti s dírou. O energii si neřekne. |
| Jen na vozidlech | [[ShipPlug|Lodní zástrčka]], [[ElectricMotor|elektromotor]] nebo [[IonThruster|iontový motor]] ve světě: funguje jen na vozidle a tady nic nedělá. |
| Odpojeno | [[ShipPlug|Lodní zástrčka]], jejíž přední strana se neopírá o žádnou [[ShoreSocket|břehovou zásuvku]], nebo zásuvka, o kterou se neopírá žádná zástrčka. Zástrčka je zapojená, jen dokud její vozidlo odpočívá: je zakotvené nebo skoro stojí. |

## Dobré vědět

- Počítají se jen bloky v načtených chuncích: síť, která sahá do nenačteného chunku, běží bez toho, co v něm stojí.
- Tekoucí voda ani láva nikdy nesplaví elektrický blok ani trubku vrtáku: zastaví se o ně jako o zeď.

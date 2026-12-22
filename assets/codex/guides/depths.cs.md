# Hlubiny

Podzemí se dělí na tři stupně, každý těžší než ten nad ním. Čím hlouběji jdeš, tím jsou nepřátelé silnější a početnější a tím lepší věci z nich padají. Když poprvé dorazíš na nový stupeň, ukáže se na obrazovce jeho jméno a získáš [[page:achievements|úspěch]].

## Dva druhy světa

**Nový svět** je hluboký: pod y 0 přechází kámen v šerokámen a sahá až k podloží na y -64. Svět uložený dřív, než přibylo hluboké podzemí, zůstává **mělký**, jak byl vygenerován: podloží na y 0. Stupně, láva a rudy leží v každém z nich v jiných výškách.

| | Nový svět | Starý svět |
|---|---|---|
| Podloží | y -64, nerovné až po -60 | y 0 |
| Nejnižší jeskyně | y -59 | y 6 |
| Lávová jezera | každá jeskyně na y -54 a níž | každá jeskyně na y 10 a níž |
| [[Gloomrock]] | pod y 0, mezi -2 a 0 smíchaný s kamenem | žádný |
| Jeskynní biomy | y 46 až -56 | žádné |

Jeskyně jsou vyhloubené v patrech zhruba 48 bloků od sebe. Pod y 48 se rozšiřují v síně a v novém světě pod y 0 ve velké kaverny. Podloží nejde rozbít. Když spadneš pod y -114, opustíš svět a umřeš.

## Tři stupně

Místo platí za podzemí, jen když je nad ním skutečná zem: voda, listí a rostliny oblohu nezakryjí, takže dno jezera do žádného stupně nepatří.

| Stupeň | Nový svět | Starý svět | Síla nepřátel |
|---|---|---|---:|
| Jeskyně | pod y 50 | pod y 50 | 100 % |
| Hlubiny | pod y 0 | pod y 20 | 150 % |
| Výheň | pod y -40 | pod y 12 | 200 % |

### Co síla mění

Nepřítel si nechá sílu stupně, ve kterém se objevil. Síla násobí, se zaokrouhlením nahoru:

- jeho zdraví, poškození jeho úderů a zkušenosti, které dává;
- kolik nepřátel může být kolem tebe najednou: 10, pak 15, pak 20 do 64 bloků;
- jak často se objevují: jeden pokus každé 2 sekundy v Jeskyních, jeden plus 50 % šance na druhý v Hlubinách, dva ve Výhni;
- kolikrát se losuje kořist, když nepřítele zabiješ: jednou v Jeskyních, jednou plus 50 % šance na dvakrát v Hlubinách, dvakrát ve Výhni;
- kolik stráží může mít [[guide:structures|kobka]].

Navíc může z nepřítele zabitého hluboko padnout něco extra:

| Stupeň | Kořist navíc |
|---|---|
| Jeskyně | žádná |
| Hlubiny | [[IronIngot]], 1 z 8 |
| Výheň | [[GoldIngot]], 1 z 6, a [[Diamond]], 1 z 20 |

### Nepřátelé jeskyní podle stupňů

Zdraví, poškození úderem při normální obtížnosti a zkušenosti:

{{table depths.hostiles | Nepřítel | Jeskyně | Hlubiny | Výheň | {health} zdr. • {damage} pošk. • {xp} zk.}}

Pod střechou a pod y 50 potkáš obvykle [[mob:Gnawer|Hryzaly]] (ve smečkách po 2 až 4) a [[mob:Roller|Kutálce]]. Od Hlubin dolů se 1krát ze 3 místo nich objeví [[mob:Cinderling]], který hází uhlíky a těmi tě zapálí.

## Jeskynní biomy

V novém světě patří jeskyně pod y 46 k jednomu z pěti biomů, nebo k žádnému: dva leží nad y 0, tři pod ní. Nejbližší najdeš příkazem /locate s jeho názvem: limestone_halls, glowworm_grottoes, lush_caves, crystal_caves nebo basalt_galleries (viz [[guide:commands|příkazy]]). Jeskyně mezi nimi mají vlastní skalní hroty.

### Vápencové síně

Od y 0 do 46: síně ze světlého vápence usazeného ve vrstvách, s hroty visícími ze stropu a stojícími na zemi, se sloupy, kde se dva z nich setkaly, a s tůněmi čisté vody.

### Světluščí sluje

Od y 0 do 46: břidlicové sluje, kde ze stropu nad klidnými tůněmi visí modrá vlákna světlušek.

### Bujné jeskyně

Vlhké jeskyně, kde podlahu i strop pokrývá [[Moss|mech]], s tůněmi v podlaze, obřími svítícími houbami, kvetoucími keři a [[CaveVine|jeskynními liánami]] až 6 bloků dlouhými, které visí ze stropu a některé nesou lucernu, která jeskyni osvětluje. Pasou se tu mírumilovní [[mob:Mossback|Mechohřbeti]]; objevují se spolu s jeskyní a padá z nich mech a někdy kůže. S mechem vydrží lektvary z [[page:alchemy|alembiku]] déle a z jeskynní liány se vaří vrhací jed.

### Krystalové jeskyně

Kaverny se stěnami, které tvoří [[Geodestone]], protkané žilami, kde září [[Glowcrystal]], se snopy krystalu vysokými jako stromy a s [[CrystalCluster|krystalovými shluky]] na zemi i na stropě. Krystal kaverny je fialový, azurový, nebo růžový. Krystaly i shluky rozbiješ čímkoli a padají z nich [[CrystalShard|krystalové střepy]]. Jeskyně hlídají [[mob:Shardling|Střípci]]: někteří tam jsou, už když jeskyni najdeš, další se objevují ve tmě na geodovém kameni. Zář krystalů nepřátelům brání objevit se blízko nich.

### Čedičové galerie

Jen pod y -18, blízko lávy: galerie, kde [[Basalt]] tvoří stupně a sloupy, rozříznuté žilami, ve kterých žhne [[Magma]], s lávovými tůněmi v podlaze. [[mob:Slagcrawler|Struskolezové]] se objevují ve tmě na čediči a magmatu; jejich kousnutí pálí. Magma tě popálí, když na ní stojíš a neplížíš se. Je to přísada lektvaru odolnosti vůči ohni.

## Nebezpečí

- **Láva** ubere 4 zdraví hned a další 4 každou půlsekundu, kterou v ní zůstaneš, skoro tě zastaví a po vylezení ještě 15 s hoříš. Hoření uhasí voda, ale ne, dokud jsi pořád v lávě.
- **Oheň** tě zapálí na 4 s, 1 poškození za sekundu. Pálí i uhlíky Škvárků a kousnutí Struskolezů.
- **Voda**: máš vzduch na 15 s, pak ztrácíš 2 zdraví za sekundu.
- **Pády** uberou 1 zdraví za každý blok nad 3 a zbroj je nezmírní.

## Jak se připravit

- **Světlo.** Jakýkoli zdroj světla do 8 bloků v každém směru nepřátelům zabrání objevit se: cestou pokládej [[Torch|pochodně]] nebo [[Lantern|lucerny]] a necháš za sebou bezpečnou zem.
- **Zbroj.** Každý bod zbroje ubere 4 % z úderů tvorů, šípů, ohně a lávy. Celá železná sada ubere 60 %. Viz [[page:armour|zbroj]] a [[guide:combat|boj]].
- **Odolnost vůči ohni.** [[FireResistancePotion]] (neutrální základ a magma) na 3 minuty zastaví všechno poškození ohněm, lávou a magmatem: vypij ho, než vstoupíš do Výhně.
- **Dýchání pod vodou.** [[WaterBreathingPotion]] (neutrální základ a [[Kelp]]) ti na 3 minuty udrží plný vzduch.
- **Noční vidění.** [[NightVisionPotion]] (neutrální základ a [[RawGlowfin]]) na 3 minuty rozjasní svět.
- **Voda.** [[WaterBucket]] uhasí hoření. Zdroj lávy, kterého se dotkne voda, se změní v obsidián, tekoucí láva v dlažební kámen. Voda také zabíjí Škvárky.
- **Krumpáč, který vytěží cestu zpátky.** Zlato a diamanty potřebují železný krumpáč; viz [[guide:ores|rudy]].
- **Místo oživení.** Než sestoupíš, použij spacák: když umřeš, vrátíš se k němu. Viz [[guide:health|zdraví]].

Dole, v úrovni lávy, čeká ve svém doupěti Matka žhavců. Ukazuje k němu [[DepthsCompass]]. Viz [[guide:ember-mother|Matka žhavců]].

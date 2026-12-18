# Le profondità

Il sottosuolo è diviso in tre livelli, ciascuno più difficile di quello sopra. Più scendi in basso, più gli ostili sono forti e numerosi, e migliore è ciò che lasciano. La prima volta che raggiungi un livello, il suo nome compare sullo schermo e ottieni un [[page:achievements|obiettivo]].

## Due tipi di mondo

Un **nuovo mondo** è profondo: la sua pietra lascia posto alla roccia cupa sotto y 0 e scende fino alla roccia madre a y -64. Un mondo salvato prima dell'arrivo del sottosuolo profondo resta **poco profondo**, com'è stato generato: roccia madre a y 0. I livelli, la lava e i minerali si trovano ad altezze diverse in ciascuno.

| | Nuovo mondo | Vecchio mondo |
|---|---|---|
| Roccia madre | y -64, irregolare fino a -60 | y 0 |
| Grotte più basse | y -59 | y 6 |
| Laghi di lava | ogni grotta a y -54 e sotto | ogni grotta a y 10 e sotto |
| [[Gloomrock]] | sotto y 0, mista a pietra tra -2 e 0 | nessuna |
| Biomi di grotta | da y 46 a -56 | nessuno |

Le grotte sono scavate su piani distanti circa 48 blocchi. Sotto y 48 si aprono in sale, e in un nuovo mondo si allargano in grandi caverne sotto y 0. La roccia madre non si può rompere. Se cadi sotto y -114 esci dal mondo e muori.

## I tre livelli

Un luogo conta come sottosuolo solo con vero terreno sopra: acqua, foglie e piante non nascondono il cielo, quindi il fondo di un lago non è in un livello.

| Livello | Nuovo mondo | Vecchio mondo | Forza degli ostili |
|---|---|---|---:|
| Le Grotte | sotto y 50 | sotto y 50 | 100 % |
| Le Profondità | sotto y 0 | sotto y 20 | 150 % |
| La Fornace | sotto y -40 | sotto y 12 | 200 % |

### Cosa cambia la forza

Un ostile conserva la forza del livello in cui è comparso. La forza moltiplica, arrotondando per eccesso:

- la sua salute, il danno dei suoi colpi e l'esperienza che dà;
- quanti ostili possono stare intorno a te insieme: 10, poi 15, poi 20 entro 64 blocchi;
- la frequenza con cui compaiono: un tentativo ogni 2 secondi nelle Grotte, uno più il 50 % di probabilità di un secondo nelle Profondità, due nella Fornace;
- quante volte viene estratto il suo bottino quando lo uccidi: una nelle Grotte, una più il 50 % di probabilità di due nelle Profondità, due nella Fornace;
- quante guardie può ospitare un [[guide:structures|dungeon]].

In aggiunta, un'uccisione in profondità può lasciare un bottino extra:

| Livello | Bottino extra |
|---|---|
| Le Grotte | nessuno |
| Le Profondità | [[IronIngot]], 1 su 8 |
| La Fornace | [[GoldIngot]], 1 su 6, e [[Diamond]], 1 su 20 |

### Gli ostili delle grotte, livello per livello

Salute, danno di un colpo a difficoltà Normale ed esperienza:

{{table depths.hostiles | Ostile | Le Grotte | Le Profondità | La Fornace | {health} PV • {damage} danni • {xp} ESP}}

Sotto un tetto e sotto y 50, gli ostili abituali sono [[mob:Gnawer|Rosicchiatori]] (in branchi da 2 a 4) e [[mob:Roller|Rotoloni]]. Dalle Profondità in giù, 1 comparsa su 3 è invece una [[mob:Cinderling]], che lancia braci che ti incendiano.

## Biomi di grotta

In un nuovo mondo, le grotte sotto y 46 appartengono a uno di cinque biomi, o a nessuno: due stanno sopra y 0, tre sotto. Trova il più vicino con /locate e il suo nome: limestone_halls, glowworm_grottoes, lush_caves, crystal_caves o basalt_galleries (vedi [[guide:commands|i comandi]]). Le grotte tra l'uno e l'altro hanno guglie di roccia tutte loro.

### Sale calcaree

Da y 0 a 46: sale di calcare chiaro deposto a strati, con guglie che pendono dai soffitti e si alzano dai pavimenti, pilastri dove due si sono incontrate e pozze d'acqua limpida.

### Grotte delle lucciole

Da y 0 a 46: grotte di ardesia dai cui soffitti pendono i fili blu delle lucciole, sopra pozze calme.

### Grotte rigogliose

Grotte umide tappezzate di [[Moss]] su pavimenti e soffitti, con pozze d'acqua sul fondo, funghi giganti luminosi, cespugli in fiore e [[CaveVine|rampicanti di grotta]] lunghi fino a 6 blocchi appesi ai soffitti, alcuni con una lanterna che illumina la grotta. Qui pascolano pacifici [[mob:Mossback|Dorsomuschio]]; compaiono con la grotta e lasciano muschio e a volte pelle. Il muschio fa durare di più le pozioni all'[[page:alchemy|alambicco]], e il rampicante di grotta distilla il veleno da lancio.

### Grotte di cristallo

Caverne dalle pareti di [[Geodestone]], percorse da vene di [[Glowcrystal]] brillante, con fasci di cristallo alti come alberi e [[CrystalCluster|grappoli di cristalli]] sul pavimento e sul soffitto. Il cristallo di una caverna è viola, azzurro o rosa. Cristalli e grappoli si rompono con qualsiasi cosa e danno [[CrystalShard|schegge di cristallo]]. Le [[mob:Shardling|Scheggiette]] presidiano queste grotte: alcune sono lì quando si scopre la grotta, e altre compaiono al buio sulla pietra di geode. Il bagliore dei cristalli impedisce agli ostili di comparire vicino a loro.

### Gallerie di basalto

Solo sotto y -18, vicino alla lava: gallerie di [[Basalt]] a gradoni e pilastri, tagliate da vene di [[Magma]] incandescente, con pozze di lava sul pavimento. Gli [[mob:Slagcrawler|Striscia-scorie]] compaiono al buio su basalto e magma; il loro morso brucia. Stare sul magma ti brucia se non sei accovacciato. Il magma è l'ingrediente della pozione di resistenza al fuoco.

## Pericoli

- **La lava** infligge 4 danni subito e altri 4 ogni mezzo secondo che vi resti immerso, ti rallenta fino a strisciare e ti lascia in fiamme per 15 s dopo che sei uscito. L'acqua spegne le fiamme, ma non mentre sei ancora nella lava.
- **Il fuoco** ti incendia per 4 s, 1 danno al secondo. Anche le braci delle Faville e i morsi degli Striscia-scorie incendiano.
- **L'acqua**: hai 15 s d'aria, poi perdi 2 punti salute al secondo.
- **Le cadute** infliggono 1 danno per ogni blocco oltre i 3, e l'armatura non le attutisce.

## Come prepararsi

- **Luce.** Qualsiasi fonte di luce entro 8 blocchi, lungo ogni asse, impedisce agli ostili di comparire: piazza una [[Torch]] o una [[Lantern]] mentre avanzi e ti lasci terreno sicuro alle spalle.
- **Armatura.** Ogni punto d'armatura toglie il 4 % dai colpi delle creature, dalle frecce, dal fuoco e dalla lava. Un completo di ferro toglie il 60 %. Vedi [[page:armour|le armature]] e [[guide:combat|il combattimento]].
- **Resistenza al fuoco.** La [[FireResistancePotion]] (base neutra e magma) annulla ogni danno da fuoco, lava e magma per 3 minuti: bevila prima della Fornace.
- **Respirazione acquatica.** La [[WaterBreathingPotion]] (base neutra e [[Kelp]]) tiene piena la tua aria per 3 minuti.
- **Visione notturna.** La [[NightVisionPotion]] (base neutra e [[RawGlowfin]]) illumina il mondo per 3 minuti.
- **Acqua.** Un [[WaterBucket]] spegne le fiamme. Una sorgente di lava toccata dall'acqua diventa ossidiana, la lava che scorre diventa pietrisco. L'acqua uccide anche le Faville.
- **Un piccone che scavi la via del ritorno.** Oro e diamanti richiedono un piccone di ferro; vedi [[guide:ores|i minerali]].
- **Un punto di rinascita.** Usa un giaciglio prima di scendere: ci tornerai se muori. Vedi [[guide:health|salute e fame]].

Giù al livello della lava attende la Madre delle Braci, nella sua tana. Una [[DepthsCompass]] la indica. Vedi [[guide:ember-mother|la Madre delle Braci]].

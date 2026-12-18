module: rustcraft:bosses
# La Madre delle Braci

{{table ember-mother.facts | Salute | {health}, +{extra} per giocatore aggiuntivo | Colpo | 7, ogni 1,5 s | Brace | 2, e bruciatura | Esperienza | 500 | Bottino | [[EmberHeart]], da 10 a 12 [[MotherEmber]], [[Elytra]] | Dove | La sua tana, al livello della lava}}

La [[mob:EmberMother]] dorme su un'isola in un lago di lava, in una caverna sul fondo del mondo. Ce n'è una in ogni mondo che abbia dungeon, e una volta sconfitta non torna mai più. È lo scontro più duro del gioco: presentati con la tua armatura migliore e resistenza al fuoco.

## Trovare la tana

Fabbrica una [[DepthsCompass]]: il suo ago punta verso la tana. Gira a vuoto in un mondo senza tana, e appena ti trovi entro 4 blocchi dal centro della tana. Ottenerne una ti fa guadagnare l'obiettivo [[page:achievements|Punta in basso]].

{{recipe DepthsCompass}}

- La tana si trova a qualche centinaio di blocchi dal centro del mondo: una delle sue coordinate, x o z, è tra 320 e 704 blocchi da 0. È collocata sotto un terreno elevato.
- Il suo pavimento è al livello della lava: y -54 in un nuovo mondo (y 10 in un mondo precedente al sottosuolo profondo). Scava verso l'ago, oppure segui le grotte, che sboccano nella tana dove la incontrano. Vedi [[guide:depths|le profondità]] per ciò che ti attende lungo il cammino.
- Avvicinarti entro 40 blocchi la segna sulla mappa. Entrarvi ti fa ottenere [[page:achievements|Alla sua porta]].

## La tana

- Una caverna rotonda di 30 blocchi di raggio e alta 16, con pareti irregolari fino a 36 blocchi.
- Al centro, un lago di lava di circa 12 blocchi di raggio, con un'isola di 4 blocchi su cui dorme. Una passerella larga 3 blocchi attraversa il lago da due lati opposti (est e ovest).
- Il terreno intorno al lago è ossidiana e ardesia.
- Otto bracieri, un [[Campfire]] su un pilastro di [[HewnStone]], si dispongono ad anello a 25 blocchi dal centro.
- Nessuna creatura compare dentro, a parte le Faville che lei evoca.

## Risveglio e sonno

- Si sveglia quando un giocatore in Sopravvivenza entra nella tana. I giocatori in Creativa non la svegliano, e in Pacifica non si sveglia mai.
- Mentre dorme, nulla la ferisce.
- Se nessuno resta dentro per **5 secondi**, si riaddormenta, **completamente guarita**, e le sue Faville, le braci e i fuochi svaniscono. Uscire per curarti ti costa lo scontro.
- La sua barra della salute appare a ogni giocatore nella tana o entro 6 blocchi da essa.

### Salute e giocatori

{{table ember-mother.health | Ha {health} punti salute, più {extra} per ogni giocatore oltre il primo, contando il massimo di giocatori presenti insieme da quando si è svegliata. Più giocatori le permettono anche di evocare più Faville.}}

{{table ember-mother.scaling | Giocatori | Salute | Faville insieme | {players} o più | {health} +{extra} ciascuno}}

## Fase 1: l'assedio

Finché ha più di metà salute, combatte da lontano in cicli di 15 secondi.

- Per 9 secondi resta sospesa sulla riva, fuori dal lago, a circa 9 blocchi dal giocatore più vicino. Ogni 2,25 secondi lancia una salva di **3 braci**: una contro di te, due entro 1,5 blocchi da te.
- Una brace infligge **2** (a Normale), ti incendia per 3 secondi e poi ti infligge Bruciatura I per 6 secondi. Uno scudo alzato verso di essa blocca tutto.
- Negli ultimi **6 secondi** di ogni ciclo scende a terra e riposa. Questa è la tua finestra per i colpi in mischia.
- Ogni 8 secondi evoca una [[mob:Cinderling]] dal lago, a meno che ce ne siano già abbastanza in giro (vedi la tabella sopra).

### Faville

Fluttuano a 2 blocchi d'altezza, restano a circa 6 blocchi di distanza e lanciano braci proprie. Hanno 10 punti salute. Toccare l'acqua le uccide sul colpo. Eliminale fra una salva e l'altra, o si accumuleranno mentre combatti.

## Fase 2: furia

Sotto metà salute smette di evocare Faville e ti viene addosso.

- Carica a 3,8 blocchi al secondo e ti insegue fino a 10 blocchi sopra il pavimento, quindi i pilastri non ti salvano.
- A portata (2,4 blocchi) colpisce per **7** con un forte contraccolpo, ogni 1,5 secondi. Il suo colpo abbatte uno scudo alzato per 5 secondi.
- Ogni 2,5 secondi dà fuoco fino a 10 celle del pavimento tra 1,5 e 5 blocchi intorno a sé. Bruciano al massimo 40 dei suoi fuochi alla volta; i più vecchi si spengono.
- Se sei a più di 6 blocchi di distanza, continua comunque a lanciarti salve di braci.

### In ogni momento

- I colpi non la respingono.
- Distrugge qualsiasi blocco sul suo cammino sopra il pavimento, tranne bauli, barili, fornaci, alambicchi e roccia madre. Non puoi murarla.
- Resta entro 24 blocchi dal centro della tana.

### Danni per difficoltà

| Attacco | Facile | Normale | Difficile |
|---|---:|---:|---:|
| Il suo colpo | 4 | 7 | 10 |
| La sua brace | 2 | 2 | 3 |

L'armatura riduce la sua parte su entrambi. Vedi [[guide:combat|combattimento]].

## Come affrontarla

### Cosa portare

- **Armatura:** un completo di diamante ([[DiamondChestplate]] e il resto) assorbe il 76 % di ogni colpo; il ferro, il 60 %. Vedi [[page:armour|le armature]].
- **[[FireResistancePotion|Pozioni di resistenza al fuoco]]:** ti rendono immune alla lava, al fuoco e alle fiamme delle sue braci (non ai 2 danni del colpo in sé). Una dura 180 secondi, 360 distillata con [[Moss]]. Portane diverse. Vedi [[page:alchemy|l'alchimia]].
- **[[HealingPotion|Pozioni di guarigione]]** e [[RegenerationPotion|Pozioni di rigenerazione]], poiché non puoi uscire a curarti senza che guarisca anche lei.
- **Cibo** che sazia bene, come [[Stew]] o [[RoastBeef]]: la salute torna da sola solo con la barra della fame quasi piena.
- **Un [[Bow]] e molte [[Arrow|frecce]]**, per la prima fase, quando sta lontana.
- **Uno [[Shield]]** per fermare le braci e i suoi colpi; ogni colpo che ferma lo abbatte per 5 secondi.
- **La tua spada migliore**, come una [[DiamondSword]], con Affilatura se puoi, e una [[StrengthPotion]] per la furia.
- **Un [[WaterBucket]]**: uccide una Favilla al contatto, e l'acqua versata sulla lava ferma la trasforma in ossidiana.
- **Un [[Bedroll]]** piazzato vicino alla tana, così torni vicino se muori. I tuoi oggetti cadono dove sei caduto e svaniscono dopo 5 minuti.

### Tattica

1. Bevi resistenza al fuoco prima di entrare e resta sulla riva, fuori dalla passerella.
2. Nella prima fase, alza lo scudo contro le sue salve e colpiscila con l'arco.
3. Quando atterra per riposare, corri dentro e colpisci finché non si risolleva.
4. Uccidi ogni Favilla appena arriva, prima che si aggiunga la successiva.
5. In furia, continua a spostarti lontano dai suoi fuochi, colpisci dopo ogni suo colpo e bevi le cure presto. Non le sfuggi a lungo: chiudi lo scontro.

## Ricompense

- Lascia il [[EmberHeart]], un blocco che dà luce 12, e una sfera da **500 punti esperienza**.
- Lascia da dieci a dodici [[MotherEmber|Braci madri]]: all'[[Anvil]], ognuna tempra un attrezzo o un pezzo d'armatura di diamante in equipaggiamento forgiabrace, che dura il doppio e non brucia mai. Un completo intero para metà di ciò che fuoco e lava lasciano passare. Vedi [[guide:progression|Progressione]].
- Lascia le sue ali, le [[Elytra]]: indossate nello slot dorsale, ti permettono di planare e non si usurano mai. Premi Salta mentre cadi per aprirle, e di nuovo mentre plani per batterle, tre volte; l'aria calda sopra lava, fuoco e magma ti solleva e ricarica i battiti.
- Tutta la lava della tana si trasforma in [[Obsidian]].
- Le sue Faville, le braci e i fuochi svaniscono.
- Ogni giocatore dentro la tana vede un messaggio di vittoria e ottiene [[page:achievements|L'ultima brace]].
- In quel mondo non torna mai più.

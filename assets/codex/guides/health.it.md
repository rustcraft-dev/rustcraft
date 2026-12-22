# Salute e fame

In Sopravvivenza hai **10 cuori** (20 punti salute) e **10 cosciotti** di fame (20 punti). Il cibo è ciò che fa tornare la salute, e ogni cosa che fai lo consuma pian piano. In Creativa non subisci danni e non hai mai fame.

## Salute

La salute torna da sola, **1 punto ogni 4 secondi**, ma solo mentre la tua fame è a **18 o più** (9 cosciotti pieni). Ogni punto curato così costa 6 di affaticamento, quindi curarsi è ciò che svuota più in fretta una barra della fame piena. Sotto 18 di fame, nulla ti cura tranne le pozioni e gli effetti del cibo.

- Una [[HealingPotion]] dà 4 punti subito per livello; una [[RegenerationPotion]] cura nel tempo.
- La [[FishChowder]] dà [[effect:Regeneration]] II per 10 s, il [[GrilledGlowfin]] [[effect:Regeneration]] I per 8 s. Vedi [[page:effects|gli effetti di stato]].

### Invulnerabilità

Dopo un colpo ignori quelli successivi per **0,5 secondi**. Il Vuoto, la fame e il veleno non aspettano: ti feriscono anche in quel momento.

## Fame

La fame ha due parti. Il **cibo** è la fila di cosciotti che vedi. La **sazietà** è una riserva nascosta sopra di essa, che si consuma per prima. Cominci, e rinasci, con fame piena e 5 di sazietà.

I tuoi sforzi si sommano come **affaticamento**. Ogni 4 di affaticamento tolgono 1 punto di sazietà, oppure 1 punto di fame una volta esaurita la sazietà.

| Cosa fai | Affaticamento |
|---|---:|
| Scattare a terra | 0,1 per blocco |
| Muoversi in acqua o lava | 0,01 per blocco |
| Saltare | 0,05 |
| Saltare scattando | 0,2 |
| Rompere un blocco | 0,005 |
| Un colpo a segno su una creatura | 0,1 |
| Subire danni | 0,1 per colpo |
| Curare 1 punto salute | 6 |

Camminare non costa nulla, e neppure volare. Scattare per 40 blocchi costa un punto di sazietà o di fame.

### Scattare e morire di fame

- Ti servono **7 punti fame o più** per scattare: a 6 o meno (3 cosciotti) non puoi.
- Senza **alcuno punto fame** soffri la fame: 1 danno ogni 4 secondi. La fame **può ucciderti**.

## Mangiare

Tieni il cibo in mano e mantieni premuto il tasto Usa (clic destro) per 1,6 secondi: un oggetto per uso. Se lasci prima della fine non mangi nulla.

- Non puoi mangiare con la barra della fame piena, a meno che il cibo non dia anche un effetto.
- La fame arriva fino a 20. La sazietà sale, ma mai oltre la tua fame: mangia quando la barra è bassa per conservarla tutta.
- Zuppe e stufati come la [[MushroomSoup]] restituiscono la loro [[Bowl]].
- Un [[MilkBucket]] elimina tutti gli effetti di stato e restituisce il [[Bucket]]. Non può essere bevuto se non hai alcun effetto.

Cosa ripristina ogni cibo è nella [[page:food|pagina del cibo]].

## Cadute

Una caduta di 3 blocchi o meno non fa alcun male. Oltre, subisci **1 punto per blocco**, arrotondato al blocco più vicino, quindi una caduta di 23 blocchi ti uccide da salute piena. L'armatura non attutisce un atterraggio. In Il Passo una caduta ferisce due volte e mezzo tanto: 12 blocchi uccidono.

{{table health.falls | Caduta (blocchi) | Danni | Cuori | Tutti e 10}}

- Atterrare in acqua, salire una [[Ladder]] o volare azzera la caduta.
- Cavalcare un [[mob:Horse]] toglie 3 blocchi alla tua caduta.
- Una caduta ferisce gli animali e le creature ostili come te, tranne [[mob:Cat]] e [[mob:Chicken]]. La tua cavalcatura subisce gli stessi danni che subisci tu.
- Indossando le [[KneePads]], premere Scivolata / capriola appena atterri, poco prima o subito dopo, ti fa fare una **capriola** in avanti: i blocchi oltre i 3 sicuri contano metà, e la capriola trasforma parte della caduta in velocità. Vedi [[guide:controls|Controlli]].
- Una caduta mortale entro 3 secondi dal colpo di una creatura viene attribuita a quella creatura: “ti ha spinto giù da una sporgenza”.

## Aria e annegamento

Trattieni il respiro per **15 secondi**, mostrati come 10 bolle da 1,5 s ciascuna. L'aria scende solo finché i tuoi *occhi* sono in acqua o lava, e torna in 2,5 s appena respiri di nuovo. Senza più aria subisci **2 danni ogni secondo**.

Una [[WaterBreathingPotion]] impedisce all'aria di scendere. Accovacciarti abbassa i tuoi occhi, quindi può portare la testa sotto una superficie sopra la quale altrimenti respireresti.

## Fuoco, lava e magma

| Fonte | Danni | Bruciatura successiva |
|---|---|---|
| Toccare il fuoco | 1 subito, poi 1 ogni secondo mentre bruci | Almeno 4 s |
| Lava | 4 subito, poi 4 ogni 0,5 s finché ci sei dentro | Almeno 15 s |
| [[Magma]] | Come toccare il fuoco, finché ci stai sopra senza accovacciarti | Almeno 4 s |

- La lava ti rallenta anche al 30% della tua velocità.
- Toccare l'acqua spegne le fiamme, e così fa la pioggia sulla tua testa a cielo aperto. Nessuno dei due funziona finché sei ancora nella lava.
- L'armatura riduce i danni da fuoco e lava.
- Una [[FireResistancePotion]] ti rende immune a fuoco, lava e magma.

## Il Vuoto

Cadere sotto **Y -114**, 50 blocchi sotto il fondo del mondo, ti uccide sul colpo in Sopravvivenza, qualunque siano la tua salute e la tua armatura. In Creativa vieni semplicemente riportato al punto di partenza del mondo.

## Morte

La schermata di morte dice cosa ti ha ucciso:

| Causa | Messaggio |
|---|---|
| Una caduta | Hai toccato terra troppo forte |
| Una caduta entro 3 s dal colpo di una creatura | Un … ti ha spinto giù da una sporgenza |
| Una creatura | Ti ha ucciso un … |
| Una freccia | … ti ha colpito con una freccia, oppure Ti ha colpito una freccia |
| Fuoco o fiamme | Sei andato in fiamme |
| Lava | Hai provato a nuotare nella lava |
| Niente aria | Hai finito l'aria |
| Niente cibo | Sei morto di fame |
| Il Vuoto | Sei caduto fuori dal mondo |

Il veleno da solo non uccide mai: si ferma a 1 punto salute.

### Cosa lasci cadere

- Tutto ciò che portavi: ogni slot dell'inventario, la tua armatura, la griglia di fabbricazione e la pila sul cursore. Resta dov'eri morto per **5 minuti**, poi svanisce.
- Tutta la tua esperienza va persa. Una sfera che vale **la metà**, al massimo 400 punti, resta dove sei morto.
- Il luogo della tua morte viene segnato come punto di riferimento sulla mappa.
- In Creativa non cade nulla.

## Rinascita e giaciglio

Torni con salute piena, fame piena, 5 di sazietà e aria piena, non più in fiamme e senza effetti di stato.

Rinasci al tuo [[Bedroll]] se ne hai usato uno, altrimenti al punto di partenza del mondo. Un giaciglio è un letto lungo due blocchi, con il cuscino lontano da te. Usarlo, di giorno o di notte, lo imposta come tuo punto di rinascita (“Punto di rinascita impostato”). Se nel frattempo è stato rotto, torni al punto di partenza del mondo e vieni avvisato.

Di notte o durante un temporale, usare un giaciglio ti fa anche sdraiare, a meno che non ci sia un mostro vicino o vi dorma già un altro giocatore, e lo schermo sfuma al nero mentre ti addormenti. Salta o accovacciati per alzarti prima del mattino; anche subire un danno ti sveglia. Appena tutti i giocatori vivi online dormono, il tempo passa all'alba, il temporale si placa e tutti si alzano accanto al proprio letto. Una notte passata a dormire non conta per l'obiettivo “Ancora qui all'alba”.

## Consigli

- Tieni la fame a 18 o più prima di uno scontro, o non ti curerai tra un colpo e l'altro.
- La carne arrostita sazia molto più di quella cruda: cuocila in una [[page:smelting|fornace]].
- Versa acqua giù da un salto lungo, o scendi con una scala a pioli, invece di buttarti. Vedi anche [[guide:combat|combattimento]] per le armature e [[guide:depths|le profondità]] per i laghi di lava.

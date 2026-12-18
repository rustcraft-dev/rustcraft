# Controlli

rustcraft si gioca con tastiera e mouse. Ogni tasto qui sotto è quello predefinito: tutti tranne Esc possono essere cambiati nelle impostazioni, e ogni azione può avere due tasti.

## Mouse

| Pulsante | Cosa fa |
|---|---|
| Pulsante sinistro | Rompe il blocco che miri (tienilo premuto), o colpisce una creatura. Tenuto premuto, colpisce di nuovo appena l'arma è ricaricata. |
| Pulsante destro | Usa: piazza un blocco, apre un baule, una fornace o un [[CraftingTable]], mangia, parla a un abitante, tende un [[Bow]], alza uno [[Shield]], si appende a una teleferica, sale su un cavallo, una barca o una viverna addomesticata, nutre una viverna, si siede su una sedia. |
| Maiusc sinistro + pulsante destro | Piazza un blocco contro un baule, una fornace o un altro blocco apribile, invece di aprirlo. Sul tuo [[mob:Donkey]] o [[mob:Mule]], apre il baule che porta sulla groppa. |
| Rotella | Seleziona lo slot successivo o precedente della barra rapida. Dall'ultimo slot riparte dal primo. |

## Tasti

### Movimento

| Azione | Tasto predefinito |
|---|---|
| Avanti | W o Freccia su |
| Indietro | S o Freccia giù |
| Sinistra | A o Freccia sinistra |
| Destra | D o Freccia destra |
| Salta | Spazio |
| Scatto | Ctrl sinistro |
| Scivolata / capriola | Z |
| Attiva/disattiva volo | F, o salta due volte |
| Sali in volo | Spazio |
| Accovacciati / scendi in volo | Maiusc sinistro |
| Usa accessorio | V |
| Lascia il timone | F |
| Ruota degli incantesimi | R |

### Interfaccia

| Azione | Tasto predefinito |
|---|---|
| Pausa | Esc |
| Inventario | E |
| Getta oggetto | Q |
| Scambia mani | X |
| Chat | T |
| Contatore FPS | F8 |
| Mappa | M |
| Ingrandisci la mappa | = |
| Rimpicciolisci la mappa | - |

### Visuale

| Azione | Tasto predefinito |
|---|---|
| Visuale | F5 |
| Zoom | C |
| Riduci distanza visiva | O |
| Aumenta distanza visiva | P |

### Debug

| Azione | Tasto predefinito |
|---|---|
| Schermata di debug | F3 |
| Bordi dei chunk | F4 |
| Wireframe dei blocchi | F6 |
| Debug raycast | F7 |
| Ricarica i chunk | F10 |

### Cosa fanno alcuni di essi

- **Scatto**: premilo mentre cammini in avanti, oppure premi due volte in fretta il tasto Avanti; lo scatto dura finché continui ad andare avanti. Non puoi scattare con 6 punti fame o meno.
- **Salta** (Spazio) funziona ancora per un decimo di secondo dopo che hai superato un bordo, e un salto premuto appena prima di atterrare salta appena tocchi terra. Indossando le [[CramponSoles]], premuto in aria contro un muro ti **spinge via** verso l'alto e lontano da esso, due volte prima di toccare di nuovo terra. Indossando i [[GripGloves]], corri o salta contro una sporgenza alta uno o due blocchi con spazio sopra, e ti ci **arrampichi** da solo, conservando parte della tua velocità. Indossando le [[Elytra]] sulla schiena, premuto mentre cadi le apre, e premuto mentre plani le **batte**, verso l'alto e in avanti, tre volte prima di atterrare o salire in una termica (vedi le [[Elytra]]). Le [[StormWings]] battono allo stesso modo; le [[VeilWings]] non battono: tieni premuto Salta mentre plani con esse per **librarti**, per tre secondi prima di atterrare.
- **Accovacciati** (Maiusc sinistro): cammini piano e non puoi cadere giù da un bordo, anche se premuto durante uno scatto. Lo stesso tasto nuota verso il basso in acqua, scende in volo in Creativa, ti fa scendere da un cavallo o una barca e ti fa alzare da una sedia. Al timone di un [[guide:vehicles|veicolo]] o di una nave scende, e **Lascia il timone** (F) ti fa uscire. Planando sulle [[StormWings]] con carica piena, ti fa **scattare** dritto dove guardi.
- **Scivolata / capriola** (Z): indossando le [[KneePads]], premuto appena atterri da una caduta che ferisce, ti fa fare una **capriola** in avanti: la caduta ferisce la metà e riparti più veloce di uno scatto. Indossando gli [[SlideGreaves]], premuto mentre scatti, ti fa **scivolare**: basso, conservi la velocità per circa un secondo, più a lungo in discesa, finché non rilasci, ti accovacci o rallenti a passo d'uomo; a differenza dell'accovacciamento, una scivolata può portarti oltre un bordo. Salta durante una scivolata per un **salto lungo**, un decimo più veloce. A terra con un'arma da mischia in mano e senza scivolata da avviare, fa una **schivata**: un passo rapido di lato, vedi [[guide:combat|combattimento]].
- **Usa accessorio** (V) usa ciò che indossi nello slot accessorio attivo dell'inventario, mostrato accanto alla barra rapida con il suo tasto: un rampino o una runa. Un rampino, una runa o le piccozze tenuti in mano non fanno nulla; il tasto destro ne mette uno nel suo slot, se quello slot è libero.
- **Rampino a catena**: indossando un [[ChainGrapple]] nello slot attivo, Usa accessorio lancia il suo uncino lungo il tuo sguardo; si aggancia al primo blocco solido entro 18 blocchi (o, se lo sguardo non aggancia nulla, al punto più vicino subito accanto), e un segnale con la sua distanza compare sul punto che aggancerebbe. L'uncino tiene da solo e tu oscilli sotto di esso. Tieni premuto il tasto e la catena ti tira su; rilascia il tasto e la catena ti tiene dov'eri. Avanti, Sinistra e Destra spingono l'oscillazione nella direzione indicata, Indietro la frena, Accovacciati allenta la catena. Salta la lascia con un saltello e voli avanti con la velocità dell'oscillazione, potendo aprire le ali da lì. Il [[LightTether]], il suo livello successivo, segue le stesse regole e arriva a 28 blocchi.
- **Rune**: indossando una runa d'etere nello slot attivo, Usa accessorio la lancia, e il suo slot accanto alla barra rapida la mostra in ricarica: la [[EtherStepRune]] ti sposta di 5 blocchi lungo lo sguardo, la [[RisingColumnRune]] alza una colonna di luce che ti solleva, la [[EtherBridgeRune]] posa lastre di luce sotto i tuoi piedi sul vuoto. Vedi [[guide:runes|le rune]].
- **Piccozze**: indossando le [[IceAxe|piccozze]] in uno slot accessorio passivo, in aria, tieni premuto Salta e premi contro qualsiasi muro per morderlo e arrampicarti: Avanti sale, Indietro scende, Sinistra e Destra si spostano di lato, Accovacciati (o nessun tasto) resta fermo appeso e Salta ti stacca con un calcio. Arrampicarti consuma la tua resistenza, la barra sopra la destra della barra rapida, che solo il terreno restituisce; esaurita, scivoli giù e poi lasci la presa. Vedi [[guide:ice-axes|le piccozze]].
- **Viverne**: nell'Abisso, nutri una viverna con tre frutti-lanterna e diventa tua; il tasto destro poi ti fa montare in groppa. Avanti la fa volare dove guardi, in su o in giù, Salta le fa battere le ali, Accovacciati la fa scendere in volo e a terra ti fa scendere. Vedi [[guide:wyverns|le viverne]].
- **Teleferica**: un [[ZiplineCable]] usato su un [[ZiplinePost]], poi su un altro palo fino a 48 blocchi di distanza e a vista dalla sua cima, tende un cavo tra i due. Sotto un cavo, il tasto destro ti ci appende: scivoli per il tuo peso, più veloce in discesa, più lento in salita, finché non ti fermi e scivoli indietro; un cavo in piano ti tiene fermo. Avanti e Indietro ti tirano lungo il cavo a mano, nella direzione in cui guardi. Salta o Accovacciati lasciano la presa con la velocità della discesa, per passare in planata o al rampino. Ti fermi ai pali e molli la presa se un palo viene rotto.
- **Fungo rimbalzante**: atterra sul cappello rosso di un fungo gigante della giungla, un [[BounceMushroomCap]], e ti lancia circa 14 blocchi in alto, più in alto quanto più dall'alto sei caduto, conservando la velocità orizzontale; la caduta non ferisce mai. Anche un salto su un cappello rimbalza, e così fa chi plana. Tieni premuto Accovacciati mentre atterri per restarci sopra.
- **Fiumi di vento**: in alto nel cielo, intorno alle nuvole, lunghi tubi di vento scorrono attraverso il mondo, tracciati da scie che vi corrono dentro. Planaci dentro e ti trascinano a circa 18 blocchi al secondo, sostenendo il tuo peso e tenendoti verso il centro; ne senti il ruggito finché sei dentro. Sono uguali in ogni mondo con lo stesso seme, e non esistono nelle mappe della rete ufficiale.
- **Slancio**: la velocità ottenuta da una planata, un portale, un colpo, una capriola o un'oscillazione si conserva in aria e all'atterraggio. Il terreno la riporta a uno scatto entro circa un secondo, più in fretta se cammini contro di essa; a passo d'uomo nulla scivola.
- I server e i giochi della rete ufficiale possono disattivare le mosse: vedi */gamerule* nei [[guide:commands|comandi]].
- **Attiva/disattiva volo** (F) funziona solo in [[guide:game-modes|Creativa]]; premere due volte in fretta Salta lo attiva e disattiva allo stesso modo, come in Minecraft. Spazio sia salta sia sale in volo: le due azioni condividono il tasto apposta.
- **Scambia mani** (X) scambia ciò che tieni con la mano secondaria, la sinistra: tieni lì una torcia mentre scavi e fai clic destro col piccone per piazzarla. Nell'inventario aperto, X su uno slot scambia quello slot con la mano secondaria.
- **Getta oggetto** (Q) getta un singolo oggetto di ciò che tieni; con Ctrl, l'intera pila.
- **Visuale** (F5) passa dalla prima persona alla terza persona da dietro, poi davanti a te, poi torna in prima persona.
- **Zoom** (C) ingrandisce mentre lo tieni premuto.
- **Chat** (T) è anche dove si scrivono i comandi, dopo /. Mentre ne scrivi uno, Tab accetta il suggerimento mostrato e le frecce Su e Giù ne scelgono un altro. Vedi [[guide:commands|Comandi]].
- **Pausa** (Esc) apre il menu di gioco: impostazioni, progressi e obiettivi, salvataggio e uscita.

## Barra rapida

La barra rapida è la fila di 9 slot in fondo allo schermo. Ciò che contiene lo slot selezionato è quello che usi. I tasti numerici da 1 a 9 scelgono uno slot e la rotella del mouse li scorre. Il nome dell'oggetto appare sopra la barra rapida per un attimo quando cambi slot. I tasti numerici sono fissi: non possono essere riassegnati.

Il tuo inventario ha 36 slot in tutto: i 9 della barra rapida e altri 27 sopra di essi.

## Nell'inventario

| Gesto | Cosa fa |
|---|---|
| Clic sinistro | Prende o posa un'intera pila. |
| Clic destro | Prende mezza pila (arrotondata per eccesso), oppure posa un singolo oggetto della pila che tieni. |
| Trascina una pila tenuta sopra gli slot | Con il pulsante sinistro la distribuisce in parti uguali; con il destro mette un oggetto in ogni slot. |
| Doppio clic | Raccoglie sul cursore tutte le pile di quell'oggetto. Con Maiusc le sposta tutte. |
| Maiusc + clic | Sposta la pila nell'altra parte dell'inventario, o nello slot armatura adatto. Su un risultato di fabbricazione, ne fabbrica quanti più possibile. |
| 1-9 sopra uno slot | Lo scambia con quello slot della barra rapida. Su un risultato di fabbricazione, fabbrica direttamente in quello slot. |
| Q sopra uno slot | Getta un oggetto; Ctrl + Q l'intera pila. |
| Clic fuori dal pannello tenendo una pila | Con il pulsante sinistro getta tutta la pila; con il destro, un oggetto. |

I **Ritocchi all'inventario**, attivi per impostazione predefinita, aggiungono due gesti: Maiusc + trascina sposta ogni pila su cui passi, e girare la rotella su una pila sposta i suoi oggetti uno alla volta. Possono essere disattivati nella scheda Comandi.

Il catalogo degli oggetti accanto all'inventario ha i propri tasti, su un oggetto: R mostra le sue ricette, U i suoi usi, A lo aggiunge ai segnalibri e Ctrl + clic riempie la griglia di fabbricazione con la sua ricetta. Su una finestra stretta il catalogo è un cassetto che B apre e chiude.

## Il catalogo degli oggetti

| Tasto | Cosa fa |
|---|---|
| / o Ctrl + F, inventario aperto | Cerca gli oggetti. Giù va al primo risultato, Invio agisce su di esso (Maiusc + Invio: come Maiusc + clic), Esc cancella o esce dalla ricerca. |
| R, U sopra qualsiasi slot oggetto | Le sue ricette, i suoi usi. Nel catalogo in Sopravvivenza, clic sinistro mostra le ricette, clic destro gli usi. Esc torna indietro. |
| A sopra qualsiasi slot oggetto | Aggiunge l'oggetto ai segnalibri, o lo rimuove. |
| + Riempi griglia | Riempie la griglia di fabbricazione con la ricetta mostrata (Maiusc: quante più volte possibile), o posa il fantasma di una ricetta di cui ti mancano gli ingredienti. |
| B | Apre o chiude il cassetto del catalogo, in una finestra piccola. |

In Creativa, un clic sinistro su un oggetto prende una pila, un clic destro uno in più, Maiusc + clic mette una pila nell'inventario e un clic sinistro sulla lista o sul cestino distrugge la pila che tieni.

## Senza mouse nell'inventario

Le frecce spostano tra gli slot, Invio prende o posa una pila, Spazio prende metà o posa un oggetto e Maiusc + Invio sposta la pila tra lo zaino e la barra rapida.

## Chat, diario e mappa

| Tasto | Cosa fa |
|---|---|
| T | Apre la chat. / la apre con la barra già inserita. |
| Invio, Esc | Invia, chiude. |
| Su, Giù in chat | Richiama i messaggi inviati. |
| PagSu, PagGiù, rotella | Scorre la chat. |
| F1 | Apre o chiude il Diario: i tuoi progressi, il Codex, la mappa e le regole del mondo. |
| M | Apre o chiude la mappa del mondo, una scheda del Diario. = e -, o la rotella, regolano lo zoom; trascina per spostarla; Spazio la centra su di te. |

La minimappa si mostra o si nasconde in Impostazioni > Interfaccia.

## Su touchscreen

I comandi touch compaiono al primo tocco e spariscono al primo tasto o clic del mouse. Impostazioni > Comandi mostra allora le loro impostazioni al posto dei tasti.

| Azione | Dita |
|---|---|
| Cammina | Il pollice sinistro, ovunque a sinistra: più lo spingi lontano, più vai veloce. |
| Scatta | Spingi oltre l'anello; tira indietro per camminare. |
| Sali un blocco | Camminaci contro (Impostazioni > Comandi > Sali sui blocchi), oppure Salta. |
| Guarda | Trascina a destra, o partendo da Rompi, Usa e Salta mentre li tieni premuti. |
| Rompi, colpisci | Tieni premuto Rompi (Colpisci con un'arma), oppure tieni un dito fermo sul mondo. |
| Usa, piazza, parla | Usa (dice cosa fa), oppure un tocco sul mondo. |
| Seleziona uno slot | Toccalo. |
| Getta un oggetto, la pila | Tocca, o tieni premuto, Getta, in Altro. |
| Zoom | Allarga due dita a destra, oppure Zoom in Altro. |
| Apri la mappa | Tocca la minimappa. |
| Sposta una pila nel baule, nello zaino o nella barra rapida | Sposta, poi tocca la pila. |
| Mezza pila | Tieni un dito premuto sopra. |

La mira è Mirino per impostazione predefinita: ogni pressione agisce su ciò che è al centro dello schermo. Con Dito, una pressione rompe o piazza sul blocco sotto il dito, con un attrezzo, un blocco o a mano vuota; un'arma mantiene il mirino, e lo stesso vale per tutti nelle partite contro altri giocatori.

## Cambiare un tasto

Apri **Impostazioni** dal menu principale o dal menu di gioco (Esc) e vai alla scheda **Comandi**. Le azioni sono elencate in quattro gruppi, Movimento, Interfaccia, Visuale e Debug, ciascuna con un tasto **Principale** e uno **Secondario**.

1. Clicca uno slot tasto, oppure selezionalo e premi Invio o Spazio. Mostra “Premi un tasto...”.
2. Premi il nuovo tasto. Esc annulla. Anche Maiusc, Ctrl e Alt possono essere assegnati.
3. Per svuotare uno slot, fai clic destro su di esso o premi Canc o Backspace.

Le modifiche si salvano subito. Un tasto assegnato a due azioni è consentito, ma entrambe le righe lo mostrano in rosso con un avviso, e lo stesso vale per un tasto che seleziona anche uno slot della barra rapida. Il campo di ricerca in cima (Ctrl + F) trova le azioni per nome, gruppo o tasto. **Ripristina predefiniti**, accanto a Indietro, restituisce a ogni azione i tasti predefiniti dopo la tua conferma.

La stessa scheda contiene il cursore **Sensibilità del mouse** e l'interruttore **Ritocchi all'inventario**. I pulsanti del mouse non possono essere riassegnati.

## Vedi anche

- [[guide:first-day|Il tuo primo giorno]]
- [[guide:combat|Combattimento]]: colpi, ricarica, colpi critici e scudi.
- [[guide:commands|Comandi]]

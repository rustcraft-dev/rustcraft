module: rustcraft:electricity
# Elettricità

L'elettricità trasporta energia dalle macchine che la producono alle macchine che la usano. Brucia combustibile in un [[CombustionGenerator|generatore a combustione]], oppure prendila dal sole, dal vento, dall'acqua e dai temporali; stendi [[PowerCable|cavi elettrici]] fino alle tue macchine; conserva ciò che avanza nelle [[Battery|batterie]]. Con essa, le [[InductionFurnace|fornaci a induzione]] fondono senza combustibile proprio, una [[Drill|trivella]] scava un pozzo fino in fondo al mondo e una [[TeslaCoil|bobina di Tesla]] protegge la tua base di notte.

La potenza si misura in watt (W): ciò che una macchina produce o consuma ogni secondo. L'energia si misura in joule (J): ciò che una batteria contiene. I valori grandi usano un prefisso: 1 kW è 1000 W, 1 kJ è 1000 J. Una macchina da 1 kW che lavora per un secondo consuma 1 kJ.

La maggior parte delle macchine si fabbrica con una [[CopperCoil|bobina di rame]], otto fili di rame intorno a un lingotto di ferro.

{{recipe CopperCoil}}

## Reti

- I blocchi elettrici che si toccano per una faccia sono collegati: cavo con cavo, cavo con macchina, macchina con macchina. Non c'è verso da sbagliare.
- Tutti i blocchi collegati insieme formano una rete. A ogni istante la rete distribuisce ciò che i suoi produttori generano fra i suoi consumatori.
- Sole, vento e acqua danno per primi, gratis. I generatori bruciano solo per il resto, e per caricare le batterie.
- Ciò che i consumatori non usano carica le batterie. Quando i produttori non bastano, le batterie coprono la differenza.
- Quando neanche le batterie ce la fanno, ogni consumatore riceve la stessa quota di ciò che chiede e lavora altrettanto più lento: la rete è *a secco*.
- L'energia gratuita che nessun consumatore usa e nessuna batteria accumula va persa: una turbina gira comunque.
- Un cavo si illumina finché la sua rete trasporta energia.
- Una rete può essere molto grande, ma non infinita: oltre 32.768 blocchi, non scorre più nulla.
- Nulla esplode, brucia o si rompe per un errore di cablaggio.

{{recipe PowerCable}}

## Produttori

### Generatore a combustione

[[CombustionGenerator]] (1,5 kW): brucia qualsiasi combustibile da fornace. Aprilo (pulsante destro) e metti il combustibile nel suo slot, oppure lascia che un [[Funnel|imbuto]] sul lato lo alimenti; un imbuto sopra non gli dà nulla. Un combustibile fornisce 20 J per ogni tick in cui brucerebbe in una fornace: un [[Coal|carbone]] contiene 32 kJ, circa 21 secondi a piena potenza. Il generatore brucia solo per l'energia che la sua rete usa, quindi un carbone fonde tanti oggetti in una fornace a induzione quanti in una fornace (8), solo più in fretta. Brilla e fuma mentre brucia.

{{recipe CombustionGenerator}}

### Pannello solare

[[SolarPanel]] (150 W): produce energia dalla luce del giorno: tutta la potenza a mezzogiorno, meno al mattino e alla sera, nulla di notte. La pioggia la dimezza, un temporale la riduce a un quarto. Ha bisogno del cielo aperto: nessun blocco sopra, nemmeno il vetro. Controlla il cielo ogni 5 secondi. Sei pannelli alimentano una fornace a induzione a mezzogiorno.

Nel [[guide:space|Vuoto]], sopra y 1500, il sole è al massimo: un pannello che vede il cielo dà il doppio della sua potenza di mezzogiorno, 300 W, con qualsiasi meteo, purché nessun pianeta gli faccia ombra. Vicino al Sole dà di più, lontano di meno.

{{recipe SolarPanel}}

### Turbina eolica

[[WindTurbine]] (1,2 kW): produce energia dal vento, che cresce con l'altezza: nulla al livello del mare (y 62) o sotto, tutta a 64 blocchi sopra il mare (y 126) e più in alto, metà a metà strada. Il meteo decide quanto ottiene lì: 60% della sua potenza col sereno, 90% con la pioggia, 120% col temporale. Raffiche lente spostano quel valore del 20% in su o in giù nell'arco di mezzo minuto.

Il suo rotore gira davanti alla faccia rivolta verso di te quando l'hai piazzata: un disco di raggio 3 blocchi, largo 7 blocchi senza gli angoli, intorno alla cella davanti a quella faccia. Tieni quel disco libero da blocchi e dal disco di un'altra turbina: due turbine affiancate hanno bisogno di 7 blocchi dall'una all'altra. Altrimenti il rotore non può girare: la turbina mostra solo il mozzo, non produce nulla e dice *Bloccato*. Controlla il proprio disco ogni 2 secondi.

{{recipe WindTurbine}}

### Ruota idraulica

[[WaterWheel]] (fino a 1,28 kW): produce energia dall'acqua in movimento. Il suo asse punta verso dove stavi quando l'hai piazzata, e la ruota, larga 3 blocchi, sta di traverso a quell'asse: le sue pale pescano nelle 8 celle intorno al blocco della ruota, sul piano della ruota. Ciascuna che contiene acqua che scorre vale un punto, ciascuna che contiene acqua che cade ne vale due; l'acqua ferma, una sorgente, non vale nulla. Un punto dà 80 W, quindi acqua che cade in tutte e otto le celle dà 1,28 kW. Controlla la sua acqua ogni 2 secondi.

{{recipe WaterWheel}}

### Parafulmine

[[LightningRod]] (500 kJ per fulmine): cattura i fulmini. Durante un temporale, un fulmine previsto entro 64 blocchi da un parafulmine che vede il cielo cade invece sul parafulmine più vicino (vedi [[guide:weather|il meteo]]). I suoi 500 kJ vanno subito nelle batterie della rete del parafulmine, oltre i 2 kW che una batteria accetta di solito, fino a quanto possono contenere; il resto va perso. Un fulmine riempie una batteria e un quarto di un'altra: collegalo a due. Il parafulmine resta incandescente per 5 secondi dopo un fulmine. Un parafulmine con un blocco sopra, o che riceve il segnale, non cattura nulla.

{{recipe LightningRod}}

## Accumulo

[[Battery]] (400 kJ): riceve e fornisce fino a 2 kW. La sua faccia frontale mostra quanto è piena, in quattro barre. Piena, alimenta una fornace a induzione per circa 8 minuti. Se la rompi, perde la carica.

{{recipe Battery}}

## Macchine

### Fornace a induzione

[[InductionFurnace]] (800 W): una fornace senza combustibile. A piena potenza fonde un oggetto in 5 secondi per 4 kJ, il doppio più veloce di una fornace; a secco, rallenta. La sua finestra è quella di una fornace, con una barra di energia al posto del combustibile. Un imbuto sopra la riempie e uno sotto la svuota, come per una fornace; un imbuto di lato non le dà nulla. Brilla mentre lavora.

{{recipe InductionFurnace}}

### Trivella

[[Drill]] (2 kW): scava la colonna 3×3 sotto di sé, uno strato alla volta, fino al fondo del mondo. In ogni strato scava prima le otto celle intorno al centro, da nord in senso orario, poi il centro, dove posa un tubo di trivellazione prima di scendere. Un blocco costa 1 kJ, più 1,5 kJ per punto della sua durezza: terra 1,75 kJ, pietra 3,25 kJ, un secondo e mezzo a piena potenza. Uno strato di pietra richiede circa 15 secondi.

Ciò che scava entra nel contenitore sopra la trivella, oppure in uno accanto: nord, est, sud, poi ovest. Senza contenitori lì, cade sopra la trivella. Rompi la trivella e il suo tubo scompare con essa; il tubo non è un oggetto e non lascia nulla.

Non scava mai uno strato che non possa scavare per intero. Si ferma e dice perché:

- quando tutti i suoi contenitori sono pieni: *Pieno*;
- davanti ad acqua, lava o un blocco sott'acqua: *Allagato*;
- davanti a un blocco che nulla rompe, come roccia madre o ossidiana: *Blocco indistruttibile*;
- davanti a un blocco che contiene qualcosa, come un baule, una fornace o una macchina elettrica: *Ha urtato un contenitore*;
- davanti a un luogo che nessuna esplosione può rompere, come un'area protetta da una mod, un portale o qualsiasi punto in un mondo dove le esplosioni non rompono blocchi: *Schermato*;
- sul fondo del mondo: *Arrivato in fondo*.

Un operatore può vietare le trivelle: in un mondo la cui regola *drilling* è disattivata (*/gamerule drilling false*), una trivella non scava nulla e non chiede energia: *Vietato da una regola*.

{{recipe Drill}}

### Bobina di Tesla

[[TeslaCoil]] (2 kW): difende una base. Carica una riserva di 2 kJ, in un secondo da vuota. Al massimo una volta al secondo, carica, colpisce la creatura ostile più vicina che vede entro 8 blocchi dalla sua sommità: un arco da 6 danni (3 cuori) e una piccola spinta, che spende la riserva. Non colpisce mai un giocatore, un abitante, una creatura addomesticata, un boss o un guardiano.

{{recipe TeslaCoil}}

## Portare l'energia lontano

### Pali elettrici e linee aeree

Un [[PowerPole|palo elettrico]] trasporta energia come un cavo e sostiene le linee aeree. Tieni in mano una [[WireSpool|bobina di filo]] e usala su un palo, poi su un altro palo: una linea si tende fra di essi e unisce le loro reti come se si toccassero. Ogni linea consuma una bobina.

- I due pali possono distare fino a 32 blocchi, senza nulla di solido lungo il percorso della linea.
- Un palo sostiene al massimo 4 linee. Due pali che si toccano sono già collegati.
- Usa una bobina su due pali uniti da una linea e la linea viene giù: riottieni la sua bobina.
- Rompi un palo e le sue linee vengono giù, lasciando ciascuna la propria bobina.
- Una linea trasporta energia finché i chunk di entrambi i suoi pali sono caricati.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Interruttori

Un [[Breaker]] trasporta energia come un cavo finché è chiuso. Usalo (pulsante destro) per aprirlo o chiuderlo. Un segnale lo apre finché dura; si richiude quando il segnale cessa, a meno che tu non l'abbia aperto a mano. Mentre il segnale lo tiene aperto, usarlo annulla solo un'apertura manuale. Aperto non collega nulla: divide in due la sua rete e ciascun lato funziona per conto proprio. Mettine uno tra una parte della base e il resto, e una leva accanto spegne quella parte.

{{recipe Breaker}}

## Il segnale

Elettricità e segnale lavorano insieme:

- Un produttore o una macchina che riceve il segnale si ferma: un generatore smette di bruciare, un pannello, una turbina o una ruota non produce nulla, un parafulmine non cattura fulmini, una fornace a induzione smette di fondere, una trivella smette di scavare, una bobina di Tesla smette di caricarsi e colpire. Una [[Lever|leva]] accanto a un generatore lo spegne.
- Un interruttore che riceve il segnale si apre.
- Una batteria non si ferma. Un [[Gauge|indicatore di segnale]] con una batteria dietro legge quanto è piena, come legge un baule: 0 da vuota, fino a 15 da piena.

## Il multimetro

Impugna un [[Multimeter]] e mira un blocco elettrico a portata: una scheda in alto a destra mostra ciò che legge.

- La macchina: cos'è, cosa sta facendo, la potenza che fornisce (+) o assorbe (-) e l'energia che contiene.
- La sua rete: la potenza prodotta, richiesta e fornita, l'energia accumulata rispetto a quanto le batterie possono contenere, la soddisfazione (la quota di quanto richiesto che è stata fornita) e quanti produttori, accumuli, consumatori e conduttori possiede.
- Un grafico degli ultimi 30 secondi: le barre di ciò che è stato prodotto e i segni di ciò che è stato richiesto.

{{recipe Multimeter}}

## A bordo

Un [[guide:vehicles|veicolo]] ha reti tutte sue. I suoi blocchi elettrici che si toccano sono collegati come nel mondo, e funzionano mentre naviga, rotola o vola: cavi, interruttori, batterie, pannelli solari, generatori a combustione e i componenti qui sotto. Le reti di un veicolo non si uniscono mai a quelle del mondo né a quelle di un altro veicolo, neppure dove i loro cavi si toccano: solo una spina della nave trasporta energia dall'esterno, in un solo senso, dalla riva alla nave.

- Turbine eoliche, ruote idrauliche, parafulmini, trivelle, bobine di Tesla, fornaci a induzione, rigeneratori d'aria e prese di banchina hanno bisogno del mondo intorno a sé: su un veicolo non fanno nulla e dicono *Non sui veicoli*. Una bobina di filo non vi stende alcuna linea.
- Un pannello solare a bordo ha bisogno del cielo sopra di sé, sul veicolo e nel mondo. Dà meno mano a mano che il veicolo si inclina, e nulla capovolto; nel Vuoto, il doppio della potenza di mezzogiorno, comunque sia orientato il veicolo, e nulla all'ombra di un pianeta.
- Un [[CombustionGenerator|generatore a combustione]] a bordo brucia il serbatoio del veicolo, il combustibile dei suoi motori, e non uno slot proprio: usa un combustibile su di esso (pulsante destro) e va nel serbatoio, come su un motore. Finché il veicolo è guidato in Creativa, non brucia nulla.
- Le batterie a bordo conservano la carica quando si salva il mondo, e una batteria strappata in uno schianto conserva la propria.
- Un veicolo completamente fermo in una zona non caricata del mondo sta immobile, e con lui le sue reti.

### Motore elettrico

[[ElectricMotor]] (1 kW): aziona eliche e ruote come fa un [[VehicleEngine|motore]], usando l'energia a bordo invece del combustibile. Assorbe quanto la guida richiede, fino a 1 kW, e nulla al minimo o mentre il freno tiene ferme le ruote; a piena potenza spinge forte come un motore. A corto di energia, spinge altrettanto più debole. Motori a combustione e motori elettrici uniscono la potenza: i motori a combustione danno per primi, quelli elettrici il resto. Un'elica nel Vuoto, dove non ha aria su cui spingere, non richiede nulla.

{{recipe ElectricMotor}}

### Propulsore ionico

[[IonThruster]] (3 kW): spinge il veicolo lontano dal suo ugello solo con l'elettricità, un terzo della forza di un [[VehicleThruster|propulsore]], senza bruciare né combustibile né ergol e senza bisogno d'aria: spinge nel Vuoto come a terra. Assorbe tanta parte dei suoi 3 kW quanta ne chiede la manetta; a corto di energia, spinge più debole. Debole com'è, è fatto per la crociera nel Vuoto senza ergol, col sole dei suoi pannelli: lascia il decollo agli [[RocketNozzle|ugelli a razzo]]. Il suo getto brilla di ciano mentre spinge.

{{recipe IonThruster}}

### Spina della nave e presa di banchina

Una [[ShipPlug|spina della nave]] su un veicolo lo ricarica da una [[ShoreSocket|presa di banchina]] nel mondo, su una rete di terra: un molo, una pista d'atterraggio, una stazione.

- Piazza la presa dove sosta la nave, sulla rete di terra, e la spina sulla nave nel punto in cui la sua faccia frontale poggia contro la presa quando la nave è ormeggiata. Una spina piazzata contro un blocco guarda lontano da esso; una presa guarda verso di te quando la piazzi.
- La spina è collegata finché il veicolo sosta: ancorato, o più lento di mezzo blocco al secondo. Una volta inserita, si scollega solo oltre un blocco al secondo. Scollegata, dice *Scollegato*.
- L'energia va in un solo senso, dalla riva alla nave: la presa assorbe fino a 4 kW dalla sua rete, e la spina li fornisce alle batterie e alle macchine a bordo come farebbe un generatore, tramite un tampone da 8 kJ. A bordo viene dopo il sole e prima che i generatori brucino il serbatoio. Nulla si crea o si perde lungo il percorso. Una nave con le batterie piene non assorbe nulla: la presa dice *Pieno*.
- Una presa alimenta una spina. Le loro facce frontali si illuminano, con un clic, finché scorre energia. Scollegata, la spina cede ancora ciò che resta nel suo tampone.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### Al timone

Al timone di un veicolo con batterie, la riga sopra la barra rapida somma la loro carica, tutte insieme, oppure dice che sono scariche. Con motori elettrici o propulsori ionici a bordo, dice *A corto di energia* quando hanno ricevuto meno di metà di quanto chiesto: le batterie si stanno esaurendo.

Il [[Multimeter|multimetro]] legge i blocchi di un veicolo come quelli del mondo: mirane uno a portata, da bordo o da accanto.

## Cosa dice una macchina

| Stato | Significato |
|---|---|
| In funzione | Lavora: un produttore fornisce, una macchina riceve tutto ciò che chiede, un cavo o un interruttore trasporta energia. |
| Inattivo | Non ha nulla da fare: nulla da fondere, una bobina di Tesla carica in attesa, un produttore la cui potenza non serve a nessuno, una batteria che non prende né dà, un parafulmine in attesa del fulmine. |
| A secco | Una macchina che riceve meno di quanto chiede, e lavora altrettanto più lenta. |
| Fermato dal segnale | Riceve il segnale. |
| Niente combustibile | Un generatore senza nulla da bruciare. |
| Niente cielo | Un pannello solare o un parafulmine con un blocco sopra. |
| Notte | Un pannello solare di notte. |
| Niente vento | Una turbina eolica al livello del mare o sotto. |
| Bloccato | Una turbina eolica il cui disco contiene un blocco, o il disco di un'altra turbina. |
| Niente acqua | Una ruota idraulica senza acqua che scorre o cade intorno al suo asse. |
| Pieno | Una batteria carica al massimo; una trivella coi contenitori pieni; un [[AirRegenerator|rigeneratore d'aria]] la cui stanza è piena d'aria; una [[ShoreSocket|presa di banchina]] la cui nave non accetta altro. |
| Allagato | Una trivella che ha raggiunto acqua, lava o un blocco sott'acqua. |
| Blocco indistruttibile | Una trivella che ha raggiunto un blocco che nulla rompe. |
| Ha urtato un contenitore | Una trivella che ha raggiunto un blocco che contiene qualcosa. |
| Schermato | Una trivella che ha raggiunto un luogo che nessuna esplosione può rompere. |
| Arrivato in fondo | Una trivella sul fondo del mondo. |
| In carica | Una batteria che riceve energia. |
| In scarica | Una batteria che cede energia. |
| Aperto | Un interruttore aperto. |
| Non collegato | Non tocca alcun altro blocco elettrico. |
| Rete troppo grande | La sua rete supera il limite: non scorre nulla. |
| Non sui veicoli | Una turbina eolica, una ruota idraulica, un parafulmine, una trivella, una bobina di Tesla, una fornace a induzione, un rigeneratore d'aria o una presa di banchina su un veicolo: ha bisogno del mondo intorno e lì non fa nulla. |
| Vietato da una regola | Una trivella in un mondo la cui regola *drilling* è disattivata. |
| Non sigillato | Un [[AirRegenerator|rigeneratore d'aria]] che non respira in una stanza sigillata: murato, all'aria aperta o in una stanza con un buco. Non chiede energia. |
| Solo sui veicoli | Una [[ShipPlug|spina della nave]], un [[ElectricMotor|motore elettrico]] o un [[IonThruster|propulsore ionico]] nel mondo: funziona solo su un veicolo e qui non fa nulla. |
| Scollegato | Una [[ShipPlug|spina della nave]] la cui faccia frontale non poggia contro alcuna [[ShoreSocket|presa di banchina]], o una presa contro cui non poggia alcuna spina. Una spina è collegata solo mentre il veicolo sosta: ancorato o quasi fermo. |

## Buono a sapersi

- Partecipano solo i blocchi nei chunk caricati: una rete che entra in un chunk non caricato funziona senza ciò che si trova lì.
- L'acqua e la lava che scorrono non portano mai via un blocco elettrico né il tubo di una trivella: si fermano contro di essi come contro un muro.

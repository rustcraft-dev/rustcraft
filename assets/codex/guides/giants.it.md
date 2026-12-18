# Giganti

Tre famiglie di creature molto più grandi di qualsiasi altra, da 8 a 128 blocchi: il [[mob:Titan]], il [[mob:EmberWyrm]] e il [[mob:Behemoth]]. Ciascuna arriva a qualsiasi dimensione, la stessa creatura in scala, così da vedere quale taglia rende meglio. Un gigante cambia il terreno che attraversa: i piedi di un titano schiacciano la foresta, il soffio di un wyrm le dà fuoco, la carica di un behemoth ci apre una strada in mezzo. Per ora non compaiono mai da soli: qualcuno deve evocarli.

## Evocarne uno

- */giant titan*, */giant wyrm* o */giant behemoth*, seguiti da una dimensione in blocchi se la vuoi, fanno comparire un gigante a una volta e mezza la sua dimensione davanti a te, rivolto verso di te; un wyrm compare in aria lì davanti. Senza dimensione, usa quella del suo modello. La dimensione resta compresa tra 8 e 128.
- */giant kill* abbatte il gigante più vicino a te: cade e lascia ciò che lascia, come se fosse stato ucciso.
- Sono comandi da operatore su un server; in giocatore singolo puoi eseguirli. Vedi [[guide:commands|i comandi]].
- In Creativa, ogni famiglia ha quattro uova generatrici nella scheda Creature, dalla più piccola alla più grande:

{{table giants.eggs | Gigante | Uovo | Dimensione | Salute}}

La dimensione di un titano o di un behemoth è la sua altezza in piedi; quella di un wyrm, la sua apertura alare. La sua salute cresce più in fretta della dimensione: grande il doppio, quasi tre volte più duro da abbattere.

## Avvertiti da lontano

- Un gigante si vede fino a dove si vede il terreno, e ancora oltre in base alla sua dimensione: spunta sopra l'orizzonte dei chunk che vedi.
- I suoi passi scuotono la visuale, tanto più forte quanto più è grande e vicino. Li senti un attimo dopo averli avvertiti, perché il suono impiega tempo ad arrivare; la sua voce si sente fino a otto volte la sua dimensione.
- Mentre combatte, i giocatori vicini vedono la sua barra: nome, dimensione e salute.

## Cosa rompono

Un gigante passa attraverso piante, foglie e legno, e rompe il vetro e ciò che cede al tocco. Da 24 blocchi schiaccia anche il suolo (terra, sabbia, ghiaia), da 48 la pietra, ma mai la roccia madre, l'ossidiana né ciò che contiene qualcosa (bauli, fornaci). Da 40 blocchi le sue impronte affondano nel terreno. Nulla di ciò che rompe lascia oggetti.

La regola del mondo *giant_breaking* (Regole avanzate, o */gamerule giant_breaking false*) lascia il mondo com'è: i giganti allora non rompono nulla, non incendiano nulla e non formano tumuli, ma i loro colpi feriscono comunque.

## Il Titano dei Tumuli

Neutrale: vaga lontano e si ferma a guardarsi intorno. Si rivolta contro chi lo colpisce, o resta ai suoi piedi per 3 secondi, e ruggisce. Poi sceglie il colpo in base a quanto sei lontano:

- ai suoi piedi, **calpesta**: un piede alzato in alto, poi sbattuto giù, un cratere e vieni scagliato in aria;
- un po' più lontano, **spazza** col pugno all'altezza del ginocchio, schiacciando ciò che attraversa e scagliandoti lontano;
- ancora più lontano, **lancia** un masso: lo strappa dal terreno davanti a sé, lasciando una buca, e il masso esplode dove atterra.

Ogni colpo è lento ad arrivare, più lento quanto più il titano è grande: osserva il piede, il braccio, le mani nel terreno e scansa. Ucciso, cade in avanti, appiattendo gli alberi sotto di sé, e il suo corpo diventa un tumulo, un lungo cumulo di pietra, pietrisco e ghiaia coperto d'erba, con minerali nel cuore: ferro, oro da 32 blocchi, diamanti da 64.

## Il Wyrm di Brace

Ostile: volteggia alto sopra il punto in cui è stato evocato e dà la caccia a ogni giocatore in Sopravvivenza che si avvicina. Ruggisce, poi fa **passaggi radenti**: si getta in picchiata per passarti basso sopra la testa e **soffia fuoco** al passaggio, un cono che incendia alberi e terreno e ustiona chiunque ci stia dentro, poi risale e vira per il passaggio successivo. Il fuoco poi si propaga da solo.

Dopo tre passaggi **atterra** su un terreno alto vicino a te: la folata delle sue ali ti respinge indietro, morde se sei a portata, ruggisce e ridecolla. A terra è il momento di colpirlo. Sotto metà salute torna giù più presto. Ucciso, precipita dal cielo, scava un cratere dove colpisce e appiattisce gli alberi dove si abbatte.

## Il Behemoth di Pietra

Territoriale: pascola e trotterella. Si rivolta contro chi lo colpisce o si avvicina troppo, e ruggisce raspando il terreno. Poi **carica** dritto verso il punto in cui eri, molto più veloce di quando cammina, aprendo una strada attraverso tutto ciò che la sua dimensione rompe e scagliando in alto e lontano chiunque incontri.

Una carica che sbatte contro qualcosa che non può rompere, o contro una salita troppo ripida, lo **stordisce** per qualche secondo: il suo momento debole, in cui i tuoi colpi gli infliggono il doppio del danno. Un behemoth piccolo resta stordito da una collina di terra, uno più grande solo dalla pietra o da una parete rocciosa. Ucciso, cade su un fianco.

## Cosa lasciano

Un gigante ucciso lascia ferro, poi oro da 32 blocchi e diamanti da 64, tanto di più quanto più è grande, e moltissima esperienza. I giocatori vicini quando cade contano come se l'avessero sconfitto. Un titano lascia anche il proprio tumulo.

## Buono a sapersi

- Un gigante non combatte nessuno in un mondo Pacifico, né un giocatore in Creativa.
- I suoi colpi feriscono più forte quanto più è grande, ma nessun colpo toglie più di 36 punti salute prima che conti la difficoltà: un giocatore con armatura completa sopravvive a un colpo.
- Un gigante non scompare mai. Quando il mondo viene ricaricato ha dimenticato lo scontro e riparte calmo.

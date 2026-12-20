# Treni

Una ferrovia tutta tua, su binari che curvano: posa la linea, mettici sopra una locomotiva e le sue carrozze, accendi il fuoco e guida. Chiunque sia a bordo cammina, si siede, dorme e cucina mentre il paesaggio scorre. I treni non hanno niente a che fare con le [[Rail|rotaie]] e i carrelli da miniera, che continuano a funzionare come sempre.

## In cinque minuti

- Fabbrica un [[TrackLayer|posabinari]] e tieni delle [[Rail|rotaie]] nell'inventario.
- Con il posabinari in mano, fai clic destro sul terreno dove comincia la linea, cammina, fai clic destro dove deve andare, e ancora.
- Metti una [[LocomotiveCrate|locomotiva]] sul binario, rivolta nella direzione in cui deve partire, poi una [[CoachCrate|carrozza]] subito dietro. Si agganciano da sole.
- Fai clic destro sulla [[SteamBoiler|caldaia]] con del carbone in mano, qualche volta.
- Fai clic destro sul [[VehicleHelm|timone]] nella cabina per sederti, e spingi in avanti.

## Posare il binario

{{recipe TrackLayer}}

- Il **clic destro** fissa l'inizio. Ogni clic destro successivo posa il binario fino a dove miri, in un solo arco che prosegue il binario precedente senza angoli. Lo vedi prima di posarlo: verde quando si può posare, rosso quando non si può, e la riga sopra la barra rapida dice perché.
- Il **clic sinistro** annulla l'inizio. Fai clic destro vicino alla fine di un binario per proseguire da lì. Mira alla fine di un altro binario per unirti a esso: è così che si chiude un anello.
- **Accovacciati e fai clic destro** per togliere il tratto a cui miri e riavere le sue rotaie. Un binario sotto un treno resta.
- Una rotaia posa due blocchi di binario. In Creativa non costa nulla.
- Un tratto sale al massimo del 4 %, cioè 4 blocchi su 100, e una curva ha un raggio di almeno 24 blocchi. Mira più lontano per una curva più ampia.
- Il terreno sotto il binario si prepara da solo: una trincea attraverso una collina, un riempimento sopra un avvallamento, un ponte con i suoi piloni sopra una valle o l'acqua. Non si paga nulla, e non se ne ricava nessun blocco. Bauli e altri blocchi che contengono qualcosa restano dove sono: toglili tu, perché un treno si ferma davanti a loro.

## I vagoni

- [[LocomotiveCrate]]: una caldaia, e una cabina con il suo timone.
- [[CoachCrate]]: sedili lungo un corridoio.
- [[SleepingCarCrate]]: letti e una fornace.
- [[FreightCarCrate]]: bauli.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Metti una cassa su un binario, con spazio per l'intero vagone. Due vagoni che si incontrano piano si agganciano, e passi dall'uno all'altro attraverso le porte alle loro estremità. Fai clic destro su un [[Coupler|gancio di traino]] a mani vuote per sganciare i vagoni dietro di esso.

Un vagone è fatto di blocchi normali: rompili, piazzane altri, ridipingilo tutto. Bauli, barili, fornaci e letti funzionano a bordo, anche mentre il treno corre. In un letto a bordo dormi tutta la notte, ma non ci torni dopo una morte: a quel punto sarà lontano.

### Costruirne uno tuo

- Metti un [[Bogie|carrello ferroviario]] su un binario: è già un vagone, lungo un blocco. Costruisci sopra e intorno.
- Metti un secondo carrello in linea con il primo, qualche blocco più in là: ora il vagone prende le curve con entrambi, come fa un vagone lungo.
- Un [[Coupler|gancio di traino]] a ogni estremità, in linea con i carrelli, gli permette di unirsi a un treno.
- Con una [[SteamBoiler|caldaia]] e un [[VehicleHelm|timone]], diventa una locomotiva.
- Tienilo largo al massimo cinque blocchi, o sfregherà contro le gallerie.

## Guidare

- **Avanti, indietro**: una tacca di regolatore in più, o in meno: quattro in avanti, due all'indietro.
- **Sinistra, destra**: la direzione da prendere al prossimo scambio.
- **Salta**: frena finché lo tieni premuto.
- **Accovacciati**: il fischio.
- **Lascia il timone** (F): lascia il sedile.

Ogni tacca è una velocità, 6 blocchi al secondo in più della precedente. Il regolatore resta dove lo lasci: impostalo, alzati e fai una passeggiata nel treno. Frena da solo prima della fine del binario, prima di un blocco che lo ingombra e prima di altri vagoni. Senza nessuno al timone, rallenta anche per le curve.

- **Il fuoco**: la caldaia brucia tutto ciò che brucia una fornace. La pressione impiega una ventina di secondi a salire, e scende quando il fuoco si spegne. Più tiri, più in fretta se ne va il combustibile.
- **Il carico**: una caldaia divide la sua forza fra tutti i vagoni. Con un treno lungo, o in salita, mettine due.
- **Le curve**: più la curva è stretta, più va presa piano: 24 blocchi al secondo con un raggio di 48, 17 con un raggio di 24. La riga sopra la barra rapida ti avvisa. Un quarto più veloce di così, con qualcuno al timone, il treno esce dai binari.

## Fuori dai binari

Un treno che deraglia prosegue sul terreno come può, e rompe ciò che incontra. I suoi vagoni sono ancora lì: fai clic destro su ognuno con il posabinari, vicino a un binario, per rimetterlo a posto. La regola *derailing* disattiva gli incidenti: */gamerule derailing false*.

## Comandi

Per gli operatori: */track lay 100 left 60 90* posa cento blocchi dritti, poi un quarto di cerchio di raggio 60 verso sinistra; */track lift* toglie il tratto più vicino; */train spawn locomotive* mette un vagone pronto sul binario più vicino, e */train remove* toglie il vagone più vicino.

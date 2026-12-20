module: space
# Stazioni orbitali

Una stazione è una base che gira intorno alla Terra. Costruiscila nello spazio aperto, alta sopra il suolo, con qualsiasi blocco del gioco; fondala con un [[OrbitalCore|nucleo orbitale]], e da quel momento viaggia sulla sua orbita, con tutto ciò che contiene, mentre vivi a bordo. Vedi [[guide:living-in-space|Vivere nello spazio]] per l'aria e la tuta.

## Fondare una stazione

1. Fabbrica un [[OrbitalCore|nucleo orbitale]] a terra: ferro, vetro e rame.
2. Sali nello spazio aperto, oltre la Voûte e prima dell'anello di asteroidi, e costruisci lì. Tutto ciò che vuoi nella stazione deve toccare il nucleo, faccia a faccia, attraverso altri blocchi: muri, pavimenti, bauli, macchine.
3. Fai clic destro sul nucleo. La schermata **Fonda una stazione** chiede un nome e un'orbita, e indica per ogni orbita quanto dura un giro, quanto veloce va la stazione e quanta parte di ogni giro trascorre all'ombra della Terra.
4. Premi **Fonda**. Ogni blocco unito al nucleo entra nella stazione, con ciò che contengono bauli, fornaci e batterie. Tu, gli altri giocatori intorno e le navi accanto venite portati con lei, alla velocità che avevate: nulla sembra muoversi, ma ora sei a bordo.

Una stazione contiene fino a 50.000 blocchi, entro 256 blocchi dal suo nucleo su ogni lato. Se non può essere fondata, la schermata dice perché: troppo vicina al suolo, troppo vicina all'anello o a un pianeta, non nello spazio aperto o troppo grande.

## Le tre orbite

- **Bassa**: un cerchio intorno alla Terra attraverso il punto in cui l'hai fondata, vicino al piano dell'equatore. Più la stazione è bassa, più breve è il giro.
- **Polare**: un cerchio attraverso lo stesso punto che passa sopra entrambi i poli: vede passare sotto di sé l'intera Terra.
- **Fissa**: la stazione ruota con la Terra e resta sopra lo stesso punto del suolo, a qualsiasi altezza. Sopra una Terra che non ruota, resta ferma.

La quota di ombra conta per i [[SolarPanel|pannelli solari]]: una stazione all'ombra della Terra non ne ricava nulla. Le batterie la tengono attiva durante il passaggio.

## Vivere a bordo

All'interno della sua stazione, una stazione è il mondo normale: bauli, fornaci, colture, energia, segnale e modalità Architetto funzionano come a terra. Nulla pesa e non c'è aria, come ovunque nello spazio aperto: sigilla le stanze e riempile, indossa una tuta fuori, vola con un jetpack. La Terra e il sole scorrono mentre la stazione viaggia: sulla maggior parte delle orbite la Terra nasconde il sole per una parte di ogni giro.

Rompere il nucleo non annulla la stazione: resta sulla sua orbita.

## Peso a bordo: il generatore di gravità

Un [[GravityGenerator|generatore di gravità]] dà a una stanza sigillata il peso del suolo. Fabbricalo con ferro, rame e una [[Battery|batteria]], mettilo in una parete della stanza, con la faccia verso l'interno, e alimentalo.

- Il suo peso tira sempre verso il basso, ovunque vada la stazione: costruisci pavimenti, non pareti su cui stare in piedi.
- Consuma 2 kW ogni 1 000 caselle della sua stanza. Se riceve meno, la stanza pesa meno, in proporzione; senza energia, niente.
- La stanza deve essere sigillata: apri una porta o rompi una parete, e la stanza non pesa nulla finché non viene richiusa. In una stazione una stanza può arrivare a 32 768 caselle, otto volte quanto può essere a terra o nello spazio aperto: una sala, un hangar.
- Un [[GravityCrystal|cristallo di gravità]] vicino ha ancora la meglio su di esso. Giocatori, animali e oggetti a terra lo sentono tutti; l'HUD mostra quanto pesi dove pesi meno che a terra.

## Hangar

Un hangar fa entrare e uscire le navi senza perdere la sua aria.

- **I pannelli da hangar** ([[HangarPanel|pannello da hangar]]) formano la sua porta. I pannelli uniti faccia a faccia sono una sola porta, di qualunque dimensione, fino a 1 024 pannelli. Un segnale su uno qualsiasi, una leva, un pulsante o un cavo, li ritrae tutti insieme: un pannello ritratto è una cornice sottile che giocatori, navi e aria attraversano. Quando il segnale cessa, la porta torna, ma mai su un giocatore o una nave: aspetta che il passaggio sia libero.
- **Le tende d'aria** ([[HangarCurtain|tenda d'aria]]) trattengono l'aria. Collegale a una rete elettrica come qualsiasi macchina: alimentato, ogni blocco è un velo di luce tenue che tiene dentro l'aria della stanza, mentre giocatori, navi e oggetti lo attraversano. Senza energia, o spenta dal segnale, una tenda è solo un'apertura. Ogni blocco consuma 100 W.

Metti una parete di tende appena dentro la porta: apri i pannelli e l'hangar conserva la sua aria mentre una nave attraversa la tenda. Richiudili prima che manchi l'energia.

## Tornare

Lascia la stazione volando fuori da essa, con un jetpack o una nave, abbastanza lontano dai suoi blocchi: torni nello spazio aperto, continuando a muoverti con la stazione. Da lì, scendi verso la Terra come da qualsiasi viaggio spaziale. Per tornare alla stazione, vola verso di essa come verso una nave: una volta vicino, sei di nuovo a bordo.

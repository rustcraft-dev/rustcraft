# La modalità Architetto

La modalità Architetto modella il mondo a grandi tratti: un pavimento, un muro, un blocco di pietra, una cupola di vetro, una cavità in una collina, un edificio copiato e ripiazzato più in là. È riservata agli **operatori** in **Creativa**: in giocatore singolo, sei tu. Premi **Tab** per attivarla e disattivarla; un pannello in alto a sinistra mostra le sue impostazioni e i suoi tasti.

Mentre è attiva, i pulsanti del mouse disegnano invece di rompere e piazzare, e arrivano molto lontano: circa 128 blocchi.

## Disegnare un riquadro

- **Due clic destri** costruiscono. Il primo clic parte dalla faccia che stai mirando; sposta la mira e il riquadro cresce sul piano di quella faccia, in verde; il secondo clic lo piazza, con il blocco che hai in mano.
- **Due clic sinistri** scavano, in rosso: i blocchi del riquadro diventano aria.
- **Alt e due clic** selezionano, in blu, senza cambiare nulla.
- Tra i due clic, la **rotella** ispessisce il riquadro: verso l'alto alza una costruzione o approfondisce uno scavo, verso il basso fa l'opposto. Con **Ctrl** si sposta di 8 blocchi a scatto.
- L'altro pulsante annulla il disegno.

Sotto il mirino compaiono le dimensioni del riquadro e il numero di blocchi mentre disegni. Una modifica contiene al massimo 2.097.152 blocchi: un riquadro più grande appare in rosso e viene rifiutato.

## La selezione

L'ultimo riquadro disegnato è la selezione, contornata in blu. Mira uno dei suoi lati e gira la rotella: quel lato viene spinto fuori o tirato dentro, e una croce lo contrassegna. Poi, con **Alt** e una lettera:

- **Alt+F** la riempie con il blocco in mano, **Alt+D** (o **Canc**) la svuota.
- **Alt+R** sostituisce, al suo interno, ogni blocco uguale a quello che miri con il blocco in mano, oppure con aria se hai la mano vuota.
- **Alt+C** la copia, **Alt+X** la taglia, **Alt+V** la incolla: la copia segue la tua mira in arancione, la rotella la ruota di un quarto di giro alla volta, un clic destro la piazza quante volte vuoi e un clic sinistro termina l'incollatura.
- **Alt+E** la impila: le copie si allineano nella direzione in cui guardi, la rotella le conta (fino a 64) e un clic destro le piazza. Un muro più lungo, una torre più alta, una fila di pilastri.
- **Alt+Q** dimentica la selezione.

Le lettere sono quelle stampate sulla tua tastiera: su una tastiera AZERTY, **Alt+Z** è il tasto con la Z.

## Forme, riempimenti e maschere

- **Alt+S** cambia la forma disegnata nel riquadro: un riquadro, un cilindro verticale o una sfera. Il disegno mostra i suoi anelli.
- **Alt+H** cambia il riempimento: pieno, cavo (un guscio spesso un blocco), pareti (senza pavimento né soffitto) o spigoli (un telaio).
- **Alt+M** cambia la maschera: su tutto, solo nell'aria (ciò che c'è resta) o solo sui blocchi (l'aria resta aria: una collina rivestita con un'altra pietra).
- **Alt+B** mescola a caso tutti i blocchi della tua barra rapida, per un suolo di pietra e ghiaia o un muro di mattoni consunti.
- **Alt+A** sceglie se un'incollatura piazza anche la propria aria, svuotando ciò che copre (una copia esatta, l'impostazione predefinita), oppure lascia intatto ciò che c'è già.

Lo scavo e lo svuotamento seguono la forma, ma svuotano sempre tutto il volume.

## Progetti

Un progetto è una costruzione salvata in un tuo file, che puoi piazzare in qualsiasi altro mondo: un altro dei tuoi mondi, o un server su cui sei operatore.

- Seleziona la costruzione (**Alt** e due clic), poi **Alt+P** apre i tuoi progetti. Scrivi un nome e premi **Invio**: la selezione viene salvata così com'è, con l'orientamento dei blocchi e l'aria inclusa. Gli appunti non cambiano.
- In un altro mondo, **Alt+P**, poi **Piazza** accanto a un progetto: segue la mira in arancione come un'incollatura, la rotella lo ruota e un clic destro lo piazza, quante volte vuoi. **Alt+Z** lo annulla.
- Un progetto è un file della cartella *blueprints* nella cartella di gioco, con il suo nome come nome del file: copialo per condividerlo con un amico, che lo mette nella sua. È anche una mappa salvata, che un pacchetto può piazzare dalla propria cartella *maps*.
- I blocchi che il mondo in cui lo piazzi non possiede (quelli di un pacchetto mancante) vengono lasciati vuoti, e il gioco li elenca. I bauli vengono piazzati vuoti, e si conservano solo i blocchi.

**Elimina** chiede conferma prima di rimuovere un progetto per sempre.

## Annulla e ripeti

**Alt+Z** annulla la tua ultima modifica, **Alt+Y** la ripete. Il server conserva le tue ultime 32 modifiche finché resti nel mondo; ogni operatore annulla solo le proprie. Una modifica grande viene applicata nell'arco di qualche secondo: il pannello mostra a che punto è arrivata, e i tuoi ordini successivi attendono.

## In chat

- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape]* riempie il riquadro tra due angoli: *~* indica la tua posizione, *~3* tre blocchi da essa. *air* lo svuota. Esempio: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- */undo* e */redo* annullano e ripetono, come **Alt+Z** e **Alt+Y**.

Vedi [[guide:commands|i comandi]] per gli altri.

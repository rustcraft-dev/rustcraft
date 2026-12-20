module: rustcraft:villages
# Abitanti e commercio

Ogni villaggio ha abitanti di otto professioni: contadini, fabbri, cartografi, pescatori,
pastori, bibliotecari, guaritori e muratori. Comprano ciò che hai in abbondanza in cambio di [[Coin|Monete]],
e vendono cibo, attrezzi, armature, lana, libri, pozioni, pietra e la strada per il dungeon più vicino.

## Come commerciare

- Usa un abitante (clic destro) per aprire le sue offerte.
- Uno scambio prende dal tuo inventario ciò che costa e ti dà la merce. Viene rifiutato se non
  puoi pagare.
- La finestra di scambio si chiude se ti allontani di più di **5 blocchi**.
- Il tuo primo scambio ti fa ottenere l'obiettivo [[page:achievements|Un prezzo giusto]].

### Monete

Le monete sono l'unico denaro, e niente le fabbrica. Guadagnale vendendo agli abitanti, oppure trovale:
i bauli dei relitti ne contengono da 2 a 9 una volta su due, i bauli dei tesori sepolti da 8 a 24, e un
tesoro pescato può valere 4 monete. Vedi [[guide:structures|strutture]] e [[guide:fishing|pesca]].

### Scorte e rifornimento

Ogni offerta ha una scorta: quante volte un abitante la propone in un giorno. Una volta esaurita,
l'offerta resta in attesa. Ogni abitante rifornisce tutte le sue offerte **all'alba**. Le scorte si contano per
abitante, quindi due fabbri vendono il doppio delle spade.

### Livelli

Un abitante guadagna esperienza a ogni scambio, di più con le offerte dei suoi livelli più alti, e sale
da **Novizio** ad Apprendista, Garzone, Esperto e **Maestro**. Ogni livello sblocca le offerte di
quel livello: la finestra di scambio mostra il livello dell'abitante, la sua esperienza e le offerte ancora
bloccate. L'ordine delle offerte qui sotto è quello dei loro livelli.

## Le offerte

{{table trading.offers | Dai | Ricevi | Al giorno | La strada per il dungeon più vicino}}

### La strada per un dungeon

L'ultima offerta del cartografo non dà nessun oggetto: ti dice in chat dov'è il dungeon più vicino,
di qualsiasi tipo (rovina, cripta o santuario), cercato entro 2048 blocchi. La risposta indica il
tipo, la distanza, uno degli otto punti cardinali e, per cripte e santuari, quanti blocchi
sopra o sotto. Per esempio: *“Il dungeon più vicino: cripta, 100 blocchi a nord, 40 blocchi
sotto”*.

In un mondo senza dungeon la risposta è *“Nessun dungeon noto in questo mondo”*. Leggi di più sui
dungeon in [[guide:structures|strutture]].

## Gli abitanti

- Di giorno un abitante gira intorno a casa sua e si riposa tra una passeggiata e l'altra. **Di notte rientra a casa e
  ci resta.** Passa per le porte, e sta fermo mentre commercia.
- Niente può ferire un abitante: colpi, frecce e pozioni da lancio lo lasciano stare. Gli ostili ignorano
  gli abitanti e danno la caccia solo ai giocatori.

### Professioni e postazioni di lavoro

Ogni casa piccola o grande di un villaggio riceve un abitante, nato al suo interno, con la sua postazione di lavoro.
Le professioni si alternano nell'ordine in cui vengono costruite le case. Ognuna ha la sua postazione: la compostiera
del contadino, il banco da fabbro del fabbro, il tavolo da cartografo del cartografo, l'affumicatoio
del pescatore, il telaio del pastore, il leggio del bibliotecario, il tavolo dei rimedi del guaritore
e la sega da pietra del muratore. Gli altri edifici, come la fucina, il granaio o i campi, non hanno abitanti.

### Un villaggio che cresce

Di giorno, due abitanti vicini l'uno all'altro hanno un figlio quando un letto del loro villaggio non ha nessun abitante
che ci vive accanto, al massimo una volta ogni due giorni ciascuno. Il figlio nasce già adulto, accanto al letto libero,
e prende la professione di una postazione di lavoro del villaggio a cui manca un abitante, altrimenti quella di un
genitore. Costruisci letti e postazioni di lavoro in un villaggio, e crescerà.

## La bacheca degli ordini

Accanto al pozzo di ogni villaggio c'è una bacheca degli ordini. Usala (clic destro) per leggere i tre
ordini che espone oggi, consegnare quelli che hai portato a termine e vedere la tua reputazione. Prendi un ordine con
**/orders take <numero>** vicino alla bacheca; **/orders** elenca i tuoi e **/orders drop <numero>** ne
abbandona uno. Puoi tenerne al massimo tre.

- **Consegna**: porta la merce alla bacheca, che la prende.
- **Sconfiggi**: sconfiggi creature di un certo tipo dopo aver preso l'ordine.
- **Esplora**: vai in un luogo, poi torna indietro. La chat ti avvisa quando ci sei arrivato.

Un ordine paga monete e **reputazione**. Con 15 di reputazione, poi con 40, le bacheche espongono ordini più grandi,
pagati meglio.

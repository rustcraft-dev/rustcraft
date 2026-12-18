module: rustcraft:portals
# Pistola a portali

La [[PortalGun|pistola a portali]] apre due portali, uno blu e uno arancione: entra in uno ed esci dall'altro, conservando la tua velocità, e ci vedi attraverso. Il pulsante di attacco spara il portale blu, il pulsante Usa quello arancione.

{{recipe PortalGun}}

## Dove si apre un portale

Un portale è largo 2 blocchi e alto 3, su un muro, un pavimento o un soffitto. Le sue 6 celle di appoggio devono essere blocchi interi solidi (non vetro, foglie né rivestimento anti-portale), senza nulla di solido nelle 6 davanti. Un portale si chiude se il suo muro cambia. Sparare di nuovo un colore sposta il suo portale.

## Tiri vicini e lontani

- **Vicino**: un blocco entro 128 blocchi viene colpito subito, dove miri.
- **Lontano**: oltre i 128 blocchi il colpo continua a volare, da 0,4 a 4 secondi secondo la lunghezza, verso qualsiasi cosa tu veda: una montagna all'orizzonte, un pianeta nel cielo, la Terra vista da una luna. Dove atterra, un portale senza spazio sulla faccia colpita si aggancia al pavimento o al muro più vicino entro 8 blocchi. Il blocco mirato è contornato fin dove il mondo è caricato intorno a te.
- Un tiro lontano che non apre alcun portale dice perché sopra la barra rapida: è bruciato nel sole, mancava spazio, il mondo lì non era pronto, il luogo è protetto oppure la pistola era scarica.

## Cariche

In Sopravvivenza, ogni tiro lontano consuma una carica della pistola; i tiri vicini sono gratuiti, e in Creativa lo sono tutti.

- La pistola contiene 8 cariche, mostrate dalla barra sotto di essa nel suo slot e nel riquadro informativo. Una pistola appena fabbricata non ne ha nessuna.
- Per caricarla, sparala contro una [[Battery|batteria]] a portata di mano: la pistola si collega e prende quante cariche l'energia della batteria può pagare, 50 kJ per carica, senza aprire alcun portale lì. Una batteria piena riempie una pistola vuota. Vedi [[guide:electricity|elettricità]] per riempire le batterie.
- Le cariche restano sulla pistola, ovunque vada, e vengono salvate con essa.

## Fra i mondi

Un portale può trovarsi in un mondo diverso dal suo gemello: su un pianeta e sulla Terra, sulla Luna e sui pianeti del suo cielo. Attraverso di esso vedi quel mondo com'è lì, il suo cielo, il suo sole e la sua notte, e lo attraversi entrando sotto il suo peso e la sua aria. Passano anche creature e oggetti a terra; i veicoli si fermano contro il muro del portale. Il terreno intorno ai tuoi portali resta caricato mentre sei via.

## Buono a sapersi

- Un tiro lontano di un giocatore che non è operatore non apre alcun portale entro 16 blocchi dal punto di partenza di un server.
- Una partita in cui i giocatori possono costruire solo nelle proprie zone limita lì anche i loro tiri lontani.
- Quanto lontano arrivano i tiri lontani è la regola *portal_gun_reach* di */gamerule* (0, predefinito, senza limite; 128 solo per tiri vicini), nei [[guide:commands|comandi]]. I giochi della rete ufficiale mantengono la pistola vicina, salvo diversa indicazione del gioco.

# Veicoli

Barche, auto, aerei e dirigibili si costruiscono blocco per blocco, poi li muove la fisica: un veicolo galleggia sull'acqua che il suo scafo sposta, rotola sulle sue ruote, vola sulle sue ali. Qualsiasi blocco può farne parte; bastano pochi componenti per farlo andare.

## Costruirne uno

1. Piazza un [[VehicleCore|nucleo del veicolo]] dove vuoi cominciare: lascia la griglia del mondo e diventa un veicolo di un blocco, ancorato, così non cade mentre costruisci.
2. Piazza blocchi contro di esso, e contro i blocchi piazzati su di esso: appartengono al veicolo, non al mondo. Rompili come qualsiasi blocco.
3. Metti un timone dove siede il conducente: è rivolto verso l'avanti del veicolo.
4. Usa il nucleo (pulsante destro) a mani vuote, o con un attrezzo, per salpare l'ancora: il veicolo cade, galleggia o rotola. Usalo di nuovo per calare l'ancora dove si trova. Senti la catena, e una riga sopra la barra rapida dice quale delle due cose è successa. Con un blocco in mano, il pulsante destro lo piazza contro il nucleo, come contro qualsiasi blocco.

Ogni componente si fabbrica: il catalogo degli oggetti mostra come. In Creativa, */vehicle spawn* fa partire davanti a te un veicolo già pronto: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* o *airship*. */vehicle save <nome>* conserva come progetto il veicolo più vicino a te, che */vehicle spawn <nome>* fa ripartire.

## I componenti

| Componente | Cosa fa |
|---|---|
| Timone | Il sedile del conducente; l'avanti del veicolo è dove è rivolto |
| Motore | Dà energia alle eliche e alle ruote; più motori, più potenza. Brucia combustibile |
| Elica | Spinge nella direzione in cui è rivolta, nell'aria e quattro volte più forte nell'acqua; ha bisogno di un motore |
| Ruota | Rotola sul terreno, con l'asse nella direzione in cui è rivolta; quelle davanti al centro sterzano. Mettile agli angoli dello strato inferiore: tengono lo scafo un po' sollevato dal terreno |
| Ala | Una piastra piatta che solleva e stabilizza quando l'aria o l'acqua ci scorre sopra |
| Aletta | Un'ala che il conducente orienta: equilibratore, alettone o timone di direzione a seconda di dove si trova |
| Pallone | Solleva nell'aria, e mantiene l'altezza del veicolo |
| Propulsore | Spinge forte nella direzione in cui è rivolto, senza motore; brucia combustibile due volte più in fretta |
| Giroscopio | Tiene dritto il veicolo e lo fa girare intorno al suo asse verticale |

Mentre tieni in mano un componente, il veicolo più vicino a te mostra come si muoverà: il suo baricentro (oro), il suo avanti (bianco), la direzione in cui spinge ogni elica (verde) e ogni propulsore (arancione), la portanza di ogni ala (blu) e ogni ruota.

## Combustibile

Motori e propulsori bruciano ciò che brucia una fornace: [[Coal|carbone]], [[Charcoal|carbonella]], assi, bastoni, un secchio di lava. Usa un combustibile su un motore o un propulsore (pulsante destro) per versarne uno nel serbatoio del veicolo, che contiene venti carboni; accovacciati per piazzare invece un blocco contro di esso. Un motore a piena potenza brucia un carbone in 80 secondi, come una fornace; fermo o ancorato, un veicolo non brucia nulla. Senza combustibile, i suoi motori e propulsori si fermano; palloni, ali e giroscopi non ne hanno bisogno. Un veicolo fatto partire con */vehicle spawn* arriva con il serbatoio pieno, e uno guidato in Creativa non brucia nulla.

## Galleggiare

Ogni blocco pesa quanto il suo materiale: le assi galleggiano, pietra e ferro affondano. Conta anche l'aria chiusa dallo scafo: una stiva murata su tutti i lati e aperta solo in alto fa galleggiare uno scafo pesante, finché un buco nel fondo o nelle pareti non lascia entrare l'acqua.

## Barche

Una barca si può costruire con moduli di scafo, ognuno un pezzo intero di scafo largo 3, 5 o 7 blocchi: una prua, sezioni lunghe quanto vuoi, una poppa. Metti il primo contro il fianco di un [[AnchorWinch|argano dell'ancora]], il nucleo della barca (usato a mani vuote, cala o salpa l'ancora, come un Nucleo del veicolo), e i successivi contro quello precedente. Sul ponte vanno un [[HelmSeat|sedile del timoniere]], un [[ShipWheel|timone della nave]] o una [[Wheelhouse|timoneria]], tutti timoni rivolti in avanti, una [[Cabin|tuga]] e delle [[Lifeboat|scialuppe]].

- Un [[OutboardMotor|motore fuoribordo]], sullo specchio di poppa, è motore ed elica insieme: brucia combustibile e ruota mentre sterzi.
- Un'[[ShipScrew|elica e timone]], sotto la poppa, spinge più forte di un'elica ma ha bisogno di motori; il suo timone fa girare la barca solo mentre si muove. Un [[ShipFunnel|fumaiolo]] è un motore che ne vale tre.
- Un [[SailMast|albero e randa]] non ha bisogno di combustibile: avanti spiega la vela, e il vento di mare spinge la barca, al meglio con il vento al traverso, un po' meno con il vento in poppa, e per niente dritto controvento. Il vento gira lentamente nel giro di qualche giorno.
- Un [[Foresail|bompresso e fiocchi]] a prua, un fiocco e una trinchettina, permette a ogni vela a bordo di stringere di più il vento: una barca che ne ha uno risale più al vento prima di finire controvento, e va meglio di bolina stretta.
- Il vento rinforza con la pioggia, e soffia più forte durante un temporale. Le vele prendono un terzarolo, poi un secondo, man mano che rinforza: si abbassano un po' e spingono meno, così che una barca nella tempesta naviga più o meno come con una bella brezza, e resta in piedi.
- Al timone di una barca a vela, la rosa dei venti nell'angolo mostra da dove arriva il vento rispetto alla prua, quanto forte soffia, l'andatura (poppa, lasco, traverso, bolina larga, bolina stretta, controvento), quanto tirano lì le vele e i terzaroli presi. Il guidone in testa d'albero sventola con il vento, e il vento striscia l'acqua intorno a te, tanto più quanto più forte soffia.

Una tintura usata su uno scafo, una timoneria, una tuga, un fumaiolo o una scialuppa lo dipinge, una tintura per modulo: le tinture blu danno il blu marino, bianco e grigio chiaro il bianco, rosso, arancione, rosa e magenta il rosso, verde e verde lime il verde, nero e grigio il nero, e marrone o giallo riportano il legno verniciato. Gli scafi prendono il colore sull'opera morta, con una fascia di bagnasciuga che risalta; le sovrastrutture sulle pareti, con una finitura abbinata. L'antivegetativa, i ponti e l'ottone restano come sono.

Sotto il ponte, una barca può avere delle stanze. Gli scafi larghi 5 e 7 hanno pezzi cavi: [[HollowHull|sezioni di stiva]], una [[HullBulkhead|paratia]] per chiudere ogni estremità di una stiva, e un [[HullCompanion|boccaporto]], il cui portello aperto e la cui scala ti portano giù e di nuovo su. La stiva è alta 2 blocchi: camminaci, costruiscici, mettici cuccette, bauli o una sala macchine. L'aria che racchiude fa galleggiare la barca alta quanto uno scafo pieno, e la chiglia zavorrata sotto di essa tiene dritta la barca. Dal portello non entra acqua, ma un buco sotto la linea di galleggiamento allaga la stiva.

In mare aperto, un'onda lunga corre sotto le barche: sussultano, beccheggiano e rollano con essa, una barca piccola più di una grande nave, e ancora di più con la pioggia e le tempeste; stagni e baie strette restano calmi. Una barca in navigazione solleva spruzzi dalla prua e lascia una scia di schiuma che svanisce dietro di lei. Senti l'acqua che sbatte sullo scafo, e uno scafo di legno che scricchiola mentre dondola.

Le grandi navi si costruiscono con gli scafi larghi 9: una [[GreatBow|grande prua]], [[GreatHull|sezioni di grande scafo]] e una [[GreatStern|grande poppa]], e sottocoperta [[GreatHollowHull|grandi sezioni di stiva]], una [[GreatBulkhead|grande paratia]] e un [[GreatCompanion|grande boccaporto]], la cui stiva è alta 3 blocchi. Sui loro ponti:

- Un [[PassengerDeck|ponte passeggeri]], largo sette blocchi e lungo cinque, si impila sul tetto di quello sotto: due o tre fanno i ponti di un transatlantico. Una [[ShipBridge|plancia]] in cima è il timone, con le sue ali che sporgono fino ai fianchi della nave.
- Una [[DeckCrane|gru di coperta]]: usala a mani vuote e solleva ciò che contiene il contenitore più vicino a terra (un baule sulla banchina, entro 10 blocchi di lato e 9 in basso) nel contenitore più vicino a bordo, quanto ci sta; accovacciati e usala per riportare il carico a terra. Il suo braccio ruota, il gancio scende a prendere il carico e lo porta sopra; resta occupata qualche secondo.
- Una [[SternRamp|rampa di poppa]] sta a poppa come una porta. Usala per abbassarla: la sua estremità scende sulla banchina o sulla riva dietro, o resta sospesa sopra l'acqua. Fai salire un'auto, fermati sul ponte, e l'auto viaggia con la nave, ovunque navighi, finché non la fai scendere. Usa di nuovo la rampa per alzarla, se niente la ostacola.

Il *ferry* e il *liner* sono costruiti così: */vehicle spawn ferry*, */vehicle spawn liner*.

## Sotto il mare

Un sottomarino si costruisce con scafi pressurizzati, larghi 5 e profondi 5: una [[PressureBow|prua del sottomarino]], sezioni di [[PressureHull|scafo pressurizzato]], una [[PressureStern|poppa ed elica del sottomarino]] per chiudere la fila, e fra di esse delle [[BallastTank|casse di zavorra]]. Ogni sezione contiene una stanza larga 3 e alta 2 sopra un pavimento di batterie; le sezioni messe una dopo l'altra la condividono, e una cassa, la prua o la poppa la chiudono. Gli [[PortholeHull|oblò]] ti permettono di guardare il mare, una [[ConningTower|torretta]] porta la vela e il portello, e un [[HelmSeat|sedile del timoniere]] sul pavimento della stanza è il timone. Il suo argano, il nucleo, va sul ponte.

- **Immergersi.** Al timone, Accovacciati allaga le casse di zavorra: il sottomarino diventa più pesante e scende. Salta le svuota, e risale. Lascia andare entrambi sotto la superficie e mantiene la sua profondità: le casse imbarcano o scaricano ciò che serve, e i timoni di profondità lo tengono all'altezza a cui hai lasciato. In superficie, le casse restano come sono.
- **Il portello.** Usa la torretta per aprire o chiudere il suo portello, a poppa della vela, sopra una scala che scende nella stanza. Non si apre sott'acqua, e le casse non si allagano mentre è aperto: chiudilo prima di immergerti.
- **Respirare.** L'aria nella stanza chiusa resta lì: l'equipaggio respira a qualsiasi profondità, e vede il mare attraverso gli oblò.
- **L'elica.** Il motore elettrico della poppa vale tre motori e brucia il combustibile del sottomarino; il timone lo dirige.
- **L'indicatore.** Al timone, la riga sopra la barra rapida dà la profondità sotto la superficie e quanto sono piene le casse.
- Un [[Searchlight|proiettore]] sul ponte proietta un fascio potente davanti mentre il sottomarino è in navigazione, sott'acqua a qualsiasi ora e sopra di notte. Usalo per spegnerlo o accenderlo.

Una [[DivingBell|campana da palombaro]] pende da una gru sullo specchio di poppa di una barca. Usala per calare la campana sul suo cavo fino a un blocco sopra il fondo, al massimo 24 blocchi sotto, e di nuovo per issarla. La campana conserva la sua aria a qualsiasi profondità: nuota su fino al suo interno per respirare, oppure scendi lungo il suo cavo.

Il *submarine* e il *tender*, che porta una campana da palombaro, sono costruiti così: */vehicle spawn submarine*, */vehicle spawn tender*. Nell'area espositiva galleggiano sopra una fossa scavata abbastanza in profondità per immergersi.

## Il porto

Un porto si costruisce con [[QuayStone|pietra di banchina]], bordata di [[QuayEdge|bordo di banchina]] lungo l'acqua, con delle [[Bollard|bitte]] sopra per ormeggiare.

- **Ormeggiare.** Usa una [[MooringLine|cima d'ormeggio]] su una barca, dove vuoi fissarla, poi su una bitta o una [[MooringBuoy|boa d'ormeggio]] entro 24 blocchi: una corda le unisce. Resta allentata mentre la barca sta tranquilla, e la trattiene, tesa, contro il vento, l'onda lunga e i suoi stessi motori. Usala di nuovo sulla barca, o a mani vuote sulla bitta, per mollarla e riprenderla. Una barca accetta fino a otto cime. Rompi la bitta o la boa, e le sue cime si staccano e cadono lì.
- **Le boe** si mettono in acqua: il loro galleggiante sale e scende con l'onda lunga sopra di esse.
- Una [[LighthouseLantern|lanterna del faro]] brilla sempre, e di notte fa ruotare un fascio di luce sul mare.
- Uno [[Slipway|scalo di varo]] è una guida di legno ingrassata: una barca sopra scivola lungo di essa, nella direzione in cui è stata posata, lontano da chi l'ha posata, e dalla sua estremità finisce in acqua.
- Un [[ShipGantry|cantiere navale]] in testa a uno scalo di varo, accanto al suo primo blocco o un blocco sopra di esso, costruisce solo barche, sullo scalo, con ciò che porti e i bauli accanto (in Creativa gratis), poi le fa scivolare in acqua.

L'area espositiva dei veicoli ha un porto lungo il suo bacino: una banchina con barche ormeggiate, una boa, un faro in fondo e uno scalo di varo con il suo cantiere.

## Mestieri del mare

Il mare dà anche da vivere:

- Una [[TrawlWinch|forca da strascico]] a poppa, rivolta in avanti: usala a mani vuote per calare la rete, e di nuovo per salparla. Mentre la rete si allunga a poppa e la barca avanza in mare aperto, sopra almeno 6 blocchi d'acqua, i pesci di mare (merluzzi, sgombri) finiscono nei bauli e nelle stive a bordo: tanto più quanto più veloce traina e più profonda è l'acqua. Da ferma, negli stagni e nei fiumi, o sopra le secche, non prende nulla. Il *trawler* ne porta una.
- Una [[CrabPot|nassa per granchi]] usata sull'acqua affonda fino al fondo, e una boa la segnala. Sotto almeno 3 blocchi d'acqua si riempie lentamente di granchi e aragoste; usa la boa per salparla, e la nassa resta giù, di nuovo innescata. Pesci di mare, granchi e aragoste si cuociono in una fornace.
- Una [[TradePost|capitaneria]] è un baule che distribuisce contratti di consegna: ogni giorno si riempie di [[CargoCrate|casse da carico]] dirette ad altre capitanerie ad almeno 256 blocchi di distanza, le stesse per tutti. Mettile nella capitaneria a cui sono destinate (il riquadro informativo della cassa dice dove): paga in monete, tanto più quanto più è lontana. Una rotta ha bisogno di due capitanerie, piazzate dai giocatori.
- Una [[Lifeboat|scialuppa]] usata a mani vuote viene calata accanto alla sua nave e diventa una lancia a sé, con un fuoribordo e un sedile: portala a riva o fino a un'altra nave, riportala sottobordo, e usa i suoi supporti vuoti per issarla di nuovo a bordo.

## Guidare

Siediti al timone con il pulsante destro, e lascialo con **Lascia il timone** (F).

| Tasto | Al timone |
|---|---|
| Avanti, Indietro | Manetta, avanti o indietro (più piano) |
| Sinistra, Destra | Sterza |
| Salta | Sali: in salita sui palloni, cabrata sulle ali; su un'auto, che non ha niente con cui salire, il freno |
| Accovacciati / scendi in volo | Scendi, immergiti |

Mentre guidi, una riga sopra la barra rapida indica la velocità, l'altezza e il combustibile rimasto. In terza persona la telecamera segue tutto il veicolo.

Un'auto che non è sorretta dalle sue ruote, due su un lato o una a ogni estremità, poggia sullo scafo: lo scafo striscia sul terreno e l'auto si muove a stento. La riga sopra la barra rapida lo segnala; metti le ruote ai suoi quattro angoli.

Un'ala in piano solleva come se fosse un po' inclinata verso l'alto: un aereo costruito piatto decolla appena va abbastanza veloce. Cabra per salire prima.

## A bordo

Cammina su un ponte in movimento come sul terreno: vai con lui, gira sotto di te e la tua visuale gira con lui. Esci dal suo fianco, o lascialo inclinare troppo, e sei di nuovo nel mondo, con la velocità che aveva.

## Incidenti

Più forte un veicolo urta, più parti si rompono, dal punto d'impatto verso l'interno:

- **Un atterraggio o un urtone** non rompe nulla.
- **Un urto brusco** danneggia i moduli: un [[IronIngot|lingotto di ferro]] ripara ognuno.
- **Un urto forte** stacca dei pezzi, i più deboli per primi: vetro e lana prima del legno, legno prima del ferro. Restano dove cadono: smontali come qualsiasi veicolo, insieme a ciò che contengono i loro bauli.
- **A tutta velocità**, i moduli esplodono in [[HullPlate|piastre di scafo]], quattro delle quali si rifondono in un lingotto di ferro, e un serbatoio che contiene ancora ergol salta in aria.

Anche chi è a bordo si fa male, e non sopravvive all'incidente più violento. I carrelli d'atterraggio assorbono parte dell'urto. Due veicoli che si scontrano se lo dividono, e il più leggero ne soffre di più. Al timone di una nave, un allarme dice quando frenare. Un veicolo tagliato in due prosegue come due veicoli, ognuno con la velocità che aveva.

Un veicolo spinge da parte chiunque gli stia davanti; a più di 6 blocchi al secondo lo ferisce anche, tanto più quanto più va veloce.

## Buono a sapersi

- Un veicolo si ferma dove il mondo intorno a lui non è caricato, e aspetta.
- Un veicolo nel mondo viene salvato con esso, al suo posto.

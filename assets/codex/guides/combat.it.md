# Combattimento

Un colpo infligge il danno pieno solo una volta che la tua arma si è ricaricata. Aspetta tra un fendente e l'altro, colpisci mentre cadi per un colpo critico e lascia che armatura e scudo incassino ciò che le creature ti restituiscono. Ogni arma è elencata nella [[page:weapons|pagina delle armi]], ogni pezzo d'armatura nella [[page:armour|pagina delle armature]].

## Mischia

Fai clic sinistro su una creatura a portata per colpirla. Una spada, una [[Spear]], la mazza e un [[Dagger]] colpiscono soltanto: non rompono alcun blocco tranne un letto. Il danno di un colpo si costruisce in quattro passaggi:

1. **Il danno dell'arma**: 1 a mani nude o con qualsiasi cosa non sia un'arma, più 1 per livello di Affilatura.
2. **Effetti**: [[effect:Strength]] aggiunge 3 per livello, [[effect:Weakness]] toglie 2 per livello, mai sotto 1.
3. **La ricarica**: un colpo carico infligge tutto il danno, un colpo dato subito solo un quinto. Nel mezzo cresce col quadrato della carica: a metà ricarica dà il 40%.
4. **Un colpo critico** moltiplica il risultato per 1,5. Ogni colpo infligge almeno 1.

### Armi e ricarica

Tenere premuto il pulsante colpisce di nuovo appena l'arma si è ricaricata. Passare a un altro oggetto fa ripartire la ricarica da zero. A mani nude si ricarica in 0,4 s.

{{table combat.melee | Arma | Danni | Ricarica | Danni al secondo | Usura per colpo | Durabilità | Nessuna | Non si usura mai}}

Le spade infliggono 4, le asce 6 e gli altri attrezzi 2, più 1 per pietra o bronzo, 2 per il ferro e 3 per il diamante; legno e oro non aggiungono nulla. Il piccone rappresenta anche la pala e la zappa, che colpiscono allo stesso modo.

### Colpi critici

Un colpo ricaricato almeno al 90% mentre stai **cadendo** (in aria, verso il basso, senza volare né nuotare) è critico: **danni x1,5**. Salta, poi colpisci in discesa.

### Fendenti ad arco

Un colpo di spada ricaricato almeno al 90% mentre sei **a terra** spazza anche intorno: ogni altra creatura entro 2 blocchi dal bersaglio, davanti a te, subisce un terzo del danno (almeno 1).

### Portata e contraccolpo

- Raggiungi le creature a **3 blocchi** dai tuoi occhi, o **5 con una lancia**.
- Un colpo carico respinge la creatura a 6 blocchi al secondo, uno affrettato a metà. La mazza respinge 2,2 volte più lontano.
- Una creatura colpita non può essere ferita di nuovo per 0,5 s, e un animale colpito fugge per 5 s.
- Un colpo su un altro giocatore viene valutato dov'era sul tuo schermo, fino a 300 ms indietro: la tua latenza non ti fa mancare un giocatore colpito sullo schermo. Se viene ferito, parato da uno scudo o è ancora al riparo da un colpo si giudica allo stato attuale, e un giocatore che nel frattempo è andato dietro un muro o fuori portata non viene colpito.
- Un colpo confermato dal server ferma brevemente l'immagine, più a lungo per un critico, uno scudo abbattuto o un colpo mortale, e sprigiona scintille dal lato colpito: bianche, dorate per un critico, blu per un colpo fermato da uno scudo, schegge di legno per uno scudo abbattuto. Un colpo che subisci mostra la direzione con un segno rosso intorno al mirino. Ogni arma sibila al fendente e lascia una scia della lama, nel colore della tua squadra, e un colpo suona come l'armatura su cui atterra.
- La corteccia del [[mob:Stumpling]] para i colpi frontali. Un'ascia apre la sua guardia per 4 secondi, e le asce gli infliggono 1,5 volte il loro danno.

### Usura delle armi

Ogni colpo a segno usura una spada, la mazza o il [[Dagger]] di 1, e qualsiasi altro attrezzo di 2: un'ascia o un piccone usati come arma si consumano il doppio più in fretta. La lancia e l'ascia da lancio non si usurano mai. Ripara le armi usurate all'[[Anvil]] (vedi [[page:enchanting|incantamento e incudine]]).

## Incrociare le lame

La regola /gamerule combat sceglie come combattono i giocatori: **crossed** (predefinita) o **classic**. Tutto ciò che precede riguarda le regole classiche; con lame incrociate, usato da ogni mondo a meno che un operatore non imposti classic, le armi combattono come segue.

### Cadenza

- Non ci sono colpi affrettati: un clic colpisce solo quando l'arma è ricaricata, sempre a danno pieno. Un clic fino a 0,15 s in anticipo viene memorizzato e parte appena possibile.
- La barra di ricarica sotto il mirino diventa **dorata** una volta piena, per 0,25 s: un colpo in quella finestra si concatena. Il terzo colpo concatenato è un **colpo finale**: si carica per 0,12 s, visibili all'avversario, respinge il doppio più lontano e verso l'alto, stordisce più a lungo e fa attendere 0,2 s in più per il colpo successivo.
- Un colpo in aria dopo 0,25 s di caduta o salto è **aereo**: danni x1,25. I critici in salto non ci sono più.

### Colpo caricato

Tieni premuto il pulsante per 0,26 s per caricare il colpo trattenuto della tua arma; la lama brilla d'oro per tutti. Rilascia dopo 0,44 s di carica, 0,7 s in tutto, e colpisce appena l'arma è ricaricata (vedi Arsenale sotto; la spada fa un **affondo**: un passo da schermidore di un blocco e mezzo a terra, poi un colpo pesante, danni x1,35, respinta a 8 blocchi al secondo, 45 postura; se rilasci in aria, l'affondo viene annullato). Se rilasci prima, è andato a segno solo il primo colpo. Alzare la guardia mentre carichi è una **finta**: ti costa 15 di postura.

Mentre carichi cammini a circa due terzi della velocità, tranne che con la lancia. L'arma si ritrae nella mano e la barra sotto il mirino si riempie d'ambra; una volta carica, la barra diventa dorata, l'arma trema e scatta un clic. Se il tuo clic sta rompendo il blocco che miri, come un'ascia su un albero, scavi e non si carica nulla.

### Guardia e parata

- Tieni premuto il tasto Usa con una spada, una lancia o un pugnale e senza scudo nella mano secondaria per alzare la **guardia**: sale subito, **dimezza i danni** di ogni colpo proveniente dalla tua metà frontale, non ti fa stordire e ti fa camminare a un terzo della velocità. Non ferma i proiettili.
- Una guardia alzata **0,17 s o meno** prima di un colpo è una **parata perfetta**: sempre metà danni, ma nessuna postura persa, un lampo dorato e un rintocco, e chi ti ha colpito barcolla per 0,6 s. Il tuo colpo successivo su di lui entro 1,1 s è una **risposta**: danni x1,5.
- Uno scudo ferma il danno per intero. Sale subito anch'esso e perde metà postura. La sua parata perfetta non fa barcollare nessuno, ma rimanda una freccia da dove è venuta.
- Anche contro le creature la guardia dimezza un colpo e lo scudo lo ferma; una parata perfetta fa attendere la creatura prima che colpisca di nuovo.

### Postura

La tua postura tiene 100 punti, mostrati sotto la barra di ricarica quando non è piena. Ogni colpo che la tua guardia incassa la svuota: 18 per un colpo normale, 30 per un colpo finale, 45 per un affondo, 35 per un fendente d'ascia, 40 per una picchiata o un colpo pesante di una creatura; un'ascia ne svuota 1,6 volte tanto e uno scudo la metà. Due fendenti caricati d'ascia spezzano una guardia piena: nessun'altra arma ci riesce in due colpi. Si ricarica a 28 al secondo dopo 0,9 s fuori guardia. A 0 la tua **guardia si spezza**: barcolli per 0,95 s, un colpo su di te entro 1,3 s è una risposta e la postura risale a 55. Questo sostituisce i 5 secondi di abbattimento dello scudo.

### Stordimento da colpo

Un giocatore colpito da un altro non ha un istante di invulnerabilità: viene invece **stordito**, per 0,23 s dopo un colpo normale, 0,52 s dopo un colpo finale e 0,48 s dopo un colpo caricato. Stordito o barcollante, non può colpire, parare né scivolare, e si muove lento. Ogni colpo di una catena infligge il 15 % in meno del precedente (x0,85, x0,72...), finché il bersaglio non torna a terra e smette di essere stordito. I colpi delle creature, le cadute e il fuoco lasciano ancora un istante di invulnerabilità.

### Contraccolpo vivo

- Un colpo **somma** la sua spinta al movimento che avevi già, invece di sostituirlo: correre incontro al nemico ne assorbe una parte, un colpo in aria sopra un altro lancia più lontano. Un colpo normale spinge di circa un blocco e un quarto, un colpo finale di circa nove. Accovacciarsi non lo dimezza più.
- Mentre vieni sbalzato, tieni una direzione per curvare la traiettoria: a favore voli un quinto più lontano, contro un quinto più corto, di lato leggermente da quella parte.
- **Recupero (Tech)**: mentre sei sbalzato, premi il tasto Scivolata / capriola a meno di 0,22 s dall'atterraggio e ti rialzi subito in capriola nella direzione che tieni, fuori dallo stordimento, spezzando la catena di colpi con 0,22 s di invulnerabilità. Non servono le ginocchiere. Dimezza anche la caduta, ma non in Il Passo, dove nulla la attutisce.
- **Schianto al muro**: scagliato contro un muro a più di 6,5 blocchi al secondo (un colpo finale, un colpo caricato, la mazza), ci ti schianti contro fra polvere e schegge: a terra per 0,65 s, incapace di muoverti o colpire, e il colpo successivo entro 1,1 s è una risposta. Anche le creature scagliate contro un muro dai tuoi colpi si schiantano: restano ferme un attimo e subiscono x1,5 dal tuo colpo successivo.

### Colpi di slancio

- **Slancio**: un colpo portato correndo verso il nemico colpisce più forte e respinge più lontano, fino al 30 % in più: nulla camminando, di più quanto più vai veloce verso di lui, il massimo da 16 blocchi al secondo (una scivolata in discesa, uno scatto delle Ali della Tempesta, un'oscillazione col rampino). Un colpo entro 0,4 s da un salto dal muro guadagna almeno il 15 %. Un colpo che guadagna il 10 % o più esplode in braci calde con un tonfo più cupo. L'affondo della spada ha il proprio passo e non guadagna altro.
- **Schivata**: a terra con una spada, un'ascia, una lancia, la mazza o un pugnale, il tasto Scivolata / capriola fa un passo di 3 blocchi (2 con un pugnale) nella direzione che tieni, o indietro se non tieni nulla, e nessun colpo di un giocatore ti tocca per 0,15 s. Puoi schivare uscendo dalla guardia, non da stordito, e una volta ogni 0,65 s. Scattare premendo il tasto fa comunque scivolare se indossi gli Schinieri da scivolata. Non serve alcun accessorio; dove le scivolate sono vietate, lo è anche la schivata.
- **Falciata**: scivolare addosso a un giocatore lo fa cadere a terra, una volta per scivolata: 2 danni, sollevato e stordito per 0,4 s.
- **Picchiata**: in aria, almeno un blocco e mezzo sopra il terreno, tieni premuto Accovacciati e clicca con un'arma da mischia: piombi dritto giù a 24 blocchi al secondo. Dove atterri, un'onda d'urto scuote ogni giocatore e creatura entro 2,8 blocchi: x1,2 del danno dell'arma (7 con una spada di ferro), 40 di postura a una guardia, 0,56 s di stordimento, sbalzati in alto e via. Nessuna guardia la para perfettamente. Poi recuperi per 0,26 s, senza poter colpire, parare né schivare. Un salto da terra in piano è troppo basso per una picchiata.

### Arsenale

Ogni arma ha il proprio colpo rapido, colpo caricato, picchiata e tasto Usa:

- **Spada**: leggero, leggero, colpo finale; caricato, l'affondo. Un colpo pieno a terra falcia anche i giocatori accanto al bersaglio e davanti a te: un terzo del danno ciascuno.
- **Ascia**: caricato, un **fendente pesante** (danni x1,25, 35 postura, 56 con il peso dell'ascia): due spezzano una guardia piena. La sua picchiata è uno schianto a terra, che svuota la guardia come i suoi colpi. Il tasto Usa **aggancia** invece di parare: una guardia alzata o uno scudo davanti a te viene strappato di lato per 1,5 s, una volta ogni 2,5 s.
- **Lancia**: i colpi rapidi arrivano a 5 blocchi; caricato, una **carica** il cui danno cresce con la tua velocità verso il nemico, fino al doppio a 13 blocchi al secondo (una volta e mezza in scatto). La sua picchiata è un **tuffo**: danni x1,5 entro 2 blocchi. La sua guardia lunga respinge chi la colpisce.
- **Mazza**: colpi lenti che respingono 2,2 volte più lontano; caricato, un **sisma** che scuote ogni giocatore e creatura entro 3 blocchi dai tuoi piedi (danni x0,8, sbalzati in alto), solo a terra. La sua picchiata **schiaccia** più forte da più in alto: +10 % per ogni blocco caduto oltre un blocco e mezzo, fino al doppio. Non ha guardia (uno scudo si alza comunque), ma resta salda durante il fendente: dalla carica fino a 0,35 s dopo il colpo, i colpi subiti feriscono ma non ti stordiscono né ti respingono.
- **[[Dagger]]**: veloce (0,3 s), leggero e **doppio alle spalle**: un colpo entro 60° direttamente da dietro il nemico. Caricato, viene **lanciato**: danni x1,5 dove colpisce, e cade lì come oggetto da raccogliere di nuovo. La sua picchiata è come quella della spada, e la sua schivata fa un passo di 2 blocchi.
- **Scudo in mano**: un tocco **colpisce di scudo**: poco danno, una spinta e il nemico barcolla per 0,25 s.
- **Mano nuda**: un tocco **spintona**: 1 punto e una forte spinta, abbastanza da buttare un nemico giù da un bordo.

### Per chi guarda

- **Barre del duello**: quando due giocatori si scambiano colpi entro 8 blocchi l'uno dall'altro per 3 secondi, senza nessun altro nello scontro, compaiono delle barre in cima allo schermo: nome, salute e postura di ciascuno, e i colpi concatenati (da 2, con non più di 1,5 s tra uno e l'altro). Scompaiono 4 secondi dopo l'ultimo scambio. Vedi il tuo duello, altrimenti quello del giocatore che stai osservando, altrimenti il più vicino entro 32 blocchi.
- **Momenti salienti**: una riga a sinistra dello schermo per 4 secondi dice chi ha fatto cosa a chi: una parata perfetta seguita da una risposta entro 1,5 s, una guardia spezzata, uno schianto al muro, una picchiata e un fuori ring (un giocatore buttato giù da un bordo che cade per 4 blocchi). Vedi quelli in cui sei coinvolto, quelli del giocatore che osservi e quelli entro 32 blocchi.
- **Telecamera da duello**: quando la telecamera spettatore di un minigioco segue un giocatore in duello, inquadra entrambi i combattenti di lato, si avvicina per un attimo dopo una parata perfetta e rallenta sul colpo mortale.
- **Killcam**: abbattuto da un altro giocatore, rivedi gli ultimi 3 secondi attraverso i suoi occhi prima della schermata di morte. Salta o clicca per saltarla.
- **[[mob:TrainingDummy|Manichino d'allenamento]]**: un manichino dal suo uovo generatore, in Creativa, che non cade mai e ti mostra sopra la barra rapida il danno di ogni colpo e quanto hai tenuto il ritmo della finestra dorata. Accovacciati e fai clic destro su di lui per farlo rispondere lentamente ai colpi, per esercitarti nella guardia e nella parata.
- **Duello**: nella sala d'attesa di La Gabbia, l'opzione **Regole: Duello** trasforma una partita a due giocatori in un duello a lame incrociate: al meglio di 3 round, nessuna spinta da cui cadere e nessun centro da conquistare, salute che non si rigenera e round vinto dall'ultimo rimasto in piedi o, allo scadere, da chi ha più salute. Il pannello laterale conta i duelli vinti da ciascun giocatore.

## Armi a distanza

Tieni premuto il tasto Usa (clic destro) per tendere, rilascia per tirare.

### Arco

Un [[Bow]] è teso al massimo dopo 1 secondo; rilasciato prima di 0,15 s non scocca nulla. La freccia vola fino a 42 blocchi al secondo e cade ad arco. Ogni livello di Potenza dell'arco aggiunge 1 danno. Ogni tiro consuma una [[Arrow]] e usura l'arco di 1. Mentre tendi, cammini al 40% della tua velocità.

{{table combat.arrows | Tensione | Danni della freccia}}

### Balestra

Una [[Crossbow]] richiede 1,25 s per caricarsi e tira solo a carica completa. Il suo [[Bolt]] infligge sempre **11 danni** e attraversa 2 creature prima di fermarsi nella terza.

### Ascia da lancio

L'[[ThrowingAxe]] si carica indietro fino a 0,6 s e si lancia: 4 danni su un lancio rapido, 8 su uno completo. Cade a terra come oggetto, pronta per essere raccolta di nuovo. In mischia colpisce per 5 al ritmo di un'ascia.

### Pozioni da lancio

[[SplashPoisonPotion]], [[SplashSlownessPotion]] e [[SplashWeaknessPotion]] si lanciano come l'ascia da lancio (0,6 s per un lancio completo) e si infrangono dove atterrano. Non infliggono danni diretti: chiunque entro 4 blocchi riceve l'effetto, pieno al centro e dimezzato al bordo. Vedi [[page:alchemy|l'alchimia]].

Frecce, dardi e asce da lancio colpiscono sia giocatori sia creature, e uno scudo li ferma. In Creativa, tirare non consuma munizioni.

## Scudo

Tieni premuto il tasto Usa per alzare uno [[Shield]]. Impiega 0,25 s a salire e, mentre è alzato, cammini a metà velocità e non puoi scattare.

- Ferma ogni colpo e proiettile proveniente dalla tua **metà frontale**, misurata in piano.
- Si usura in base al danno che ferma (almeno 1 per colpo): 336 punti in tutto.
- La carica di un [[mob:Roller]] o il colpo della [[mob:EmberMother]] lo abbattono per 5 secondi.
- Funziona solo **in mano**: la principale, oppure la **mano secondaria** mentre la principale impugna una spada, un'ascia, una lancia, la mazza, un pugnale o nulla, così puoi combattere e parare insieme. Lasciato altrove sulla barra rapida non fa nulla.
- Non si può alzare mentre cavalchi, tendi un arco o tieni del cibo.

## Armatura

Ogni punto d'armatura assorbe il **4%** di un colpo. Ogni livello di Protezione su qualsiasi pezzo aggiunge l'1% in più. I punti d'armatura contano fino a 20, e il totale non supera mai il 90%. Ciò che viene assorbito sotto un punto intero si riporta sul colpo successivo, così la riduzione è esatta sul lungo periodo.

{{table combat.armour | Materiale | Elmo | Corazza | Gambali | Stivali | Completo | Assorbito | Pelle | Bronzo | Ferro | Diamante}}

Un completo di diamante con Protezione III su tutti e quattro i pezzi assorbe 76 + 12 = 88% di un colpo.

### Durabilità

Ogni colpo ridotto dall'armatura usura di 1 ogni pezzo che indossi.

{{table combat.durability | Materiale | Elmo | Corazza | Gambali | Stivali | Pelle | Bronzo | Ferro | Diamante}}

### Cosa l'armatura non riduce

L'armatura assorbe i colpi e i lanci delle creature, le frecce, il fuoco e la lava. Non fa **nulla** contro le cadute, il Vuoto, l'annegamento, la fame o il veleno. Vedi [[guide:health|salute e fame]].

## Creature ostili e difficoltà

La difficoltà del mondo cambia quanto forte colpiscono gli ostili. In **Pacifica** non ce ne sono. **Facile** dimezza circa un colpo (metà, più 1), **Difficile** aggiunge ancora metà. Sottoterra, un ostile nato nelle Profondità è 1,5 volte più forte e uno nato nella Fornace il doppio più forte, prima di applicare la difficoltà (vedi [[guide:depths|le profondità]]).

{{table combat.strikes | Creatura | Facile | Normale | Difficile}}

Danni di un colpo in superficie, in punti salute (2 per cuore), prima dell'armatura. Ogni creatura è descritta nella [[page:creatures|pagina delle creature]].

## Esperienza

Una creatura che uccidi lascia una sfera di esperienza. Solo gli ostili, il [[mob:Mossback]] e i pesci ne danno: gli altri animali e gli abitanti non ne lasciano. Gli ostili nati nelle Profondità ne danno 1,5 volte tanto, nella Fornace il doppio.

{{table combat.experience | Creatura | Esperienza}}

Spendi l'esperienza al [[EngravingTable]] e all'[[Anvil]].

## Cavalcare in battaglia

Mentre cavalchi un [[mob:Horse]], un [[mob:Donkey|asino]] o un [[mob:Mule|mulo]], la tua cavalcatura subisce metà di ogni colpo che una creatura dirige verso di te, arrotondata per eccesso, e tu il resto: un colpo da 3 ferisce la cavalcatura per 2 e te per 1. In sella non si può alzare lo scudo. Vedi [[guide:animals|addomesticare, allevare e cavalcare]].

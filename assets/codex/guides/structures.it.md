# Strutture

Il mondo ospita villaggi in superficie, tre tipi di dungeon dalla superficie giù fino alla lava, tre rare grandi strutture, relitti sul fondale con tesori sepolti nei dintorni, e la tana della Madre delle Braci. I loro bauli vengono riempiti quando il mondo viene generato.

## Come funziona il bottino

Ogni baule e ogni barile ha 27 slot. Ogni riga della sua tabella viene estratta per conto suo: prima la probabilità, poi una quantità fra i due numeri. Un baule può contenere molte righe o nessuna. Ciò che contiene un contenitore è fissato dal seme del mondo e dalla sua posizione.

## Villaggi

C'è al massimo un villaggio in ogni area di 512 x 512 blocchi, con una probabilità di 4 su 5. Un villaggio ha bisogno di un terreno asciutto e abbastanza pianeggiante sotto quota 76, ben all'interno di un bioma che abbia uno stile di villaggio, lontano dagli alberi giganti della giungla. Si estende al massimo per 64 blocchi dal suo centro.

### Stili

{{table structures.styles | Stile | Biomi | Costruito con | Pianure | Muri di assi di quercia, pali di tronchi di quercia, tetti di paglia; strade di ghiaia | Savana | Muri di terra battuta, pali e pavimenti di acacia, tetti di paglia; strade di ghiaia | Deserto | Muri di terra battuta, pavimenti di pietra squadrata, pali e tetti di mattoni; strade di sabbia | Innevato | Assi e tronchi di abete, tetti di abete; strade di ghiaia}}

Giungle, montagne, guglie di ghiaccio, mari e fiumi non hanno villaggi.

### Edifici

Un pozzo si trova in una piazza al centro. Le strade partono da 2-4 dei suoi lati, diramandosi fino a 5 volte, con un lampione ogni 9 blocchi. Fino a 14 edifici le fiancheggiano:

| Edificio | Frequenza | Massimo per villaggio |
|---|---:|---:|
| Casa piccola | 40 | qualsiasi |
| Campo (terra arata con segale) | 15 | 4 |
| Casa grande | 14 | qualsiasi |
| Granaio | 10 | 2 |
| Recinto | 9 | 2 |
| Fucina | 7 | 1 |

La “Frequenza” è il peso con cui viene estratto ogni edificio, su 95.

### Recinti

Ogni recinto ospita da 2 a 4 animali, scelti fra quelli dello stile del villaggio:

- Pianure: [[mob:Sheep]], [[mob:Pig]], [[mob:Chicken]], [[mob:Cow]]
- Savana: [[mob:Cow]], [[mob:Goat]], [[mob:Chicken]]
- Deserto: [[mob:Goat]], [[mob:Chicken]]
- Innevato: [[mob:Sheep]], [[mob:Rabbit]]

### Abitanti

Ogni casa, piccola o grande, ha un abitante. I loro mestieri seguono l'ordine in cui sono state costruite le case: [[mob:Farmer]], [[mob:Smith]], [[mob:Cartographer]], [[mob:Fisher]], [[mob:Shepherd]], [[mob:Librarian]], [[mob:Healer]], [[mob:Mason]], poi di nuovo da capo, ogni casa con la postazione di lavoro del suo abitante. Accanto al pozzo c'è una bacheca degli ordini. Di giorno girano intorno a casa e di notte rientrano. Niente può ferirli e gli ostili li ignorano. Il cartografo vende la strada per il dungeon più vicino. Vedi [[guide:trading|commercio]].

### Bottino del villaggio: fucina

{{table structures.forge | Oggetto | Probabilità | Quantità}}

### Bottino del villaggio: granaio

{{table structures.granary | Oggetto | Probabilità | Quantità}}

### Bottino del villaggio: case e altri edifici

{{table structures.house | Oggetto | Probabilità | Quantità}}

## Dungeon

Ogni area di 256 x 256 blocchi può ospitare un dungeon di ogni tipo. Il loro bottino migliora quanto più sono in profondità. I mondi salvati prima che esistessero i dungeon non ne hanno.

| Dungeon | Probabilità per area | Dove | Contenitori | Guardie |
|---|---:|---|---|---|
| Rovina | 50 % | Su terreno piano e asciutto, sotto le montagne, lontano dai villaggi | 3 bauli, 3 barili | 4 [[mob:Bramble]], 3 [[mob:Gnawer]] |
| Cripta | 75 % | A lato della parete di una grotta, da y 4 a 50 (da y 20 a 50 in un mondo vecchio) | 2 bauli, 1 barile | 6 [[mob:Gnawer]] |
| Santuario | 60 % | A lato di una grotta vicino alla lava, da y -55 a -47 (da y 9 a 17 in un mondo vecchio) | 3 bauli | 4 [[mob:Roller]], 2 [[mob:Cinderling]] |

- **Rovina**: una sala senza tetto con i muri crollati. Una [[Ladder]] scende in una cantina.
- **Cripta**: una navata fra due file di tombe, con una camera dietro.
- **Santuario**: una sala di pilastri di [[Obsidian]] fra due canali di lava, con un altare in fondo. Contiene anche un [[GoldBlock]] e due [[BronzeBlock]]. Si trova nel [[guide:depths|livello della Fornace]], quindi le sue guardie sono due volte più forti.

L'area che ospita la tana della Madre delle Braci non ha né cripta né santuario.

### Guardie

Ogni guardia ha il suo punto nella pianta del dungeon. Un dungeon si risveglia mentre un giocatore è entro 36 blocchi. Da quel momento, ogni 2 secondi ha una probabilità su 4 di mandare una guardia in uno dei suoi punti, di più nei livelli più profondi (moltiplicata per la forza del livello).

- Le guardie non hanno bisogno del buio, a differenza degli altri ostili.
- Una guardia non compare mai entro 8 blocchi da un giocatore, né dove un giocatore può vedere il punto.
- Un dungeon ospita al massimo 5 ostili alla volta (meno se ha meno punti), moltiplicati per la forza del livello.
- In modalità Pacifica non compare nulla.

**Per fermare le guardie**, metti una [[Torch]], una [[Lantern]] o un [[Campfire]] acceso entro 3 blocchi da ogni punto, oppure riempi il punto con un blocco qualsiasi.

### Guardiani

Oltre alle sue guardie, ogni dungeon ospita un guardiano tutto suo nella sala principale: uno scontro a metà fra gli ostili comuni e la Madre delle Braci. Compare appena un giocatore arriva entro 36 blocchi, e la sua salute appare in una barra in cima allo schermo mentre combatte.

| Dungeon | Guardiano | Salute | Il suo potere | Lascia |
|---|---|---:|---|---|
| Rovina | [[mob:Thornwarden]] | 90 | Le sue spine rallentano molto e avvelenano chi sta entro 6 blocchi, ogni 7 secondi | [[Thornblade]] |
| Cripta | [[mob:HollowKing]] | 70 | Esce dalle ombre alle spalle di un giocatore che non riesce a raggiungere, ogni 6 secondi; il suo tocco indebolisce | [[GravediggerMattock]] |
| Santuario | [[mob:ObsidianSentinel]] | 120 | Il suolo erutta intorno a lei, scagliando e bruciando chi è entro 5 blocchi, ogni 8 secondi; da lontano lancia braci | [[EmberCharm]] |

- Un guardiano non si allontana mai più di 20 blocchi da dove è comparso: corri oltre, e torna indietro e si cura.
- Sconfitto, lascia il suo oggetto, che non si trova da nessun'altra parte, e non torna mai più in quel dungeon, nemmeno dopo un ricaricamento. Ogni dungeon ha il suo guardiano.
- Lasciato solo, lontano da ogni giocatore, se ne va e torna integro.
- In modalità Pacifica non compare nulla.

### Bottino della rovina

{{table structures.ruin | Oggetto | Probabilità | Quantità}}

### Bottino della cripta

{{table structures.crypt | Oggetto | Probabilità | Quantità}}

### Bottino del santuario

{{table structures.sanctuary | Oggetto | Probabilità | Quantità}}

## Grandi strutture

Più rare e molto più grandi dei dungeon, le grandi strutture valgono una spedizione: circa un'area di 256 x 256 blocchi su 30-50 ne ospita una di ogni tipo, dove c'è il suo terreno. Un'area che ne ospita una non ha altri dungeon. Ognuna ha le sue guardie, un guardiano tutto suo, dei bauli e una camera blindata murata di [[Wardstone]], che niente rompe, dietro una [[VaultDoor]] che nessuna mano apre: la apre solo il segnale del suo enigma. Una leva all'interno di ogni camera blindata apre la porta da dentro. Un mondo salvato prima di esse le ha solo nelle aree che non aveva ancora generato.

| Struttura | Dove | Guardie | Guardiano |
|---|---|---|---|
| Tempio sepolto | Nel deserto, mezzo sotto la sabbia | [[mob:Dunelurker]] | [[mob:Dunecaller]] |
| Fortezza caduta | Sulle montagne, alta tre piani | [[mob:Gnawer]], [[mob:Roller]], [[mob:Bramble]] | [[mob:IronCastellan]] |
| Città sommersa | Sul fondale, ad almeno 15 blocchi di profondità | [[mob:Drowner]] | [[mob:Tidecaller]] |

- **Tempio sepolto**: quattro obelischi sormontati d'oro si ergono su una terrazza; una scala scende lungo un pozzo fino a un corridoio pieno di trappole. Le sue piastre a pressione azionano gli espulsori nei muri, che tirano frecce alle gambe (cammina nel mezzo), e lo attraversa una fossa con cactus sul fondo. Poi la grande sala, e sulla sua parete di fondo la porta blindata fra quattro leve, ognuna sopra un espulsore e sotto un glifo. Una sola leva apre la porta: il tempio onora il sole, come fanno i suoi obelischi e il mosaico della sua sala. Le altre tirano frecce.
- **Fortezza caduta**: una cinta muraria in rovina con quattro torri e un corpo di guardia intorno a un cortile, e un mastio: la sala delle guardie, la caserma sopra di essa e la sala del guardiano in cima, con una scala a pioli nel suo angolo. La camera blindata sporge dal retro di quella sala. La sua porta si apre mentre qualcosa pesa sulla piastra nella nicchia accanto, troppo bassa perché qualcuno ci entri: lanciaci dentro un oggetto.
- **Città sommersa**: case allagate intorno a una piazza, un viale di colonne spezzate e una cupola di vetro che conserva la sua aria. Vi si entra da un passaggio allagato sotto il suo basamento, dal davanti, che risale come una vasca nel mezzo del suo pavimento. Nella cupola, la porta blindata si trova fra quattro leve sotto quattro colori; quella giusta è del colore della stella della piazza. Le altre versano acqua.

| Guardiano | Salute | Il suo potere | Lascia |
|---|---|---:|---|
| [[mob:Dunecaller]] | 100 | Mentre combatte, uno [[mob:Dunelurker]] emerge dal terreno accanto a lui ogni 10 secondi, finché ce ne sono meno di 3 vicino; i suoi colpi rallentano | [[Sunreaver]] |
| [[mob:IronCastellan]] | 140 | Il suo scudo para i colpi che arrivano di fronte; ogni 5 secondi respinge e indebolisce molto chi è entro 3,5 blocchi | [[CastellanSignet]] |
| [[mob:Tidecaller]] | 110 | Ogni 7 secondi la sua risacca trascina verso di sé chi vede entro 12 blocchi, e lo rallenta | [[TidePearl]] |

### Bottino del tempio sepolto

{{table structures.temple | Oggetto | Probabilità | Quantità}}

### Bottino della fortezza caduta

{{table structures.fortress | Oggetto | Probabilità | Quantità}}

### Bottino della città sommersa

{{table structures.sunken_city | Oggetto | Probabilità | Quantità}}

### Bottino delle camere blindate

I bauli delle camere blindate, i più ricchi del mondo: le pergamene degli incantamenti rari, diamanti e a volte una [[MotherEmber]].

{{table structures.vault | Oggetto | Probabilità | Quantità}}

## Relitti e tesori sepolti

Ogni area di 320 x 320 blocchi ha una probabilità del 70 % di ospitare un relitto, su un fondale profondo da 9 a 40 blocchi. Il suo baule, sotto il ponte di poppa, contiene sempre una [[TreasureMap]] oltre al suo bottino.

La mappa porta a un baule sepolto 2 blocchi sotto terra, a una distanza da 24 a 72 blocchi dal relitto, su una riva o in acque basse quando ce n'è una vicino. Mentre porti la mappa, il punto è segnato sulle tue mappe da una croce rossa chiamata “X”. Scava lì per trovare il baule.

### Baule del relitto

{{table structures.shipwreck | Oggetto | Probabilità | Quantità}}

### Tesoro sepolto

{{table structures.treasure | Oggetto | Probabilità | Quantità}}

## Le meraviglie del mare

I mari dei nuovi mondi nascondono anche borghi sommersi, cimiteri di navi, buchi blu, grandi barriere e mari dei sargassi, distanti al massimo pochi chilometri l'uno dall'altro. I borghi sommersi e i cimiteri hanno dei bauli. Vedi [[guide:seas|mari e isole]].

## La tana della Madre delle Braci

Ogni mondo con i dungeon ha una tana, una grande caverna al livello della lava intorno a un lago di lava, dove dorme il boss del gioco. Una [[DepthsCompass]] la indica. Vedi [[guide:ember-mother|la Madre delle Braci]].

## Trovare le strutture

Scrivi /locate seguito da un nome per ottenere la più vicina (vedi [[guide:commands|comandi]]):

| Struttura | Comando |
|---|---|
| Villaggio | /locate village |
| Rovina | /locate ruin |
| Cripta | /locate crypt |
| Santuario | /locate sanctuary |
| Tempio sepolto | /locate temple |
| Fortezza caduta | /locate fortress |
| Città sommersa | /locate sunken_city |
| Relitto | /locate shipwreck |
| Borgo sommerso | /locate drowned_town |
| Cimitero di navi | /locate ship_graveyard |

Senza comandi, esplora: un villaggio viene aggiunto ai tuoi punti di riferimento quando arrivi entro 48 blocchi, un dungeon entro 8 blocchi, la tana entro 40. Il cartografo vende anche la strada per il dungeon più vicino, e ti parla della grande struttura più vicina se ne conosce una entro 2048 blocchi. /locate cerca una grande struttura fino a 4096 blocchi di distanza.

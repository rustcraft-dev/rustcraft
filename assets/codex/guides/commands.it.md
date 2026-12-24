# Comandi

I comandi si scrivono in chat: premi **T**, oppure **/** per aprire la chat con la barra già inserita. Mentre scrivi, la chat suggerisce nomi di comandi, argomenti e nomi di oggetti: accetta un suggerimento con **Tab**, spostati fra di essi con **Su** e **Giù**. Una riga che sa già essere errata mostra ciò che risponderebbe il server.

## Chi può usarli

- **In giocatore singolo** puoi eseguire qualsiasi comando.
- **Su un server**, */list*, */report*, */orders* e i comandi del server ufficiale (*/party*, */profile*, */workshop*) sono aperti a tutti. Ogni altro comando, compresi quelli aggiunti dalle mod, è riservato agli **operatori**; gli altri ricevono “Devi essere operatore per usare /…”. Vedi [[guide:multiplayer|multigiocatore]] per diventarlo.
- La risposta a un comando arriva solo a chi lo ha scritto.

## Tutti i comandi

- */time set <dawn|day|noon|dusk|night|midnight|hours>*: salta avanti alla prossima volta in cui l'orologio segna quell'ora; */time add <hours>* fa trascorrere delle ore.
- */give <item> <count> [player]*: dà oggetti a te, o al giocatore indicato.
- */gamemode <survival|creative|adventure|spectator>*: cambia la tua modalità di gioco.
- */spectator*: ti passa a spettatore, o ti riporta alla modalità che avevi.
- */gamerule <rule> [true|false]*: attiva o disattiva una regola del mondo, o ne mostra lo stato.
- */weather <clear|rain|thunder> [seconds]*: imposta il meteo.
- */difficulty <peaceful|easy|normal|hard>*: imposta la difficoltà del mondo.
- */locate <place>*: trova il bioma, villaggio, dungeon, relitto, meraviglia del mare o bioma di grotta più vicino.
- */tp <x> <y> <z>*: ti porta a quelle coordinate; */tp <player>* ti porta da un giocatore.
- */giant <titan|wyrm|behemoth> [size]*: fa comparire un gigante davanti a te; */giant kill* abbatte il più vicino. Vedi [[guide:giants|i giganti]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*: riempie il riquadro tra due angoli con un blocco, o *air*; */undo* e */redo* annullano e ripetono l'ultima modifica. Vedi [[guide:architect|la modalità Architetto]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: modificano i blocchi senza usare le mani (vedi Costruzione, qui sotto).
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*: evoca creature; */kill <all|hostiles|animals|items|mob|id> [radius] [tame]* le rimuove (vedi Creature, qui sotto).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: agiscono su di te, o su un giocatore (vedi Giocatori, qui sotto).
- */explode*, */lightning*, */sound*, */title*: per fare spettacolo (vedi sotto).
- */find <block> [radius]*: indica il blocco più vicino di un tipo, fino a 128 blocchi di distanza; */seed* mostra il seme del mondo.
- */agent <on|off>*: in giocatore singolo, consente a un programma sul tuo computer, un agente IA come Claude Code, di agire nel tuo mondo come te mentre giochi: vedere dove sei, leggere i blocchi, costruire, eseguire comandi, scrivere in chat. Ogni sua costruzione è una modifica che */undo* annulla. Disattivato finché non lo attivi; */agent off*, o uscire dal mondo, lo disattiva.
- */claude <message>*: in un mondo tuo, parla con Claude, che costruisce con te, gioca al tuo fianco o prende i tuoi comandi quando glielo chiedi; da solo, */claude* apre i suoi thread. Richiede Claude Code sul tuo computer. Vedi [[guide:claude|Claude]].
- */list*: elenca i giocatori online. Aperto a tutti.
- */report <player> <reason>*: segnala un giocatore ai moderatori del server ufficiale. Aperto a tutti.
- */bug [che cosa è andato storto]*: conserva quello che il computer sa di un bug che hai appena visto, per chi lo cercherà: il filmato dell’ultimo minuto e, dal lato del server (il tuo, in giocatore singolo), tutta la partita da quando è stata aperta, che si può rigiocare passo per passo. Va in *bug-reports/* della cartella del gioco e non viene inviato da nessuna parte. Aperto a tutti.
- */op <player>*, */deop <player>*: rende un giocatore operatore, o gli toglie il ruolo.
- */kick <player> [reason]*: disconnette un giocatore.
- */ban <player> [reason]*, */pardon <player>*: banna un giocatore, o revoca il ban.
- */track lay <layout>*, */track lift [all]*, */track list*: posa un binario ferroviario, lo rimuove o elenca i binari; */train spawn <car>*, */train remove*, */train list*: mette un vagone sul binario più vicino, lo rimuove o elenca i treni. Vedi [[guide:trains|i treni]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <player>*: gestisce la whitelist.
- */transfer <player> <host:port>*: invia un giocatore su un altro server.
- */vehicle <spawn|save|anchor|remove|list> [name]*: vara un veicolo da un progetto davanti a te, salva il più vicino come progetto, lo ancora o lo libera, lo rimuove o li elenca. Vedi [[guide:vehicles|i veicoli]].
- */station list*, */station tp <station>*, */station found <name> <low|polar|fixed>*, */station unlink <station>*: elenca le stazioni orbitali, ti porta su una, ne fonda una o ne scioglie il Filo. Vedi [[guide:orbital-stations|le stazioni orbitali]].
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*, */disaster stop*, */disaster list*: richiama un disastro, lo ferma o dice cosa infuria. Vedi [[guide:disasters|i disastri]].
- */orders*, */orders take <number>*, */orders drop <number>*: gli ordini della bacheca del villaggio più vicino. Aperto a tutti. Vedi [[guide:trading|il commercio]].
- */reload*: rilegge i file dei contenuti: blocchi, oggetti, ricette, creature.
- */packs*: i pacchetti del gioco, quali il mondo ha attivi, le versioni e lo stato delle loro mod; */modules*: i moduli ufficiali che il mondo ha attivi e disattivi, e la sua esperienza.
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*: salva il riquadro tra i due angoli come mappa salvata, in *saved_maps/* della cartella di gioco, perché un pacchetto possa includerla.
- */party*, */profile*, */workshop*: sul server ufficiale (vedi sotto).

Le parole tra *<parentesi angolari>* sono obbligatorie; *[reason]* si può omettere. *a|b* indica una scelta tra le parole.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

La quantità è obbligatoria e deve essere un numero intero maggiore di 0. Gli oggetti vanno a te, il giocatore che ha scritto il comando, oppure al giocatore che indichi dopo: */give oak_log 64 Alice*. Ciò che non entra nell'inventario cade ai tuoi piedi, fino ad altre 36 pile; tutto ciò che supera quel limite va perso, e la risposta dice quanto.

### Nomi degli oggetti

Il nome di un oggetto è il suo nome inglese in minuscolo, con trattini bassi al posto degli spazi: [[OakLog]] è *oak_log*, [[IronIngot]] è *iron_ingot*. Maiuscole e minuscole non contano, e funziona anche *OakLog*. La chat suggerisce i nomi mentre li scrivi.

Alcuni oggetti hanno un nome di comando diverso dal nome che vedi:

{{table commands.renamed | Oggetto | Nome del comando}}

Ogni oggetto è nella [[page:items|pagina degli oggetti]].

## /time

*/time set day* (o *noon*) salta al prossimo mezzogiorno, */time set night* (o *midnight*) alla prossima mezzanotte, *dawn* e *dusk* alle 6 e alle 18; un numero indica un'ora del giorno: */time set 7.5*. */time add 3* fa passare tre ore. L'ora è quella del punto in cui ti trovi: su un mondo sferico ogni luogo ha la propria (vedi [[guide:weather|giorno, notte e meteo]]). L'orologio non torna mai indietro, e su un server l'ora cambia per tutti.

## /weather

*/weather clear*, */weather rain* o */weather thunder* avvia quel meteo per la durata che avrebbe naturalmente, oppure per i secondi indicati (*/weather rain 600*), dopodiché il ciclo prosegue come al solito. Vale per l'intero mondo.

## /gamemode

*/gamemode creative*, */gamemode survival* o */gamemode adventure* cambia solo la tua modalità di gioco. Maiuscole e minuscole non contano. Uscire da Creativa mentre voli ti fa atterrare. */spectator* ti passa a spettatore, dove voli attraverso i blocchi senza essere visto e senza toccare nulla; riscritto, ti ridà la modalità che avevi. Vedi [[guide:game-modes|le modalità di gioco]].

## /gamerule

*/gamerule hunger false* disattiva una regola del mondo, *true* la riattiva; */gamerule hunger* ne mostra lo stato. Ogni regola tranne *keep_inventory* è attiva in un nuovo mondo, salvo diversa scelta nel pannello Regole, e il mondo la conserva al salvataggio.

- *hunger*: la fame scende. Disattivata, resta piena.
- *natural_regen*: la salute si rigenera da sola. Disattivata, curano solo le pozioni.
- *fall_damage*: le cadute feriscono.
- *mob_spawning*: le creature compaiono da sole. Disattivata, arrivano solo dalle uova generatrici.
- *item_drops*: ciò che viene rotto o ucciso lascia i suoi oggetti, e chi muore lascia i propri. Disattivata, nulla cade e chi muore conserva l'inventario.
- *keep_inventory*: disattivata per impostazione predefinita. Attivata, chi muore conserva inventario ed esperienza; ciò che viene rotto o ucciso continua a lasciare oggetti: */gamerule keep_inventory true*.
- *daylight_cycle*: il giorno scorre. Disattivata, l'ora del giorno resta ferma.
- *weather*: il meteo cambia da solo. Disattivata, resta com'è.
- *pvp*: i giocatori possono ferirsi a vicenda.
- *combat*: come i giocatori combattono con le armi, *crossed* (lame incrociate, predefinito) o *classic*: */gamerule combat classic*. Classic mantiene le vecchie regole: colpi affrettati, critici in salto, un istante di invulnerabilità dopo ogni colpo e un'ascia che abbatte uno scudo.
- *derailing*: un treno guidato troppo veloce in curva esce dai [[guide:trains|binari]] e spacca ciò che incontra. Disattivata, resta in pista.

Una regola per ogni famiglia di mosse, che i giochi della rete ufficiale impostano per i propri (niente aggrappo in un percorso parkour, nulla che salvi un giocatore buttato fuori da un'arena):

- *sliding*: la scivolata, il salto lungo da essa e la capriola. Disattivata, Scivolata / capriola non fa nulla e un atterraggio duro ferisce subito.
- *mantling*: una sporgenza alta uno o due blocchi viene scalata. Disattivata, ti ferma.
- *wall_kicking*: Salta in aria contro un muro ti respinge via da esso.
- *gliding*: le ali si aprono. Disattivata, non si aprono e una planata le richiude.
- *flapping*: i poteri delle ali: i battiti, lo scatto delle [[StormWings]], il librarsi delle [[VeilWings]] e i colpi d'ala di una viverna cavalcata. Disattivata, le ali planano soltanto e una viverna scende planando.
- *grappling*: l'uncino di un rampino a catena o di un laccio di luce aggancia. Disattivata, non si lancia e una catena tesa si rilascia.
- *ziplining*: i giocatori si appendono alle teleferiche. Disattivata, il cavo non si afferra e chi scivola lascia la presa.
- *bouncing*: i funghi rimbalzanti ti rilanciano in alto. Disattivata, i loro cappelli assorbono solo la caduta.
- *blinking*: le rune d'etere (passo d'etere, colonna ascendente e ponte d'etere). Disattivata, non si lancia alcuna runa; una colonna o un ponte già lanciati fanno il loro corso.
- *climbing*: le [[IceAxe|piccozze]] mordono i muri. Disattivata, non mordono e chi si arrampica lascia la presa.
- *air_jumping*: la [[GustAnklet]] salta ancora una volta in aria. Disattivata, premere Salta in aria non lo fa.
- *rocketing*: gli [[RocketBoots]] spingono tenendo premuto Salta in aria. Disattivata, non spingono nulla.
- *slow_falling*: il [[DownCape]] frena una caduta tenendo premuto Salta. Disattivata, non frena nulla.
- *charged_jumping*: le [[SpringSoles]] caricano un salto tenendo premuto Accovacciati a terra e alzano i rimbalzi. Disattivata, il salto è normale.
- *slamming*: i [[AnvilHeels]] schiantano a terra premendo Accovacciati in aria. Disattivata, non lo fanno.
- *gusting*: il [[GustBellows]] soffia premendo il tasto accessorio. Disattivata, non soffia nulla.
- *dashing*: il [[DashBracer]] scatta premendo il tasto accessorio. Disattivata, non scatta.
- *jetpacking*: il [[Jetpack|jetpack]] spinge e frena dove pesi poco. Disattivata, non spinge nulla.
- *magnetising*: gli [[MagneticBoots|stivali magnetici]] ti tengono attaccato a ciò contro cui derivi. Disattivata, non agganciano nulla e rilasciano.
- *auto_stepping*: con i comandi touch, sali un blocco senza saltare. Disattivata, salti.
- *finger_aiming*: con i comandi touch, puoi mirare i blocchi con il dito. Disattivata, tutti mirano con il mirino.

## /difficulty

*/difficulty peaceful*, *easy*, *normal* o *hard* imposta la difficoltà del mondo. Pacifica rimuove ogni creatura ostile al tick successivo. Come la difficoltà cambi i danni degli ostili è nella [[guide:combat|pagina del combattimento]].

## /locate

*/locate* trova il luogo più vicino di un certo tipo e risponde con coordinate e distanza, per esempio “Il villaggio più vicino è a 412 -880, a 976 blocchi di distanza”. Una ricerca può richiedere un momento; la risposta arriva appena termina.

| Comando | Trova | Le coordinate di |
|---|---|---|
| */locate biome <biome>* | Un bioma, entro 4096 blocchi | Una sua colonna (X e Z) |
| */locate village* | Un villaggio, entro 4096 blocchi | Il suo centro (X e Z) |
| */locate ruin* | Una rovina, entro 2048 blocchi | La sua porta (X, Y e Z) |
| */locate crypt* | Una cripta, entro 2048 blocchi | La sua porta (X, Y e Z) |
| */locate sanctuary* | Un santuario, entro 2048 blocchi | La sua porta (X, Y e Z) |
| */locate temple* | Un tempio sepolto, entro 4096 blocchi | Il suo ingresso (X, Y e Z) |
| */locate fortress* | Una fortezza caduta, entro 4096 blocchi | Il suo ingresso (X, Y e Z) |
| */locate sunken_city* | Una città sommersa, entro 4096 blocchi | Il suo ingresso (X, Y e Z) |
| */locate shipwreck* | Un relitto, entro 2048 blocchi | Il suo baule (X, Y e Z) |
| */locate drowned_town* | Un borgo sommerso, entro 4096 blocchi | Il suo punto (X, Y e Z) |
| */locate ship_graveyard* | Un cimitero di navi, entro 4096 blocchi | Il suo punto (X, Y e Z) |
| */locate blue_hole* | Un buco blu, entro 4096 blocchi | Il suo punto (X, Y e Z) |
| */locate barrier_reef* | Una grande barriera, entro 4096 blocchi | Il suo punto (X, Y e Z) |
| */locate sargasso_sea* | Un mare dei sargassi, entro 4096 blocchi | Il suo punto (X, Y e Z) |
| */locate lush_caves* | Grotte rigogliose, entro 2048 blocchi | Un punto al loro interno (X, Y e Z) |
| */locate crystal_caves* | Grotte di cristallo, entro 2048 blocchi | Un punto al loro interno (X, Y e Z) |
| */locate basalt_galleries* | Gallerie di basalto, entro 2048 blocchi | Un punto al loro interno (X, Y e Z) |
| */locate limestone_halls* | Sale calcaree, entro 2048 blocchi | Un punto al loro interno (X, Y e Z) |
| */locate glowworm_grottoes* | Grotte delle lucciole, entro 2048 blocchi | Un punto al loro interno (X, Y e Z) |

- Grotte rigogliose, grotte di cristallo e gallerie di basalto esistono solo nei mondi profondi.
- Un mondo creato senza villaggi o dungeon risponde che non ne ha.
- Le meraviglie del mare esistono solo nei mondi che hanno i nuovi mari. Vedi [[guide:seas|mari e isole]].
- Vedi [[guide:structures|le strutture]] per sapere cosa contengono villaggi e dungeon.

### Chiavi dei biomi

*/locate biome* accetta la chiave di un bioma, come */locate biome jungle*. Un bioma aggiunto da una mod si scrive con il suo namespace, come *mymod:name*; quelli del gioco base si possono scrivere anche *rustcraft:jungle*.

{{table commands.biomes | Bioma | Chiave}}

## /tp

*/tp 412 70 -880* ti porta lì, con i piedi a quota 70: una X o Z intera è il centro del suo blocco. Una coordinata scritta *~* è dove ti trovi, e *~10* o *~-10* altrettanti blocchi da lì: */tp ~ ~50 ~* ti solleva di 50 blocchi. Scegli una quota sopra il terreno, o atterri dentro; le coordinate che risponde */locate* sono un buon punto di partenza.

*/tp Alice* ti porta dov'è Alice, anche su un muro se ci sta camminando sopra; un nome con spazi va tra virgolette: */tp "Bad Guy"*.

## Costruzione

Questi comandi modificano i blocchi come fa la [[guide:architect|modalità Architetto]], senza i suoi strumenti: ciascuno è una singola modifica che */undo* annulla. Le coordinate si possono scrivere con *~*, come per */tp*.

- */fill 0 64 0 10 70 10 stone hollow*: dopo il blocco, in quest'ordine e ciascuno facoltativo, le celle riempite (*solid*, *hollow*, *walls*, *outline*), la forma (*cuboid*, *cylinder*, *sphere*) e le celle che possono cambiare (*all*, *empty* per quelle vuote, *blocks* per quelle occupate).
- */setblock ~ ~ ~5 oak_door@south*: piazza un solo blocco; una porta o un letto arrivano interi.
- */replace 0 64 0 10 70 10 stone glass*: cambia ogni blocco di un tipo in un altro dentro un riquadro; *air* funziona da entrambi i lati.
- */copy 0 64 0 10 70 10*, poi */paste 40 64 0 90 skip_air*: copia un riquadro, poi lo piazza lì col suo angolo più basso, ruotato di 90, 180 o 270 gradi, lasciando fuori le celle vuote se scrivi *skip_air*. */cut* copia e poi svuota.
- */stack 0 64 0 10 70 10 east 3*: ripete un riquadro tre volte verso *north*, *south*, *east*, *west*, *up* o *down*.
- */blueprint save hut 0 64 0 10 70 10* salva un riquadro nella tua cartella di gioco, */blueprint load hut* lo copia pronto per */paste* in qualsiasi mondo e */blueprint list* li elenca.

Un blocco si chiama come in */give*, con il suo orientamento dopo *@* se ne ha uno: *oak_stairs@north*. Più blocchi separati da virgole creano una miscela: *stone,stone,cobblestone* è per due terzi pietra.

## Creature

- */summon sheep*: una pecora dove miri, o subito davanti. */summon wolf 3 ~ ~ ~10 tame*: tre lupi addomesticati dieci blocchi a sud. *baby* la rende giovane e *still* la tiene ferma dov'è. Fino a 64 alla volta; i boss arrivano a modo loro, e i giganti con */giant*.
- */kill hostiles*: rimuove le creature ostili entro 64 blocchi, o nel raggio indicato: */kill sheep 20*. *items* elimina ciò che è a terra. Boss, cavalcature con cavaliere e creature addomesticate restano, e la risposta dice quante sono state risparmiate e perché. Per rimuovere anche le tue creature addomesticate, nomina la loro specie e aggiungi *tame*: */kill wolf 8 tame*. Quelle degli altri giocatori restano sempre. L'id di una creatura, che Claude sa leggere, rimuove solo quella.

## Giocatori

- */effect swiftness 60 2*: l'effetto, i secondi, il livello e un giocatore se non è per te: */effect swiftness 60 2 Alice*. */effect clear* li termina tutti.
- */heal*: ripristina tutta la salute e la fame.
- */clear dirt*: ti toglie un oggetto, */clear all* tutto tranne gli accessori che indossi.
- */enchant sharpness 3*: incanta l'oggetto che hai in mano, al livello massimo se non ne indichi uno.
- */spawnpoint*: torni qui quando muori, finché non dormi su un letto; */spawnpoint 0 64 0* per un altro luogo.

## Per fare spettacolo

- */explode ~ ~ ~20 6*: un'esplosione di questa potenza lì, 4 per quella di una TNT, al massimo 12. */undo* non la ripara.
- */lightning ~10 ~*: colpisce il blocco più alto di una colonna.
- */sound mob/sheep/cry1*: riproduce un suono per i giocatori intorno a te, con un volume da 0 a 4 se vuoi.
- */title The gates open | at midnight*: mostra un titolo su tutti gli schermi, e dopo *|* una riga sottostante.

## Sul server ufficiale

Questi sono aperti a tutti e funzionano solo sul server ufficiale.

- */party invite Alex*: invita Alex nel tuo gruppo; Alex risponde */party accept*. Chi ha invitato guida: quando il capo attraversa un portale, tutto il gruppo entra nella stessa partita. */party list* mostra il gruppo, */party leave* lo lascia e il capo può usare */party kick* su un membro.
- */profile*: apre il tuo profilo: livello, schegge e record.
- */workshop*: apre l'Officina degli oggetti estetici; */workshop buy <cosmetic>*, */workshop equip <cosmetic>* e */workshop unequip <kind>* fanno lo stesso dalla chat.

## /list

*/list* risponde con i giocatori online, in ordine alfabetico: “2 giocatori online: Alex, Steve”. Chiunque può eseguirlo.

## /report

Sul server ufficiale, */report Alex insults in the chat* invia ai moderatori una segnalazione su Alex, che deve essere online; il motivo è obbligatorio, fino a 200 caratteri. Chiunque può eseguirlo, qualche volta all'ora. Altrove risponde che è disponibile solo sul server ufficiale. Su ogni server, la chat accetta al massimo 5 messaggi in 10 secondi da un giocatore.

## Comandi da operatore

Gestiscono chi può giocare su un server dedicato.

- */op Alex*, */deop Alex*: rendono Alex operatore, o gli tolgono il ruolo.
- */kick Alex too loud*: disconnette Alex, che vede “Sei stato espulso dal server: too loud”.
- */ban Alex griefing*: disconnette Alex e lo rifiuta d'ora in poi, con il motivo. */pardon Alex* revoca il ban.
- */whitelist on* e */whitelist off*: quando è attiva, possono entrare solo i giocatori nella whitelist e gli operatori. */whitelist add Alex*, */whitelist remove Alex* e */whitelist list* la gestiscono.

I nomi vengono confrontati senza distinguere maiuscole e minuscole. Tranne che per */kick*, il giocatore non deve essere per forza online. Un nome con spazi va tra virgolette: */ban "Bad Guy"*. Su un Realm, i membri si gestiscono invece dalla scheda Realm e funziona solo */kick*.

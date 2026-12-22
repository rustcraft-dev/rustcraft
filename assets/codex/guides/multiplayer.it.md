# Multigiocatore

Ci sono quattro modi per giocare con altri. Ciò che li distingue è la macchina su cui gira il mondo:

| Modo di giocare | Dove gira il mondo | Come si uniscono gli altri |
|---|---|---|
| **Apri il mio mondo agli amici** | Il tuo computer | Un codice |
| **Server** | La macchina di chi lo gestisce | Un indirizzo |
| **Realm** | Le macchine di rustcraft, per te e i tuoi membri | Il proprietario ti aggiunge |
| **Server ufficiale** | Le macchine di rustcraft, per tutti | Un clic |

Tutti tranne il primo si aprono da **Multigiocatore** nel menu principale, che ha due schede: *Server* e *Realm*. I server aperti a chiunque non richiedono un account; gli altri tre richiedono un account rustcraft.

## Il tuo nome e la tua skin

Senza un account giochi come Player, e i tuoi mondi in giocatore singolo conservano inventario e posizione che tu sia connesso o no. Una volta connesso, gli altri giocatori vedono il nome del tuo account. Il pulsante con il tuo nome nel menu principale apre il tuo account.

Il pulsante **Skin** sotto il modello nel menu principale sceglie una delle skin incluse nel gioco; cambiarla richiede un account. Per indossarne una tua, trascina un PNG 64x64 sulla finestra mentre la schermata Skin è aperta. Gli altri giocatori vedono la tua skin, anche se importata.

## Entrare in un server

1. Apri **Multigiocatore**, poi la scheda *Server*.
2. Premi **Aggiungi server** (Ctrl+N), dagli un nome e il suo indirizzo: un nome host o un indirizzo IPv4, con o senza porta, come play.example.com o 10.0.0.2:8000. Senza porta, viene usata la 8000.
3. Seleziona il server e premi **Entra** (Invio).

Ogni server mostra il suo stato: *Online* con i suoi giocatori (come 3 / 20) e la latenza, *Offline*, *Host sconosciuto*, *Indirizzo errato* o *Incompatibile* (un'altra versione del gioco). Un server che risulta Offline potrebbe comunque essere raggiungibile: può darsi che nasconda soltanto la porta di stato. Usa le frecce Su e Giù per scegliere un server, Canc per rimuoverlo, F5 per aggiornare la lista ed Esc per tornare indietro.

I server si raggiungono solo via IPv4.

### Quando l'accesso fallisce

| Messaggio | Cosa fare |
|---|---|
| Impossibile raggiungere “…” | Il server non ha risposto entro 10 secondi. Controlla che sia avviato e che entrambe le sue porte UDP siano aperte. |
| “…” usa un'altra versione | Entra con la stessa versione di rustcraft del server. |
| “…” è pieno | Il server non ha posto per un altro giocatore. Riprova più tardi. |
| “…” ti ha rifiutato | Di solito c'è già un giocatore col tuo nome sul server: accedi al tuo account, oppure riprova più tardi. |
| Il tuo nome non è accettato | Il server ha rifiutato il nome con cui stai giocando. |
| Connessione a “…” persa, “…” si è fermato | Il server ha smesso di rispondere o si è spento. |
| Disconnesso da “…” | Il server ti ha allontanato e ne indica il motivo: sei stato espulso o bannato, oppure non sei nella sua whitelist. |

## Account

Non ti serve un account per giocare da solo o su un server aperto a chiunque. Il gioco ne chiede uno solo quando serve: entrare nel server ufficiale o in un server, aprire gli amici o cambiare skin. La finestra dell'account ti fa accedere o creare l'account e prosegue con ciò che hai chiesto. Puoi aprirla anche dal pulsante col tuo nome nel menu principale:

- **Crea account**: un nome utente da 3 a 20 lettere, cifre o _, e una password di almeno 10 caratteri. Il gioco mostra poi un **codice di recupero, una volta sola**. Scrivitelo: è l'unico modo per rientrare nell'account se dimentichi la password.
- **Accedi**: una sessione dura 90 giorni dall'ultimo utilizzo. Il launcher e rustcraft.dev accedono allo stesso account.
- **Password dimenticata?**: il tuo nome utente, il codice di recupero e una nuova password.
- **Esci**, dalla stessa finestra.

Su un server aperto a chiunque, sei un giocatore diverso da connesso e da disconnesso, ciascuno con il proprio inventario e la propria posizione.

## Invitare amici

Un mondo in Giocatore singolo accetta fino a 4 amici, anche quando nessuno di voi può aprire una porta, come sul 4G di un telefono.

- Nel menu di gioco del tuo mondo, apri **Amici** e attiva **Apri il mio mondo agli amici**: ottieni un codice come K7Q-4PM, che **Copia codice** copia. Disattivarlo, o uscire dal mondo, chiude l'invito.
- I tuoi amici premono **Raggiungi un amico** nella schermata Multigiocatore e scrivono il codice.
- Il mondo resta sul tuo computer: esiste solo finché giochi. Chiunque abbia il codice può entrare, quindi dallo solo agli amici.

## Realm

Un Realm è un mondo che rustcraft tiene attivo per te e i tuoi membri: è disponibile anche quando non ci sei. La scheda *Realm*, una volta effettuato l'accesso, elenca i Realm di cui sei proprietario o membro. Non ti serve né un server né una porta aperta.

- **Entra** avvia un Realm fermo, attende fino a un minuto e ti fa entrare. Qualsiasi membro può avviare un Realm.
- Solo il proprietario, gli operatori e i membri possono entrare. Il proprietario aggiunge giocatori per nome utente (**Membri**), li rende operatori o di nuovo membri e li rimuove.
- **Crea un Realm** (nome, seme facoltativo, modalità di gioco, difficoltà, tipo di mondo) è riservato agli account abilitati; chiedi a chi gestisce i server di rustcraft.
- **Ferma** salva e arresta il Realm. **Elimina** lo toglie dalla tua lista; i suoi file vengono conservati per 30 giorni.
- Un Realm in cui nessuno gioca per 10 minuti si salva e si ferma da solo. rustcraft fa girare 3 Realm alla volta: quando sono tutti occupati, riprova più tardi.

## Il server ufficiale

Il **Server ufficiale**, in cima alla scheda *Server*, è il server pubblico dei minigiochi: accedi prima al tuo account rustcraft. Arrivi a **Le Brasier**, un'isola verde sopra le nuvole; i trampolini ti portano all'isolotto di ogni gioco e indietro, col suo nome sospeso in alto sopra di esso. Ogni isolotto ospita il portale del suo gioco, e il suo ospite mostra la scheda del gioco con un clic destro. Attraversa un portale, oppure scrivi */play <game>*.

**Con un amico.** Scrivi */party invite <name>*; il tuo amico scrive */party accept*. Chi ha invitato guida: quando il capo attraversa un portale, tutto il gruppo entra nella stessa partita. Nella sala d'attesa, */start* da parte di tutti salta il conto alla rovescia, e **Gioca ancora** nei risultati vi tiene insieme.

**Il tuo profilo.** Premi **J**, oppure scrivi */profile*: il tuo livello, le tue schegge e i tuoi record.

**Giocatori IA.** Quando ci sono poche persone online, giocatori controllati dall'IA possono riempire le partite e animare Le Brasier. Non ottengono ricompense e non compaiono in alcuna classifica; le tue ricompense non cambiano.

| Gioco | In due |
|---|---|
| Replica | Copia cinque modelli sulla tua piattaforma; vince il punteggio migliore. |
| Il Muro | Schiva i muri fianco a fianco; due round vinti portano a casa la partita. |
| Crollo | Resta in piedi su pavimenti di neve che cedono sotto i tuoi piedi, tre round. |
| Il Labirinto | Corri il percorso contro il fantasma dell'altro. |
| Il Passo | Costruisci un ponte sul vuoto e buttati nella porta avversaria; vince chi arriva a 5. |
| La Gabbia | Butta fuori l'altro, o tieni il centro; al meglio di 7 round. |
| La Discesa | Scendete insieme nell'Abisso e risalite col bottino. |
| Bed Wars | Difendi il tuo letto, compra dal mercante, fai un ponte e rompi il loro; un duello base contro base. |
| Skyblock | Fai crescere la tua isola da una L d'erba sopra il vuoto: il pietrisco del generatore, le sfide e gli ordini del cielo; vince il livello più alto. |

## Avviare il tuo server

L'archivio di rilascio per Windows e Linux contiene il gioco e il server dedicato uno accanto all'altro: bin/rustcraft-server (bin\rustcraft-server.exe su Windows). Tieni la cartella data accanto a bin. Avvialo da un terminale:

**rustcraft-server --world survival --op YourName**

L'opzione --op ti rende il primo operatore. Poi apri **due porte UDP** nel firewall e inoltrale sul router: la porta di gioco (8000 per impostazione predefinita) e la successiva (8001), che risponde alla lista server. I giocatori entrano usando il tuo indirizzo e la porta di gioco.

Ferma il server con Ctrl+C: salva il mondo e i giocatori, poi esce. Il mondo viene salvato anche ogni 60 secondi e quando un giocatore esce.

### Opzioni del server

rustcraft-server --help le elenca tutte. Seme, tipo di mondo, modalità di gioco e difficoltà valgono solo quando il mondo viene creato: un mondo esistente mantiene i propri.

| Opzione | Predefinito | Cosa fa |
|---|---|---|
| --port <port> | 8000 | La porta UDP del gioco. La lista server chiede lo stato su porta + 1. |
| --world <name> | default | Il mondo da caricare da saves/<name>, creato se non esiste. |
| --seed <number> | casuale | Il seme di un nuovo mondo. |
| --world-type <type> | default | Per un nuovo mondo: default, large-biomes, archipelago o single-biome. |
| --biome <key> | | Il bioma di un mondo a bioma singolo, come plains. |
| --game-mode <mode> | survival | La modalità di gioco dei giocatori di un nuovo mondo: survival o creative. |
| --difficulty <level> | normal | Per un nuovo mondo: peaceful, easy, normal o hard. |
| --max-players <count> | 64 | Il numero massimo di giocatori insieme, da 1 a 64. |
| --max-render-distance <chunks> | 64 | La distanza visiva massima che un giocatore può chiedere. Valori alti costano memoria al server. |
| --op <name> | | Rende operatore questo giocatore prima dell'avvio del server. Si può ripetere. |
| --auth <mode> | offline | offline accetta chiunque col nome che indica; hub accetta solo giocatori connessi a un account rustcraft. |
| --public-address <host[:port]> | | L'indirizzo che i giocatori scrivono per entrare. Necessario con --auth hub. |
| --game-folder-path <path> | vedi sotto | Dove il server tiene salvataggi e liste. |

La cartella di gioco contiene salvataggi e liste. Per impostazione predefinita è ~/.local/share/rustcraft su Linux, %APPDATA%\rustcraft su Windows e ~/Library/Application Support/rustcraft su macOS. Ogni mondo è una cartella sotto saves/.

### Con Docker

Ogni rilascio include un'immagine del server. Il mondo va nel volume:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

Gli argomenti dopo il nome dell'immagine sostituiscono i predefiniti --world world --port 8000, per esempio --world survival --seed 42 --max-players 8 --op Alice. I log vanno in docker logs, e docker stop salva il mondo prima di uscire.

## Operatori e permessi

Su un server dedicato, tutti i comandi sono per gli operatori, compresi quelli delle mod, tranne quelli aperti a tutti: /list, /report, /orders e quelli del server ufficiale. Chiunque altro riceve “Devi essere operatore per usare /…”. In giocatore singolo sei sempre operatore. I comandi sono nella [[guide:commands|pagina dei comandi]].

- /op <player> e /deop <player> rendono un giocatore operatore, o gli tolgono il ruolo.
- /kick <player> [reason] disconnette un giocatore, che vede il motivo. /ban <player> [reason] lo rifiuta anche finché non usi /pardon <player>.
- /whitelist on lascia entrare solo i giocatori nella whitelist e gli operatori. /whitelist add, remove e list la gestiscono; /whitelist off riapre a tutti.

I nomi vengono confrontati senza distinguere maiuscole e minuscole. Un nome con spazi va tra virgolette: /kick "Bad Guy". Il server conserva le liste nella cartella di gioco come ops.ron, banned.ron e whitelist.ron. Puoi anche nominare un operatore scrivendo ["name"] in ops.ron mentre il server è fermo.

Su un server avviato con --auth hub, le liste contengono account invece che nomi: un operatore resta tale anche se cambia nome. Su un **Realm** il proprietario gestisce membri e operatori dalla scheda Realm; lì /op, /deop, /ban, /pardon e /whitelist si limitano a ricordarlo. /kick funziona comunque.

## Cosa condividono i giocatori

- **L'ora e il meteo** sono uguali per tutti. /time e /weather li cambiano per tutto il server.
- **La difficoltà** appartiene al mondo.
- **La modalità di gioco** appartiene a ciascun giocatore: /gamemode cambia solo la tua. I nuovi giocatori partono nella modalità del mondo.
- **Dormire**: una notte salta solo quando tutti i giocatori vivi online (esclusi gli spettatori di un minigioco) dormono su un [[Bedroll]] nello stesso momento; la chat conta chi dorme, e chiunque può alzarsi prima del mattino saltando o accovacciandosi. Ogni giocatore ha il proprio punto di rinascita.
- **Inventario, posizione, esperienza e obiettivi** appartengono a ciascun giocatore, conservati dal mondo sotto il suo nome (o il suo account su un server che richiede un account).
- **Combattere altri giocatori**: colpi, frecce, dardi di balestra e asce da lancio feriscono gli altri giocatori, a meno che la regola del mondo *pvp* sia disattivata (è attiva per impostazione predefinita).
- **Chat**: premi T, scrivi e premi Invio. Ogni giocatore online la legge; la risposta a un comando arriva solo a chi lo ha scritto.

Ogni giocatore sceglie la propria distanza visiva, da 1 a 64 chunk, in Impostazioni > Video oppure con O e P. Un server può concederne meno, fino al suo --max-render-distance, e la scheda Video lo indica.

## Discord

Il server Discord ufficiale è a un clic di distanza, dal link *discord* in fondo al menu principale. Mentre Discord è aperto sul tuo computer, il tuo profilo lì mostra che giochi a rustcraft, e se sei nei menu, da solo, in multigiocatore o sul server ufficiale. Per nasconderlo: **Impostazioni**, **Interfaccia**, “Stato su Discord”.

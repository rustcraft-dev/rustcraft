# Claude: amici, impostazioni e costo

Chi può parlare con Claude nel tuo mondo, cosa fa da solo, cosa ricorda e quanto costa. Vedi [[guide:claude|Claude]] per iniziare.

## Amici

In un mondo aperto agli amici, Claude resta tuo. Nel pannello dei thread, dai a ogni amico un diritto:

| Diritto | Cosa fa Claude per lui |
|---|---|
| Nessun diritto | Niente: il gioco gli dice di chiedere a te |
| Leggere | Gli risponde, e guarda il mondo |
| Proporre | Mostra anche ologrammi, che solo tu accetti |
| Costruire | Costruisce anche per lui |

Ogni amico ha anche una quota: 10 messaggi all'ora e 1 dollaro al giorno, di base. Diritti e quote restano con il mondo. Gli amici scrivono */claude* e il loro messaggio, e leggono la risposta in chat. Qualunque sia il loro diritto, Claude non ti sposta mai e non esegue comandi da operatore per loro.

## Cosa dice da solo

Una volta che hai parlato con Claude in una sessione:

- il gioco ti avvisa quando sta per calare la notte o hai ferite gravi, al massimo una volta ogni 5 minuti;
- Claude può dirti che una creatura ostile è vicina alla tua base, che un minerale raro è scoperto accanto a te o che è entrato un amico, al massimo una volta ogni 30 minuti.

Non agisce mai per un avviso. “Smetti di avvisarmi della notte” ne disattiva un tipo.

## Routine

Una routine è qualcosa che Claude fa quando arriva il momento: “ogni sera, accendi le torce intorno alla base”. Funziona anche nelle sessioni successive, e se serve avvia Claude da sola, il che costa un po'. Chiedi a Claude di dimenticarla quando non la vuoi più.

## Cosa ricorda

Claude conserva una memoria di ogni mondo: i luoghi a cui dai un nome, i tuoi gusti, il lavoro in corso e ciò che i suoi agenti hanno costruito. La conversazione riprende da dove si era fermata quando il mondo si riapre, e un agente fermato a metà può continuare.

La memoria è un file che puoi leggere e modificare: *saves/<mondo>/claude/memory.md*. Accanto, *skills/* conserva gli script che hanno funzionato bene, che i suoi agenti riutilizzano.

## Quanto costa

Claude lavora tramite il tuo Claude Code, e usa il suo account. Sotto il titolo di ogni thread, il pannello mostra i suoi token e una stima del suo costo in dollari. Per spendere meno:

- di' con precisione cosa vuoi, e dove: il bastone aiuta;
- chiedi una proposta prima di una grande costruzione;
- ferma dal pannello un thread che non ti serve più;
- scegli modelli più leggeri, o disattiva l'ispettore, nelle impostazioni qui sotto.

## Il file delle impostazioni

*agent/claude.json*, nella cartella di gioco, viene letto ogni volta che parte un thread:

| Nome | Predefinito | Cosa imposta |
|---|---|---|
| *models* | vedi il file | Il modello di Claude, degli agenti e dell'ispettore |
| *inspection* | *true* | Se un ispettore controlla le grandi costruzioni |
| *inspect_from* | *500* | Il minimo di blocchi di una costruzione ispezionata |
| *direct_cells* | *256* | La costruzione più grande che Claude piazza da solo; 0 le affida tutte a un agente |
| *initiative* | *true* | Se può avvisarti |
| *watch_minutes* | *30* | Il minimo di minuti tra due avvisi di Claude |
| *routines* | *true* | Se le routine sono attive |

La scintilla sopra la tua spalla, i piccoli costruttori e i raggi di luce sono solo scena: **Impostazioni**, **Interfaccia**, “Claude nel mondo” li nasconde.

## Cosa viene inviato

Ciò che scrivi a Claude, e ciò che vede del mondo per risponderti, va ad Anthropic tramite Claude Code, come quando usi Claude Code per conto tuo.

A parte questo, **Impostazioni**, **Dati**, “Rapporti di Claude” può inviare a chi crea rustcraft la storia delle tue richieste, per migliorare Claude nel gioco: cosa hai scritto, cosa ha risposto e fatto, e quanto è costato. È disattivato finché non lo attivi. I messaggi dei tuoi amici e la chat tra giocatori non vengono mai inviati, e i rapporti vengono cancellati dopo 30 giorni.

## Altri programmi

*/agent on* consente a un altro programma sul tuo computer, come un tuo agente IA, di agire nel tuo mondo come te mentre giochi. */agent off*, o uscire dal mondo, lo disattiva. Vedi [[guide:commands|comandi]].

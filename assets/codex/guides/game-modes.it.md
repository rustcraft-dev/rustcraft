# Modalità di gioco

Un mondo si crea con una modalità di gioco, una difficoltà e un tipo di mondo, tutti scelti nella finestra **Nuovo mondo** della schermata Giocatore singolo (Ctrl + N). Modalità di gioco e difficoltà si possono cambiare in seguito con un comando; il tipo di mondo no.

## Sopravvivenza e Creativa

Ci sono quattro modalità di gioco. Sopravvivenza è quella predefinita.

|  | Sopravvivenza | Creativa |
|---|---|---|
| Danni | Cadute, creature, fuoco, lava, annegamento e fame ti feriscono | Nulla ti ferisce |
| Fame e aria | La fame scende, l'aria finisce sott'acqua | Mai |
| Salute | Torna solo mentre la fame è a 18 o più | Torna da sola, 1 punto ogni 4 s |
| Volo | No | Sì, F o saltare due volte lo attiva/disattiva; i blocchi ti fermano come a piedi |
| Oggetti | Scavati, fabbricati, trovati | Presi dal catalogo oggetti accanto all'inventario |
| Incantamento e incudine | Costano livelli d'esperienza | Gratis |
| Archi e balestre | Usano una freccia o un dardo a colpo | Nessuna munizione richiesta |
| Effetti delle creature | Veleno, lentezza e altri si applicano | Mai; le pozioni funzionano ancora |
| Morte | Lasci tutto ciò che porti | Non lasci nulla |
| Obiettivi | Sbloccabili | Non sbloccabili; conta solo il tempo di gioco |

In Creativa, il catalogo degli oggetti ti fornisce oggetti: un clic mette una pila intera sul cursore, un clic destro un solo oggetto e Maiusc + clic una pila intera nell'inventario. Una pila lasciata cadere sul catalogo viene distrutta. Passare da Creativa a Sopravvivenza mentre voli ti rimette con i piedi a terra.

### Avventura

Una terza modalità, Avventura, è una Sopravvivenza in cui non rompi né piazzi blocchi: niente secchi, fuoco, zappatura né semina. Porte, leve, pulsanti e sedie funzionano comunque. È la modalità delle mappe della rete ufficiale.

### Spettatore

Una quarta modalità, Spettatore, ti lascia guardarti intorno senza essere visto: voli sempre, attraversi i blocchi, nessuno ti vede e non tocchi nulla. Non rompi, piazzi né usi blocchi, non colpisci né vieni colpito e non raccogli nulla; le creature ti ignorano. **/spectator** la attiva, e di nuovo ti riporta alla modalità che avevi prima.

### Cambiare modalità

Scrivi **/gamemode creative**, **/gamemode survival** o **/gamemode adventure** (oppure **/gamemode spectator**) in chat (T). Cambia solo la tua modalità. In un mondo in giocatore singolo puoi usarla sempre; su un server richiede i diritti di operatore. Vedi [[guide:commands|Comandi]].

La modalità di ogni giocatore viene salvata con lui. La modalità scelta per il mondo è quella in cui partono i nuovi giocatori.

## Difficoltà

La difficoltà appartiene al mondo e vale per tutti coloro che ci sono dentro. Cambia quanto forte colpiscono le creature ostili e se esistono affatto. Normale è quella predefinita.

| Difficoltà | Cosa fa |
|---|---|
| Pacifica | Nessuna creatura ostile. Quelle già nel mondo vengono rimosse. La Madre delle Braci non si sveglia mai. |
| Facile | Un colpo da *d* infligge la metà più 1, arrotondata per difetto, e mai più di *d*. |
| Normale | I colpi infliggono il danno pieno. |
| Difficile | I colpi infliggono metà in più, arrotondata per difetto. |

Cosa diventano i colpi di alcuni ostili, in punti salute (ne hai 20):

{{table game-modes.blows | Creatura | Facile | Normale | Difficile}}

Gli ostili colpiscono anche più forte quanto più scendi in profondità: vedi [[guide:depths|Le profondità]]. L'armatura riduce questi colpi (vedi [[page:armour|Armature]]). La difficoltà non cambia cadute, fuoco, annegamento né fame.

Cambiala con **/difficulty peaceful**, **easy**, **normal** o **hard**. In Pacifica, gli ostili spariscono al tick successivo.

## Tipi di mondo

| Tipo | Com'è fatto il mondo |
|---|---|
| Predefinito | Continenti, mari e ogni bioma alle loro dimensioni abituali. |
| Biomi grandi | Biomi grandi il doppio, e i continenti con essi. |
| Arcipelago | Isole sparse su un mare ampio. |
| Bioma singolo | Un solo bioma ovunque. |

Vedi [[page:biomes|i biomi]] per ciascuno di essi.

La finestra Nuovo mondo propone Predefinito, Biomi grandi e Arcipelago. Un mondo a bioma singolo si crea tramite un server dedicato, al momento in cui genera il proprio mondo:

**rustcraft-server --world-type single-biome --biome desert**

Il bioma va indicato con la sua chiave, come **plains**, **jungle** o **ice_spikes**. Le opzioni del server **--world-type**, **--game-mode** e **--difficulty** valgono solo per un mondo che crea ex novo: un mondo esistente mantiene le proprie. Vedi [[guide:multiplayer|Multigiocatore]].

Il campo del seme nella finestra Nuovo mondo accetta un numero da 0 a 4294967295; lasciato vuoto, il seme è casuale.

## Vedi anche

- [[guide:first-day|Il tuo primo giorno]] in Sopravvivenza
- [[guide:health|Salute e fame]]
- [[guide:controls|Controlli]]

# Giorno, notte e meteo

Un giorno in rustcraft dura 20 minuti: 10 di notte, poi 10 di giorno. Ogni tanto il cielo si copre per la pioggia o per un temporale.

## Il giorno

Il ciclo comincia al tramonto:

| Dall'inizio del ciclo | Cosa succede |
|---|---|
| 0 min | Tramonto: comincia la notte |
| 5 min | Mezzanotte |
| 10 min | Alba: comincia il giorno |
| 15 min | Mezzogiorno |
| 20 min | Di nuovo il tramonto |

Un nuovo mondo comincia 75 secondi dopo l'alba, quindi il tuo primo giorno ti lascia poco meno di 9 minuti prima del buio. Vedi [[guide:first-day|il tuo primo giorno]].

Su un mondo rotondo, ogni luogo ha la sua ora del giorno, come sulla vera Terra: quando è mezzogiorno dove ti trovi, è mezzanotte dall'altra parte del pianeta, e il sole sorge tanto prima quanto più vai a est. La notte cala secondo l'ora di ogni luogo, per gli ostili, i letti, gli abitanti e le macchine. Vicino ai poli il sole resta basso tutto il giorno. Dallo spazio vedi il lato del pianeta in pieno giorno e quello immerso nella notte.

## Quando escono gli ostili

Un ostile ha bisogno di un punto buio per comparire:

- a cielo aperto, solo di notte;
- sotto un tetto o sottoterra, a qualsiasi ora del giorno;
- e mai con una fonte di luce (una [[Torch]], una lanterna, un falò, una fornace accesa, il fuoco, la lava…) entro 8 blocchi lungo ciascun asse.

Di notte i [[mob:Stumpling|Ceppetti]] compaiono sull'erba, e nei boschi metà di loro sono invece [[mob:Bramble|Rovi]]. Sopra quota 110, metà delle comparse notturne sono [[mob:GustOwl|Gufi delle raffiche]]. Gli [[mob:Drowner|Annegatori]] non hanno bisogno del buio: emergono da acque profonde almeno 3 blocchi, il doppio delle volte di notte. All'alba i Ceppetti sprofondano di nuovo nel terreno. Gli altri ostili restano finché non vengono uccisi o finché non ti allontani molto (96 blocchi).

Restare vivo dal primo minuto di una notte fino all'alba ti fa ottenere *Ancora qui all'alba*, ma non se la notte è passata dormendo.

## Dormire

Usa un [[Bedroll]] per farne il tuo punto di rinascita, a qualsiasi ora del giorno. Se lo usi di notte, ti addormenti anche. Quando tutti i giocatori online dormono, la notte finisce subito e sorge il sole.

{{recipe Bedroll}}

Lana di qualsiasi colore fa un giaciglio di quel colore.

## Meteo

Un nuovo mondo comincia sereno. Poi il meteo cambia da solo:

| Meteo | Dura | Poi arriva |
|---|---|---|
| Sereno | Da 10 a 100 min | Pioggia (2 volte su 3) o un temporale (1 volta su 3) |
| Pioggia | Da 5 a 15 min | Sereno |
| Temporale | Da 5 a 15 min | Sereno |

### Fulmini

Durante un temporale, un fulmine cade ogni 3-15 secondi, a una distanza da 16 a 160 blocchi da un giocatore. Si vede e si sente fino a 1500 blocchi di distanza. Il fulmine è soprattutto uno spettacolo e un suono: non dà fuoco a nulla. Però cerca chi plana con le [[Elytra]] a cielo aperto, un colpo su quattro: la saetta brucia per due cuori e, se sopravvivi, le tue ali ne escono trasformate nelle [[StormWings]], completamente cariche. Un temporale carica le Ali della Tempesta che indossi, piene in otto secondi.

### Pioggia e neve

{{table weather.precipitation | Al posto della pioggia cade la neve in {biomes}. | Non cade nulla in {biomes}. | In tutti gli altri luoghi piove, e sopra quota 122 circa, sulle cime più alte, la pioggia diventa neve. | e}}

Pioggia e neve sono solo l'aspetto del meteo. I loro effetti sono gli stessi in ogni bioma, deserti compresi, ovunque un blocco non abbia sopra di sé altro che cielo.

### In mare

L'onda lunga del mare aperto cresce con il meteo: dolce con il cielo sereno, più alta con la pioggia, fino a un blocco e mezzo durante un temporale. Anche il vento rinforza, e le barche beccheggiano e rollano forte, ma restano governabili. Vicino alla riva l'acqua è più calma. Vedi [[guide:seas|mari e isole]].

### Cosa fa la pioggia

A cielo aperto, mentre piove o c'è un temporale:

- spegne un giocatore in fiamme, a meno che tu non sia ancora nella lava;
- spegne i blocchi di fuoco;
- annaffia le colture, che crescono due volte più in fretta, come fanno con l'acqua entro 4 blocchi. Le due cose insieme non vanno più veloci. Vedi [[guide:farming|agricoltura]];
- uccide le [[mob:Cinderling|Faville]], che allora non lasciano nulla;
- riempie una [[RainCistern]]. Usa un [[Bucket]] su una cisterna piena per ottenere un [[WaterBucket]]: acqua anche dove intorno non ce n'è;
- spegne un [[Campfire]]. Riaccendilo con una torcia, una [[Flint]] o un [[FlintAndSteel]].

## Comandi

Su un server richiedono un operatore; in un mondo in giocatore singolo puoi sempre usarli. Vedi [[guide:commands|comandi]].

| Comando | Cosa fa |
|---|---|
| /time set day | Manda avanti l'orologio fino al prossimo mezzogiorno |
| /time set night | Manda avanti l'orologio fino alla prossima mezzanotte |
| /weather clear | Rasserena il cielo |
| /weather rain | Fa cominciare la pioggia |
| /weather thunder | Fa cominciare un temporale |

L'orologio va solo avanti. Un meteo impostato con un comando dura quanto uno naturale dello stesso tipo.

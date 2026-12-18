module: rustcraft:disasters
# Disastri naturali

Tre disastri possono colpire il mondo: un tornado, un'eruzione vulcanica e uno tsunami. Devastano davvero il territorio, e ciò che lasciano resta: una cicatrice di alberi divelti, una nuova montagna, una spiaggia di sabbia fin nell'entroterra. Per ora solo un operatore può richiamarli, con */disaster*.

## Richiamarne uno

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: ne richiama uno davanti a te. Un tornado si forma a circa 140 blocchi di distanza, un vulcano a circa 120.
- *[power]*: da 1 a 5, 3 per impostazione predefinita. La potenza di un tornado è la sua scala, da EF1 a EF5.
- *[distance]*: quanto avanti, in blocchi.
- *[seconds]*: lo fa partire già avanti di quei secondi, per vedere subito una fase successiva.
- */disaster list*: cosa infuria, a che punto è e quanto dista.
- */disaster stop*: placa subito tutti i disastri. La lava si raffredda, il mare torna al suo livello e ciò che è stato distrutto resta distrutto.

Ne infuriano al massimo tre alla volta. Una barra in cima allo schermo indica il più vicino. Un mondo senza il modulo dei disastri rifiuta il comando.

## Ciascuno in cinque atti

Ogni disastro attraversa un presagio, una crescita, un culmine, un declino e una cicatrice, i suoi strascichi. Il cielo si oscura sopra di esso, la terra trema nelle vicinanze e lo senti arrivare da lontano.

## Il tornado

- Il presagio: le nuvole si abbassano e girano sopra il punto in cui si formerà.
- Tocca terra e avanza verso il punto da cui lo hai richiamato, passandoti accanto.
- Il vento strappa ciò che raggiunge, partendo dal più debole: foglie, piante e vetro, poi legno e terra. A EF4 ed EF5 strappa via anche la pietra. Scortica l'erba dal suolo al suo passaggio.
- Ciò che strappa vola intorno all'imbuto e ricade più avanti, in cumuli di blocchi.
- Attira giocatori e creature verso il suo nucleo e li scaglia in alto. Stai fuori dalla sua traiettoria.

## L'eruzione

- Il presagio: il terreno romba e fessure di magma brillano dove sorgerà il vulcano.
- Un'esplosione apre la bocca e scaglia blocchi, poi la montagna si gonfia, di basalto e [[Cinder|cenere vulcanica compatta]], con un cratere in cima.
- Al culmine si alza una colonna di cenere, i fulmini scoccano al suo interno, bombe di magma piovono intorno e fiumi di lava scendono lungo i fianchi. La lava che raggiunge l'acqua diventa ossidiana.
- Colate piroclastiche si riversano giù dal cono: bruciano le foglie, carbonizzano i tronchi in [[CharredLog|tronchi carbonizzati]], danno fuoco a ciò che brucia e ustionano chiunque raggiungano.
- [[VolcanicAsh|Cenere vulcanica]] cade sul territorio intorno e vi si deposita.
- Nella cicatrice la lava si incrosta in basalto. La nuova montagna resta.

## Lo tsunami

- Ha bisogno del mare aperto: profondo almeno 6 blocchi per 32 blocchi, entro 300 blocchi. Cerca prima davanti a te, poi tutt'intorno. Senza mare aperto, viene rifiutato.
- Il presagio: il mare si ritira. Il fondale resta scoperto, con relitti e barche sulla sabbia.
- Poi l'onda arriva a riva. Risale le valli, aggira le colline e rompe ciò che raggiunge: più l'acqua è veloce e profonda, più distrugge. Il legno galleggia via con essa.
- Nell'onda nuoti e puoi annegare, e la corrente ti trascina.
- La risacca riporta l'acqua al mare. Nella cicatrice, la sabbia copre il terreno allagato e l'acqua resta nelle conche abbastanza profonde da trattenerla.

## Cosa risparmiano

- La roccia madre e i blocchi che nessuna esplosione rompe.
- Tutto, quando la regola *blast_breaking* è disattivata: i disastri allora non rompono nulla, anche se il vulcano cresce comunque.
- I bauli e gli altri contenitori che rompono lasciano cadere ciò che contenevano.

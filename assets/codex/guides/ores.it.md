# Minerali

I minerali sono sparsi nella pietra (e nella [[Gloomrock]] sotto di essa) in piccoli ammassi e vene dritte. Ogni minerale ha la propria fascia di altezze: carbone, rame e stagno sono comuni e alti, il ferro sta nel mezzo, oro e diamanti sono profondi e rari.

Le altezze dipendono dal mondo. Un **nuovo mondo** è profondo: la sua roccia madre è a y -64. Un mondo salvato prima dell'arrivo del sottosuolo profondo è **poco profondo**: la sua roccia madre è a y 0, e i suoi minerali sono compressi nella pietra sopra di essa. Vedi [[guide:depths|le profondità]] per gli strati di ciascun tipo.

## Ogni minerale

“Tentativi” è quanti ammassi o vene di quel minerale partono in ogni chunk 16 x 16 x 16 di pietra nella sua fascia. Una vena può spingersi fino a 7 blocchi dal punto di partenza, quindi il minerale compare anche un po' oltre la fascia.

{{table ores.spread | Minerale | Nuovo mondo: y | Tentativi | Vecchio mondo: y | Tentativi | Ammasso | Vena | Vene | da {from} a {to} | -}}

In un nuovo mondo, oro e diamanti non sono distribuiti in modo uniforme nella loro fascia. L'oro mantiene 4 tentativi su 5 a y -32 e sotto, ma solo 2 su 5 sopra. I diamanti mantengono 4 tentativi su 5 a y -42 e sotto, e solo 6 su 100 sopra: quasi tutti si trovano tra y -58 e -42.

Rame e stagno non prendono mai il posto di un altro minerale. Gli altri minerali possono farlo: un minerale più raro vince il blocco se due lo raggiungono.

## Scavo e fusione

Ogni minerale richiede un piccone almeno del livello indicato sotto. Con uno più debole, o senza piccone, il blocco si rompe e non lascia nulla.

{{table ores.mining | Minerale | Piccone richiesto | Lascia | Fonde in | Qualsiasi | Legno o oro | Pietra o bronzo | Ferro | Diamante | -}}

- Minerale di carbone e minerale di diamante danno subito la loro risorsa, insieme all'esperienza: 1 punto per il carbone, 5 per un diamante.
- I minerali di rame, stagno, ferro e oro lasciano sé stessi. Fondili in una [[Furnace]] (10 s ciascuno); la loro esperienza esce invece dalla fornace.
- Lo stagno richiede un piccone di pietra, quindi uno [[StonePickaxe]] viene prima del bronzo: tre lingotti di rame e un lingotto di stagno fanno 4 [[BronzeIngot]].
- Oro e diamanti richiedono entrambi un [[IronPickaxe]].

## Ardesia e calcare

Due rocce crescono in grandi sacche da 20 a 27 blocchi anziché in ammassi, in entrambi i tipi di mondo. Accettano qualsiasi piccone e lasciano sé stesse, per costruire.

| Roccia | y | Sacche per chunk |
|---|---|---:|
| [[Slate]] | da 5 a 30 | 12 |
| [[Limestone]] | da 40 a 100 | 8 |

Sotto y 0 in un nuovo mondo la roccia è [[Gloomrock]]. Scavata, lascia [[CobbledGloomrock]], che fonde di nuovo in roccia cupa.

## Trovare i diamanti

- In un nuovo mondo, scava fino a **y -42 e sotto**, fino a -58. È dentro il [[guide:depths|livello della Fornace]] (sotto y -40), dove gli ostili sono forti il doppio, e appena sopra la lava che riempie ogni grotta a y -54 e sotto.
- In un vecchio mondo, i diamanti si trovano tra y 5 e 16.
- Un ammasso di diamanti è di 2-6 blocchi e c'è al massimo un tentativo per chunk: scava lunghi cunicoli a una sola altezza invece di scendere in verticale.
- I diamanti compaiono anche nei bauli. Il baule di un santuario contiene da 1 a 3 diamanti il 55 % delle volte, un tesoro sepolto il 60 % delle volte (vedi [[guide:structures|le strutture]]). Un ostile ucciso nella Fornace ne lascia uno 1 volta su 20.

## Trovare l'oro

- In un nuovo mondo, l'oro si trova da y -60 a -8, ed è il doppio più comune a y -32 e sotto. In un vecchio mondo, cerca tra y 5 e 32.
- Gli ostili uccisi nella Fornace lasciano un [[GoldIngot]] 1 volta su 6, e i bauli dei santuari e dei tesori sepolti sono ricchi di lingotti d'oro.

## Ghiaia e selce

La [[Gravel]] si rompe con qualsiasi cosa, più in fretta con una pala, e lascia una [[Flint]] invece di sé stessa 1 volta su 10. La ghiaia ricopre i fondali dei mari e dei laghi più profondi. La selce serve per fare [[Arrow|frecce]], la [[Spear]] e l'[[FlintAndSteel]].

La selce cade anche dai [[mob:Roller|Rotoloni]] (1 su 5) e dalle [[mob:Cinderling|Faville]] (1 su 10).

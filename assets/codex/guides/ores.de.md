# Erze

Erze sind in kleinen Vorkommen und geraden Adern durch den Stein (und den [[Gloomrock]] darunter) verteilt. Jedes Erz hat sein eigenes Höhenband: Kohle, Kupfer und Zinn sind häufig und liegen hoch, Eisen liegt in der Mitte, Gold und Diamanten tief und selten.

Die Höhen hängen von der Welt ab. Eine **neue Welt** ist tief: Ihr Grundgestein liegt bei y -64. Eine Welt aus der Zeit vor dem tiefen Untergrund ist **flach**: Ihr Grundgestein liegt bei y 0, und ihre Erze drängen sich im Stein darüber. Siehe [[guide:depths|die Tiefen]] für die Schichten beider Arten.

## Jedes Erz

„Versuche“ gibt an, wie viele Vorkommen oder Adern des Erzes in jedem 16×16×16-Chunk Stein seines Höhenbands beginnen. Eine Ader kann bis zu 7 Blöcke von ihrem Startpunkt abweichen, sodass Erz auch knapp außerhalb des Bands auftaucht.

{{table ores.spread | Erz | Neue Welt: y | Versuche | Alte Welt: y | Versuche | Vorkommen | Ader | Adern | {from} bis {to} | -}}

In einer neuen Welt sind Gold und Diamanten nicht gleichmäßig über ihr Band verteilt. Gold behält 4 von 5 Versuchen bei y -32 und darunter, aber nur 2 von 5 darüber. Diamanten behalten 4 von 5 Versuchen bei y -42 und darunter und nur 6 von 100 darüber: Fast alle liegen zwischen y -58 und -42.

Kupfer und Zinn ersetzen niemals ein anderes Erz. Die übrigen Erze können das: Treffen zwei auf denselben Block, gewinnt das seltenere Erz.

## Abbauen und Schmelzen

Jedes Erz braucht mindestens die unten genannte Spitzhackenstufe. Mit einer schwächeren oder ohne Spitzhacke zerbricht der Block und lässt nichts fallen.

{{table ores.mining | Erz | Benötigte Spitzhacke | Lässt fallen | Schmilzt zu | Beliebig | Holz oder Gold | Stein oder Bronze | Eisen | Diamant | -}}

- Kohleerz und Diamanterz geben ihren Rohstoff sofort samt Erfahrung: 1 Punkt für Kohle, 5 für einen Diamanten.
- Kupfer-, Zinn-, Eisen- und Golderz lassen sich selbst fallen. Schmelz sie in einem [[Furnace]] (je 10 s); ihre Erfahrung kommt stattdessen aus dem Ofen.
- Zinn braucht eine Steinspitzhacke, daher kommt eine [[StonePickaxe]] vor Bronze: Drei Kupferbarren und ein Zinnbarren ergeben 4 [[BronzeIngot]].
- Gold und Diamanten brauchen beide eine [[IronPickaxe]].

## Schiefer und Kalkstein

Zwei Gesteine entstehen in großen Taschen von 20 bis 27 Blöcken statt in kleinen Vorkommen, in beiden Welttypen. Sie brauchen eine beliebige Spitzhacke und lassen sich selbst als Baumaterial fallen.

| Gestein | y | Taschen pro Chunk |
|---|---|---:|
| [[Slate]] | 5 bis 30 | 12 |
| [[Limestone]] | 40 bis 100 | 8 |

Unter y 0 in einer neuen Welt besteht der Fels aus [[Gloomrock]]. Abgebaut gibt er [[CobbledGloomrock]], der sich wieder zu Düsterstein schmelzen lässt.

## Diamanten finden

- Grab in einer neuen Welt bis **y -42 und tiefer**, hinab bis -58. Das liegt in der [[guide:depths|Stufe der Esse]] (unter y -40), wo Feinde doppelt so stark sind, und knapp über der Lava, die ab y -54 jede Höhle füllt.
- In einer alten Welt liegen Diamanten zwischen y 5 und 16.
- Ein Diamantvorkommen umfasst 2 bis 6 Blöcke bei höchstens einem Versuch pro Chunk: Grab lange Stollen auf einer Höhe, statt nur nach unten zu graben.
- Diamanten finden sich auch in Truhen. Eine Heiligtums-Truhe enthält in 55 % der Fälle 1 bis 3 Diamanten, ein vergrabener Schatz in 60 % (siehe [[guide:structures|Bauwerke]]). Ein in der Esse besiegter Feind lässt in 1 von 20 Fällen einen fallen.

## Gold finden

- In einer neuen Welt liegt Gold von y -60 bis -8 und ist ab y -32 abwärts doppelt so häufig. In einer alten Welt such zwischen y 5 und 32.
- Feinde aus der Esse lassen in 1 von 6 Fällen einen [[GoldIngot]] fallen, und Truhen in Heiligtümern und vergrabenen Schätzen sind reich an Goldbarren.

## Kies und Feuerstein

[[Gravel]] zerbricht mit allem — schneller mit einer Schaufel — und lässt in 1 von 10 Fällen einen [[Flint]] statt sich selbst fallen. Kies bedeckt den Grund tieferer Meere und Seen. Feuerstein ergibt [[Arrow|Pfeile]], den [[Spear]] und [[FlintAndSteel]].

Feuerstein fällt außerdem von [[mob:Roller|Rollern]] (1 zu 5) und [[mob:Cinderling|Aschlingen]] (1 zu 10).

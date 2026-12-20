module: space
# Orbitalstationen

Eine Station ist eine Basis, die die Erde umkreist. Bau sie im freien All, hoch über dem Boden, aus beliebigen Blöcken des Spiels; gründe sie mit einem [[OrbitalCore|Orbitalkern]], und von da an zieht sie mit allem darin auf ihrer Umlaufbahn, während du an Bord lebst. Siehe [[guide:living-in-space|Leben im All]] für Luft und Raumanzug.

## Eine Station gründen

1. Stell am Boden einen [[OrbitalCore|Orbitalkern]] her: Eisen, Glas und Kupfer.
2. Flieg hinauf ins freie All, jenseits der Voûte und noch vor dem Asteroidengürtel, und bau dort. Alles, was zur Station gehören soll, muss über andere Blöcke Fläche an Fläche mit dem Kern verbunden sein: Wände, Böden, Truhen, Maschinen.
3. Mach einen Rechtsklick auf den Kern. Der Bildschirm **Station gründen** fragt nach Name und Umlaufbahn und zeigt für jede Bahn, wie lange ein Umlauf dauert, wie schnell die Station fliegt und wie viel Prozent jedes Umlaufs sie im Schatten der Erde verbringt.
4. Drück **Gründen**. Jeder mit dem Kern verbundene Block wird Teil der Station samt dem Inhalt von Truhen, Öfen und Batterien. Du, die anderen Spieler ringsum und die Schiffe daneben reisen mit deinem Tempo mit: Nichts scheint sich zu bewegen, aber du bist nun an Bord.

Eine Station fasst bis zu 50 000 Blöcke innerhalb von 256 Blöcken um ihren Kern in jede Richtung. Kann sie nicht gegründet werden, sagt der Bildschirm warum: zu nah am Boden, zu nah am Gürtel oder einem Planeten, nicht im freien All oder zu groß.

## Die drei Umlaufbahnen

- **Niedrig**: ein Kreis um die Erde durch den Gründungsort, nahe der Äquatorebene. Je niedriger die Station, desto kürzer ihr Umlauf.
- **Polar**: ein Kreis durch denselben Ort, der über beide Pole führt: Sie sieht die gesamte Erde unter sich vorbeiziehen.
- **Fest**: Die Station dreht sich mit der Erde mit und bleibt in jeder Höhe über demselben Ort am Boden. Über einer unbewegten Erde steht sie still.

Der Schattenanteil zählt für [[SolarPanel|Solarmodule]]: Im Schatten der Erde liefern sie nichts. Batterien tragen die Station hindurch.

## Leben an Bord

In ihrem Inneren verhält sich eine Station wie die normale Welt: Truhen, Öfen, Feldfrüchte, Strom, Signal und der Architekt-Modus funktionieren wie am Boden. Nichts wiegt und es gibt keine Luft, wie überall im freien All: Dichte Räume ab und fülle sie, trag draußen einen Raumanzug und flieg mit dem Jetpack. Erde und Sonne ziehen vorbei, während die Station kreist: Auf den meisten Bahnen verdeckt die Erde bei jedem Umlauf zeitweise die Sonne.

Den Kern abzubauen hebt die Station nicht auf: Sie bleibt auf ihrer Umlaufbahn.

## Gewicht an Bord: der Schwerkraftgenerator

Ein [[GravityGenerator|Schwerkraftgenerator]] gibt einem abgeschlossenen Raum das Gewicht des Bodens. Stell ihn aus Eisen, Kupfer und einer [[Battery|Batterie]] her, setz ihn in eine Wand des Raums, die Vorderseite nach innen, und versorg ihn mit Strom.

- Sein Gewicht zieht immer nach unten, wohin die Station auch fliegt: Bau Böden, keine Wände zum Stehen.
- Er braucht 2 kW je 1 000 Felder seines Raums. Bekommt er weniger, wiegt der Raum anteilig weniger; ohne Strom gar nichts.
- Der Raum muss dicht sein: Öffnest du eine Tür oder brichst eine Wand ab, wiegt der Raum nichts, bis er wieder geschlossen ist. In einer Station darf ein Raum bis zu 32 768 Felder groß sein, achtmal so groß wie am Boden oder im offenen All: eine Halle, ein Hangar.
- Ein [[GravityCrystal|Schwerkraftkristall]] in der Nähe hat weiter Vorrang. Spieler, Tiere und fallengelassene Gegenstände spüren ihn alle; das HUD zeigt, wie viel du wiegst, wo es weniger ist als am Boden.

## Hangars

Ein Hangar lässt Schiffe hinein und hinaus, ohne seine Luft zu verlieren.

- **Hangarplatten** ([[HangarPanel|Hangarplatte]]) bilden sein Tor. Platten, die Seite an Seite liegen, sind ein Tor, egal wie groß, bis zu 1 024 Platten. Ein Signal an einer davon, ein Hebel, ein Knopf oder ein Kabel, zieht sie alle auf einmal ein: Eine eingezogene Platte ist ein schmaler Rahmen, durch den Spieler, Schiffe und die Luft gehen. Endet das Signal, kommt das Tor zurück, aber nie auf einen Spieler oder ein Schiff: Es wartet, bis der Weg frei ist.
- **Luftvorhänge** ([[HangarCurtain|Luftvorhang]]) halten die Luft. Schließ sie wie jede Maschine an ein Stromnetz an: Versorgt ist jeder Block ein schwacher Lichtschleier, der die Luft des Raums drinnen hält, während Spieler, Schiffe und Gegenstände hindurchgehen. Ohne Strom oder vom Signal abgeschaltet ist ein Vorhang nur eine Öffnung. Jeder Block braucht 100 W.

Setz eine Wand aus Vorhängen direkt innen vor das Tor: Öffne die Platten, und der Hangar behält seine Luft, während ein Schiff durch den Vorhang fliegt. Schließ sie wieder, bevor der Strom ausfällt.

## Der Faden

Eine feste Station steht den ganzen Tag über demselben Ort am Boden: Ein Kabel kann die beiden verbinden, der Faden, zu sehen vom Boden, aus dem Weltraum und von der Station aus.

- Setz einen [[OrbitalAnchor|Orbitalanker]] in eine feste Station und einen [[GroundAnchor|Bodenanker]] auf den Boden direkt darunter, höchstens 32 Blöcke seitlich von dem Ort, über dem sie steht. Welcher zuerst kommt, ist egal: Der zweite, den du setzt, spannt das Kabel, eine Linie aus Licht vom Boden bis zur Station.
- Der Bodenanker braucht freien Himmel: kein Block über ihm bis zum oberen Rand der Welt, denn das Kabel geht senkrecht durch die Luft nach oben. Er hält nur auf dem Boden der Erde, weder im Himmel noch auf einer anderen Welt.
- Eine Station hält einen einzigen Faden, und ein Bodenanker eine einzige Station. Eine Station, die um die Erde kreist, hält keinen: Ihr Kabel würde über den Boden fegen.
- Wo keine feste Station steht, sagt ein gesetzter Bodenanker, wo die nächste steht. Bau einen der beiden Anker ab, und der Faden ist weg, bis er wieder gespannt wird.
- Der Orbitalanker kostet das ganze Kabel: einen Orbitalkern, Diamantblöcke und Eisenblöcke.

Ist das Kabel gespannt, trägt es:

- Ein Rechtsklick auf einen der beiden Anker, und eine Kabine steigt den Faden hinauf zur Station oder an ihm hinab zum Boden, in etwa einer halben Minute, durch Himmel und Weltraum ohne Ladebildschirm. Die Spieler, die auf dem Anker oder direkt daneben stehen, fahren mit, bis zu fünf in einer Kabine.
- Niemand steigt unterwegs aus: Die Kabine hält dich fest und gibt dir Luft. Sie bremst, wo der Himmel in den Weltraum übergeht, und bei der Ankunft, und alle werden unverletzt neben dem Anker am anderen Ende abgesetzt, oder auf ihm, wo daneben nichts sie trägt.
- Ein [[ThreadDock|Fadendock]], an einen Anker gesetzt (schleich, um einen Block an ihn zu setzen), ist eine Truhe aus zwei Teilen. Was seine oberen zwei Reihen enthalten, geht den Faden entlang, bis zu 64 Gegenstände pro Sekunde, in die letzte Reihe der Docks am Anker am anderen Ende, wo es bleibt: Aus dieser Reihe wird nichts zurückgeschickt. Solange das Dock am anderen Ende voll ist oder es keines gibt, warten die Waren.

## Zurückkehren

Verlass die Station, indem du mit Jetpack oder Schiff weit genug von ihren Blöcken wegfliegst: Du bist wieder im freien All und bewegst dich noch mit ihr mit. Von dort fliegst du wie von jeder Raumfahrt zurück zur Erde. Um zur Station zurückzukehren, flieg auf sie zu wie auf ein Schiff: Nah genug bist du wieder an Bord.

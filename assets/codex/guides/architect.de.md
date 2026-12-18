# Der Architekt-Modus

Der Architekt-Modus formt die Welt mit großen Zügen: ein Boden, eine Mauer, ein Quader aus Stein, eine Glaskuppel, ein Loch in einem Hügel, ein Bauwerk kopiert und ein Stück weiter neu gesetzt. Er ist für **Operatoren** im **Kreativmodus** gedacht — im Einzelspieler bist das du. Drück **Tab**, um ihn ein- und auszuschalten; oben links zeigt ein Fenster seine Einstellungen und Tasten.

Solange er aktiv ist, zeichnen die Maustasten, statt Blöcke abzubauen und zu setzen, und seine Reichweite ist groß: etwa 128 Blöcke.

## Einen Quader zeichnen

- **Zweimal Rechtsklick** baut. Der erste Klick beginnt auf der anvisierten Fläche; bewegst du das Fadenkreuz, wächst der Quader grün über die Ebene dieser Fläche; der zweite Klick setzt ihn aus dem Block in deiner Hand.
- **Zweimal Linksklick** höhlt rot aus: Die Blöcke im Quader werden zu Luft.
- **Alt und zwei Klicks** wählen blau aus, ohne etwas zu verändern.
- Zwischen den beiden Klicks verdickt das **Mausrad** den Quader: Nach oben hebt ein Bauwerk an oder vertieft eine Aushöhlung, nach unten geht es in die andere Richtung. Mit **Strg** bewegt es sich um 8 Blöcke pro Raste.
- Die jeweils andere Maustaste bricht das Zeichnen ab.

Unter dem Fadenkreuz erscheinen während des Zeichnens Größe und Blockzahl des Quaders. Eine Bearbeitung umfasst höchstens 2.097.152 Blöcke: Ein größerer Quader leuchtet rot und wird abgelehnt.

## Die Auswahl

Der zuletzt gezeichnete Quader ist deine Auswahl, blau umrahmt. Ziel auf eine seiner Seiten und dreh das Mausrad: Diese Seite wird herausgeschoben oder hineingezogen, und ein Kreuz markiert sie. Danach mit **Alt** und einem Buchstaben:

- **Alt+F** füllt sie mit dem Block in der Hand, **Alt+D** (oder **Entf**) leert sie.
- **Alt+R** ersetzt darin jeden Block derselben Art wie den anvisierten durch den Block in der Hand — oder durch Luft, wenn deine Hand leer ist.
- **Alt+C** kopiert sie, **Alt+X** schneidet sie aus, **Alt+V** fügt ein: Die Kopie folgt orange deinem Blick, das Mausrad dreht sie jeweils um eine Vierteldrehung, ein Rechtsklick setzt sie so oft du willst, und ein Linksklick beendet das Einfügen.
- **Alt+E** stapelt sie: Kopien reihen sich in deiner Blickrichtung aneinander, das Mausrad zählt sie (bis 64), und ein Rechtsklick setzt sie. Eine längere Mauer, ein höherer Turm, eine Säulenreihe.
- **Alt+Q** hebt die Auswahl auf.

Die Buchstaben entsprechen dem Aufdruck deiner Tastatur: Auf einer QWERTZ- oder AZERTY-Tastatur ist **Alt+Z** die Taste mit dem Aufdruck Z.

## Formen, Füllungen und Masken

- **Alt+S** wechselt die Form im Quader: Quader, stehender Zylinder oder Kugel. Die Vorschau zeigt ihre Ringe.
- **Alt+H** wechselt die Füllung: voll, hohl (eine einen Block dicke Schale), Wände (ohne Boden und Decke) oder Kanten (ein Rahmen).
- **Alt+M** wechselt die Maske: über alles, nur in der Luft (Bestehendes bleibt stehen) oder nur über Blöcke (Luft bleibt Luft — etwa um einen Hügel mit anderem Stein zu verkleiden).
- **Alt+B** mischt alle Blöcke deiner Schnellleiste zufällig durcheinander, für einen Boden aus Stein und Kies oder eine Mauer aus verwitterten Ziegeln.
- **Alt+A** legt fest, ob beim Einfügen auch die Luft mitgesetzt wird und überdeckte Blöcke leert (eine exakte Kopie, Standard) oder ob Bestehendes stehen bleibt.

Aushöhlen und Leeren übernehmen die gewählte Form, leeren sie aber immer vollständig.

## Baupläne

Ein Bauplan ist ein Bauwerk in einer eigenen Datei, das du in jeder anderen Welt platzieren kannst: in einer anderen deiner Welten oder auf einem Server, auf dem du Operator bist.

- Wähl das Bauwerk aus (**Alt** und zwei Klicks), dann öffnet **Alt+P** deine Baupläne. Gib einen Namen ein und drück **Enter**: Die Auswahl wird genau so gespeichert, wie sie steht, samt Ausrichtung der Blöcke und enthaltener Luft. Die Zwischenablage ändert sich nicht.
- In einer anderen Welt öffnest du **Alt+P** und klickst neben einem Bauplan auf **Platzieren**: Er folgt orange deinem Blick wie beim Einfügen, das Mausrad dreht ihn, und ein Rechtsklick setzt ihn beliebig oft. **Alt+Z** macht es rückgängig.
- Ein Bauplan ist eine Datei im Ordner *blueprints* des Spielordners mit seinem Namen als Dateiname: Kopiere sie, um sie mit einem Freund zu teilen, der sie in seinen Ordner legt. Sie dient auch als gespeicherte Karte, die ein Paket aus seinem Ordner *maps* laden kann.
- Blöcke, die die Zielwelt nicht kennt (aus einem fehlenden Paket), bleiben leer, und das Spiel nennt ihre Namen. Truhen werden leer gesetzt, und gespeichert werden ausschließlich Blöcke.

**Löschen** fragt nach, bevor ein Bauplan endgültig entfernt wird.

## Rückgängig und Wiederholen

**Alt+Z** macht deine letzte Bearbeitung rückgängig, **Alt+Y** wiederholt sie. Der Server behält deine letzten 32 Bearbeitungen, solange du in der Welt bleibst; jeder Operator macht nur seine eigenen rückgängig. Eine große Bearbeitung wird über einige Sekunden hinweg gesetzt: Das Fenster zeigt den Fortschritt, und deine nächsten Befehle warten darauf.

## Im Chat

- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape]* füllt den Quader zwischen zwei Ecken: *~* steht für deine eigene Position, *~3* für drei Blöcke davon entfernt. *air* leert ihn. Beispiel: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- */undo* und */redo* machen rückgängig und wiederholen, genau wie **Alt+Z** und **Alt+Y**.

Siehe [[guide:commands|Befehle]] für die übrigen Befehle.

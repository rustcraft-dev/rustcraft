# Steuerung

rustcraft wird mit Tastatur und Maus gespielt. Jede Taste unten ist die Standardbelegung: Alle außer Esc lassen sich in den Einstellungen ändern, und jede Aktion kann zwei Tasten haben.

## Maus

| Taste | Was sie tut |
|---|---|
| Linke Taste | Baut den anvisierten Block ab (gedrückt halten) oder schlägt eine Kreatur. Gehalten schwingt die Waffe erneut, sobald sie aufgeladen ist. |
| Rechte Taste | Benutzen: Block setzen, Truhe, Ofen oder [[CraftingTable]] öffnen, essen, mit einem Dorfbewohner reden, einen [[Bow]] spannen, einen [[Shield]] heben, an eine Seilrutsche hängen, ein Pferd, Boot oder einen gezähmten Wyvern besteigen, einen Wyvern füttern, auf einem Stuhl sitzen. |
| Shift links + rechte Taste | Einen Block an eine Truhe, einen Ofen oder einen anderen öffenbaren Block setzen, statt ihn zu öffnen. An deinem eigenen [[mob:Donkey]] oder [[mob:Mule]] die Truhe auf seinem Rücken öffnen. |
| Mausrad | Wählt den nächsten oder vorigen Schnellleistenplatz. Springt vom letzten Platz wieder zum ersten. |

## Tasten

### Bewegung

| Aktion | Standardtaste |
|---|---|
| Vorwärts | W oder Pfeil hoch |
| Rückwärts | S oder Pfeil runter |
| Nach links | A oder Pfeil links |
| Nach rechts | D oder Pfeil rechts |
| Springen | Leertaste |
| Sprinten | Strg links |
| Rutschen / Rollen | Z |
| Fliegen umschalten | F oder zweimal Springen |
| Hochfliegen | Leertaste |
| Schleichen / runterfliegen | Shift links |
| Accessoire benutzen | V |
| Steuer verlassen | F |
| Zauberrad | R |

### Oberfläche

| Aktion | Standardtaste |
|---|---|
| Pause | Esc |
| Inventar | E |
| Gegenstand fallen lassen | Q |
| Hände tauschen | X |
| Chat | T |
| FPS-Anzeige | F8 |
| Karte | M |
| Karte vergrößern | = |
| Karte verkleinern | - |

### Ansicht

| Aktion | Standardtaste |
|---|---|
| Kameraansicht | F5 |
| Zoom | C |
| Sichtweite verringern | O |
| Sichtweite erhöhen | P |

### Debug

| Aktion | Standardtaste |
|---|---|
| Debug-Anzeige | F3 |
| Chunk-Grenzen | F4 |
| Block-Drahtgitter | F6 |
| Raycast-Debug | F7 |
| Chunks neu laden | F10 |

### Was einige davon tun

- **Sprinten**: Drück die Taste beim Vorwärtsgehen oder tipp zweimal schnell auf Vorwärts; der Sprint hält an, solange du vorwärtsläufst. Mit 6 Nahrung oder weniger kannst du nicht sprinten.
- **Springen** (Leertaste) funktioniert noch eine Zehntelsekunde, nachdem du über eine Kante getreten bist, und ein kurz vor der Landung gedrückter Sprung löst sofort beim Bodenkontakt aus. Mit den [[CramponSoles]] in der Luft gegen eine Wand gedrückt, stößt er dich mit einem **Wandsprung** hoch und von ihr weg, zweimal vor der nächsten Landung. Mit den [[GripGloves]] läufst oder springst du an eine ein oder zwei Blöcke hohe Kante mit Platz darauf und **ziehst dich von selbst hoch**, wobei du einen Teil deines Tempos behältst. Mit den [[Elytra]] auf dem Rücken öffnet Springen sie im Fallen, und im Gleiten lässt es dich **flügelschlagen**, hoch und vorwärts, dreimal vor einer Landung oder einem Aufwind (siehe [[Elytra]]). Die [[StormWings]] schlagen genauso; die [[VeilWings]] schlagen nicht: Halte im Gleiten Springen, um zu **schweben**, drei Sekunden lang vor der Landung.
- **Schleichen** (Shift links): Du gehst langsam und kannst nicht über eine Kante fallen, selbst aus dem Sprint heraus. Dieselbe Taste taucht im Wasser ab, fliegt im Kreativmodus hinab, steigt von einem Pferd oder Boot ab und steht von einem Stuhl auf. Am Steuer eines [[guide:vehicles|Fahrzeugs]] oder Schiffs geht es hinab, und **Steuer verlassen** (F) steigt aus. Beim Gleiten mit den [[StormWings]] bei voller Ladung **sprintet** es geradeaus in Blickrichtung.
- **Rutschen / Rollen** (Z): Mit den [[KneePads]] kurz bei der Landung nach einem schmerzhaften Sturz gedrückt, **rollst** du vorwärts: Der Sturz tut halb so weh, und du läufst schneller als im Sprint weiter. Mit den [[SlideGreaves]] im Sprint gedrückt, **rutschst** du tief und behältst etwa eine Sekunde dein Tempo, bergab länger, bis du loslässt, schleichst oder auf Schritttempo bremst; anders als Schleichen kann dich Rutschen über eine Kante tragen. Spring aus dem Rutschen für einen **Weitsprung**, ein Zehntel schneller. Am Boden mit einer Nahkampfwaffe in der Hand, wenn kein Rutschen startet, **weichst du aus**: ein schneller Schritt zur Seite, siehe [[guide:combat|Kampf]].
- **Accessoire benutzen** (V) nutzt, was du im aktiven Accessoireplatz des Inventars trägst — neben der Schnellleiste mit seiner Taste angezeigt: etwa einen Enterhaken oder eine Rune. In der Hand tun Haken, Rune oder Eispickel nichts; die rechte Taste legt sie in ihren Platz, wenn er frei ist.
- **Kettenhaken**: Trägst du einen [[ChainGrapple]] im aktiven Platz, wirft „Accessoire benutzen“ seinen Haken in Blickrichtung; er greift am ersten festen Block im Umkreis von 18 Blöcken (oder, wenn dein Blick nichts trifft, am nächsten Punkt gleich daneben), und eine Markierung zeigt dort die Entfernung. Der Haken hält von selbst, und du schwingst darunter. Halte die Taste, und die Kette zieht dich heran; lass los, und sie hält dich dort. Vorwärts, links und rechts treiben den Schwung in ihre Richtung, Rückwärts beruhigt ihn, Schleichen gibt Kette nach. Springen lässt mit einem kleinen Hüpfer los, du fliegst mit dem Schwung weiter und kannst daraus deine Schwingen öffnen. Die [[LightTether]], ihre spätere Stufe, folgt denselben Regeln und reicht 28 Blöcke weit.
- **Runen**: Trägst du eine Ätherrune im aktiven Platz, wirkt „Accessoire benutzen“ sie, und ihr Platz neben der Schnellleiste zeigt die Ruhezeit: Die [[EtherStepRune]] versetzt dich 5 Blöcke in Blickrichtung, die [[RisingColumnRune]] erhebt eine Lichtsäule, die dich hinaufträgt, die [[EtherBridgeRune]] legt Lichtplatten unter deine Füße über die Leere. Siehe [[guide:runes|die Runen]].
- **Eispickel**: Trägst du die [[IceAxe|Eispickel]] in einem passiven Accessoireplatz, halte in der Luft Springen und drück gegen eine beliebige Wand, um dich festzuhaken und zu klettern: Vorwärts klettert hoch, Rückwärts runter, Links und Rechts an der Wand entlang, Schleichen (oder keine Taste) hängt still, und Springen stößt dich ab. Klettern verbraucht Ausdauer — die Anzeige rechts über der Schnellleiste —, die nur der Boden zurückgibt; ist sie leer, rutschst du ab und lässt los. Siehe [[guide:ice-axes|die Eispickel]].
- **Wyvern**: Im Abgrund fütterst du einen Wyvern mit drei Laternenfrüchten, dann gehört er dir; Rechtsklick besteigt ihn. Vorwärts fliegt ihn in Blickrichtung hoch oder runter, Springen schlägt seine Flügel, Schleichen fliegt hinab und steigt am Boden ab. Siehe [[guide:wyverns|die Wyvern]].
- **Seilrutsche**: Ein [[ZiplineCable]], an einem [[ZiplinePost]] und dann an einem zweiten Pfosten bis zu 48 Blöcke entfernt in Sichtweite seiner Spitze benutzt, spannt ein Kabel zwischen ihnen. Unter einem Kabel hängt dich die rechte Taste daran: Du gleitest durch dein Gewicht, bergab schneller, bergauf langsamer, bis du anhältst und zurückgleitest; ein waagerechtes Kabel hält dich still. Vorwärts und Rückwärts ziehen dich von Hand in Blickrichtung entlang. Springen oder Schleichen lässt mit deinem Schwung los — direkt in einen Gleitflug oder Enterhaken. An den Pfosten hältst du an, und bricht ein Pfosten, lässt du los.
- **Sprungpilz**: Lande auf dem roten Hut eines riesigen Dschungelpilzes, einem [[BounceMushroomCap]], und er wirft dich etwa 14 Blöcke hoch — umso höher, je höher du gefallen bist — und behält dein Quertempo; der Sturz tut nie weh. Auch ein Sprung auf dem Hut und ein Gleitflug prallen ab. Halte bei der Landung Schleichen, um darauf stehen zu bleiben.
- **Windflüsse**: Hoch am Himmel, auf Höhe der Wolken, ziehen lange Windröhren über die Welt, sichtbar als rasende Schlieren. Gleite hinein, und sie tragen dich mit etwa 18 Blöcken pro Sekunde dahin, halten dein Gewicht und ziehen dich zur Mitte; drinnen hörst du ihr Brausen. Sie liegen in jeder Welt desselben Seeds gleich, und auf den Karten des offiziellen Netzwerks gibt es keine.
- **Schwung**: Geschwindigkeit aus einem Gleitflug, Portal, Treffer, Abrollen oder Schwung bleibt in der Luft und bei der Landung erhalten. Der Boden bremst sie in etwa einer Sekunde auf Sprinttempo ab, schneller, wenn du dagegenläufst; bei Gehtempo rutscht nichts.
- Server und die Spiele des offiziellen Netzwerks können Bewegungen abschalten: siehe */gamerule* in den [[guide:commands|Befehlen]].
- **Fliegen umschalten** (F) funktioniert nur im [[guide:game-modes|Kreativmodus]]; zweimal schnell auf Springen schaltet es ebenso um wie in Minecraft. Die Leertaste springt und fliegt hoch: Beide Aktionen teilen sich absichtlich dieselbe Taste.
- **Hände tauschen** (X) tauscht deine Haupthand mit der Nebenhand links: Halte dort beim Bergbau eine Fackel und setz sie mit Rechtsklick, während du die Spitzhacke hältst. Im offenen Inventar tauscht X über einem Platz diesen mit der Nebenhand.
- **Gegenstand fallen lassen** (Q) wirft ein Stück des gehaltenen Stapels weg; mit Strg den ganzen Stapel.
- **Kameraansicht** (F5) wechselt von der Ego-Perspektive in die dritte Person hinter dir, dann vor dir und zurück in die Ego-Perspektive.
- **Zoom** (C) zoomt heran, solange du die Taste hältst.
- **Chat** (T) nimmt nach einem / auch Befehle entgegen. Beim Tippen übernimmt Tab den angezeigten Vorschlag, und Pfeil hoch und runter wählen einen anderen. Siehe [[guide:commands|Befehle]].
- **Pause** (Esc) öffnet das Spielmenü: Einstellungen, Fortschritt und Erfolge, Speichern und Verlassen.

## Schnellleiste

Die Schnellleiste ist die Reihe aus 9 Plätzen am unteren Bildschirmrand. Was im gewählten Platz liegt, benutzt du. Die Zifferntasten 1 bis 9 wählen einen Platz, und das Mausrad blättert durch sie. Beim Wechseln erscheint kurz der Name des Gegenstands über der Schnellleiste. Die Zifferntasten sind fest belegt und lassen sich nicht ändern.

Dein Inventar hat insgesamt 36 Plätze: die 9 der Schnellleiste und 27 weitere darüber.

## Im Inventar

| Geste | Was sie tut |
|---|---|
| Linksklick | Einen ganzen Stapel aufnehmen oder ablegen. |
| Rechtsklick | Einen halben Stapel (aufgerundet) aufnehmen oder ein Stück des gehaltenen Stapels ablegen. |
| Gehaltenen Stapel über Plätze ziehen | Mit der linken Taste gleichmäßig verteilen; mit der rechten je ein Stück in jeden Platz legen. |
| Doppelklick | Alle Stapel dieses Gegenstands auf dem Zeiger sammeln. Mit Shift alle verschieben. |
| Shift + Klick | Den Stapel in den anderen Teil des Inventars oder in den passenden Rüstungsplatz verschieben. Auf einem Herstellungsergebnis so viel wie möglich herstellen. |
| 1-9 über einem Platz | Mit diesem Schnellleistenplatz tauschen. Über einem Herstellungsergebnis direkt in diesen Platz herstellen. |
| Q über einem Platz | Ein Stück wegwerfen; Strg + Q den ganzen Stapel. |
| Außerhalb des Fensters mit Stapel klicken | Mit der linken Taste den ganzen Stapel wegwerfen; mit der rechten ein Stück. |

**Inventar-Kniffe**, standardmäßig an, fügen zwei Gesten hinzu: Shift + Ziehen verschiebt jeden überstrichenen Stapel, und das Mausrad über einem Stapel bewegt seine Gegenstände einzeln. Du kannst sie im Tab Steuerung ausschalten.

Die Gegenstandsliste neben dem Inventar hat eigene Tasten über einem Gegenstand: R zeigt seine Rezepte, U seine Verwendungen, A merkt ihn, und Strg + Klick füllt das Herstellungsraster mit seinem Rezept. In einem schmalen Fenster wird die Liste zu einer Schublade, die B öffnet und schließt.

## Die Gegenstandsliste

| Taste | Was sie tut |
|---|---|
| / oder Strg + F bei offenem Inventar | Gegenstände suchen. Pfeil runter springt zum ersten Treffer, Enter führt ihn aus (Shift + Enter wie Shift + Klick), Esc leert oder verlässt die Suche. |
| R, U über einem beliebigen Platz | Seine Rezepte, seine Verwendungen. Im Überlebensmodus zeigt Linksklick in der Liste die Rezepte, Rechtsklick die Verwendungen. Esc geht zurück. |
| A über einem beliebigen Platz | Gegenstand merken oder aus der Merkliste entfernen. |
| + Raster füllen | Füllt das Herstellungsraster mit dem gezeigten Rezept (Shift: so oft wie möglich) oder legt den Geist eines Rezepts an, für das Zutaten fehlen. |
| B | Öffnet oder schließt die Schublade der Liste in einem kleinen Fenster. |

Im Kreativmodus nimmt Linksklick auf einen Gegenstand einen Stapel, Rechtsklick ein weiteres Stück, Shift + Klick legt einen Stapel ins Inventar, und Linksklick auf die Liste oder den Müll vernichtet den gehaltenen Stapel.

## Ohne Maus im Inventar

Die Pfeiltasten wechseln zwischen den Plätzen, Enter nimmt oder legt einen Stapel, Leertaste nimmt die Hälfte oder legt ein Stück ab, und Shift + Enter verschiebt den Stapel zwischen Rucksack und Schnellleiste.

## Chat, Journal und Karte

| Taste | Was sie tut |
|---|---|
| T | Öffnet den Chat. / öffnet ihn direkt mit dem Schrägstrich. |
| Enter, Esc | Senden, schließen. |
| Pfeil hoch, Pfeil runter im Chat | Gesendete Nachrichten wieder aufrufen. |
| Bild auf, Bild ab, Mausrad | Im Chat scrollen. |
| F1 | Öffnet oder schließt das Journal: Fortschritt, Codex, Karte und Weltregeln. |
| M | Öffnet oder schließt die Weltkarte, einen Tab des Journals. = und - oder das Mausrad zoomen; Ziehen verschiebt sie; Leertaste zentriert sie auf dich. |

Die Minikarte blendest du unter Einstellungen > Oberfläche ein oder aus.

## Auf einem Touchscreen

Die Touch-Steuerung erscheint bei der ersten Berührung und verschwindet beim ersten Tasten- oder Mausdruck. Einstellungen > Steuerung zeigt dann ihre Optionen statt der Tasten.

| Aktion | Finger |
|---|---|
| Gehen | Linker Daumen irgendwo links: Je weiter geschoben, desto schneller. |
| Sprinten | Über den Ring hinaus schieben; zurückziehen zum Gehen. |
| Block hochsteigen | Dagegenlaufen (Einstellungen > Steuerung > Blöcke hochsteigen) oder Springen. |
| Schauen | Rechts ziehen, oder von Abbauen, Benutzen und Springen aus, während sie gehalten sind. |
| Abbauen, schlagen | Abbauen halten (Schlagen mit einer Waffe) oder einen Finger ruhig auf die Welt halten. |
| Benutzen, setzen, reden | Benutzen (zeigt an, was es tut) oder auf die Welt tippen. |
| Platz wählen | Darauf tippen. |
| Ein Stück / Stapel fallen lassen | Auf Fallen lassen unter Mehr tippen oder halten. |
| Zoom | Zwei Finger rechts auseinanderziehen oder Zoom unter Mehr. |
| Karte öffnen | Auf die Minikarte tippen. |
| Stapel in Truhe, Rucksack oder Schnellleiste verschieben | Bewegen, dann auf den Stapel tippen. |
| Halber Stapel | Einen Finger darauf halten. |

Standardmäßig wird mit dem Fadenkreuz gezielt: Jedes Tippen wirkt auf die Bildschirmmitte. Mit Finger baut oder setzt ein Tippen den Block unter dem Finger — mit Werkzeug, Block oder leerer Hand; Waffen behalten das Fadenkreuz, ebenso alle in Spielen gegen andere Spieler.

## Eine Taste ändern

Öffne **Einstellungen** im Hauptmenü oder im Spielmenü (Esc) und geh zum Tab **Steuerung**. Die Aktionen sind in vier Gruppen geordnet — Bewegung, Oberfläche, Ansicht und Debug — jede mit einer **Primär-** und **Sekundärtaste**.

1. Klick ein Tastenfeld an oder wähle es aus und drück Enter oder Leertaste. Es zeigt „Drück eine Taste...“.
2. Drück die neue Taste. Esc bricht ab. Auch Shift, Strg und Alt lassen sich belegen.
3. Um ein Feld zu leeren, mach einen Rechtsklick darauf oder drück Entf oder Rücktaste.

Änderungen werden sofort gespeichert. Eine Taste für zwei Aktionen ist erlaubt, aber beide Zeilen zeigen sie rot mit einer Warnung an — ebenso eine Taste, die zugleich einen Schnellleistenplatz wählt. Das Suchfeld oben (Strg + F) findet Aktionen nach Name, Gruppe oder Taste. **Auf Standard zurücksetzen** neben Zurück stellt nach Bestätigung alle Standardtasten wieder her.

Im selben Tab liegen der Regler **Mausempfindlichkeit** und der Schalter **Inventar-Kniffe**. Maustasten lassen sich nicht umbelegen.

## Siehe auch

- [[guide:first-day|Dein erster Tag]]
- [[guide:combat|Kampf]]: Schläge, Aufladung, kritische Treffer und Schilde.
- [[guide:commands|Befehle]]

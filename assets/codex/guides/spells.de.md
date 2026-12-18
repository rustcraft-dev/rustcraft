module: rustcraft:magic
# Zauberei

Ein [[WizardStaff|Zauberstab]] wirkt Zauber aus acht Glyphen. Eine hält er immer bereit, und die rechte Taste wirkt sie; kurz gehalten wird der Zauber groß. Das Zauberrad wählt, welche Glyphe bereitsteht. Jeder Zauber verbraucht Äther.

## Stab und Äther

{{recipe WizardStaff}}

- Äther erscheint in türkisen Rauten über den Herzen. Du hast 100; mit dem [[EmberSceptre|Glutzepter]] 150.
- Er kehrt von selbst zurück — 9 pro Sekunde —, sobald du nach dem letzten Zauber 1,2 Sekunden geruht hast.
- Die linke Taste wirkt einen Funken für 3 Äther und wiederholt ihn, solange du sie hältst.
- Das Zepter entsteht aus einem Stab, einer [[MotherEmber|Mutterglut]] und Goldbarren.

{{recipe EmberSceptre}}

## Zaubern

- Die bereite Glyphe erscheint unter dem Fadenkreuz. Ein Stab startet mit Feuerpfeil.
- Drück die rechte Taste: Der Stab wirkt die bereite Glyphe dorthin, wohin das Fadenkreuz zeigt. Die Sicht folgt dabei weiter der Maus.
- Halte für einen großen Zauber gedrückt: Ein Kreis am Boden zeigt die Einschlagstelle, und nach 0,75 Sekunden ist die Ladung voll und golden. Lässt du prompt in diesem goldenen Fenster los, wird der Zauber etwas stärker.
- Ein Linksklick beim Aufladen bricht den Zauber ab.

## Das Zauberrad

Die Taste ist standardmäßig R; ändere sie in den Einstellungen unter Steuerung bei „Zauberrad“.

- **R halten**: Das Rad der acht Glyphen öffnet sich um das Fadenkreuz. Die Sicht bleibt still, während es offen ist, du bewegst dich aber weiter. Schieb die Maus aus der Mitte zu einer Glyphe oder dreh das Mausrad (es überspringt unbekannte Glyphen) und lass R los: Diese Glyphe steht bereit. In der Mitte losgelassen ändert sich nichts; ein Rechtsklick schließt das Rad ohne Änderung.
- Die Plakette in der Radmitte beschreibt die gewählte Glyphe: Name, Ätherkosten und ihren großen Zauber (in Gold) samt dessen Äther — rot, wenn dir Äther fehlt. Die bereite Glyphe hat goldene Ecken, und jene, zu der kurzes Tippen wechselt, trägt ein kleines Quadrat darunter.
- **R tippen**: wechselt zurück zur vorigen bereiten Glyphe, um zwischen zwei Zaubern abzuwechseln. Unter dem Fadenkreuz erscheint die bereite Glyphe in einer kleinen Kachel neben der Wechselglyphe; beim Aufladen füllt sich ein Rahmen um die Kachel und leuchtet golden, sobald der Zauber groß ist.
- **R und 1 bis 8**: Während R gehalten ist, wählt eine Ziffer sofort ihre Glyphe.
- Das Rad zu öffnen wirkt nie einen Zauber und bricht ein laufendes Aufladen ab.
- Eine noch unbekannte Glyphe trägt ein Schloss im Rad: Sie wird abgelehnt, und das Spiel meldet es.

## Die acht Glyphen

| Glyphe | Rad (Taste) | Zauber | Großer Zauber | Äther | Wie du sie lernst |
|---|---|---|---|---|---|
| Aufwind | Oben (1) | Eine Aufwindsäule für 3,2 Sekunden, 8 Blöcke hoch, unter deinen Füßen bei nahem Ziel, sonst am Zielpunkt; Kreaturen darin steigen mit | Großer Aufwind: 18 Blöcke, 5,2 Sekunden | 10 / 28 | [[LiftTablet]], vom [[mob:Dunecaller]] |
| Feuerpfeil | Oben rechts (2) | Feuerpfeil: ein Bolzen, der platzt, Blöcke zerbricht und Feuer legt | Meteor: vom Himmel gerufen, schlägt 3,4 Sekunden später in einem riesigen Magmakrater ein | 14 / 48 | Jeder Stab kennt sie |
| Bö | Rechts (3) | Ein Windkegel, der Kreaturen und Spieler wegschleudert | Orkan: weiter und stärker, reißt Laub und Pflanzen weg | 8 / 26 | Jeder Stab kennt sie |
| Blüte | Unten rechts (4) | Ein Samen, der Boden begrünt, Blumen und Setzlinge wachsen lässt, Feuer löscht, Schnee schmilzt und Spieler ringsum heilt | Große Blüte: lässt Bäume wachsen und heilt stärker | 12 / 40 | [[BloomTablet]], vom [[mob:Thornwarden]] |
| Sturm | Unten (5) | Ein Blitzschlag, wohin du zielst | Unwetter: sechs Blitze ringsum, dann der größte in der Mitte | 18 / 58 | [[StormTablet]], vom [[mob:IronCastellan]], oder den Stab bei Gewitter 4 Sekunden erhoben halten (Rechtsklick; Linksklick bricht das Aufladen ab, hält ihn aber oben) |
| Raureif | Unten links (6) | Eine Eislanze: Am Einschlag friert Wasser, Lava und Feuer werden zu Obsidian, Frostdornen wachsen und Kreaturen frieren fest | Tiefer Raureif: eine breite Welle | 14 / 40 | [[FrostTablet]], von der [[mob:Tidecaller]] |
| Schattenschritt | Links (7) | Teleportiert dich zum anvisierten Punkt, bis zu 18 Blöcke | Schattenwelle: 34 Blöcke und eine Druckwelle, die Kreaturen am Ziel wegschleudert | 10 / 24 | [[BlinkTablet]], vom [[mob:HollowKing]] |
| Bollwerk | Oben links (8) | Errichtet quer zum Ziel eine Mauer aus beschworenem Stein mit Runenkrone, wirft jeden hoch, der dort steht; hält 25 Sekunden | Großes Bollwerk: 13 Säulen, 6 hoch, 40 Sekunden | 14 / 38 | [[WallTablet]], vom [[mob:ObsidianSentinel]] |

Ätherkosten stehen als normal / groß.

## Tafeln

Eine Tafel wird von einem Wächter hinterlassen. Mach einen Rechtsklick mit ihr in der Hand, um ihre Glyphe dauerhaft zu lernen: Die Tafel wird verbraucht, die Glyphe bleibt dir, und ihr Platz leuchtet im Rad auf.

## Rituale

Acht [[RuneStone|Runensteine]] (2 aus drei [[Cobblestone|Bruchstein]] und einem [[CrystalShard|Kristallsplitter]]) bilden einen Kreis: einer an jeder Ecke und in der Mitte jeder Seite eines 9 Blöcke breiten Quadrats, auf Höhe deiner Füße oder einen Block darüber oder darunter. Stell dich mit dem Stab in der Hand in seine Mitte: Das Zauberrad leuchtet golden und zeigt an jeder Glyphe ihr Ritual. Vier Glyphen wirken für 80 Äther ihr Ritual statt ihres Zaubers.

| Glyphe | Ritual |
|---|---|
| Sturm | Ein Gewitter zieht über die Welt |
| Blüte | Die Morgenröte bricht an und der Himmel klärt sich |
| Aufwind | Ein Leuchtfeuer aus Äther steigt aus dem Kreis, 72 Blöcke hoch, anderthalb Minuten lang: Tritt hinein, und es trägt dich hinauf |
| Schattenschritt | Du wirst nach Hause gebracht: zu deinem Bett oder zum Spawn |

Die übrigen Glyphen wirken wie überall ihren Zauber.

## Gut zu wissen

- Im Kreativmodus ist jede Glyphe bekannt und Äther kostenlos.
- Zauber verletzen Spieler nur dort, wo Kampf erlaubt ist.
- Eine eingefrorene Kreatur kann sich nicht bewegen; eine brennende nimmt Schaden, bis sie Wasser erreicht.
- Andere sehen die Glyphe vor dir aufleuchten, wenn du zauberst, und hören den Zauber.
- Beschworener Stein, Runenkrone, Raureifeis und Frostdornen entstehen durch Zauber und sind nicht erhältlich.

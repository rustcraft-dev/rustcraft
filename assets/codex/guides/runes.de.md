module: rustcraft:magic
# Runen

Ätherrunen sind Steintafeln mit einer leuchtenden eingravierten Glyphe. Trag eine im aktiven Accessoireplatz des Inventars und drück die Accessoire-Taste (V), um ihren Wegzauber zu wirken: einen Schritt durch die Luft, eine Lichtsäule, die dich hinaufträgt, oder eine Lichtbrücke über die Leere. In der Hand tut eine Rune nichts: Die rechte Taste legt sie in den aktiven Platz, wenn er frei ist. Eine Rune ist ein Accessoire: Sie nutzt sich nie ab und ruht einen Moment, bevor sie erneut gewirkt werden kann, was ihr Platz neben der Schnellleiste anzeigt.

## Äthersplitter

Jede Rune und die [[LightTether]] werden aus [[EtherShard|Äthersplittern]] hergestellt: Vier [[CrystalShard|Kristallsplitter]] um eine [[Feather]] ergeben zwei. Kristallsplitter stammen von [[Glowcrystal]] in den Kristallhöhlen.

{{recipe EtherShard}}

## Die drei Runen

| Rune | Was sie tut | Ruhezeit |
|---|---|---|
| [[EtherStepRune]] | Versetzt dich augenblicklich 5 Blöcke in Blickrichtung | 1,2 s |
| [[RisingColumnRune]] | Erhebt 6 Sekunden lang eine Lichtsäule zu deinen Füßen | 10 s |
| [[EtherBridgeRune]] | Legt 5 Sekunden lang Lichtplatten unter deine Füße über die Leere | 8 s |

### Rune des Ätherschritts

{{recipe EtherStepRune}}

- Du springst 5 Blöcke in Blickrichtung — auch nach oben oder unten — und behältst dein bisheriges Tempo: Ein Schritt aus dem Fallen fällt weiter, ein Schritt aus dem Lauf läuft weiter.
- Sie hält vor einer Wand an und geht nie durch ein Portal. Direkt vor einer Wand wird sie nicht gewirkt und ruht nicht.
- Halte die Taste, und sie wirkt einmal: Drück sie erneut für den nächsten Schritt.
- Ein Schritt nach unten zählt zur Fallhöhe hinzu; ein Schritt nach oben nimmt nichts davon weg.

### Rune der aufsteigenden Säule

{{recipe RisingColumnRune}}

- Die Säule steht dort, wo du sie wirkst, 2 Blöcke ringsum und 20 hoch, 6 Sekunden lang und verblasst nach oben hin.
- Darin zu gehen hebt dich mit etwa 6 Blöcken pro Sekunde. Schleich, um langsam zu sinken. Ein Sturz darin tut nie weh.
- Gleitest du hinein, hebt sie dich wie ein Aufwind und gibt deinen Schwingen ihre Flügelschläge zurück.
- Jeder kann auf deiner Säule aufsteigen, nicht nur du.

### Rune der Ätherbrücke

{{recipe EtherBridgeRune}}

- 5 Sekunden lang entsteht überall, wo du über die Leere gehst, eine Lichtplatte unter deinen Füßen auf der Höhe, von der aus du die Brücke gewirkt hast: Lauf über eine Schlucht, und sie trägt dich.
- Jede Platte verblasst 3 Sekunden, nachdem du sie verlassen hast. Bleibst du darauf stehen, bleibt sie.
- Ein Sprung landet wieder auf der Brücke; eine Platte entsteht nie in einem Block, nur in der Luft.
- Platten lassen sich weder abbauen noch aufnehmen, und kein Spielstand speichert sie.

## Die Lichtfessel

{{recipe LightTether}}

Der [[ChainGrapple|Kettenhaken]], aus Licht neu gemacht. Sie wird im aktiven Platz getragen, genauso geworfen und mit der Accessoire-Taste benutzt (siehe [[guide:controls|die Steuerung]]), nach denselben Regeln, aber ihr Strahl greift bis zu **28 Blöcke** weit statt 18 bei der Kette. Sie zieht genauso schnell heran wie die Kette.

## Gut zu wissen

- Säule und Brücke richten sich nach dem Oben der Welt: Unter der Anziehung eines [[GravityCrystal|Schwerkraftkristalls]] werden sie nicht gewirkt und ruhen nicht. Der Ätherschritt wirkt unabhängig von der Anziehung.
- Beim Fliegen im Kreativmodus wird keine Rune gewirkt.
- Server und die Spiele des offiziellen Netzwerks können die Runen abschalten: die Regel *blinking* von */gamerule* in den [[guide:commands|Befehlen]]. Eine bereits gewirkte Säule oder Brücke läuft noch aus.

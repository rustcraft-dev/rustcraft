module: space
# Leben im All

Oben in [[guide:space|der Voûte und der Leere]] gibt es keine Atemluft. Mit einem Raumanzug, einer eigenen Rakete und einem abgedichteten Raum kann ein Überlebensspieler aufsteigen, auf dem Pâle landen und dort bleiben. Nichts davon verändert die Welt unterhalb von y 1 000.

## Die Luft

Die Luft wird dünner, je weiter dein Gewicht schwindet. Etwas über y 1 000 ist sie zum Atmen zu dünn: Deine Luftleiste läuft ab wie unter Wasser, und danach erstickst du. Genauso ist es in der Leere und auf dem Pâle, der keine eigene Luft hat. Sinkst du wieder unter die dünne Luft hinab, atmest du wieder. Im Kreativmodus geht dir nie die Luft aus.

## Der Raumanzug

Trägst du alle vier Teile — den [[SpaceHelmet|Raumhelm]], den [[SpaceSuit|Raumanzug]], die [[SpaceTrousers|Raumhose]] und die [[SpaceBoots|Raumstiefel]] —, trägt der Anzug eine Flasche mit fünf Minuten Luft. Sie werden aus Kupfer, Eisen, Glas, Wolle und Leder gefertigt und schützen schwächer als Eisenrüstung.

- Wo du nicht atmen kannst, atmest du aus der Flasche, und deine Luftleiste bleibt voll, solange sie reicht. Eine Anzeige über der Schnellleiste zeigt den Stand; unter einem Viertel wird sie rot, und ein Alarm ertönt einmal.
- Überall, wo Atemluft ist — am Boden, in einem gefüllten Raum oder in einem abgedichteten Cockpit —, füllt sich die Flasche in wenigen Sekunden wieder.
- Drei Teile ergeben keinen Anzug: Sie tragen keine Flasche.

## Abgedichtete Räume

Ein rundum geschlossener Raum hält Luft. Jeder ganze Block dichtet ab, ebenso Glas, Glasscheiben und geschlossene Türen oder Falltüren; eine Stufe, Treppe, Fackel oder Leiter lässt ein Loch. Ein Raum fasst bis zu 4 096 Luftzellen.

- Der [[AirGenerator|Luftgenerator]] verbrennt [[Ice|Eis]] und Schnee wie ein Ofen Kohle und füllt den Raum, in dem er steht: einen großen Raum in unter zwei Minuten, wobei ein Eisblock zwanzig Sekunden brennt. Sein Bildschirm zeigt, wie viele Zellen der Raum hat und wie voll er ist, oder dass er nicht abgedichtet ist.
- Der [[AirRegenerator|Luftregenerator]] füllt seinen Raum mit [[guide:electricity|Strom]] statt Eis: Er zieht 1 kW und liefert halb so viel Luft wie ein Luftgenerator — einen großen Raum in unter vier Minuten, langsamer bei Unterversorgung. Sein Auslass zeigt beim Platzieren zu dir und atmet in den Raum davor oder in einen daneben, wenn dieses Feld zugemauert ist. Er braucht einen abgedichteten Raum: In einem vollen Raum fordert er keinen Strom an, ohne abgedichteten Raum meldet er *Nicht abgedichtet*. An Bord eines Schiffs oder einer Station füllt er die Räume des Rumpfs genauso.
- Sobald der Raum voll ist, nimm den Helm ab: Du atmest seine Luft, und die Flasche füllt sich.
- Zerstörst du eine Wand oder öffnest eine Tür zur Leere, verliert der Raum seine Luft zischend, und lose Gegenstände am Boden werden zum Loch gesogen.
- Eine Tür zwischen zwei Räumen teilt beim Öffnen ihre Luft.

## Die Luftschleuse

Bau einen kleinen Raum zwischen zwei Türen — eine zur Basis und eine zur Leere — und setz eine [[AirPump|Luftpumpe]] in seine Wand, mit der Rückseite zur Schleuse und der Vorderseite zur Basis. Solange ein Signal sie speist (Hebel, Knopf), pumpt sie die Luft der Schleuse in die Basis.

1. Schließ in der Schleuse die innere Tür und schalte die Pumpe ein, bis die Schleuse leer ist.
2. Öffne die äußere Tür: Nichts entweicht, denn es war keine Luft mehr darin. Geh hinaus oder komm herein und schließ sie.
3. Öffne die innere Tür: Die Schleuse nimmt ein wenig Luft aus der Basis auf, die der Generator wieder ausgleicht.

## Leben da oben

- **Nahrung.** Feldfrüchte, Beeren und Setzlinge wachsen nur in atembarer Luft. Ein Gewächshaus ist Ackerboden unter Glas in einem gefüllten Raum mit einer Laterne als Licht: Die Pflanzen wachsen wie am Boden.
- **Schlafen.** Ein Bett funktioniert nur in atembarer Luft.
- **Wiedereinstieg.** Benutze eine [[RespawnBeacon|Wiedereinstiegsbake]], und du kehrst beim Tod oben auf ihr zurück, zu jeder Stunde und überall. Deine Flasche ist beim Wiedereinstieg wieder voll. Zerstörst du sie, kehrst du zum Spawn zurück.

## Raketen

Eine Rakete ist ein [[guide:vehicles|Fahrzeug]], das den Boden verlässt. Oben in der Voûte trägt die Luft keine Flügel, Propeller, Ballons und Triebwerke mehr; in der Leere schieben nur noch Raketendüsen.

- Die [[RocketNozzle|Raketendüse]] schiebt von ihrer Öffnung weg, doppelt so stark wie ein Triebwerk, in Luft wie in der Leere. Sie verbrennt [[Ergol|Ergol]].
- Die [[ManeuveringThruster|Steuerdüse]] ist eine kleine Düse, ein Viertel so stark: An den Seiten eines Schiffs schiebt sie es seitwärts, hoch, runter oder zurück.
- [[ErgolTank|Ergoltanks]] speichern das Ergol: Rechtsklick mit Ergol füllt sie ein. Ergol wiegt: Eine volle Rakete ist schwerer als eine leere, und eine zu schwere hebt nicht von ihrer Rampe ab.
- Ergol wird in der [[Still|Brennblase]] destilliert, die wie ein Ofen arbeitet: Kohle, Holzkohle oder vier Kelp ergeben ein Ergol.
- Das [[VehicleCockpit|Cockpit]] ist ein Steuerstand unter Glas: Sein Pilot atmet, die Flasche des Anzugs füllt sich, und die Instrumente zeigen Steigen, das gefühlte Gewicht in g und das verbleibende Ergol.
- Das [[LandingGear|magnetische Fahrwerk]] hält das Schiff dort fest, wo es aufsetzt: Lande sanft, lass die Steuerung los, und nach einer halben Sekunde rastet es ein — am Boden, auf dem Pâle oder auf einem Felsen. Jeder Schub löst es.
- Der [[VehicleParachute|Fallschirm]] öffnet sich von selbst, wenn das Schiff schnell durch Luft fällt, und bremst es ab. In der Leere bewirkt er nichts.
- Das Tempo eines Fahrzeugs endet bei 60 Blöcken pro Sekunde in der Welt, nahe dem Boden eines Planeten und zwischen den Asteroiden, und bei 120 im freien All. Bei Höchsttempo verbrennen seine Düsen nur, was sein Gewicht hält.

Setzt du ein Teil gegen einen Boden, zeigt es nach oben, gegen eine Decke nach unten: Düsen kommen unter die Rakete, Öffnung nach unten.

## Fliegen im All

Wo die Welt kaum noch wiegt, fliegt der Steuerstand eines Schiffs mit einem [[VehicleGyroscope|Kreisel]] oder einem [[ManeuveringRing|Manövrierring]] anders. Ein Schiff, das in alle sechs Richtungen schiebt, fliegt auch in der Luft so. Die Tasten fürs Schiff stehen in den Steuerungseinstellungen.

- **Die Maus dreht das Schiff**: Du schaust, wohin seine Nase soll, und es folgt. Zwei Tasten rollen es. Halte die Taste für freie Sicht, um dich umzuschauen, ohne es zu drehen.
- **Die Bewegungstasten schieben es**: vor, zurück und seitwärts; Springen schiebt nach oben, Schleichen nach unten. Nichts bremst ein Schiff in der Leere: Es fliegt weiter, sobald du loslässt.
- **Die Dämpfer** bremsen: Wo du keinen Schub gibst, stoppen die Düsen das Schiff. Schalte sie aus, um ohne Ergol zu treiben.
- **Das Erfassen** wählt den Körper nächst deiner Bildmitte: die Erde, einen Planeten oder ein anderes Schiff. Die Dämpfer gleichen dann dessen Kurs an: Lass alles los, und du schwebst ruhig daneben. Dieselbe Taste lässt es wieder los.
- **Das Cockpit** hat drei Bildschirme: wie stark das Schiff in jede Richtung schiebt, seinen Kurs sowie Batterie, Ergol und Laderaum. Im Umkreis von 60 Blöcken um einen Verbinder oder Andockport wird der mittlere zu einem Visier: Bring den Punkt mit den genannten Tasten in die Mitte und nähere dich, bis der Verbinder koppeln kann. Beim Fliegen blendet sich die Schnellleiste aus.
- **Die Instrumente** unten rechts (von einem anderen Sitz aus oder in Außenansicht) zeigen dein Schiff und seinen Schub in jede Richtung, sein Tempo relativ zum Bezugspunkt, seine Entfernung und sein Ergol. In der Ansicht zeigt der grüne Ring wohin du fliegst, der rote woher du kommst.
- Ein Schiff bewegt sich nur in die Richtungen, in die seine Düsen schieben. Der [[ManeuveringRing|Manövrierring]] gibt alle sechs auf einmal, und der [[SlimManeuveringRing|schmale Manövrierring]] reicht für ein leichtes Schiff. Lass alles los: Es hält an und steht still.
- **Zum Landen** halte Schleichen: Nahe dem Boden sinkt das Schiff langsam und richtet sich selbst auf. Danach steigst du mit **Steuer verlassen** (F) aus dem Sitz.

## Der Sparrow

Der Sparrow ist eine erste Rakete, die in alle Richtungen fliegt. Im Kreativmodus startet */vehicle spawn sparrow* eine vollgetankte als bestes Vorbild für deinen eigenen Bau:

1. In der Mitte ein Servicesegment: seine Batterie und die Kreisel, die das Schiff gerade halten. Darunter der Fahrzeugkern.
2. Darauf die Besatzungskapsel, deren Sitz abgedichtet ist.
3. An jeder Seite ein schmaler Tank unter seinem Nasenkonus, mit zwei Fallschirmen.
4. Zwölf Düsen, Öffnung nach unten: vier unter jedem Tank und vier in der Mitte. An jedem Tank schiebt eine Düse vorwärts und eine bremst.
5. Steuerdüsen für seitwärts und abwärts.
6. Vier Landebeine, die im Flug einklappen.

Füll die Tanks, setz dich in die Kapsel, lichte den Anker und halte Springen zum Steigen. Im All erfasst du den Pâle, gibst Schub nach vorn, bremst rechtzeitig und setzt sanft auf den Beinen auf.

## Große Schiffe

- Die **Schiffsmodule** umfassen mehrere Blöcke und fügen sich nahtlos aneinander. Die großen Raketentriebwerke und der Ionenantrieb brauchen Strom zusätzlich zu oder anstelle von Ergol: Setz sie an den Rumpf eines Schiffs mit Servicesegment.
- **Stromansicht des Schiffs** (standardmäßig Komma) zeigt den Strom des nächsten Schiffs durch den Rumpf hindurch: grün erzeugt, blau speichert, orange verbraucht, rot fehlt es an Strom.
- Im Kreativmodus startet */vehicle spawn albatross* eine hohe Rakete und */vehicle spawn kestrel* ein schnelles Schiff.
- **Wo ein Modul hinpasst**, siehst du vor dem Platzieren: grün bei genug Platz, rot bei Hindernis. Es richtet sich am anvisierten Modul aus; schleich, um frei zu setzen. Mit aktivem **Spiegel des Bauens** (standardmäßig N) entsteht jedes Modul gleich mit seinem Zwilling auf der anderen Schiffsseite.
- Eine harte Landung **macht Module defekt**, bevor sie abreißen. Ein defektes Modul tut nichts und unterbricht den durchlaufenden Strom: Rechtsklick mit einem [[IronIngot|Eisenbarren]] repariert es.
- Wird Strom knapp, wird zuerst die Luft versorgt, dann die Instrumente und zuletzt die Triebwerke.
- Große Triebwerke **erhitzen** das Schiff, das Nukleartriebwerk am stärksten. Zu heiß werden sie auf ein Drittel gedrosselt, bis es abkühlt. Ein [[Radiator|Radiator]] kühlt es: Zwei lassen ein Nukleartriebwerk dauerhaft laufen.

## Stufen

Eine Rakete, die leere Teile abwirft, fliegt höher. Im Kreativmodus startet */vehicle spawn condor* eine solche.

- Der [[SolidBooster|Feststoffbooster]] braucht weder Ergol noch Strom. Gezündet brennt er vierzig Sekunden auf voller Kraft, und nur Abwerfen beendet ihn. Häng ihn mit einem [[SlimDecoupler|schmalen Entkoppler]] seitlich an den Rumpf.
- Der [[Decoupler|Entkoppler]] sitzt zwischen zwei Stufen. Ein Triebwerk darüber wartet und zündet erst, wenn die Stufe darunter abgeworfen wurde.
- **Eine Taste erledigt alles** (standardmäßig B am Steuer): Sie zündet die Booster, wirft sie danach ab und wirft schließlich die Stufe unter dir ab. Die Instrumente zählen die übrigen Stufen.

## Stationen

Die Module einer Station sind begehbare Räume mit eigener Beleuchtung. Setz eins im Freien, und es bleibt an Ort und Stelle; bau dann an seinen Enden weiter.

- Das [[Habitat|Habitat]] erzeugt seine eigene Luft mit Strom und füllt verbundene Räume. Der [[Corridor|Stationskorridor]], der [[Junction|Stationsknoten]] mit vier Seiten und die [[Dome|Glaskuppel]] schließen daran an.
- Die [[Airlock|Luftschleuse]] und der [[DockingPort|Andockport]] schließen ihre Öffnungen mit einem Luftvorhang: Du gehst hindurch, die Luft nicht, solange Strom da ist.
- **Zum Andocken** nähere dich langsam mit dem Port deines Schiffs gegenüber dem der Station und lass die Steuerung los: Innerhalb von zwei Blöcken ziehen sie sich an. Deine Batterien und Tanks füllen sich aus der Station. Jeder Schub dockt wieder ab.
- Das [[SolarArray|Solarfeld]] liefert dreimal so viel Strom wie ein Solarflügel, und der [[Truss|Gitterträger]] trägt es vom Rumpf weg.
- Im Kreativmodus startet */vehicle spawn haven* eine Station und */vehicle spawn swift* eine Fähre, die daran andockt.

## Laderäume und Verbinder

- Ein Schiff trägt, was in seinen Truhen liegt: Rechtsklick an Bord öffnet sie, auch im Flug. Der [[CargoHold|Frachtraum]] fasst 108 Stapel in zwei Buchten. Fracht wiegt ein wenig, fällt beim Zerbrechen ihrer Truhe heraus und bleibt beim Speichern der Welt an Bord.
- Der [[Connector|Verbinder]] verbindet ein Schiff mit einer Basis. Bring die Öffnungen nah einander gegenüber: Sie ziehen sich an, ihre Ringe werden gelb, und die **Verbinder-Taste** (standardmäßig H am Steuer) koppelt sie. Die Ringe leuchten grün, und kein Schub trennt sie.
- **An der Basis** legst du einen Verbinder mit der Öffnung nach oben auf den Boden und führst [[Pipe|Rohre]] von ihm zu deinen Truhen, deinen [[Accumulator|Akkumulatoren]] und zu einer Station mit Tanks. Rohre leiten alles.
- **Gekoppelt** zeigt dieselbe Taste — oder ein Rechtsklick auf einen Verbinder — beide Seiten. Klick auf einen Gegenstand, um einen Stapel hinüberzuschicken, mit Shift alles davon, oder lade und entlade alles: Zwanzig Gegenstände pro Sekunde wandern hinüber und laufen weiter, wenn du das Fenster schließt.
- **Strom und Ergol** fließen von selbst: Eine Basis füllt ihr Schiff, zwei Schiffe teilen gleichmäßig. Oder wähle gezielt Empfangen oder Geben. Ein Akkumulator füllt ein Servicesegment in einer Minute, und eine Basis mit leeren Tanks zapft die Ergol-Vorräte ihrer Truhen an.
- **Zum Ablegen** drück die Taste in diesem Fenster erneut oder wähle Loslassen.
- Im Kreativmodus startet */vehicle spawn pelican* einen Frachter mit Laderaum und Verbinder am Bauch: Lande ihn über dem Verbinder einer Basis und drück dann die Taste.

## Das Schiffsportal

Das [[ShipGantry|Schiffsportal]] baut ein ganzes Schiff nach einem Plan direkt vor sich: ein Schiff des Spiels oder einen gespeicherten Bauplan. Mach einen Rechtsklick darauf, wähle einen Plan und drück Bauen. Es nimmt die Teile von dir, solange du in der Nähe bist, sowie aus Truhen daneben und wartet auf Fehlendes. Baust du denselben Plan erneut, macht es an einem unfertigen Schiff weiter oder repariert verlorene Teile. Seine **Flugprüfung** zeigt, wie stark der Plan in jede der sechs Richtungen schiebt, fehlende in Rot; ein Klick fügt den passenden Manövrierring hinzu.

## Gut zu wissen

- Die Weltregel *vacuum* schaltet all dies ab: Luft ist überall atembar, und Betten funktionieren überall. Kreativbauer und Minispiele nutzen sie.
- Räume werden nur dort oben überwacht, wo die freie Luft nicht atembar ist: Unten am Boden hat jeder Raum Luft.

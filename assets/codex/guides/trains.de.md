# Züge

Eine eigene Eisenbahn auf geschwungenen Gleisen: Verlege die Strecke, setz eine Lokomotive und ihre Wagen darauf, entfache das Feuer und fahr los. Alle an Bord gehen umher, sitzen, schlafen und kochen, während die Landschaft vorbeizieht. Züge haben nichts mit [[Rail|Schienen]] und Loren zu tun, die weiter wie gewohnt funktionieren.

## In fünf Minuten

- Bau einen [[TrackLayer|Gleisleger]] und nimm [[Rail|Schienen]] mit.
- Klick mit dem Gleisleger in der Hand mit rechts auf den Boden am Streckenbeginn, geh weiter, klick mit rechts, wohin das Gleis führen soll, und immer weiter.
- Setz eine [[LocomotiveCrate|Lokomotive]] aufs Gleis in Fahrtrichtung und dicht dahinter einen [[CoachCrate|Personenwagen]]. Sie kuppeln von selbst.
- Mach mit Kohle in der Hand ein paar Mal einen Rechtsklick auf den [[SteamBoiler|Dampfkessel]].
- Mach einen Rechtsklick auf den [[VehicleHelm|Steuerstand]] im Führerstand, um Platz zu nehmen, und schieb den Regler vor.

## Gleise verlegen

{{recipe TrackLayer}}

- **Rechtsklick** setzt den Anfang. Jeder weitere Rechtsklick führt das Gleis in einem knickfreien Bogen weiter, wohin du zielst. Du siehst es vor dem Legen: grün, wenn es passt, rot, wenn nicht — die Zeile über der Schnellleiste nennt den Grund.
- **Linksklick** legt den Anfang wieder weg. Ein Rechtsklick nahe einem Gleisende führt von dort weiter. Ziel auf das Ende eines anderen Gleises, um anzuschließen: So schließt sich eine Schleife.
- **Schleichen und Rechtsklick** nimmt den anvisierten Abschnitt auf und gibt seine Schienen zurück. Ein Gleis unter einem Zug bleibt liegen.
- Eine Schiene reicht für zwei Blöcke Gleis. Im Kreativmodus kostet es nichts.
- Ein Abschnitt steigt höchstens um 4 %, also 4 Blöcke auf 100, und eine Kurve hat mindestens 24 Blöcke Radius. Ziel weiter voraus für eine weitere Kurve.
- Das Gelände darunter wird automatisch hergerichtet: durch einen Hügel eingeschnitten, über eine Senke aufgeschüttet, über ein Tal oder Wasser auf einer Brücke mit Pfeilern getragen. Das kostet nichts und liefert keine Blöcke. Truhen und andere Blöcke mit Inhalt bleiben stehen: Räum sie selbst weg, denn ein Zug hält davor an.

## Die Wagen

- [[LocomotiveCrate]]: ein Kessel und ein Führerstand mit Steuerstand.
- [[CoachCrate]]: Sitze entlang eines Gangs.
- [[SleepingCarCrate]]: Betten und ein Ofen.
- [[FreightCarCrate]]: Truhen.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Setz eine Kiste auf ein Gleis mit genug Platz für den ganzen Wagen. Zwei Wagen, die sich langsam treffen, kuppeln, und du gehst durch die Türen an ihren Enden von einem zum nächsten. Mach mit leerer Hand einen Rechtsklick auf eine [[Coupler|Kupplung]], um die Wagen dahinter loszulassen.

Ein Wagen besteht aus normalen Blöcken: Bau sie ab, setz andere, streich alles um. Truhen, Fässer, Öfen und Betten funktionieren an Bord während der Fahrt. Du überspringst die Nacht in einem Bett an Bord, steigst nach einem Tod aber nicht dort wieder ein: Bis dahin wäre der Zug weit weg.

### Eigene Wagen bauen

- Setz ein [[Bogie|Drehgestell]] auf ein Gleis: Schon ist es ein einen Block langer Wagen. Bau darauf und darum herum.
- Setz ein zweites Drehgestell einige Blöcke weiter in einer Linie mit dem ersten: Nun nimmt der Wagen Kurven über beide wie ein langer Wagen.
- Eine [[Coupler|Kupplung]] an jedem Ende auf Höhe der Drehgestelle lässt ihn an einen Zug kuppeln.
- Mit einem [[SteamBoiler|Dampfkessel]] und einem [[VehicleHelm|Steuerstand]] wird er eine Lokomotive.
- Bleib bei höchstens fünf Blöcken Breite, sonst streift er in Tunneln.

## Fahren

- **Vorwärts, Rückwärts**: eine Reglerstufe mehr oder weniger — vier voraus, zwei zurück.
- **Links, Rechts**: die Richtung an der nächsten Weiche.
- **Springen**: bremst, solange du es hältst.
- **Schleichen**: die Pfeife.
- **Steuer verlassen** (F): verlässt den Platz.

Jede Stufe entspricht einer Geschwindigkeit, jeweils 6 Blöcke pro Sekunde mehr als die vorige. Der Regler bleibt, wo du ihn lässt: Stell ihn ein, steh auf und geh durch den Zug. Er bremst von selbst vor dem Gleisende, vor einem Block auf dem Gleis und vor anderen Wagen. Ohne jemanden am Steuer verlangsamt er auch vor Kurven.

- **Das Feuer**: Der Kessel verbrennt alles, was ein Ofen verbrennt. Der Druck steigt in etwa zwanzig Sekunden und sinkt, wenn das Feuer ausgeht. Je stärker du ziehst, desto schneller schwindet der Brennstoff.
- **Die Last**: Ein Kessel teilt seine Kraft auf alle Wagen auf. Bei einem langen Zug oder einer Steigung nimm zwei.
- **Die Kurven**: Je enger die Kurve, desto langsamer wird sie gefahren: 24 Blöcke pro Sekunde bei Radius 48, 17 bei Radius 24. Die Zeile über der Schnellleiste warnt dich. Ein Viertel schneller als erlaubt — mit jemandem am Steuer — und der Zug entgleist.

## Entgleist

Ein entgleister Zug rutscht übers Gelände, so weit er kommt, und zerstört, was er trifft. Seine Wagen bleiben erhalten: Mach mit dem Gleisleger nahe einem Gleis einen Rechtsklick auf jeden, um ihn wieder aufzugleisen. Die Regel *derailing* schaltet Unfälle ab: */gamerule derailing false*.

## Befehle

Für Operatoren: */track lay 100 left 60 90* legt hundert Blöcke geradeaus und dann einen Viertelkreis mit Radius 60 nach links; */track lift* nimmt den nächsten Abschnitt auf; */train spawn locomotive* setzt einen fertigen Wagen aufs nächste Gleis, und */train remove* entfernt den nächsten Wagen.

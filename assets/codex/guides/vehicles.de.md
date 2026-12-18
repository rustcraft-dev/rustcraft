# Fahrzeuge

Boote, Autos, Flugzeuge und Luftschiffe baust du Block für Block, danach bewegt sie Physik: Ein Fahrzeug schwimmt auf dem verdrängten Wasser seines Rumpfs, rollt auf seinen Rädern, fliegt auf seinen Flügeln. Jeder Block darf hinein; ein paar besondere Teile bringen es in Bewegung.

## Ein Fahrzeug bauen

1. Setz einen [[VehicleCore|Fahrzeugkern]], wo du anfangen willst: Er verlässt das Weltraster und wird zu einem verankerten Fahrzeug aus einem Block, damit es beim Bauen nicht fällt.
2. Setz Blöcke an ihn und an die Blöcke darauf: Sie gehören zum Fahrzeug, nicht zur Welt. Bau sie wie gewohnt ab.
3. Setz einen Steuerstand, wo der Fahrer sitzt: Er zeigt in Fahrtrichtung des Fahrzeugs.
4. Benutze den Kern (rechte Taste) mit leerer Hand oder einem Werkzeug, um den Anker zu lichten: Das Fahrzeug fällt, schwimmt oder rollt. Benutze ihn erneut, um den Anker an Ort und Stelle zu werfen. Du hörst die Kette, und eine Zeile über der Schnellleiste nennt den Zustand. Mit einem Block in der Hand setzt die rechte Taste ihn an den Kern wie an jeden anderen Block.

Jedes Teil wird hergestellt: Die Gegenstandsliste zeigt wie. Im Kreativmodus startet */vehicle spawn* fertige Modelle vor dir: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* oder *airship*. */vehicle save <Name>* speichert das nächste Fahrzeug als Bauplan, den */vehicle spawn <Name>* wieder startet.

## Die Teile

| Teil | Was es tut |
|---|---|
| Steuerstand | Der Sitz des Fahrers; seine Blickrichtung ist die Fahrtrichtung |
| Motor | Liefert Kraft für Propeller und Räder; mehr Motoren, mehr Kraft. Verbrennt Brennstoff |
| Propeller | Schiebt in seine Blickrichtung, in Luft und viermal so stark im Wasser; braucht einen Motor |
| Rad | Rollt am Boden, Achse in Blickrichtung; Räder vor der Mitte lenken. Setz sie an die Ecken der untersten Schicht: Sie heben den Rumpf leicht vom Boden |
| Flügel | Eine flache Platte, die trägt und stabilisiert, wenn Luft oder Wasser sie anströmt |
| Ruderklappe | Ein vom Fahrer bewegter Flügel: Höhen-, Quer- oder Seitenruder je nach Einbauort |
| Ballon | Hebt in die Luft und hält die Höhe des Fahrzeugs |
| Triebwerk | Schiebt kräftig in Blickrichtung, ohne Motor; verbrennt Brennstoff doppelt so schnell |
| Kreisel | Hält das Fahrzeug aufrecht und dreht es um seine Hochachse |

Hältst du ein Teil in der Hand, zeigt das nächste Fahrzeug, wie es sich bewegen wird: seinen Schwerpunkt (Gold), sein Vorne (Weiß), die Schubrichtung jedes Propellers (Grün) und Triebwerks (Orange), den Auftrieb jedes Flügels (Blau) sowie jedes Rad.

## Brennstoff

Motoren und Triebwerke verbrennen, was ein Ofen verbrennt: [[Coal|Kohle]], [[Charcoal|Holzkohle]], Bretter, Stöcke, einen Lavaeimer. Benutze Brennstoff an einem Motor oder Triebwerk (rechte Taste), um ihn in den Tank des Fahrzeugs zu füllen, der zwanzig Kohlen fasst; schleich, um stattdessen einen Block dagegenzusetzen. Bei Vollgas verbrennt ein Motor eine Kohle in 80 Sekunden wie ein Ofen; im Leerlauf oder vor Anker verbrennt ein Fahrzeug nichts. Ohne Brennstoff stoppen Motoren und Triebwerke; Ballons, Flügel und Kreisel brauchen keinen. Ein per */vehicle spawn* gestartetes Fahrzeug kommt mit vollem Tank, und im Kreativmodus gesteuert verbrennt es nichts.

## Schwimmen

Jeder Block wiegt so viel wie sein Material: Bretter schwimmen, Stein und Eisen sinken. Auch die vom Rumpf eingeschlossene Luft zählt: Ein rundum umwandeter, nur oben offener Laderaum trägt einen schweren Rumpf, bis ein Loch im Boden oder in den Wänden Wasser einlässt.

## Boote

Ein Boot lässt sich aus Rumpfmodulen bauen, jedes ein ganzes Stück Rumpf von 3, 5 oder 7 Blöcken Breite: ein Bug, beliebig viele Segmente, ein Heck. Setz das erste seitlich an eine [[AnchorWinch|Ankerwinde]] — den Kern des Boots (mit leerer Hand benutzt wirft oder lichtet sie den Anker wie ein Fahrzeugkern) — und jedes weitere an das vorige. Aufs Deck kommen ein [[HelmSeat|Steuersitz]], ein [[ShipWheel|Steuerrad]] oder ein [[Wheelhouse|Ruderhaus]] (alle als Steuerstand nach vorn ausgerichtet), ein [[Cabin|Deckshaus]] und [[Lifeboat|Rettungsboote]].

- Ein [[OutboardMotor|Außenbordmotor]] am Spiegel vereint Motor und Propeller: Er verbrennt Brennstoff und schwenkt beim Lenken mit.
- [[ShipScrew|Schraube und Ruder]] unter dem Heck schieben stärker als ein Propeller, brauchen aber Motoren; das Ruder dreht das Boot nur in Fahrt. Ein [[ShipFunnel|Schornstein]] entspricht drei Motoren.
- [[SailMast|Mast und Großsegel]] brauchen keinen Brennstoff: Vorwärts setzt das Segel, und der Seewind treibt das Boot — am besten bei Wind von der Seite, etwas schwächer vorm Wind und gar nicht gerade dagegen. Der Wind dreht sich über einige Tage langsam rundum.
- [[Foresail|Bugspriet und Vorsegel]] am Bug — Fock und Stagsegel — lassen jedes Segel an Bord höher am Wind ziehen: Ein Boot damit läuft höher, bevor es in den Wind schießt, und segelt hoch am Wind besser.
- Bei Regen frischt der Wind auf und bläst bei Gewitter am stärksten. Die Segel binden ein Reff und dann ein zweites ein, wenn er auffrischt: Sie stehen tiefer und ziehen weniger, sodass ein Boot im Sturm ähnlich stark segelt wie bei guter Brise und aufrecht bleibt.
- Am Steuer eines Segelboots zeigt die Windrose in der Ecke, woher der Wind relativ zum Bug kommt, wie stark er weht, den Kurs zum Wind (Vorm Wind, Raumer Wind, Halber Wind, Am Wind, Hoch am Wind, Im Wind), wie gut die Segel dort ziehen und wie viele Reffs eingebunden sind. Der Wimpel am Masttopp weht im Wind, und der Wind zieht Streifen übers Wasser — umso mehr, je stärker er bläst.

Ein Farbstoff auf Rumpf, Ruderhaus, Deckshaus, Schornstein oder Rettungsboot streicht das Modul, ein Farbstoff pro Modul: Blautöne ergeben Marineblau, Weiß und Hellgrau Weiß, Rot, Orange, Rosa und Magenta Rot, Grün und Hellgrün Grün, Schwarz und Grau Schwarz, und Braun oder Gelb stellt lackiertes Holz wieder her. Rümpfe färben ihre Bordwände mit abgesetztem Wasserpass; Aufbauten ihre Wände mit passender Zierleiste. Unterwasserschiff, Decks und Messing bleiben unverändert.

Unter Deck kann ein Boot Räume haben. Die 5 und 7 Blöcke breiten Rümpfe haben hohle Stücke: [[HollowHull|Laderaumsegmente]], ein [[HullBulkhead|Schott]] für jedes Ende eines Laderaums und einen [[HullCompanion|Niedergang]], dessen offene Luke samt Leiter hinab- und hinaufführt. Der Laderaum ist 2 Blöcke hoch: Geh darin, bau darin, richte Kojen, Truhen oder einen Maschinenraum ein. Seine eingeschlossene Luft trägt das Boot so hoch wie ein voller Rumpf, und der beschwerte Kiel hält es aufrecht. Durch die Luke dringt kein Wasser ein, aber ein Loch unter der Wasserlinie flutet den Laderaum.

Draußen auf offener See läuft Dünung unter den Booten: Sie heben, stampfen und rollen mit ihr — ein kleines Boot stärker als ein großes Schiff, und bei Regen und Sturm noch mehr; Teiche und enge Buchten bleiben ruhig. Ein Boot in Fahrt wirft Gischt am Bug auf und zieht ein schäumendes Kielwasser hinter sich her. Du hörst Wasser an den Rumpf schlagen und einen Holzrumpf beim Rollen knarren.

Große Schiffe entstehen aus den 9 Blöcke breiten Rümpfen: ein [[GreatBow|großer Bug]], [[GreatHull|große Rumpfsegmente]] und ein [[GreatStern|großes Heck]], und unter Deck [[GreatHollowHull|große Laderaumsegmente]], ein [[GreatBulkhead|großes Schott]] und ein [[GreatCompanion|großer Niedergang]] mit 3 Blöcken Laderaumhöhe. Auf ihren Decks:

- Ein [[PassengerDeck|Passagierdeck]], sieben Blöcke breit und fünf lang, stapelt sich auf das Dach des darunterliegenden: Zwei oder drei ergeben die Decks eines Linienschiffs. Eine [[ShipBridge|Brücke]] obenauf ist der Steuerstand, ihre Nocken reichen bis an die Schiffsseiten.
- Ein [[DeckCrane|Deckskran]]: Mit leerer Hand benutzt hebt er den Inhalt des nächsten Behälters an Land (einer Truhe auf dem Kai innerhalb von 10 Blöcken waagerecht und 9 nach unten) in den nächsten Behälter an Bord, so viel passt; schleichend benutzt hebt er Fracht zurück an Land. Sein Ausleger schwenkt aus, der Haken fährt herab und trägt die Last hinüber; er arbeitet ein paar Sekunden.
- Eine [[SternRamp|Heckrampe]] steht am Spiegel wie ein Tor. Benutze sie, um sie abzusenken: Ihr Ende legt sich auf den Kai oder das Ufer dahinter oder hängt über dem Wasser. Fahr ein Auto hinauf, halt an Deck an, und das Auto fährt mit dem Schiff mit, wohin es auch segelt, bis du es wieder herunterfährst. Benutze die Rampe erneut zum Hochklappen, sofern nichts im Weg steht.

`ferry` und `liner` sind so gebaut: `/vehicle spawn ferry`, `/vehicle spawn liner`.

## Unter dem Meer

Ein U-Boot besteht aus Druckkörpern, 5 breit und 5 tief: ein [[PressureBow|U-Boot-Bug]], [[PressureHull|Druckkörper]]-Segmente, ein [[PressureStern|U-Boot-Heck mit Schraube]] am Ende und dazwischen [[BallastTank|Ballasttanks]]. Jedes Segment bietet einen Raum von 3 Breite und 2 Höhe über einem Boden aus Batterien; aneinandergereihte Segmente teilen ihn, und ein Tank, der Bug oder das Heck schließt ihn ab. [[PortholeHull|Bullaugen]] lassen dich ins Meer schauen, ein [[ConningTower|Turm]] trägt Aufbau und Luke, und ein [[HelmSeat|Steuersitz]] am Boden des Raums ist der Steuerstand. Seine Ankerwinde als Kern sitzt auf dem Deck.

- **Tauchen.** Am Steuer flutet Schleichen die Ballasttanks: Das Boot wird schwerer und sinkt. Springen bläst sie aus, und es steigt. Lässt du unter der Oberfläche beides los, hält es seine Tiefe: Seine Tanks nehmen auf oder geben ab, was nötig ist, und seine Tiefenruder halten dich auf der losgelassenen Höhe. An der Oberfläche bleiben die Tanks unverändert.
- **Die Luke.** Benutze den Turm, um seine Luke hinter dem Aufbau über der Leiter in den Raum zu öffnen oder zu schließen. Unter Wasser öffnet sie sich nicht, und solange sie offen ist, fluten die Tanks nicht: Schließ sie vor dem Tauchen.
- **Atmen.** Die Luft im geschlossenen Raum bleibt erhalten: Die Besatzung atmet in jeder Tiefe und blickt durch die Bullaugen ins Meer.
- **Die Schraube.** Der Elektromotor am Heck entspricht drei Motoren und verbrennt den Treibstoff des Boots; das Ruder steuert.
- **Die Anzeige.** Am Steuer zeigt die Zeile über der Schnellleiste die Tauchtiefe und den Füllstand der Tanks.
- Ein [[Searchlight|Suchscheinwerfer]] an Deck wirft in Fahrt einen starken Strahl nach vorn — unter Wasser zu jeder Stunde und darüber bei Nacht. Benutze ihn zum Ein- oder Ausschalten.

Eine [[DivingBell|Taucherglocke]] hängt an einem Davit am Spiegel eines Boots. Benutze sie, um die Glocke an ihrem Seil bis einen Block über den Grund abzusenken — höchstens 24 Blöcke tief —, und erneut zum Hochziehen. Die Glocke behält ihre Luft in jeder Tiefe: Schwimm hinein zum Atmen oder klettere an ihrem Seil hinab.

`submarine` und `tender` (mit Taucherglocke) sind so gebaut: `/vehicle spawn submarine`, `/vehicle spawn tender`. Auf der Testwelt schwimmen sie über einem Becken, das tief genug zum Tauchen ist.

## Der Hafen

Ein Hafen besteht aus [[QuayStone|Kaistein]], am Wasser eingefasst mit [[QuayEdge|Kaikante]] und mit [[Bollard|Pollern]] darauf zum Festmachen.

- **Festmachen.** Benutze eine [[MooringLine|Festmacherleine]] an einem Boot, wo du sie belegen willst, dann an einem Poller oder einer [[MooringBuoy|Festmachertonne]] innerhalb von 24 Blöcken: Ein Seil verbindet beide. Es hängt locker, solange das Boot ruhig liegt, und hält es straff gegen Wind, Dünung und eigene Motoren. Benutze sie erneut am Boot oder mit leerer Hand am Poller, um loszumachen und sie wieder mitzunehmen. Ein Boot nimmt bis zu acht Leinen. Baust du Poller oder Boje ab, lösen sich die Leinen und fallen dort hin.
- **Tonnen** setzt du ins Wasser: Ihr Schwimmer tanzt in der Dünung darüber.
- Eine [[LighthouseLantern|Leuchtturmlaterne]] leuchtet ständig und streift nachts mit ihrem Strahl übers Meer.
- Eine [[Slipway|Slipanlage]] ist eine gefettete Holzbahn: Ein Boot darauf gleitet entlang ihrer Verlegerichtung von dir weg ins Wasser.
- Ein [[ShipGantry|Schiffsportal]] am Kopf einer Slipanlage — neben ihrem ersten Block oder einen Block darüber — baut ausschließlich Boote auf der Bahn aus deinen Teilen und den Truhen daneben (im Kreativmodus kostenlos) und lässt sie dann ins Wasser gleiten.

Die Fahrzeug-Testwelt hat einen Hafen an ihrem Becken: einen Kai mit festgemachten Booten, eine Boje, einen Leuchtturm an der Spitze und eine Slipanlage mit Portal.

## Gewerbe zur See

Das Meer bietet auch Arbeit:

- Ein [[TrawlWinch|Schleppnetzgalgen]] am Heck, nach vorn gerichtet: Benutze ihn mit leerer Hand zum Aussetzen des Netzes und erneut zum Einholen. Schleppt das Netz achteraus und macht das Boot auf offener See Fahrt über mindestens 6 Blöcken Wasser, wandern Meeresfische (Kabeljau, Makrele) in Truhen und Laderäume an Bord — umso mehr, je schneller es schleppt und je tiefer das Wasser ist. Im Stand, in Teichen, Flüssen oder über Untiefen fängt es nichts. Der `trawler` trägt einen.
- Ein [[CrabPot|Krabbenkorb]] auf Wasser benutzt sinkt auf den Grund, und eine Boje markiert ihn. Unter mindestens 3 Blöcken Wasser füllt er sich langsam mit Krabben und Hummern; benutze die Boje zum Einholen, der Korb bleibt neu beködert unten. Meeresfische, Krabben und Hummer lassen sich im Ofen garen.
- Ein [[TradePost|Hafenkontor]] ist eine Truhe, die Lieferaufträge vergibt: Jeden Tag füllt es sich mit [[CargoCrate|Frachtkisten]] für andere Kontore mindestens 256 Blöcke entfernt, für alle dieselben. Leg sie in das Zielkontor (der Tooltip der Kiste nennt es): Es zahlt in Münzen, umso mehr, je weiter der Weg. Eine Route braucht zwei von Spielern gesetzte Kontore.
- Ein [[Lifeboat|Rettungsboot]] mit leerer Hand benutzt wird neben seinem Schiff zu Wasser gelassen und wird zu einer eigenen Barkasse mit Außenborder und Sitz: Fahr damit an Land oder zu einem anderen Schiff, bring es längsseits zurück und benutze die leeren Klampen, um es wieder an Bord zu hieven.

## Steuern

Setz dich mit der rechten Taste ans Steuer und verlass es mit **Steuer verlassen** (F).

| Taste | Am Steuer |
|---|---|
| Vorwärts, Rückwärts | Gas voraus oder zurück (langsamer) |
| Nach links, Nach rechts | Lenken |
| Springen | Steigen: mit Ballons aufsteigen, mit Flügeln hochziehen; bei einem Auto ohne Steigmittel die Bremse |
| Schleichen / runterfliegen | Sinken, tauchen |

Während der Fahrt nennt eine Zeile über der Schnellleiste Tempo, Höhe und Restbrennstoff. In der dritten Person folgt die Kamera dem ganzen Fahrzeug.

Ein Auto, dessen Räder es nicht tragen — etwa zwei auf einer Seite oder eins an jedem Ende —, liegt auf seinem Rumpf: Der Rumpf schleift am Boden, und das Auto bewegt sich kaum. Die Zeile über der Schnellleiste meldet es; setz Räder an alle vier Ecken.

Ein waagerechter Flügel erzeugt Auftrieb wie leicht angestellt: Ein flach gebautes Flugzeug hebt ab, sobald es schnell genug ist. Zieh hoch, um früher zu steigen.

## An Bord

Auf einem fahrenden Deck gehst du wie am Boden: Du bewegst dich mit, es dreht sich unter dir, und deine Sicht dreht mit. Trittst du über die Seite oder neigt es sich zu stark, bist du wieder in der Welt mit seinem Tempo.

## Abstürze und Zusammenstöße

Je härter ein Fahrzeug aufprallt, desto mehr zerbricht von der Aufprallstelle nach innen:

- **Eine Landung oder ein Rempler** zerbricht nichts.
- **Ein harter Stoß** macht Module defekt: Ein [[IronIngot|Eisenbarren]] repariert jedes.
- **Ein schwerer Aufprall** reißt Teile ab, weiche zuerst: Glas und Wolle vor Holz, Holz vor Eisen. Sie bleiben dort liegen: Bau sie auseinander wie jedes Fahrzeug, samt Truheninhalt.
- **Bei vollem Tempo** zerbersten Module in [[HullPlate|Rumpfplatten]], von denen vier wieder zu einem Eisenbarren schmelzen, und ein Tank mit Ergol explodiert.

Auch wer an Bord ist, nimmt Schaden und überlebt den schwersten Absturz nicht. Landebeine fangen einen Teil des Stoßes ab. Zwei zusammenstoßende Fahrzeuge teilen sich den Aufprall, und das leichtere leidet mehr. Am Steuer eines Schiffs warnt ein Alarm rechtzeitig zum Bremsen. Ein entzweigebrochenes Fahrzeug fährt als zwei Fahrzeuge mit demselben Tempo weiter.

Ein Fahrzeug schiebt jeden im Weg beiseite; schneller als 6 Blöcke pro Sekunde verletzt es ihn auch — umso härter, je schneller es ist.

## Gut zu wissen

- Ein Fahrzeug hält an, wo die Welt um es herum nicht geladen ist, und wartet.
- Ein Fahrzeug in der Welt wird samt seinem Standort mit ihr gespeichert.

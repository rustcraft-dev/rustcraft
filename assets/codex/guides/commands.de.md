# Befehle

Befehle tippst du im Chat: Drück **T** oder **/**, um den Chat direkt mit dem Schrägstrich zu öffnen. Während du tippst, schlägt der Chat Befehlsnamen, Argumente und Gegenstandsnamen vor: Übernimm einen Vorschlag mit **Tab** und wechsle mit **Pfeil hoch** und **Pfeil runter** dazwischen. Eine erkennbar falsche Zeile zeigt schon an, was der Server antworten würde.

## Wer sie benutzen darf

- **Im Einzelspieler** kannst du jeden Befehl ausführen.
- **Auf einem Server** stehen */list*, */report*, */orders* und die Befehle des offiziellen Servers (*/party*, */profile*, */workshop*) allen offen. Jeder andere Befehl, auch von Mods, ist für **Operatoren**; andere erhalten „Du musst Operator sein, um /… zu benutzen“. Siehe [[guide:multiplayer|Mehrspieler]], um Operator zu werden.
- Die Antwort eines Befehls sieht nur, wer ihn eingegeben hat.

## Alle Befehle

- */time set <dawn|day|noon|dusk|night|midnight|Stunden>*: springt vorwärts zum nächsten Mal, wenn die Uhr diese Zeit zeigt; */time add <Stunden>* lässt Stunden vergehen.
- */give <Gegenstand> <Anzahl> [Spieler]*: gibt dir oder dem genannten Spieler Gegenstände.
- */gamemode <survival|creative|adventure|spectator>*: ändert deinen eigenen Spielmodus.
- */spectator*: schaltet dich in den Zuschauermodus oder zurück in deinen vorigen Modus.
- */gamerule <Regel> [true|false]*: schaltet eine Weltregel ein oder aus oder zeigt sie an.
- */weather <clear|rain|thunder> [Sekunden]*: stellt das Wetter um.
- */difficulty <peaceful|easy|normal|hard>*: stellt die Schwierigkeit der Welt ein.
- */locate <Ort>*: findet das nächste Biom, Dorf, den nächsten Dungeon, ein Schiffswrack, Wunder des Meeres oder Höhlenbiom.
- */tp <x> <y> <z>*: bringt dich zu diesen Koordinaten; */tp <Spieler>* bringt dich zu einem Spieler.
- */giant <titan|wyrm|behemoth> [Größe]*: ruft einen Riesen vor dir herbei; */giant kill* fällt den nächsten. Siehe [[guide:giants|die Riesen]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <Block> [fill] [shape] [cells]*: füllt den Quader zwischen zwei Ecken mit einem Block oder *air*; */undo* und */redo* machen deine letzte Bearbeitung rückgängig und wiederholen sie. Siehe [[guide:architect|der Architekt-Modus]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: ändern Blöcke ohne deine Hände (siehe Bauen, unten).
- */summon <Mob> [Anzahl] [x] [y] [z] [baby|tame|still]*: ruft Kreaturen herbei; */kill <all|hostiles|animals|items|Mob|ID> [Radius] [tame]* entfernt sie (siehe Kreaturen, unten).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: wirken auf dich oder auf einen Spieler (siehe Spieler, unten).
- */explode*, */lightning*, */sound*, */title*: für Effekte und Inszenierungen (siehe unten).
- */find <Block> [Radius]*: nennt den nächsten Block einer Art bis zu 128 Blöcke weit; */seed* zeigt den Seed der Welt.
- */agent <on|off>*: erlaubt im Einzelspieler einem Programm auf deinem Computer — einem KI-Agenten wie Claude Code —, während du spielst als du in deiner Welt zu handeln: zu sehen, wo du bist, Blöcke zu lesen, zu bauen, Befehle auszuführen und im Chat zu schreiben. Jeder seiner Bauten ist eine Bearbeitung, die */undo* rückgängig macht. Standardmäßig aus; */agent off* oder das Verlassen der Welt schaltet es wieder aus.
- */claude <Nachricht>*: spricht in einer eigenen Welt mit Claude, das mit dir baut, an deiner Seite spielt oder deine Steuerung übernimmt, wenn du darum bittest; */claude* allein öffnet seine Threads. Es braucht Claude Code auf deinem Computer. Siehe [[guide:claude|Claude]].
- */list*: nennt die Spieler online. Für alle offen.
- */report <Spieler> <Grund>*: meldet einen Spieler den Moderatoren des offiziellen Servers. Für alle offen.
- */bug [was schiefging]*: bewahrt auf, was der Computer über einen Fehler weiß, den du gerade gesehen hast, für alle, die ihn suchen werden: den Film der letzten Minute und auf der Seite des Servers (im Einzelspieler dein eigener) das ganze Spiel seit dem Öffnen, das Schritt für Schritt noch einmal ablaufen kann. Es landet in *bug-reports/* im Spielordner und wird nirgendwohin gesendet. Für alle offen.
- */op <Spieler>*, */deop <Spieler>*: macht einen Spieler zum Operator oder entzieht die Rechte.
- */kick <Spieler> [Grund]*: wirft einen Spieler vom Server.
- */ban <Spieler> [Grund]*, */pardon <Spieler>*: bannt einen Spieler oder hebt den Bann auf.
- */track lay <Layout>*, */track lift [all]*, */track list*: verlegt ein Bahngleis, nimmt es auf oder listet Gleise; */train spawn <Wagen>*, */train remove*, */train list*: setzt einen Wagen aufs nächste Gleis, entfernt ihn oder listet Züge. Siehe [[guide:trains|die Züge]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <Spieler>*: verwaltet die Whitelist.
- */transfer <Spieler> <host:port>*: schickt einen Spieler auf einen anderen Server.
- */vehicle <spawn|save|anchor|remove|list> [Name]*: setzt ein Fahrzeug aus einem Bauplan vor dich, speichert das nächste als Bauplan, wirft oder lichtet den Anker, entfernt oder listet sie. Siehe [[guide:vehicles|die Fahrzeuge]].
- */station list*, */station tp <Station>*, */station found <Name> <low|polar|fixed>*, */station unlink <Station>*: listet die Orbitalstationen, bringt dich zu einer, gründet eine oder lässt ihren Faden los. Siehe [[guide:orbital-stations|die Orbitalstationen]].
- */disaster <tornado|eruption|tsunami> [Stärke] [Entfernung] [Sekunden]*, */disaster stop*, */disaster list*: löst eine Katastrophe aus, beendet sie oder zeigt, was gerade wütet. Siehe [[guide:disasters|die Katastrophen]].
- */orders*, */orders take <Nummer>*, */orders drop <Nummer>*: die Aufträge der nächsten Dorf-Auftragstafel. Für alle offen. Siehe [[guide:trading|Handel]].
- */reload*: liest die Inhaltsdateien neu ein: Blöcke, Gegenstände, Rezepte, Kreaturen.
- */packs*: die Pakete des Spiels, welche in der Welt aktiv sind, ihre Versionen und der Zustand ihrer Mods; */modules*: die offiziellen Module der Welt (an/aus) und ihr Erlebnis.
- */savemap <Name> <x1> <y1> <z1> <x2> <y2> <z2>*: speichert den Quader zwischen zwei Ecken als gespeicherte Karte in *saved_maps/* im Spielordner, damit ein Paket sie mitliefern kann.
- */party*, */profile*, */workshop*: auf dem offiziellen Server (siehe unten).

Wörter in *<spitzen Klammern>* sind Pflicht; *[Grund]* darf wegbleiben. *a|b* bedeutet eins der Wörter.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

Die Anzahl ist Pflicht und muss eine ganze Zahl über 0 sein. Die Gegenstände gehen an dich, wer den Befehl eingibt, oder an den danach genannten Spieler: */give oak_log 64 Alice*. Was nicht ins Inventar passt, fällt dir vor die Füße, bis zu weiteren 36 Stapeln; alles darüber hinaus geht verloren, und die Antwort nennt die Zahl.

### Gegenstandsnamen

Der Name eines Gegenstands ist sein englischer Name in Kleinbuchstaben mit Unterstrichen statt Leerzeichen: [[OakLog]] ist *oak_log*, [[IronIngot]] ist *iron_ingot*. Groß- und Kleinschreibung spielt keine Rolle, und *OakLog* funktioniert ebenso. Der Chat schlägt Namen beim Tippen vor.

Einige Gegenstände haben einen Befehlsnamen, der vom angezeigten Namen abweicht:

{{table commands.renamed | Gegenstand | Befehlsname}}

Alle Gegenstände stehen auf der [[page:items|Gegenstandsseite]].

## /time

*/time set day* (oder *noon*) springt zum nächsten Mittag, */time set night* (oder *midnight*) zur nächsten Mitternacht, *dawn* und *dusk* zu 6 und 18 Uhr; eine Zahl gibt die Tagesstunde an: */time set 7.5*. */time add 3* lässt drei Stunden vergehen. Die Stunde gilt für deinen Standort: Auf einer runden Welt hat jeder Ort seine eigene Zeit (siehe [[guide:weather|Tag, Nacht und Wetter]]). Die Uhr läuft nie rückwärts, und auf einem Server ändert sich die Zeit für alle.

## /weather

*/weather clear*, */weather rain* oder */weather thunder* startet dieses Wetter für die Dauer, die es von selbst anhalten würde, oder für die angegebene Sekundenzahl (*/weather rain 600*); danach geht der Zyklus normal weiter. Es gilt für die ganze Welt.

## /gamemode

*/gamemode creative*, */gamemode survival* oder */gamemode adventure* ändert nur deinen eigenen Spielmodus. Groß- und Kleinschreibung ist egal. Verlässt du den Kreativmodus im Flug, landest du. */spectator* schaltet in den Zuschauermodus, in dem du unsichtbar durch Blöcke fliegst und nichts berührst; noch einmal eingegeben, kehrst du in deinen vorigen Modus zurück. Siehe [[guide:game-modes|Spielmodi]].

## /gamerule

*/gamerule hunger false* schaltet eine Weltregel aus, *true* wieder ein; */gamerule hunger* zeigt ihren Stand an. Jede Regel außer *keep_inventory* ist in einer neuen Welt an, sofern im Regeln-Fenster nichts anderes gewählt wurde, und wird mit der Welt gespeichert.

- *hunger*: Nahrung sinkt. Aus bleibt sie voll.
- *natural_regen*: Leben kehrt von selbst zurück. Aus heilen nur Tränke.
- *fall_damage*: Stürze verletzen.
- *mob_spawning*: Kreaturen erscheinen von selbst. Aus bringen nur Spawn-Eier sie hervor.
- *item_drops*: Abgebautes und Besiegtes lässt Gegenstände fallen, und Tote lassen ihre fallen. Aus fällt nichts, und Tote behalten ihr Inventar.
- *keep_inventory*: standardmäßig aus. An behalten Tote ihr Inventar und ihre Erfahrung; Abgebautes und Besiegtes lässt weiter fallen: */gamerule keep_inventory true*.
- *daylight_cycle*: Der Tag schreitet voran. Aus bleibt die Tageszeit stehen.
- *weather*: Das Wetter wechselt von selbst. Aus bleibt es, wie es ist.
- *pvp*: Spieler dürfen einander verletzen.
- *combat*: Wie Spieler mit ihren Waffen kämpfen: *crossed* (Gekreuzte Klingen, Standard) oder *classic*: */gamerule combat classic*. Klassisch behält die alten Regeln: überhastete Schläge, Sprung-Krits, ein unverwundbarer Moment nach jedem Treffer und eine Axt, die Schilde niederschlägt.
- *derailing*: Ein zu schnell in eine Kurve gefahrener Zug verlässt seine [[guide:trains|Schienen]] und zerstört, was ihm im Weg steht. Aus hält er die Spur.

Eine Regel pro Bewegungsfamilie, die die Spiele des offiziellen Netzwerks jeweils für sich setzen (kein Hochziehen auf einer Parkour-Strecke, nichts, was einen aus der Arena geworfenen Spieler rettet):

- *sliding*: Rutschen, Weitsprung daraus und Abrollen. Aus tut Rutschen / Rollen nichts, und eine harte Landung verletzt sofort.
- *mantling*: Ein bis zwei Blöcke hohe Kanten werden erklommen. Aus halten sie dich auf.
- *wall_kicking*: Springen in der Luft an einer Wand stößt dich ab.
- *gliding*: Die Schwingen öffnen sich. Aus tun sie es nicht, und ein Gleitflug faltet sie ein.
- *flapping*: Die Kräfte der Schwingen: Flügelschläge, der Sprint der [[StormWings]], das Schweben der [[VeilWings]] und die Flügelschläge eines gerittenen Wyverns. Aus gleiten Schwingen nur noch, und ein Wyvern gleitet abwärts.
- *grappling*: Der Haken eines Kettenhakens oder einer Lichtfessel greift. Aus wird er nicht geworfen, und eine ausgefahrene Kette lässt los.
- *ziplining*: Spieler hängen an Seilrutschen. Aus wird kein Kabel gegriffen, und wer fährt, lässt los.
- *bouncing*: Sprungpilze werfen dich wieder hoch. Aus fangen ihre Hüte nur den Sturz ab.
- *blinking*: Die Ätherrunen (Ätherschritt, aufsteigende Säule und Ätherbrücke). Aus wird keine Rune gewirkt; eine bereits gewirkte Säule oder Brücke läuft aus.
- *climbing*: Die [[IceAxe|Eispickel]] krallen sich in Wände. Aus tun sie es nicht, und ein Kletterer lässt los.
- *air_jumping*: Der [[GustAnklet|Böenfußreif]] erlaubt einen weiteren Sprung in der Luft. Aus bewirkt Springen in der Luft nichts.
- *rocketing*: Die [[RocketBoots|Raketenstiefel]] schieben, während Springen in der Luft gehalten wird. Aus schieben sie nichts.
- *slow_falling*: Der [[DownCape|Daunenumhang]] bremst einen Fall, solange Springen gehalten wird. Aus bremst er nichts.
- *charged_jumping*: Die [[SpringSoles|Federsohlen]] laden beim Schleichen am Boden einen Sprung auf und erhöhen das Abprallen. Aus bleibt es ein normaler Sprung.
- *slamming*: Die [[AnvilHeels|Ambossabsätze]] stampfen auf Druck von Schleichen in der Luft hinab. Aus tun sie es nicht.
- *gusting*: Der [[GustBellows|Böenbalg]] bläst auf Druck der Accessoire-Taste. Aus bläst er nichts.
- *dashing*: Die [[DashBracer|Sprintarmschiene]] sprintet auf Druck der Accessoire-Taste. Aus tut sie es nicht.
- *jetpacking*: Das [[Jetpack]] schiebt und bremst, wo du wenig wiegst. Aus schiebt es nichts.
- *magnetising*: Die [[MagneticBoots|Magnetstiefel]] halten dich an Blöcken fest, an die du treibst. Aus greifen sie nichts und lassen los.
- *auto_stepping*: Mit Touch-Steuerung steigst du ohne Springen auf einen Block hinauf. Aus musst du springen.
- *finger_aiming*: Mit Touch-Steuerung lassen sich Blöcke mit dem Finger anvisieren. Aus zielen alle mit dem Fadenkreuz.

## /difficulty

*/difficulty peaceful*, *easy*, *normal* oder *hard* stellt die Schwierigkeit der Welt ein. Friedlich entfernt jede feindliche Kreatur beim nächsten Tick. Wie die Schwierigkeit den Schaden von Feinden verändert, steht auf der [[guide:combat|Kampfseite]].

## /locate

*/locate* sucht den nächsten Ort einer Art in deiner Nähe und antwortet mit Koordinaten und Entfernung, etwa „Das nächste Dorf ist bei 412 -880, 976 Blöcke entfernt“. Eine Suche kann einen Moment dauern; die Antwort kommt, sobald sie abgeschlossen ist.

| Befehl | Findet | Koordinaten von |
|---|---|---|
| */locate biome <Biom>* | Ein Biom im Umkreis von 4096 Blöcken | Einer Säule darin (X und Z) |
| */locate village* | Ein Dorf im Umkreis von 4096 Blöcken | Seiner Mitte (X und Z) |
| */locate ruin* | Eine Ruine im Umkreis von 2048 Blöcken | Ihrer Tür (X, Y und Z) |
| */locate crypt* | Eine Krypta im Umkreis von 2048 Blöcken | Ihrer Tür (X, Y und Z) |
| */locate sanctuary* | Ein Heiligtum im Umkreis von 2048 Blöcken | Seiner Tür (X, Y und Z) |
| */locate temple* | Ein verschütteter Tempel im Umkreis von 4096 Blöcken | Seinem Eingang (X, Y und Z) |
| */locate fortress* | Eine gefallene Festung im Umkreis von 4096 Blöcken | Ihrem Eingang (X, Y und Z) |
| */locate sunken_city* | Eine versunkene Stadt im Umkreis von 4096 Blöcken | Ihrem Eingang (X, Y und Z) |
| */locate shipwreck* | Ein Schiffswrack im Umkreis von 2048 Blöcken | Seiner Truhe (X, Y und Z) |
| */locate drowned_town* | Eine überflutete Stadt im Umkreis von 4096 Blöcken | Ihrem Ort (X, Y und Z) |
| */locate ship_graveyard* | Ein Schiffsfriedhof im Umkreis von 4096 Blöcken | Seinem Ort (X, Y und Z) |
| */locate blue_hole* | Ein blaues Loch im Umkreis von 4096 Blöcken | Seinem Ort (X, Y und Z) |
| */locate barrier_reef* | Ein Barriereriff im Umkreis von 4096 Blöcken | Seinem Ort (X, Y und Z) |
| */locate sargasso_sea* | Ein Sargassomeer im Umkreis von 4096 Blöcken | Seinem Ort (X, Y und Z) |
| */locate lush_caves* | Üppige Höhlen im Umkreis von 2048 Blöcken | Einer Stelle darin (X, Y und Z) |
| */locate crystal_caves* | Kristallhöhlen im Umkreis von 2048 Blöcken | Einer Stelle darin (X, Y und Z) |
| */locate basalt_galleries* | Basaltgalerien im Umkreis von 2048 Blöcken | Einer Stelle darin (X, Y und Z) |
| */locate limestone_halls* | Kalksteinhallen im Umkreis von 2048 Blöcken | Einer Stelle darin (X, Y und Z) |
| */locate glowworm_grottoes* | Glühwürmchengrotten im Umkreis von 2048 Blöcken | Einer Stelle darin (X, Y und Z) |

- Üppige Höhlen, Kristallhöhlen und Basaltgalerien gibt es nur in tiefen Welten.
- Eine Welt ohne Dörfer oder Dungeons antwortet, dass sie keine hat.
- Die Wunder des Meeres gibt es nur in Welten mit den neuen Meeren. Siehe [[guide:seas|Meere und Inseln]].
- Siehe [[guide:structures|Bauwerke]] für das, was Dörfer und Dungeons bergen.

### Biomschlüssel

*/locate biome* erwartet den Schlüssel eines Bioms, etwa */locate biome jungle*. Ein Biom aus einer Mod wird mit seinem Namensraum geschrieben, etwa *mymod:name*; die des Grundspiels lassen sich auch als *rustcraft:jungle* schreiben.

{{table commands.biomes | Biom | Schlüssel}}

## /tp

*/tp 412 70 -880* bringt dich dorthin, deine Füße auf Höhe 70: Eine ganze X- oder Z-Koordinate ist die Mitte ihres Blocks. Eine mit *~* geschriebene Koordinate bedeutet deine Position, und *~10* oder *~-10* entsprechend viele Blöcke davon entfernt: */tp ~ ~50 ~* hebt dich um 50 Blöcke an. Wähl eine Höhe über dem Boden, sonst landest du darin; die Koordinaten von */locate* sind ein guter Startpunkt.

*/tp Alice* bringt dich dorthin, wo Alice steht — auch an eine Wand, wenn sie auf einer läuft; ein Name mit Leerzeichen kommt in Anführungszeichen: */tp "Bad Guy"*.

## Bauen

Diese Befehle ändern Blöcke wie der [[guide:architect|Architekt-Modus]], nur ohne dessen Werkzeuge: Jeder ist eine Bearbeitung, die */undo* rückgängig macht. Koordinaten dürfen mit *~* geschrieben werden wie bei */tp*.

- */fill 0 64 0 10 70 10 stone hollow*: Nach dem Block folgen optional in dieser Reihenfolge die Füllung (*solid*, *hollow*, *walls*, *outline*), die Form (*cuboid*, *cylinder*, *sphere*) und die betroffenen Felder (*all*, *empty* für leere, *blocks* für belegte).
- */setblock ~ ~ ~5 oak_door@south*: setzt einen einzelnen Block; eine Tür oder ein Bett entsteht vollständig.
- */replace 0 64 0 10 70 10 stone glass*: tauscht in einem Quader jeden Block einer Art gegen eine andere; *air* geht auf beiden Seiten.
- */copy 0 64 0 10 70 10*, dann */paste 40 64 0 90 skip_air*: kopiert einen Quader und setzt ihn mit seiner untersten Ecke dorthin, gedreht um 90, 180 oder 270 Grad, ohne leere Felder bei *skip_air*. */cut* kopiert und leert anschließend.
- */stack 0 64 0 10 70 10 east 3*: wiederholt einen Quader dreimal nach *north*, *south*, *east*, *west*, *up* oder *down*.
- */blueprint save hut 0 64 0 10 70 10* speichert einen Quader im Spielordner, */blueprint load hut* kopiert ihn bereit für */paste* in jeder Welt, und */blueprint list* listet sie.

Ein Block heißt wie in */give*, bei Bedarf mit seiner Ausrichtung nach *@*: *oak_stairs@north*. Mehrere durch Kommas getrennt ergeben eine Mischung: *stone,stone,cobblestone* ist zwei Drittel Stein.

## Kreaturen

- */summon sheep*: ein Schaf, wohin du zielst oder direkt vor dir. */summon wolf 3 ~ ~ ~10 tame*: drei gezähmte Wölfe zehn Blöcke südlich. *baby* macht sie jung, *still* lässt sie an Ort und Stelle stehen. Bis zu 64 auf einmal; Bosse erscheinen auf ihre eigene Weise, und Riesen über */giant*.
- */kill hostiles*: entfernt feindliche Kreaturen im Umkreis von 64 Blöcken oder im angegebenen Radius: */kill sheep 20*. *items* räumt weg, was am Boden liegt. Bosse, Reittiere mit Reiter und gezähmte Kreaturen bleiben, und die Antwort sagt, wie viele verschont wurden und warum. Um auch eigene gezähmte Tiere zu entfernen, nenne ihre Art und ergänze *tame*: */kill wolf 8 tame*. Die anderer Spieler bleiben immer. Die ID einer Kreatur, die Claude auslesen kann, entfernt nur genau diese eine.

## Spieler

- */effect swiftness 60 2*: Effekt, Sekunden, Stufe und optional ein Spieler, wenn er nicht für dich ist: */effect swiftness 60 2 Alice*. */effect clear* beendet alle.
- */heal*: füllt Leben und Nahrung vollständig auf.
- */clear dirt*: entfernt einen Gegenstand aus deinem Inventar, */clear all* alles außer den getragenen Accessoires.
- */enchant sharpness 3*: verzaubert den Gegenstand in deiner Hand, ohne Stufenangabe auf höchster Stufe.
- */spawnpoint*: setzt deinen Wiedereinstiegspunkt hierher, bis du in einem Bett schläfst; */spawnpoint 0 64 0* für einen anderen Ort.

## Für Effekte

- */explode ~ ~ ~20 6*: eine Explosion dieser Stärke dort — 4 entspricht einem TNT, höchstens 12. */undo* macht sie nicht ungeschehen.
- */lightning ~10 ~*: schlägt in den höchsten Block einer Säule ein.
- */sound mob/sheep/cry1*: spielt einen Klang für die Spieler um dich herum, optional mit einer Lautstärke von 0 bis 4.
- */title Die Tore öffnen sich | um Mitternacht*: zeigt einen Titel auf jedem Bildschirm und nach dem *|* eine Unterzeile.

## Auf dem offiziellen Server

Diese Befehle stehen allen offen und funktionieren nur auf dem offiziellen Server.

- */party invite Alex*: lädt Alex in deine Gruppe ein; Alex antwortet */party accept*. Wer eingeladen hat, führt an: Geht der Anführer durch ein Portal, folgt die ganze Gruppe ins selbe Spiel. */party list* zeigt die Gruppe, */party leave* verlässt sie, und der Anführer kann ein Mitglied mit */party kick* entfernen.
- */profile*: öffnet dein Profil mit Stufe, Splittern und Rekorden.
- */workshop*: öffnet die Werkstatt für Kosmetik; */workshop buy <Kosmetik>*, */workshop equip <Kosmetik>* und */workshop unequip <Art>* erledigen dasselbe aus dem Chat.

## /list

*/list* nennt alle Spieler online in alphabetischer Reihenfolge: „2 Spieler online: Alex, Steve“. Jeder kann es ausführen.

## /report

Auf dem offiziellen Server schickt */report Alex Beleidigungen im Chat* eine Meldung über Alex (der online sein muss) an die Moderatoren; der Grund ist Pflicht, bis zu 200 Zeichen. Jeder kann es ein paar Mal pro Stunde nutzen. Anderswo meldet es, dass es nur auf dem offiziellen Server verfügbar ist. Auf jedem Server nimmt der Chat höchstens 5 Nachrichten pro Spieler in 10 Sekunden an.

## Operator-Befehle

Diese verwalten, wer auf einem dedizierten Server spielen darf.

- */op Alex*, */deop Alex*: macht Alex zum Operator oder nimmt die Rechte weg.
- */kick Alex zu laut*: trennt Alex mit der Meldung „Du wurdest vom Server geworfen: zu laut“.
- */ban Alex Griefing*: trennt Alex und weist den Spieler fortan mit dem Grund ab. */pardon Alex* hebt den Bann auf.
- */whitelist on* und */whitelist off*: Eingeschaltet dürfen nur Spieler auf der Whitelist und Operatoren beitreten. */whitelist add Alex*, */whitelist remove Alex* und */whitelist list* verwalten sie.

Namen werden ohne Groß-/Kleinschreibung verglichen. Außer bei */kick* muss der Spieler nicht online sein. Namen mit Leerzeichen kommen in Anführungszeichen: */ban "Bad Guy"*. Auf einem Realm verwaltest du Mitglieder stattdessen im Realms-Tab, und nur */kick* funktioniert.

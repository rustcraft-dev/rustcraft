# Spielmodi

Eine Welt entsteht mit einem Spielmodus, einer Schwierigkeit und einem Welttyp — alles gewählt im Fenster **Neue Welt** des Einzelspieler-Bildschirms (Strg + N). Spielmodus und Schwierigkeit lassen sich später per Befehl ändern; der Welttyp nicht.

## Überleben und Kreativ

Es gibt zwei Hauptspielmodi. Überleben ist der Standard.

|  | Überleben | Kreativ |
|---|---|---|
| Schaden | Stürze, Kreaturen, Feuer, Lava, Ertrinken und Hunger verletzen dich | Nichts verletzt dich |
| Hunger und Luft | Nahrung sinkt, unter Wasser geht dir die Luft aus | Nie |
| Leben | Kehrt nur bei 18 Nahrung oder mehr zurück | Kehrt von selbst zurück, 1 Punkt alle 4 s |
| Fliegen | Nein | Ja, F oder zweimal Springen schaltet es um; Blöcke stoppen dich wie zu Fuß |
| Gegenstände | Abgebaut, hergestellt, gefunden | Aus der Gegenstandsliste neben dem Inventar genommen |
| Verzaubern und Amboss | Kosten Erfahrungsstufen | Kostenlos |
| Bögen und Armbrüste | Verbrauchen einen Pfeil oder Bolzen pro Schuss | Brauchen keine Munition |
| Effekte von Kreaturen | Gift, Langsamkeit und andere wirken | Nie; Tränke wirken weiterhin |
| Tod | Du lässt alles fallen, was du trägst | Du lässt nichts fallen |
| Erfolge | Verdient | Nicht verdient; nur die Spielzeit wird gezählt |

Im Kreativmodus liefert der Katalog der Gegenstandsliste Gegenstände: Ein Klick legt einen vollen Stapel auf den Zeiger, ein Rechtsklick ein Stück und Shift + Klick einen vollen Stapel ins Inventar. Ein auf den Katalog zurückgelegter Stapel wird vernichtet. Wechselst du im Flug von Kreativ zu Überleben, stehst du wieder auf den Füßen.

### Abenteuer

Ein dritter Modus, Abenteuer, ist Überleben, in dem du weder Blöcke abbaust noch setzt: auch keine Eimer, kein Feuer, kein Pflügen und kein Pflanzen. Türen, Hebel, Knöpfe und Stühle funktionieren weiter. Er ist der Modus der Karten des offiziellen Netzwerks.

### Zuschauer

Ein vierter Modus, Zuschauer, lässt dich unsichtbar umhersehen: Du fliegst immer und durch Blöcke hindurch, niemand sieht dich, und du berührst nichts. Du baust weder ab noch setzt oder benutzt du Blöcke, schlägst nicht und wirst nicht geschlagen und hebst nichts auf; Kreaturen ignorieren dich. **/spectator** schaltet ihn ein und erneut wieder zurück in deinen vorigen Modus.

### Modus wechseln

Tippe **/gamemode creative**, **/gamemode survival** oder **/gamemode adventure** (oder **/gamemode spectator**) im Chat (T). Das ändert nur deinen eigenen Modus. In einer Einzelspielerwelt kannst du ihn immer benutzen; auf einem Server braucht es Operatorrechte. Siehe [[guide:commands|Befehle]].

Der Modus jedes Spielers wird mit ihm gespeichert. Der für die Welt gewählte Modus ist der, in dem neue Spieler starten.

## Schwierigkeit

Die Schwierigkeit gehört zur Welt und gilt für alle darin. Sie bestimmt, wie hart feindliche Kreaturen zuschlagen und ob es überhaupt welche gibt. Normal ist der Standard.

| Schwierigkeit | Was sie bewirkt |
|---|---|
| Friedlich | Keine feindlichen Kreaturen. Bereits vorhandene werden entfernt. Die Glutmutter erwacht nie. |
| Einfach | Ein Schlag von *d* richtet die Hälfte plus 1 an (abgerundet), nie mehr als *d*. |
| Normal | Schläge richten ihren vollen Schaden an. |
| Schwer | Schläge richten die Hälfte mehr an (abgerundet). |

Was die Schläge einiger Feinde in Lebenspunkten ergeben (du hast 20):

{{table game-modes.blows | Kreatur | Einfach | Normal | Schwer}}

Feinde schlagen außerdem umso härter zu, je tiefer du gehst: siehe [[guide:depths|Die Tiefen]]. Rüstung mildert diese Schläge (siehe [[page:armour|Rüstung]]). Die Schwierigkeit ändert weder Stürze noch Feuer, Ertrinken oder Hunger.

Ändere sie mit **/difficulty peaceful**, **easy**, **normal** oder **hard**. Auf Friedlich verschwinden alle Feinde beim nächsten Tick.

## Welttypen

| Typ | Wie die Welt aussieht |
|---|---|
| Standard | Kontinente, Meere und alle Biome in üblicher Größe. |
| Große Biome | Doppelt so große Biome und entsprechend größere Kontinente. |
| Archipel | Inseln verstreut über ein weites Meer. |
| Einzelnes Biom | Überall dasselbe Biom. |

Siehe [[page:biomes|die Biome]] für jedes einzelne.

Das Fenster „Neue Welt“ bietet Standard, Große Biome und Archipel. Eine Welt mit nur einem Biom erstellt ein dedizierter Server beim Anlegen seiner Welt:

**rustcraft-server --world-type single-biome --biome desert**

Das Biom wird mit seinem Schlüssel genannt, etwa **plains**, **jungle** oder **ice_spikes**. Die Server-Optionen **--world-type**, **--game-mode** und **--difficulty** gelten nur beim Erstellen einer Welt: Eine bestehende Welt behält ihre Werte. Siehe [[guide:multiplayer|Mehrspieler]].

Das Seed-Feld im Fenster „Neue Welt“ nimmt eine Zahl von 0 bis 4294967295; bleibt es leer, ist der Seed zufällig.

## Siehe auch

- [[guide:first-day|Dein erster Tag]] im Überlebensmodus
- [[guide:health|Leben und Hunger]]
- [[guide:controls|Steuerung]]

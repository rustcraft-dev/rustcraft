# Tag, Nacht und Wetter

Ein Tag in rustcraft dauert 20 Minuten: 10 Minuten Nacht, dann 10 Minuten Tag. Ab und zu zieht der Himmel sich zu für Regen oder ein Gewitter.

## Der Tag

Der Zyklus beginnt bei Sonnenuntergang:

| Im Zyklus | Was geschieht |
|---|---|
| 0 min | Sonnenuntergang: die Nacht beginnt |
| 5 min | Mitternacht |
| 10 min | Sonnenaufgang: der Tag beginnt |
| 15 min | Mittag |
| 20 min | Wieder Sonnenuntergang |

Eine neue Welt startet 75 Sekunden nach Sonnenaufgang, dein erster Tag lässt dir also knapp 9 Minuten vor der Dunkelheit. Siehe [[guide:first-day|Dein erster Tag]].

Auf einer runden Welt hat jeder Ort seine eigene Tageszeit wie auf der echten Erde: Ist bei dir Mittag, ist auf der anderen Seite des Planeten Mitternacht, und je weiter östlich du bist, desto früher geht die Sonne auf. Die Nacht richtet sich nach der Ortszeit — für Feinde, Betten, Dorfbewohner und Maschinen. Nahe der Pole steht die Sonne den ganzen Tag tief. Aus dem All siehst du Tag- und Nachtseite des Planeten.

## Wann Feinde erscheinen

Ein Feind braucht eine dunkle Stelle zum Erscheinen:

- unter freiem Himmel nur nachts;
- unter einem Dach oder unter der Erde zu jeder Tageszeit;
- und niemals mit einer Lichtquelle ([[Torch]], Laterne, Lagerfeuer, brennender Ofen, Feuer, Lava …) innerhalb von 8 Blöcken entlang jeder Achse.

Nachts erscheinen [[mob:Stumpling|Stümpflinge]] auf Gras, und in Wäldern ist die Hälfte davon stattdessen [[mob:Bramble|Dornranken]]. Über y 110 ist die Hälfte der Nacht-Spawns [[mob:GustOwl|Böeneulen]]. [[mob:Drowner|Ertränker]] brauchen keine Dunkelheit: Sie steigen aus mindestens 3 Blöcke tiefem Wasser, nachts doppelt so oft. Im Morgengrauen versinken Stümpflinge wieder im Boden. Die anderen Feinde bleiben, bis sie besiegt sind oder du dich weit entfernst (96 Blöcke).

Von der ersten Minute einer Nacht bis zum Morgengrauen am Leben zu bleiben bringt *Noch da im Morgengrauen* — aber nicht, wenn die Nacht durchschlafen wurde.

## Schlafen

Benutze einen [[Bedroll]] zu jeder Tageszeit, um ihn als deinen Wiedereinstiegspunkt festzulegen. Nachts benutzt schläfst du zudem ein. Sobald alle Spieler online schlafen, endet die Nacht sofort und die Sonne geht auf.

{{recipe Bedroll}}

Wolle jeder Farbe ergibt einen Schlafsack dieser Farbe.

## Wetter

Eine neue Welt beginnt klar. Danach wechselt das Wetter von selbst:

| Wetter | Dauer | Danach |
|---|---|---|
| Klar | 10 bis 100 min | Regen (2 zu 3) oder Gewitter (1 zu 3) |
| Regen | 5 bis 15 min | Klar |
| Gewitter | 5 bis 15 min | Klar |

### Blitze

Bei Gewitter schlägt alle 3 bis 15 Sekunden ein Blitz 16 bis 160 Blöcke von einem Spieler entfernt ein. Er ist bis zu 1500 Blöcke weit zu sehen und zu hören. Meist ist er nur Bild und Donner: Er entzündet nichts. Doch sucht er einen Gleiter mit den [[Elytra]] unter freiem Himmel bei einem von vier Einschlägen: Der Blitz verbrennt für zwei Herzen, und überlebst du ihn, kommen deine Schwingen verwandelt als voll geladene [[StormWings]] heraus. Ein Gewitter lädt getragene Sturmschwingen in acht Sekunden voll auf.

### Regen und Schnee

{{table weather.precipitation | In {biomes} fällt Schnee statt Regen. | In {biomes} fällt nichts. | Überall sonst regnet es, und über etwa y 122, auf den hohen Gipfeln, geht der Regen in Schnee über. | und}}

Regen und Schnee unterscheiden sich nur im Aussehen. Ihre Wirkungen sind in jedem Biom gleich — auch in Wüsten —, überall wo über einem Block nur Himmel ist.

### Auf See

Die Dünung des offenen Meeres wächst mit dem Wetter: sanft bei klarem Himmel, höher bei Regen, bis zu anderthalb Blöcke bei Gewitter. Auch der Wind frischt auf, und Boote stampfen und rollen heftig, bleiben aber steuerbar. In Ufernähe ist das Wasser ruhiger. Siehe [[guide:seas|Meere und Inseln]].

### Was Regen bewirkt

Unter freiem Himmel bei Regen oder Gewitter:

- löscht er einen brennenden Spieler, sofern er nicht noch in Lava steht;
- löscht er Feuerblöcke;
- bewässert er Feldfrüchte, die doppelt so schnell wachsen wie mit Wasser im Umkreis von 4 Blöcken. Beides zusammen ist nicht noch schneller. Siehe [[guide:farming|Ackerbau]];
- tötet er [[mob:Cinderling|Aschlinge]], die dann nichts fallen lassen;
- füllt er eine [[RainCistern]]. Benutze einen [[Bucket]] an einer vollen Zisterne für einen [[WaterBucket]]: Wasser selbst dort, wo weit und breit keins ist;
- löscht er ein [[Campfire]]. Zünde es mit einer Fackel, einem [[Flint]] oder [[FlintAndSteel]] wieder an.

## Befehle

Auf einem Server brauchen sie Operatorrechte; im Einzelspieler darfst du sie immer nutzen. Siehe [[guide:commands|Befehle]].

| Befehl | Was er tut |
|---|---|
| /time set day | Stellt die Uhr vor auf den nächsten Mittag |
| /time set night | Stellt die Uhr vor auf die nächste Mitternacht |
| /weather clear | Klärt den Himmel |
| /weather rain | Startet Regen |
| /weather thunder | Startet ein Gewitter |

Die Uhr läuft immer nur vorwärts. Per Befehl gesetztes Wetter hält so lange an wie natürliches seiner Art.

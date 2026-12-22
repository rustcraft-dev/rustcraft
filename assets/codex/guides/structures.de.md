# Bauwerke

Die Welt birgt Dörfer an der Oberfläche, drei Arten von Dungeons von der Oberfläche bis hinab zur Lava, drei seltene große Bauwerke, Schiffswracks am Meeresgrund mit vergrabenen Schätzen in der Nähe und den Hort der Glutmutter. Ihre Truhen werden beim Erzeugen der Welt gefüllt.

## Wie Beute entsteht

Jede Truhe und jedes Fass hat 27 Plätze. Jede Zeile ihrer Tabelle wird einzeln ausgewürfelt: zuerst die Chance, dann eine Anzahl zwischen den beiden Zahlen. Eine Truhe kann viele Zeilen enthalten oder gar keine. Der Inhalt eines Behälters steht durch Seed und Position fest.

## Dörfer

In jedem 512×512-Block-Gebiet steht höchstens ein Dorf, mit einer Chance von 4 zu 5. Ein Dorf braucht trockenes, recht ebenes Land unter Höhe 76, klar innerhalb eines Bioms mit eigenem Dorfstil und fern von riesigen Dschungelbäumen. Es erstreckt sich höchstens 64 Blöcke von seiner Mitte.

### Stile

{{table structures.styles | Stil | Biome | Gebaut aus | Ebene | Wände aus Eichenbrettern, Eichenstammpfosten, Strohdächer; Kiesstraßen | Savanne | Wände aus Stampflehm, Akazienpfosten und -böden, Strohdächer; Kiesstraßen | Wüste | Wände aus Stampflehm, Böden aus behauenem Stein, Ziegelpfosten und -dächer; Sandstraßen | Schnee | Fichtenbretter und -stämme, Fichtendächer; Kiesstraßen}}

Dschungel, Gebirge, Eisspitzen, Meere und Flüsse haben keine Dörfer.

### Gebäude

Auf einem Platz in der Mitte steht ein Brunnen. Von 2 bis 4 seiner Seiten gehen Straßen aus, verzweigen sich bis zu 5-mal und tragen alle 9 Blöcke eine Laterne. Bis zu 14 Gebäude säumen sie:

| Gebäude | Häufigkeit | Höchstens pro Dorf |
|---|---:|---:|
| Kleines Haus | 40 | beliebig |
| Feld (Ackerboden mit Roggen) | 15 | 4 |
| Großes Haus | 14 | beliebig |
| Kornspeicher | 10 | 2 |
| Gehege | 9 | 2 |
| Schmiede | 7 | 1 |

„Häufigkeit“ ist das Gewicht jedes Gebäudes aus insgesamt 95.

### Gehege

Jedes Gehege hält 2 bis 4 Tiere, gewählt aus denen des Dorfstils:

- Ebene: [[mob:Sheep]], [[mob:Pig]], [[mob:Chicken]], [[mob:Cow]]
- Savanne: [[mob:Cow]], [[mob:Goat]], [[mob:Chicken]]
- Wüste: [[mob:Goat]], [[mob:Chicken]]
- Schnee: [[mob:Sheep]], [[mob:Rabbit]]

### Dorfbewohner

Jedes Haus — klein oder groß — hat einen Dorfbewohner. Ihre Berufe folgen der Baureihenfolge der Häuser: [[mob:Farmer]], [[mob:Smith]], [[mob:Cartographer]], [[mob:Fisher]], [[mob:Shepherd]], [[mob:Librarian]], [[mob:Healer]], [[mob:Mason]], und dann wieder von vorn, jedes Haus mit dem Arbeitsplatz seines Dorfbewohners. Am Brunnen steht eine Auftragstafel. Tagsüber gehen sie um ihr Haus herum und nachts hinein. Nichts verletzt sie, und Feinde ignorieren sie. Der Kartograf verkauft den Weg zum nächsten Dungeon. Siehe [[guide:trading|Handel]].

### Dorfbeute: Schmiede

{{table structures.forge | Gegenstand | Chance | Anzahl}}

### Dorfbeute: Kornspeicher

{{table structures.granary | Gegenstand | Chance | Anzahl}}

### Dorfbeute: Häuser und andere Gebäude

{{table structures.house | Gegenstand | Chance | Anzahl}}

## Dungeons

Jedes 256×256-Block-Gebiet kann einen Dungeon jeder Art enthalten. Je tiefer sie liegen, desto besser die Beute. Welten aus der Zeit vor Dungeons haben keine.

| Dungeon | Chance pro Gebiet | Wo | Behälter | Wachen |
|---|---:|---|---|---|
| Ruine | 50 % | Auf flachem, trockenem Land unterhalb der Berge, fern von Dörfern | 3 Truhen, 3 Fässer | 4 [[mob:Bramble]], 3 [[mob:Gnawer]] |
| Krypta | 75 % | An einer Höhlenwand, y 4 bis 50 (y 20 bis 50 in einer alten Welt) | 2 Truhen, 1 Fass | 6 [[mob:Gnawer]] |
| Heiligtum | 60 % | In einer Höhle bei der Lava, y -55 bis -47 (y 9 bis 17 in einer alten Welt) | 3 Truhen | 4 [[mob:Roller]], 2 [[mob:Cinderling]] |

- **Ruine**: eine dachlose Halle mit zerbrochenen Mauern. Eine [[Ladder]] führt hinab in einen Keller.
- **Krypta**: ein Kirchenschiff zwischen zwei Reihen Gräbern, dahinter eine Kammer.
- **Heiligtum**: eine Halle aus [[Obsidian]]-Säulen zwischen zwei Lavakanälen mit einem Altar am Ende. Es birgt außerdem einen [[GoldBlock]] und zwei [[BronzeBlock]]. Es liegt in der [[guide:depths|Stufe der Esse]], seine Wachen sind also doppelt so stark.

Das Gebiet mit dem Hort der Glutmutter enthält weder Krypta noch Heiligtum.

### Wachen

Jede Wache hat ihren eigenen Punkt im Grundriss des Dungeons. Ein Dungeon erwacht, sobald ein Spieler auf 36 Blöcke herankommt. Alle 2 Sekunden hat er dann eine Chance von 1 zu 4, eine Wache an einem seiner Punkte erscheinen zu lassen — öfter in tieferen Stufen (mal der Stufenstärke).

- Wachen brauchen anders als normale Feinde keine Dunkelheit.
- Eine Wache erscheint nie innerhalb von 8 Blöcken um einen Spieler und nie an einer sichtbaren Stelle.
- Ein Dungeon hält höchstens 5 Feinde gleichzeitig (weniger bei weniger Punkten), mal der Stufenstärke.
- Auf Friedlich erscheint nichts.

**Um die Wachen zu stoppen**, stell eine [[Torch]], eine [[Lantern]] oder ein brennendes [[Campfire]] im Umkreis von 3 Blöcken um jeden Punkt auf oder füll den Punkt mit einem beliebigen Block.

### Wächter

Neben seinen Wachen birgt jeder Dungeon in seiner Haupthalle einen eigenen Wächter: ein Kampf zwischen gewöhnlichen Feinden und der Glutmutter. Er erscheint, sobald ein Spieler auf 36 Blöcke herankommt, und seine Lebensleiste erscheint beim Kämpfen oben am Bildschirm.

| Dungeon | Wächter | Leben | Seine Kraft | Hinterlässt |
|---|---|---:|---|---|
| Ruine | [[mob:Thornwarden]] | 90 | Alle 7 Sekunden verlangsamen und vergiften seine Dornen jeden im Umkreis von 6 Blöcken stark | [[Thornblade]] |
| Krypta | [[mob:HollowKing]] | 70 | Alle 6 Sekunden tritt er hinter einem unerreichbaren Spieler aus dem Schatten; seine Berührung schwächt | [[GravediggerMattock]] |
| Heiligtum | [[mob:ObsidianSentinel]] | 120 | Alle 8 Sekunden bricht der Boden um ihn aus und wirft und verbrennt jeden binnen 5 Blöcken; aus der Ferne wirft er Glut | [[EmberCharm]] |

- Ein Wächter entfernt sich nie weiter als 20 Blöcke von seinem Erscheinungsort: Lauf weiter weg, und er kehrt zurück und heilt.
- Besiegt lässt er seinen einzigartigen Gegenstand fallen und kehrt nie in diesen Dungeon zurück, auch nicht nach einem Neuladen. Jeder Dungeon hat seinen eigenen Wächter.
- Bleibt er allein, fern von jedem Spieler, zieht er sich zurück und kehrt vollständig geheilt wieder.
- Auf Friedlich erscheint nichts.

### Ruinenbeute

{{table structures.ruin | Gegenstand | Chance | Anzahl}}

### Kryptenbeute

{{table structures.crypt | Gegenstand | Chance | Anzahl}}

### Heiligtumsbeute

{{table structures.sanctuary | Gegenstand | Chance | Anzahl}}

## Große Bauwerke

Seltener und viel größer als Dungeons sind die großen Bauwerke eine eigene Expedition wert: Etwa eins von 30 bis 50 Gebieten zu 256×256 Blöcken trägt eins jeder Art, wo das Gelände passt. Ein solches Gebiet hat keinen anderen Dungeon. Jedes besitzt Wachen, einen eigenen Wächter, Truhen und ein mit unzerstörbarem [[Wardstone]] ummauertes Gewölbe hinter einer [[VaultDoor]], die keine Hand öffnet — nur das Signal ihres Rätsels. Ein Hebel im Gewölbe öffnet die Tür von innen. Eine zuvor gespeicherte Welt enthält sie nur in noch unerzeugten Gebieten.

| Bauwerk | Wo | Wachen | Wächter |
|---|---|---|---|
| Verschütteter Tempel | In der Wüste, halb unter Sand | [[mob:Dunelurker]] | [[mob:Dunecaller]] |
| Gefallene Festung | Im Gebirge, drei Stockwerke hoch | [[mob:Gnawer]], [[mob:Roller]], [[mob:Bramble]] | [[mob:IronCastellan]] |
| Versunkene Stadt | Am Meeresgrund, mindestens 15 Blöcke tief | [[mob:Drowner]] | [[mob:Tidecaller]] |

- **Verschütteter Tempel**: Vier goldgekrönte Obelisken stehen auf einer Terrasse; eine Treppe führt einen Schacht hinab in einen Fallengang. Seine Druckplatten lösen Auswerfer in den Wänden aus, die Pfeile auf deine Beine schießen (lauf in der Mitte), und eine Grube mit Kakteen am Boden kreuzt ihn. Danach folgt die große Halle und an ihrer Rückwand die Tresortür zwischen vier Hebeln, jeder über einem Auswerfer und unter einer Glyphe. Nur ein Hebel öffnet die Tür: Der Tempel ehrt die Sonne, wie seine Obelisken und das Mosaik seiner Halle zeigen. Die anderen schießen Pfeile.
- **Gefallene Festung**: Eine verfallene Ringmauer mit vier Türmen und Torhaus um einen Hof sowie ein Bergfried: Wachhalle, Kaserne darüber und oben die Halle des Wächters mit einer Leiter in der Ecke. Das Gewölbe ragt hinten aus dieser Halle. Seine Tür öffnet sich, solange etwas auf der Platte in der Nische daneben liegt — zu niedrig zum Hineingehen: Wirf einen Gegenstand hinein.
- **Versunkene Stadt**: Überflutete Häuser um einen Platz, eine Allee zerbrochener Säulen und eine Glaskuppel, die ihre Luft behält. Der Zugang ist ein überfluteter Gang von vorn unter dem Podium, der als Becken mitten im Boden hochkommt. In der Kuppel steht die Tresortür zwischen vier Hebeln unter vier Farben; der richtige hat die Farbe des Sterns auf dem Platz. Die anderen gießen Wasser aus.

| Wächter | Leben | Seine Kraft | Hinterlässt |
|---|---:|---|---|
| [[mob:Dunecaller]] | 100 | Im Kampf steigt alle 10 Sekunden ein [[mob:Dunelurker]] neben ihm auf, solange weniger als 3 nah sind; seine Schläge verlangsamen | [[Sunreaver]] |
| [[mob:IronCastellan]] | 140 | Sein Schild pariert Schläge von vorn; alle 5 Sekunden rammt er jeden im Umkreis von 3,5 Blöcken weg und schwächt ihn stark | [[CastellanSignet]] |
| [[mob:Tidecaller]] | 110 | Alle 7 Sekunden zieht ihr Sog jeden, den sie binnen 12 Blöcken sieht, zu sich und verlangsamt ihn | [[TidePearl]] |

### Beute im verschütteten Tempel

{{table structures.temple | Gegenstand | Chance | Anzahl}}

### Beute in der gefallenen Festung

{{table structures.fortress | Gegenstand | Chance | Anzahl}}

### Beute in der versunkenen Stadt

{{table structures.sunken_city | Gegenstand | Chance | Anzahl}}

### Gewölbebeute

Die Truhen der Gewölbe sind die reichsten der Welt: Schriftrollen für seltene Verzauberungen, Diamanten und manchmal eine [[MotherEmber]].

{{table structures.vault | Gegenstand | Chance | Anzahl}}

## Schiffswracks und vergrabene Schätze

Jedes 320×320-Block-Gebiet hat eine 70-%-Chance auf ein Schiffswrack am Meeresgrund in 9 bis 40 Blöcken Tiefe. Seine Truhe unter dem Achterdeck enthält neben ihrer Beute immer eine [[TreasureMap]].

Die Karte führt zu einer Truhe, die 2 Blöcke tief im Boden vergraben ist, 24 bis 72 Blöcke vom Wrack entfernt, an einem Ufer oder in flachem Wasser in der Nähe. Solange du die Karte trägst, markiert ein rotes Kreuz namens „X“ die Stelle auf deinen Karten. Grab dort nach der Truhe.

### Schiffswrack-Truhe

{{table structures.shipwreck | Gegenstand | Chance | Anzahl}}

### Vergrabener Schatz

{{table structures.treasure | Gegenstand | Chance | Anzahl}}

## Die Wunder des Meeres

Die Meere neuer Welten bergen auch überflutete Städte, Schiffsfriedhöfe, blaue Löcher, Barriereriffe und Sargassomeere, jeweils höchstens ein paar Kilometer vom nächsten entfernt. In den überfluteten Städten und auf den Schiffsfriedhöfen gibt es Truhen. Siehe [[guide:seas|Meere und Inseln]].

## Der Hort der Glutmutter

Jede Welt mit Dungeons hat einen Hort — eine große Kaverne auf Lavahöhe um einen Lavasee, in der der Boss des Spiels schläft. Ein [[DepthsCompass]] zeigt dorthin. Siehe [[guide:ember-mother|die Glutmutter]].

## Bauwerke finden

Tippe */locate* gefolgt von einem Namen, um das nächste zu finden (siehe [[guide:commands|Befehle]]):

| Bauwerk | Befehl |
|---|---|
| Dorf | /locate village |
| Ruine | /locate ruin |
| Krypta | /locate crypt |
| Heiligtum | /locate sanctuary |
| Verschütteter Tempel | /locate temple |
| Gefallene Festung | /locate fortress |
| Versunkene Stadt | /locate sunken_city |
| Schiffswrack | /locate shipwreck |
| Überflutete Stadt | /locate drowned_town |
| Schiffsfriedhof | /locate ship_graveyard |

Ohne Befehle erkundest du einfach: Ein Dorf erscheint bei deinen Wegpunkten ab 48 Blöcken Abstand, ein Dungeon ab 8 Blöcken, der Hort ab 40. Der Kartograf verkauft außerdem den Weg zum nächsten Dungeon und nennt das nächste große Bauwerk, falls er eins im Umkreis von 2048 Blöcken kennt. */locate* sucht ein großes Bauwerk bis zu 4096 Blöcke weit.

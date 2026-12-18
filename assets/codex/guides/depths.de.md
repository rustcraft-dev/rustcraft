# Die Tiefen

Der Untergrund gliedert sich in drei Stufen, jede härter als die darüber. Je tiefer du gehst, desto stärker und zahlreicher sind die Feinde und desto besser ist ihre Beute. Wenn du eine Stufe zum ersten Mal erreichst, erscheint ihr Name auf dem Bildschirm, und du erhältst einen [[page:achievements|Erfolg]].

## Zwei Arten von Welten

Eine **neue Welt** ist tief: Ihr Stein geht unter y 0 in Düsterstein über und reicht bis zum Grundgestein bei y -64. Eine Welt, die vor Einführung des tiefen Untergrunds gespeichert wurde, bleibt **flach**, wie sie erzeugt wurde: Grundgestein bei y 0. Stufen, Lava und Erze liegen jeweils auf unterschiedlichen Höhen.

| | Neue Welt | Alte Welt |
|---|---|---|
| Grundgestein | y -64, uneben bis -60 | y 0 |
| Tiefste Höhlen | y -59 | y 6 |
| Lavaseen | jede Höhle bei y -54 und tiefer | jede Höhle bei y 10 und tiefer |
| [[Gloomrock]] | unter y 0, um -2 bis 0 mit Stein vermischt | keiner |
| Höhlenbiome | y 46 bis -56 | keine |

Höhlen ziehen sich in Stockwerken mit etwa 48 Blöcken Abstand. Unter y 48 öffnen sie sich zu Kammern, und in einer neuen Welt weiten sie sich unter y 0 zu großen Kavernen. Grundgestein lässt sich nicht abbauen. Fällst du unter y -114, verlässt du die Welt und stirbst.

## Die drei Stufen

Ein Ort zählt nur mit echtem Boden über dir als unterirdisch: Wasser, Laub und Pflanzen verdecken den Himmel nicht, sodass der Grund eines Sees zu keiner Stufe gehört.

| Stufe | Neue Welt | Alte Welt | Gegnerstärke |
|---|---|---|---:|
| Die Höhlen | unter y 50 | unter y 50 | 100 % |
| Die Tiefen | unter y 0 | unter y 20 | 150 % |
| Die Esse | unter y -40 | unter y 12 | 200 % |

### Was die Stärke verändert

Ein Feind behält die Stärke der Stufe, in der er erschienen ist. Die Stärke multipliziert (aufgerundet):

- sein Leben, den Schaden seiner Schläge und die Erfahrung, die er gibt;
- wie viele Feinde gleichzeitig um dich sein dürfen: 10, dann 15, dann 20 im Umkreis von 64 Blöcken;
- wie oft sie erscheinen: ein Versuch alle 2 Sekunden in den Höhlen, einer plus 50 % Chance auf einen zweiten in den Tiefen, zwei in der Esse;
- wie oft seine Beute beim Besiegen ausgewürfelt wird: einmal in den Höhlen, einmal plus 50 % Chance auf ein zweites Mal in den Tiefen, zweimal in der Esse;
- wie viele Wächter ein [[guide:structures|Dungeon]] enthalten darf.

Obendrein kann ein Sieg tief unten einen Bonus fallen lassen:

| Stufe | Bonus-Beute |
|---|---|
| Die Höhlen | keine |
| Die Tiefen | [[IronIngot]], 1 zu 8 |
| Die Esse | [[GoldIngot]], 1 zu 6, und [[Diamond]], 1 zu 20 |

### Die Feinde der Höhlen, Stufe für Stufe

Leben, Schaden eines Schlags auf Schwierigkeit Normal und Erfahrung:

{{table depths.hostiles | Feind | Die Höhlen | Die Tiefen | Die Esse | {health} LP · {damage} Schaden · {xp} EP}}

Unter einem Dach und unter y 50 sind die üblichen Feinde [[mob:Gnawer|Nager]] (in Rudeln von 2 bis 4) und [[mob:Roller|Roller]]. Ab den Tiefen abwärts ist 1 von 3 Spawns stattdessen ein [[mob:Cinderling]], der Glut wirft, die dich in Brand setzt.

## Höhlenbiome

In einer neuen Welt gehören die Höhlen unter y 46 zu einem von fünf Biomen oder zu keinem: Zwei liegen über y 0, drei darunter. Das nächste findest du mit */locate* und seinem Namen: *limestone_halls*, *glowworm_grottoes*, *lush_caves*, *crystal_caves* oder *basalt_galleries* (siehe [[guide:commands|Befehle]]). Die Höhlen dazwischen tragen eigene Felsspitzen.

### Kalksteinhallen

Von y 0 bis 46: Hallen aus hellem, geschichtetem Kalkstein, mit Tropfsteinen an Decken und Böden, Säulen, wo zwei aufeinandertrafen, und Becken aus klarem Wasser.

### Glühwürmchengrotten

Von y 0 bis 46: Grotten aus Schiefer, von deren Decken die blauen Fäden von Glühwürmchen über stillen Wasserbecken hängen.

### Üppige Höhlen

Feuchte Höhlen, an Böden und Decken mit [[Moss]] bedeckt, mit Wasserbecken im Boden, riesigen Leuchtpilzen, blühenden Büschen und bis zu 6 Blöcke langen [[CaveVine|Höhlenranken]] von den Decken, manche mit einer Laterne, die die Höhle erhellt. Friedliche [[mob:Mossback|Moosrücken]] grasen hier; sie entstehen mit der Höhle und lassen Moos und manchmal Leder fallen. Moos verlängert Tränke an der [[page:alchemy|Destille]], und Höhlenranken brauen Wurftrank des Gifts.

### Kristallhöhlen

Kavernen mit Wänden aus [[Geodestone]], durchzogen von Adern aus leuchtendem [[Glowcrystal]], mit baumhohen Kristallgarben und [[CrystalCluster|Kristallgruppen]] an Boden und Decke. Der Kristall einer Kaverne ist violett, azurblau oder rosa. Kristalle und Gruppen zerbrechen mit allem und geben [[CrystalShard|Kristallsplitter]]. [[mob:Shardling|Splitterlinge]] bewachen diese Höhlen: Manche sind schon beim Entdecken dort, weitere erscheinen im Dunkeln auf Geodenstein. Das Leuchten der Kristalle hindert Feinde daran, nahe bei ihnen zu erscheinen.

### Basaltgalerien

Nur unter y -18, nahe der Lava: Galerien aus [[Basalt]] in Stufen und Säulen, durchzogen von Adern aus glühendem [[Magma]], mit Lavabecken im Boden. [[mob:Slagcrawler|Schlackenkriecher]] erscheinen im Dunkeln auf Basalt und Magma; ihr Biss setzt in Brand. Auf Magma zu stehen verbrennt dich, außer du schleichst. Magma ist die Zutat für den Trank der Feuerresistenz.

## Gefahren

- **Lava** macht sofort 4 Schaden und weitere 4 jede halbe Sekunde, die du darin bleibst, bremst dich auf Schritttempo ab und lässt dich 15 s lang brennen, nachdem du herauskommst. Wasser löscht den Brand, aber nicht, solange du noch in der Lava stehst.
- **Feuer** lässt dich 4 s lang brennen, 1 Schaden pro Sekunde. Auch Glut von Aschlingen und Bisse von Schlackenkriechern setzen in Brand.
- **Wasser**: Du hast 15 s Luft und verlierst danach 2 Leben pro Sekunde.
- **Stürze** machen 1 Schaden pro Block über 3 hinaus, und Rüstung mildert sie nicht.

## Vorbereitung

- **Licht.** Jede Lichtquelle im Umkreis von 8 Blöcken entlang jeder Achse verhindert das Erscheinen von Feinden: Setz unterwegs eine [[Torch]] oder [[Lantern]], und du lässt sicheren Boden hinter dir.
- **Rüstung.** Jeder Rüstungspunkt zieht 4 % von Gegnerschlägen, Pfeilen, Feuer und Lava ab. Eine ganze Eisenrüstung zieht 60 % ab. Siehe [[page:armour|Rüstung]] und [[guide:combat|Kampf]].
- **Feuerresistenz.** Der [[FireResistancePotion]] (Neutrale Basis und Magma) verhindert 3 Minuten lang allen Feuer-, Lava- und Magmaschaden: Trink ihn vor der Esse.
- **Wasseratmung.** Der [[WaterBreathingPotion]] (Neutrale Basis und [[Kelp]]) hält deine Luft 3 Minuten lang voll.
- **Nachtsicht.** Der [[NightVisionPotion]] (Neutrale Basis und [[RawGlowfin]]) erhellt die Welt 3 Minuten lang.
- **Wasser.** Ein [[WaterBucket]] löscht Feuer. Wasser auf einer Lavaquelle verwandelt sie in Obsidian, fließende Lava in Bruchstein. Wasser tötet außerdem Aschlinge.
- **Eine Spitzhacke für den Rückweg.** Gold und Diamanten brauchen eine Eisenspitzhacke; siehe [[guide:ores|Erze]].
- **Ein Wiedereinstiegspunkt.** Benutze vor dem Abstieg einen Schlafsack, damit du beim Tod dort zurückkehrst. Siehe [[guide:health|Leben]].

Unten auf Höhe der Lava wartet die Glutmutter in ihrem Hort. Ein [[DepthsCompass]] zeigt dorthin. Siehe [[guide:ember-mother|die Glutmutter]].

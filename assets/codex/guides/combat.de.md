# Kampf

Ein Schlag richtet erst dann vollen Schaden an, wenn deine Waffe wieder aufgeladen ist. Warte zwischen den Hieben, schlag im Fallen für einen kritischen Treffer zu und lass Rüstung und Schild abfangen, was die Kreaturen austeilen. Alle Waffen stehen auf der [[page:weapons|Waffenseite]], jedes Rüstungsteil auf der [[page:armour|Rüstungsseite]].

## Nahkampf

Klick mit der linken Maustaste auf eine Kreatur in Reichweite, um sie zu treffen. Schwert, [[Spear]], Streitkolben und [[Dagger]] schlagen nur zu: Sie bauen keinen Block ab außer Betten. Der Schaden eines Schlags entsteht in vier Schritten:

1. **Der Waffenschaden**: 1 mit bloßen Händen oder einem Gegenstand, der keine Waffe ist, plus 1 pro Stufe Schärfe.
2. **Effekte**: [[effect:Strength]] fügt 3 pro Stufe hinzu, [[effect:Weakness]] zieht 2 pro Stufe ab, nie unter 1.
3. **Die Aufladung**: Ein voll aufgeladener Schlag bringt den ganzen Schaden, ein sofort geschwungener nur ein Fünftel. Dazwischen wächst er quadratisch mit der Aufladung: halb aufgeladen ergibt 40 %.
4. **Ein kritischer Treffer** multipliziert das Ergebnis mit 1,5. Jeder Schlag macht mindestens 1 Schaden.

### Waffen und Aufladung

Hältst du die Taste gedrückt, schlägt die Waffe erneut zu, sobald sie voll aufgeladen ist. Der Wechsel zu einem anderen Gegenstand setzt die Aufladung auf null zurück. Die bloße Hand lädt in 0,4 s auf.

{{table combat.melee | Waffe | Schaden | Aufladung | Schaden pro Sekunde | Abnutzung pro Schlag | Haltbarkeit | Keine | Nutzt sich nie ab}}

Schwerter machen 4, Äxte 6 und die anderen Werkzeuge 2 Schaden, plus 1 für Stein oder Bronze, 2 für Eisen und 3 für Diamant; Holz und Gold fügen nichts hinzu. Die Spitzhacke steht auch für Schaufel und Hacke, die genauso hart treffen.

### Kritische Treffer

Ein Schlag, der mindestens zu 90 % aufgeladen ist, während du **fällst** (in der Luft nach unten, weder fliegend noch schwimmend), ist kritisch: **×1,5 Schaden**. Spring und schlag auf dem Weg nach unten zu.

### Rundumschläge

Ein Schwertschlag, der mindestens zu 90 % aufgeladen ist, während du **am Boden** stehst, fegt zusätzlich: Jede andere Kreatur im Umkreis von 2 Blöcken um das Ziel und vor dir erhält ein Drittel des Schadens (mindestens 1).

### Reichweite und Rückstoß

- Du erreichst Kreaturen **3 Blöcke** von deinen Augen entfernt, oder **5 mit einem Speer**.
- Ein voller Schlag wirft die Kreatur mit 6 Blöcken pro Sekunde zurück, ein überhasteter mit halb so viel. Der Streitkolben wirft 2,2-mal so weit.
- Eine getroffene Kreatur kann 0,5 s lang nicht erneut verletzt werden, und ein getroffenes Tier flieht 5 s lang.
- Ein Schlag gegen einen anderen Spieler wird dort gewertet, wo dein Bildschirm ihn zeigte, bis zu 300 ms zurück: Dein Ping lässt dich keinen Spieler verfehlen, den du auf dem Bildschirm getroffen hast. Ob er verletzt, von einem Schild pariert oder noch vor einem Treffer geschützt ist, wird nach der aktuellen Lage gewertet; ein Spieler, der inzwischen hinter eine Wand oder außer Reichweite gekommen ist, wird nicht getroffen.
- Ein vom Server bestätigter Schlag hält das Bild kurz an — länger bei einem kritischen Treffer, einem weggeschlagenen Schild oder dem tödlichen Hieb — und sprüht Funken auf der getroffenen Seite: weiß, golden bei einem kritischen Treffer, blau bei einem abgewehrten Schlag, Holzsplitter bei einem gebrochenen Schild. Ein eingesteckter Treffer zeigt seine Richtung als rote Markierung um das Fadenkreuz. Jede Waffe zischt beim Schwingen und zieht eine Spur in deiner Teamfarbe, und jeder Treffer klingt nach der Rüstung, die er trifft.
- Die Rinde des [[mob:Stumpling|Stümpflings]] wehrt Schläge von vorne ab. Eine Axt schlägt seine Deckung für 4 Sekunden herunter, und Äxte richten bei ihm das 1,5-Fache ihres Schadens an.

### Waffenabnutzung

Jeder gelandete Schlag nutzt ein Schwert, den Streitkolben oder den [[Dagger]] um 1 ab und jedes andere Werkzeug um 2: Eine Axt oder Spitzhacke, die als Waffe dient, nutzt sich doppelt so schnell ab. Speer und Wurfaxt nutzen sich nie ab. Repariere abgenutzte Waffen am [[Anvil]] (siehe [[page:enchanting|Verzaubern und der Amboss]]).

## Gekreuzte Klingen

Die Regel */gamerule combat* legt fest, wie Spieler kämpfen: **crossed** (Standard) oder **classic**. Alles oben Beschriebene sind die klassischen Regeln; unter Gekreuzten Klingen, die jede Welt nutzt, sofern kein Operator *classic* setzt, kämpfen Waffen wie folgt.

### Rhythmus

- Es gibt keine überhasteten Schläge: Ein Klick schlägt erst zu, wenn die Waffe voll aufgeladen ist, und immer mit vollem Schaden. Ein Klick bis zu 0,15 s zu früh wird gemerkt und ausgeführt, sobald es möglich ist.
- Die Aufladeanzeige unter dem Fadenkreuz leuchtet **golden**, sobald sie voll ist, für 0,25 s: Ein Schlag in diesem Fenster verkettet sich. Der dritte verkettete Schlag ist ein **Finisher**: Er holt 0,12 s sichtbar für deinen Gegner aus, wirft doppelt so weit und nach oben, betäubt länger, und dein nächster Schlag wartet 0,2 s länger.
- Ein Schlag in der Luft nach 0,25 s Fallen oder Springen ist ein **Luftschlag**: ×1,25 Schaden. Sprung-Krits gibt es nicht mehr.

### Gehaltener Schlag

Halte die Taste 0,26 s, um den gehaltenen Schlag deiner Waffe aufzuladen; die Klinge glüht für alle golden. Lass nach 0,44 s Ladezeit los — insgesamt 0,7 s gehalten — und er schlägt zu, sobald die Waffe aufgeladen ist (siehe Arsenal unten; das Schwert macht einen **Ausfall**: ein Fechterschritt von anderthalb Blöcken am Boden, dann ein schwerer Schlag, ×1,35 Schaden, 8 Blöcke pro Sekunde Rückstoß, 45 Haltung; in der Luft losgelassen, entfällt der Ausfall). Lässt du früher los, traf nur der erste Schlag. Hebst du beim Aufladen die Deckung, ist das eine **Finte**: Sie kostet 15 Haltung.

Beim Aufladen gehst du etwa zwei Drittel so schnell, außer mit einem Speer. Deine Waffe zieht in der Hand zurück, und die Anzeige unter dem Fadenkreuz füllt sich bernsteinfarben; voll aufgeladen wird sie golden, die Waffe zittert, und es klickt. Baut dein Klick gerade den anvisierten Block ab — etwa eine Axt an einem Baum — baust du ab und nichts lädt auf.

### Deckung und Parade

- Halte die Benutzen-Taste mit Schwert, Speer oder Dolch und ohne Schild in der Nebenhand, um deine **Deckung** zu heben: Sie steht sofort, **halbiert den Schaden** jedes Schlags aus der vorderen Hälfte, verhindert die Betäubung, und du gehst ein Drittel so schnell. Geschosse hält sie nicht auf.
- Eine Deckung, die **0,17 s oder weniger** vor einem Schlag gehoben wird, ist eine **perfekte Parade**: weiterhin halber Schaden, aber kein Haltungs-Verlust, ein goldener Blitz und ein Klang, und dein Angreifer taumelt 0,6 s lang. Dein nächster Schlag auf ihn innerhalb von 1,1 s ist eine **Riposte**: ×1,5 Schaden.
- Ein Schild stoppt den Schaden vollständig. Er hebt sich ebenfalls sofort und verliert nur halb so viel Haltung. Seine perfekte Parade bringt niemanden ins Taumeln, schickt aber einen Pfeil zurück, woher er kam.
- Auch gegen Kreaturen halbiert die Deckung einen Schlag und der Schild stoppt ihn; eine perfekte Parade zwingt die Kreatur zu warten, bevor sie wieder zuschlägt.

### Haltung

Deine Haltung fasst 100 Punkte und erscheint unter der Aufladeanzeige, solange sie nicht voll ist. Jeder Schlag auf deine Deckung zehrt daran: 18 für einen normalen Schlag, 30 für einen Finisher, 45 für einen Ausfall, 35 für einen Hieb, 40 für einen Sturzschlag oder den schweren Schlag einer Kreatur; eine Axt zehrt 1,6-mal so stark, ein Schild halb so stark. Zwei Axthiebe brechen eine volle Deckung: Keine andere Waffe schafft das in zwei Schlägen. Nach 0,9 s außerhalb der Deckung erholt sie sich mit 28 pro Sekunde. Bei 0 **bricht deine Deckung**: Du taumelst 0,95 s lang, ein Treffer gegen dich innerhalb von 1,3 s ist eine Riposte, und deine Haltung kehrt auf 55 zurück. Das ersetzt die 5 Sekunden, für die ein Schild früher niedergeschlagen wurde.

### Trefferbetäubung

Ein Spieler, der von einem anderen getroffen wird, hat keinen unverwundbaren Moment, sondern ist **betäubt**: 0,23 s nach einem normalen Schlag, 0,52 s nach einem Finisher und 0,48 s nach einem gehaltenen Schlag. Betäubt oder taumelnd kannst du weder schlagen noch decken noch rutschen und bewegst dich langsam. Jeder weitere Schlag einer Kette macht 15 % weniger Schaden als der vorige (×0,85, ×0,72 …), bis das Ziel wieder am Boden steht und nicht mehr betäubt ist. Schläge von Kreaturen, Stürze und Feuer lassen weiterhin einen unverwundbaren Moment.

### Lebendiger Rückstoß

- Ein Schlag **addiert** seinen Stoß zu deiner bisherigen Bewegung, statt sie zu ersetzen: Auf deinen Gegner zuzurennen nimmt etwas davon weg, ein Schlag in der Luft auf einen anderen wirft weiter. Ein normaler Schlag wirft etwa eineinviertel Blöcke, ein Finisher etwa neun. Schleichen halbiert ihn nicht mehr.
- Wirst du geworfen, halte eine Richtung, um den Flug zu biegen: in Wurfrichtung ein Fünftel weiter, dagegen ein Fünftel kürzer, seitlich ein Stück zur Seite.
- **Abfangen (Tech)**: Drück im Flug die Rutschen-/Rollen-Taste weniger als 0,22 s vor der Landung, und du rollst sofort in die gehaltene Richtung wieder hoch — raus aus der Betäubung, die Trefferkette bricht ab, und du bist 0,22 s unverwundbar. Keine Knieschoner nötig. Es halbiert auch den Fallschaden, außer in Der Pass, wo nichts einen Sturz mildert.
- **Wandaufprall**: Wirst du schneller als 6,5 Blöcke pro Sekunde gegen eine Wand geschleudert (durch einen Finisher, einen gehaltenen Schlag oder den Streitkolben), prallst du in Staub und Splittern dagegen: 0,65 s am Boden, unfähig dich zu bewegen oder zu schlagen, und der nächste Treffer innerhalb von 1,1 s ist eine Riposte. Auch Kreaturen, die deine Schläge gegen eine Wand werfen, prallen auf: Sie liegen einen Moment still und nehmen ×1,5 Schaden vom nächsten Schlag.

### Schwungschläge

- **Schwung**: Ein Schlag im Lauf auf deinen Gegner zu trifft härter und wirft weiter, um bis zu 30 %: nichts im Gehen, mehr je schneller du dich auf ihn zubewegst, das volle Maß ab 16 Blöcken pro Sekunde (bergab rutschen, ein Sprint der Sturmschwingen, ein Schwung am Enterhaken). Ein Schlag innerhalb von 0,4 s nach einem Wandsprung gewinnt mindestens 15 %. Ein Schlag mit mindestens 10 % Bonus bricht in warme Glut mit dumpferem Schlag aus. Der Ausfall des Schwerts ist ein eigener Schritt und gewinnt nichts hinzu.
- **Ausweichen**: Am Boden mit Schwert, Axt, Speer, Streitkolben oder Dolch macht die Rutschen-/Rollen-Taste einen Schritt von 3 Blöcken (2 mit Dolch) in die gehaltene Richtung — oder zurück ohne Richtung — und 0,15 s lang trifft dich kein Schlag eines Spielers. Du kannst aus der Deckung heraus ausweichen, nicht während einer Betäubung, und einmal alle 0,65 s. Beim Sprinten löst die Taste mit Rutschschienen weiterhin ein Rutschen aus. Kein Accessoire nötig; wo Rutschen verboten ist, ist es auch das Ausweichen.
- **Feger**: In einen Spieler hineinzurutschen fegt ihn von den Beinen, einmal pro Rutschen: 2 Schaden, hochgeworfen und 0,4 s betäubt.
- **Sturzschlag**: In der Luft, mindestens anderthalb Blöcke über dem Boden, halte Schleichen und klick mit einer Nahkampfwaffe: Du stürzt mit 24 Blöcken pro Sekunde senkrecht hinab. Wo du landest, erschüttert eine Schockwelle jeden Spieler und jede Kreatur im Umkreis von 2,8 Blöcken: ×1,2 Waffenschaden (7 mit einem Eisenschwert), 40 Haltung gegen Deckung, 0,56 s Betäubung, hoch und weg geworfen. Keine Deckung pariert ihn perfekt. Danach erholst du dich 0,26 s lang, unfähig zu schlagen, zu decken oder auszuweichen. Ein Sprung vom ebenen Boden ist zu niedrig für einen Sturzschlag.

### Arsenal

Jede Waffe hat eigenen Tipphieb, gehaltenen Schlag, Sturzschlag und Benutzen-Taste:

- **Schwert**: leicht, leicht, Finisher; gehalten der Ausfall. Ein voller Schlag am Boden fegt auch die Spieler neben dem Ziel vor dir: je ein Drittel des Schadens.
- **Axt**: gehalten ein **Hieb** (×1,25 Schaden, 35 Haltung, 56 mit dem Gewicht der Axt): Zwei brechen eine volle Deckung. Ihr Sturzschlag ist ein Bodenschlag, der Haltung wie ihre Schläge abzieht. Die Benutzen-Taste **hakt ein**, statt zu decken: Eine gehobene Deckung oder ein Schild vor dir wird für 1,5 s beiseitegezogen, einmal alle 2,5 s.
- **Speer**: Tipphiebe reichen 5 Blöcke; gehalten ein **Sturmangriff**, dessen Schaden mit deinem Tempo auf den Gegner wächst, bis zum Doppelten bei 13 Blöcken pro Sekunde (anderthalbfach im Sprint). Sein Sturzschlag ist ein **Stichsturz**: ×1,5 Schaden im Umkreis von 2 Blöcken. Seine lange Deckung stößt jeden zurück, der sie schlägt.
- **Streitkolben**: langsame Schläge, die 2,2-mal so weit werfen; gehalten ein **Beben**, das jeden Spieler und jede Kreatur im Umkreis von 3 Blöcken um deine Füße erschüttert (×0,8 Schaden, hochgeworfen), nur am Boden. Sein Sturzschlag **zermalmt** härter aus größerer Höhe: +10 % pro gefallenem Block über anderthalb Blöcke hinaus, bis zum Doppelten. Er hat keine Deckung (ein Schild hebt sich trotzdem), behält aber Standfestigkeit im Schwung: Vom Aufladen bis 0,35 s nach dem Schlag verletzen dich Treffer, betäuben oder werfen dich aber nicht.
- **[[Dagger]]**: schnell (0,3 s), leicht und **doppelt so hart im Rücken**: ein Schlag innerhalb von 60° direkt hinter dem Gegner. Gehalten wird er **geworfen**: ×1,5 Schaden, wo er trifft, und er fällt dort als Gegenstand zum Wiederaufheben zu Boden. Sein Sturzschlag entspricht dem Schwert, sein Ausweichen macht 2 Blöcke.
- **Schild in der Hand**: ein Tippen **rammt**: geringer Schaden, ein Stoß, und der Gegner taumelt 0,25 s.
- **Bloße Hand**: ein Tippen **stößt**: 1 Punkt und ein kräftiger Stoß, genug, um einen Gegner von einer Kante zu werfen.

### Für die Zuschauer

- **Duellleisten**: Haben zwei Spieler 3 Sekunden lang innerhalb von 8 Blöcken Schläge gewechselt, ohne dass jemand anders eingreift, erscheinen oben am Bildschirm Leisten mit Namen, Leben, Haltung und Trefferkette jedes Kämpfers (ab 2 Treffern mit höchstens 1,5 s Abstand). Sie verschwinden 4 Sekunden nach dem letzten Schlagabtausch. Du siehst dein eigenes Duell, sonst das des beobachteten Spielers, sonst das nächste im Umkreis von 32 Blöcken.
- **Highlights**: Links am Bildschirm nennt eine Zeile 4 Sekunden lang, wer wem was zugefügt hat: eine perfekte Parade mit Riposte binnen 1,5 s, eine gebrochene Deckung, ein Wandaufprall, ein Sturzschlag und ein Rauswurf (ein Spieler, der von einer Kante geschlagen 4 Blöcke fällt). Du siehst deine eigenen, die des beobachteten Spielers und alle im Umkreis von 32 Blöcken.
- **Duellkamera**: Folgt die Zuschauerkamera eines Minispiels einem Spieler im Duell, rahmt sie beide Kämpfer von der Seite ein, fährt nach einer perfekten Parade kurz näher heran und verlangsamt den entscheidenden Schlag.
- **Killcam**: Wirst du von einem anderen Spieler zu Fall gebracht, siehst du die letzten 3 Sekunden noch einmal durch seine Augen vor dem Todesbildschirm. Spring oder klick zum Überspringen.
- **[[mob:TrainingDummy|Trainingspuppe]]**: Eine Puppe aus ihrem Spawn-Ei im Kreativmodus, die nie fällt und dir über der Schnellleiste den Schaden jedes Schlags und dein Timing im goldenen Fenster meldet. Schleich und mach einen Rechtsklick auf sie, damit sie langsam zurückschlägt, um Deckung und Parade zu üben.
- **Duell**: Im Warteraum von Der Käfig macht die Option **Regeln: Duell** aus einer Zweierrunde ein Duell unter Gekreuzten Klingen: Best of 3 Runden, kein Rückstoß-% zum Rausfliegen und keine Mitte einzunehmen, keine Lebensregeneration, und die Runde gewinnt, wer zuletzt steht oder nach Ablauf der Zeit mehr Leben hat. Die Seitenleiste zählt die gewonnenen Duelle jedes Spielers.

## Fernkampfwaffen

Halte die Benutzen-Taste (Rechtsklick) zum Spannen und lass los zum Schießen.

### Bogen

Ein [[Bow]] ist nach 1 Sekunde voll gespannt; vor 0,15 s losgelassen schießt er nicht. Der Pfeil fliegt mit bis zu 42 Blöcken pro Sekunde in einer Bogenbahn. Jede Stufe Bogenkraft fügt 1 Schaden hinzu. Jeder Schuss verbraucht einen [[Arrow]] und nutzt den Bogen um 1 ab. Beim Spannen gehst du 40 % so schnell.

{{table combat.arrows | Spannen | Pfeilschaden}}

### Armbrust

Eine [[Crossbow]] lädt in 1,25 s und schießt erst voll geladen. Ihr [[Bolt]] macht immer **11 Schaden** und durchbohrt 2 Kreaturen, bevor er in einer dritten stecken bleibt.

### Wurfaxt

Die [[ThrowingAxe]] wird bis zu 0,6 s ausgeholt und geworfen: 4 Schaden bei einem schnellen Wurf, 8 bei einem vollen. Sie fällt als Gegenstand zu Boden und kann wieder aufgehoben werden. Im Nahkampf trifft sie für 5 im Takt einer Axt.

### Wurftränke

[[SplashPoisonPotion]], [[SplashSlownessPotion]] und [[SplashWeaknessPotion]] werden wie die Wurfaxt geworfen (0,6 s für einen vollen Wurf) und zerplatzen beim Aufprall. Sie selbst machen keinen Schaden: Jeder im Umkreis von 4 Blöcken erhält den Effekt, voll in der Mitte und halb am Rand. Siehe [[page:alchemy|Alchemie]].

Pfeile, Bolzen und Wurfäxte treffen Spieler wie Kreaturen, und ein Schild hält sie auf. Im Kreativmodus verbraucht Schießen keine Munition.

## Schild

Halte die Benutzen-Taste, um einen [[Shield]] zu heben. Er braucht 0,25 s hochzukommen; solange er oben ist, gehst du halb so schnell und kannst nicht sprinten.

- Er hält jeden Schlag und jedes Geschoss aus deiner **vorderen Hälfte** auf, flach am Boden gemessen.
- Er nutzt sich um den abgewehrten Schaden ab (mindestens 1 pro Treffer): insgesamt 336 Punkte.
- Der Ansturm eines [[mob:Roller|Rollers]] oder ein Schlag der [[mob:EmberMother|Glutmutter]] schlägt ihn für 5 Sekunden herunter.
- Er wirkt nur **in einer Hand**: in der Haupthand oder in der **Nebenhand**, während die Haupthand ein Schwert, eine Axt, einen Speer, den Streitkolben, einen Dolch oder nichts hält — so kannst du gleichzeitig kämpfen und blocken. Anderswo in der Schnellleiste tut er nichts.
- Beim Reiten, Bogenspannen oder mit Essen in der Hand lässt er sich nicht heben.

## Rüstung

Jeder Rüstungspunkt absorbiert **4 %** eines Treffers. Jede Stufe Schutz auf einem beliebigen Teil fügt 1 % hinzu. Rüstungspunkte zählen bis 20, und insgesamt werden nie mehr als 90 % absorbiert. Bruchteile unter einem ganzen Punkt werden auf den nächsten Treffer übertragen, sodass die Verringerung auf Dauer exakt stimmt.

{{table combat.armour | Material | Helm | Brustpanzer | Beinschutz | Stiefel | Ganze Garnitur | Absorbiert | Leder | Bronze | Eisen | Diamant}}

Eine ganze Diamantrüstung mit Schutz III auf allen vier Teilen absorbiert 76 + 12 = 88 % eines Treffers.

### Haltbarkeit

Jeder Treffer, den Rüstung mildert, nutzt jedes getragene Teil um 1 ab.

{{table combat.durability | Material | Helm | Brustpanzer | Beinschutz | Stiefel | Leder | Bronze | Eisen | Diamant}}

### Was Rüstung nicht mildert

Rüstung absorbiert Schläge und Würfe von Kreaturen, Pfeile, Feuer und Lava. Sie hilft **nicht** gegen Stürze, die Leere, Ertrinken, Verhungern oder Gift. Siehe [[guide:health|Leben und Hunger]].

## Feindliche Kreaturen und Schwierigkeit

Die Schwierigkeit der Welt bestimmt, wie hart Feinde zuschlagen. Auf **Friedlich** gibt es keine. **Einfach** halbiert einen Schlag ungefähr (Hälfte plus 1), **Schwer** schlägt die Hälfte drauf. Unter der Erde ist ein in den Tiefen geborener Feind 1,5-mal so stark und einer aus der Esse doppelt so stark, bevor die Schwierigkeit eingerechnet wird (siehe [[guide:depths|die Tiefen]]).

{{table combat.strikes | Kreatur | Einfach | Normal | Schwer}}

Schaden eines Schlags an der Oberfläche in Lebenspunkten (2 pro Herz), vor Rüstung. Jede Kreatur ist auf der [[page:creatures|Kreaturenseite]] beschrieben.

## Erfahrung

Eine besiegte Kreatur hinterlässt eine Erfahrungskugel. Nur Feinde, der [[mob:Mossback]] und Fische geben Erfahrung: Andere Tiere und Dorfbewohner geben keine. Feinde aus den Tiefen geben 1,5-mal so viel, aus der Esse doppelt so viel.

{{table combat.experience | Kreatur | Erfahrung}}

Erfahrung gibst du am [[EngravingTable]] und am [[Anvil]] aus.

## Im Sattel kämpfen

Wenn du ein [[mob:Horse]], einen [[mob:Donkey|Esel]] oder ein [[mob:Mule|Maultier]] reitest, steckt dein Reittier die Hälfte jedes Schlags einer Kreatur gegen dich ein, aufgerundet, und du den Rest: Ein Schlag von 3 verletzt das Reittier um 2 und dich um 1. Im Sattel lässt sich kein Schild heben. Siehe [[guide:animals|Zähmen, Züchten und Reiten]].

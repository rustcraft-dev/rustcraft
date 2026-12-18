module: rustcraft:electricity
# Elektrizität

Elektrizität leitet Energie von den Maschinen, die sie erzeugen, zu den Maschinen, die sie verbrauchen. Verbrenn Brennstoff in einem [[CombustionGenerator|Verbrennungsgenerator]] oder gewinne Strom aus Sonne, Wind, Wasser und Gewittern; verlege [[PowerCable|Stromkabel]] zu deinen Maschinen; speichere Überschüsse in [[Battery|Batterien]]. Damit schmelzen [[InductionFurnace|Induktionsöfen]] ohne eigenen Brennstoff, ein [[Drill|Bohrer]] gräbt einen Schacht bis zum Grund der Welt, und eine [[TeslaCoil|Teslaspule]] bewacht nachts deine Basis.

Leistung wird in Watt (W) gemessen: wie viel eine Maschine pro Sekunde erzeugt oder verbraucht. Energie wird in Joule (J) gemessen: wie viel eine Batterie speichert. Große Werte tragen eine Vorsilbe: 1 kW sind 1000 W, 1 kJ sind 1000 J. Eine Maschine mit 1 kW verbraucht in einer Sekunde 1 kJ.

Die meisten Maschinen brauchen eine [[CopperCoil|Kupferspule]] — acht Kupferdrähte um einen Eisenbarren.

{{recipe CopperCoil}}

## Netze

- Elektrische Blöcke, die sich an einer Fläche berühren, sind verbunden: Kabel an Kabel, Kabel an Maschine, Maschine an Maschine. Es gibt keine falsche Richtung.
- Alle miteinander verbundenen Blöcke bilden ein Netz. In jedem Augenblick verteilt das Netz, was seine Erzeuger liefern, auf seine Verbraucher.
- Sonne, Wind und Wasser liefern zuerst und kostenlos. Generatoren verbrennen nur für den Rest und zum Laden der Batterien.
- Was die Verbraucher nicht nutzen, lädt die Batterien. Reichen die Erzeuger nicht aus, gleichen die Batterien die Lücke aus.
- Decken selbst die Batterien den Bedarf nicht, erhält jeder Verbraucher denselben Anteil seiner Anfrage und arbeitet entsprechend langsamer: Das Netz ist *unterversorgt*.
- Kostenlose Energie, die kein Verbraucher nutzt und keine Batterie aufnimmt, geht verloren: Ein Windrad dreht sich trotzdem weiter.
- Ein Kabel leuchtet, solange sein Netz Energie bewegt.
- Ein Netz kann sehr groß sein, aber nicht endlos: Über 32.768 Blöcken fließt darin gar nichts mehr.
- Nichts explodiert, brennt oder zerbricht durch einen Verkabelungsfehler.

{{recipe PowerCable}}

## Erzeuger

### Verbrennungsgenerator

[[CombustionGenerator]] (1,5 kW): verbrennt jeden Ofenbrennstoff. Öffne ihn (rechte Taste) und leg den Brennstoff hinein, oder lass einen [[Funnel|Trichter]] an seiner Seite nachfüllen; ein Trichter darüber liefert ihm nichts. Ein Brennstoff liefert 20 J pro Tick, den er im Ofen brennen würde: Eine [[Coal|Kohle]] enthält 32 kJ, etwa 21 Sekunden bei voller Leistung. Der Generator verbrennt nur so viel, wie sein Netz verbraucht, sodass eine Kohle im Induktionsofen ebenso viele Gegenstände schmilzt wie im Ofen (8), nur schneller. Er glüht und raucht, solange er brennt.

{{recipe CombustionGenerator}}

### Solarmodul

[[SolarPanel]] (150 W): erzeugt Strom aus Tageslicht — volle Leistung am Mittag, weniger morgens und abends, nichts nachts. Regen halbiert sie, ein Gewitter viertelt sie. Es braucht freien Himmel: kein Block darüber, nicht einmal Glas. Es prüft seinen Himmel alle 5 Sekunden. Sechs Module betreiben mittags einen Induktionsofen.

In der [[guide:space|Leere]], über y 1 500, scheint die Sonne am stärksten: Ein Modul mit Himmelssicht liefert die doppelte Mittagsleistung, 300 W, bei jedem Wetter, solange kein Planet es abschattet. Nahe der Sonne liefert es mehr, fern von ihr weniger.

{{recipe SolarPanel}}

### Windrad

[[WindTurbine]] (1,2 kW): erzeugt Strom aus Wind, der mit der Höhe zunimmt: nichts auf Meereshöhe (y 62) oder darunter, volle Leistung 64 Blöcke über dem Meer (y 126) und höher, die Hälfte auf halber Höhe. Das Wetter bestimmt den Anteil dort: 60 % bei klarem Wetter, 90 % bei Regen, 120 % bei Gewitter. Langsame Böen heben oder senken das über eine halbe Minute um 20 %.

Sein Rotor dreht sich vor der Seite, die beim Platzieren zu dir zeigte: eine Scheibe mit 3 Blöcken Radius, 7 Blöcke breit ohne die Ecken, um das Feld vor dieser Seite. Halte diese Scheibe frei von Blöcken und von der Scheibe eines anderen Windrads: Zwei Windräder nebeneinander brauchen 7 Blöcke Abstand. Sonst kann sich der Rotor nicht drehen: Das Windrad zeigt nur seine Nabe, erzeugt nichts und meldet *Blockiert*. Es prüft seine Scheibe alle 2 Sekunden.

{{recipe WindTurbine}}

### Wasserrad

[[WaterWheel]] (bis zu 1,28 kW): erzeugt Strom aus bewegtem Wasser. Seine Achse zeigt dorthin, wo du beim Platzieren standest, und sein Rad von 3 Blöcken Durchmesser steht quer zu dieser Achse: Seine Schaufeln tauchen in die 8 Felder rund um den Block des Rads in der Radebene. Jedes Feld mit fließendem Wasser bringt einen Punkt, jedes mit fallendem Wasser zwei; stehendes Wasser (eine Quelle) bringt nichts. Ein Punkt gibt 80 W, fallendes Wasser in allen acht Feldern also 1,28 kW. Es prüft sein Wasser alle 2 Sekunden.

{{recipe WaterWheel}}

### Blitzableiter

[[LightningRod]] (500 kJ pro Einschlag): fängt Blitze ein. Bei Gewitter schlägt ein Blitz, der im Umkreis von 64 Blöcken um einen Ableiter mit Himmelssicht entsteht, stattdessen in den nächsten solchen Ableiter ein (siehe [[guide:weather|das Wetter]]). Seine 500 kJ fließen sofort in die Batterien seines Netzes — über die sonst üblichen 2 kW hinaus, bis sie voll sind; der Rest geht verloren. Ein Einschlag füllt eine Batterie und ein Viertel einer zweiten: Verbinde einen Ableiter mit zweien. Nach einem Einschlag glüht der Ableiter 5 Sekunden lang heiß. Ein Ableiter mit einem Block darüber oder einem anliegenden Signal fängt nichts.

{{recipe LightningRod}}

## Speicher

[[Battery]] (400 kJ): nimmt und liefert bis zu 2 kW. Ihre Vorderseite zeigt den Ladestand in vier Balken. Voll betreibt sie einen Induktionsofen etwa 8 Minuten lang. Abgebaut verliert sie ihre Ladung.

{{recipe Battery}}

## Maschinen

### Induktionsofen

[[InductionFurnace]] (800 W): ein Ofen ohne Brennstoff. Bei voller Leistung schmilzt er einen Gegenstand in 5 Sekunden für 4 kJ, doppelt so schnell wie ein Ofen; unterversorgt wird er langsamer. Sein Fenster gleicht dem eines Ofens, mit einer Leistungsanzeige anstelle des Brennstoffs. Ein Trichter darüber füllt ihn, einer darunter leert ihn wie beim Ofen; ein Trichter an der Seite liefert ihm nichts. Er leuchtet, solange er arbeitet.

{{recipe InductionFurnace}}

### Bohrer

[[Drill]] (2 kW): gräbt die 3×3-Säule unter sich Schicht für Schicht bis zum Grund der Welt. In jeder Schicht gräbt er zuerst die acht Felder rings um die Mitte, von Norden im Uhrzeigersinn, dann die Mitte, wo er ein Bohrrohr setzt, bevor er weiter hinabsteigt. Ein Block kostet 1 kJ plus 1,5 kJ pro Punkt Härte: Erde 1,75 kJ, Stein 3,25 kJ, anderthalb Sekunden bei voller Leistung. Eine Steinschicht dauert etwa 15 Sekunden.

Das Abgebaute landet im Behälter über dem Bohrer, sonst in einem daneben: Norden, Osten, Süden, dann Westen. Ohne Behälter dort fällt es oben auf den Bohrer. Baust du den Bohrer ab, verschwindet sein Rohr mit ihm; das Rohr hat keinen Gegenstand und lässt nichts fallen.

Er gräbt nie eine Schicht, die er nicht ganz graben kann. Er hält an und sagt warum:

- wenn alle Behälter voll sind: *Voll*;
- an Wasser, Lava oder einem Block unter Wasser: *Geflutet*;
- an einem Block, den nichts zerstört, wie Grundgestein oder Obsidian: *Unzerstörbarer Block*;
- an einem Block mit Inhalt, wie einer Truhe, einem Ofen oder einer elektrischen Maschine: *Hat einen Behälter getroffen*;
- an einem Ort, den keine Explosion zerstören darf, etwa ein geschützter Bereich einer Mod, ein Portal oder überall in einer Welt, in der Explosionen keine Blöcke zerstören: *Abgeschirmt*;
- am Grund der Welt: *Grund erreicht*.

Ein Operator kann Bohrer verbieten: Ist die Weltregel *drilling* aus (*/gamerule drilling false*), gräbt ein Bohrer nichts und fragt keinen Strom an: *Durch eine Regel verboten*.

{{recipe Drill}}

### Teslaspule

[[TeslaCoil]] (2 kW): bewacht eine Basis. Sie lädt einen Speicher von 2 kJ — aus dem Leerstand in einer Sekunde. Aufgeladen trifft sie höchstens einmal pro Sekunde die nächste feindliche Kreatur, die sie im Umkreis von 8 Blöcken um ihre Spitze sieht: ein Lichtbogen mit 6 Schaden (3 Herzen) und kleinem Stoß, der ihren Speicher verbraucht. Sie trifft nie Spieler, Dorfbewohner, gezähmte Kreaturen, Bosse oder Wächter.

{{recipe TeslaCoil}}

## Strom weit tragen

### Strommasten und Freileitungen

Ein [[PowerPole|Strommast]] leitet Strom wie ein Kabel und trägt Freileitungen. Halte eine [[WireSpool|Kabelrolle]] und benutze sie an einem Mast, dann an einem zweiten: Eine Leitung hängt zwischen ihnen und verbindet ihre Netze, als würden sie sich berühren. Jede Leitung kostet eine Rolle.

- Die beiden Masten dürfen bis zu 32 Blöcke auseinanderstehen, ohne Festes im Weg der Leitung.
- Ein Mast trägt höchstens 4 Leitungen. Zwei sich berührende Masten sind bereits verbunden.
- Benutze eine Rolle an zwei verbundenen Masten, um die Leitung abzunehmen und ihre Rolle zurückzubekommen.
- Baust du einen Mast ab, fallen seine Leitungen und geben jede ihre Rolle zurück.
- Eine Leitung überträgt Strom, solange die Chunks beider Masten geladen sind.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Unterbrecher

Ein [[Breaker]] leitet Strom wie ein Kabel, solange er geschlossen ist. Benutze ihn (rechte Taste), um ihn zu öffnen oder zu schließen. Ein Signal öffnet ihn, solange es anliegt; es schließt ihn wieder, wenn es endet, außer du hast ihn von Hand geöffnet. Solange das Signal ihn offen hält, nimmt ein Benutzen nur ein manuelles Öffnen zurück. Ein offener Unterbrecher verbindet nichts: Er trennt sein Netz in zwei, und jede Seite läuft für sich. Setz einen zwischen einen Teil deiner Basis und den Rest, und ein Hebel daneben schaltet diesen Teil ab.

{{recipe Breaker}}

## Das Signal

Elektrizität und Signal arbeiten zusammen:

- Ein Erzeuger oder eine Maschine mit anliegendem Signal stoppt: Ein Generator hört auf zu brennen, ein Modul, Windrad oder Wasserrad erzeugt nichts, ein Ableiter fängt keinen Blitz, ein Induktionsofen stoppt das Schmelzen, ein Bohrer das Graben, eine Teslaspule das Laden und Schlagen. Ein [[Lever|Hebel]] neben einem Generator schaltet ihn aus.
- Ein Unterbrecher mit anliegendem Signal öffnet sich.
- Eine Batterie stoppt nicht. Eine [[Gauge|Signalanzeige]] mit einer Batterie dahinter liest ihren Ladestand wie bei einer Truhe: 0 wenn leer, bis 15 wenn voll.

## Das Multimeter

Halte ein [[Multimeter]] und ziel auf einen elektrischen Block in Reichweite: Oben rechts zeigt eine Karte seine Werte.

- Die Maschine: was sie ist, was sie tut, welche Leistung sie liefert (+) oder zieht (-) und wie viel Energie sie speichert.
- Ihr Netz: erzeugte, angefragte und gelieferte Leistung, gespeicherte Energie im Verhältnis zur Kapazität, Deckung (der gelieferte Anteil der Anfrage) sowie die Zahl der Erzeuger, Speicher, Verbraucher und Leiter.
- Ein Diagramm der letzten 30 Sekunden: die Balken des Erzeugten und die Marken des Angefragten.

{{recipe Multimeter}}

## An Bord

Ein [[guide:vehicles|Fahrzeug]] hat eigene Netze. Seine elektrischen Blöcke, die sich berühren, sind verbunden wie in der Welt und laufen, während es fährt, segelt oder fliegt: Kabel, Unterbrecher, Batterien, Solarmodule, Verbrennungsgeneratoren und die Teile unten. Die Netze eines Fahrzeugs verbinden sich nie mit der Welt oder einem anderen Fahrzeug, selbst wenn sich ihre Kabel berühren: Nur ein Schiffsstecker trägt Strom hinüber, in einer Richtung vom Land zum Schiff.

- Windräder, Wasserräder, Blitzableiter, Bohrer, Teslaspulen, Induktionsöfen, Luftregeneratoren und Landanschlüsse brauchen die Welt um sich: Auf einem Fahrzeug tun sie nichts und melden *Nicht auf Fahrzeugen*. Eine Kabelrolle spannt dort keine Leitung.
- Ein Solarmodul an Bord braucht freien Himmel darüber, am Fahrzeug wie in der Welt. Es liefert weniger, wenn das Fahrzeug sich neigt, und nichts kopfüber; in der Leere doppelte Mittagsleistung, egal wie das Fahrzeug gedreht ist, und nichts im Schatten eines Planeten.
- Ein [[CombustionGenerator|Verbrennungsgenerator]] an Bord verbrennt aus dem Tank des Fahrzeugs — dem Treibstoff seiner Motoren — und nicht aus einem eigenen Platz: Benutze Brennstoff an ihm (rechte Taste), und er geht in den Tank wie bei einem Motor. Wird das Fahrzeug im Kreativmodus gesteuert, verbrennt er nichts.
- Batterien an Bord behalten ihre Ladung beim Speichern der Welt, und eine bei einem Absturz abgerissene Batterie behält ihre ebenfalls.
- Ein Fahrzeug, das vollständig im ungeladenen Bereich liegt, steht still — samt seiner Netze.

### Elektromotor

[[ElectricMotor]] (1 kW): treibt Propeller und Räder wie ein [[VehicleEngine|Motor]] an, mit Bordstrom statt Treibstoff. Er zieht so viel, wie der Antrieb verlangt, bis zu 1 kW, und nichts im Leerlauf oder bei angezogener Bremse; bei voller Leistung treibt er so stark wie ein Motor. Bei Strommangel treibt er entsprechend schwächer an. Verbrennungsmotoren und Elektromotoren bündeln ihre Kraft: Motoren liefern zuerst, Elektromotoren den Rest. Ein Propeller in der Leere, wo er nichts zum Abstoßen hat, fordert nichts an.

{{recipe ElectricMotor}}

### Ionentriebwerk

[[IonThruster]] (3 kW): schiebt das Fahrzeug allein mit Strom von seiner Düse weg, ein Drittel so stark wie ein [[VehicleThruster|Triebwerk]], ohne Treibstoff oder Ergol zu verbrennen und ohne Luft zu brauchen: Es schiebt in der Leere wie am Boden. Es zieht so viel von seinen 3 kW, wie der Schub verlangt; bei Strommangel schiebt es schwächer. Da es schwach ist, eignet es sich zum Reisen in der Leere ohne Ergol, gespeist von der Sonne seiner Module: Überlass den Start den [[RocketNozzle|Raketendüsen]]. Sein Strahl leuchtet beim Schieben türkis.

{{recipe IonThruster}}

### Schiffsstecker und Landanschluss

Ein [[ShipPlug|Schiffsstecker]] an einem Fahrzeug lädt es über einen [[ShoreSocket|Landanschluss]], der an einem Landnetz steht: an einem Kai, einem Landeplatz, einer Station.

- Setz den Anschluss an das Landnetz, wo das Schiff ruht, und den Stecker am Schiff dorthin, wo seine Vorderseite beim Anlegen am Anschluss anliegt. Ein an einen Block gesetzter Stecker zeigt von ihm weg; ein Anschluss zeigt beim Platzieren zu dir.
- Der Stecker ist eingesteckt, solange sein Fahrzeug ruht: verankert oder langsamer als einen halben Block pro Sekunde. Einmal eingesteckt, löst er sich erst über einem Block pro Sekunde. Getrennt meldet er *Ausgesteckt*.
- Der Strom fließt in eine Richtung, vom Land zum Schiff: Der Anschluss zieht bis zu 4 kW aus seinem Netz, und der Stecker gibt sie wie ein Generator über einen Puffer von 8 kJ an die Batterien und Maschinen an Bord weiter. An Bord kommt er nach der Sonne und bevor Generatoren den Tank verbrennen. Unterwegs geht nichts verloren. Ein Schiff mit vollen Batterien zieht nichts: Der Anschluss meldet *Voll*.
- Ein Anschluss speist einen Stecker. Ihre Vorderseiten leuchten mit einem Klick auf, solange Energie fließt. Ausgesteckt gibt der Stecker noch den Rest seines Puffers ab.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### Am Steuer

Am Steuer eines Fahrzeugs mit Batterien addiert die Zeile über der Schnellleiste ihre gesamte Ladung oder meldet, dass sie leer sind. Mit Elektromotoren oder Ionentriebwerken an Bord meldet sie *Zu wenig Strom*, sobald sie weniger als die Hälfte des Angefragten bekommen: Die Batterien gehen zur Neige.

Das [[Multimeter|Multimeter]] liest die Blöcke eines Fahrzeugs genauso wie die der Welt: Ziel einfach in Reichweite darauf, an Bord oder von daneben.

## Was eine Maschine meldet

| Status | Bedeutung |
|---|---|
| Arbeitet | Sie läuft: Ein Erzeuger liefert, eine Maschine bekommt alles Angefragte, ein Kabel oder Unterbrecher leitet Energie. |
| Untätig | Sie hat nichts zu tun: nichts zu schmelzen, eine geladene wartende Teslaspule, ein Erzeuger ohne Abnehmer, eine Batterie, die weder lädt noch entlädt, ein Ableiter, der auf Blitz wartet. |
| Unterversorgt | Eine Maschine bekommt weniger als angefragt und arbeitet entsprechend langsamer. |
| Durch das Signal gestoppt | Ein Signal liegt an. |
| Kein Brennstoff | Ein Generator ohne Brennstoff. |
| Kein Himmel | Ein Solarmodul oder Blitzableiter mit einem Block darüber. |
| Nacht | Ein Solarmodul bei Nacht. |
| Kein Wind | Ein Windrad auf Meereshöhe oder darunter. |
| Blockiert | Ein Windrad, in dessen Rotorscheibe ein Block oder die Scheibe eines anderen Windrads liegt. |
| Kein Wasser | Ein Wasserrad ohne fließendes oder fallendes Wasser um seine Achse. |
| Voll | Eine volle Batterie; ein Bohrer mit vollen Behältern; ein [[AirRegenerator|Luftregenerator]], dessen Raum voller Luft ist; ein [[ShoreSocket|Landanschluss]], dessen Schiff nichts mehr aufnimmt. |
| Geflutet | Ein Bohrer, der Wasser, Lava oder einen Block unter Wasser erreicht hat. |
| Unzerstörbarer Block | Ein Bohrer an einem Block, den nichts zerstört. |
| Hat einen Behälter getroffen | Ein Bohrer an einem Block mit Inhalt. |
| Abgeschirmt | Ein Bohrer an einem Ort, den keine Explosion zerstören darf. |
| Grund erreicht | Ein Bohrer am Grund der Welt. |
| Lädt | Eine Batterie nimmt Energie auf. |
| Entlädt | Eine Batterie gibt Energie ab. |
| Offen | Ein offener Unterbrecher. |
| Nicht verbunden | Er berührt keinen anderen elektrischen Block. |
| Netz zu groß | Sein Netz überschreitet das Limit: Nichts fließt. |
| Nicht auf Fahrzeugen | Windrad, Wasserrad, Blitzableiter, Bohrer, Teslaspule, Induktionsofen, Luftregenerator oder Landanschluss auf einem Fahrzeug: braucht die Welt um sich und tut dort nichts. |
| Durch eine Regel verboten | Ein Bohrer in einer Welt, deren Regel *drilling* aus ist. |
| Nicht abgedichtet | Ein [[AirRegenerator|Luftregenerator]], der in keinen abgedichteten Raum atmet: eingemauert, unter freiem Himmel oder in einem Raum mit Loch. Fordert keinen Strom an. |
| Nur auf Fahrzeugen | Ein [[ShipPlug|Schiffsstecker]], [[ElectricMotor|Elektromotor]] oder [[IonThruster|Ionentriebwerk]] in der Welt: wirkt nur auf einem Fahrzeug und tut hier nichts. |
| Ausgesteckt | Ein [[ShipPlug|Schiffsstecker]], dessen Vorderseite an keinem [[ShoreSocket|Landanschluss]] anliegt, oder ein Anschluss ohne Stecker. Ein Stecker ist nur eingesteckt, solange sein Fahrzeug ruht: verankert oder fast still. |

## Gut zu wissen

- Nur Blöcke in geladenen Chunks nehmen teil: Ein Netz, das in einen ungeladenen Chunk reicht, läuft ohne das, was dort steht.
- Fließendes Wasser und Lava spülen weder elektrische Blöcke noch ein Bohrrohr weg: Sie halten an ihnen wie an einer Wand.

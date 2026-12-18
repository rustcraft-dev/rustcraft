module: rustcraft:bosses
# Die Glutmutter

{{table ember-mother.facts | Leben | {health}, +{extra} pro weiterem Spieler | Schlag | 7, alle 1,5 s | Glut | 2, und Brand | Erfahrung | 500 | Beute | [[EmberHeart]], 10 bis 12 [[MotherEmber]], [[Elytra]] | Ort | Ihr Hort, auf Lavahöhe}}

Die [[mob:EmberMother]] schläft auf einer Insel in einem Lavasee, in einer Kaverne am Grund der Welt. In jeder Welt mit Dungeons gibt es eine, und einmal besiegt kehrt sie nie zurück. Sie ist der härteste Kampf des Spiels: Komm mit deiner besten Rüstung und Feuerresistenz.

## Den Hort finden

Stell einen [[DepthsCompass]] her: Seine Nadel zeigt zum Hort. In einer Welt ohne Hort dreht sie sich im Kreis, ebenso wenn du im Umkreis von 4 Blöcken um die Mitte des Horts stehst. Einen zu bekommen bringt den Erfolg [[page:achievements|Er zeigt nach unten]].

{{recipe DepthsCompass}}

- Der Hort liegt ein paar hundert Blöcke vom Zentrum der Welt entfernt: Eine seiner Koordinaten, x oder z, liegt zwischen 320 und 704 Blöcken von 0. Er liegt unter hohem Gelände.
- Sein Boden liegt auf Lavahöhe: y -54 in einer neuen Welt (y 10 in einer Welt aus der Zeit vor dem tiefen Untergrund). Grab dich in Richtung der Nadel hinab oder folge den Höhlen, die sich zum Hort hin öffnen, wo sie auf ihn treffen. Siehe [[guide:depths|die Tiefen]] für alles, was unterwegs lauert.
- Kommst du auf 40 Blöcke heran, wird er auf deiner Karte markiert. Ihn zu betreten bringt [[page:achievements|Vor ihrer Tür]].

## Der Hort

- Eine runde Kaverne mit 30 Blöcken Radius und 16 Höhe, deren Wände bis 36 Blöcke ausbuchten.
- In der Mitte ein Lavasee von etwa 12 Blöcken Radius mit einer 4 Blöcke großen Insel, auf der sie schläft. Ein 3 Blöcke breiter Damm quert den See von zwei gegenüberliegenden Seiten (Osten und Westen).
- Der Boden rund um den See besteht aus Obsidian und Schiefer.
- Acht Kohlebecken — ein [[Campfire]] auf einer Säule aus [[HewnStone]] — stehen in einem Ring 25 Blöcke von der Mitte.
- Drinnen erscheinen keine anderen Kreaturen außer den Aschlingen, die sie ruft.

## Erwachen und Schlafen

- Sie erwacht, sobald ein Spieler im Überlebensmodus den Hort betritt. Spieler im Kreativmodus wecken sie nicht, und auf Friedlich erwacht sie nie.
- Solange sie schläft, verletzt sie nichts.
- Ist **5 Sekunden** lang niemand im Hort, schläft sie wieder ein, **vollständig geheilt**, und ihre Aschlinge, Gluten und Feuer verschwinden. Den Hort zum Heilen zu verlassen kostet dich den Kampf.
- Ihre Lebensleiste sehen alle Spieler im Hort oder im Umkreis von 6 Blöcken.

### Leben und Spielerzahl

{{table ember-mother.health | Sie hat {health} Leben, plus {extra} für jeden Spieler über den ersten hinaus, gezählt nach der höchsten Zahl an Spielern, die seit ihrem Erwachen gleichzeitig drin waren. Mehr Spieler lassen sie auch mehr Aschlinge rufen.}}

{{table ember-mother.scaling | Spieler | Leben | Aschlinge gleichzeitig | {players} oder mehr | {health} +{extra} je Spieler}}

## Phase 1: die Belagerung

Solange sie mehr als die Hälfte ihres Lebens hat, kämpft sie aus der Ferne in Zyklen von 15 Sekunden.

- 9 Sekunden lang schwebt sie am Ufer außerhalb des Sees, etwa 9 Blöcke vom nächsten Spieler entfernt. Alle 2,25 Sekunden wirft sie eine Salve aus **3 Gluten**: eine direkt auf dich, zwei im Umkreis von 1,5 Blöcken um dich.
- Eine Glut macht **2** Schaden (auf Normal), setzt dich 3 Sekunden in Brand und gibt dir dann 6 Sekunden Brand I. Ein entgegengestreckter Schild fängt alles ab.
- In den letzten **6 Sekunden** jedes Zyklus sinkt sie zu Boden und ruht. Das ist dein Fenster für Nahkampfschläge.
- Alle 8 Sekunden ruft sie einen [[mob:Cinderling]] aus dem See, sofern noch nicht genug draußen sind (siehe Tabelle oben).

### Aschlinge

Sie schweben 2 Blöcke hoch, halten etwa 6 Blöcke Abstand und werfen eigene Glut. Sie haben 10 Leben. Berührung mit Wasser tötet sie auf der Stelle. Besiege sie zwischen ihren Salven, sonst häufen sie sich während des Kampfes an.

## Phase 2: Raserei

Unter der Hälfte ihres Lebens ruft sie keine Aschlinge mehr und greift dich direkt an.

- Sie stürmt mit 3,8 Blöcken pro Sekunde auf dich zu und folgt dir bis zu 10 Blöcke über den Boden, sodass Säulen dich nicht retten.
- In Reichweite (2,4 Blöcke) schlägt sie alle 1,5 Sekunden für **7** Schaden mit starkem Rückstoß zu. Ihr Schlag schlägt einen gehobenen Schild für 5 Sekunden herunter.
- Alle 2,5 Sekunden entzündet sie bis zu 10 Bodenfelder 1,5 bis 5 Blöcke um sich herum. Höchstens 40 ihrer Feuer brennen gleichzeitig; die ältesten erlöschen.
- Bist du mehr als 6 Blöcke entfernt, wirft sie weiterhin Glutsalven auf dich.

### Zu jeder Zeit

- Schläge werfen sie nicht zurück.
- Sie zerstört jeden Block über dem Boden in ihrem Weg, außer Truhen, Fässern, Öfen, Destillen und Grundgestein. Du kannst sie nicht einmauern.
- Sie bleibt im Umkreis von 24 Blöcken um die Mitte des Horts.

### Schaden nach Schwierigkeit

| Angriff | Einfach | Normal | Schwer |
|---|---:|---:|---:|
| Ihr Schlag | 4 | 7 | 10 |
| Ihre Glut | 2 | 2 | 3 |

Rüstung zieht ihren Anteil von beidem ab. Siehe [[guide:combat|Kampf]].

## Wie du gegen sie kämpfst

### Was du mitnehmen solltest

- **Rüstung:** Eine ganze Diamantrüstung ([[DiamondChestplate]] und der Rest) absorbiert 76 % jedes Treffers, Eisen 60 %. Siehe [[page:armour|Rüstung]].
- **[[FireResistancePotion|Tränke der Feuerresistenz]]:** Sie schützen dich vollständig vor Lava, Feuer und dem Brand ihrer Glut (nicht vor den 2 Punkten des Treffers selbst). Einer hält 180 Sekunden, mit [[Moss]] gebraut 360. Nimm mehrere mit. Siehe [[page:alchemy|Alchemie]].
- **[[HealingPotion|Tränke der Heilung]]** und [[RegenerationPotion|Tränke der Regeneration]], da du den Hort zum Heilen nicht verlassen kannst, ohne dass auch sie heilt.
- **Nahrung**, die gut sättigt, wie [[Stew]] oder [[RoastBeef]]: Leben kehrt nur bei fast voller Nahrungsleiste von selbst zurück.
- **Einen [[Bow]] und reichlich [[Arrow|Pfeile]]** für die erste Phase, wenn sie Abstand hält.
- **Einen [[Shield]]**, um Glut und Schläge abzufangen; jeder abgewehrte Schlag schlägt ihn für 5 Sekunden herunter.
- **Dein bestes Schwert**, etwa ein [[DiamondSword]], möglichst mit Schärfe, und einen [[StrengthPotion]] für die Raserei.
- **Einen [[WaterBucket]]**: Er tötet jeden Aschling bei Berührung, und auf stehende Lava gegossenes Wasser wird zu Obsidian.
- **Einen [[Bedroll]]** in der Nähe des Horts, damit du beim Tod nah zurückkehrst. Deine Gegenstände fallen dort, wo du gefallen bist, und verschwinden nach 5 Minuten.

### Taktik

1. Trink Feuerresistenz, bevor du eintrittst, und bleib am Ufer, weg vom Damm.
2. Heb in der ersten Phase gegen ihre Salven den Schild und schieß mit dem Bogen auf sie.
3. Sobald sie zum Ausruhen landet, renn hinein und schlag zu, bis sie wieder abhebt.
4. Erledige jeden Aschling sofort, bevor der nächste dazukommt.
5. In der Raserei bleibst du aus ihren Feuern heraus, schlägst nach jedem ihrer Hiebe zu und trinkst früh Heilung. Weglaufen funktioniert nicht lange: Bring es zu Ende.

## Belohnungen

- Sie lässt das [[EmberHeart]] fallen — einen Block mit Lichtstärke 12 — und eine Kugel mit **500 Erfahrung**.
- Sie lässt zehn bis zwölf [[MotherEmber]] fallen: An einem [[Anvil]] härtet jede ein Diamantwerkzeug oder ein Diamantrüstungsteil zu glutgeschmiedeter Ausrüstung, die doppelt so lange hält und nie verbrennt. Eine ganze Garnitur wehrt die Hälfte dessen ab, was Feuer und Lava übrig lassen. Siehe [[guide:progression|Fortschritt]].
- Sie lässt ihre Flügel fallen, die [[Elytra]]: Im Rückenplatz getragen lassen sie dich gleiten und nutzen sich nie ab. Drück im Fallen Springen, um sie zu öffnen, und im Gleiten erneut für bis zu drei Flügelschläge; die heiße Luft über Lava, Feuer und Magma hebt dich und gibt die Flügelschläge zurück.
- Alle Lava im Hort erstarrt zu [[Obsidian]].
- Ihre Aschlinge, Gluten und Feuer verschwinden.
- Jeder Spieler im Hort sieht eine Siegesmeldung und erhält [[page:achievements|Die letzte Glut]].
- In dieser Welt kehrt sie nie zurück.

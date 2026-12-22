# Leben und Hunger

Im Überlebensmodus hast du **10 Herzen** (20 Lebenspunkte) und **10 Keulen** Nahrung (20 Punkte). Nahrung bringt dein Leben zurück, und alles, was du tust, verbraucht sie langsam. Im Kreativmodus nimmst du keinen Schaden und wirst nie hungrig.

## Leben

Leben kehrt von selbst zurück — **1 Punkt alle 4 Sekunden** —, aber nur, solange deine Nahrung bei **18 oder mehr** steht (9 volle Keulen). Jeder so geheilte Punkt kostet 6 Erschöpfung, weshalb Heilen eine volle Nahrungsleiste am schnellsten leert. Unter 18 Nahrung heilen dich nur Tränke und Nahrungseffekte.

- Ein [[HealingPotion]] gibt sofort 4 Punkte pro Stufe zurück; ein [[RegenerationPotion]] heilt über Zeit.
- [[FishChowder]] gibt 10 s lang [[effect:Regeneration]] II, [[GrilledGlowfin]] 8 s lang [[effect:Regeneration]] I. Siehe [[page:effects|Statuseffekte]].

### Unverwundbarkeit

Nach einem Treffer ignorierst du weitere **0,5 Sekunden** lang. Die Leere, Verhungern und Gift warten nicht: Sie verletzen dich selbst dann.

## Hunger

Hunger besteht aus zwei Teilen. **Nahrung** ist die Reihe Keulen, die du siehst. **Sättigung** ist eine verborgene Reserve darüber, die zuerst verbraucht wird. Du startest und steigst wieder ein mit voller Nahrung und 5 Sättigung.

Deine Anstrengungen summieren sich als **Erschöpfung**. Alle 4 Erschöpfung kosten 1 Punkt Sättigung oder, sobald sie aufgebraucht ist, 1 Punkt Nahrung.

| Was du tust | Erschöpfung |
|---|---:|
| Am Boden sprinten | 0,1 pro Block |
| In Wasser oder Lava bewegen | 0,01 pro Block |
| Springen | 0,05 |
| Beim Sprinten springen | 0,2 |
| Einen Block abbauen | 0,005 |
| Ein Treffer auf eine Kreatur | 0,1 |
| Schaden nehmen | 0,1 pro Treffer |
| 1 Lebenspunkt heilen | 6 |

Gehen kostet nichts, Fliegen ebenso wenig. 40 Blöcke zu sprinten kostet einen Punkt Sättigung oder Nahrung.

### Sprinten und Verhungern

- Zum Sprinten brauchst du **7 Nahrung oder mehr**: Bei 6 oder weniger (3 Keulen) kannst du es nicht.
- Ganz **ohne Nahrung** verhungerst du: 1 Schaden alle 4 Sekunden. Verhungern **kann dich töten**.

## Essen

Halte die Nahrung und drück die Benutzen-Taste (Rechtsklick) 1,6 Sekunden lang: ein Stück pro Benutzung. Lässt du vorher los, wird nichts gegessen.

- Bei voller Nahrungsleiste kannst du nicht essen, außer das Essen verleiht zusätzlich einen Effekt.
- Nahrung steigt bis 20. Sättigung steigt mit, aber nie über deinen Nahrungswert: Iss bei niedrigerer Leiste, um alles davon zu behalten.
- Suppen und Eintöpfe wie [[MushroomSoup]] geben ihre [[Bowl]] zurück.
- Ein [[MilkBucket]] entfernt alle Statuseffekte und gibt den [[Bucket]] zurück. Ohne aktiven Effekt lässt er sich nicht trinken.

Wie viel jede Nahrung gibt, steht auf der [[page:food|Nahrungsseite]].

## Stürze

Ein Sturz von 3 Blöcken oder weniger schadet nicht. Darüber verlierst du **1 Punkt pro Block**, gerundet auf den nächsten Block — ein Sturz aus 23 Blöcken tötet dich also bei vollem Leben. Rüstung mildert eine Landung nicht. In Der Pass schmerzt ein Sturz zweieinhalbmal so stark: 12 Blöcke töten.

{{table health.falls | Fallhöhe (Blöcke) | Schaden | Herzen | Alle 10}}

- Im Wasser zu landen, eine [[Ladder]] zu greifen oder zu fliegen setzt den Fall zurück.
- Auf einem [[mob:Horse]] zu reiten zieht 3 Blöcke vom Fall ab.
- Ein Sturz verletzt Tiere und feindliche Kreaturen genauso wie dich, außer [[mob:Cat]] und [[mob:Chicken]]. Dein Reittier erleidet denselben Schaden wie du.
- Mit den [[KneePads]] drückst du bei der Landung (kurz davor oder danach) Rutschen / Rollen und **rollst** vorwärts: Die Blöcke jenseits der sicheren 3 zählen halb, und das Abrollen wandelt einen Teil des Sturzes in Tempo um. Siehe [[guide:controls|Steuerung]].
- Ein tödlicher Sturz innerhalb von 3 Sekunden nach dem Treffer einer Kreatur geht auf deren Konto: „Von einem Vorsprung gestoßen“.

## Luft und Ertrinken

Du hältst die Luft **15 Sekunden** lang an, angezeigt als 10 Blasen zu je 1,5 s. Luft geht nur verloren, solange deine *Augen* in Wasser oder Lava sind, und füllt sich in 2,5 s wieder, sobald du erneut atmest. Ohne Luft nimmst du **2 Schaden jede Sekunde**.

Ein [[WaterBreathingPotion]] verhindert, dass dir die Luft ausgeht. Schleichen senkt deine Augen, sodass dein Kopf unter eine Oberfläche geraten kann, über der du sonst noch atmen würdest.

## Feuer, Lava und Magma

| Quelle | Schaden | Nachbrennen |
|---|---|---|
| Feuer berühren | Sofort 1, dann jede Sekunde 1, solange du brennst | Mindestens 4 s |
| Lava | Sofort 4, dann alle 0,5 s weitere 4 darin | Mindestens 15 s |
| [[Magma]] | Wie Feuer berühren, solange du ohne Schleichen darauf stehst | Mindestens 4 s |

- Lava bremst dich außerdem auf 30 % deines Tempos.
- Wasser löscht das Feuer, ebenso Regen auf deinen Kopf unter freiem Himmel. Beides hilft nicht, solange du noch in Lava stehst.
- Rüstung mildert Feuer- und Lavaschaden.
- Ein [[FireResistancePotion]] macht dich gegen Feuer, Lava und Magma immun.

## Die Leere

Ein Sturz unter **Y -114** — 50 Blöcke unter dem Grund der Welt — tötet dich im Überlebensmodus sofort, egal wie viel Leben oder Rüstung du hast. Im Kreativmodus wirst du einfach zum Weltspawn zurückgebracht.

## Tod

Der Todesbildschirm nennt, was dich getötet hat:

| Ursache | Meldung |
|---|---|
| Ein Sturz | Du bist zu hart aufgeschlagen |
| Ein Sturz binnen 3 s nach dem Treffer einer Kreatur | Von einem Vorsprung gestoßen: … |
| Eine Kreatur | Erwischt von: … |
| Ein Pfeil | … hat dich erschossen, oder Ein Pfeil hat dich erwischt |
| Feuer oder Brand | Du bist in Flammen aufgegangen |
| Lava | Du wolltest in Lava schwimmen |
| Keine Luft | Dir ist die Luft ausgegangen |
| Keine Nahrung | Du bist verhungert |
| Die Leere | Du bist aus der Welt gefallen |

Gift allein tötet nie: Es stoppt bei 1 Lebenspunkt.

### Was du fallen lässt

- Alles, was du getragen hast: jeden Inventarplatz, deine Rüstung, das Herstellungsraster und den Stapel am Zeiger. Es liegt **5 Minuten** lang an deinem Todesort und verschwindet dann.
- Deine gesamte Erfahrung geht verloren. Eine Kugel mit der **Hälfte davon** — höchstens 400 Punkte — bleibt an deinem Todesort zurück.
- Dein Todesort wird als Wegpunkt auf deiner Karte markiert.
- Im Kreativmodus fällt nichts herunter.

## Wiedereinstieg und Schlafsack

Du kehrst mit vollem Leben, voller Nahrung, 5 Sättigung und voller Luft zurück, brennst nicht mehr und trägst keine Statuseffekte.

Du steigst an deinem [[Bedroll]] wieder ein, falls du einen benutzt hast, sonst am Weltspawn. Ein Schlafsack ist ein zwei Blöcke langes Bett, das Kissen von dir weg. Ihn bei Tag oder Nacht zu benutzen legt ihn als deinen Wiedereinstiegspunkt fest („Wiedereinstiegspunkt gesetzt“). Wurde er seither zerstört, kehrst du zum Weltspawn zurück und erfährst davon.

Nachts oder bei Gewitter legt dich ein Schlafsack auch hinein, sofern kein Monster in der Nähe ist und kein anderer Spieler darin schläft, und der Bildschirm blendet beim Einschlafen schwarz aus. Spring oder schleich, um vor dem Morgen aufzustehen; Schaden weckt dich ebenfalls. Sobald alle lebenden Spieler online schlafen, springt die Zeit zum Sonnenaufgang, das Gewitter verzieht sich, und alle stehen neben ihrem Bett auf. Eine durchschlafene Nacht zählt nicht für den Erfolg „Noch da im Morgengrauen“.

## Tipps

- Halte deine Nahrung vor einem Kampf bei 18 oder darüber, sonst heilst du zwischen Schlägen nicht.
- Gebratenes Fleisch sättigt weit besser als rohes: Gar es in einem [[page:smelting|Ofen]].
- Gieß Wasser in einen tiefen Schacht hinab oder steig eine Leiter hinunter, statt zu springen. Siehe auch [[guide:combat|Kampf]] für Rüstung und [[guide:depths|die Tiefen]] für die Lavaseen.

module: rustcraft:disasters
# Naturkatastrophen

Drei Katastrophen können die Welt treffen: ein Tornado, ein Vulkanausbruch und ein Tsunami. Sie verwüsten das Land wirklich, und ihre Spuren bleiben: eine Schneise entwurzelter Bäume, ein neuer Berg, ein Sandstrand weit im Landesinneren. Vorerst ruft sie nur ein Operator mit */disaster* herbei.

## Eine Katastrophe auslösen

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: löst eine vor dir aus. Ein Tornado bildet sich etwa 140 Blöcke entfernt, ein Vulkan etwa 120.
- *[Stärke]*: von 1 bis 5, standardmäßig 3. Die Stärke eines Tornados ist seine Stufe, EF1 bis EF5.
- *[Entfernung]*: wie weit voraus, in Blöcken.
- *[Sekunden]*: startet sie entsprechend viele Sekunden fortgeschritten, um sofort eine spätere Phase zu sehen.
- */disaster list*: zeigt, was wütet, wie weit es fortgeschritten und wie weit es entfernt ist.
- */disaster stop*: beendet alle Katastrophen sofort. Die Lava kühlt ab, das Meer kehrt auf seinen Stand zurück, und was zerstört wurde, bleibt zerstört.

Höchstens drei wüten gleichzeitig. Eine Leiste oben am Bildschirm nennt die nächste. Eine Welt ohne das Katastrophen-Modul lehnt den Befehl ab.

## Jede in fünf Akten

Jede Katastrophe durchläuft ein Vorzeichen, ein Anschwellen, einen Höhepunkt, ein Abflauen und eine Narbe als Nachwirkung. Der Himmel verdunkelt sich darüber, der Boden bebt in der Nähe, und du hörst sie schon von Weitem kommen.

## Der Tornado

- Das Vorzeichen: Die Wolken senken sich und beginnen sich über der Stelle zu drehen, an der er sich bildet.
- Er setzt auf und zieht zurück in Richtung deines Standorts, an dir vorbei.
- Der Wind reißt weg, was er erreicht, das Schwächste zuerst: Laub, Pflanzen und Glas, dann Holz und Erde. Bei EF4 und EF5 trägt er auch Stein ab. Auf seinem Weg fegt er das Gras vom Boden.
- Was er losreißt, wirbelt um den Trichter und fällt weiter entfernt als Blockhaufen wieder herab.
- Er zieht Spieler und Mobs in seinen Kern und schleudert sie hoch. Bleib aus seinem Weg.

## Der Ausbruch

- Das Vorzeichen: Der Boden grollt, und Magmarisse glühen dort auf, wo der Vulkan entstehen wird.
- Eine Explosion öffnet den Schlot und schleudert Blöcke, dann wächst der Berg aus Basalt und [[Cinder|Schlacke]] empor, mit einem Krater an der Spitze.
- Auf dem Höhepunkt steigt eine Aschesäule auf, Blitze zucken darin, Magmabomben regnen herab, und Lavaströme fließen die Hänge hinunter. Lava, die auf Wasser trifft, wird zu Obsidian.
- Pyroklastische Ströme rasen den Kegel hinab: Sie verbrennen Laub, verkohlen Stämme zu [[CharredLog|verkohlten Stämmen]], entzünden Brennbares und verbrennen jeden, den sie erreichen.
- [[VolcanicAsh|Vulkanasche]] regnet über das umliegende Land und bleibt darauf liegen.
- In der Narbe verkrustet die Lava zu Basalt. Der neue Berg bleibt stehen.

## Der Tsunami

- Er braucht das offene Meer: mindestens 6 Blöcke tief über 32 Blöcke, im Umkreis von 300 Blöcken. Er sucht zuerst vor dir, dann ringsum. Ohne offenes Meer wird er abgelehnt.
- Das Vorzeichen: Das Meer zieht sich zurück. Der Meeresboden liegt frei, Wracks und Boote auf dem Sand.
- Dann rollt die Welle an Land. Sie läuft die Täler hinauf, umströmt Hügel und bricht, was sie erreicht: Je schneller und tiefer das Wasser, desto mehr zerstört es. Holz treibt mit ihr fort.
- In der Welle schwimmst du, kannst ertrinken, und die Strömung reißt dich mit.
- Der Rückstrom zieht das Wasser zurück ins Meer. In seiner Narbe bedeckt Sand den überfluteten Boden, und Wasser bleibt in tief genug gelegenen Senken zurück.

## Was verschont bleibt

- Grundgestein und Blöcke, die keine Explosion zerstört.
- Alles, wenn die Regel *blast_breaking* aus ist: Die Katastrophen zerstören dann nichts, auch wenn der Vulkan weiter wächst.
- Zerstörte Truhen und andere Behälter lassen ihren Inhalt fallen.

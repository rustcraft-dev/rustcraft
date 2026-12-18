module: rustcraft:portals
# Portalkanone

Die [[PortalGun|Portalkanone]] öffnet zwei Portale, ein blaues und ein orangenes: Geh in das eine hinein, und du kommst mit deinem Schwung aus dem anderen heraus — und siehst durch sie hindurch. Die Angriffstaste schießt das blaue Portal, die Benutzen-Taste das orangene.

{{recipe PortalGun}}

## Wo sich ein Portal öffnet

Ein Portal ist 2 Blöcke breit und 3 hoch, an einer Wand, einem Boden oder einer Decke. Seine 6 Wandfelder müssen volle feste Blöcke sein (kein Glas, kein Laub und keine portalfeste Verkleidung), und die 6 Felder davor müssen frei von Festem sein. Ändert sich seine Wand, schließt sich das Portal. Ein erneuter Schuss derselben Farbe versetzt ihr Portal.

## Nah- und Fernschüsse

- **Nah**: Ein Block innerhalb von 128 Blöcken wird sofort getroffen, wie du zielst.
- **Fern**: Über 128 Blöcke hinaus fliegt der Schuss weiter — je nach Strecke 0,4 bis 4 Sekunden — bis zu allem, was du siehst: ein Berg am Horizont, ein Planet am Himmel, die Erde vom Mond aus gesehen. Hat ein Portal an der getroffenen Fläche keinen Platz, rastet es am nächsten Boden oder der nächsten Wand im Umkreis von 8 Blöcken ein. Der anvisierte Block wird so weit umrahmt, wie die Welt um dich geladen ist.
- Öffnet ein Fernschuss kein Portal, nennt eine Zeile über der Schnellleiste den Grund: in der Sonne verglüht, kein Platz, die Welt dort war nicht bereit, der Ort ist geschützt oder die Kanone hatte keine Ladung.

## Ladungen

Im Überlebensmodus kostet jeder Fernschuss eine Ladung der Kanone; Nahschüsse sind kostenlos, und im Kreativmodus jeder Schuss.

- Die Kanone fasst 8 Ladungen, angezeigt durch den Balken unter ihr im Platz und in ihrem Tooltip. Eine frisch gebaute Kanone ist leer.
- Zum Aufladen schieß mit ihr in Handreichweite auf eine [[Battery|Batterie]]: Die Kanone dockt an, nimmt so viele Ladungen, wie die Batterie bezahlen kann — 50 kJ pro Ladung —, und öffnet dort kein Portal. Eine volle Batterie füllt eine leere Kanone. Siehe [[guide:electricity|Elektrizität]] zum Laden von Batterien.
- Die Ladungen bleiben auf der Kanone, wohin sie auch kommt, und werden mit ihr gespeichert.

## Zwischen Welten

Ein Portal kann in einer anderen Welt stehen als sein Zwilling: auf einem Planeten und auf der Erde, auf dem Mond und auf den Planeten seines Himmels. Durch es hindurch siehst du diese Welt, wie sie dort ist — ihren Himmel, ihre Sonne und ihre Nacht — und gehst in sie hinein, unter ihr Gewicht und ihre Luft. Auch Mobs und fallengelassene Gegenstände gehen hindurch; Fahrzeuge halten an der Portalwand. Der Boden um deine Portale bleibt geladen, solange du weg bist.

## Gut zu wissen

- Ein Fernschuss eines Spielers ohne Operatorrechte öffnet kein Portal innerhalb von 16 Blöcken um den Spawn eines Servers.
- Ein Spiel, in dem Spieler nur in ihren Zonen bauen dürfen, beschränkt auch ihre Fernschüsse dorthin.
- Wie weit Fernschüsse reichen, regelt *portal_gun_reach* von */gamerule* (0 als Standard für unbegrenzt; 128 für nur Nahschüsse) in den [[guide:commands|Befehlen]]. Die Spiele des offiziellen Netzwerks halten die Kanone nah, sofern das Spiel nichts anderes sagt.

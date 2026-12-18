module: rustcraft:villages
# Dorfbewohner und Handel

Jedes Dorf hat Dorfbewohner in acht Berufen: Bauern, Schmiede, Kartografen, Fischer, Schäfer, Bibliothekare, Heiler und Steinmetze. Sie kaufen, wovon du reichlich hast, gegen [[Coin|Münzen]] und verkaufen Nahrung, Werkzeuge, Rüstung, Wolle, Bücher, Tränke, Stein und den Weg zum nächsten Dungeon.

## So handelst du

- Benutze einen Dorfbewohner (Rechtsklick), um seine Angebote zu öffnen.
- Ein Handel nimmt den Preis aus deinem Inventar und gibt dir die Ware. Kannst du nicht zahlen, wird er abgelehnt.
- Das Handelsfenster schließt sich, sobald du dich mehr als **5 Blöcke** entfernst.
- Dein erster Handel bringt dir den Erfolg [[page:achievements|Ein fairer Preis]].

### Münzen

Münzen sind das einzige Geld, und nichts stellt sie her. Verdien sie durch Verkäufe an Dorfbewohner oder finde sie: Truhen in Schiffswracks enthalten in der Hälfte der Fälle 2 bis 9, vergrabene Schatztruhen 8 bis 24, und ein Angelschatz kann 4 Münzen sein. Siehe [[guide:structures|Bauwerke]] und [[guide:fishing|Angeln]].

### Vorrat und Nachschub

Jedes Angebot hat einen Vorrat: wie oft ein Dorfbewohner es pro Tag macht. Ist er aufgebraucht, wartet das Angebot. Jeder Dorfbewohner füllt alle Angebote **bei Sonnenaufgang** wieder auf. Der Vorrat zählt pro Dorfbewohner — zwei Schmiede verkaufen also doppelt so viele Schwerter.

### Stufen

Mit jedem Handel gewinnt ein Dorfbewohner Erfahrung — mehr bei Angeboten höherer Stufen — und steigt auf von **Neuling** über Lehrling, Geselle und Experte bis **Meister**. Jede Stufe schaltet ihre Angebote frei: Das Handelsfenster zeigt Stufe und Erfahrung des Dorfbewohners sowie die noch gesperrten Angebote. Die Reihenfolge der Angebote unten entspricht ihren Stufen.

## Die Angebote

{{table trading.offers | Du gibst | Du bekommst | Pro Tag | Weg zum nächsten Dungeon}}

### Weg zu einem Dungeon

Das letzte Angebot des Kartografen gibt keinen Gegenstand: Es nennt dir im Chat den nächsten Dungeon beliebiger Art (Ruine, Krypta oder Heiligtum), gesucht im Umkreis von 2048 Blöcken. Die Antwort nennt Art, Entfernung, eine der acht Himmelsrichtungen und bei Krypten und Heiligtümern, wie viele Blöcke höher oder tiefer. Zum Beispiel: *„Der nächste Dungeon ist eine Krypta, 100 Blöcke im Norden, 40 Blöcke tiefer“*.

In einer Welt ohne Dungeons lautet die Antwort *„In dieser Welt ist kein Dungeon bekannt“*. Mehr über Dungeons steht unter [[guide:structures|Bauwerke]].

## Dorfbewohner

- Tagsüber geht ein Dorfbewohner rund um sein Haus umher und ruht zwischendurch. **Nachts geht er hinein und bleibt dort.** Er geht durch Türen und bleibt stehen, während er handelt.
- Nichts verletzt einen Dorfbewohner: Schläge, Pfeile und Wurftränke tun ihm nichts. Feinde ignorieren Dorfbewohner und jagen nur Spieler.

### Berufe und Arbeitsplätze

Jedes kleine oder große Haus eines Dorfes bekommt einen darin geborenen Dorfbewohner samt seinem Arbeitsplatz. Die Berufe wechseln der Reihe nach in der Baureihenfolge der Häuser. Jeder hat seinen Arbeitsplatz: der Komposter des Bauern, die Schmiedebank des Schmieds, der Kartentisch des Kartografen, die Fischräucherei des Fischers, der Webstuhl des Schäfers, das Lesepult des Bibliothekars, der Heilmitteltisch des Heilers und die Steinsäge des Steinmetzes. Andere Gebäude wie Schmiede, Kornspeicher oder Felder haben keinen Dorfbewohner.

### Ein wachsendes Dorf

Tagsüber bekommen zwei Dorfbewohner nahe beieinander ein Kind, wenn ein Bett in ihrem Dorf keinen Bewohner hat — höchstens einmal alle zwei Tage pro Dorfbewohner. Das Kind wird erwachsen neben dem freien Bett geboren und übernimmt den Beruf eines freien Arbeitsplatzes im Dorf, sonst den eines Elternteils. Bau Betten und Arbeitsplätze in einem Dorf, und es wächst.

## Die Auftragstafel

Am Brunnen jedes Dorfes steht eine Auftragstafel. Benutze sie (Rechtsklick), um die drei heutigen Aufträge zu lesen, erfüllte abzugeben und dein Ansehen zu sehen. Nimm einen Auftrag an der Tafel mit **/orders take <Nummer>** an; **/orders** listet deine Aufträge, und **/orders drop <Nummer>** verwirft einen. Du trägst höchstens drei gleichzeitig.

- **Liefern**: Bring die Waren zur Tafel, die sie entgegennimmt.
- **Besiegen**: Besiege Kreaturen einer Art, nachdem der Auftrag angenommen wurde.
- **Erkunden**: Geh zu einem Ort und komm zurück. Der Chat meldet dir, sobald du dort warst.

Ein Auftrag bezahlt Münzen und **Ansehen**. Bei 15 Ansehen, dann bei 40, hängen die Tafeln größere und besser bezahlte Aufträge aus.

# Claude: Freunde, Einstellungen und Kosten

Wer in deiner Welt mit Claude reden darf, was es von selbst tut, was es sich merkt und was es kostet. Zum Einstieg siehe [[guide:claude|Claude]].

## Freunde

In einer Welt, die für Freunde offen ist, bleibt Claude deins. In der Seitenleiste mit den Threads gibst du jedem Freund ein Recht:

| Recht | Was Claude für ihn tut |
|---|---|
| Kein Recht | Nichts: Er erfährt, dass er dich fragen soll |
| Lesen | Antwortet ihm und sieht sich die Welt an |
| Vorschlagen | Zeigt auch Hologramme, die nur du annimmst |
| Bauen | Baut auch für ihn |

Jeder Freund hat außerdem ein Kontingent: standardmäßig 10 Nachrichten pro Stunde und 1 Dollar pro Tag. Rechte und Kontingente bleiben bei der Welt. Freunde tippen */claude* und ihre Nachricht und lesen die Antwort im Chat. Egal, welches Recht sie haben: Claude bewegt dich nie für sie und führt keinen Operatorbefehl für sie aus.

## Was es von selbst sagt

Sobald du in einer Sitzung mit Claude geredet hast:

- warnt dich das Spiel, wenn die Nacht bald hereinbricht oder du schwer verletzt bist, höchstens alle 5 Minuten;
- kann Claude dir sagen, dass eine feindliche Kreatur nahe deiner Basis ist, dass neben dir ein seltenes Erz frei liegt oder dass ein Freund beigetreten ist, höchstens alle 30 Minuten.

Es handelt nie wegen einer Warnung. „Warn mich nicht mehr vor der Nacht“ stellt eine Art davon ab.

## Routinen

Eine Routine ist etwas, das Claude tut, wenn es so weit ist: „zünde jeden Abend die Fackeln rund um die Basis an“. Sie gilt auch in späteren Sitzungen und startet Claude bei Bedarf von selbst, was ein wenig kostet. Bitte Claude, sie zu vergessen, wenn du sie nicht mehr willst.

## Was es sich merkt

Claude führt zu jeder Welt ein Gedächtnis: die Orte, die du benennst, deinen Geschmack, die laufende Arbeit und was seine Agenten gebaut haben. Öffnest du die Welt wieder, geht das Gespräch dort weiter, wo es aufgehört hat, und ein mittendrin gestoppter Agent kann weitermachen.

Das Gedächtnis ist eine Datei, die du lesen und bearbeiten kannst: *saves/<world>/claude/memory.md*. Daneben enthält *skills/* die Skripte, die gut funktioniert haben; seine Agenten benutzen sie wieder.

## Was es kostet

Claude arbeitet über dein eigenes Claude Code und nutzt dessen Konto. Unter dem Titel jedes Threads zeigt die Seitenleiste seine Tokens und eine Schätzung seiner Kosten in Dollar. Um weniger auszugeben:

- sag genau, was du willst und wo: Der Stab hilft dabei;
- bitte vor einem großen Bau um einen Vorschlag;
- stopp in der Seitenleiste einen Thread, den du nicht mehr brauchst;
- wähl leichtere Modelle oder schalte den Prüfer aus, in den Einstellungen unten.

## Die Einstellungsdatei

*agent/claude.json* im Spielordner wird bei jedem Start eines Threads gelesen:

| Name | Standard | Was es einstellt |
|---|---|---|
| *models* | siehe Datei | Das Modell von Claude, der Agenten und des Prüfers |
| *inspection* | *true* | Ob sich ein Prüfer die großen Bauten ansieht |
| *inspect_from* | *500* | Ab wie vielen Blöcken ein Bau geprüft wird |
| *direct_cells* | *256* | Der größte Bau, den Claude selbst setzt; 0 gibt jeden Bau an einen Agenten |
| *initiative* | *true* | Ob es dich warnen darf |
| *watch_minutes* | *30* | Wie viele Minuten mindestens zwischen zwei Warnungen von Claude liegen |
| *routines* | *true* | Ob die Routinen laufen |

Der Funke über deiner Schulter, die kleinen Baumeister und die Lichtstrahlen sind nur Zierde: **Einstellungen**, **Oberfläche**, „Claude in der Welt“ blendet sie aus.

## Was gesendet wird

Was du Claude schreibst und was es von der Welt sieht, um dir zu antworten, geht über Claude Code an Anthropic, genau wie wenn du Claude Code selbst benutzt.

Davon abgesehen kann **Einstellungen**, **Daten**, „Claude-Berichte“ den Machern von rustcraft den Verlauf deiner Anfragen senden, um Claude im Spiel zu verbessern: was du geschrieben hast, was es geantwortet und getan hat und was es gekostet hat. Das ist aus, bis du es einschaltest. Die Nachrichten deiner Freunde und der Chat zwischen Spielern werden nie gesendet, und die Berichte werden nach 30 Tagen gelöscht.

## Andere Programme

*/agent on* lässt ein anderes Programm auf deinem Computer, etwa einen eigenen KI-Agenten, in deiner Welt als du handeln, während du spielst. */agent off* oder das Verlassen der Welt schaltet es aus. Siehe [[guide:commands|Befehle]].

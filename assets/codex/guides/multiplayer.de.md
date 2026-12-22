# Mehrspieler

Es gibt vier Wege, mit anderen zu spielen. Sie unterscheiden sich darin, auf welcher Maschine die Welt läuft:

| Spielweise | Wo die Welt läuft | Wie andere beitreten |
|---|---|---|
| **Meine Welt für Freunde öffnen** | Dein Computer | Ein Code |
| **Server** | Die Maschine des Betreibers | Eine Adresse |
| **Realm** | rustcrafts Server, für dich und deine Mitglieder | Der Besitzer fügt dich hinzu |
| **Offizieller Server** | rustcrafts Server, für alle | Ein Klick |

Alle außer dem ersten erreichst du über **Mehrspieler** im Hauptmenü, mit zwei Tabs: *Server* und *Realms*. Offene Server brauchen kein Konto; die anderen drei brauchen ein rustcraft-Konto.

## Dein Name und Skin

Ohne Konto spielst du als Player, und deine Einzelspielerwelten behalten Inventar und Position, egal ob du angemeldet bist oder nicht. Angemeldet sehen andere Spieler deinen Kontonamen. Die Schaltfläche mit deinem Namen im Hauptmenü öffnet dein Konto.

Über **Skin** unter der Figur im Hauptmenü wählst du einen der mitgelieferten Skins; zum Wechseln brauchst du ein Konto. Für einen eigenen ziehst du eine 64×64-PNG-Datei auf das Fenster, während der Skin-Bildschirm offen ist. Andere Spieler sehen deinen Skin — auch einen importierten.

## Einem Server beitreten

1. Öffne **Mehrspieler** und dann den Tab *Server*.
2. Drück **Server hinzufügen** (Strg+N), gib ihm einen Namen und seine Adresse: einen Hostnamen oder eine IPv4-Adresse, mit oder ohne Port, etwa play.example.com oder 10.0.0.2:8000. Ohne Port wird 8000 genutzt.
3. Wähle den Server aus und drück **Beitreten** (Enter).

Jeder Server zeigt seinen Status: *Online* mit Spielerzahl (etwa 3 / 20) und Latenz, *Offline*, *Unbekannter Host*, *Falsche Adresse* oder *Inkompatibel* (andere Spielversion). Ein als Offline angezeigter Server ist manchmal trotzdem erreichbar, wenn er nur seinen Status-Port verbirgt. Mit Pfeil hoch und runter wählst du einen Server, Entf entfernt ihn, F5 aktualisiert die Liste, und Esc geht zurück.

Server sind nur über IPv4 erreichbar.

### Wenn der Beitritt fehlschlägt

| Meldung | Was zu tun ist |
|---|---|
| „…“ ist nicht erreichbar | Der Server hat innerhalb von 10 Sekunden nicht geantwortet. Prüf, ob er läuft und beide UDP-Ports offen sind. |
| „…“ läuft auf einer anderen Version | Tritt mit derselben rustcraft-Version wie der Server bei. |
| „…“ ist voll | Der Server hat keinen Platz für weitere Spieler. Versuch es später nochmal. |
| „…“ hat dich abgewiesen | Meist spielt schon jemand unter deinem Namen auf dem Server: Melde dich bei deinem Konto an oder versuch es später nochmal. |
| Dein Name wird nicht akzeptiert | Der Server hat den Namen abgelehnt, unter dem du spielst. |
| Verbindung zu „…“ verloren, „…“ wurde beendet | Der Server antwortet nicht mehr oder wurde heruntergefahren. |
| Von „…“ getrennt | Der Server hat dich abgewiesen und nennt den Grund: rausgeworfen, gebannt oder nicht auf der Whitelist. |

## Konten

Für Einzelspieler oder offene Server brauchst du kein Konto. Das Spiel fragt nur danach, wenn etwas es verlangt: Beitritt zum offiziellen Server oder einem geschützten Server, Öffnen der Freundesliste oder Wechseln des Skins. Das Kontofenster meldet dich an oder erstellt das Konto und führt dann deine Aktion aus. Du öffnest es auch über deinen Namen im Hauptmenü:

- **Konto erstellen**: ein Benutzername mit 3 bis 20 Buchstaben, Ziffern oder _ und ein Passwort mit mindestens 10 Zeichen. Danach zeigt das Spiel **einmalig einen Wiederherstellungscode**. Schreib ihn auf: Nur damit kommst du zurück in dein Konto, falls du dein Passwort vergisst.
- **Anmelden**: Eine Sitzung hält 90 Tage nach der letzten Nutzung. Der Launcher und rustcraft.dev nutzen dasselbe Konto.
- **Passwort vergessen?**: Benutzername, Wiederherstellungscode und neues Passwort.
- **Abmelden** im selben Fenster.

Auf einem offenen Server bist du angemeldet und abgemeldet jeweils ein eigener Spieler mit eigenem Inventar und eigener Position.

## Freunde einladen

Eine Einzelspielerwelt nimmt bis zu 4 Freunde auf — auch wenn keiner von euch einen Port öffnen kann, etwa über Mobilfunk (4G).

- Öffne im Spielmenü deiner Welt **Freunde** und schalte **Meine Welt für Freunde öffnen** ein: Das erzeugt einen Code wie K7Q-4PM, den **Code kopieren** kopiert. Schaltest du es aus oder verlässt die Welt, endet die Einladung.
- Deine Freunde klicken auf dem Mehrspieler-Bildschirm auf **Einem Freund beitreten** und geben den Code ein.
- Die Welt bleibt auf deinem Computer: Sie ist nur da, solange du spielst. Jeder mit dem Code kann beitreten, gib ihn also nur an Freunde weiter.

## Realms

Ein Realm ist eine Welt, die rustcraft für dich und deine Mitglieder betreibt: Sie ist auch da, wenn du weg bist. Angemeldet listet der Tab *Realms* alle Realms, die dir gehören oder in denen du Mitglied bist. Du brauchst weder einen eigenen Server noch einen offenen Port.

- **Beitreten** startet ein angehaltenes Realm, wartet bis zu einer Minute und verbindet dich. Jedes Mitglied kann ein Realm starten.
- Nur der Besitzer, Operatoren und Mitglieder können beitreten. Der Besitzer fügt Spieler per Benutzernamen hinzu (**Mitglieder**), macht sie zu Operatoren oder wieder zu Mitgliedern und entfernt sie.
- **Realm erstellen** (Name, optionaler Seed, Spielmodus, Schwierigkeit, Welttyp) steht nur Konten mit dieser Berechtigung offen; frag den Betreiber der rustcraft-Server.
- **Stoppen** speichert und hält das Realm an. **Löschen** entfernt es aus deiner Liste; seine Dateien werden 30 Tage aufbewahrt.
- Ein Realm, auf dem 10 Minuten niemand spielt, speichert und stoppt von selbst. rustcraft betreibt 3 Realms gleichzeitig: Sind alle belegt, versuch es später nochmal.

## Der offizielle Server

Der **Offizielle Server** ganz oben im Tab *Server* ist der öffentliche Minispiel-Server: Melde dich zuerst bei deinem rustcraft-Konto an. Du landest in **Le Brasier**, einer grünen Insel über den Wolken; Sprungfelder tragen dich zur Insel jedes Spiels und zurück, über der sein Name schwebt. Jede Insel trägt das Portal ihres Spiels, und ihr Gastgeber zeigt per Rechtsklick die Spielkarte. Geh durch ein Portal oder tippe */play <Spiel>*.

**Mit einem Freund.** Tippe */party invite <Name>*; dein Freund tippt */party accept*. Wer eingeladen hat, führt an: Geht der Anführer durch ein Portal, folgt die ganze Gruppe ins selbe Spiel. Im Warteraum überspringt */start* von allen den Countdown, und **Nochmal spielen** auf den Ergebnissen hält euch zusammen.

**Dein Profil.** Drück **J** oder tippe */profile*: deine Stufe, deine Splitter und deine Rekorde.

**KI-Spieler.** Sind wenige Leute online, füllen manchmal KI-gesteuerte Spieler die Runden und beleben Le Brasier. Sie erhalten keine Belohnungen und erscheinen in keiner Rangliste; deine eigenen Belohnungen ändern sich nicht.

| Spiel | Zu zweit |
|---|---|
| Replik | Kopiere fünf Modelle auf deinem eigenen Feld; die beste Summe gewinnt. |
| Die Wand | Weiche den Wänden Seite an Seite aus; zwei gewonnene Runden holen das Spiel. |
| Einsturz | Bleib drei Runden lang auf Schneeböden stehen, die unter deinen Füßen bröckeln. |
| Das Labyrinth | Renn die Strecke gegen den Geist des anderen. |
| Der Pass | Bau über die Leere und spring ins Tor des anderen; wer zuerst 5 hat. |
| Der Käfig | Wirf den anderen raus oder halte die Mitte; Best of 7 Runden. |
| Der Abstieg | Steigt gemeinsam in den Abgrund hinab und klettert mit der Beute zurück. |
| Bed Wars | Schütz dein Bett, kauf bei deinem Händler ein, bau hinüber und zerstör ihres; ein Duell Basis gegen Basis. |
| Skyblock | Lass deine Insel aus einem L aus Gras über der Leere wachsen: Bruchstein vom Generator, Herausforderungen und Himmelsaufträge; die höchste Stufe gewinnt. |

## Einen eigenen Server betreiben

Das Release-Archiv für Windows und Linux enthält Spiel und dedizierten Server nebeneinander: bin/rustcraft-server (bin\rustcraft-server.exe unter Windows). Lass den Ordner data neben bin. Starte ihn im Terminal:

**rustcraft-server --world survival --op DeinName**

Die Option --op macht dich zum ersten Operator. Öffne dann **zwei UDP-Ports** in der Firewall und leite sie im Router weiter: den Spiel-Port (standardmäßig 8000) und den nächsten (8001), der der Serverliste antwortet. Spieler treten über deine Adresse und den Spiel-Port bei.

Mit Strg+C stoppst du den Server: Er speichert Welt und Spieler und beendet sich. Die Welt wird außerdem alle 60 Sekunden und beim Verlassen eines Spielers gespeichert.

### Server-Optionen

rustcraft-server --help listet alle Optionen auf. Seed, Welttyp, Spielmodus und Schwierigkeit gelten nur beim Erstellen einer Welt: Eine bestehende Welt behält ihre Einstellungen.

| Option | Standard | Bedeutung |
|---|---|---|
| --port <Port> | 8000 | Der UDP-Port des Spiels. Die Serverliste fragt den Status auf Port + 1 ab. |
| --world <Name> | default | Die Welt aus saves/<Name>, wird neu erstellt, falls sie nicht existiert. |
| --seed <Zahl> | zufällig | Der Seed einer neuen Welt. |
| --world-type <Typ> | default | Für eine neue Welt: default, large-biomes, archipelago oder single-biome. |
| --biome <Schlüssel> | | Das Biom einer Welt mit nur einem Biom, etwa plains. |
| --game-mode <Modus> | survival | Der Spielmodus für Spieler einer neuen Welt: survival oder creative. |
| --difficulty <Stufe> | normal | Für eine neue Welt: peaceful, easy, normal oder hard. |
| --max-players <Anzahl> | 64 | Höchste gleichzeitige Spielerzahl, von 1 bis 64. |
| --max-render-distance <Chunks> | 64 | Größte Sichtweite, die ein Spieler anfordern darf. Hohe Werte kosten Serverspeicher. |
| --op <Name> | | Macht diesen Spieler schon vor dem Start zum Operator. Mehrfach nutzbar. |
| --auth <Modus> | offline | offline nimmt jeden unter seinem gewählten Namen an; hub nur Spieler mit angemeldetem rustcraft-Konto. |
| --public-address <Host[:Port]> | | Die Adresse, die Spieler zum Beitreten eingeben. Nötig bei --auth hub. |
| --game-folder-path <Pfad> | siehe unten | Wo der Server Spielstände und Listen ablegt. |

Im Spielordner liegen Spielstände und Listen. Standardmäßig ist das ~/.local/share/rustcraft unter Linux, %APPDATA%\rustcraft unter Windows und ~/Library/Application Support/rustcraft unter macOS. Jede Welt ist ein Ordner unter saves/.

### Mit Docker

Jedes Release bringt ein Server-Image mit. Die Welt liegt im Volume:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

Argumente hinter dem Image-Namen ersetzen die Standards --world world --port 8000, etwa --world survival --seed 42 --max-players 8 --op Alice. Die Logs erscheinen in docker logs, und docker stop speichert die Welt vor dem Beenden.

## Operatoren und Rechte

Auf einem dedizierten Server ist jeder Befehl für Operatoren, auch die der Mods, außer denen, die allen offenstehen: /list, /report, /orders und die des offiziellen Servers. Alle anderen erhalten „Du musst Operator sein, um /… zu benutzen“. Im Einzelspieler bist du immer Operator. Die Befehle stehen auf der [[guide:commands|Befehlsseite]].

- /op <Spieler> und /deop <Spieler> machen einen Spieler zum Operator oder entziehen die Rechte.
- /kick <Spieler> [Grund] trennt einen Spieler und zeigt ihm den Grund. /ban <Spieler> [Grund] weist ihn außerdem dauerhaft ab bis /pardon <Spieler>.
- /whitelist on lässt nur Spieler auf der Whitelist und Operatoren herein. /whitelist add, remove und list verwalten sie; /whitelist off öffnet wieder für alle.

Namen werden ohne Groß-/Kleinschreibung verglichen. Ein Name mit Leerzeichen steht in Anführungszeichen: /kick "Bad Guy". Der Server speichert die Listen im Spielordner als ops.ron, banned.ron und whitelist.ron. Du kannst jemanden auch zum Operator machen, indem du ["Name"] in ops.ron schreibst, während der Server gestoppt ist.

Auf einem Server mit --auth hub speichern die Listen Konten statt Namen: Ein Operator bleibt es auch nach einer Namensänderung. Auf einem **Realm** verwaltet der Besitzer Mitglieder und Operatoren im Tab Realms; dort antworten /op, /deop, /ban, /pardon und /whitelist entsprechend. /kick funktioniert weiter.

## Was Spieler teilen

- **Zeit und Wetter** sind für alle gleich. /time und /weather ändern sie für den ganzen Server.
- **Die Schwierigkeit** gehört zur Welt.
- **Der Spielmodus** gehört jedem Spieler einzeln: /gamemode ändert nur deinen eigenen. Neue Spieler starten im Modus der Welt.
- **Schlafen**: Eine Nacht wird erst übersprungen, wenn alle lebenden Spieler online (abgesehen von Zuschauern eines Minispiels) gleichzeitig in einem [[Bedroll]] schlafen; der Chat zählt die Schlafenden, und jeder kann durch Springen oder Schleichen vor dem Morgen aufstehen. Jeder Spieler hat seinen eigenen Wiedereinstiegspunkt.
- **Inventar, Position, Erfahrung und Erfolge** gehören jedem Spieler einzeln und werden unter seinem Namen (oder Konto auf einem Server mit Kontopflicht) gespeichert.
- **Gegen andere Spieler kämpfen**: Schläge, Pfeile, Armbrustbolzen und Wurfäxte verletzen andere Spieler, außer wenn die Weltregel *pvp* aus ist (standardmäßig ist sie an).
- **Chat**: Drück T, tipp und drück Enter. Alle Spieler online lesen mit; Antworten auf Befehle sieht nur, wer sie eingegeben hat.

Jeder Spieler wählt eine Sichtweite von 1 bis 64 Chunks unter Einstellungen > Grafik oder mit O und P. Ein Server darf weniger gewähren, bis zu seinem --max-render-distance, was der Grafik-Tab anzeigt.

## Discord

Der offizielle Discord-Server ist nur einen Klick entfernt, über den Link *discord* unten im Hauptmenü. Solange Discord auf deinem Computer offen ist, zeigt dein Profil dort, dass du rustcraft spielst und ob du in den Menüs, im Einzelspieler, im Mehrspieler oder auf dem offiziellen Server bist. Um das zu verbergen: **Einstellungen**, **Oberfläche**, „Discord-Status“.

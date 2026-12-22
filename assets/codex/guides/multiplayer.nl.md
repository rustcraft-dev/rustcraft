# Multiplayer

Er zijn vier manieren om met anderen te spelen. Het verschil zit in de machine waarop de wereld draait:

| Manier van spelen | Waar de wereld draait | Hoe anderen meedoen |
|---|---|---|
| **Mijn wereld openen voor vrienden** | Jouw computer | Een code |
| **Server** | De machine van wie hem beheert | Een adres |
| **Realm** | De machines van rustcraft, voor jou en je leden | De eigenaar voegt je toe |
| **Officiële server** | De machines van rustcraft, voor iedereen | Eén klik |

Op de eerste na bereik je ze allemaal via **Multiplayer** in het hoofdmenu, dat twee tabbladen heeft: *Servers* en *Realms*. Voor servers die iedereen toelaten heb je geen account nodig; voor de drie andere wel een rustcraft-account.

## Je naam en skin

Zonder account speel je als Player, en je solowerelden bewaren je inventaris en positie, of je nu ingelogd bent of niet. Ben je ingelogd, dan zien andere spelers de naam van je account. De knop met je naam in het hoofdmenu opent je account.

De knop **Skin** onder het poppetje in het hoofdmenu kiest een van de skins die bij het spel zitten; om te wisselen heb je een account nodig. Wil je je eigen skin dragen, sleep dan een PNG van 64x64 op het venster terwijl het scherm Skin open is. De andere spelers zien je skin, ook een geïmporteerde.

## Naar een server gaan

1. Open **Multiplayer** en dan het tabblad *Servers*.
2. Druk op **Server toevoegen** (Ctrl+N), geef hem een naam en zijn adres: een hostnaam of een IPv4-adres, met of zonder poort, zoals play.example.com of 10.0.0.2:8000. Zonder poort wordt 8000 gebruikt.
3. Selecteer de server en druk op **Verbinden** (Enter).

Elke server toont zijn status: *Online* met zijn spelers (zoals 3 / 20) en zijn latentie, *Offline*, *Onbekende host*, *Fout adres* of *Niet compatibel* (een andere versie van het spel). Op een server die Offline toont, kun je misschien toch spelen: hij verbergt misschien alleen zijn statuspoort. Gebruik de pijltjes omhoog en omlaag om een server te kiezen, Del om hem te verwijderen, F5 om de lijst te vernieuwen en Esc om terug te gaan.

Servers zijn alleen via IPv4 bereikbaar.

### Als verbinden mislukt

| Bericht | Wat je kunt doen |
|---|---|
| Kan "…" niet bereiken | De server antwoordde niet binnen 10 seconden. Controleer of hij draait en of zijn twee UDP-poorten open staan. |
| "…" draait een andere versie | Speel met dezelfde versie van rustcraft als de server. |
| "…" is vol | De server heeft geen plek voor nog een speler. Probeer het later opnieuw. |
| "…" heeft je geweigerd | Meestal is er al een speler met jouw naam op de server: log in op je account, of probeer het later opnieuw. |
| Je naam wordt niet geaccepteerd | De server weigerde de naam waaronder je speelt. |
| Verbinding met "…" verloren, "…" is gestopt | De server antwoordt niet meer, of is afgesloten. |
| Verbinding met "…" verbroken | De server heeft je eruit gezet en zegt waarom: je bent gekickt of verbannen, of je staat niet op zijn whitelist. |

## Accounts

Om alleen te spelen, of op een server die iedereen toelaat, heb je geen account nodig. Het spel vraagt er pas om als iets het nodig heeft: naar de officiële server of een server gaan, je vrienden openen, of je skin veranderen. Het accountvenster laat je dan inloggen of een account maken, en gaat verder met wat je vroeg. Je opent het ook met de knop met je naam in het hoofdmenu:

- **Account maken**: een gebruikersnaam van 3 tot 20 letters, cijfers of _, en een wachtwoord van minstens 10 tekens. Daarna toont het spel **één keer een herstelcode**. Schrijf hem op: het is de enige weg terug naar je account als je je wachtwoord vergeet.
- **Inloggen**: een sessie blijft 90 dagen na het laatste gebruik geldig. De launcher en rustcraft.dev gebruiken hetzelfde account.
- **Wachtwoord vergeten?**: je gebruikersnaam, de herstelcode en een nieuw wachtwoord.
- **Uitloggen**, vanuit hetzelfde venster.

Op een server die iedereen toelaat, ben je ingelogd een andere speler dan uitgelogd, elk met een eigen inventaris en positie.

## Vrienden uitnodigen

Een wereld van Singleplayer laat tot 4 vrienden toe, zelfs als geen van jullie een poort kan openen, zoals via 4G op een telefoon.

- Open in het spelmenu van je wereld **Vrienden** en zet **Mijn wereld openen voor vrienden** aan: je krijgt een code zoals K7Q-4PM, die **Code kopiëren** kopieert. Zet je het uit of verlaat je de wereld, dan eindigt de uitnodiging.
- Je vrienden drukken op **Naar een vriend** in het scherm Multiplayer en typen de code.
- De wereld blijft op jouw computer: hij is er alleen zolang je speelt. Iedereen met de code kan meedoen, dus geef hem alleen aan vrienden.

## Realms

Een realm is een wereld die rustcraft voor jou en je leden laat draaien: hij is er ook als jij er niet bent. Het tabblad *Realms* toont, zodra je bent ingelogd, de realms waarvan je eigenaar of lid bent. Je hebt geen server en geen open poort nodig.

- **Verbinden** start een gestopte realm, wacht er tot een minuut op, en brengt je erheen. Elk lid kan een realm starten.
- Alleen de eigenaar, de operators en de leden kunnen erin. De eigenaar voegt spelers toe op gebruikersnaam (**Leden**), maakt ze operator of weer lid, en verwijdert ze.
- **Een realm maken** (naam, optionele seed, spelmodus, moeilijkheid, wereldtype) kan alleen met een account dat dat recht heeft gekregen; vraag het aan wie de servers van rustcraft beheert.
- **Stoppen** slaat de realm op en stopt hem. **Verwijderen** haalt hem uit je lijst; zijn bestanden worden 30 dagen bewaard.
- Een realm waar 10 minuten niemand speelt, slaat zichzelf op en stopt. rustcraft laat 3 realms tegelijk draaien: zijn ze allemaal bezet, probeer het dan later opnieuw.

## De officiële server

De **Officiële server**, bovenaan het tabblad *Servers*, is de openbare server met minigames: log eerst in op je rustcraft-account. Je komt aan in **Le Brasier**, een groen eiland boven de wolken; de springplaten brengen je naar het eilandje van elk spel en terug, met zijn naam hoog erboven in de lucht. Op elk eilandje staat het portaal van zijn spel, en zijn gastheer toont met een rechtsklik de kaart van het spel. Loop door een portaal, of typ */play <spel>*.

**Met een vriend.** Typ */party invite <naam>*; je vriend typt */party accept*. Wie heeft uitgenodigd, leidt: neemt de leider een portaal, dan gaat de hele groep naar hetzelfde potje. In de wachtkamer slaat */start* van iedereen het aftellen over, en **Nog eens spelen** bij de resultaten houdt jullie bij elkaar.

**Je profiel.** Druk op **J**, of typ */profile*: je niveau, je scherven en je records.

**AI-spelers.** Als er weinig mensen online zijn, kunnen spelers bestuurd door AI de potjes aanvullen en Le Brasier levendiger maken. Ze verdienen geen beloning en staan in geen enkele ranglijst; jouw beloningen blijven hetzelfde.

| Spel | Met twee |
|---|---|
| Replica | Bouw vijf modellen na op je eigen vloer; het beste totaal wint. |
| De Muur | Ontwijk zij aan zij de muren; wie twee rondes wint, wint het spel. |
| Instorting | Blijf boven op vloeren van sneeuw die onder je voeten verbrokkelen, drie rondes. |
| Het Doolhof | Ren het parcours tegen elkaars geest. |
| De Pas | Bouw een brug over de leegte en laat je in het doel van de ander vallen; wie het eerst 5 heeft. |
| De Kooi | Sla de ander eraf, of houd het midden; best of 7 rondes. |
| De Afdaling | Daal samen af in de Afgrond en klim terug met de buit. |
| Bed Wars | Bewaak je bed, koop bij je winkelier, bouw een brug en breek dat van hen; een duel basis tegen basis. |
| Skyblock | Laat je eiland groeien vanuit een L van gras boven de leegte: de keisteen van de generator, uitdagingen en hemelopdrachten; het hoogste niveau wint. |

## Je eigen server draaien

Het releasearchief voor Windows en Linux bevat het spel en de dedicated server naast elkaar: bin/rustcraft-server (bin\rustcraft-server.exe op Windows). Laat de map data naast bin staan. Start hem vanuit een terminal:

**rustcraft-server --world survival --op JouwNaam**

De optie --op maakt je de eerste operator. Open daarna **twee UDP-poorten** in de firewall en stuur ze door op de router: de spelpoort (standaard 8000) en de volgende (8001), die de serverlijst antwoordt. Spelers verbinden via je adres en de spelpoort.

Stop de server met Ctrl+C: hij slaat de wereld en de spelers op en sluit dan af. De wereld wordt ook elke 60 seconden opgeslagen, en als een speler weggaat.

### Serveropties

rustcraft-server --help toont ze allemaal. De seed, het wereldtype, de spelmodus en de moeilijkheid gelden alleen als de wereld wordt aangemaakt: een bestaande wereld houdt de hare.

| Optie | Standaard | Wat ze doet |
|---|---|---|
| --port <port> | 8000 | De UDP-poort van het spel. De serverlijst vraagt de status op poort + 1. |
| --world <name> | default | De wereld die uit saves/<name> geladen wordt, aangemaakt als ze niet bestaat. |
| --seed <number> | willekeurig | De seed van een nieuwe wereld. |
| --world-type <type> | default | Voor een nieuwe wereld: default, large-biomes, archipelago of single-biome. |
| --biome <key> | | Het bioom van een wereld met één bioom, zoals plains. |
| --game-mode <mode> | survival | De spelmodus van de spelers van een nieuwe wereld: survival of creative. |
| --difficulty <level> | normal | Voor een nieuwe wereld: peaceful, easy, normal of hard. |
| --max-players <count> | 64 | Het hoogste aantal spelers tegelijk, van 1 tot 64. |
| --max-render-distance <chunks> | 64 | De grootste zichtafstand die een speler mag vragen. Hoge waarden kosten de server geheugen. |
| --op <name> | | Maakt deze speler operator voordat de server start. Mag herhaald worden. |
| --auth <mode> | offline | offline laat iedereen toe onder de naam die hij opgeeft; hub laat alleen spelers toe die zijn ingelogd op een rustcraft-account. |
| --public-address <host[:port]> | | Het adres dat spelers typen om te verbinden. Nodig met --auth hub. |
| --game-folder-path <path> | zie hieronder | Waar de server zijn werelden en lijsten bewaart. |

De spelmap bevat de opgeslagen werelden en de lijsten. Standaard is dat ~/.local/share/rustcraft op Linux, %APPDATA%\rustcraft op Windows en ~/Library/Application Support/rustcraft op macOS. Elke wereld is een map onder saves/.

### Met Docker

Bij elke release hoort een image van de server. De wereld gaat naar het volume:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

Argumenten na de naam van het image vervangen de standaard --world world --port 8000, bijvoorbeeld --world survival --seed 42 --max-players 8 --op Alice. De logs gaan naar docker logs, en docker stop slaat de wereld op voordat hij afsluit.

## Operators en rechten

Op een dedicated server is elk commando voor operators, die van mods ook, behalve de commando's die voor iedereen open zijn: /list, /report, /orders en die van de officiële server. Alle anderen krijgen als antwoord "Je moet operator zijn om /… te gebruiken". In singleplayer ben je altijd operator. De commando's staan op de [[guide:commands|commandopagina]].

- /op <player> en /deop <player> maken een speler operator, of juist niet meer.
- /kick <player> [reason] verbreekt de verbinding van een speler, die de reden ziet. /ban <player> [reason] weigert hem ook tot /pardon <player>.
- /whitelist on laat alleen de spelers op de whitelist en de operators toe. Met /whitelist add, remove en list beheer je haar; /whitelist off laat weer iedereen toe.

Hoofdletters maken in namen niet uit. Een naam met spaties zet je tussen aanhalingstekens: /kick "Bad Guy". De server bewaart de lijsten in zijn spelmap als ops.ron, banned.ron en whitelist.ron. Je kunt ook iemand operator maken door ["name"] in ops.ron te schrijven terwijl de server uit staat.

Op een server gestart met --auth hub bevatten de lijsten accounts in plaats van namen: een operator blijft dat ook na een naamswijziging. Op een **realm** beheert de eigenaar leden en operators vanuit het tabblad Realms; daar zeggen /op, /deop, /ban, /pardon en /whitelist alleen dat. /kick werkt nog wel.

## Wat spelers delen

- **De tijd en het weer** zijn voor iedereen hetzelfde. /time en /weather veranderen ze voor de hele server.
- **De moeilijkheid** hoort bij de wereld.
- **De spelmodus** hoort bij elke speler: /gamemode verandert alleen die van jou. Nieuwe spelers beginnen in de spelmodus van de wereld.
- **Slapen**: een nacht wordt pas overgeslagen als elke levende speler online (toeschouwers van een minigame niet meegerekend) tegelijk in een [[Bedroll]] slaapt; de chat telt de slapers, en ieder kan voor de ochtend opstaan door te springen of te sluipen. Elke speler heeft een eigen respawnpunt.
- **Inventaris, positie, ervaring en prestaties** zijn van elke speler apart, en de wereld bewaart ze onder zijn naam (of zijn account, op een server die om accounts vraagt).
- **Tegen andere spelers vechten**: klappen, pijlen, kruisboogbouten en geworpen bijlen doen andere spelers pijn, tenzij de wereldregel *pvp* uit staat (standaard staat hij aan).
- **Chat**: druk op T, typ, en druk op Enter. Elke speler online leest het; het antwoord op een commando gaat alleen naar wie het typte.

Elke speler kiest een zichtafstand, van 1 tot 64 chunks, in Instellingen > Beeld of met O en P. Een server kan minder geven, tot zijn --max-render-distance, en het tabblad Beeld zegt dat dan.

## Discord

De officiële Discord-server is één klik ver, via de link *discord* onderaan het hoofdmenu. Zolang Discord op je computer openstaat, laat je profiel daar zien dat je rustcraft speelt, en of je in de menu's, solo, in multiplayer of op de officiële server zit. Verbergen doe je in **Instellingen**, **Interface**, "Discord-status".

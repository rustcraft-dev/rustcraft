# Komendy

Komendy wpisuje się na czacie: naciśnij **T** albo **/**, żeby otworzyć czat z już wpisanym ukośnikiem. W trakcie pisania czat podpowiada nazwy komend, argumenty i nazwy przedmiotów: weź podpowiedź klawiszem **Tab**, przechodź między nimi strzałkami **w górę** i **w dół**. Wiersz, o którym czat już wie, że jest błędny, pokazuje, co odpowiedziałby serwer.

## Kto może ich używać

- **W trybie jednego gracza** możesz uruchomić każdą komendę.
- **Na serwerze** */list*, */report*, */orders* i komendy serwera oficjalnego (*/party*, */profile*, */workshop*) są otwarte dla wszystkich. Każda inna komenda, łącznie z tymi dodanymi przez mody, jest dla **operatorów**; pozostali dostają „Musisz być operatorem, by użyć /…”. Zobacz [[guide:multiplayer|grę wieloosobową]], żeby zostać operatorem.
- Odpowiedź na komendę trafia tylko do tego, kto ją wpisał.

## Wszystkie komendy

- */time set <dawn|day|noon|dusk|night|midnight|hours>*: przeskakuje do najbliższej chwili, w której zegar to pokazuje; */time add <hours>* przepuszcza godziny.
- */give <item> <count> [player]*: daje przedmioty tobie albo wskazanemu graczowi.
- */gamemode <survival|creative|adventure|spectator>*: zmienia twój własny tryb gry.
- */spectator*: przełącza cię na obserwatora albo z powrotem na tryb, który miałeś.
- */gamerule <rule> [true|false]*: włącza albo wyłącza zasadę świata albo ją podaje.
- */weather <clear|rain|thunder> [seconds]*: ustawia pogodę.
- */difficulty <peaceful|easy|normal|hard>*: ustawia poziom trudności świata.
- */locate <place>*: znajduje najbliższy biom, wioskę, loch, wrak statku, cud morza albo biom jaskiniowy.
- */tp <x> <y> <z>*: przenosi cię na te współrzędne; */tp <player>* przenosi cię do gracza.
- */giant <titan|wyrm|behemoth> [size]*: sprowadza olbrzyma przed ciebie; */giant kill* powala najbliższego. Zobacz [[guide:giants|olbrzymy]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*: wypełnia prostopadłościan między dwoma narożnikami blokiem albo *air*; */undo* i */redo* cofają twoją ostatnią edycję i robią ją ponownie. Zobacz [[guide:architect|tryb Architekta]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: zmieniają bloki bez użycia rąk (zobacz Budowanie niżej).
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*: sprowadza stworzenia; */kill <all|hostiles|animals|items|mob|id> [radius] [tame]* je usuwa (zobacz Stworzenia niżej).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: działają na ciebie albo na gracza (zobacz Gracze niżej).
- */explode*, */lightning*, */sound*, */title*: na pokaz (zobacz niżej).
- */find <block> [radius]*: podaje najbliższy blok danego rodzaju, do 128 bloków dalej; */seed* podaje ziarno świata.
- */agent <on|off>*: w trybie jednego gracza pozwala programowi na twoim komputerze, agentowi SI takiemu jak Claude Code, działać w twoim świecie jako ty, kiedy grasz: widzieć, gdzie jesteś, odczytywać bloki, budować, uruchamiać komendy, pisać na czacie. Każda jego budowla to edycja, którą cofa */undo*. Wyłączony, dopóki go nie włączysz; */agent off* albo wyjście ze świata go wyłącza.
- */claude <message>*: w twoim własnym świecie rozmawia z Claude, który buduje z tobą, gra obok ciebie albo przejmuje twoje sterowanie, kiedy o to poprosisz; samo */claude* otwiera jego wątki. Wymaga Claude Code na twoim komputerze. Zobacz [[guide:claude|Claude]].
- */list*: wymienia graczy online. Otwarta dla wszystkich.
- */report <player> <reason>*: zgłasza gracza moderatorom serwera oficjalnego. Otwarta dla wszystkich.
- */bug [co poszło nie tak]*: zachowuje to, co komputer wie o właśnie zauważonym błędzie, dla tego, kto będzie go szukał: film z ostatniej minuty, a po stronie serwera (twojego własnego w grze jednoosobowej) całą grę od jej otwarcia, którą można odtworzyć krok po kroku. Trafia do *bug-reports/* w folderze gry i nigdzie nie jest wysyłane. Otwarta dla wszystkich.
- */op <player>*, */deop <player>*: czyni gracza operatorem albo odbiera mu to.
- */kick <player> [reason]*: rozłącza gracza.
- */ban <player> [reason]*, */pardon <player>*: banuje gracza albo zdejmuje bana.
- */track lay <layout>*, */track lift [all]*, */track list*: kładzie tor kolejowy, zdejmuje go albo wymienia tory; */train spawn <car>*, */train remove*, */train list*: stawia wagon na najbliższym torze, usuwa go albo wymienia pociągi. Zobacz [[guide:trains|pociągi]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <player>*: zarządza białą listą.
- */transfer <player> <host:port>*: wysyła gracza na inny serwer.
- */vehicle <spawn|save|anchor|remove|list> [name]*: wypuszcza pojazd z planu przed tobą, zapisuje najbliższy jako plan, kotwiczy go albo uwalnia, usuwa go albo je wymienia. Zobacz [[guide:vehicles|pojazdy]].
- */station list*, */station tp <station>*, */station found <name> <low|polar|fixed>*, */station unlink <station>*: wymienia stacje orbitalne, przenosi cię do jednej z nich, zakłada nową albo puszcza jej Nić. Zobacz [[guide:orbital-stations|stacje orbitalne]].
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*, */disaster stop*, */disaster list*: wywołuje katastrofę, zatrzymuje ją albo mówi, co szaleje. Zobacz [[guide:disasters|katastrofy]].
- */orders*, */orders take <number>*, */orders drop <number>*: zamówienia z tablicy wioski najbliższej ciebie. Otwarta dla wszystkich. Zobacz [[guide:trading|handel]].
- */reload*: ponownie wczytuje pliki treści: bloki, przedmioty, przepisy, stworzenia.
- */packs*: paczki gry, które z nich świat ma włączone, ich wersje i stan ich modów; */modules*: oficjalne moduły, które świat ma włączone i wyłączone, oraz jego doświadczenie.
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*: zapisuje prostopadłościan między dwoma narożnikami jako zapisaną mapę, w *saved_maps/* folderu gry, żeby paczka mogła ją dołączyć.
- */party*, */profile*, */workshop*: na serwerze oficjalnym (zobacz niżej).

Słowa w *<nawiasach ostrych>* są wymagane; *[reason]* można pominąć. *a|b* oznacza jedno ze słów.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

Liczba jest wymagana i musi być liczbą całkowitą większą od 0. Przedmioty trafiają do ciebie, gracza, który wpisał komendę, albo do gracza, którego nazwiesz po niej: */give oak_log 64 Alice*. To, co nie mieści się w ekwipunku, spada ci pod nogi, do kolejnych 36 stosów; wszystko ponad to przepada, a odpowiedź mówi, ile.

### Nazwy przedmiotów

Nazwa przedmiotu to jego angielska nazwa małymi literami, z podkreślnikami zamiast spacji: [[OakLog|dębowy pień]] to *oak_log*, [[IronIngot|sztabka żelaza]] to *iron_ingot*. Wielkość liter nie ma znaczenia, *OakLog* też działa. Czat podpowiada nazwy w trakcie pisania.

Kilka przedmiotów ma nazwę w komendach inną niż nazwa, którą widzisz:

{{table commands.renamed | Przedmiot | Nazwa w komendach}}

Każdy przedmiot jest na [[page:items|stronie przedmiotów]].

## /time

*/time set day* (albo *noon*) przeskakuje do najbliższego południa, */time set night* (albo *midnight*) do najbliższej północy, *dawn* i *dusk* do godziny 6 i 18; liczba to godzina dnia: */time set 7.5*. */time add 3* przepuszcza trzy godziny. Godzina jest godziną miejsca, w którym stoisz: na okrągłym świecie każde miejsce ma własną (zobacz [[guide:weather|dzień, noc i pogodę]]). Zegar nigdy się nie cofa, a na serwerze czas zmienia się dla wszystkich.

## /weather

*/weather clear*, */weather rain* albo */weather thunder* zaczyna tę pogodę na tak długo, jak trwałaby sama, albo na tyle sekund, ile podasz (*/weather rain 600*), a potem cykl toczy się jak zwykle. Dotyczy całego świata.

## /gamemode

*/gamemode creative*, */gamemode survival* albo */gamemode adventure* zmienia tylko twój własny tryb gry. Wielkość liter nie ma znaczenia. Wyjście z trybu kreatywnego w locie sprowadza cię na ziemię. */spectator* przełącza cię na obserwatora, w którym latasz przez bloki niewidoczny i niczego nie dotykasz; wpisana ponownie oddaje tryb, który miałeś. Zobacz [[guide:game-modes|tryby gry]].

## /gamerule

*/gamerule hunger false* wyłącza zasadę świata, *true* znowu ją włącza; */gamerule hunger* ją podaje. Każda zasada poza *keep_inventory* jest włączona w nowym świecie, chyba że jego panel Zasady ustawił je inaczej, a świat je zachowuje przy zapisie.

- *hunger*: jedzenie ubywa. Wyłączona: pasek zostaje pełny.
- *natural_regen*: zdrowie wraca samo. Wyłączona: leczą tylko mikstury.
- *fall_damage*: upadki ranią.
- *mob_spawning*: stworzenia pojawiają się same. Wyłączona: sprowadzają je tylko jajka spawnu.
- *item_drops*: to, co rozbite albo zabite, upuszcza swoje przedmioty, a zmarli upuszczają swoje. Wyłączona: nic nie wypada, a zmarli zachowują ekwipunek.
- *keep_inventory*: domyślnie wyłączona. Włączona: zmarli zachowują ekwipunek i doświadczenie; to, co rozbite albo zabite, nadal upuszcza przedmioty: */gamerule keep_inventory true*.
- *daylight_cycle*: dzień mija. Wyłączona: pora dnia stoi w miejscu.
- *weather*: pogoda zmienia się sama. Wyłączona: zostaje taka, jaka jest.
- *pvp*: gracze mogą się nawzajem ranić.
- *combat*: jak gracze walczą swoją bronią, *crossed* (skrzyżowane ostrza, domyślnie) albo *classic*: */gamerule combat classic*. Classic zachowuje stare zasady: pospieszne ciosy, krytyki z wyskoku, chwilę nietykalności po każdym trafieniu i siekierę, która przewraca tarczę.
- *derailing*: pociąg prowadzony za szybko na zakręcie wypada z [[guide:trains|szyn]] i rozbija to, na co trafi. Wyłączona: trzyma się ich.

Po jednej zasadzie na rodzinę ruchów, które gry sieci oficjalnej ustawiają dla siebie (bez wspinania na półki na trasie parkouru, bez niczego, co ratuje gracza zrzuconego z areny):

- *sliding*: ślizg, długi skok z niego i przewrót. Wyłączona: Ślizg / przewrót nic nie robi, a twarde lądowanie od razu boli.
- *mantling*: na półkę wysoką na jeden albo dwa bloki się wspina. Wyłączona: zatrzymuje cię.
- *wall_kicking*: Skok w powietrzu przy ścianie odbija się od niej.
- *gliding*: skrzydła się otwierają. Wyłączona: nie otwierają się, a szybowanie je składa.
- *flapping*: moce skrzydeł: machnięcia, zryw [[StormWings|Skrzydeł burzy]], zawis [[VeilWings|Skrzydeł Zasłony]] i uderzenia skrzydeł dosiadanej wiwerny. Wyłączona: skrzydła tylko szybują, a wiwerna szybuje w dół.
- *grappling*: hak łańcuchowej kotwiczki albo lekkiej linki chwyta. Wyłączona: nie zostaje rzucony, a wypuszczony łańcuch zostaje puszczony.
- *ziplining*: gracze zawisają na tyrolkach. Wyłączona: lina nie zostaje chwycona, a jadący puszcza.
- *bouncing*: grzyby sprężynujące wyrzucają cię z powrotem w górę. Wyłączona: ich kapelusze tylko łagodzą upadek.
- *blinking*: runy eteru (krok eteru, wznosząca się kolumna i most eteru). Wyłączona: żadna runa nie zostaje rzucona; kolumna albo most już rzucone dobiegają końca.
- *climbing*: [[IceAxe|czekany]] wgryzają się w ściany. Wyłączona: nie wgryzają się, a wspinający się puszcza.
- *air_jumping*: [[GustAnklet|Bransoleta podmuchu]] skacze jeszcze raz w powietrzu. Wyłączona: naciśnięcie Skok w powietrzu nic nie daje.
- *rocketing*: [[RocketBoots|Buty rakietowe]] pchają, kiedy Skok jest przytrzymany w powietrzu. Wyłączona: nic nie pchają.
- *slow_falling*: [[DownCape|Puchowa peleryna]] wstrzymuje upadek, kiedy Skok jest przytrzymany. Wyłączona: nic nie wstrzymuje.
- *charged_jumping*: [[SpringSoles|Podeszwy sprężynowe]] ładują skok, kiedy Skradanie jest przytrzymane na ziemi, i podbijają odbicie. Wyłączona: skok jest zwykły.
- *slamming*: [[AnvilHeels|Obcasy kowadła]] uderzają w dół po naciśnięciu Skradanie w powietrzu. Wyłączona: nie uderzają.
- *gusting*: [[GustBellows|Miech podmuchu]] dmucha po naciśnięciu klawisza akcesorium. Wyłączona: nic nie dmucha.
- *dashing*: [[DashBracer|Karwasz zrywu]] robi zryw po naciśnięciu klawisza akcesorium. Wyłączona: nie robi.
- *jetpacking*: [[Jetpack|plecak odrzutowy]] pcha i hamuje tam, gdzie mało ważysz. Wyłączona: nic nie pcha.
- *magnetising*: [[MagneticBoots|buty magnetyczne]] przytrzymują cię przy tym, o co się otrzesz, dryfując. Wyłączona: niczego nie chwytają i puszczają.
- *auto_stepping*: przy sterowaniu dotykowym wchodzisz na blok bez skakania. Wyłączona: skaczesz.
- *finger_aiming*: przy sterowaniu dotykowym w bloki można celować palcem. Wyłączona: wszyscy celują celownikiem.

## /difficulty

*/difficulty peaceful*, *easy*, *normal* albo *hard* ustawia poziom trudności świata. Pokojowy usuwa każde wrogie stworzenie w następnym takcie. To, jak poziom trudności zmienia obrażenia wrogów, jest na [[guide:combat|stronie walki]].

## /locate

*/locate* znajduje najbliższe ciebie miejsce danego rodzaju i odpowiada jego współrzędnymi i odległością, na przykład „Najbliższa wioska jest na 412 -880, 976 bloków stąd”. Wyszukiwanie może chwilę potrwać; odpowiedź przychodzi, kiedy się skończy.

| Komenda | Znajduje | Współrzędne |
|---|---|---|
| */locate biome <biome>* | Biom, w promieniu 4096 bloków | Kolumny w nim (X i Z) |
| */locate village* | Wioskę, w promieniu 4096 bloków | Jej środka (X i Z) |
| */locate ruin* | Ruinę, w promieniu 2048 bloków | Jej drzwi (X, Y i Z) |
| */locate crypt* | Kryptę, w promieniu 2048 bloków | Jej drzwi (X, Y i Z) |
| */locate sanctuary* | Sanktuarium, w promieniu 2048 bloków | Jego drzwi (X, Y i Z) |
| */locate temple* | Zakopaną świątynię, w promieniu 4096 bloków | Jej wejścia (X, Y i Z) |
| */locate fortress* | Upadłą fortecę, w promieniu 4096 bloków | Jej wejścia (X, Y i Z) |
| */locate sunken_city* | Zatopione miasto, w promieniu 4096 bloków | Jego wejścia (X, Y i Z) |
| */locate shipwreck* | Wrak statku, w promieniu 2048 bloków | Jego skrzyni (X, Y i Z) |
| */locate drowned_town* | Zalane miasteczko, w promieniu 4096 bloków | Jego miejsca (X, Y i Z) |
| */locate ship_graveyard* | Cmentarzysko statków, w promieniu 4096 bloków | Jego miejsca (X, Y i Z) |
| */locate blue_hole* | Błękitną dziurę, w promieniu 4096 bloków | Jej miejsca (X, Y i Z) |
| */locate barrier_reef* | Rafę barierową, w promieniu 4096 bloków | Jej miejsca (X, Y i Z) |
| */locate sargasso_sea* | Morze Sargassowe, w promieniu 4096 bloków | Jego miejsca (X, Y i Z) |
| */locate lush_caves* | Bujne jaskinie, w promieniu 2048 bloków | Miejsca w nich (X, Y i Z) |
| */locate crystal_caves* | Kryształowe jaskinie, w promieniu 2048 bloków | Miejsca w nich (X, Y i Z) |
| */locate basalt_galleries* | Bazaltowe galerie, w promieniu 2048 bloków | Miejsca w nich (X, Y i Z) |
| */locate limestone_halls* | Wapienne sale, w promieniu 2048 bloków | Miejsca w nich (X, Y i Z) |
| */locate glowworm_grottoes* | Groty świetlików, w promieniu 2048 bloków | Miejsca w nich (X, Y i Z) |

- Bujne jaskinie, kryształowe jaskinie i bazaltowe galerie istnieją tylko w głębokich światach.
- Świat stworzony bez wiosek albo lochów odpowiada, że ich nie ma.
- Cuda morza istnieją tylko w światach, które mają nowe morza. Zobacz [[guide:seas|morza i wyspy]].
- Zobacz [[guide:structures|budowle]], żeby wiedzieć, co kryją wioski i lochy.

### Klucze biomów

*/locate biome* przyjmuje klucz biomu, na przykład */locate biome jungle*. Biom dodany przez mod pisze się z jego przestrzenią nazw, na przykład *mymod:name*; biomy gry podstawowej można też pisać *rustcraft:jungle*.

{{table commands.biomes | Biom | Klucz}}

## /tp

*/tp 412 70 -880* przenosi cię tam, stopami na wysokości 70: całkowite X albo Z to środek jego bloku. Współrzędna zapisana jako *~* to miejsce, w którym jesteś, a *~10* albo *~-10* tyle bloków od niego: */tp ~ ~50 ~* podnosi cię o 50 bloków. Wybierz wysokość nad ziemią, inaczej wylądujesz w niej; współrzędne, które podaje */locate*, to dobry początek.

*/tp Alice* przenosi cię tam, gdzie stoi Alice, także na ścianę, jeśli po niej chodzi; nazwa ze spacjami idzie w cudzysłów: */tp "Bad Guy"*.

## Budowanie

Te komendy zmieniają bloki tak jak [[guide:architect|tryb Architekta]], bez jego narzędzi: każda to jedna edycja, którą cofa */undo*. Współrzędne można pisać jako *~*, tak jak dla */tp*.

- */fill 0 64 0 10 70 10 stone hollow*: po bloku, w tej kolejności i każde, jeśli chcesz, wypełniane komórki (*solid*, *hollow*, *walls*, *outline*), kształt (*cuboid*, *cylinder*, *sphere*) i komórki, które mogą się zmienić (*all*, *empty* dla tych, w których nic nie ma, *blocks* dla tych, w których coś jest).
- */setblock ~ ~ ~5 oak_door@south*: kładzie jeden blok; drzwi albo łóżko pojawiają się w całości.
- */replace 0 64 0 10 70 10 stone glass*: zamienia każdy blok danego rodzaju na inny w prostopadłościanie; *air* działa po obu stronach.
- */copy 0 64 0 10 70 10*, potem */paste 40 64 0 90 skip_air*: kopiuje prostopadłościan, a potem kładzie go najniższym narożnikiem tam, obrócony o 90, 180 albo 270 stopni, z pominięciem pustych komórek, jeśli powiesz *skip_air*. */cut* kopiuje, a potem opróżnia.
- */stack 0 64 0 10 70 10 east 3*: powtarza prostopadłościan trzy razy na *north*, *south*, *east*, *west*, *up* albo *down*.
- */blueprint save hut 0 64 0 10 70 10* zachowuje prostopadłościan w twoim folderze gry, */blueprint load hut* go kopiuje, gotowy do */paste* w dowolnym świecie, a */blueprint list* je wymienia.

Blok nazywa się tak jak w */give*, z kierunkiem po *@*, jeśli go ma: *oak_stairs@north*. Kilka oddzielonych przecinkami daje mieszankę: *stone,stone,cobblestone* to w dwóch trzecich kamień.

## Stworzenia

- */summon sheep*: owca tam, gdzie celujesz, albo tuż przed tobą. */summon wolf 3 ~ ~ ~10 tame*: trzy oswojone wilki dziesięć bloków na południe. *baby* czyni je młodym, a *still* trzyma je tam, gdzie stoi. Do 64 naraz; bossowie przychodzą na swój sposób, a olbrzymy przez */giant*.
- */kill hostiles*: usuwa wrogie stworzenia w promieniu 64 bloków albo w promieniu, który podasz: */kill sheep 20*. *items* czyści to, co leży na ziemi. Bossowie, wierzchowce z jeźdźcem i oswojone stworzenia zostają, a odpowiedź mówi, ile oszczędzono i dlaczego. Żeby usunąć też własne oswojone stworzenia, nazwij ich rodzaj i dodaj *tame*: */kill wolf 8 tame*. Te innych graczy zawsze zostają. Id stworzenia, które Claude potrafi odczytać, usuwa tylko to jedno.

## Gracze

- */effect swiftness 60 2*: efekt, jego sekundy, jego poziom i gracz, jeśli nie jest dla ciebie: */effect swiftness 60 2 Alice*. */effect clear* kończy je wszystkie.
- */heal*: oddaje całe zdrowie i jedzenie.
- */clear dirt*: zabiera ci przedmiot, */clear all* wszystko poza akcesoriami, które nosisz.
- */enchant sharpness 3*: zaklina przedmiot w twojej ręce, na najwyższym poziomie, jeśli nie podasz żadnego.
- */spawnpoint*: wracasz tutaj po śmierci, dopóki nie prześpisz się w łóżku; */spawnpoint 0 64 0* dla innego miejsca.

## Na pokaz

- */explode ~ ~ ~20 6*: wybuch o tej mocy tam, 4 dla wybuchu TNT, najwyżej 12. */undo* go nie naprawia.
- */lightning ~10 ~*: uderza w najwyższy blok kolumny.
- */sound mob/sheep/cry1*: odtwarza dźwięk graczom wokół ciebie, z głośnością od 0 do 4, jeśli chcesz.
- */title The gates open | at midnight*: pokazuje tytuł na każdym ekranie, a po *|* wiersz pod nim.

## Na serwerze oficjalnym

Te są otwarte dla wszystkich i działają tylko na serwerze oficjalnym.

- */party invite Alex*: zaprasza Alexa do twojej grupy; Alex odpowiada */party accept*. Prowadzi ten, kto zaprosił: kiedy lider wchodzi w portal, cała grupa idzie do tej samej gry. */party list* pokazuje grupę, */party leave* ją opuszcza, a lider może */party kick* członka.
- */profile*: otwiera twój profil: twój poziom, twoje odłamki i twoje rekordy.
- */workshop*: otwiera Warsztat kosmetyków; */workshop buy <cosmetic>*, */workshop equip <cosmetic>* i */workshop unequip <kind>* robią to samo z czatu.

## /list

*/list* odpowiada graczami online, w kolejności alfabetycznej: „2 gracze online: Alex, Steve”. Może ją uruchomić każdy.

## /report

Na serwerze oficjalnym */report Alex insults in the chat* wysyła jego moderatorom zgłoszenie dotyczące Alexa, który musi być online; powód jest wymagany, do 200 znaków. Może ją uruchomić każdy, kilka razy na godzinę. Gdzie indziej odpowiada, że jest dostępna tylko na serwerze oficjalnym. Na każdym serwerze czat przyjmuje od gracza najwyżej 5 wiadomości w 10 sekund.

## Komendy operatora

Te zarządzają tym, kto może grać na serwerze dedykowanym.

- */op Alex*, */deop Alex*: czynią Alexa operatorem albo odbierają mu to.
- */kick Alex too loud*: rozłącza Alexa, który widzi „Wyrzucono cię z serwera: too loud”.
- */ban Alex griefing*: rozłącza Alexa i od tej pory go odrzuca, z powodem. */pardon Alex* zdejmuje bana.
- */whitelist on* i */whitelist off*: kiedy włączona, dołączyć mogą tylko gracze z białej listy i operatorzy. */whitelist add Alex*, */whitelist remove Alex* i */whitelist list* nią zarządzają.

Nazwy są porównywane bez wielkości liter. Poza */kick* gracz nie musi być online. Nazwa zawierająca spacje idzie w cudzysłów: */ban "Bad Guy"*. Na realmie członkami zarządza się zamiast tego z zakładki Realmy i działa tylko */kick*.

# Gra wieloosobowa

Z innymi możesz grać na cztery sposoby. Różni je maszyna, na której działa świat:

| Sposób gry | Gdzie działa świat | Jak dołączają inni |
|---|---|---|
| **Otwórz mój świat dla znajomych** | Twój komputer | Kod |
| **Serwer** | Maszyna tego, kto go prowadzi | Adres |
| **Realm** | Maszyny rustcraft, dla ciebie i twoich członków | Właściciel cię dodaje |
| **Serwer oficjalny** | Maszyny rustcraft, dla wszystkich | Jedno kliknięcie |

Do wszystkich poza pierwszym trafiasz przez **Wielu graczy** w menu głównym, które ma dwie zakładki: *Serwery* i *Realmy*. Serwery, które przyjmują każdego, nie potrzebują konta; trzy pozostałe wymagają konta rustcraft.

## Twoja nazwa i skórka

Bez konta grasz jako Gracz, a twoje światy dla jednego gracza zachowują ekwipunek i pozycję, czy jesteś zalogowany, czy nie. Po zalogowaniu inni gracze widzą nazwę twojego konta. Przycisk z twoją nazwą w menu głównym otwiera twoje konto.

Przycisk **Skórka** pod modelem w menu głównym wybiera jedną ze skórek dołączonych do gry; zmiana wymaga konta. Żeby nosić własną, upuść PNG 64x64 na okno, kiedy ekran Skórka jest otwarty. Inni gracze widzą twoją skórkę, także zaimportowaną.

## Dołączanie do serwera

1. Otwórz **Wielu graczy**, potem zakładkę *Serwery*.
2. Naciśnij **Dodaj serwer** (Ctrl+N), podaj nazwę i adres: nazwę hosta albo adres IPv4, z portem albo bez, na przykład play.example.com albo 10.0.0.2:8000. Bez portu używany jest 8000.
3. Wybierz serwer i naciśnij **Dołącz** (Enter).

Każdy serwer pokazuje swój stan: *Online* z graczami (na przykład 3 / 20) i opóźnieniem, *Offline*, *Nieznany host*, *Zły adres* albo *Niezgodny* (inna wersja gry). Do serwera, który pokazuje Offline, może dać się dołączyć: może tylko ukrywać swój port stanu. Strzałkami w górę i w dół wybierasz serwer, Del go usuwa, F5 odświeża listę, a Esc cofa.

Z serwerami łączysz się tylko przez IPv4.

### Kiedy dołączenie się nie udaje

| Komunikat | Co zrobić |
|---|---|
| Brak połączenia z „…” | Serwer nie odpowiedział w ciągu 10 sekund. Sprawdź, czy działa i czy oba jego porty UDP są otwarte. |
| „…” działa na innej wersji | Dołącz z tą samą wersją rustcraft co serwer. |
| „…” jest pełny | Serwer nie ma miejsca dla kolejnego gracza. Spróbuj później. |
| „…” cię odrzucił | Najczęściej gracz o twojej nazwie jest już na serwerze: zaloguj się na konto albo spróbuj później. |
| Twoja nazwa nie jest akceptowana | Serwer odrzucił nazwę, pod którą grasz. |
| Utracono połączenie z „…”, „…” się zatrzymał | Serwer przestał odpowiadać albo się wyłączył. |
| Rozłączono z „…” | Serwer cię odprawił i mówi dlaczego: zostałeś wyrzucony albo zbanowany, albo nie ma cię na jego białej liście. |

## Konta

Nie potrzebujesz konta, żeby grać sam albo na serwerze, który przyjmuje każdego. Gra prosi o nie tylko wtedy, gdy coś go wymaga: dołączenie do serwera oficjalnego albo do serwera, otwarcie znajomych albo zmiana skórki. Okno konta loguje cię wtedy albo zakłada konto i kontynuuje to, o co prosiłeś. Możesz je też otworzyć przyciskiem z twoją nazwą w menu głównym:

- **Załóż konto**: nazwa użytkownika od 3 do 20 liter, cyfr albo _ i hasło o co najmniej 10 znakach. Gra pokazuje wtedy **kod odzyskiwania, jeden raz**. Zapisz go: to jedyny sposób, żeby wrócić na konto, jeśli zapomnisz hasła.
- **Zaloguj się**: sesja trwa 90 dni od ostatniego użycia. Launcher i rustcraft.dev logują się na to samo konto.
- **Nie pamiętasz hasła?**: twoja nazwa użytkownika, kod odzyskiwania i nowe hasło.
- **Wyloguj się**, w tym samym oknie.

Na serwerze, który przyjmuje każdego, zalogowany i niezalogowany jesteś dwoma różnymi graczami, każdy z własnym ekwipunkiem i pozycją.

## Zapraszanie znajomych

Świat w trybie Jeden gracz przyjmuje do 4 znajomych, nawet gdy żadne z was nie może otworzyć portu, na przykład na 4G w telefonie.

- W menu gry twojego świata otwórz **Znajomi** i włącz **Otwórz mój świat dla znajomych**: dostaniesz kod w rodzaju K7Q-4PM, który kopiuje **Kopiuj kod**. Wyłączenie tego albo wyjście ze świata kończy zaproszenie.
- Twoi znajomi naciskają **Dołącz do znajomego** na ekranie Wielu graczy i wpisują kod.
- Świat zostaje na twoim komputerze: jest dostępny tylko wtedy, gdy grasz. Każdy, kto ma kod, może dołączyć, więc dawaj go tylko znajomym.

## Realmy

Realm to świat, który rustcraft utrzymuje w działaniu dla ciebie i twoich członków: jest dostępny, nawet kiedy cię nie ma. Zakładka *Realmy*, kiedy jesteś zalogowany, wymienia realmy, których jesteś właścicielem albo członkiem. Nie potrzebujesz ani serwera, ani otwartego portu.

- **Dołącz** uruchamia zatrzymany realm, czeka na niego do minuty i dołącza. Realm może uruchomić każdy członek.
- Dołączyć mogą tylko właściciel, operatorzy i członkowie. Właściciel dodaje graczy po nazwie użytkownika (**Członkowie**), robi z nich operatorów albo z powrotem członków i ich usuwa.
- **Utwórz realm** (nazwa, opcjonalne ziarno, tryb gry, poziom trudności, typ świata) jest tylko dla kont, które dostały do tego prawo; zapytaj tego, kto prowadzi serwery rustcraft.
- **Zatrzymaj** zapisuje i zatrzymuje realm. **Usuń** zdejmuje go z twojej listy; jego pliki są przechowywane przez 30 dni.
- Realm, w którym nikt nie gra przez 10 minut, sam się zapisuje i zatrzymuje. rustcraft prowadzi 3 realmy naraz: kiedy wszystkie są zajęte, spróbuj później.

## Serwer oficjalny

**Serwer oficjalny**, na górze zakładki *Serwery*, to publiczny serwer minigier: najpierw zaloguj się na konto rustcraft. Trafiasz do **Le Brasier**, zielonej wyspy nad chmurami; platformy skokowe zabierają cię na wysepkę każdej gry i z powrotem, a jej nazwa unosi się wysoko nad nią. Na każdej wysepce jest portal jej gry, a jej gospodarz pokazuje kartę gry po kliknięciu prawym. Przejdź przez portal albo wpisz */play <game>*.

**Ze znajomym.** Wpisz */party invite <name>*; twój znajomy wpisuje */party accept*. Prowadzi ten, kto zaprosił: kiedy lider wchodzi w portal, cała grupa idzie do tej samej gry. W poczekalni */start* od wszystkich pomija odliczanie, a **Zagraj ponownie** na wynikach trzyma was razem.

**Twój profil.** Naciśnij **J** albo wpisz */profile*: twój poziom, twoje odłamki i twoje rekordy.

**Gracze SI.** Kiedy online jest mało ludzi, gracze sterowani przez SI mogą wypełniać gry i ożywiać Le Brasier. Nie dostają nagród i nie pojawiają się w żadnym rankingu; twoje własne nagrody się nie zmieniają.

| Gra | We dwoje |
|---|---|
| Replika | Skopiuj pięć modeli na własnej platformie; wygrywa najlepszy wynik łączny. |
| Mur | Unikajcie ścian obok siebie; dwie wygrane rundy dają zwycięstwo. |
| Zawalisko | Utrzymaj się na podłogach ze śniegu, które kruszą się pod stopami, trzy rundy. |
| Labirynt | Ścigajcie się na trasie z duchem przeciwnika. |
| Przełęcz | Zbuduj most nad pustką i wskocz do bramki przeciwnika; kto pierwszy do 5. |
| Klatka | Zrzuć przeciwnika albo utrzymaj środek; wygrywa lepszy w 7 rundach. |
| Zejście | Zejdźcie razem do Otchłani i wróćcie na górę z łupem. |
| Bed Wars | Pilnuj swojego łóżka, kupuj u swojego sklepikarza, zbuduj most i rozbij jego łóżko; pojedynek baza na bazę. |
| Skyblock | Rozbudowuj swoją wyspę z trawiastego L nad pustką: bruk z generatora, wyzwania i zamówienia nieba; wygrywa najwyższy poziom. |

## Własny serwer

Archiwum wydania dla Windows i Linuksa zawiera grę i serwer dedykowany obok siebie: bin/rustcraft-server (bin\rustcraft-server.exe w Windows). Trzymaj folder data obok bin. Uruchom go z terminala:

**rustcraft-server --world survival --op YourName**

Opcja --op czyni cię pierwszym operatorem. Potem otwórz **dwa porty UDP** w zaporze i przekieruj je na routerze: port gry (domyślnie 8000) i następny (8001), który odpowiada liście serwerów. Gracze dołączają pod twoim adresem i portem gry.

Zatrzymaj serwer przez Ctrl+C: zapisuje świat i graczy, a potem się zamyka. Świat zapisuje się też co 60 sekund i kiedy gracz wychodzi.

### Opcje serwera

rustcraft-server --help wymienia je wszystkie. Ziarno, typ świata, tryb gry i poziom trudności działają tylko przy tworzeniu świata: istniejący świat zachowuje własne.

| Opcja | Domyślnie | Co robi |
|---|---|---|
| --port <port> | 8000 | Port UDP gry. Lista serwerów pyta o stan na porcie + 1. |
| --world <name> | default | Świat wczytywany z saves/<name>, tworzony, jeśli nie istnieje. |
| --seed <number> | losowe | Ziarno nowego świata. |
| --world-type <type> | default | Dla nowego świata: default, large-biomes, archipelago albo single-biome. |
| --biome <key> | | Biom świata single-biome, na przykład plains. |
| --game-mode <mode> | survival | Tryb gry graczy nowego świata: survival albo creative. |
| --difficulty <level> | normal | Dla nowego świata: peaceful, easy, normal albo hard. |
| --max-players <count> | 64 | Najwięcej graczy naraz, od 1 do 64. |
| --max-render-distance <chunks> | 64 | Największa odległość renderowania, o jaką gracz może poprosić. Wysokie wartości kosztują serwer pamięć. |
| --op <name> | | Czyni tego gracza operatorem przed startem serwera. Można powtarzać. |
| --auth <mode> | offline | offline przyjmuje każdego pod nazwą, którą poda; hub przyjmuje tylko graczy zalogowanych na konto rustcraft. |
| --public-address <host[:port]> | | Adres, który gracze wpisują, żeby dołączyć. Potrzebny z --auth hub. |
| --game-folder-path <path> | zobacz niżej | Gdzie serwer trzyma zapisy i listy. |

Folder gry zawiera zapisy i listy. Domyślnie to ~/.local/share/rustcraft w Linuksie, %APPDATA%\rustcraft w Windows i ~/Library/Application Support/rustcraft w macOS. Każdy świat to folder w saves/.

### Z Dockerem

Każde wydanie ma obraz serwera. Świat trafia do wolumenu:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

Argumenty po nazwie obrazu zastępują domyślne --world world --port 8000, na przykład --world survival --seed 42 --max-players 8 --op Alice. Logi trafiają do docker logs, a docker stop zapisuje świat przed zamknięciem.

## Operatorzy i uprawnienia

Na serwerze dedykowanym każda komenda jest dla operatorów, łącznie z komendami modów, poza tymi otwartymi dla wszystkich: /list, /report, /orders i komendami oficjalnego serwera. Każdy inny dostaje odpowiedź „Musisz być operatorem, by użyć /…”. W trybie jednego gracza zawsze jesteś operatorem. Komendy są na [[guide:commands|stronie komend]].

- /op <player> i /deop <player> czynią gracza operatorem albo odbierają mu to.
- /kick <player> [reason] rozłącza gracza, który widzi powód. /ban <player> [reason] dodatkowo odrzuca go aż do /pardon <player>.
- /whitelist on wpuszcza tylko graczy z białej listy i operatorów. /whitelist add, remove i list nią zarządzają; /whitelist off znowu wpuszcza każdego.

Nazwy są porównywane bez wielkości liter. Nazwa ze spacjami idzie w cudzysłów: /kick "Bad Guy". Serwer trzyma listy w swoim folderze gry jako ops.ron, banned.ron i whitelist.ron. Operatora możesz też dodać, wpisując ["name"] do ops.ron, kiedy serwer jest zatrzymany.

Na serwerze uruchomionym z --auth hub listy zawierają konta zamiast nazw: operator pozostaje nim po zmianie nazwy. Na **realmie** właściciel zarządza członkami i operatorami z zakładki Realmy; tam /op, /deop, /ban, /pardon i /whitelist tylko to przypominają. /kick wciąż działa.

## Co gracze dzielą

- **Czas i pogoda** są takie same dla wszystkich. /time i /weather zmieniają je dla całego serwera.
- **Poziom trudności** należy do świata.
- **Tryb gry** należy do każdego gracza: /gamemode zmienia tylko twój. Nowi gracze zaczynają w trybie gry świata.
- **Sen**: noc jest pomijana dopiero wtedy, gdy każdy żywy gracz online (poza obserwatorami minigry) śpi w [[Bedroll|śpiworze]] w tym samym czasie; czat liczy śpiących, a każdy z nich może wstać przed rankiem, skacząc albo skradając się. Każdy gracz ma własny punkt odrodzenia.
- **Ekwipunek, pozycja, doświadczenie i osiągnięcia** należą do każdego gracza, przechowywane przez świat pod jego nazwą (albo jego kontem na serwerze, który wymaga kont).
- **Walka z innymi graczami**: ciosy, strzały, bełty kuszy i rzucone siekiery ranią innych graczy, chyba że zasada świata *pvp* jest wyłączona (domyślnie jest włączona).
- **Czat**: naciśnij T, pisz i naciśnij Enter. Czyta go każdy gracz online; odpowiedź na komendę trafia tylko do tego, kto ją wpisał.

Każdy gracz wybiera odległość renderowania, od 1 do 64 chunków, w Ustawienia > Grafika albo klawiszami O i P. Serwer może dać mniej, do swojego --max-render-distance, a zakładka Grafika to mówi.

## Discord

Oficjalny serwer Discord jest o jedno kliknięcie stąd, przez link *discord* na dole menu głównego. Kiedy Discord jest otwarty na twoim komputerze, twój profil pokazuje tam, że grasz w rustcraft i czy jesteś w menu, w trybie jednego gracza, w grze wieloosobowej czy na serwerze oficjalnym. Żeby to ukryć: **Ustawienia**, **Interfejs**, „Status na Discordzie”.

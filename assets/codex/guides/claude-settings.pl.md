# Claude: znajomi, ustawienia i koszt

Kto może rozmawiać z Claude w twoim świecie, co robi sam z siebie, co pamięta i ile kosztuje. Na początek zobacz [[guide:claude|Claude]].

## Znajomi

W świecie otwartym dla znajomych Claude pozostaje twój. W panelu wątków dajesz każdemu znajomemu uprawnienie:

| Uprawnienie | Co Claude dla niego robi |
|---|---|
| Brak uprawnień | Nic: znajomy dowiaduje się, że ma poprosić ciebie |
| Odczyt | Odpowiada mu i ogląda świat |
| Propozycje | Pokazuje też hologramy, które akceptujesz tylko ty |
| Budowanie | Także dla niego buduje |

Każdy znajomy ma też limit: domyślnie 10 wiadomości na godzinę i 1 dolar dziennie. Uprawnienia i limity zostają ze światem. Znajomi wpisują */claude* i swoją wiadomość, a odpowiedź czytają na czacie. Niezależnie od uprawnienia Claude nigdy cię dla nich nie przenosi ani nie uruchamia dla nich komendy operatora.

## Co mówi sam z siebie

Kiedy w danej sesji choć raz porozmawiasz z Claude:

- gra ostrzega cię, że zaraz zapadnie noc albo że masz ciężkie rany, najwyżej raz na 5 minut;
- Claude może ci powiedzieć, że blisko twojej bazy jest wrogie stworzenie, że obok ciebie leży odsłonięta rzadka ruda albo że dołączył znajomy, najwyżej raz na 30 minut.

Nigdy nie działa z powodu ostrzeżenia. „Przestań mnie ostrzegać przed nocą” wyłącza jeden ich rodzaj.

## Rutyny

Rutyna to coś, co Claude robi, kiedy przychodzi pora: „co wieczór zapalaj pochodnie wokół bazy”. Działa też w kolejnych sesjach i w razie potrzeby sama uruchamia Claude, co trochę kosztuje. Poproś Claude, żeby o niej zapomniał, kiedy już jej nie chcesz.

## Co pamięta

Claude prowadzi pamięć każdego świata: miejsca, które nazywasz, twoje upodobania, trwające prace i to, co zbudowali jego agenci. Kiedy świat znów się otwiera, rozmowa toczy się dalej od miejsca, w którym się urwała, a agent zatrzymany w połowie może kontynuować.

Pamięć to plik, który możesz czytać i edytować: *saves/<world>/claude/memory.md*. Obok niego *skills/* przechowuje skrypty, które dobrze zadziałały i których jego agenci używają ponownie.

## Ile kosztuje

Claude działa przez twój własny Claude Code i korzysta z jego konta. Pod tytułem każdego wątku panel pokazuje jego tokeny i szacunkowy koszt w dolarach. Żeby wydawać mniej:

- mów dokładnie, czego chcesz i gdzie: różdżka w tym pomaga;
- przed dużą budową poproś o propozycję;
- zatrzymaj w panelu wątek, którego już nie potrzebujesz;
- wybierz lżejsze modele albo wyłącz inspektora w ustawieniach poniżej.

## Plik ustawień

*agent/claude.json*, w folderze gry, jest czytany przy każdym starcie wątku:

| Nazwa | Domyślnie | Co ustawia |
|---|---|---|
| *models* | zobacz plik | Model Claude, agentów i inspektora |
| *inspection* | *true* | Czy inspektor ogląda duże budowle |
| *inspect_from* | *500* | Od ilu bloków budowla jest sprawdzana |
| *direct_cells* | *256* | Największa budowla, którą Claude stawia sam; 0 oddaje każdą budowlę agentowi |
| *initiative* | *true* | Czy może cię ostrzegać |
| *watch_minutes* | *30* | Ile minut co najmniej mija między dwoma ostrzeżeniami od Claude |
| *routines* | *true* | Czy rutyny działają |

Iskra nad twoim ramieniem, mali budowniczowie i słupy światła są tylko na pokaz: ukrywa je **Ustawienia**, **Interfejs**, „Claude w świecie”.

## Co jest wysyłane

To, co piszesz do Claude, i to, co widzi on ze świata, żeby ci odpowiedzieć, trafia do Anthropic przez Claude Code, tak samo jak wtedy, gdy używasz Claude Code bezpośrednio.

Poza tym **Ustawienia**, **Dane**, „Raporty Claude” mogą wysyłać twórcom rustcraft przebieg twoich próśb, żeby ulepszać Claude w grze: co piszesz, co odpowiada i robi i ile to kosztuje. Opcja jest wyłączona, dopóki jej nie włączysz. Wiadomości twoich znajomych i czat między graczami nigdy nie są wysyłane, a raporty są usuwane po 30 dniach.

## Inne programy

*/agent on* pozwala innemu programowi na twoim komputerze, na przykład twojemu własnemu agentowi SI, działać w twoim świecie jako ty, kiedy grasz. */agent off* albo wyjście ze świata go wyłącza. Zobacz [[guide:commands|komendy]].

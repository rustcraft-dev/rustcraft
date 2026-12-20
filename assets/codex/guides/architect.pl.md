# Tryb Architekta

Tryb Architekta kształtuje świat dużymi pociągnięciami: podłoga, ściana, bryła z kamienia, kopuła ze szkła, dziura we wzgórzu, budowla skopiowana i postawiona znowu kawałek dalej. Jest dla **operatorów** w trybie **kreatywnym**: w trybie jednego gracza to ty. Naciśnij **Tab**, żeby go włączyć i wyłączyć; panel w lewym górnym rogu pokazuje jego ustawienia i klawisze.

Kiedy jest włączony, przyciski myszy rysują zamiast niszczyć i stawiać, i sięgają daleko: około 128 bloków.

## Rysowanie bryły

- **Dwa kliknięcia prawym** budują. Pierwsze kliknięcie zaczyna na ścianie, w którą celujesz; przesuń celownik, a bryła rośnie na płaszczyźnie tej ściany, na zielono; drugie kliknięcie ją kładzie, z blokiem z twojej ręki.
- **Dwa kliknięcia lewym** wycinają, na czerwono: bloki bryły stają się powietrzem.
- **Alt i dwa kliknięcia** zaznaczają, na niebiesko, niczego nie zmieniając.
- Między dwoma kliknięciami **kółko** pogrubia bryłę: w górę podnosi budowlę albo pogłębia wycięcie, w dół działa odwrotnie. Z **Ctrl** przesuwa o 8 bloków na ząbek.
- Drugi przycisk porzuca rysunek.

Pod celownikiem, w trakcie rysowania, widać rozmiar bryły i liczbę jej bloków. Jedna edycja obejmuje najwyżej 2 097 152 bloki: większa bryła jest pokazana na czerwono i odrzucona.

## Zaznaczenie

Ostatnia narysowana bryła to zaznaczenie, obrysowane na niebiesko. Wyceluj w jeden z jego boków i obróć kółkiem: ten bok zostaje wypchnięty albo wciągnięty, a oznacza go krzyżyk. Potem, z **Alt** i literą:

- **Alt+F** wypełnia je blokiem z ręki, **Alt+D** (albo **Delete**) je czyści.
- **Alt+R** zastępuje w nim każdy blok taki jak ten, w który celujesz, blokiem z ręki, albo powietrzem, kiedy masz pustą rękę.
- **Alt+C** je kopiuje, **Alt+X** wycina, **Alt+V** wkleja: kopia podąża za celownikiem na pomarańczowo, kółko obraca ją o ćwierć obrotu, prawy klik ją kładzie, tyle razy, ile chcesz, a lewy klik kończy wklejanie.
- **Alt+E** je powiela: jego kopie ustawiają się w rzędzie w kierunku, w którym patrzysz, kółko je liczy (do 64), a prawy klik je kładzie. Ściana dłuższa, wieża wyższa, rząd filarów.
- **Alt+Q** zapomina zaznaczenie.

Litery to te, które są wydrukowane na twojej klawiaturze: na klawiaturze AZERTY **Alt+Z** to klawisz oznaczony Z.

## Kształty, wypełnienia i maski

- **Alt+S** zmienia kształt rysowany w bryle: bryła, stojący walec albo kula. Rysunek pokazuje jego pierścienie.
- **Alt+H** zmienia wypełnienie: pełne, puste (skorupa grubości jednego bloku), ściany (bez podłogi i sufitu) albo krawędzie (rama).
- **Alt+M** zmienia maskę: na wszystkim, tylko w powietrzu (to, co stoi, zostaje) albo tylko na blokach (powietrze zostaje powietrzem: wzgórze obłożone innym kamieniem).
- **Alt+B** miesza losowo wszystkie bloki z twojego paska szybkiego dostępu, dla podłoża z kamienia i żwiru albo ściany ze zniszczonych cegieł.
- **Alt+A** wybiera, czy wklejanie kładzie też swoje powietrze, opróżniając to, co przykrywa (dokładna kopia, domyślnie), czy zostawia to, co tam jest.

Wycinanie i czyszczenie przyjmują kształt, ale zawsze opróżniają go w całości.

## Projekty

Projekt to budowla zachowana w twoim własnym pliku, którą możesz postawić w każdym innym świecie: w innym ze swoich światów albo na serwerze, na którym jesteś operatorem.

- Zaznacz budowlę (**Alt** i dwa kliknięcia), potem **Alt+P** otwiera twoje projekty. Wpisz nazwę i naciśnij **Enter**: zaznaczenie zostaje zapisane takie, jakie jest, z blokami obróconymi tak, jak stoją, razem z powietrzem. Schowek się nie zmienia.
- W innym świecie **Alt+P**, potem **Postaw** obok projektu: podąża za celownikiem na pomarańczowo jak przy wklejaniu, kółko go obraca, a prawy klik go kładzie, tyle razy, ile chcesz. **Alt+Z** go cofa.
- Projekt to plik w folderze *blueprints* folderu gry, z jego nazwą jako nazwą pliku: skopiuj go, żeby podzielić się nim ze znajomym, który wkłada go do swojego. To także zapisana mapa, którą paczka może postawić ze swojego folderu *maps*.
- Bloki, których nie ma świat, w którym go stawiasz (te z paczki, której mu brakuje), zostają puste, a gra je wymienia. Skrzynie są stawiane puste i nic poza blokami nie jest zachowywane.

**Usuń** pyta, zanim usunie projekt na dobre.

## Cofnij i ponów

**Alt+Z** cofa twoją ostatnią edycję, **Alt+Y** wykonuje ją ponownie. Serwer pamięta twoje 32 ostatnie edycje, dopóki zostajesz w świecie; każdy operator cofa tylko swoje. Duża edycja jest kładziona przez kilka sekund: panel pokazuje, jak daleko zaszła, a twoje kolejne polecenia na nią czekają.

## Na czacie

- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape]* wypełnia bryłę między dwoma narożnikami: *~* oznacza twoją pozycję, *~3* trzy bloki od niej. *air* ją czyści. Przykład: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- */undo* i */redo* cofają i wykonują ponownie, jak **Alt+Z** i **Alt+Y**.

Zobacz [[guide:commands|komendy]], żeby poznać pozostałe.

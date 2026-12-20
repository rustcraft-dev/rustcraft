module: rustcraft:minigames
# Niebiański Szlak

Niebiański Szlak (*La Haute Voie*) to wyścig sieci oficjalnej dla 1 do 16 graczy: trasa, która wspina się z łąki w niebo w czterech odcinkach, z których każdy wymaga jednego z twoich ruchów, z dodatkowym sprzętem na każdym punkcie kontrolnym. Przejdź przez jego bramę obok bramy Labiryntu, na wysepce Labiryntu w lobby, albo wpisz */play skyway*.

## Wyścig

- Biegnij od złotego startu do złotej mety. Jasnoniebieskie platformy to punkty kontrolne: upadek cofa cię do ostatniego, do którego dotarłeś, z jego sprzętem.
- Między dwoma punktami kontrolnymi każdy odcinek ma postoje, kwadraty jasnoniebieskiego betonu w podłodze zwykłej linii: dotrzyj do jednego, a upadek cofnie cię tam. Postój nie zmienia ani twojego sprzętu, ani twojego miejsca w wyścigu, ani bram.
- Każdy odcinek ma dwie linie od swojego startu do swojego punktu kontrolnego: zwykłą linię, w kolorze odcinka, i linię ekspercką, fioletową, trudniejszą i szybszą.
- Runda trwa najwyżej 10 minut. Nie ma walki, głodu ani obrażeń od upadku, nie ma też nic do budowania ani niszczenia.
- Runda daje 2 odłamki każdemu graczowi, 5 więcej za ukończenie i 10 więcej za najlepszy czas rundy.

## Odcinki i sprzęt

| Odcinek | Jego ruchy | Twój sprzęt |
|---|---|---|
| 1. La Piste | Długie skoki ze ślizgu nad przepaściami, których sprint nie pokona, ściany na dwa bloki do podciągnięcia się, zeskoki do zamortyzowania przewrotem | Żaden: twoje ciało jest twoim sprzętem |
| 2. La Cheminée | Kominy do wspinaczki z odbiciami od ścian, ściany z lodu | [[IceAxe|Czekany]], przy pasie |
| 3. Les Îles crochets | Huśtanie się na żelaznych kotwicach pod wysepkami, grzyby-trampoliny, tyrolka | Do tego [[ChainGrapple|kotwiczka na łańcuchu]] |
| 4. Le Grand Vol | Długi lot ślizgowy nad paleniskami, których żar cię unosi, przez pierścienie żaru | Do tego [[Elytra|skrzydła]] |

- Każdy punkt kontrolny daje swój sprzęt, a ty zatrzymujesz go do mety: czekany od pierwszego punktu kontrolnego, kotwiczkę od drugiego, skrzydła od trzeciego. Każdy nosi się w jego slocie akcesorium: czekany w slocie pasywnym, kotwiczkę w slocie aktywnym, rzucaną klawiszem akcesorium (V), skrzydła na plecach.
- Upadek oddaje ci sprzęt twojego punktu kontrolnego, a wytrzymałość do wspinaczki i uderzenia skrzydeł są znowu pełne.
- Ruchy są takie same jak w każdym świecie: zobacz [[guide:controls|sterowanie]], żeby poznać ślizg, długi skok, odbicie i przewrót, oraz [[guide:ice-axes|czekany]], żeby poznać wspinaczkę.

## Trasa klasyczna

- Każdy odcinek ma trzy moduły zrobione ręcznie: 81 tras, nazwanych od *skyway-00* do *skyway-80*. Trasa klasyczna jest zawsze ta sama, *skyway-53*, na każdym serwerze.
- Każda trasa ma własne rekordy i duchy.
- Operator wpisuje */skyway*, żeby zobaczyć trasę i jej moduły, oraz */skyway <0-80>*, żeby między dwiema rundami położyć inną, zachowaną do restartu serwera.

## Trasa zaawansowana

Czekając na rundę, wybierz opcję **Trasa**: *Klasyczna*, czyli trasa klasyczna, albo *Zaawansowana*, dużo dłuższa trasa, która nigdy się nie zmienia. Ma trzynaście etapów, dwanaście punktów kontrolnych i metę, a każdy etap pożycza ci własny sprzęt i wymaga własnych ruchów; nazwa etapu mówi ci, co pożycza i jak tego używać. Runda trasy zaawansowanej trwa najwyżej 40 minut i ma własne rekordy, duchy i medale.

| Etap | Twój sprzęt | Jego ruchy |
|---|---|---|
| 1. Les Haies | Żaden: twoje ciało | Długie skoki ze ślizgów, podciągnięcia, odbicia od ścian, przewroty |
| 2. Les Ressorts | [[SpringSoles|Podeszwy sprężynowe]] | Kucnij, potem skocz, żeby wybić się na półki, do których skok nie sięga |
| 3. Les Rafales | [[GustAnklet|Bransoleta podmuchu]] | Drugi skok w powietrzu, nad przepaściami i na stopnie |
| 4. La Ruée | [[DashBracer|Karwasz zrywu]], bransoleta podmuchu | Zryw w powietrzu tam, gdzie patrzysz, drugi skok, żeby sięgnąć dalej |
| 5. Les Crochets | [[ChainGrapple|Kotwiczka na łańcuchu]], bransoleta podmuchu | Huśtanie się od kotwicy do kotwicy, podciąganie się na półki |
| 6. La Paroi | [[IceAxe|Czekany]] | Ściany z lodu, żeby się ich uczepić, wspiąć się i je przejść, skok z jednej na drugą |
| 7. Les Fusées | [[RocketBoots|Buty rakietowe]], bransoleta podmuchu | Podskoki na ciągu rakiet, potem skok w powietrzu, kiedy skończy się ich paliwo |
| 8. Le Soufflet | [[GustBellows|Miech podmuchu]], bransoleta podmuchu | Podmuchy, które odpychają cię od miejsca, w które patrzysz: w górę ścian i stopni, nad przepaściami, przez tunel aerodynamiczny |
| 9. La Plongée | [[DownCape|Puchowa peleryna]], [[AnvilHeels|obcasy kowadła]] | Powolny, sterowany upadek pod zasłonami skał, uderzenia w igły, odbicie przeszybowane daleko |
| 10. La Lumière | [[LightTether|Świetlna lina]] | Kotwiczka, która sięga daleko, nawet kiedy spadasz |
| 11. Les Tyroliennes | Kotwiczka na łańcuchu, bransoleta podmuchu | Trzy tyrolki w dół nieba, złapanie w powietrzu, kotwiczka na dole |
| 12. L’Envol | [[Elytra|Skrzydła Żaru]], buty rakietowe | Lot ślizgowy z pomostu, palenisko z ognisk, którego żar unosi cię na taras, okna żaru wzdłuż lotu nurkowego, grzyby prowadzące do ostatniego lotu ślizgowego |
| 13. La Couronne | Kotwiczka na łańcuchu, skrzydła, bransoleta podmuchu | Skoki ze ślizgu, komin odbić, łańcuch kotwiczek przechodzący w skok w powietrzu, podciągnięcie, tyrolka, lot ślizgowy przez koronę żaru aż do złota |

- Na tyrolkach kliknij prawym pod liną, żeby ją złapać, i skradaj się, żeby ją puścić: możesz złapać następną linę w trakcie spadania.
- Upadek cofa cię do punktu kontrolnego etapu, z jego sprzętem.

## Medale

Każda trasa ma własne czasy medali, wyznaczone na podstawie przejazdów wzorcowych: każdy moduł jest przebiegany raz wzdłuż swojej zwykłej linii i raz wzdłuż swojej linii eksperckiej, sekwencjami klawiszy, które gra odtwarza przez własny silnik ruchu.

| Medal | Czas |
|---|---|
| Żar | Wszystkie linie eksperckie, przebiegnięte od początku do końca |
| Złoto | Około jednej czwartej wolniej niż żar |
| Srebro | Zwykłe linie, dwie piąte wolniej |
| Brąz | Dwa razy zwykłe linie |

- *skyway-53*, trasa z grudnia 2026, wymaga 40,5 s na żar, 51,5 s na złoto, 58,5 s na srebro i 83 s na brąz.
- Na 81 trasach żar wymaga od 38 do 44 s, a żaden brąz nie więcej niż 89 s.
- Trasa zaawansowana wymaga 3:42 na żar, 4:40 na złoto, 5:13 na srebro i 7:27,5 na brąz.

## École de l'Élan

Za bramą Niebiańskiego Szlaku, na tarasie wysepki Labiryntu, École de l'Élan pozwala ćwiczyć każdy ruch Niebiańskiego Szlaku bez zegara. Każde stanowisko ma swoją tabliczkę, w twoim języku, i złoty blok do osiągnięcia:

| Stanowisko | Co zrobić |
|---|---|
| Skok ze ślizgu | Sprintuj, naciśnij Ślizg / przewrót, żeby się ślizgać, i wyskocz ze ślizgu nad rowem szerokim na cztery |
| Podciągnięcie | Wbiegnij na ścianę wysoką na dwa: wejdziesz na nią |
| Przewrót | Zeskocz z belwederu, pięć bloków, i naciśnij Ślizg / przewrót przy lądowaniu |
| Odbicie od ściany | Wespnij się po kominie wysokim na cztery, odbijając się od jego ścian |
| Czekany | Wespnij się po ścianie z lodu wysokiej na sześć |
| Kotwiczka na łańcuchu | Przehuśtaj się na kotwicy nad rowem szerokim na pięć |
| Grzyb-trampolina | Odbij się w górę na belweder |
| Tyrolka | Na krawędzi belwederu, przy słupku, kliknij prawym linę i zjedź po niej nad tarasem |
| Szybowanie | Poszybuj z małej wieży, nad ścieżką, do złotego pierścienia |

- Stanowiska czekanów, kotwiczki i skrzydeł dają ci je do ręki. École zabiera je z powrotem, kiedy z niej wychodzisz.
- Upadek z École stawia cię z powrotem pod jej drzwiami.

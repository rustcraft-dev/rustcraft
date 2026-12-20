# Sterowanie

W rustcraft gra się klawiaturą i myszą. Każdy klawisz poniżej to klawisz domyślny: wszystkie poza Esc można zmienić w ustawieniach, a każda akcja może mieć dwa klawisze.

## Mysz

| Przycisk | Co robi |
|---|---|
| Lewy przycisk | Rozbija blok, w który celujesz (przytrzymaj go), albo uderza stworzenie. Przytrzymany wyprowadza kolejny zamach, gdy tylko broń się naładuje. |
| Prawy przycisk | Użyj: postaw blok, otwórz skrzynię, piec albo [[CraftingTable|stół warsztatowy]], jedz, porozmawiaj z wieśniakiem, naciągnij [[Bow|łuk]], unieś [[Shield|tarczę]], zawiśnij na tyrolce, dosiądź konia, łodzi albo oswojonej wiwerny, nakarm wiwernę, usiądź na krześle. |
| Lewy Shift + prawy przycisk | Postaw blok przy skrzyni, piecu albo innym bloku, który mógłbyś otworzyć, zamiast go otwierać. Na własnym [[mob:Donkey|ośle]] albo [[mob:Mule|mule]] otwórz skrzynię na jego grzbiecie. |
| Kółko | Wybierz następny albo poprzedni slot paska szybkiego dostępu. Z ostatniego slotu przechodzi do pierwszego. |

## Klawisze

### Ruch

| Akcja | Klawisz domyślny |
|---|---|
| Idź do przodu | W albo strzałka w górę |
| Idź do tyłu | S albo strzałka w dół |
| Idź w lewo | A albo strzałka w lewo |
| Idź w prawo | D albo strzałka w prawo |
| Skok | Spacja |
| Sprint | Lewy Ctrl |
| Ślizg / przewrót | Z |
| Przełącz latanie | F albo podwójny skok |
| Lot w górę | Spacja |
| Skradanie / lot w dół | Lewy Shift |
| Użyj akcesorium | V |
| Opuść ster | F |
| Koło zaklęć | R |

### Interfejs

| Akcja | Klawisz domyślny |
|---|---|
| Pauza | Esc |
| Ekwipunek | E |
| Wyrzuć przedmiot | Q |
| Zamień ręce | X |
| Czat | T |
| Licznik FPS | F8 |
| Mapa | M |
| Przybliż mapę | = |
| Oddal mapę | - |

### Widok

| Akcja | Klawisz domyślny |
|---|---|
| Widok kamery | F5 |
| Zoom | C |
| Zmniejsz zasięg widzenia | O |
| Zwiększ zasięg widzenia | P |

### Debug

| Akcja | Klawisz domyślny |
|---|---|
| Nakładka debugowania | F3 |
| Granice chunków | F4 |
| Siatka bloku | F6 |
| Debug raycastu | F7 |
| Przeładuj chunki | F10 |

### Co robią niektóre z nich

- **Sprint**: naciśnij go, idąc do przodu, albo szybko stuknij dwa razy klawisz do przodu; sprint trwa, dopóki idziesz do przodu. Nie możesz biec sprintem z 6 jedzenia lub mniej.
- **Skok** (Spacja) działa jeszcze przez jedną dziesiątą sekundy po zejściu z krawędzi, a skok naciśnięty tuż przed lądowaniem skacze, gdy tylko dotkniesz ziemi. Z [[CramponSoles|podeszwami z rakami]], naciśnięty w powietrzu przy ścianie, **odbija** cię w górę i od niej, dwa razy, zanim znowu dotkniesz ziemi. Z [[GripGloves|rękawicami chwytnymi]] wbiegnij albo wskocz na półkę wysoką na jeden albo dwa bloki z miejscem na górze, a sam się na nią **wspinasz**, zachowując część prędkości. Ze [[Elytra|Skrzydłami Żaru]] na plecach naciśnięty w trakcie spadania je otwiera, a naciśnięty w trakcie szybowania nimi **macha**, w górę i do przodu, trzy razy, zanim wylądujesz albo złapiesz komin termiczny (zobacz [[Elytra|Skrzydła Żaru]]). [[StormWings|Skrzydła burzy]] machają tak samo; [[VeilWings|Skrzydła Zasłony]] nie machają: przytrzymaj Skok, szybując na nich, żeby **zawisnąć**, trzy sekundy, zanim wylądujesz.
- **Skradanie** (Lewy Shift): idziesz powoli i nie możesz spaść z krawędzi, nawet naciśnięte w sprincie. Ten sam klawisz pływa w dół w wodzie, leci w dół w trybie kreatywnym, zsadza cię z konia albo łodzi i podnosi cię z krzesła. Przy sterze [[guide:vehicles|pojazdu]] albo statku schodzi w dół, a **Opuść ster** (F) cię wysadza. Szybując na [[StormWings|Skrzydłach burzy]] z pełnym ładunkiem robi **zryw** prosto tam, gdzie patrzysz.
- **Ślizg / przewrót** (Z): z [[KneePads|nakolannikami]], naciśnięty dokładnie w chwili lądowania po upadku, który boli, robi **przewrót** do przodu: upadek boli o połowę mniej, a biegniesz dalej szybciej niż sprintem. Z [[SlideGreaves|nagolennikami ślizgowymi]], naciśnięty w sprincie, robi **ślizg**: nisko zachowujesz prędkość przez mniej więcej sekundę, dłużej w dół zbocza, aż puścisz, zaczniesz się skradać albo zwolnisz do chodu; w przeciwieństwie do skradania ślizg może zrzucić cię z krawędzi. Wyskocz ze ślizgu, żeby zrobić **długi skok**, o jedną dziesiątą szybszy. Na ziemi, z bronią do walki wręcz w ręce i bez ślizgu do rozpoczęcia, robi **unik**: szybki krok w bok, zobacz [[guide:combat|walkę]].
- **Użyj akcesorium** (V) używa tego, co nosisz w aktywnym slocie akcesorium ekwipunku, pokazanym obok paska szybkiego dostępu z jego klawiszem: kotwiczki albo runy. Kotwiczka, runa albo czekany trzymane w ręce nic nie robią; prawy przycisk wkłada je do ich slotu, jeśli jest wolny.
- **Kotwiczka na łańcuchu**: z [[ChainGrapple|kotwiczką na łańcuchu]] w aktywnym slocie Użyj akcesorium rzuca jej hak wzdłuż twojego spojrzenia; chwyta pierwszy lity blok w promieniu 18 bloków (albo, jeśli twoje spojrzenie niczego nie łapie, najbliższy punkt tuż obok), a znacznik z odległością pokazuje punkt, który by chwycił. Hak trzyma sam, a ty huśtasz się pod nim. Przytrzymaj klawisz, a łańcuch cię przyciąga; puść klawisz, a łańcuch trzyma cię tam, gdzie jesteś. Idź do przodu, w lewo i w prawo popychają huśtawkę tam, dokąd prowadzą, Idź do tyłu ją uspokaja, Skradanie popuszcza łańcuch. Skok puszcza, z małym podskokiem, a ty lecisz dalej z prędkością huśtawki i możesz stamtąd otworzyć skrzydła. [[LightTether|Świetlna lina]], jej późniejszy poziom, działa według tych samych zasad i sięga 28 bloków.
- **Runy**: z runą eteru w aktywnym slocie Użyj akcesorium ją rzuca, a jej slot obok paska szybkiego dostępu pokazuje, że odpoczywa: [[EtherStepRune|runa kroku eteru]] przenosi cię o 5 bloków wzdłuż spojrzenia, [[RisingColumnRune|runa wznoszącej kolumny]] wznosi kolumnę światła, która cię podnosi, [[EtherBridgeRune|runa mostu eteru]] kładzie płyty światła pod twoimi stopami nad pustką. Zobacz [[guide:runes|runy]].
- **Czekany**: z [[IceAxe|czekanami]] w pasywnym slocie akcesorium, w powietrzu, przytrzymaj Skok i wejdź w dowolną ścianę, a wgryzasz się w nią i wspinasz: Idź do przodu wspina się, Idź do tyłu schodzi, Idź w lewo i w prawo idą wzdłuż niej, Skradanie (albo żaden klawisz) wisi nieruchomo, a Skok odbija cię od niej. Wspinanie zużywa twoją wytrzymałość, wskaźnik nad prawą częścią paska szybkiego dostępu, którą oddaje tylko ziemia; bez niej zsuwasz się w dół, a potem puszczasz. Zobacz [[guide:ice-axes|czekany]].
- **Wiwerny**: w Otchłani nakarm wiwernę trzema owocami-latarniami, a będzie twoja; prawy przycisk pozwala jej potem dosiąść. Idź do przodu prowadzi ją tam, gdzie patrzysz, w górę albo w dół, Skok uderza jej skrzydłami, Skradanie sprowadza ją w dół, a na ziemi cię zsadza. Zobacz [[guide:wyverns|wiwerny]].
- **Tyrolka**: [[ZiplineCable|lina tyrolki]] użyta na [[ZiplinePost|słupku tyrolki]], potem na innym słupku do 48 bloków dalej i w zasięgu wzroku jego szczytu, rozpina między nimi linę. Pod liną prawy przycisk cię na niej zawiesza: zjeżdżasz pod własnym ciężarem, szybciej w dół, wolniej pod górę, aż się zatrzymasz i zjedziesz z powrotem; pozioma lina trzyma cię w miejscu. Idź do przodu i do tyłu ciągną cię po niej rękami, w stronę, w którą patrzysz. Skok albo Skradanie puszcza z prędkością zjazdu, w szybowanie albo w kotwiczkę. Zatrzymujesz się na słupkach i puszczasz, kiedy słupek zostanie rozbity.
- **Grzyb-trampolina**: wyląduj na czerwonym kapeluszu olbrzymiego grzyba z dżungli, [[BounceMushroomCap|kapeluszu grzyba-trampoliny]], a wyrzuci cię mniej więcej 14 bloków w górę, tym wyżej, im wyżej spadłeś, zachowując twoją prędkość w poziomie; upadek nigdy nie boli. Skok na kapeluszu też odbija, tak samo szybowiec. Przytrzymaj Skradanie przy lądowaniu, żeby na nim zostać.
- **Rzeki wiatru**: wysoko na niebie, wokół chmur, przez świat płyną długie rury wiatru, rysowane jako smugi pędzące wzdłuż nich. Wleć w jedną szybując, a niesie cię z prędkością mniej więcej 18 bloków na sekundę, dźwigając twój ciężar i trzymając cię bliżej środka; w środku słyszysz jej szum. Są takie same w każdym świecie o tym samym ziarnie, a na mapach sieci oficjalnej nie ma żadnej.
- **Rozpęd**: prędkość, którą dostajesz z szybowania, portalu, trafienia, przewrotu albo huśtawki, zostaje zachowana w powietrzu i przy lądowaniu. Ziemia sprowadza ją do sprintu w mniej więcej sekundę, szybciej, jeśli idziesz pod prąd; przy prędkości chodu nic się nie ślizga.
- Serwery i gry sieci oficjalnej mogą wyłączać ruchy: zobacz */gamerule* w [[guide:commands|komendach]].
- **Przełącz latanie** (F) działa tylko w [[guide:game-modes|trybie kreatywnym]]; szybkie dwukrotne stuknięcie Skoku też je przełącza, jak w Minecrafcie. Spacja zarówno skacze, jak i leci w górę: obie akcje celowo dzielą klawisz.
- **Zamień ręce** (X) zamienia to, co trzymasz, z drugą ręką, lewą: trzymaj w niej pochodnię, kiedy kopiesz, i kliknij prawym z kilofem, żeby ją postawić. W otwartym ekwipunku X nad slotem zamienia ten slot z drugą ręką.
- **Wyrzuć przedmiot** (Q) wyrzuca jeden przedmiot z tego, co trzymasz; z Ctrl cały stos.
- **Widok kamery** (F5) przechodzi z pierwszej osoby do trzeciej osoby za tobą, potem przed tobą, potem z powrotem do pierwszej osoby.
- **Zoom** (C) przybliża, dopóki go trzymasz.
- **Czat** (T) to też miejsce, gdzie wpisuje się komendy, po /. Kiedy wpisujesz komendę, Tab bierze pokazaną podpowiedź, a strzałki w górę i w dół wybierają inną. Zobacz [[guide:commands|Komendy]].
- **Pauza** (Esc) otwiera menu gry: ustawienia, twój postęp i osiągnięcia, zapis i wyjście.

## Pasek szybkiego dostępu

Pasek szybkiego dostępu to rząd 9 slotów na dole ekranu. Używasz tego, co jest w wybranym slocie. Klawisze cyfr od 1 do 9 wybierają slot, a kółko myszy przechodzi przez nie po kolei. Nazwa przedmiotu pojawia się na moment nad paskiem, kiedy zmieniasz slot. Klawisze cyfr są stałe: nie można ich przypisać na nowo.

Twój ekwipunek ma łącznie 36 slotów: 9 paska szybkiego dostępu i 27 kolejnych nad nimi.

## W ekwipunku

| Gest | Co robi |
|---|---|
| Lewy klik | Podnosi albo odkłada cały stos. |
| Prawy klik | Podnosi połowę stosu (zaokrągloną w górę) albo odkłada jeden przedmiot z trzymanego stosu. |
| Przeciągnięcie trzymanego stosu po slotach | Lewym przyciskiem rozdziela go po równo; prawym kładzie po jednym przedmiocie w każdym slocie. |
| Podwójny klik | Zbiera każdy stos tego przedmiotu na kursor. Z Shift przenosi je wszystkie. |
| Shift + klik | Przenosi stos do drugiej części ekwipunku albo do slotu zbroi, do którego pasuje. Na wyniku wytwarzania wytwarza tyle, ile się da. |
| 1-9 nad slotem | Zamienia go z tym slotem paska szybkiego dostępu. Nad wynikiem wytwarzania wytwarza do tego slotu. |
| Q nad slotem | Wyrzuca jeden przedmiot; Ctrl + Q cały stos. |
| Klik poza panelem z trzymanym stosem | Lewym przyciskiem wyrzuca stos; prawym jeden przedmiot. |

**Usprawnienia ekwipunku**, domyślnie włączone, dodają dwa gesty: Shift + przeciąganie przenosi każdy stos, po którym przejedziesz, a obracanie kółkiem nad stosem przenosi jego przedmioty po jednym. Można je wyłączyć w zakładce Sterowanie.

Przeglądarka przedmiotów obok ekwipunku ma własne klawisze, nad przedmiotem: R pokazuje jego przepisy, U jego zastosowania, A dodaje go do zakładek, a Ctrl + klik wypełnia siatkę wytwarzania jego przepisem. W wąskim oknie przeglądarka jest szufladą, którą B otwiera i zamyka.

## Przeglądarka przedmiotów

| Klawisz | Co robi |
|---|---|
| / albo Ctrl + F, przy otwartym ekwipunku | Szuka przedmiotów. Strzałka w dół przechodzi do pierwszego wyniku, Enter na nim działa (Shift + Enter: jak Shift + klik), Esc czyści wyszukiwanie albo z niego wychodzi. |
| R, U nad dowolnym slotem przedmiotu | Jego przepisy, jego zastosowania. W przeglądarce w trybie przetrwania lewy klik pokazuje przepisy, prawy klik zastosowania. Esc cofa. |
| A nad dowolnym slotem przedmiotu | Dodaje przedmiot do zakładek albo go z nich usuwa. |
| + Wypełnij siatkę | Wypełnia siatkę wytwarzania pokazanym przepisem (Shift: tyle razy, ile się da) albo kładzie widmo przepisu, do którego brakuje ci składników. |
| B | Otwiera albo zamyka szufladę przeglądarki, w małym oknie. |

W trybie kreatywnym lewy klik na przedmiocie bierze stos, prawy klik jeszcze jeden, Shift + klik wkłada stos do ekwipunku, a lewy klik na liście albo na koszu niszczy trzymany stos.

## Bez myszy w ekwipunku

Strzałki przechodzą między slotami, Enter bierze albo kładzie stos, Spacja bierze połowę albo kładzie jeden, a Shift + Enter przenosi stos między plecakiem a paskiem szybkiego dostępu.

## Czat, dziennik i mapa

| Klawisz | Co robi |
|---|---|
| T | Otwiera czat. / otwiera go z wpisanym ukośnikiem. |
| Enter, Esc | Wysyła, zamyka. |
| Strzałki w górę i w dół na czacie | Przywołują wysłane wiadomości. |
| Page Up, Page Down, kółko | Przewijają czat. |
| F1 | Otwiera albo zamyka Dziennik: twój postęp, Kodeks, mapę i zasady świata. |
| M | Otwiera albo zamyka mapę świata, zakładkę Dziennika. = i - albo kółko przybliżają; przeciągnij, żeby ją przesunąć; Spacja wyśrodkowuje ją na tobie. |

Minimapę pokazuje się albo ukrywa w Ustawienia > Interfejs.

## Na ekranie dotykowym

Sterowanie dotykowe pojawia się przy pierwszym dotknięciu i znika przy pierwszym klawiszu albo przycisku myszy. Ustawienia > Sterowanie zawiera wtedy jego ustawienia zamiast klawiszy.

| Akcja | Palce |
|---|---|
| Chodzenie | Lewy kciuk, gdziekolwiek po lewej: im dalej pchnięty, tym szybciej. |
| Sprint | Pchnij za pierścień; cofnij, żeby iść. |
| Wejście na blok | Wejdź w niego (Ustawienia > Sterowanie > Wchodź na bloki) albo Skok. |
| Rozglądanie | Przeciągnij po prawej albo z Niszcz, Użyj i Skok, kiedy są przytrzymane. |
| Rozbijanie, uderzanie | Przytrzymaj Niszcz (Uderz z bronią) albo przytrzymaj palec nieruchomo na świecie. |
| Użycie, stawianie, rozmowa | Użyj (mówi, co robi) albo stuknięcie w świat. |
| Wybór slotu | Stuknij go. |
| Wyrzucenie jednego przedmiotu, stosu | Stuknij albo przytrzymaj Wyrzuć, w Więcej. |
| Zoom | Rozsuń dwa palce po prawej albo Zoom w Więcej. |
| Otwarcie mapy | Stuknij minimapę. |
| Przeniesienie stosu do skrzyni, torby albo na pasek szybkiego dostępu | Przenieś, potem stuknij stos. |
| Połowa stosu | Przytrzymaj na nim palec. |

Celowanie to domyślnie Celownik: każde naciśnięcie działa na to, co jest na środku ekranu. Z Palcem naciśnięcie rozbija albo stawia w bloku pod palcem, narzędziem, blokiem albo pustą ręką; broń zachowuje celownik, tak samo wszyscy w grach przeciw innym graczom.

## Zmiana klawisza

Otwórz **Ustawienia** z menu głównego albo z menu gry (Esc) i przejdź do zakładki **Sterowanie**. Akcje są wymienione w czterech grupach, Ruch, Interfejs, Widok i Debug, każda z klawiszem **Główny** i **Dodatkowy**.

1. Kliknij slot klawisza albo wybierz go i naciśnij Enter lub Spację. Pokazuje „Naciśnij klawisz...”.
2. Naciśnij nowy klawisz. Esc anuluje. Shift, Ctrl i Alt też można przypisać.
3. Żeby wyczyścić slot, kliknij go prawym albo naciśnij na nim Delete lub Backspace.

Zmiany zapisują się od razu. Klawisz przypisany do dwóch akcji jest dozwolony, ale oba wiersze pokazują go na czerwono z ostrzeżeniem, tak samo klawisz, który wybiera też slot paska szybkiego dostępu. Pole wyszukiwania na górze (Ctrl + F) znajduje akcje po nazwie, grupie albo klawiszu. **Przywróć domyślne**, obok Wstecz, po potwierdzeniu oddaje każdej akcji jej domyślne klawisze.

Ta sama zakładka zawiera suwak **Czułość myszy** i przełącznik **Usprawnienia ekwipunku**. Przycisków myszy nie można przypisać na nowo.

## Zobacz też

- [[guide:first-day|Twój pierwszy dzień]]
- [[guide:combat|Walka]]: ciosy, naładowanie, trafienia krytyczne i tarcze.
- [[guide:commands|Komendy]]

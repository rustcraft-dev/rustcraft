# Zdrowie i głód

W trybie przetrwania masz **10 serc** (20 punktów zdrowia) i **10 udek** jedzenia (20 punktów). To jedzenie przywraca zdrowie, a wszystko, co robisz, powoli je zużywa. W trybie kreatywnym nie odnosisz obrażeń i nigdy nie jesteś głodny.

## Zdrowie

Zdrowie wraca samo, **1 punkt co 4 sekundy**, ale tylko wtedy, gdy twoje jedzenie wynosi **18 lub więcej** (9 pełnych udek). Każdy punkt wyleczony w ten sposób kosztuje 6 wyczerpania, więc to leczenie najszybciej opróżnia pełny pasek jedzenia. Poniżej 18 jedzenia leczą cię tylko mikstury i efekty jedzenia.

- [[HealingPotion|Mikstura leczenia]] daje od razu 4 punkty na poziom; [[RegenerationPotion|mikstura regeneracji]] leczy z czasem.
- [[FishChowder|Zupa rybna]] daje [[effect:Regeneration|Regenerację]] II na 10 s, [[GrilledGlowfin|grillowany świetlik]] [[effect:Regeneration|Regenerację]] I na 8 s. Zobacz [[page:effects|efekty statusu]].

### Nietykalność

Po trafieniu ignorujesz kolejne przez **0,5 sekundy**. Pustka, głód i trucizna nie czekają: ranią cię nawet wtedy.

## Głód

Głód ma dwie części. **Jedzenie** to rząd udek, który widzisz. **Nasycenie** to ukryta rezerwa ponad nim, zużywana najpierw. Zaczynasz i odradzasz się z pełnym jedzeniem i 5 nasycenia.

Twoje wysiłki sumują się jako **wyczerpanie**. Każde 4 wyczerpania zabierają 1 punkt nasycenia albo 1 punkt jedzenia, kiedy nasycenie się skończy.

| Co robisz | Wyczerpanie |
|---|---:|
| Sprint po ziemi | 0,1 na blok |
| Ruch w wodzie albo lawie | 0,01 na blok |
| Skok | 0,05 |
| Skok w trakcie sprintu | 0,2 |
| Rozbicie bloku | 0,005 |
| Cios, który trafia stworzenie | 0,1 |
| Odniesienie obrażeń | 0,1 na trafienie |
| Wyleczenie 1 punktu zdrowia | 6 |

Chodzenie nic nie kosztuje, latanie też nie. Sprint na 40 bloków kosztuje jeden punkt nasycenia albo jedzenia.

### Sprint i głodowanie

- Do sprintu potrzebujesz **7 jedzenia lub więcej**: przy 6 lub mniej (3 udka) nie możesz.
- Przy **zupełnym braku jedzenia** głodujesz: 1 obrażenie co 4 sekundy. Głód **może cię zabić**.

## Jedzenie

Trzymaj jedzenie i przytrzymaj przycisk użycia (prawy klik) przez 1,6 sekundy: jeden przedmiot na użycie. Puść przed końcem, a nic nie zostanie zjedzone.

- Nie możesz jeść z pełnym paskiem jedzenia, chyba że jedzenie daje też efekt.
- Jedzenie rośnie do 20. Nasycenie rośnie, ale nigdy ponad twoje jedzenie: jedz, kiedy twój pasek jest niski, żeby zachować całe.
- Zupy i gulasze, jak [[MushroomSoup|zupa grzybowa]], oddają swoją [[Bowl|miskę]].
- [[MilkBucket|Wiadro mleka]] usuwa wszystkie efekty statusu i oddaje [[Bucket|wiadro]]. Nie można go wypić, kiedy nie masz żadnego efektu.

Co przywraca każde jedzenie, znajdziesz na [[page:food|stronie jedzenia]].

## Upadki

Upadek z 3 bloków lub mniej nie szkodzi. Powyżej tego odnosisz **1 punkt na blok**, zaokrąglony do najbliższego bloku, więc upadek z 23 bloków zabija cię przy pełnym zdrowiu. Zbroja nie łagodzi lądowania. Na Przełęczy upadek boli dwa i pół raza bardziej: zabija 12 bloków.

{{table health.falls | Upadek (bloki) | Obrażenia | Serca | Wszystkie 10}}

- Lądowanie w wodzie, wspinanie się po [[Ladder|drabinie]] albo latanie zeruje upadek.
- Jazda na [[mob:Horse|koniu]] odejmuje 3 bloki od twojego upadku.
- Upadek rani zwierzęta i wrogie stworzenia tak samo jak ciebie, z wyjątkiem: [[mob:Cat]] i [[mob:Chicken]]. Twój wierzchowiec otrzymuje takie same obrażenia jak ty.
- Z [[KneePads|nakolannikami]] naciśnięcie Ślizg / przewrót dokładnie w chwili lądowania, trochę przed albo po, robi **przewrót** do przodu: bloki ponad bezpieczne 3 liczą się w połowie, a przewrót zamienia część upadku w prędkość. Zobacz [[guide:controls|Sterowanie]].
- Śmiertelny upadek w ciągu 3 sekund od trafienia przez stworzenie jest przypisywany temu stworzeniu: „zrzucił cię z krawędzi”.

## Powietrze i tonięcie

Wstrzymujesz oddech na **15 sekund**, co pokazuje 10 bąbelków po 1,5 s. Powietrze ubywa tylko wtedy, gdy twoje *oczy* są w wodzie albo lawie, i wraca w 2,5 s, kiedy znowu oddychasz. Bez powietrza odnosisz **2 obrażenia co sekundę**.

[[WaterBreathingPotion|Mikstura oddychania pod wodą]] nie pozwala powietrzu się skończyć. Skradanie obniża twoje oczy, więc może schować ci głowę pod powierzchnię, nad którą inaczej byś oddychał.

## Ogień, lawa i magma

| Źródło | Obrażenia | Płonięcie potem |
|---|---|---|
| Dotknięcie ognia | 1 od razu, potem 1 co sekundę, dopóki płoniesz | Co najmniej 4 s |
| Lawa | 4 od razu, potem 4 co 0,5 s, dopóki w niej jesteś | Co najmniej 15 s |
| [[Magma]] | Jak dotknięcie ognia, dopóki stoisz na niej, nie skradając się | Co najmniej 4 s |

- Lawa spowalnia cię też do 30% twojej prędkości.
- Dotknięcie wody gasi ogień, tak samo deszcz padający ci na głowę pod gołym niebem. Ani jedno, ani drugie nie działa, kiedy wciąż jesteś w lawie.
- Zbroja zmniejsza obrażenia od ognia i lawy.
- [[FireResistancePotion|Mikstura odporności na ogień]] daje ci odporność na ogień, lawę i magmę.

## Pustka

Spadnięcie poniżej **Y -114**, 50 bloków pod dnem świata, zabija cię od razu w trybie przetrwania, niezależnie od zdrowia i zbroi. W trybie kreatywnym po prostu wracasz na spawn świata.

## Śmierć

Ekran śmierci mówi, co cię zabiło:

| Przyczyna | Komunikat |
|---|---|
| Upadek | Za mocno uderzyłeś o ziemię |
| Upadek w ciągu 3 s od trafienia przez stworzenie | … zrzucił cię z krawędzi |
| Stworzenie | Dopadł cię … |
| Strzała | … cię zastrzelił albo Dopadła cię strzała |
| Ogień albo płonięcie | Stanąłeś w płomieniach |
| Lawa | Próbowałeś pływać w lawie |
| Brak powietrza | Zabrakło ci powietrza |
| Brak jedzenia | Umarłeś z głodu |
| Pustka | Wypadłeś ze świata |

Sama trucizna nigdy nie zabija: zatrzymuje się na 1 punkcie zdrowia.

### Co upuszczasz

- Wszystko, co miałeś przy sobie: każdy slot ekwipunku, zbroję, siatkę wytwarzania i stos na kursorze. Leży tam, gdzie zginąłeś, przez **5 minut**, a potem znika.
- Całe twoje doświadczenie przepada. Tam, gdzie zginąłeś, zostaje kula warta **jego połowę**, najwyżej 400 punktów.
- Miejsce twojej śmierci jest zaznaczone na mapie jako punkt orientacyjny.
- W trybie kreatywnym nic nie wypada.

## Odrodzenie i śpiwór

Wracasz z pełnym zdrowiem, pełnym jedzeniem, 5 nasycenia i pełnym powietrzem, już nie płonąc i bez efektów statusu.

Odradzasz się przy swoim [[Bedroll|śpiworze]], jeśli go użyłeś, a w przeciwnym razie na spawnie świata. Śpiwór to łóżko długie na dwa bloki, z poduszką z dala od ciebie. Użycie go, w dzień albo w nocy, czyni go twoim punktem odrodzenia („Punkt odrodzenia ustawiony”). Jeśli od tego czasu został zniszczony, wracasz na spawn świata, o czym się dowiadujesz.

Nocą albo w czasie burzy z piorunami użycie śpiwora dodatkowo kładzie cię w nim, chyba że w pobliżu jest potwór albo śpi w nim inny gracz, a ekran ciemnieje, kiedy zasypiasz. Skocz albo skradaj się, żeby wstać przed rankiem; zranienie też cię budzi. Kiedy śpi każdy żywy gracz online, czas przeskakuje do wschodu słońca, burza się przejaśnia, a wszyscy wstają obok swojego łóżka. Przespana noc nie liczy się do osiągnięcia „Wciąż tu o świcie”.

## Wskazówki

- Przed walką utrzymuj jedzenie na 18 lub wyżej, inaczej nie będziesz się leczyć między ciosami.
- Pieczone mięso syci dużo bardziej niż surowe: upiecz je w [[page:smelting|piecu]].
- Wylej wodę w długi spadek albo zejdź po drabinie, zamiast skakać. Zobacz też [[guide:combat|walkę]], żeby poznać zbroję, i [[guide:depths|głębiny]], żeby poznać jeziora lawy.

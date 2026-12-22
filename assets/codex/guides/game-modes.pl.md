# Tryby gry

Świat tworzy się z trybem gry, poziomem trudności i typem świata, wybranymi w oknie **Nowy
świat** na ekranie Jeden gracz (Ctrl + N). Tryb gry i poziom trudności można później
zmienić komendą; typu świata nie.

## Przetrwanie i Kreatywny

Są cztery tryby gry. Domyślny to Przetrwanie.

|  | Przetrwanie | Kreatywny |
|---|---|---|
| Obrażenia | Ranią cię upadki, stworzenia, ogień, lawa, tonięcie i głód | Nic cię nie rani |
| Głód i powietrze | Jedzenie ubywa, pod wodą kończy się powietrze | Nigdy |
| Zdrowie | Wraca tylko wtedy, gdy jedzenie wynosi 18 lub więcej | Wraca samo, 1 punkt co 4 s |
| Latanie | Nie | Tak, F albo podwójny skok je przełącza; bloki zatrzymują cię jak pieszo |
| Przedmioty | Wykopane, wytworzone, znalezione | Brane z przeglądarki przedmiotów obok ekwipunku |
| Zaklinanie i kowadło | Kosztują poziomy doświadczenia | Za darmo |
| Łuki i kusze | Zużywają strzałę albo bełt na strzał | Nie potrzebują amunicji |
| Efekty od stworzeń | Trucizna, spowolnienie i inne działają | Nigdy; mikstury nadal działają |
| Śmierć | Upuszczasz wszystko, co masz przy sobie | Nic nie upuszczasz |
| Osiągnięcia | Zdobywane | Niezdobywane; liczy się tylko czas gry |

W trybie kreatywnym katalog przeglądarki przedmiotów daje przedmioty: kliknięcie daje pełny stos na
kursor, prawy klik jeden przedmiot, a Shift + klik pełny stos do ekwipunku. Stos
upuszczony z powrotem na katalog zostaje zniszczony. Przejście z trybu kreatywnego do przetrwania w trakcie lotu stawia
cię z powrotem na nogi.

### Przygoda

Trzeci tryb, Przygoda, to Przetrwanie, w którym nie niszczysz ani nie stawiasz bloków: nie ma też wiader,
ognia, orania ani sadzenia. Drzwi, dźwignie, przyciski i krzesła nadal działają. To tryb
map sieci oficjalnej.

### Obserwator

Czwarty tryb, Obserwator, pozwala ci rozglądać się niewidzianym: zawsze latasz, przez bloki, nikt
cię nie widzi i niczego nie dotykasz. Nie niszczysz, nie stawiasz ani nie używasz bloków, nie zadajesz ani nie przyjmujesz ciosów
i niczego nie podnosisz; stworzenia cię ignorują. **/spectator** go włącza, a ponownie użyte przywraca
tryb, który miałeś wcześniej.

### Zmiana trybu

Wpisz **/gamemode creative**, **/gamemode survival** albo **/gamemode adventure** (albo **/gamemode spectator**) na czacie (T). Zmienia to tylko twój
własny tryb. W świecie jednego gracza zawsze możesz tego użyć; na serwerze potrzebne są uprawnienia operatora. Zobacz
[[guide:commands|Komendy]].

Tryb każdego gracza jest z nim zapisywany. Tryb wybrany dla świata to ten, w którym zaczynają nowi
gracze.

## Poziom trudności

Poziom trudności należy do świata i dotyczy wszystkich, którzy w nim są. Zmienia to, jak mocno uderzają wrogie
stworzenia i czy w ogóle istnieją. Domyślny to Normalny.

| Poziom trudności | Co robi |
|---|---|
| Pokojowy | Brak wrogich stworzeń. Te, które już są w świecie, zostają usunięte. Matka Żaru nigdy się nie budzi. |
| Łatwy | Cios o sile *d* zadaje jej połowę plus 1, zaokrągloną w dół, i nigdy więcej niż *d*. |
| Normalny | Ciosy zadają pełne obrażenia. |
| Trudny | Ciosy zadają półtora raza więcej, z zaokrągleniem w dół. |

Ile wynoszą ciosy niektórych wrogów, w punktach zdrowia (masz 20):

{{table game-modes.blows | Stworzenie | Łatwy | Normalny | Trudny}}

Wrogowie uderzają też mocniej, im głębiej schodzisz: zobacz [[guide:depths|Głębiny]]. Zbroja zmniejsza te
ciosy (zobacz [[page:armour|Zbroja]]). Poziom trudności nie zmienia upadków, ognia, tonięcia ani głodu.

Zmień go komendą **/difficulty peaceful**, **easy**, **normal** albo **hard**. Na poziomie Pokojowym
wrogowie znikają w następnym takcie.

## Typy świata

| Typ | Jak wygląda świat |
|---|---|
| Domyślny | Kontynenty, morza i wszystkie biomy w zwykłym rozmiarze. |
| Duże biomy | Biomy dwa razy większe, a z nimi kontynenty. |
| Archipelag | Wyspy rozsiane po szerokim morzu. |
| Jeden biom | Jeden biom wszędzie. |

Zobacz [[page:biomes|biomy]], żeby poznać każdy z nich.

Okno Nowy świat oferuje typy Domyślny, Duże biomy i Archipelag. Świat z jednym biomem tworzy
serwer dedykowany, kiedy tworzy swój świat:

**rustcraft-server --world-type single-biome --biome desert**

Biom podaje się jego kluczem, na przykład **plains**, **jungle** albo **ice_spikes**. Opcje serwera
**--world-type**, **--game-mode** i **--difficulty** dotyczą tylko świata, który tworzy:
istniejący świat zachowuje własne. Zobacz [[guide:multiplayer|Wielu graczy]].

Pole ziarna w oknie Nowy świat przyjmuje liczbę od 0 do 4294967295; pozostawione puste daje
losowe ziarno.

## Zobacz też

- [[guide:first-day|Twój pierwszy dzień]] w trybie przetrwania
- [[guide:health|Zdrowie i głód]]
- [[guide:controls|Sterowanie]]

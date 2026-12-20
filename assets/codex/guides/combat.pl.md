# Walka

Cios zadaje pełne obrażenia dopiero wtedy, gdy twoja broń się naładuje. Odczekaj między zamachami, uderzaj w trakcie spadania, żeby zadać trafienie krytyczne, a to, co oddają stworzenia, niech przyjmą zbroja i tarcza. Każda broń jest wymieniona na [[page:weapons|stronie broni]], każda część zbroi na [[page:armour|stronie zbroi]].

## Walka wręcz

Kliknij lewym stworzenie w zasięgu, żeby je uderzyć. Miecz, [[Spear|włócznia]], buzdygan i [[Dagger|sztylet]] tylko uderzają: nie rozbijają żadnego bloku poza łóżkiem. Obrażenia ciosu powstają w czterech krokach:

1. **Obrażenia broni**: 1 gołą ręką albo czymkolwiek, co nie jest bronią, plus 1 na poziom Ostrości.
2. **Efekty**: [[effect:Strength|Siła]] dodaje 3 na poziom, [[effect:Weakness|Osłabienie]] odejmuje 2 na poziom, nigdy poniżej 1.
3. **Naładowanie**: pełny cios zadaje wszystko, cios wyprowadzony od razu tylko jedną piątą. Pomiędzy rośnie z kwadratem naładowania: w połowie naładowany daje 40%.
4. **Trafienie krytyczne** mnoży wynik przez 1,5. Każdy cios zadaje co najmniej 1.

### Broń i naładowanie

Przytrzymanie przycisku wyprowadza kolejny zamach, gdy tylko broń się naładuje. Przełączenie na inny przedmiot zaczyna naładowanie od zera. Goła ręka ładuje się w 0,4 s.

{{table combat.melee | Broń | Obrażenia | Naładowanie | Obrażenia na sekundę | Zużycie na cios | Wytrzymałość | Brak | Nigdy się nie zużywa}}

Miecze zadają 4, siekiery 6, a pozostałe narzędzia 2, plus 1 za kamień albo brąz, 2 za żelazo i 3 za diament; drewno i złoto nic nie dodają. Kilof zastępuje tu łopatę i motykę, które uderzają tak samo.

### Trafienia krytyczne

Cios naładowany w co najmniej 90%, gdy **spadasz** (w powietrzu, w dół, nie latając ani nie pływając), jest krytyczny: **x1,5 obrażeń**. Skocz, a potem uderz w drodze w dół.

### Zamachy obszarowe

Cios mieczem naładowany w co najmniej 90%, gdy stoisz **na ziemi**, zahacza też inne stworzenia: każde w promieniu 2 bloków od celu i przed tobą dostaje jedną trzecią obrażeń (co najmniej 1).

### Zasięg i odrzut

- Sięgasz stworzeń **3 bloki** od oczu albo **5 włócznią**.
- Pełny cios odrzuca stworzenie z prędkością 6 bloków na sekundę, pospieszny z połową tego. Buzdygan odrzuca 2,2 razy dalej.
- Trafionego stworzenia nie można zranić ponownie przez 0,5 s, a trafione zwierzę ucieka przez 5 s.
- Cios w innego gracza jest oceniany tam, gdzie pokazywał go twój ekran, do 300 ms wstecz: przez ping nie chybiasz gracza, którego trafiłeś na ekranie. To, czy jest ranny, czy zablokowany tarczą, czy jeszcze chroniony po trafieniu, ocenia się według stanu obecnego, a gracz, który od tego czasu schował się za ścianę albo wyszedł poza zasięg, nie zostaje trafiony.
- Cios potwierdzony przez serwer zatrzymuje obraz na moment, dłużej przy ciosie krytycznym, przewróconej tarczy albo ciosie zabójczym, i sypie iskrami po trafionej stronie: białymi, złotymi przy ciosie krytycznym, niebieskimi przy ciosie zatrzymanym przez tarczę, drzazgami przy przewróconej tarczy. Cios, który odbierasz, pokazuje swoją stronę czerwonym znakiem wokół celownika. Każda broń świszcze przy zamachu i zostawia ślad ostrza w kolorze twojej drużyny, a cios brzmi zbroją, w którą trafia.
- Kora [[mob:Stumpling|Pniaczka]] paruje ciosy od przodu. Siekiera wybija go z gardy na 4 sekundy, a siekiery zadają mu 1,5 raza więcej obrażeń.

### Zużycie broni

Każdy cios, który trafia, zużywa miecz, buzdygan albo [[Dagger|sztylet]] o 1, a każde inne narzędzie o 2: siekiera albo kilof użyte jako broń zużywają się dwa razy szybciej. Włócznia i toporek do rzucania nigdy się nie zużywają. Naprawiaj zużytą broń na [[Anvil|kowadle]] (zobacz [[page:enchanting|zaklinanie i kowadło]]).

## Skrzyżowane ostrza

Zasada /gamerule combat wybiera, jak walczą gracze: **crossed** (domyślnie) albo **classic**. Wszystko powyżej to zasady klasyczne; przy skrzyżowanych ostrzach, których używa każdy świat, chyba że operator ustawi classic, broń walczy tak, jak opisano niżej.

### Rytm

- Nie ma pospiesznych ciosów: kliknięcie uderza dopiero, gdy broń się naładuje, zawsze z pełnymi obrażeniami. Kliknięcie do 0,15 s za wcześnie jest zapamiętywane i uderza, gdy tylko może.
- Wskaźnik naładowania pod celownikiem robi się **złoty**, gdy jest pełny, na 0,25 s: cios w tym oknie łączy się w serię. Trzeci cios serii to **wykończenie**: bierze zamach przez 0,12 s, co widzi przeciwnik, odrzuca dwa razy dalej i w górę, ogłusza dłużej, a twój następny cios czeka 0,2 s dłużej.
- Cios w powietrzu po 0,25 s spadania albo skoku jest **powietrzny**: x1,25 obrażeń. Krytyków z wyskoku już nie ma.

### Cios przytrzymany

Przytrzymaj przycisk 0,26 s, żeby ładować cios przytrzymany swojej broni; ostrze świeci na złoto dla wszystkich. Puść po 0,44 s ładowania, łącznie 0,7 s przytrzymania, a uderzy, gdy broń się naładuje (zobacz Arsenał niżej; miecz robi **wypad**: krok szermierza na półtora bloku po ziemi, potem ciężki cios, x1,35 obrażeń, odrzut 8 bloków na sekundę, 45 postawy; puszczony w powietrzu wypad przepada). Puść wcześniej, a uderzy tylko pierwszy cios. Uniesienie gardy w trakcie ładowania to **zwód**: kosztuje cię 15 postawy.

Kiedy ładujesz, idziesz z mniej więcej dwiema trzecimi prędkości, chyba że z włócznią. Broń cofa się w twojej dłoni, a wskaźnik pod celownikiem wypełnia się na bursztynowo; naładowany wskaźnik robi się złoty, broń drży i słychać kliknięcie. Kiedy twoje kliknięcie rozbija blok, w który celujesz, jak siekiera drzewo, kopiesz i nic się nie ładuje.

### Garda i parowanie

- Przytrzymaj przycisk użycia z mieczem, włócznią albo sztyletem i bez tarczy w drugiej ręce, żeby unieść **gardę**: unosi się od razu, **połowi obrażenia** każdego ciosu z przedniej połowy wokół ciebie, nie ogłusza cię, a idziesz z jedną trzecią prędkości. Nie zatrzymuje pocisków.
- Garda uniesiona **0,17 s lub mniej** przed ciosem to **idealne parowanie**: nadal połowa obrażeń, ale bez utraty postawy, złoty błysk i dzwonek, a atakujący zatacza się przez 0,6 s. Twój następny cios w niego w ciągu 1,1 s to **riposta**: x1,5 obrażeń.
- Tarcza zatrzymuje obrażenia w całości. Też unosi się od razu i traci o połowę mniej postawy. Jej idealne parowanie nikogo nie zatacza, ale odsyła strzałę tam, skąd przyleciała.
- Także przeciw stworzeniom garda połowi cios, a tarcza go zatrzymuje; idealne parowanie każe stworzeniu odczekać, zanim znowu uderzy.

### Postawa

Twoja postawa mieści 100 punktów, pokazanych pod wskaźnikiem naładowania, dopóki nie jest pełna. Każdy cios, który trafia w gardę, ją wyczerpuje: 18 za zwykły cios, 30 za wykończenie, 45 za wypad, 35 za rąbnięcie, 40 za pikowanie albo ciężki cios stworzenia; siekiera wyczerpuje 1,6 raza więcej, a tarcza połowę. Dwa rąbnięcia siekierą łamią pełną gardę: żadna inna broń nie robi tego w dwóch ciosach. Wraca w tempie 28 na sekundę po 0,9 s bez gardy. Przy 0 twoja **garda pęka**: zataczasz się przez 0,95 s, cios w ciebie w ciągu 1,3 s to riposta, a twoja postawa wraca do 55. To zastępuje 5 sekund, na które przewracała się tarcza.

### Ogłuszenie

Gracz trafiony przez innego nie ma chwili nietykalności: zamiast tego jest **ogłuszony**, przez 0,23 s po zwykłym ciosie, 0,52 s po wykończeniu i 0,48 s po ciosie przytrzymanym. Ogłuszony albo zataczający się nie może uderzać, unosić gardy ani się ślizgać i porusza się powoli. Każdy cios serii zadaje o 15 % mniej niż poprzedni (x0,85, x0,72...), aż cel wróci na ziemię i przestanie być ogłuszony. Ciosy stworzeń, upadki i ogień wciąż zostawiają chwilę nietykalności.

### Żywy odrzut

- Cios **dodaje** swoje pchnięcie do ruchu, w którym już byłeś, zamiast go zastępować: bieg na przeciwnika odbiera mu część, cios w powietrzu po innym odrzuca dalej. Zwykły cios odrzuca na mniej więcej blok i ćwierć, wykończenie na mniej więcej dziewięć. Skradanie już go nie połowi.
- Odrzucony, przytrzymaj kierunek, żeby wygiąć lot: wzdłuż niego lecisz o jedną piątą dalej, przeciw niemu o jedną piątą krócej, w poprzek trochę w tę stronę.
- **Tech**: odrzucony, naciśnij klawisz ślizgu i przewrotu mniej niż 0,22 s przed lądowaniem, a od razu wstajesz w przewrocie, w stronę, którą trzymasz, wolny od ogłuszenia, z zakończoną serią trafień i 0,22 s nietykalności. Nakolanniki niepotrzebne. Połowi też upadek, ale nie na Przełęczy, gdzie nic go nie łagodzi.
- **Rozbicie o ścianę**: rzucony w ścianę szybciej niż 6,5 bloku na sekundę (wykończenie, cios przytrzymany, buzdygan) rozbijasz się o nią w pyle i odłamkach: leżysz przez 0,65 s, nie mogąc się ruszać ani uderzać, a następny cios, który odbierzesz w ciągu 1,1 s, to riposta. Stworzenia rzucone w ścianę twoimi ciosami też się rozbijają: leżą chwilę nieruchomo i dostają x1,5 od twojego następnego ciosu.

### Ciosy z rozpędu

- **Rozpęd**: cios zadany w biegu na przeciwnika trafia mocniej i odrzuca dalej, o maksymalnie 30 %: nic przy chodzie, tym więcej, im szybciej pędzisz w jego stronę, całość od 16 bloków na sekundę (ślizg w dół zbocza, zryw Skrzydeł burzy, wymach na kotwiczce). Cios w ciągu 0,4 s od odbicia od ściany zyskuje co najmniej 15 %. Cios, który zyskuje 10 % lub więcej, wybucha ciepłym żarem z cięższym łupnięciem. Wypad miecza to jego własny krok i nic więcej nie zyskuje.
- **Unik**: na ziemi z mieczem, siekierą, włócznią, buzdyganem albo sztyletem klawisz ślizgu i przewrotu robi krok na 3 bloki (2 ze sztyletem) w stronę, którą trzymasz, albo do tyłu, jeśli nic nie trzymasz, a żaden cios gracza nie dotyka cię przez 0,15 s. Możesz zrobić unik z gardy, nie w ogłuszeniu, raz na 0,65 s. Sprint w klawisz nadal robi ślizg, kiedy nosisz nagolenniki ślizgowe. Żadne akcesorium niepotrzebne; tam, gdzie ślizgi są zakazane, unik też.
- **Podcięcie**: ślizg w gracza zwala go z nóg, raz na ślizg: 2 obrażenia, podrzucenie i ogłuszenie na 0,4 s.
- **Pikowanie**: w powietrzu, co najmniej półtora bloku nad ziemią, przytrzymaj Skradanie i kliknij bronią do walki wręcz: nurkujesz prosto w dół z prędkością 24 bloków na sekundę. Tam, gdzie lądujesz, fala uderzeniowa wstrząsa każdym graczem i stworzeniem w promieniu 2,8 bloku: x1,2 obrażeń twojej broni (7 żelaznym mieczem), 40 postawy z gardy, 0,56 s ogłuszenia, podrzucenie i odrzut. Żadna garda nie paruje go idealnie. Potem dochodzisz do siebie przez 0,26 s, nie mogąc uderzać, unosić gardy ani robić uników. Skok z płaskiej ziemi jest za niski na pikowanie.

### Arsenał

Każda broń ma własne stuknięcie, cios przytrzymany, pikowanie i przycisk użycia:

- **Miecz**: lekki, lekki, wykończenie; przytrzymany, wypad. Pełny cios na ziemi zahacza też graczy obok celu i przed tobą: każdy dostaje jedną trzecią.
- **Siekiera**: przytrzymana, **rąbnięcie** (x1,25 obrażeń, 35 postawy, 56 z ciężarem siekiery): dwa łamią pełną gardę. Jej pikowanie to uderzenie w ziemię, które wyczerpuje gardę tak jak jej ciosy. Przycisk użycia **zahacza** zamiast unosić gardę: uniesiona garda albo tarcza przed tobą zostaje odciągnięta na 1,5 s, raz na 2,5 s.
- **Włócznia**: stuknięcia sięgają 5 bloków; przytrzymana, **szarża**, której obrażenia rosną z twoją prędkością w stronę przeciwnika, do dwukrotności przy 13 blokach na sekundę (o połowę więcej w sprincie). Jej pikowanie to **nurkowanie**: x1,5 obrażeń w promieniu 2 bloków. Jej długa garda odpycha tego, kto w nią uderza.
- **Buzdygan**: powolne ciosy, które odrzucają 2,2 razy dalej; przytrzymany, **wstrząs**, który trzęsie każdym graczem i stworzeniem w promieniu 3 bloków od twoich stóp (x0,8 obrażeń, podrzucenie), tylko na ziemi. Jego pikowanie **miażdży** mocniej z wyższa: +10 % za każdy blok spadku ponad półtora bloku, do dwukrotności. Nie ma gardy (tarcza wciąż się unosi), ale trzyma się na nogach przez cały zamach: od ładowania do 0,35 s po ciosie odbierane ciosy ranią, ale ani nie ogłuszają, ani nie odrzucają.
- **[[Dagger|Sztylet]]**: szybki (0,3 s), lekki i **dwa razy mocniejszy w plecy**: cios z kąta do 60° od kierunku prosto za przeciwnikiem. Przytrzymany zostaje **rzucony**: x1,5 obrażeń tam, gdzie wyląduje, i spada tam jako on sam, do podniesienia. Jego pikowanie jest jak miecza, a jego unik to krok na 2 bloki.
- **Tarcza w ręce**: stuknięcie to **uderzenie tarczą**: małe obrażenia, pchnięcie, a przeciwnik zatacza się przez 0,25 s.
- **Goła ręka**: stuknięcie to **pchnięcie**: 1 punkt i silne odepchnięcie, dość, żeby zrzucić przeciwnika z krawędzi.

### Dla widzów

- **Paski pojedynku**: kiedy dwaj gracze wymieniają ciosy w odległości do 8 bloków od siebie przez 3 sekundy i nikt inny nie bierze udziału w ich walce, na górze ekranu pojawiają się paski: nazwa, zdrowie i postawa każdego oraz trafienia, które połączył w serię (od 2, z nie więcej niż 1,5 s między dwoma). Znikają 4 sekundy po ostatniej wymianie. Widzisz swój pojedynek, inaczej pojedynek gracza, którego obserwujesz, inaczej najbliższy w promieniu 32 bloków.
- **Najlepsze akcje**: wiersz po lewej stronie ekranu przez 4 sekundy mówi, kto co zrobił komu: idealne parowanie, na które odpowiedziała riposta w ciągu 1,5 s, pęknięta garda, rozbicie o ścianę, pikowanie i wypchnięcie z pola (gracz zrzucony z półki, który spada 4 bloki). Widzisz te, w których bierzesz udział, te gracza, którego obserwujesz, i te w promieniu 32 bloków.
- **Kamera pojedynku**: kiedy kamera widza w minigrze śledzi gracza w pojedynku, kadruje obu walczących z boku, przybliża się na moment po idealnym parowaniu i zwalnia przy ciosie zabójczym.
- **Killcam**: powalony przez innego gracza oglądasz ostatnie 3 sekundy jeszcze raz jego oczami przed ekranem śmierci. Skocz albo kliknij, żeby je pominąć.
- **[[mob:TrainingDummy|Manekin treningowy]]**: manekin z jajka spawnu, w trybie kreatywnym, który nigdy nie pada i podaje nad paskiem szybkiego dostępu obrażenia każdego ciosu oraz to, jak trzymał się rytmu złotego okna. Skradaj się i kliknij go prawym, żeby oddawał powoli, do ćwiczenia gardy i parowania.
- **Pojedynek**: w poczekalni Klatki opcja **Zasady: Pojedynek** zmienia grę dwóch graczy w pojedynek na skrzyżowane ostrza: najlepszy z 3 rund, bez odrzutu, z którego można spaść, i bez środka do zajęcia, zdrowie, które nie wraca, a rundę wygrywa ostatni stojący albo, po czasie, ten z większym zdrowiem. Jego panel boczny liczy pojedynki wygrane przez każdego gracza.

## Broń dystansowa

Przytrzymaj przycisk użycia (prawy klik), żeby naciągnąć, puść, żeby strzelić.

### Łuk

[[Bow|Łuk]] jest w pełni naciągnięty po 1 sekundzie; puszczony przed 0,15 s nic nie wystrzeli. Strzała leci z prędkością do 42 bloków na sekundę i opada łukiem. Każdy poziom Mocy łuku dodaje 1 obrażenie. Każdy strzał zużywa jedną [[Arrow|strzałę]] i zużywa łuk o 1. Kiedy naciągasz, idziesz z 40% prędkości.

{{table combat.arrows | Naciągnięcie | Obrażenia strzały}}

### Kusza

[[Crossbow|Kusza]] ładuje się 1,25 s i strzela tylko w pełni załadowana. Jej [[Bolt|bełt]] zawsze zadaje **11 obrażeń** i przebija 2 stworzenia, zanim zatrzyma się w trzecim.

### Toporek do rzucania

[[ThrowingAxe|Toporek do rzucania]] bierze się do tyłu przez maksymalnie 0,6 s i rzuca: 4 obrażenia przy szybkim rzucie, 8 przy pełnym. Spada na ziemię jako on sam, do podniesienia. W walce wręcz uderza za 5 w tempie siekiery.

### Mikstury rozpryskowe

[[SplashPoisonPotion|Rozpryskowa mikstura trucizny]], [[SplashSlownessPotion|rozpryskowa mikstura spowolnienia]] i [[SplashWeaknessPotion|rozpryskowa mikstura osłabienia]] rzuca się jak toporek do rzucania (0,6 s na pełny rzut) i pękają tam, gdzie wylądują. Same nie zadają obrażeń: każdy w promieniu 4 bloków dostaje efekt, w pełni w środku i w połowie na brzegu. Zobacz [[page:alchemy|alchemię]].

Strzały, bełty i rzucone toporki trafiają zarówno graczy, jak i stworzenia, a tarcza je zatrzymuje. W trybie kreatywnym strzelanie nie zużywa amunicji.

## Tarcza

Przytrzymaj przycisk użycia, żeby unieść [[Shield|tarczę]]. Unosi się przez 0,25 s, a kiedy jest uniesiona, idziesz z połową prędkości i nie możesz biec sprintem.

- Zatrzymuje każdy cios i strzał z **przedniej połowy** wokół ciebie, mierzonej płasko na ziemi.
- Zużywa się o obrażenia, które zatrzymuje (co najmniej 1 na trafienie): łącznie 336 punktów.
- Szarża [[mob:Roller|Turlaka]] albo cios [[mob:EmberMother|Matki Żaru]] przewraca ją na 5 sekund.
- Działa tylko **w ręce**: głównej albo w **drugiej ręce**, kiedy główna trzyma miecz, siekierę, włócznię, buzdygan, sztylet albo nic, więc możesz walczyć i blokować naraz. Zostawiona gdzie indziej na pasku szybkiego dostępu nic nie robi.
- Nie można jej unieść, kiedy jedziesz wierzchem, naciągasz łuk albo trzymasz jedzenie.

## Zbroja

Każdy punkt zbroi pochłania **4%** trafienia. Każdy poziom Ochrony na dowolnej części dodaje 1% więcej. Punkty zbroi liczą się do 20, a suma nigdy nie przekracza 90%. To, co pochłonięte poniżej całego punktu, przechodzi na następne trafienie, więc redukcja jest dokładna na dłuższą metę.

{{table combat.armour | Materiał | Hełm | Napierśnik | Spodnie | Buty | Pełny zestaw | Pochłania | Skóra | Brąz | Żelazo | Diament}}

Pełny diamentowy zestaw z Ochroną III na wszystkich czterech częściach pochłania 76 + 12 = 88% trafienia.

### Wytrzymałość

Każde trafienie, które zbroja zmniejsza, zużywa każdą noszoną część o 1.

{{table combat.durability | Materiał | Hełm | Napierśnik | Spodnie | Buty | Skóra | Brąz | Żelazo | Diament}}

### Czego zbroja nie zmniejsza

Zbroja pochłania ciosy i rzuty stworzeń, strzały, ogień i lawę. **Nic** nie robi przeciw upadkom, pustce, tonięciu, głodowi ani truciźnie. Zobacz [[guide:health|zdrowie i głód]].

## Wrogie stworzenia i poziom trudności

Poziom trudności świata zmienia siłę ciosów wrogów. Na poziomie **Pokojowy** nie ma ich wcale. **Łatwy** mniej więcej połowi cios (połowa plus 1), **Trudny** dodaje połowę. Pod ziemią wróg zrodzony w Głębinach jest 1,5 raza silniejszy, a zrodzony w Piecu dwa razy silniejszy, zanim zostanie zastosowany poziom trudności (zobacz [[guide:depths|głębiny]]).

{{table combat.strikes | Stworzenie | Łatwy | Normalny | Trudny}}

Obrażenia jednego ciosu na powierzchni, w punktach zdrowia (2 na serce), przed zbroją. Każde stworzenie jest opisane na [[page:creatures|stronie stworzeń]].

## Doświadczenie

Stworzenie, które zabijesz, zostawia kulę doświadczenia. Dają je tylko wrogowie, [[mob:Mossback|Mchogrzbiet]] i ryby: inne zwierzęta i wieśniacy nie dają nic. Wrogowie zrodzeni w Głębinach dają 1,5 raza więcej, w Piecu dwa razy więcej.

{{table combat.experience | Stworzenie | Doświadczenie}}

Wydawaj doświadczenie przy [[EngravingTable|stole grawerskim]] i [[Anvil|kowadle]].

## Wierzchem do boju

Kiedy jedziesz na [[mob:Horse|koniu]], [[mob:Donkey|ośle]] albo [[mob:Mule|mule]], twój wierzchowiec przyjmuje połowę każdego ciosu, który stworzenie w ciebie wymierza, zaokrągloną w górę, a ty resztę: cios za 3 rani wierzchowca za 2, a ciebie za 1. W siodle nie można unieść tarczy. Zobacz [[guide:animals|oswajanie, rozmnażanie i jazdę]].

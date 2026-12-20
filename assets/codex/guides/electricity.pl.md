module: rustcraft:electricity
# Elektryczność

Elektryczność przenosi energię z maszyn, które ją wytwarzają, do maszyn, które jej używają. Spalaj paliwo w [[CombustionGenerator|generatorze spalinowym]] albo bierz ją ze słońca, wiatru, wody i burz; poprowadź [[PowerCable|kable zasilające]] do swoich maszyn; to, co zostaje, trzymaj w [[Battery|bateriach]]. Dzięki niej [[InductionFurnace|piece indukcyjne]] przetapiają bez własnego paliwa, [[Drill|wiertło]] kopie szyb aż do dna świata, a [[TeslaCoil|cewka Tesli]] strzeże nocą twojej bazy.

Moc liczy się w watach (W): to, co maszyna wytwarza albo zużywa w każdej sekundzie. Energię liczy się w dżulach (J): to, co mieści bateria. Duże wartości dostają przedrostek: 1 kW to 1000 W, 1 kJ to 1000 J. Maszyna o mocy 1 kW, która działa przez sekundę, zużywa 1 kJ.

Większość maszyn robi się z [[CopperCoil|cewką miedzianą]], ośmioma drutami miedzianymi wokół sztabki żelaza.

{{recipe CopperCoil}}

## Sieci

- Bloki elektryczne, które stykają się ścianą, są połączone: kabel z kablem, kabel z maszyną, maszyna z maszyną. Nie ma kierunku, który można pomylić.
- Wszystkie bloki połączone razem tworzą sieć. W każdej chwili sieć dzieli to, co wytwarzają jej producenci, między jej odbiorców.
- Słońce, wiatr i woda dają pierwsze, za darmo. Generatory spalają tylko na resztę i na ładowanie baterii.
- To, czego odbiorcy nie zużywają, ładuje baterie. Kiedy producentom brakuje, baterie pokrywają różnicę.
- Kiedy nawet baterie nie mogą tego pokryć, każdy odbiorca dostaje ten sam udział w tym, o co prosi, i działa o tyle wolniej: sieć jest *niedożywiona*.
- Darmowa energia, której nie zużywa żaden odbiorca i nie bierze żadna bateria, przepada: turbina i tak się kręci.
- Kabel świeci, dopóki jego sieć przenosi energię.
- Sieć może być bardzo duża, ale nie bez końca: powyżej 32 768 bloków nic w niej w ogóle nie płynie.
- Nic nie wybucha, nie płonie ani nie pęka z powodu błędu w okablowaniu.

{{recipe PowerCable}}

## Producenci

### Generator spalinowy

[[CombustionGenerator|Generator spalinowy]] (1,5 kW): spala każde paliwo pieca. Otwórz go (prawy przycisk) i włóż paliwo do jego slotu albo pozwól, żeby karmił go [[Funnel|lejek]] z boku; lejek nad nim nic mu nie daje. Paliwo daje 20 J za każdy takt, przez który paliłoby się w piecu: [[Coal|węgiel]] mieści 32 kJ, mniej więcej 21 sekund na pełnej mocy. Generator spala tylko tyle energii, ile zużywa jego sieć, więc węgiel przetapia w piecu indukcyjnym tyle samo przedmiotów co w piecu (8), tylko szybciej. Świeci i dymi, kiedy się pali.

{{recipe CombustionGenerator}}

### Panel słoneczny

[[SolarPanel|Panel słoneczny]] (150 W): wytwarza moc ze światła dnia: całą moc w południe, mniej rano i wieczorem, nic w nocy. Deszcz ją połowi, burza z piorunami zmniejsza do jednej czwartej. Potrzebuje otwartego nieba: żadnego bloku nad nim, nawet szkła. Sprawdza swoje niebo co 5 sekund. Sześć paneli zasila w południe piec indukcyjny.

W [[guide:space|Pustce]], powyżej y 1 500, słońce jest najsilniejsze: panel, który widzi niebo, daje dwa razy więcej niż w południe, 300 W, przy każdej pogodzie, dopóki nie zacienia go żadna planeta. Blisko Słońca daje więcej, daleko od niego mniej.

{{recipe SolarPanel}}

### Turbina wiatrowa

[[WindTurbine|Turbina wiatrowa]] (1,2 kW): wytwarza moc z wiatru, który rośnie z wysokością: nic na wysokości morza (y 62) albo poniżej, całość 64 bloki nad morzem (y 126) i wyżej, połowa w połowie drogi. Pogoda ustala, ile tam dostaje: 60% mocy przy ładnej pogodzie, 90% w deszczu, 120% w burzy z piorunami. Powolne podmuchy przesuwają to o 20% w górę albo w dół w ciągu pół minuty.

Jej wirnik obraca się przed ścianą, która patrzyła na ciebie, kiedy ją stawiałeś: dysk o promieniu 3 bloków, szeroki na 7 bloków bez narożników, wokół komórki przed tą ścianą. Trzymaj ten dysk wolny od bloków i od dysku innej turbiny: dwie turbiny obok siebie potrzebują 7 bloków od jednej do drugiej. Inaczej jej wirnik nie może się obracać: turbina pokazuje tylko piastę, nic nie wytwarza i mówi *Zablokowane*. Sprawdza swój dysk co 2 sekundy.

{{recipe WindTurbine}}

### Koło wodne

[[WaterWheel|Koło wodne]] (do 1,28 kW): wytwarza moc z płynącej wody. Jego oś wskazuje miejsce, w którym stałeś, kiedy je stawiałeś, a jego koło, szerokie na 3 bloki, stoi w poprzek tej osi: jego łopatki zanurzają się w 8 komórkach wokół bloku koła, w płaszczyźnie koła. Każda, w której jest płynąca woda, daje punkt, każda ze spadającą wodą dwa; stojąca woda, źródło, nie daje nic. Punkt daje 80 W, więc spadająca woda we wszystkich ośmiu komórkach daje 1,28 kW. Sprawdza swoją wodę co 2 sekundy.

{{recipe WaterWheel}}

### Piorunochron

[[LightningRod|Piorunochron]] (500 kJ na uderzenie): łapie pioruny. W czasie burzy z piorunami uderzenie wylosowane w promieniu 64 bloków od piorunochronu, który widzi niebo, trafia zamiast tego w najbliższy taki piorunochron (zobacz [[guide:weather|pogodę]]). Jego 500 kJ trafia od razu do baterii sieci piorunochronu, ponad 2 kW, które bateria przyjmuje w innym wypadku, do tego, ile mogą zmieścić; reszta przepada. Jedno uderzenie napełnia baterię i ćwierć drugiej: podłącz piorunochron do dwóch. Piorunochron rozgrzewa się do czerwoności na 5 sekund po uderzeniu. Piorunochron z blokiem nad sobą albo taki, który odbiera sygnał, nic nie łapie.

{{recipe LightningRod}}

## Magazynowanie

[[Battery|Bateria]] (400 kJ): przyjmuje i oddaje do 2 kW. Jej przód pokazuje, jak jest pełna, czterema kreskami. Pełna zasila piec indukcyjny przez mniej więcej 8 minut. Rozbita traci ładunek.

{{recipe Battery}}

## Maszyny

### Piec indukcyjny

[[InductionFurnace|Piec indukcyjny]] (800 W): piec bez paliwa. Na pełnej mocy przetapia przedmiot w 5 sekund za 4 kJ, dwa razy szybciej niż piec; niedożywiony zwalnia. Jego okno to okno pieca, ze wskaźnikiem mocy w miejscu paliwa. Lejek nad nim go napełnia, a lejek pod nim go opróżnia, tak jak przy piecu; lejek z boku nic mu nie daje. Świeci, kiedy pracuje.

{{recipe InductionFurnace}}

### Wiertło

[[Drill|Wiertło]] (2 kW): kopie kolumnę 3×3 pod sobą, warstwa po warstwie, aż do dna świata. W każdej warstwie najpierw kopie osiem komórek wokół środka, od północy zgodnie z ruchem wskazówek zegara, potem środek, gdzie kładzie rurę wiertniczą, zanim zejdzie niżej. Blok kosztuje 1 kJ plus 1,5 kJ za punkt jego twardości: ziemia 1,75 kJ, kamień 3,25 kJ, półtorej sekundy na pełnej mocy. Warstwa kamienia zajmuje mniej więcej 15 sekund.

To, co wykopie, trafia do pojemnika na wiertle, a w przeciwnym razie do pojemnika obok: na północy, wschodzie, południu, potem zachodzie. Bez pojemnika spada na wiertło. Rozbij wiertło, a jego rura zniknie razem z nim; rura nie ma przedmiotu i nic nie upuszcza.

Nigdy nie kopie warstwy, której nie może wykopać w całości. Zatrzymuje się i mówi dlaczego:

- kiedy wszystkie jego pojemniki są pełne: *Pełne*;
- przy wodzie, lawie albo bloku pod wodą: *Zalane*;
- przy bloku, którego nic nie rozbija, jak skała macierzysta albo obsydian: *Blok niezniszczalny*;
- przy bloku, który coś zawiera, jak skrzynia, piec albo maszyna elektryczna: *Uderzyło w pojemnik*;
- w miejscu, którego żaden wybuch nie może rozbić, jak strefa chroniona przez mod, portal albo dowolne miejsce w świecie, gdzie wybuchy nie rozbijają bloków: *Osłonięte*;
- na dnie świata: *Osiągnięto dno*.

Operator może zakazać wierteł: w świecie, którego zasada *drilling* jest wyłączona (*/gamerule drilling false*), wiertło nic nie kopie i nie prosi o moc: *Zakazane przez regułę*.

{{recipe Drill}}

### Cewka Tesli

[[TeslaCoil|Cewka Tesli]] (2 kW): strzeże bazy. Ładuje zapas 2 kJ, od zera w sekundę. Najwyżej raz na sekundę, naładowana, uderza w najbliższe wrogie stworzenie, które widzi w promieniu 8 bloków od swojego szczytu: łuk za 6 obrażeń (3 serca) i małe pchnięcie, co zużywa jej zapas. Nigdy nie uderza w gracza, wieśniaka, oswojone stworzenie, bossa ani strażnika.

{{recipe TeslaCoil}}

## Przesyłanie mocy daleko

### Słupy i linie napowietrzne

[[PowerPole|Słup energetyczny]] przenosi moc tak jak kabel i podtrzymuje linie napowietrzne. Trzymaj [[WireSpool|szpulę drutu]] i użyj jej na słupie, potem na innym słupie: między nimi zawiśnie linia, która łączy ich sieci, tak jakby się stykały. Każda linia zużywa szpulę.

- Dwa słupy mogą być oddalone o maksymalnie 32 bloki, bez niczego litego na drodze linii.
- Słup podtrzymuje najwyżej 4 linie. Dwa słupy, które się stykają, są już połączone.
- Użyj szpuli na dwóch słupach połączonych linią, a linia spadnie: odzyskujesz jej szpulę.
- Rozbij słup, a jego linie spadną, każda upuszczając swoją szpulę.
- Linia przenosi moc, dopóki chunki obu jej słupów są wczytane.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Wyłączniki

[[Breaker|Wyłącznik]] przenosi moc tak jak kabel, dopóki jest zamknięty. Użyj go (prawy przycisk), żeby go otworzyć albo zamknąć. Sygnał otwiera go, dopóki trwa; zamyka się znowu, kiedy sygnał znika, chyba że otworzyłeś go ręcznie. Kiedy sygnał trzyma go otwartym, użycie go cofa tylko ręczne otwarcie. Otwarty wyłącznik niczego nie łączy: przecina swoją sieć na dwie, a każda strona działa sama. Postaw go między częścią swojej bazy a resztą, a dźwignia obok niego wyłączy tę część.

{{recipe Breaker}}

## Sygnał

Elektryczność i sygnał działają razem:

- Producent albo maszyna, które odbierają sygnał, zatrzymują się: generator przestaje spalać, panel, turbina albo koło nic nie wytwarzają, piorunochron nie łapie piorunów, piec indukcyjny przestaje przetapiać, wiertło przestaje kopać, cewka Tesli przestaje się ładować i uderzać. [[Lever|Dźwignia]] obok generatora go wyłącza.
- Wyłącznik, który odbiera sygnał, się otwiera.
- Bateria się nie zatrzymuje. [[Gauge|Wskaźnik sygnału]] z baterią za sobą odczytuje, jak jest pełna, tak jak odczytuje skrzynię: 0, kiedy jest pusta, do 15, kiedy jest pełna.

## Multimetr

Trzymaj [[Multimeter|multimetr]] i wyceluj w blok elektryczny w zasięgu: karta w prawym górnym rogu pokazuje, co odczytuje.

- Maszynę: czym jest, co robi, moc, którą daje (+) albo bierze (-), i energię, którą mieści.
- Jej sieć: moc wytworzoną, żądaną i dostarczoną, energię zmagazynowaną na tle tego, ile mogą zmieścić jej baterie, zaspokojenie (udział dostarczonej części tego, o co proszono) oraz ilu ma producentów, magazynów, odbiorców i przewodników.
- Wykres ostatnich 30 sekund: słupki tego, co wytworzono, i znaczniki tego, o co proszono.

{{recipe Multimeter}}

## Na pokładzie

[[guide:vehicles|Pojazd]] ma własne sieci. Jego bloki elektryczne, które się stykają, są połączone tak jak w świecie i działają, kiedy płynie, toczy się albo leci: kable, wyłączniki, baterie, panele słoneczne, generatory spalinowe i części opisane niżej. Sieci pojazdu nigdy nie łączą się z siecią świata ani innego pojazdu, nawet tam, gdzie stykają się ich kable: tylko wtyk statku przenosi moc, w jedną stronę, z brzegu na statek.

- Turbiny wiatrowe, koła wodne, piorunochrony, wiertła, cewki Tesli, piece indukcyjne, regeneratory powietrza i gniazda nabrzeżne potrzebują świata wokół siebie: na pojeździe nic nie robią i mówią *Nie na pojazdach*. Szpula drutu nie rozpina tam linii.
- Panel słoneczny na pokładzie potrzebuje nieba nad sobą, na pojeździe i w świecie. Daje mniej, kiedy pojazd się przechyla, a do góry nogami nic; w Pustce dwa razy więcej niż w południe, jakkolwiek pojazd jest obrócony, a w cieniu planety nic.
- [[CombustionGenerator|Generator spalinowy]] na pokładzie spala zbiornik pojazdu, paliwo jego silników, a nie własny slot: użyj na nim paliwa (prawy przycisk), a trafi do zbiornika, tak jak przy silniku. Kiedy pojazdem kieruje się w trybie kreatywnym, nic nie spala.
- Baterie na pokładzie zachowują ładunek przy zapisie świata, a bateria oderwana w zderzeniu zachowuje własny.
- Pojazd w całości tam, gdzie świat nie jest wczytany, stoi w miejscu, razem ze swoimi sieciami.

### Silnik elektryczny

[[ElectricMotor|Silnik elektryczny]] (1 kW): napędza śmigła i koła tak jak [[VehicleEngine|silnik]], na prądzie z pokładu zamiast paliwa. Pobiera tyle, ile żąda napęd, do 1 kW, a nic na jałowym biegu albo kiedy hamulec trzyma koła; na pełnej mocy napędza tak mocno jak silnik. Kiedy brakuje prądu, napędza o tyle słabiej. Silniki spalinowe i elektryczne łączą swoją moc: silniki spalinowe dają pierwsze, elektryczne resztę. Śmigło w Pustce, gdzie nie ma się od czego odepchnąć, o nic nie prosi.

{{recipe ElectricMotor}}

### Silnik jonowy

[[IonThruster|Silnik jonowy]] (3 kW): pcha pojazd od swojej dyszy samym prądem, z jedną trzecią siły [[VehicleThruster|silnika odrzutowego]], nie spalając ani paliwa, ani ergolu, i bez potrzeby powietrza: pcha w Pustce tak jak na ziemi. Pobiera z 3 kW tyle, ile żąda jego przepustnica; kiedy brakuje prądu, pcha słabiej. Słaby, jest zrobiony do przelotów w Pustce bez ergolu, na słońcu z paneli: start zostaw [[RocketNozzle|dyszom rakietowym]]. Jego strumień świeci na turkusowo, kiedy pcha.

{{recipe IonThruster}}

### Wtyk statku i gniazdo nabrzeżne

[[ShipPlug|Wtyk statku]] na pojeździe ładuje go z [[ShoreSocket|gniazda nabrzeżnego]] stojącego w świecie, w sieci na brzegu: przystani, lądowisku, stacji.

- Postaw gniazdo tam, gdzie spoczywa statek, w sieci brzegu, a wtyk na statku tam, gdzie jego przód opiera się o gniazdo, kiedy statek jest zacumowany. Wtyk postawiony przy bloku jest zwrócony od niego; gniazdo jest zwrócone do ciebie, kiedy je stawiasz.
- Wtyk jest podłączony, dopóki jego pojazd spoczywa: zakotwiczony albo wolniejszy niż pół bloku na sekundę. Po podłączeniu wypada dopiero powyżej bloku na sekundę. Wyjęty jest *Odłączone*.
- Moc płynie w jedną stronę, z brzegu na statek: gniazdo pobiera ze swojej sieci do 4 kW, a wtyk oddaje je bateriom i maszynom na pokładzie tak jak generator, przez bufor 8 kJ. Na pokładzie przychodzi po słońcu, a zanim generatory zaczną spalać zbiornik. Po drodze nic nie powstaje ani nie przepada. Statek, którego baterie są pełne, nic nie pobiera: gniazdo mówi *Pełne*.
- Jedno gniazdo zasila jeden wtyk. Ich przody zapalają się z kliknięciem, dopóki płynie energia. Odłączony wtyk wciąż oddaje to, co zostało w jego buforze.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### Przy sterze

Przy sterze pojazdu z bateriami wiersz nad paskiem szybkiego dostępu dodaje ich ładunek, wszystkich razem, albo mówi, że są rozładowane. Z silnikami elektrycznymi albo jonowymi na pokładzie mówi *Brak mocy*, kiedy dostały mniej niż połowę tego, o co prosiły: baterie się wyczerpują.

[[Multimeter|Multimetr]] odczytuje bloki pojazdu tak jak bloki świata: wyceluj w jeden w zasięgu, z pokładu albo stojąc obok.

## Co mówi maszyna

| Stan | Znaczenie |
|---|---|
| Działa | Pracuje: producent daje, maszyna dostaje wszystko, o co prosi, kabel albo wyłącznik przenosi energię. |
| Bezczynne | Nie ma nic do roboty: nic do przetopienia, cewka Tesli naładowana i czekająca, producent, którego mocy nikt nie potrzebuje, bateria, która ani nie przyjmuje, ani nie oddaje, piorunochron czekający na piorun. |
| Niedożywione | Maszyna, która dostaje mniej, niż prosi, i działa o tyle wolniej. |
| Zatrzymane sygnałem | Odbiera sygnał. |
| Brak paliwa | Generator, który nie ma czego spalać. |
| Brak nieba | Panel słoneczny albo piorunochron z blokiem nad sobą. |
| Noc | Panel słoneczny w nocy. |
| Brak wiatru | Turbina wiatrowa na wysokości morza albo niżej. |
| Zablokowane | Turbina wiatrowa, w której dysku jest blok albo dysk innej turbiny. |
| Brak wody | Koło wodne bez płynącej albo spadającej wody wokół osi. |
| Pełne | Bateria, która mieści, ile może; wiertło, którego pojemniki są pełne; [[AirRegenerator|regenerator powietrza]], którego pomieszczenie jest pełne powietrza; [[ShoreSocket|gniazdo nabrzeżne]], którego statek nic więcej nie przyjmuje. |
| Zalane | Wiertło, które dotarło do wody, lawy albo bloku pod wodą. |
| Blok niezniszczalny | Wiertło, które dotarło do bloku, którego nic nie rozbija. |
| Uderzyło w pojemnik | Wiertło, które dotarło do bloku, który coś zawiera. |
| Osłonięte | Wiertło, które dotarło do miejsca, którego żaden wybuch nie może rozbić. |
| Osiągnięto dno | Wiertło na dnie świata. |
| Ładowanie | Bateria, która przyjmuje energię. |
| Rozładowanie | Bateria, która oddaje energię. |
| Otwarte | Otwarty wyłącznik. |
| Niepodłączone | Nie styka się z żadnym innym blokiem elektrycznym. |
| Sieć za duża | Jej sieć przekracza limit: nic nie płynie. |
| Nie na pojazdach | Turbina wiatrowa, koło wodne, piorunochron, wiertło, cewka Tesli, piec indukcyjny, regenerator powietrza albo gniazdo nabrzeżne na pojeździe: potrzebuje świata wokół siebie i nic tam nie robi. |
| Zakazane przez regułę | Wiertło w świecie, którego zasada *drilling* jest wyłączona. |
| Nieszczelne | [[AirRegenerator|Regenerator powietrza]], który nie oddycha do żadnego szczelnego pomieszczenia: zamurowany, pod otwartym niebem albo w pomieszczeniu z dziurą. Nie prosi o moc. |
| Tylko na pojazdach | [[ShipPlug|Wtyk statku]], [[ElectricMotor|silnik elektryczny]] albo [[IonThruster|silnik jonowy]] w świecie: działa tylko na pojeździe, a tutaj nic nie robi. |
| Odłączone | [[ShipPlug|Wtyk statku]], którego przód nie opiera się o żadne [[ShoreSocket|gniazdo nabrzeżne]], albo gniazdo, o które nie opiera się żaden wtyk. Wtyk jest podłączony tylko wtedy, gdy jego pojazd spoczywa: zakotwiczony albo prawie nieruchomy. |

## Dobrze wiedzieć

- Udział biorą tylko bloki wczytanych chunków: sieć, która sięga do chunka niewczytanego, działa bez tego, co tam stoi.
- Płynąca woda i lawa nigdy nie zmywają bloku elektrycznego ani rury wiertła: zatrzymują się na nich jak na ścianie.

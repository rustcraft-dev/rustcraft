# Pojazdy

Łodzie, samochody, samoloty i sterowce buduje się blok po bloku, a potem porusza je fizyka: pojazd unosi się na wodzie, którą wypiera jego kadłub, toczy się na kołach, lata na skrzydłach. Może się w nim znaleźć każdy blok; kilka części sprawia, że jedzie.

## Budowa

1. Postaw [[VehicleCore|rdzeń pojazdu]] tam, gdzie chcesz zacząć: opuszcza siatkę świata i staje się pojazdem z jednego bloku, zakotwiczonym, żeby nie spadł, kiedy budujesz.
2. Stawiaj bloki przy nim i przy blokach postawionych na nim: należą do pojazdu, nie do świata. Niszcz je jak każdy blok.
3. Postaw ster tam, gdzie siedzi kierowca: jest zwrócony w stronę przodu pojazdu.
4. Użyj rdzenia (prawy przycisk) pustą ręką albo narzędziem, żeby podnieść kotwicę: pojazd spada, unosi się na wodzie albo się toczy. Użyj go znowu, żeby rzucić kotwicę tam, gdzie jest. Słyszysz łańcuch, a linia nad paskiem szybkiego dostępu mówi, co się stało. Z blokiem w ręce prawy przycisk stawia go przy rdzeniu, jak przy każdym bloku.

Każdą część się wytwarza: przeglądarka przedmiotów pokazuje jak. W trybie kreatywnym */vehicle spawn* wypuszcza przed tobą gotowy pojazd: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* albo *airship*. */vehicle save <nazwa>* zachowuje najbliższy ci pojazd jako projekt, który */vehicle spawn <nazwa>* znowu wypuszcza.

## Części

| Część | Co robi |
|---|---|
| Ster | Siedzenie kierowcy; przód pojazdu jest tam, gdzie jest zwrócony |
| Silnik | Daje moc śmigłom i kołom; więcej silników, więcej mocy. Spala paliwo |
| Śmigło | Pcha w kierunku, w którym jest zwrócone, w powietrzu i cztery razy mocniej w wodzie; potrzebuje silnika |
| Koło | Toczy się po ziemi, z osią w kierunku, w którym jest zwrócone; te przed środkiem skręcają. Stawiaj je w rogach dolnej warstwy: trzymają kadłub trochę nad ziemią |
| Skrzydło | Płaska płyta, która unosi i stabilizuje, kiedy opływa ją powietrze albo woda |
| Klapa | Skrzydło, które obraca kierowca: ster wysokości, lotka albo ster kierunku, zależnie od tego, gdzie jest |
| Balon | Unosi w powietrzu i utrzymuje wysokość pojazdu |
| Silnik odrzutowy | Pcha mocno w kierunku, w którym jest zwrócony, bez silnika; spala paliwo dwa razy szybciej |
| Żyroskop | Utrzymuje pojazd w pionie i obraca go wokół jego osi pionowej |

Kiedy trzymasz część, najbliższy ci pojazd pokazuje, jak będzie się poruszał: jego środek masy (złoty), jego przód (biały), kierunek, w którym pcha każde śmigło (zielony) i każdy silnik odrzutowy (pomarańczowy), siłę nośną każdego skrzydła (niebieski) i każde koło.

## Paliwo

Silniki i silniki odrzutowe spalają to, co spala piec: [[Coal|węgiel]], [[Charcoal|węgiel drzewny]], deski, patyki, wiadro lawy. Użyj paliwa na silniku albo silniku odrzutowym (prawy przycisk), żeby wlać jedną sztukę do zbiornika pojazdu, który mieści dwadzieścia węgli; skradaj się, żeby zamiast tego postawić przy nim blok. Silnik na pełnej mocy spala węgiel w 80 sekund, tak jak piec; na biegu jałowym albo zakotwiczony pojazd niczego nie spala. Bez paliwa jego silniki i silniki odrzutowe stają; balony, skrzydła i żyroskopy go nie potrzebują. Pojazd wypuszczony przez */vehicle spawn* ma pełny zbiornik, a prowadzony w trybie kreatywnym niczego nie spala.

## Pływanie

Każdy blok waży tyle, ile jego materiał: deski pływają, kamień i żelazo toną. Liczy się też powietrze zamknięte przez kadłub: ładownia otoczona ścianami ze wszystkich stron i otwarta tylko od góry utrzymuje na wodzie ciężki kadłub, dopóki dziura w jej dnie albo ścianach nie wpuści wody.

## Łodzie

Łódź można zbudować z modułów kadłuba, z których każdy jest całym kawałkiem kadłuba szerokim na 3, 5 albo 7 bloków: dziób, sekcje tak długie, jak chcesz, rufa. Postaw pierwszy przy boku [[AnchorWinch|kołowrotu kotwicznego]], rdzenia łodzi (użyty pustą ręką rzuca albo podnosi kotwicę, tak jak rdzeń pojazdu), a kolejne przy poprzednim. Na pokładzie stają [[HelmSeat|fotel sternika]], [[ShipWheel|koło sterowe]] albo [[Wheelhouse|sterówka]], wszystkie stery zwrócone do przodu, [[Cabin|nadbudówka]] i [[Lifeboat|szalupy]].

- [[OutboardMotor|Silnik zaburtowy]], na pawęży, to silnik i śmigło w jednym: spala paliwo i obraca się, kiedy skręcasz.
- [[ShipScrew|Śruba i ster]], pod rufą, pcha mocniej niż śmigło, ale potrzebuje silników; jej ster obraca łódź tylko wtedy, gdy płynie. [[ShipFunnel|Komin]] to silnik wart trzech.
- [[SailMast|Maszt i grot]] nie potrzebują paliwa: do przodu stawia żagiel, a morski wiatr pcha łódź, najlepiej z wiatrem z boku, trochę gorzej z wiatrem od rufy i wcale prosto pod wiatr. Wiatr powoli obraca się przez kilka dni.
- [[Foresail|Bukszpryt i foki]] na dziobie, fok i sztaksel, pozwalają każdemu żaglowi na pokładzie iść ostrzej do wiatru: łódź, która je ma, idzie ostrzej, zanim stanie w linii wiatru, i lepiej płynie ostrym bajdewindem.
- Wiatr tężeje w deszczu i wieje najmocniej w czasie burzy. Żagle biorą ref, potem drugi, w miarę jak tężeje: opuszczają się trochę i pchają słabiej, żeby łódź w czasie sztormu płynęła mniej więcej tak mocno jak przy dobrej bryzie i nie przewracała się.
- Przy sterze łodzi z żaglami róża wiatrów w rogu pokazuje, skąd wieje wiatr względem dziobu, jak mocno wieje, kurs względem wiatru (fordewind, baksztag, półwiatr, bajdewind, ostry bajdewind, w linii wiatru), ile żagle tam ciągną i ile wzięto refów. Proporczyk na topie masztu powiewa z wiatrem, a wiatr marszczy wodę wokół ciebie, tym bardziej, im mocniej wieje.

Barwnik użyty na kadłubie, sterówce, nadbudówce, kominie albo szalupie maluje je, jeden barwnik na moduł: niebieskie barwniki dają granat, biały i jasnoszary biel, czerwony, pomarańczowy, różowy i purpurowy czerwień, zielony i limonkowy zieleń, czarny i szary czerń, a brązowy albo żółty przywraca lakierowane drewno. Kadłuby biorą kolor na burtach, z pasem wodnicy, który się na nim wyróżnia; nadbudówki na ścianach, z dopasowanym wykończeniem. Farba przeciwporostowa, pokłady i mosiądz zostają takie, jakie są.

Pod pokładem łódź może mieć pomieszczenia. Kadłuby szerokie na 5 i 7 mają puste elementy: [[HollowHull|sekcje ładowni]], [[HullBulkhead|gródź]], żeby zamknąć każdy koniec ładowni, i [[HullCompanion|zejściówkę]], której otwarty luk i drabina prowadzą cię w dół i z powrotem w górę. Ładownia ma 2 bloki wysokości: chodź po niej, buduj w niej, postaw tam koje, skrzynie albo maszynownię. Powietrze, które zamyka, utrzymuje łódź tak wysoko jak pełny kadłub, a obciążony kil pod nią trzyma łódź w pionie. Przez luk nie wpływa woda, ale dziura poniżej linii wodnej zalewa ładownię.

Na otwartym morzu pod łodziami biegnie martwa fala: łodzie unoszą się, kiwają i kołyszą na niej, mała łódź bardziej niż duży statek, a jeszcze bardziej w deszczu i w czasie sztormów; stawy i wąskie zatoki zostają spokojne. Płynąca łódź rzuca z dziobu bryzgi i zostawia za sobą kilwater z piany, który znika za nią. Słyszysz, jak woda uderza o kadłub, a drewniany kadłub trzeszczy, kiedy się kołysze.

Duże statki buduje się z kadłubów szerokich na 9: [[GreatBow|wielkiego dziobu]], [[GreatHull|sekcji wielkiego kadłuba]] i [[GreatStern|wielkiej rufy]], a pod pokładem z [[GreatHollowHull|wielkich sekcji ładowni]], [[GreatBulkhead|wielkiej grodzi]] i [[GreatCompanion|wielkiej zejściówki]], których ładownia ma 3 bloki wysokości. Na ich pokładach:

- [[PassengerDeck|Pokład pasażerski]], szeroki na siedem bloków i długi na pięć, stawia się na dachu tego pod nim: dwa albo trzy tworzą pokłady liniowca. [[ShipBridge|Mostek]] na samej górze jest sterem, z jego skrzydłami wysuniętymi do burt statku.
- [[DeckCrane|Dźwig pokładowy]]: użyj go pustą ręką, a podniesie to, co zawiera najbliższy pojemnik na lądzie (skrzynia na nabrzeżu, w promieniu 10 bloków w poziomie i 9 w dół), do najbliższego pojemnika na pokładzie, tyle, ile się zmieści; skradaj się i użyj go, żeby przenieść ładunek z powrotem na ląd. Jego wysięgnik się obraca, hak schodzi po ładunek i go przenosi; dźwig jest zajęty przez kilka sekund.
- [[SternRamp|Rampa rufowa]] stoi na rufie jak drzwi. Użyj jej, żeby ją opuścić: jej koniec opada na nabrzeże albo brzeg za nią, albo wisi nad wodą. Wjedź po niej samochodem, zatrzymaj się na pokładzie, a samochód płynie ze statkiem, dokądkolwiek ten płynie, dopóki z niego nie zjedziesz. Użyj rampy znowu, żeby ją podnieść, jeśli nic nie stoi jej na drodze.

*ferry* i *liner* są zbudowane w ten sposób: */vehicle spawn ferry*, */vehicle spawn liner*.

## Pod morzem

Okręt podwodny buduje się z kadłubów ciśnieniowych, szerokich na 5 i głębokich na 5: [[PressureBow|dziobu okrętu podwodnego]], sekcji [[PressureHull|kadłuba ciśnieniowego]], [[PressureStern|rufy i śruby okrętu podwodnego]], która zamyka ciąg, a między nimi [[BallastTank|zbiorników balastowych]]. Każda sekcja mieści pomieszczenie szerokie na 3 i wysokie na 2 nad podłogą z baterii; sekcje ustawione jedna za drugą dzielą je, a zbiornik, dziób albo rufa je zamyka. [[PortholeHull|Bulaje]] pozwalają ci patrzeć na morze, [[ConningTower|kiosk]] niesie żagiel i luk, a [[HelmSeat|fotel sternika]] na podłodze pomieszczenia jest sterem. Jego kołowrót, czyli rdzeń, stawia się na pokładzie.

- **Zanurzanie.** Przy sterze Skradanie zalewa zbiorniki balastowe: okręt robi się cięższy i schodzi w dół. Skok je przedmuchuje i okręt się wynurza. Puść oba pod powierzchnią, a utrzyma głębokość: jego zbiorniki pobierają albo wypuszczają tyle, ile trzeba, a stery głębokości trzymają go na wysokości, na której puściłeś. Na powierzchni zbiorniki zostają takie, jakie są.
- **Luk.** Użyj kiosku, żeby otworzyć albo zamknąć jego luk, za żaglem, nad drabiną prowadzącą w dół do pomieszczenia. Nie otwiera się pod wodą, a zbiorniki nie zalewają się, kiedy jest otwarty: zamknij go, zanim się zanurzysz.
- **Oddychanie.** Powietrze w zamkniętym pomieszczeniu w nim zostaje: załoga oddycha na każdej głębokości i widzi morze przez bulaje.
- **Śruba.** Silnik elektryczny rufy jest wart trzech silników i spala paliwo okrętu; ster nim kieruje.
- **Wskaźnik.** Przy sterze linia nad paskiem szybkiego dostępu podaje głębokość pod powierzchnią i stopień napełnienia zbiorników.
- [[Searchlight|Reflektor]] na pokładzie rzuca przed siebie mocny snop światła, kiedy okręt płynie, pod wodą o każdej porze, a nad wodą nocą. Użyj go, żeby go wyłączyć albo włączyć.

[[DivingBell|Dzwon nurkowy]] wisi na żurawiku na pawęży łodzi. Użyj go, żeby opuścić dzwon na linie do bloku nad dnem, najwyżej 24 bloki w dół, i znowu, żeby go wciągnąć. Dzwon zachowuje powietrze na każdej głębokości: wpłyń do niego od dołu, żeby oddychać, albo zejdź po jego linie.

*submarine* i *tender*, który niesie dzwon nurkowy, są zbudowane w ten sposób: */vehicle spawn submarine*, */vehicle spawn tender*. Na placu pokazowym unoszą się nad dołem wykopanym na tyle głęboko, żeby się w nim zanurzyć.

## Port

Port buduje się z [[QuayStone|kamienia nabrzeża]], obramowanego [[QuayEdge|krawędzią nabrzeża]] wzdłuż wody, z [[Bollard|polerami]] na nim do cumowania.

- **Cumowanie.** Użyj [[MooringLine|cumy]] na łodzi, tam gdzie chcesz ją przymocować, potem na polerze albo [[MooringBuoy|boi cumowniczej]] w promieniu 24 bloków: łączy je lina. Wisi luźno, kiedy łódź stoi spokojnie, i trzyma ją, napięta, wbrew wiatrowi, martwej fali i jej własnym silnikom. Użyj jej znowu na łodzi albo pustą ręką na polerze, żeby ją oddać i zabrać z powrotem. Łódź przyjmuje do ośmiu cum. Rozbij poler albo boję, a jego cumy się zrywają i spadają tam.
- **Boje** stawia się na wodzie: ich pływak unosi się na martwej fali nad nimi.
- [[LighthouseLantern|Latarnia morska]] świeci cały czas, a nocą omiata morze snopem światła.
- [[Slipway|Pochylnia]] to nasmarowany drewniany tor: łódź na nim zsuwa się po nim w kierunku, w którym został ułożony, od tego, kto go ułożył, i z jego końca do wody.
- [[ShipGantry|Suwnica stoczniowa]] na początku pochylni, obok jej pierwszego bloku albo blok nad nim, buduje tylko łodzie, na pochylni, z tego, co masz przy sobie, i ze skrzyń obok (w trybie kreatywnym za darmo), a potem pozwala im zsunąć się do wody.

Plac pokazowy pojazdów ma port wzdłuż swojego basenu: nabrzeże z przycumowanymi łodziami, boję, latarnię morską na końcu i pochylnię z suwnicą.

## Zawody morza

Z morza można też żyć:

- [[TrawlWinch|Szubienica trałowa]] na rufie, zwrócona do przodu: użyj jej pustą ręką, żeby wydać sieć, i znowu, żeby ją wybrać. Kiedy sieć ciągnie się za rufą, a łódź płynie po otwartym morzu, nad co najmniej 6 blokami wody, ryby morskie (dorsze, makrele) trafiają do skrzyń i ładowni na pokładzie: tym więcej, im szybciej holuje i im głębsza jest woda. Na postoju, w stawach i rzekach ani nad płyciznami nic nie łowi. *trawler* ma jedną.
- [[CrabPot|Więcierz na kraby]] użyty na wodzie opada na dno, a boja go oznacza. Pod co najmniej 3 blokami wody powoli napełnia się krabami i homarami; użyj boi, żeby go wyciągnąć, a więcierz zostaje na dole, znowu z przynętą. Ryby morskie, kraby i homary piecze się w piecu.
- [[TradePost|Kapitanat portu]] to skrzynia, która rozdaje umowy na dostawy: każdego dnia napełnia się [[CargoCrate|skrzyniami ładunkowymi]] przeznaczonymi do innych kapitanatów oddalonych o co najmniej 256 bloków, tymi samymi dla wszystkich. Włóż je do kapitanatu, do którego są przeznaczone (podpowiedź skrzyni mówi, do którego): płaci monetami, tym więcej, im dalej. Trasa potrzebuje dwóch kapitanatów, postawionych przez graczy.
- [[Lifeboat|Szalupa]] użyta pustą ręką zostaje opuszczona obok swojego statku i staje się osobną łodzią, z silnikiem zaburtowym i siedzeniem: popłyń nią do brzegu albo do innego statku, przyprowadź ją z powrotem do burty i użyj jej pustych podpór, żeby znowu wciągnąć ją na pokład.

## Prowadzenie

Usiądź przy sterze prawym przyciskiem, a opuść go klawiszem **Opuść ster** (F).

| Klawisz | Przy sterze |
|---|---|
| Idź do przodu, Idź do tyłu | Przepustnica, do przodu albo wstecz (wolniej) |
| Idź w lewo, Idź w prawo | Skręcaj |
| Skok | Wznoś się: wznoszenie na balonach, zadzieranie nosa na skrzydłach; w samochodzie, który nie ma czym się wznosić, hamulec |
| Skradanie / lot w dół | Opadaj, nurkuj |

Kiedy prowadzisz, linia nad paskiem szybkiego dostępu podaje prędkość, wysokość i pozostałe paliwo. W trzeciej osobie kamera śledzi cały pojazd.

Samochód, którego nie niosą koła, dwa po jednej stronie albo po jednym na każdym końcu, opiera się na kadłubie: kadłub szoruje po ziemi, a samochód ledwo się rusza. Mówi o tym linia nad paskiem szybkiego dostępu; postaw koła w jego czterech rogach.

Poziome skrzydło unosi tak, jakby było lekko zadarte: samolot zbudowany na płasko startuje, kiedy tylko leci wystarczająco szybko. Zadzieraj nos, żeby wznieść się wcześniej.

## Na pokładzie

Chodź po poruszającym się pokładzie jak po ziemi: przemieszczasz się razem z nim, obraca się pod tobą, a twój widok obraca się razem z nim. Zejdź z jego burty albo pozwól mu za bardzo się przechylić, a znowu jesteś w świecie, z prędkością, jaką miał.

## Zderzenia

Im mocniej pojazd uderza, tym więcej się w nim psuje, od miejsca uderzenia do środka:

- **Lądowanie albo stuknięcie** niczego nie niszczy.
- **Ostre uderzenie** uszkadza moduły: każdy naprawia [[IronIngot|sztabka żelaza]].
- **Mocne** odrywa części, najpierw te słabsze: szkło i wełnę przed drewnem, drewno przed żelazem. Leżą tam, gdzie spadną: rozbierz je jak każdy pojazd, razem z tym, co zawierają ich skrzynie.
- **Przy pełnej prędkości** moduły rozpadają się na [[HullPlate|płyty poszycia]], z których cztery przetapiają się z powrotem w sztabkę żelaza, a zbiornik, w którym wciąż jest ergol, wybucha.

Ci na pokładzie też odnoszą obrażenia i nie przeżywają najcięższego zderzenia. Podwozie przejmuje część wstrząsu. Dwa pojazdy, które się zderzają, dzielą go między siebie, a lżejszy cierpi bardziej. Przy sterze statku alarm mówi, kiedy hamować. Pojazd przecięty na dwoje jedzie dalej jako dwa pojazdy, każdy z prędkością, jaką miał.

Pojazd odpycha każdego, kto stoi mu na drodze; szybciej niż 6 bloków na sekundę także go rani, tym bardziej, im szybciej jedzie.

## Dobrze wiedzieć

- Pojazd zatrzymuje się tam, gdzie świat wokół niego nie jest wczytany, i czeka.
- Pojazd w świecie jest zapisywany razem z nim, na swoim miejscu.

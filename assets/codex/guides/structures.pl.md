# Budowle

Świat skrywa wioski na powierzchni, trzy rodzaje lochów od powierzchni aż do lawy, trzy rzadkie wielkie budowle, wraki na dnie morza ze skarbami zakopanymi w pobliżu oraz legowisko Matki Żaru. Ich skrzynie są napełniane przy generowaniu świata.

## Jak działają łupy

Każda skrzynia i beczka ma 27 slotów. Każdy wiersz jej tabeli jest losowany osobno: najpierw szansa, potem liczba między dwiema wartościami. Skrzynia może zawierać wiele wierszy albo żadnego. To, co zawiera pojemnik, jest ustalone przez ziarno świata i jego położenie.

## Wioski

Na każdym obszarze 512 x 512 bloków jest najwyżej jedna wioska, z szansą 4 na 5. Wioska potrzebuje suchego, w miarę płaskiego terenu poniżej wysokości 76, głęboko w biomie, który ma styl wioski, z dala od olbrzymich drzew dżungli. Sięga najwyżej 64 bloki od swojego środka.

### Style

{{table structures.styles | Styl | Biomy | Zbudowana z | Równiny | Ściany z dębowych desek, słupy z dębowych kłód, dachy ze strzechy; ulice ze żwiru | Sawanna | Ściany z ubitej ziemi, słupy i podłogi z akacji, dachy ze strzechy; ulice ze żwiru | Pustynia | Ściany z ubitej ziemi, podłogi z ciosanego kamienia, słupy i dachy z cegieł; ulice z piasku | Śnieżna | Świerkowe deski i kłody, świerkowe dachy; ulice ze żwiru}}

Dżungle, góry, lodowe kolce, morza i rzeki nie mają wiosek.

### Budynki

Na placu w środku stoi studnia. Ulice wychodzą z 2 do 4 jej boków, rozgałęziając się do 5 razy, z latarnią co 9 bloków. Stoi przy nich do 14 budynków:

| Budynek | Częstość | Najwyżej na wioskę |
|---|---:|---:|
| Mały dom | 40 | dowolnie |
| Pole (zaorana ziemia z żytem) | 15 | 4 |
| Duży dom | 14 | dowolnie |
| Spichlerz | 10 | 2 |
| Zagroda | 9 | 2 |
| Kuźnia | 7 | 1 |

„Częstość” to waga, z jaką losowany jest każdy budynek, na 95.

### Zagrody

Każda zagroda mieści od 2 do 4 zwierząt, wybranych spośród tych ze stylu wioski:

- Równiny: [[mob:Sheep|owce]], [[mob:Pig|świnie]], [[mob:Chicken|kury]], [[mob:Cow|krowy]]
- Sawanna: [[mob:Cow|krowy]], [[mob:Goat|kozy]], [[mob:Chicken|kury]]
- Pustynia: [[mob:Goat|kozy]], [[mob:Chicken|kury]]
- Śnieżna: [[mob:Sheep|owce]], [[mob:Rabbit|króliki]]

### Wieśniacy

Każdy dom, mały czy duży, ma jednego wieśniaka. Ich zawody idą w kolejności, w jakiej zbudowano domy: [[mob:Farmer]], [[mob:Smith]], [[mob:Cartographer]], [[mob:Fisher]], [[mob:Shepherd]], [[mob:Librarian]], [[mob:Healer]], [[mob:Mason]], potem znowu od początku, każdy dom ze stanowiskiem pracy swojego wieśniaka. Przy studni stoi tablica zamówień. Za dnia krążą wokół swojego domu, a nocą wchodzą do środka. Nic nie może ich zranić, a wrogowie ich ignorują. Kartograf sprzedaje drogę do najbliższego lochu. Zobacz [[guide:trading|handel]].

### Łupy wioski: kuźnia

{{table structures.forge | Przedmiot | Szansa | Liczba}}

### Łupy wioski: spichlerz

{{table structures.granary | Przedmiot | Szansa | Liczba}}

### Łupy wioski: domy i inne budynki

{{table structures.house | Przedmiot | Szansa | Liczba}}

## Lochy

Każdy obszar 256 x 256 bloków może zawierać jeden loch każdego rodzaju. Ich łupy są tym lepsze, im głębiej leżą. Światy zapisane, zanim pojawiły się lochy, nie mają żadnych.

| Loch | Szansa na obszar | Gdzie | Pojemniki | Straże |
|---|---:|---|---|---|
| Ruina | 50 % | Na płaskim, suchym terenie, poniżej gór, z dala od wiosek | 3 skrzynie, 3 beczki | 4 [[mob:Bramble|jeżyńce]], 3 [[mob:Gnawer|gryzonie]] |
| Krypta | 75 % | Przy ścianie jaskini, od y 4 do 50 (od y 20 do 50 w starym świecie) | 2 skrzynie, 1 beczka | 6 [[mob:Gnawer|gryzoni]] |
| Sanktuarium | 60 % | Przy jaskini obok lawy, od y -55 do -47 (od y 9 do 17 w starym świecie) | 3 skrzynie | 4 [[mob:Roller|turlaki]], 2 [[mob:Cinderling|iskrzaki]] |

- **Ruina**: sala bez dachu z rozwalonymi ścianami. [[Ladder|Drabina]] prowadzi w dół do piwnicy.
- **Krypta**: nawa między dwoma rzędami grobowców, z komnatą za nią.
- **Sanktuarium**: sala z filarami z [[Obsidian|obsydianu]] między dwoma kanałami lawy, z ołtarzem na końcu. Zawiera też [[GoldBlock|blok złota]] i dwa [[BronzeBlock|bloki brązu]]. Leży na [[guide:depths|poziomie Pieca]], więc jego straże są dwa razy silniejsze.

Obszar, na którym jest legowisko Matki Żaru, nie ma krypty ani sanktuarium.

### Straże

Każda straż ma własne miejsce w planie lochu. Loch budzi się, kiedy gracz jest w promieniu 36 bloków od niego. Wtedy co 2 sekundy ma szansę 1 na 4, żeby wysłać straż na jedno ze swoich miejsc, więcej na głębszych poziomach (razy siła poziomu).

- Straże nie potrzebują ciemności, w przeciwieństwie do innych wrogów.
- Straż nigdy nie pojawia się w promieniu 8 bloków od gracza ani tam, gdzie gracz widzi to miejsce.
- Loch mieści naraz najwyżej 5 wrogów (mniej, jeśli ma mniej miejsc), razy siła poziomu.
- Na poziomie Pokojowym nic się nie pojawia.

**Żeby powstrzymać straże**, postaw [[Torch|pochodnię]], [[Lantern|latarnię]] albo rozpalone [[Campfire|ognisko]] w promieniu 3 bloków od każdego miejsca albo wypełnij miejsce dowolnym blokiem.

### Strażnicy

Oprócz straży każdy loch ma w swojej głównej sali własnego strażnika: walkę pomiędzy zwykłymi wrogami a Matką Żaru. Pojawia się, kiedy gracz zbliży się na 36 bloków, a jego zdrowie widać na pasku u góry ekranu, kiedy walczy.

| Loch | Strażnik | Zdrowie | Jego moc | Zostawia |
|---|---|---:|---|---|
| Ruina | [[mob:Thornwarden]] | 90 | Jego ciernie mocno spowalniają i trują każdego w promieniu 6 bloków, co 7 sekund | [[Thornblade]] |
| Krypta | [[mob:HollowKing]] | 70 | Wychodzi z cieni za plecami gracza, do którego nie może dotrzeć, co 6 sekund; jego dotyk osłabia | [[GravediggerMattock]] |
| Sanktuarium | [[mob:ObsidianSentinel]] | 120 | Ziemia wokół niego wybucha, odrzucając i paląc każdego w promieniu 5 bloków, co 8 sekund; z daleka miota żarem | [[EmberCharm]] |

- Strażnik nigdy nie odchodzi dalej niż 20 bloków od miejsca, w którym się pojawił: ucieknij dalej, a wróci i się wyleczy.
- Pokonany upuszcza swój przedmiot, którego nie ma nigdzie indziej, i nigdy nie wraca do tego lochu, nawet po ponownym wczytaniu. Każdy loch ma własnego strażnika.
- Zostawiony sam, z dala od wszystkich graczy, odchodzi i wraca w pełni sił.
- Na poziomie Pokojowym nic się nie pojawia.

### Łupy ruiny

{{table structures.ruin | Przedmiot | Szansa | Liczba}}

### Łupy krypty

{{table structures.crypt | Przedmiot | Szansa | Liczba}}

### Łupy sanktuarium

{{table structures.sanctuary | Przedmiot | Szansa | Liczba}}

## Wielkie budowle

Rzadsze i dużo większe od lochów, wielkie budowle są warte wyprawy: mniej więcej jeden obszar 256 x 256 bloków na 30 do 50 zawiera po jednej każdego rodzaju, tam gdzie jest jej teren. Obszar, który ją zawiera, nie ma innego lochu. Każda ma swoje straże, własnego strażnika, skrzynie i skarbiec otoczony murem z [[Wardstone|kamienia ochronnego]], którego nic nie niszczy, za [[VaultDoor|drzwiami skarbca]], których nie otworzy żadna ręka: otwiera je tylko sygnał jej zagadki. Dźwignia wewnątrz każdego skarbca otwiera jego drzwi od środka. Świat zapisany przed ich pojawieniem się ma je tylko na obszarach, których jeszcze nie wygenerował.

| Budowla | Gdzie | Straże | Strażnik |
|---|---|---|---|
| Zakopana świątynia | Na pustyni, do połowy pod piaskiem | [[mob:Dunelurker]] | [[mob:Dunecaller]] |
| Upadła forteca | Na górach, wysoka na trzy piętra | [[mob:Gnawer]], [[mob:Roller]], [[mob:Bramble]] | [[mob:IronCastellan]] |
| Zatopione miasto | Na dnie morza, co najmniej 15 bloków pod wodą | [[mob:Drowner]] | [[mob:Tidecaller]] |

- **Zakopana świątynia**: na tarasie stoją cztery obeliski zwieńczone złotem; schody prowadzą w dół studnią do korytarza pułapek. Jego płyty naciskowe uruchamiają wyrzutniki w ścianach, które strzelają ci strzałami w nogi (idź środkiem), a przecina go dół z kaktusami na dnie. Potem wielka sala, a na jej tylnej ścianie drzwi skarbca między czterema dźwigniami, każda nad wyrzutnikiem i pod glifem. Drzwi otwiera tylko jedna dźwignia: świątynia czci słońce, tak jak jej obeliski i mozaika w jej sali. Pozostałe strzelają strzałami.
- **Upadła forteca**: zrujnowany mur obronny z czterema wieżami i bramą wokół dziedzińca oraz donżon: sala straży, nad nią koszary, a na szczycie sala strażnika, z drabiną w rogu. Skarbiec wystaje z tyłu tej sali. Jego drzwi otwierają się, dopóki coś leży na płycie we wnęce obok, zbyt niskiej, żeby ktokolwiek mógł do niej wejść: wrzuć do niej przedmiot.
- **Zatopione miasto**: zalane domy wokół placu, aleja połamanych kolumn i szklana kopuła, która zachowuje swoje powietrze. Wchodzi się do niej zalanym przejściem pod jej podestem, od frontu, które wychodzi jako sadzawka na środku jej podłogi. W kopule drzwi skarbca stoją między czterema dźwigniami pod czterema kolorami; właściwa ma kolor gwiazdy na placu. Pozostałe wylewają wodę.

| Strażnik | Zdrowie | Jego moc | Zostawia |
|---|---:|---|---|
| [[mob:Dunecaller]] | 100 | Kiedy walczy, co 10 sekund obok niego wyłania się z ziemi [[mob:Dunelurker|wydmiak]], dopóki w pobliżu są mniej niż 3; jego ciosy spowalniają | [[Sunreaver]] |
| [[mob:IronCastellan]] | 140 | Jego tarcza paruje ciosy z przodu; co 5 sekund odpycha i mocno osłabia każdego w promieniu 3,5 bloku | [[CastellanSignet]] |
| [[mob:Tidecaller]] | 110 | Co 7 sekund jej prąd wsteczny przyciąga do niej każdego, kogo widzi w promieniu 12 bloków, i go spowalnia | [[TidePearl]] |

### Łupy zakopanej świątyni

{{table structures.temple | Przedmiot | Szansa | Liczba}}

### Łupy upadłej fortecy

{{table structures.fortress | Przedmiot | Szansa | Liczba}}

### Łupy zatopionego miasta

{{table structures.sunken_city | Przedmiot | Szansa | Liczba}}

### Łupy skarbców

Skrzynie skarbców, najbogatsze w świecie: zwoje rzadkich zaklęć, diamenty, a czasem [[MotherEmber|Żar Matki]].

{{table structures.vault | Przedmiot | Szansa | Liczba}}

## Wraki i zakopane skarby

Każdy obszar 320 x 320 bloków ma 70 % szansy na wrak, na dnie morza na głębokości od 9 do 40 bloków. Jego skrzynia, pod pokładem rufy, oprócz łupów zawsze zawiera [[TreasureMap|mapę skarbów]].

Mapa prowadzi do skrzyni zakopanej 2 bloki pod ziemią, od 24 do 72 bloków od wraku, na brzegu albo na płyciźnie, jeśli taka jest w pobliżu. Kiedy masz mapę przy sobie, miejsce jest oznaczone na twoich mapach czerwonym krzyżykiem o nazwie „X”. Kop tam, żeby znaleźć skrzynię.

### Skrzynia wraku

{{table structures.shipwreck | Przedmiot | Szansa | Liczba}}

### Zakopany skarb

{{table structures.treasure | Przedmiot | Szansa | Liczba}}

## Cuda morza

Morza nowych światów kryją też zalane miasteczka, cmentarzyska statków, błękitne dziury, rafy barierowe i morza sargassowe, każde najwyżej kilka kilometrów od następnego. W zalanych miasteczkach i na cmentarzyskach są skrzynie. Zobacz [[guide:seas|morza i wyspy]].

## Legowisko Matki Żaru

Każdy świat z lochami ma jedno legowisko, wielką pieczarę na poziomie lawy wokół jeziora lawy, gdzie śpi boss gry. Wskazuje je [[DepthsCompass|kompas głębin]]. Zobacz [[guide:ember-mother|Matkę Żaru]].

## Szukanie budowli

Wpisz /locate, a po nim nazwę, żeby dostać najbliższą (zobacz [[guide:commands|komendy]]):

| Budowla | Komenda |
|---|---|
| Wioska | /locate village |
| Ruina | /locate ruin |
| Krypta | /locate crypt |
| Sanktuarium | /locate sanctuary |
| Zakopana świątynia | /locate temple |
| Upadła forteca | /locate fortress |
| Zatopione miasto | /locate sunken_city |
| Wrak | /locate shipwreck |
| Zalane miasteczko | /locate drowned_town |
| Cmentarzysko statków | /locate ship_graveyard |

Bez komend odkrywaj: wioska trafia do twoich punktów orientacyjnych, kiedy zbliżysz się do niej na 48 bloków, loch na 8 bloków, legowisko na 40. Kartograf sprzedaje też drogę do najbliższego lochu i mówi o najbliższej wielkiej budowli, jeśli zna jakąś w promieniu 2048 bloków. /locate szuka wielkiej budowli do 4096 bloków od ciebie.

module: rustcraft:portals
# Pistolet portalowy

[[PortalGun|Pistolet portalowy]] otwiera dwa portale, niebieski i pomarańczowy: wejdź w jeden, a wyjdziesz z drugiego, zachowując prędkość, i widzisz przez nie na wylot. Przycisk ataku strzela niebieskim portalem, przycisk użycia pomarańczowym.

{{recipe PortalGun}}

## Gdzie otwiera się portal

Portal ma 2 bloki szerokości i 3 wysokości, na ścianie, podłodze albo suficie. Jego 6 pól ściany musi być pełnymi, litymi blokami (nie szkłem, liśćmi ani poszyciem odpornym na portale), a w 6 polach przed nim nie może być nic litego. Portal zamyka się, jeśli jego ściana się zmieni. Ponowny strzał danym kolorem przenosi jego portal.

## Strzały bliskie i dalekie

- **Bliski**: blok w promieniu 128 bloków zostaje trafiony od razu, gdy celujesz.
- **Daleki**: powyżej 128 bloków strzał leci dalej, od 0,4 do 4 sekund zależnie od odległości, do tego, co widzisz: góry na horyzoncie, planety na niebie, Ziemi widzianej z księżyca. Tam, gdzie spadnie, portal, który nie ma miejsca na trafionej ścianie, przeskakuje na najbliższą podłogę albo ścianę w promieniu 8 bloków. Blok, w który celujesz, jest obrysowany tak daleko, jak daleko świat wokół ciebie jest wczytany.
- Daleki strzał, który nie otwiera portalu, mówi nad paskiem szybkiego dostępu dlaczego: spłonął w słońcu, nie było miejsca, świat tam nie był gotowy, miejsce jest chronione albo pistolet nie miał ładunku.

## Ładunki

W trybie przetrwania każdy daleki strzał zużywa jeden ładunek pistoletu; bliskie strzały są darmowe, a w trybie kreatywnym darmowy jest każdy strzał.

- Pistolet mieści 8 ładunków, pokazanych przez pasek pod nim w jego slocie i w jego podpowiedzi. Świeżo zrobiony pistolet nie ma żadnego.
- Żeby go naładować, strzel nim w [[Battery|baterię]] w zasięgu ręki: pistolet się podłącza i bierze tyle ładunków, za ile zapłaci energia baterii, 50 kJ za ładunek, i nie otwiera tam portalu. Pełna bateria napełnia pusty pistolet. Zobacz [[guide:electricity|elektryczność]], żeby napełniać baterie.
- Ładunki zostają w pistolecie, gdziekolwiek trafi, i są z nim zapisywane.

## Między światami

Portal może stać w innym świecie niż jego bliźniak: na planecie i na Ziemi, na Księżycu i na planetach jego nieba. Przez niego widzisz tamten świat taki, jaki jest tam, jego niebo, jego słońce i jego noc, i przechodzisz do niego, pod jego ciężar i w jego powietrze. Przechodzą też stworzenia i wyrzucone przedmioty; pojazdy zatrzymują się na ścianie portalu. Teren wokół twoich portali pozostaje wczytany, kiedy cię nie ma.

## Dobrze wiedzieć

- Daleki strzał gracza, który nie jest operatorem, nie otwiera portalu w promieniu 16 bloków od spawnu serwera.
- Gra, w której gracze mogą budować tylko w swoich strefach, ogranicza do nich także ich dalekie strzały.
- To, jak daleko sięgają dalekie strzały, to zasada *portal_gun_reach* w */gamerule* (0, domyślnie, bez limitu; 128 tylko dla bliskich strzałów), w [[guide:commands|komendach]]. Gry sieci oficjalnej zostawiają pistolet bliski, chyba że gra mówi inaczej.

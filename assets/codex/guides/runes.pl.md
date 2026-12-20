module: rustcraft:magic
# Runy

Runy eteru to kamienne tabliczki z wyrytym świecącym glifem. Noś jedną w slocie aktywnego akcesorium w ekwipunku i naciśnij klawisz akcesorium (V), żeby rzucić jej zaklęcie przejścia: krok przez powietrze, kolumnę światła, która cię unosi, albo most światła nad pustką. Runa trzymana w ręce nic nie robi: prawy przycisk wkłada ją do aktywnego slotu, jeśli jest wolny. Runa to akcesorium: nigdy się nie zużywa i odpoczywa chwilę, zanim znowu można ją rzucić, co pokazuje jej slot obok paska szybkiego dostępu.

## Odłamki eteru

Każdą runę i [[LightTether|świetlną linę]] robi się z [[EtherShard|odłamków eteru]]: cztery [[CrystalShard|odłamki kryształu]] wokół [[Feather|pióra]] dają dwa. Odłamki kryształu pochodzą z [[Glowcrystal|kryształu światła]], w kryształowych jaskiniach.

{{recipe EtherShard}}

## Trzy runy

| Runa | Co robi | Odpoczynek |
|---|---|---|
| [[EtherStepRune]] | Przenosi cię o 5 bloków wzdłuż twojego spojrzenia, w mgnieniu oka | 1,2 s |
| [[RisingColumnRune]] | Wznosi u twoich stóp kolumnę światła na 6 sekund | 10 s |
| [[EtherBridgeRune]] | Kładzie pod twoimi stopami nad pustką płyty światła przez 5 sekund | 8 s |

### Runa kroku eteru

{{recipe EtherStepRune}}

- Robisz krok o 5 bloków tam, gdzie patrzysz, także w górę i w dół, i zachowujesz prędkość, którą miałeś: krok w trakcie upadku dalej spada, krok w trakcie biegu dalej biegnie.
- Zatrzymuje się przed ścianą i nigdy nie przechodzi przez portal. Przy ścianie nie zostaje rzucona i nie odpoczywa.
- Przytrzymaj klawisz, a zostanie rzucona raz: naciśnij go znowu, żeby zrobić następny krok.
- Krok w dół liczy się do wysokości twojego upadku; krok w górę niczego z niej nie odejmuje.

### Runa wznoszącej kolumny

{{recipe RisingColumnRune}}

- Kolumna stoi tam, gdzie ją rzucisz, 2 bloki wokół i 20 w górę, przez 6 sekund, i zanika ku szczytowi.
- Chodzenie w niej unosi cię z prędkością około 6 bloków na sekundę. Skradaj się, żeby powoli opadać. Upadek w niej nigdy nie boli.
- Jeśli wlecisz w nią szybując, unosi cię jak komin termiczny i oddaje twoim skrzydłom ich uderzenia.
- Na twojej kolumnie może się unosić każdy, nie tylko ty.

### Runa mostu eteru

{{recipe EtherBridgeRune}}

- Przez 5 sekund, gdziekolwiek idziesz nad pustką, pod twoimi stopami kładzie się płyta światła, na wysokości, z której rzuciłeś most: wyjdź nad wąwóz, a utrzyma cię.
- Każda płyta znika 3 sekundy po tym, jak z niej zejdziesz. Zostań na niej, a zostanie.
- Skok ląduje z powrotem na moście; płyta nigdy nie kładzie się w bloku, tylko w powietrzu.
- Płyt nie da się wykopać ani podnieść, i żaden zapis ich nie przechowuje.

## Świetlna lina

{{recipe LightTether}}

[[ChainGrapple|Kotwiczka na łańcuchu]] odtworzona ze światła. Nosi się ją w aktywnym slocie, rzuca i używa tak samo, klawiszem akcesorium (zobacz [[guide:controls|sterowanie]]), według tych samych zasad, ale jej promień chwyta do **28 bloków** od ciebie, wobec 18 dla łańcucha. Ciągnie tak szybko jak łańcuch.

## Dobrze wiedzieć

- Kolumna i most stoją wzdłuż góry świata: pod przyciąganiem [[GravityCrystal|kryształu grawitacji]] nie zostają rzucone i nie odpoczywają. Krok eteru działa niezależnie od przyciągania.
- Żadna runa nie zostaje rzucona, kiedy latasz w trybie kreatywnym.
- Serwery i gry sieci oficjalnej mogą wyłączyć runy: zasada *blinking* w */gamerule*, w [[guide:commands|komendach]]. Już rzucona kolumna albo most działają do końca.

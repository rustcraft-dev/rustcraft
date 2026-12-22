# Dzień, noc i pogoda

Dzień w rustcraft trwa 20 minut: 10 nocy, potem 10 dnia. Co jakiś czas niebo się chmurzy i przychodzi deszcz albo burza z piorunami.

## Dzień

Cykl zaczyna się o zachodzie słońca:

| Od początku cyklu | Co się dzieje |
|---|---|
| 0 min | Zachód słońca: zaczyna się noc |
| 5 min | Północ |
| 10 min | Wschód słońca: zaczyna się dzień |
| 15 min | Południe |
| 20 min | Znowu zachód słońca |

Nowy świat zaczyna się 75 sekund po wschodzie słońca, więc pierwszy dzień daje ci niecałe 9 minut do zmroku. Zobacz [[guide:first-day|twój pierwszy dzień]].

Na okrągłym świecie każde miejsce ma własną porę dnia, jak na prawdziwej Ziemi: kiedy tam, gdzie stoisz, jest południe, po drugiej stronie planety jest północ, a słońce wschodzi tym wcześniej, im dalej idziesz na wschód. Noc zapada według godziny każdego miejsca, dla wrogów, łóżek, wieśniaków i maszyn. W pobliżu biegunów słońce przez cały dzień stoi nisko. Z kosmosu widzisz dzienną i nocną stronę planety.

## Kiedy wychodzą wrogowie

Wróg potrzebuje ciemnego miejsca, żeby się pojawić:

- pod gołym niebem tylko nocą;
- pod dachem albo pod ziemią o każdej porze dnia;
- i nigdy, gdy w promieniu 8 bloków wzdłuż każdej osi jest źródło światła ([[Torch|pochodnia]], latarnia, ognisko, rozpalony piec, ogień, lawa…).

Nocą na trawie pojawiają się [[mob:Stumpling|pniaczki]], a w lasach połowa z nich to zamiast tego [[mob:Bramble|jeżyńce]]. Powyżej y 110 połowa nocnych pojawień to [[mob:GustOwl|sowy wichrów]]. [[mob:Drowner|Topielce]] nie potrzebują ciemności: wychodzą z wody o głębokości co najmniej 3 bloków, nocą dwa razy częściej. O świcie pniaczki zapadają się z powrotem w ziemię. Pozostali wrogowie zostają, dopóki ich nie zabijesz albo nie odejdziesz daleko (96 bloków).

Przetrwanie od pierwszej minuty nocy do świtu daje ci *Wciąż tu o świcie*, ale nie wtedy, gdy noc została przespana.

## Sen

Użyj [[Bedroll|śpiwora]], żeby zrobić z niego swój punkt odrodzenia, o każdej porze dnia. Użyty nocą, dodatkowo usypia cię. Kiedy śpią wszyscy gracze online, noc od razu się kończy i wschodzi słońce.

{{recipe Bedroll}}

Wełna dowolnego koloru daje śpiwór tego koloru.

## Pogoda

Nowy świat zaczyna się przy bezchmurnym niebie. Potem pogoda zmienia się sama:

| Pogoda | Trwa | Co przychodzi potem |
|---|---|---|
| Bezchmurnie | Od 10 do 100 min | Deszcz (2 na 3) albo burza z piorunami (1 na 3) |
| Deszcz | Od 5 do 15 min | Bezchmurnie |
| Burza z piorunami | Od 5 do 15 min | Bezchmurnie |

### Pioruny

W czasie burzy piorun uderza co 3 do 15 sekund, od 16 do 160 bloków od gracza. Widać go i słychać do 1500 bloków. Piorun to głównie widok i dźwięk: niczego nie podpala. Ale szuka kogoś, kto szybuje na [[Elytra|Skrzydłach Żaru]] pod gołym niebem, jedno uderzenie na cztery: piorun parzy za dwa serca, a jeśli to przeżyjesz, twoje skrzydła wychodzą z tego zmienione w [[StormWings|Skrzydła burzy]], w pełni naładowane. Burza ładuje noszone przez ciebie Skrzydła burzy, do pełna w osiem sekund.

### Deszcz i śnieg

{{table weather.precipitation | Zamiast deszczu pada śnieg w biomach: {biomes}. | Nic nie pada w biomach: {biomes}. | Wszędzie indziej pada deszcz, a powyżej około y 122, na wysokich szczytach, deszcz zamienia się w śnieg. | i}}

Deszcz i śnieg to tylko wygląd pogody. Jej skutki są takie same w każdym biomie, łącznie z pustyniami, wszędzie tam, gdzie nad blokiem nie ma nic poza niebem.

### Na morzu

Fale otwartego morza rosną wraz z pogodą: łagodne pod bezchmurnym niebem, wyższe w deszczu, do półtora bloku w czasie burzy. Wiatr też tężeje, a łodzie mocno się kiwają i kołyszą, ale nadal słuchają steru. Przy brzegu woda jest spokojniejsza. Zobacz [[guide:seas|morza i wyspy]].

### Co robi deszcz

Pod gołym niebem, kiedy pada deszcz albo trwa burza:

- gasi płonącego gracza, chyba że wciąż jesteś w lawie;
- gasi bloki ognia;
- podlewa uprawy, które rosną dwa razy szybciej, tak jak przy wodzie w promieniu 4 bloków. Jedno i drugie naraz nie przyspiesza bardziej. Zobacz [[guide:farming|rolnictwo]];
- zabija [[mob:Cinderling|iskrzaki]], które wtedy nic nie upuszczają;
- napełnia [[RainCistern|cysternę na deszczówkę]]. Użyj [[Bucket|wiadra]] na pełnej, żeby dostać [[WaterBucket|wiadro wody]]: wodę nawet tam, gdzie wokół jej nie ma;
- gasi [[Campfire|ognisko]]. Rozpal je znowu pochodnią, [[Flint|krzemieniem]] albo [[FlintAndSteel|krzesiwem]].

## Komendy

Na serwerze wymagają operatora; w świecie jednego gracza zawsze możesz ich używać. Zobacz [[guide:commands|komendy]].

| Komenda | Co robi |
|---|---|
| /time set day | Przesuwa zegar do najbliższego południa |
| /time set night | Przesuwa zegar do najbliższej północy |
| /weather clear | Rozpogadza niebo |
| /weather rain | Zaczyna deszcz |
| /weather thunder | Zaczyna burzę z piorunami |

Zegar idzie tylko do przodu. Pogoda ustawiona komendą trwa tyle, ile naturalna pogoda tego samego rodzaju.

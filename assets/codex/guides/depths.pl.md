# Głębiny

Podziemie jest podzielone na trzy poziomy, każdy trudniejszy od tego nad nim. Im głębiej schodzisz, tym silniejsi i liczniejsi są wrogowie i tym lepsze jest to, co upuszczają. Kiedy pierwszy raz docierasz do jakiegoś poziomu, na ekranie pojawia się jego nazwa, a ty zdobywasz [[page:achievements|osiągnięcie]].

## Dwa rodzaje świata

**Nowy świat** jest głęboki: jego kamień ustępuje mrokoskale poniżej y 0 i schodzi aż do skały macierzystej na y -64. Świat zapisany przed pojawieniem się głębokiego podziemia zostaje **płytki**, taki, jaki został wygenerowany: skała macierzysta na y 0. Poziomy, lawa i rudy leżą w każdym z nich na innych wysokościach.

| | Nowy świat | Stary świat |
|---|---|---|
| Skała macierzysta | y -64, nierówna do -60 | y 0 |
| Najniższe jaskinie | y -59 | y 6 |
| Jeziora lawy | każda jaskinia na y -54 i niżej | każda jaskinia na y 10 i niżej |
| [[Gloomrock]] | poniżej y 0, wymieszana z kamieniem mniej więcej od -2 do 0 | brak |
| Biomy jaskiniowe | od y 46 do -56 | brak |

Jaskinie są wydrążone na piętrach oddalonych od siebie o około 48 bloków. Poniżej y 48 otwierają się w komory, a w nowym świecie poniżej y 0 rozszerzają się w wielkie pieczary. Skały macierzystej nie da się rozbić. Spadnij poniżej y -114, a opuścisz świat i zginiesz.

## Trzy poziomy

Miejsce liczy się jako podziemne tylko wtedy, gdy nad nim jest prawdziwa ziemia: woda, liście i rośliny nie zasłaniają nieba, więc dno jeziora nie jest na żadnym poziomie.

| Poziom | Nowy świat | Stary świat | Siła wrogów |
|---|---|---|---:|
| Jaskinie | poniżej y 50 | poniżej y 50 | 100 % |
| Głębiny | poniżej y 0 | poniżej y 20 | 150 % |
| Piec | poniżej y -40 | poniżej y 12 | 200 % |

### Co zmienia siła

Wróg zachowuje siłę poziomu, na którym się pojawił. Siła mnoży, z zaokrągleniem w górę:

- jego zdrowie, obrażenia jego ciosów i doświadczenie, które daje;
- ilu wrogów może być naraz wokół ciebie: 10, potem 15, potem 20 w promieniu 64 bloków;
- jak często się pojawiają: jedna próba pojawienia co 2 sekundy w Jaskiniach, jedna plus 50 % szansy na drugą w Głębinach, dwie w Piecu;
- ile razy losowane są jego łupy, kiedy go zabijesz: raz w Jaskiniach, raz plus 50 % szansy na dwa razy w Głębinach, dwa razy w Piecu;
- ile straży może mieć [[guide:structures|loch]].

Do tego zabicie wroga głęboko w dole może dać dodatkowy łup:

| Poziom | Dodatkowy łup |
|---|---|
| Jaskinie | brak |
| Głębiny | [[IronIngot|sztabka żelaza]], 1 na 8 |
| Piec | [[GoldIngot|sztabka złota]], 1 na 6, i [[Diamond|diament]], 1 na 20 |

### Wrogowie jaskiń, poziom po poziomie

Zdrowie, obrażenia ciosu na poziomie trudności Normalnym i doświadczenie:

{{table depths.hostiles | Wróg | Jaskinie | Głębiny | Piec | {health} PZ • {damage} obr. • {xp} PD}}

Pod dachem i poniżej y 50 zwykłymi wrogami są [[mob:Gnawer|gryzonie]] (w stadach od 2 do 4) i [[mob:Roller|turlaki]]. Od Głębin w dół co trzecie pojawienie to zamiast tego [[mob:Cinderling|iskrzak]], który rzuca żarem, który cię podpala.

## Biomy jaskiniowe

W nowym świecie jaskinie poniżej y 46 należą do jednego z pięciu biomów albo do żadnego: dwa leżą nad y 0, trzy pod nim. Znajdź najbliższy komendą /locate z jego nazwą: limestone_halls, glowworm_grottoes, lush_caves, crystal_caves albo basalt_galleries (zobacz [[guide:commands|komendy]]). Jaskinie między nimi mają własne iglice skalne.

### Wapienne sale

Od y 0 do 46: sale z jasnego wapienia ułożonego warstwami, z iglicami zwisającymi ze stropów i stojącymi na dnie, filarami tam, gdzie dwie z nich się spotkały, i sadzawkami czystej wody.

### Groty świetlików

Od y 0 do 46: groty z łupka, z których stropów zwisają niebieskie nici świetlików, nad nieruchomymi sadzawkami.

### Bujne jaskinie

Wilgotne jaskinie wyścielone [[Moss|mchem]] na dnie i stropach, z sadzawkami wody w podłożu, olbrzymimi świecącymi grzybami, kwitnącymi krzewami i [[CaveVine|pnączami jaskiniowymi]] długimi do 6 bloków, zwisającymi ze stropów, niektóre z latarnią, która oświetla jaskinię. Pasą się tu spokojne [[mob:Mossback|mchogrzbiety]]; pojawiają się razem z jaskinią i upuszczają mech, a czasem skórę. Mech wydłuża działanie mikstur w [[page:alchemy|alembiku]], a pnącze jaskiniowe daje rozpryskową truciznę.

### Kryształowe jaskinie

Pieczary o ścianach z [[Geodestone|geody]], poprzecinane żyłami świecącego [[Glowcrystal|kryształu światła]], z wiązkami kryształów wysokimi jak drzewa i [[CrystalCluster|gromadami kryształów]] na dnie i stropie. Kryształ pieczary jest fioletowy, lazurowy albo różowy. Kryształy i gromady rozbijesz czymkolwiek, a dają [[CrystalShard|odłamki kryształu]]. Tych jaskiń strzegą [[mob:Shardling|okruszki]]: niektóre są tam, kiedy jaskinia zostaje znaleziona, a kolejne pojawiają się w ciemności na geodzie. Blask kryształów nie pozwala wrogom pojawiać się blisko nich.

### Bazaltowe galerie

Tylko poniżej y -18, w pobliżu lawy: galerie z [[Basalt|bazaltu]] w stopniach i filarach, poprzecinane żyłami świecącej [[Magma|magmy]], z sadzawkami lawy w podłożu. [[mob:Slagcrawler|Żużlopełzy]] pojawiają się w ciemności na bazalcie i magmie; ich ugryzienie pali. Stanie na magmie cię pali, chyba że się skradasz. Magma to składnik mikstury odporności na ogień.

## Zagrożenia

- **Lawa** zadaje od razu 4 obrażenia i kolejne 4 co pół sekundy, dopóki w niej jesteś, spowalnia cię do pełzania i podpala cię na 15 s po wyjściu. Woda gasi ogień, ale nie wtedy, gdy wciąż jesteś w lawie.
- **Ogień** podpala cię na 4 s, 1 obrażenie na sekundę. Żar iskrzaków i ugryzienia żużlopełzów też palą.
- **Woda**: masz 15 s powietrza, potem tracisz 2 zdrowia na sekundę.
- **Upadki** zadają 1 obrażenie za każdy blok powyżej 3, a zbroja ich nie łagodzi.

## Jak się przygotować

- **Światło.** Każde źródło światła w promieniu 8 bloków, wzdłuż każdej osi, nie pozwala wrogom się pojawiać: stawiaj [[Torch|pochodnię]] albo [[Lantern|latarnię]] po drodze, a zostawisz za sobą bezpieczny teren.
- **Zbroja.** Każdy punkt zbroi odejmuje 4 % od ciosów stworzeń, strzał, ognia i lawy. Pełna żelazna zbroja odejmuje 60 %. Zobacz [[page:armour|zbroję]] i [[guide:combat|walkę]].
- **Odporność na ogień.** [[FireResistancePotion|Mikstura odporności na ogień]] (neutralna baza i magma) przez 3 minuty chroni przed wszystkimi obrażeniami od ognia, lawy i magmy: wypij ją przed Piecem.
- **Oddychanie pod wodą.** [[WaterBreathingPotion|Mikstura oddychania pod wodą]] (neutralna baza i [[Kelp|wodorosty]]) przez 3 minuty utrzymuje pełne powietrze.
- **Noktowizja.** [[NightVisionPotion|Mikstura noktowizji]] (neutralna baza i [[RawGlowfin|surowy świetlik]]) rozjaśnia świat na 3 minuty.
- **Woda.** [[WaterBucket|Wiadro wody]] gasi płonięcie. Źródło lawy, którego dotknie woda, zamienia się w obsydian, a płynąca lawa w bruk. Woda zabija też iskrzaki.
- **Kilof, którym wykopiesz drogę powrotną.** Złoto i diamenty wymagają żelaznego kilofa; zobacz [[guide:ores|rudy]].
- **Punkt odrodzenia.** Użyj śpiwora, zanim zejdziesz w dół: wrócisz do niego, jeśli zginiesz. Zobacz [[guide:health|zdrowie]].

Na dole, na poziomie lawy, czeka w swoim legowisku Matka Żaru. Wskazuje je [[DepthsCompass|kompas głębin]]. Zobacz [[guide:ember-mother|Matkę Żaru]].

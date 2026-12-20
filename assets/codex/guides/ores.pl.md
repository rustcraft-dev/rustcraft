# Rudy

Rudy są rozsiane w kamieniu (i w [[Gloomrock|mrokoskale]] pod nim) w małych skupiskach i prostych żyłach. Każda ruda ma własny przedział wysokości: węgiel, miedź i cyna są pospolite i leżą wysoko, żelazo siedzi pośrodku, złoto i diamenty są głęboko i rzadko.

Wysokości zależą od świata. **Nowy świat** jest głęboki: jego skała macierzysta jest na y -64. Świat zapisany przed pojawieniem się głębokiego podziemia jest **płytki**: jego skała macierzysta jest na y 0, a jego rudy są ściśnięte w kamieniu nad nią. Zobacz [[guide:depths|głębiny]], żeby poznać warstwy każdego rodzaju świata.

## Każda ruda

„Próby” to liczba skupisk albo żył danej rudy, które zaczynają się w każdym chunku kamienia 16 x 16 x 16 w jej przedziale. Żyła może odejść do 7 bloków od miejsca, gdzie się zaczyna, więc ruda pojawia się trochę poza przedziałem.

{{table ores.spread | Ruda | Nowy świat: y | Próby | Stary świat: y | Próby | Skupisko | Żyła | Żyły | od {from} do {to} | -}}

W nowym świecie złoto i diamenty nie są rozłożone równo w swoim przedziale. Złoto zachowuje 4 próby na 5 na y -32 i niżej, ale tylko 2 na 5 wyżej. Diamenty zachowują 4 próby na 5 na y -42 i niżej, a wyżej tylko 6 na 100: prawie wszystkie leżą między y -58 a -42.

Miedź i cyna nigdy nie zajmują miejsca innej rudy. Pozostałe rudy mogą: rzadsza ruda wygrywa blok, do którego sięgają dwie.

## Wydobycie i przetapianie

Każda ruda wymaga kilofa co najmniej z poziomu poniżej. Słabszym kilofem albo bez kilofa blok się rozpada i nic z niego nie wypada.

{{table ores.mining | Ruda | Wymagany kilof | Wypada | Przetapia się w | Dowolny | Drewniany lub złoty | Kamienny lub brązowy | Żelazny | Diamentowy | -}}

- Ruda węgla i ruda diamentu dają swój surowiec od razu, a z nim doświadczenie: 1 punkt za węgiel, 5 za diament.
- Ruda miedzi, cyny, żelaza i złota wypada sama. Przetop ją w [[Furnace|piecu]] (10 s na sztukę); jej doświadczenie wychodzi wtedy z pieca.
- Cyna wymaga kamiennego kilofa, więc [[StonePickaxe|kamienny kilof]] jest przed brązem: trzy sztabki miedzi i jedna sztabka cyny dają 4 [[BronzeIngot|sztabki brązu]].
- Złoto i diamenty wymagają [[IronPickaxe|żelaznego kilofa]].

## Łupek i wapień

Dwie skały rosną w dużych kieszeniach po 20 do 27 bloków, a nie w skupiskach, w obu rodzajach świata. Wydobędziesz je dowolnym kilofem i wypadają same, do budowania.

| Skała | y | Kieszenie na chunk |
|---|---|---:|
| [[Slate]] | od 5 do 30 | 12 |
| [[Limestone]] | od 40 do 100 | 8 |

Poniżej y 0 w nowym świecie skałą jest [[Gloomrock|mrokoskała]]. Wydobyta daje [[CobbledGloomrock|łupaną mrokoskałę]], którą przetapia się z powrotem w mrokoskałę.

## Szukanie diamentów

- W nowym świecie kop do **y -42 i niżej**, aż do -58. To wnętrze [[guide:depths|poziomu Pieca]] (poniżej y -40), gdzie wrogowie są dwa razy silniejsi, tuż nad lawą, która wypełnia każdą jaskinię na y -54 i niżej.
- W starym świecie diamenty leżą między y 5 a 16.
- Skupisko diamentów ma od 2 do 6 bloków, a na chunk przypada najwyżej jedna próba: kop długie tunele na jednej wysokości zamiast kopać w dół.
- Diamenty trafiają się też w skrzyniach. Skrzynia sanktuarium zawiera od 1 do 3 diamentów w 55 % przypadków, zakopany skarb w 60 % (zobacz [[guide:structures|budowle]]). Wróg zabity na poziomie Pieca upuszcza diament raz na 20.

## Szukanie złota

- W nowym świecie złoto leży od y -60 do -8 i jest dwa razy częstsze na y -32 i niżej. W starym świecie szukaj między y 5 a 32.
- Wrogowie zabici na poziomie Pieca upuszczają [[GoldIngot|sztabkę złota]] raz na 6, a skrzynie sanktuariów i zakopanych skarbów są bogate w sztabki złota.

## Żwir i krzemień

[[Gravel|Żwir]] rozbijesz czymkolwiek, szybciej łopatą, a raz na 10 zamiast siebie daje [[Flint|krzemień]]. Żwir pokrywa dna głębszych mórz i jezior. Z krzemienia robi się [[Arrow|strzały]], [[Spear|włócznię]] i [[FlintAndSteel|krzesiwo]].

Krzemień wypada też z [[mob:Roller|turlaków]] (1 na 5) i [[mob:Cinderling|iskrzaków]] (1 na 10).

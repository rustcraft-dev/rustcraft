module: rustcraft:villages
# Wieśniacy i handel

Każda wioska ma wieśniaków ośmiu zawodów: rolników, kowali, kartografów, rybaków,
pasterzy, bibliotekarzy, uzdrowicieli i kamieniarzy. Kupują to, czego masz pod dostatkiem, za [[Coin|monety]],
i sprzedają jedzenie, narzędzia, zbroje, wełnę, książki, mikstury, kamień i drogę do najbliższego lochu.

## Jak handlować

- Użyj wieśniaka (prawy klik), żeby otworzyć jego oferty.
- Wymiana bierze z twojego ekwipunku to, ile kosztuje, i daje ci towar. Jest odrzucana, jeśli nie
  możesz zapłacić.
- Okno handlu zamyka się, jeśli odejdziesz dalej niż na **5 bloków**.
- Twoja pierwsza wymiana daje ci osiągnięcie [[page:achievements|Uczciwa cena]].

### Monety

Monety to jedyne pieniądze i nic ich nie wytwarza. Zarabiaj je, sprzedając wieśniakom, albo je znajduj:
skrzynie wraków zawierają od 2 do 9 w połowie przypadków, skrzynie zakopanych skarbów od 8 do 24, a skarb
z połowu może być wart 4 monety. Zobacz [[guide:structures|budowle]] i [[guide:fishing|wędkarstwo]].

### Zapasy i uzupełnianie

Każda oferta ma zapas: ile razy wieśniak realizuje ją w ciągu dnia. Kiedy się wyczerpie,
oferta czeka. Każdy wieśniak uzupełnia wszystkie swoje oferty **o wschodzie słońca**. Zapasy liczą się na
wieśniaka, więc dwóch kowali sprzedaje dwa razy więcej mieczy.

### Poziomy

Wieśniak zdobywa doświadczenie przy każdej wymianie, więcej za oferty swoich wyższych poziomów, i awansuje
od **Nowicjusza** przez Ucznia, Czeladnika i Eksperta aż do **Mistrza**. Każdy poziom odblokowuje oferty
tego poziomu: okno handlu pokazuje poziom wieśniaka, jego doświadczenie i oferty wciąż
zablokowane. Kolejność ofert poniżej to kolejność ich poziomów.

## Oferty

{{table trading.offers | Dajesz | Dostajesz | Dziennie | Droga do najbliższego lochu}}

### Droga do lochu

Ostatnia oferta kartografa nie daje żadnego przedmiotu: mówi ci na czacie, gdzie jest najbliższy loch,
dowolnego rodzaju (ruina, krypta albo sanktuarium), szukany w promieniu 2048 bloków. Odpowiedź podaje
rodzaj, odległość, jeden z ośmiu kierunków świata, a dla krypt i sanktuariów, ile bloków
w górę albo w dół. Na przykład: *„Najbliższy loch to krypta, 100 bloków na północ, 40 bloków
w dół”*.

W świecie bez lochów odpowiedź brzmi *„W tym świecie nie znamy żadnego lochu”*. Więcej o
lochach przeczytasz w [[guide:structures|budowlach]].

## Wieśniacy

- Za dnia wieśniak krąży wokół swojego domu i odpoczywa między spacerami. **Nocą wraca do domu i
  w nim zostaje.** Przechodzi przez drzwi i stoi nieruchomo, kiedy handluje.
- Nic nie może zranić wieśniaka: ciosy, strzały i mikstury rozpryskowe zostawiają go w spokoju. Wrogowie ignorują
  wieśniaków i polują tylko na graczy.

### Zawody i stanowiska pracy

Każdy mały albo duży dom wioski dostaje jednego wieśniaka, urodzonego w środku, z jego stanowiskiem pracy.
Zawody idą po kolei w kolejności, w jakiej budowane są domy. Każdy ma swoje stanowisko: kompostownik
rolnika, stół kowalski kowala, stół kartograficzny kartografa, wędzarnię
rybaka, krosno pasterza, pulpit do czytania bibliotekarza, stół zielarski uzdrowiciela
i piłę do kamienia kamieniarza. Inne budynki, jak kuźnia, spichlerz czy pola, nie mają wieśniaka.

### Wioska, która rośnie

Za dnia dwóch wieśniaków blisko siebie ma dziecko, kiedy przy którymś łóżku ich wioski nie mieszka żaden
wieśniak, najwyżej raz na dwa dni każdy. Dziecko rodzi się dorosłe, obok wolnego łóżka,
i przyjmuje zawód stanowiska pracy wioski, któremu brakuje wieśniaka, a jeśli takiego nie ma, zawód jednego z
rodziców. Buduj łóżka i stanowiska pracy w wiosce, a będzie rosła.

## Tablica zamówień

Przy studni każdej wioski stoi tablica zamówień. Użyj jej (prawy klik), żeby przeczytać trzy
zamówienia, które dziś wywiesza, oddać te, które wykonałeś, i zobaczyć swoją reputację. Weź zamówienie przez
**/orders take <numer>** przy tablicy; **/orders** wyświetla twoje, a **/orders drop <numer>** z jednego
rezygnuje. Możesz mieć najwyżej trzy.

- **Dostawa**: przynieś towar do tablicy, która go zabiera.
- **Pokonanie**: pokonaj stworzenia danego rodzaju po wzięciu zamówienia.
- **Wyprawa**: idź w jakieś miejsce, potem wróć. Czat mówi ci, kiedy tam dotarłeś.

Zamówienie płaci monetami i **reputacją**. Przy 15 reputacji, potem przy 40, tablice wywieszają większe
zamówienia, lepiej płatne.

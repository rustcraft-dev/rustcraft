# Giganty

Trzy rodziny stworzeń dużo większych od wszystkich innych, od 8 do 128 bloków: [[mob:Titan]], [[mob:EmberWyrm]] i [[mob:Behemoth]]. Każde występuje w dowolnym rozmiarze, to samo stworzenie w innej skali, żebyś mógł zobaczyć, który rozmiar wygląda najlepiej. Gigant zmienia teren, przez który przechodzi: stopy tytana miażdżą las, oddech smoka go podpala, szarża behemota przecina go drogą. Na razie nigdy nie przychodzą same: ktoś musi je sprowadzić.

## Sprowadzanie giganta

- */giant titan*, */giant wyrm* albo */giant behemoth*, a po nich rozmiar w blokach, jeśli chcesz, sprowadza giganta półtora rozmiaru przed tobą, przodem do ciebie; smok pojawia się tam w powietrzu. Bez rozmiaru ma rozmiar swojego modelu. Rozmiar jest utrzymywany między 8 a 128.
- */giant kill* powala giganta najbliższego tobie: pada i zostawia to, co zostawia, jakby został zabity.
- Na serwerze to komendy operatorów; w trybie jednego gracza możesz je uruchamiać. Zobacz [[guide:commands|komendy]].
- W trybie kreatywnym każda rodzina ma cztery jaja przywołania w karcie Stworzenia, od najmniejszego do największego:

{{table giants.eggs | Gigant | Jajo | Rozmiar | Zdrowie}}

Rozmiar tytana albo behemota to jego wysokość na stojąco; smoka, rozpiętość skrzydeł. Jego zdrowie rośnie szybciej niż rozmiar: dwa razy większy jest prawie trzy razy trudniejszy do powalenia.

## Odczuwalny z daleka

- Gigant jest widoczny tak daleko jak teren, a nawet dalej dzięki swojemu rozmiarowi: wystaje ponad horyzont chunków, które widzisz.
- Jego kroki trzęsą twoim widokiem, tym mocniej, im jest większy i im bliżej jesteś. Słyszysz je chwilę po tym, jak je poczujesz, bo dźwięk potrzebuje czasu, żeby dotrzeć; jego głos niesie się na odległość ośmiu jego rozmiarów.
- Kiedy walczy, gracze w pobliżu widzą jego pasek: imię, rozmiar i zdrowie.

## Co niszczą

Gigant przechodzi przez rośliny, liście i drewno, a rozbija szkło i to, co pęka od dotyku. Od 24 bloków miażdży też grunt (ziemię, piasek, żwir), od 48 kamień, ale nigdy skałę macierzystą, obsydian ani to, co coś zawiera (skrzynie, piece). Od 40 bloków jego ślady zapadają się w ziemię. Nic z tego, co zniszczy, niczego nie upuszcza.

Zasada świata *giant_breaking* (zasady Zaawansowane albo */gamerule giant_breaking false*) zostawia świat takim, jaki jest: giganty niczego wtedy nie niszczą, niczego nie podpalają i nie budują kurhanu, a ich ciosy nadal ranią.

## Tytan Kurhanów

Neutralny: wędruje daleko i przystaje, żeby się rozejrzeć. Odwraca się do każdego, kto go uderzy albo zostanie u jego stóp przez 3 sekundy, i ryczy. Potem wybiera cios zależnie od tego, jak daleko jesteś:

- u jego stóp **tupie**: stopa uniesiona wysoko, potem uderza w ziemię, krater, a ty lecisz w górę;
- trochę dalej **zamiata** pięścią na wysokości kolan, miażdżąc to, przez co przechodzi, i odrzucając cię daleko;
- jeszcze dalej **rzuca** głazem: wyrywa go z ziemi przed sobą, zostawiając dziurę, a głaz rozpada się tam, gdzie spadnie.

Każdy cios nadchodzi powoli, tym wolniej, im większy jest tytan: obserwuj jego stopę, ramię, ręce w ziemi i uciekaj. Zabity pada do przodu, przygniatając drzewa pod sobą, a jego ciało staje się kurhanem, długim kopcem z kamienia, bruku i żwiru porośniętym trawą, z rudami w środku: żelazem, złotem od 32 bloków, diamentami od 64.

## Smok Żaru

Wrogi: krąży wysoko nad miejscem, do którego go sprowadzono, i poluje na każdego gracza w trybie przetrwania, który się zbliży. Ryczy, a potem wykonuje **naloty**: nurkuje, żeby przelecieć nisko nad tobą, i w przelocie **zieje ogniem**, stożkiem, który podpala drzewa i ziemię i pali każdego, kto w nim stoi, potem wznosi się i zawraca na kolejny nalot. Ogień rozprzestrzenia się potem sam.

Po trzech nalotach **ląduje** na wzniesieniu w pobliżu ciebie: podmuch jego skrzydeł cię odrzuca, gryzie, jeśli jesteś w zasięgu, ryczy i znowu się wzbija. Kiedy jest na ziemi, to czas, żeby go uderzyć. Poniżej połowy zdrowia wraca szybciej. Zabity spada z nieba, wybija krater w miejscu, w które uderzy, i przygniata drzewa tam, gdzie leży.

## Kamienny Behemot

Terytorialny: pasie się i kłusuje. Odwraca się do każdego, kto go uderzy albo podejdzie za blisko, i ryczy, grzebiąc w ziemi. Potem **szarżuje** prosto w miejsce, gdzie stałeś, dużo szybciej, niż chodzi, przecinając drogą wszystko, co niszczy jego rozmiar, i wyrzucając wysoko i daleko każdego, kogo spotka.

Szarża, która wpadnie na coś, czego nie może zniszczyć, albo na zbyt strome wzniesienie, **ogłusza** go na kilka sekund: to jego słaby moment, kiedy twoje ciosy uderzają dwa razy mocniej. Małego behemota ogłuszy wzgórze ziemi, większego tylko kamień albo urwisko. Zabity pada na bok.

## Co zostawiają

Zabity gigant zostawia żelazo, potem złoto od 32 bloków i diamenty od 64, tym więcej, im jest większy, i mnóstwo doświadczenia. Gracze, którzy byli w pobliżu, kiedy padł, liczą się jako ci, którzy go pokonali. Tytan zostawia też swój kurhan.

## Dobrze wiedzieć

- Gigant nie walczy z nikim w świecie Pokojowym ani z graczem w trybie kreatywnym.
- Jego ciosy uderzają tym mocniej, im jest większy, ale żaden cios nie zabiera więcej niż 36 punktów zdrowia, zanim zostanie uwzględniony poziom trudności: gracz w pełnej zbroi przeżyje jeden.
- Gigant nigdy nie znika sam z siebie. Kiedy świat zostanie wczytany ponownie, zapomina o swojej walce i zaczyna spokojnie.

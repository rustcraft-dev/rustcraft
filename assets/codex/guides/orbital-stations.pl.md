module: space
# Stacje orbitalne

Stacja to baza, która krąży wokół Ziemi. Zbuduj ją w otwartym kosmosie, wysoko nad ziemią, z dowolnych bloków gry; załóż ją [[OrbitalCore|rdzeniem orbitalnym]], a od tej chwili porusza się po swojej orbicie, ze wszystkim, co w niej jest, podczas gdy ty mieszkasz na pokładzie. Zobacz [[guide:living-in-space|Życie w kosmosie]], żeby dowiedzieć się o powietrzu i skafandrze.

## Zakładanie stacji

1. Wytwórz [[OrbitalCore|rdzeń orbitalny]] na ziemi: żelazo, szkło i miedź.
2. Wznieś się do otwartego kosmosu, za Voûte i przed pierścieniem asteroid, i tam buduj. Wszystko, co ma być w stacji, musi stykać się z rdzeniem, ściana w ścianę, przez inne bloki: ściany, podłogi, skrzynie, maszyny.
3. Kliknij rdzeń prawym przyciskiem. Ekran **Załóż stację** prosi o nazwę i orbitę, a dla każdej orbity mówi, ile trwa jeden obrót, jak szybko leci stacja i jaką część każdego obrotu spędza w cieniu Ziemi.
4. Naciśnij **Załóż**. Każdy blok połączony z rdzeniem trafia do stacji, z tym, co zawierają skrzynie, piece i baterie. Ty, inni gracze wokół i statki obok lecicie razem z nią, z prędkością, którą mieliście: nic się nie rusza, ale jesteś już na pokładzie.

Stacja mieści do 50 000 bloków, w promieniu 256 bloków od rdzenia z każdej strony. Tam, gdzie nie można jej założyć, ekran mówi dlaczego: za blisko ziemi, za blisko pierścienia albo planety, nie w otwartym kosmosie albo za duża.

## Trzy orbity

- **Niska**: okrąg wokół Ziemi przez miejsce, w którym ją założyłeś, blisko płaszczyzny równika. Im niżej stacja, tym krótszy jej obrót.
- **Polarna**: okrąg przez to samo miejsce, który przechodzi nad oboma biegunami: widzi, jak przesuwa się pod nią cała Ziemia.
- **Stała**: stacja obraca się razem z Ziemią i zostaje nad tym samym miejscem ziemi, na dowolnej wysokości. Nad Ziemią, która się nie obraca, stoi w miejscu.

Udział cienia ma znaczenie dla [[SolarPanel|paneli słonecznych]]: stacja w cieniu Ziemi nic z nich nie czerpie. Przetrwać to pozwalają baterie.

## Życie na pokładzie

Wewnątrz stacji panuje zwykły świat: skrzynie, piece, uprawy, prąd, sygnał i tryb Architekta działają jak na ziemi. Nic nie waży i nie ma powietrza, jak wszędzie w otwartym kosmosie: uszczelniaj pomieszczenia i napełniaj je, na zewnątrz noś skafander, lataj z plecakiem odrzutowym. Ziemia i słońce przesuwają się, gdy stacja leci: na większości orbit Ziemia przez część każdego obrotu zasłania słońce.

Zniszczenie rdzenia nie cofa stacji: zostaje na swojej orbicie.

## Ciężar na pokładzie: generator grawitacji

[[GravityGenerator|Generator grawitacji]] daje uszczelnionemu pomieszczeniu ciężar ziemi. Wytwórz go z żelaza, miedzi i [[Battery|baterii]], umieść w ścianie pomieszczenia, przodem do środka, i zasilaj prądem.

- Jego ciężar zawsze ciągnie w dół, niezależnie od tego, jak leci stacja: buduj podłogi, nie ściany, żeby na nich stać.
- Pobiera 2 kW na każde 1 000 komórek pomieszczenia. Niedostatecznie zasilone pomieszczenie waży proporcjonalnie mniej; niezasilone nic.
- Pomieszczenie musi być szczelne: otwórz drzwi albo rozbij ścianę, a pomieszczenie nic nie waży, dopóki znowu nie zostanie zamknięte. Na stacji pomieszczenie może mieć nawet 32 768 komórek, osiem razy więcej niż na ziemi czy w otwartym kosmosie: sala, hangar.
- Pobliski [[GravityCrystal|kryształ grawitacji]] nadal z nim wygrywa. Czują go gracze, zwierzęta i wyrzucone przedmioty; HUD pokazuje, ile ważysz tam, gdzie jest go mniej niż na ziemi.

## Hangary

Hangar wpuszcza i wypuszcza statki bez utraty powietrza.

- **Panele hangaru** ([[HangarPanel|panel hangaru]]) tworzą jego wrota. Panele połączone ściana w ścianę to jedne wrota, niezależnie od rozmiaru, do 1 024 paneli. Sygnał na którymkolwiek z nich, dźwignia, przycisk albo przewód, chowa je wszystkie naraz: schowany panel to cienka rama, przez którą przechodzą gracze, statki i powietrze. Kiedy sygnał ustaje, wrota wracają, ale nigdy na gracza ani na statek: czekają, aż droga będzie wolna.
- **Kurtyny powietrzne** ([[HangarCurtain|kurtyna powietrzna]]) trzymają powietrze. Podłącz je do sieci prądu jak każdą maszynę: zasilony każdy blok to blada tafla światła, która zatrzymuje powietrze w pomieszczeniu, podczas gdy gracze, statki i przedmioty przez nią przechodzą. Bez prądu albo zatrzymana sygnałem kurtyna jest tylko otworem. Każdy blok pobiera 100 W.

Postaw ścianę kurtyn tuż za wrotami: otwórz panele, a hangar zachowa powietrze, gdy statek przelatuje przez kurtynę. Zamknij je, zanim zabraknie prądu.

## Powrót

Opuść stację, wylatując z niej, z plecakiem odrzutowym albo statkiem, wystarczająco daleko od jej bloków: jesteś z powrotem w otwartym kosmosie, nadal poruszając się razem ze stacją. Stamtąd zejdź na Ziemię jak z każdej podróży w kosmos. Żeby wrócić na stację, leć do niej jak do statku: kiedy znajdziesz się blisko, znowu jesteś na pokładzie.

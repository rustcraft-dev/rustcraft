# Pociągi

Własna kolej, na torach, które skręcają: ułóż linię, postaw na niej lokomotywę i jej wagony, rozpal ogień i jedź. Każdy na pokładzie chodzi, siada, śpi i gotuje, a krajobraz przesuwa się za oknem. Pociągi nie mają nic wspólnego z [[Rail|szynami]] i wagonikami, które działają jak zawsze.

## W pięć minut

- Zrób [[TrackLayer|układacz torów]] i miej przy sobie [[Rail|szyny]].
- Z układaczem torów w ręce kliknij prawym ziemię tam, gdzie zaczyna się linia, idź dalej, kliknij prawym tam, dokąd ma prowadzić, i jeszcze raz.
- Postaw na torze [[LocomotiveCrate|lokomotywę]], przodem w stronę, w którą ma ruszyć, potem tuż za nią [[CoachCrate|wagon osobowy]]. Sprzęgają się same.
- Kliknij prawym [[SteamBoiler|kocioł]] z węglem w ręce, kilka razy.
- Kliknij prawym [[VehicleHelm|ster]] w kabinie, żeby usiąść, i pchnij do przodu.

## Układanie toru

{{recipe TrackLayer}}

- **Prawy klik** ustawia początek. Każdy kolejny prawy klik układa tor aż do miejsca, w które celujesz, jednym łukiem, który przedłuża poprzedni tor bez kąta. Widzisz go, zanim go ułożysz: zielony, kiedy można go ułożyć, czerwony, kiedy nie można, a linia nad paskiem szybkiego dostępu mówi dlaczego.
- **Lewy klik** odkłada początek. Kliknij prawym blisko końca toru, żeby kontynuować od niego. Wyceluj w koniec innego toru, żeby się z nim połączyć: tak zamyka się pętlę.
- **Skradanie i prawy klik** zdejmuje odcinek, w który celujesz, i oddaje jego szyny. Tor pod pociągiem zostaje.
- Jedna szyna układa dwa bloki toru. W trybie kreatywnym nic nie kosztuje.
- Odcinek wznosi się najwyżej o 4 %, czyli 4 bloki na 100, a łuk ma promień co najmniej 24 bloków. Celuj dalej, żeby łuk był szerszy.
- Teren pod torem przygotowuje się sam: przekop przez wzgórze, nasyp nad zagłębieniem, most z filarami nad doliną albo wodą. Nic się za to nie płaci i nie wychodzi z tego żaden blok. Skrzynie i inne bloki, które coś zawierają, zostają tam, gdzie są: zabierz je sam, bo pociąg zatrzymuje się przed nimi.

## Wagony

- [[LocomotiveCrate]]: kocioł i kabina ze sterem.
- [[CoachCrate]]: siedzenia wzdłuż korytarza.
- [[SleepingCarCrate]]: łóżka i piec.
- [[FreightCarCrate]]: skrzynie.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Postaw skrzynię wagonu na torze, z miejscem na cały wagon. Dwa wagony, które spotkają się powoli, sprzęgają się, a z jednego do drugiego przechodzisz przez drzwi na ich końcach. Kliknij prawym [[Coupler|sprzęg]] pustą ręką, żeby odczepić wagony za nim.

Wagon jest zrobiony ze zwykłych bloków: rozbijaj je, stawiaj inne, przemaluj wszystko. Skrzynie, beczki, piece i łóżka działają na pokładzie, także w czasie jazdy. W łóżku na pokładzie przesypiasz noc, ale nie wracasz do niego po śmierci: będzie wtedy daleko.

### Budowanie własnego

- Postaw na torze [[Bogie|wózek wagonowy]]: to już jest wagon, długi na jeden blok. Buduj na nim i wokół niego.
- Postaw drugi wózek w jednej linii z pierwszym, kilka bloków dalej: wagon bierze teraz zakręty na obu, jak długi wagon.
- [[Coupler|Sprzęg]] na każdym końcu, w linii z wózkami, pozwala mu dołączyć do pociągu.
- Z [[SteamBoiler|kotłem]] i [[VehicleHelm|sterem]] staje się lokomotywą.
- Utrzymaj szerokość najwyżej pięciu bloków, inaczej będzie ocierał o tunele.

## Jazda

- **Do przodu, do tyłu**: jeden ząbek przepustnicy więcej albo mniej: cztery do przodu, dwa wstecz.
- **W lewo, w prawo**: kierunek na najbliższej zwrotnicy.
- **Skok**: hamuje, dopóki go trzymasz.
- **Skradanie**: gwizdek.
- **Opuść ster** (F): opuszcza siedzenie.

Każdy ząbek to prędkość o 6 bloków na sekundę większa od poprzedniej. Przepustnica zostaje tam, gdzie ją zostawisz: ustaw ją, wstań i przejdź się po pociągu. Pociąg sam hamuje przed końcem toru, przed blokiem na torze i przed innymi wagonami. Bez nikogo przy sterze zwalnia też na zakrętach.

- **Ogień**: kocioł spala to, co spala piec. Ciśnienie rośnie przez jakieś dwadzieścia sekund i spada, kiedy ogień gaśnie. Im mocniej ciągniesz, tym szybciej znika paliwo.
- **Obciążenie**: kocioł dzieli swoją siłę między wszystkie wagony. Przy długim pociągu albo na wzniesieniu postaw dwa.
- **Zakręty**: im ciaśniejszy zakręt, tym wolniej trzeba go brać: 24 bloki na sekundę przy promieniu 48, 17 przy promieniu 24. Ostrzega cię linia nad paskiem szybkiego dostępu. O jedną czwartą szybciej, z kimś przy sterze, pociąg wypada z szyn.

## Wykolejenie

Pociąg, który się wykolei, jedzie dalej po terenie, jak może, i niszczy to, na co trafi. Jego wagony nadal tam są: kliknij każdy prawym układaczem torów, blisko toru, żeby postawić go z powrotem. Zasada *derailing* wyłącza wypadki: */gamerule derailing false*.

## Komendy

Dla operatorów: */track lay 100 left 60 90* układa sto bloków prosto, potem ćwierć okręgu o promieniu 60 w lewo; */track lift* zdejmuje najbliższy odcinek; */train spawn locomotive* stawia gotowy wagon na najbliższym torze, a */train remove* usuwa najbliższy wagon.

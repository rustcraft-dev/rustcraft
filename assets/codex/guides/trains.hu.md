# Vonatok

Saját vasút, kanyarodó vágányokon: fektesd le a vonalat, tegyél rá egy mozdonyt és a kocsijait, gyújts be, és vezess. A fedélzeten mindenki járkál, ül, alszik és főz, miközben elsuhan a táj. A vonatoknak semmi közük a [[Rail|sínekhez]] és a csillékhez, azok ugyanúgy működnek, mint eddig.

## Öt perc alatt

- Készíts egy [[TrackLayer|sínfektetőt]], és legyenek nálad [[Rail|sínek]].
- A sínfektetővel a kezedben kattints jobb gombbal a földre, ahol a vonal kezdődik, menj tovább, kattints jobb gombbal oda, ahová vezessen, és így tovább.
- Tegyél egy [[LocomotiveCrate|mozdonyt]] a vágányra, arra nézve, amerre induljon, aztán szorosan mögé egy [[CoachCrate|személykocsit]]. Maguktól összekapcsolódnak.
- Kattints jobb gombbal néhányszor a [[SteamBoiler|gőzkazánra]], szénnel a kezedben.
- Kattints jobb gombbal a fülkében a [[VehicleHelm|kormányállásra]], hogy leülj, és nyomd az Előrét.

## Vágányfektetés

{{recipe TrackLayer}}

- A **jobb klikk** kijelöli a kezdetet. Utána minden jobb klikk odáig fekteti a vágányt, ahová célzol, egyetlen ívben, amely törés nélkül folytatja az előző vágányt. Még a lerakás előtt látod: zölden, ha lerakható, pirosan, ha nem, és a gyorssáv feletti sor megmondja, miért.
- A **bal klikk** elveti a kezdetet. Egy vágány végénél jobb gombbal kattintva onnan folytatod. Célozz egy másik vágány végére, hogy csatlakozz hozzá: így zárul be egy kör.
- A **Lopakodás és jobb klikk** felszedi azt a szakaszt, amelyre célzol, és visszaadja a síneit. A vonat alatti vágány a helyén marad.
- Egy sínből két blokknyi vágány lesz. Kreatívban ingyen van.
- Egy szakasz legfeljebb 4 %-kal emelkedik, vagyis 100 blokkon 4 blokkot, és egy kanyar sugara legalább 24 blokk. Célozz messzebbre, ha szélesebb kanyart szeretnél.
- A terep magától elkészül a vágány alatt: bevágás a dombon át, töltés a mélyedésben, pilléres híd a völgy vagy a víz felett. Semmibe sem kerül, és egyetlen blokkot sem ad. A ládák és más blokkok, amelyek tárolnak valamit, a helyükön maradnak: szedd el őket magad, mert a vonat megáll előttük.

## A kocsik

- [[LocomotiveCrate]]: egy gőzkazán, és egy fülke a kormányállással.
- [[CoachCrate]]: ülések egy folyosó mentén.
- [[SleepingCarCrate]]: ágyak és egy kemence.
- [[FreightCarCrate]]: ládák.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Tegyél egy kocsiládát a vágányra, ahol az egész kocsi elfér. Két lassan találkozó kocsi összekapcsolódik, és a végükön lévő ajtókon át egyikből a másikba sétálsz. Kattints jobb gombbal, üres kézzel egy [[Coupler|kapcsolókészülékre]], hogy leakaszd a mögötte lévő kocsikat.

A kocsi közönséges blokkokból áll: törd ki őket, tegyél le másokat, fesd át az egészet. A ládák, hordók, kemencék és ágyak menet közben is működnek a fedélzeten. Egy fedélzeti ágyban átalszod az éjszakát, de halál után nem oda térsz vissza: addigra messze jár.

### Saját kocsi építése

- Tegyél egy [[Bogie|forgóvázat]] egy vágányra: ez már egy kocsi, egy blokk hosszú. Építs rá és köré.
- Tegyél egy második forgóvázat az elsővel egy vonalba, néhány blokkal odébb: a kocsi most már mindkettővel fordul a kanyarban, ahogy egy hosszú kocsi szokott.
- Mindkét végén egy [[Coupler|kapcsolókészülékkel]], a forgóvázakkal egy vonalban, vonathoz kapcsolható.
- [[SteamBoiler|Gőzkazánnal]] és [[VehicleHelm|kormányállással]] már mozdony.
- Legfeljebb öt blokk széles legyen, különben súrolja az alagutakat.

## Vezetés

- **Előre, hátra**: egy fokozattal több vagy kevesebb a gázkaron: négy előre, kettő hátra.
- **Balra, jobbra**: merre menjen a következő váltónál.
- **Ugrás**: fékez, amíg nyomva tartod.
- **Lopakodás**: a síp.
- **A kormány elhagyása** (F): felkelsz az ülésből.

Minden fokozat egy sebesség, másodpercenként 6 blokkal több az előzőnél. A gázkar ott marad, ahol hagyod: állítsd be, kelj fel, és sétálj egyet a vonaton. Magától fékez a vágány vége előtt, a rajta lévő blokk előtt és más kocsik előtt. Ha senki sincs a kormányállásnál, a kanyarokban is lelassít.

- **A tűz**: a kazán bármit eléget, amit egy kemence. A nyomásnak úgy húsz másodperc kell, hogy felmenjen, és leesik, ha kialszik a tűz. Minél erősebben húzol, annál gyorsabban fogy a tüzelő.
- **A teher**: a kazán ereje eloszlik az összes kocsi között. Hosszú vonathoz vagy emelkedőre tegyél kettőt.
- **A kanyarok**: minél szűkebb a kanyar, annál lassabban vehető be: 48 blokkos sugárnál másodpercenként 24 blokkal, 24-es sugárnál 17-tel. A gyorssáv feletti sor figyelmeztet. Ha ennél negyedével gyorsabban mész, és valaki ül a kormányállásnál, a vonat kisiklik.

## Kisiklás

A kisiklott vonat továbbmegy a terepen, ahogy tud, és összetöri, ami az útjába kerül. A kocsijai megmaradnak: egy vágány közelében kattints mindegyikre jobb gombbal a sínfektetővel, hogy visszategyed. A *derailing* szabály kikapcsolja a baleseteket: */gamerule derailing false*.

## Parancsok

Operátoroknak: a */track lay 100 left 60 90* száz blokk egyenest fektet, aztán egy 60-as sugarú negyedkört balra; a */track lift* felszedi a legközelebbi szakaszt; a */train spawn locomotive* egy kész kocsit tesz a legközelebbi vágányra, a */train remove* pedig elveszi a legközelebbi kocsit.

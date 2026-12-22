# Az Építész mód

Az Építész mód nagy vonásokkal alakítja a világot: egy padló, egy fal, egy kőtömb, egy üvegkupola, egy lyuk a domboldalban, egy épület lemásolva és odébb újra letéve. **Kreatívban**, **operátoroknak** való: egyjátékosban ez te vagy. A **Tab** kapcsolja be és ki; a bal felső sarokban egy panel mutatja a beállításait és a gombjait.

Amíg be van kapcsolva, az egérgombok törés és lerakás helyett rajzolnak, és messzire elér: nagyjából 128 blokkra.

## Doboz rajzolása

- **Két jobb klikk** épít. Az első kattintás azon az oldalon indul, amelyre célzol; mozgasd a célzást, és a doboz zölden nő az oldal síkjában; a második kattintás lerakja, a kezedben lévő blokkból.
- **Két bal klikk** farag, pirosan: a doboz blokkjai levegővé válnak.
- Az **Alt és két kattintás** kijelöl, kéken, és semmit sem változtat.
- A két kattintás között a **görgő** vastagítja a dobozt: felfelé magasabb lesz az építés vagy mélyebb a faragás, lefelé fordítva. **Ctrl** mellett fokonként 8 blokkot lép.
- A másik gomb elveti a rajzot.

Rajzolás közben a célkereszt alatt látszik a doboz mérete és a blokkjai száma. Egy szerkesztés legfeljebb 2 097 152 blokk: a nagyobb doboz pirosan látszik, és nem jön létre.

## A kijelölés

A legutóbb rajzolt doboz a kijelölés, kék körvonallal. Célozz az egyik oldalára, és görgess: az az oldal kifelé vagy befelé mozdul, egy kereszt jelöli. Aztán, **Alttal** és egy betűvel:

- **Alt+F** kitölti a kézben lévő blokkal, **Alt+D** (vagy **Delete**) törli.
- **Alt+R** a kijelölésben minden olyan blokkot, amilyenre célzol, a kézben lévőre cserél, vagy levegőre, ha üres a kezed.
- **Alt+C** másolja, **Alt+X** kivágja, **Alt+V** beilleszti: a másolat narancssárgán követi a célzásodat, a görgő negyedfordulatonként forgatja, egy jobb klikk lerakja, ahányszor csak akarod, egy bal klikk pedig befejezi a beillesztést.
- **Alt+E** halmozza: a másolatai abba az irányba sorakoznak, amerre nézel, a görgő állítja a számukat (64-ig), és egy jobb klikk lerakja őket. Hosszabb fal, magasabb torony, egy sor oszlop.
- **Alt+Q** elfelejti a kijelölést.

A betűk azok, amelyek a billentyűzeteden vannak: AZERTY billentyűzeten az **Alt+Z** a Z feliratú gomb.

## Alakzatok, kitöltések és maszkok

- **Alt+S** a dobozba rajzolt alakzatot váltja: doboz, álló henger vagy gömb. A rajz mutatja a gyűrűit.
- **Alt+H** a kitöltést váltja: tömör, üreges (egy blokk vastag héj), falak (padló és mennyezet nélkül) vagy élek (egy keret).
- **Alt+M** a maszkot váltja: mindenre, csak a levegőbe (ami áll, marad), vagy csak blokkokra (a levegő levegő marad: egy domb új kőburkolatot kap).
- **Alt+B** véletlenszerűen keveri a gyorssávod összes blokkját, kőből és sóderből álló talajhoz vagy kopott téglafalhoz.
- **Alt+A** azt választja ki, hogy a beillesztés a levegőjét is lerakja-e, kiürítve, amit befed (pontos másolat, az alapértelmezett), vagy meghagyja, ami ott van.

A faragás és a törlés követi az alakzatot, de mindig az egészet kiüríti.

## Tervrajzok

A tervrajz egy saját fájlban megőrzött építmény, amelyet bármely más világban lerakhatsz: egy másik világodban, vagy egy szerveren, ahol operátor vagy.

- Jelöld ki az építményt (**Alt** és két kattintás), aztán az **Alt+P** megnyitja a tervrajzaidat. Írj be egy nevet, és nyomj **Entert**: a kijelölés úgy mentődik el, ahogy van, a blokkok a saját irányukban, a levegővel együtt. A vágólap nem változik.
- Egy másik világban **Alt+P**, aztán **Lerakás** egy tervrajz mellett: narancssárgán követi a célzásodat, mint egy beillesztés, a görgő forgatja, és egy jobb klikk lerakja, ahányszor csak akarod. Az **Alt+Z** visszavonja.
- A tervrajz egy fájl a játékmappa *blueprints* mappájában, a neve a fájlneve: másold át, ha megosztanád egy barátoddal, ő pedig teszi a sajátjába. Ez egyben egy mentett pálya is, amelyet egy csomag a *maps* mappájából lerakhat.
- Azok a blokkok, amelyeket a célvilág nem ismer (egy ott hiányzó csomagéi), üresen maradnak, és a játék megnevezi őket. A ládák üresen kerülnek le, és a blokkokon kívül semmi sem őrződik meg.

A **Törlés** rákérdez, mielőtt végleg eltávolít egy tervrajzot.

## Visszavonás és újra

**Alt+Z** visszavonja a legutóbbi szerkesztésedet, **Alt+Y** újra megcsinálja. A szerver az utolsó 32 szerkesztésedet őrzi, amíg a világban vagy; minden operátor csak a sajátját vonja vissza. Egy nagy szerkesztés néhány másodperc alatt kerül le: a panel mutatja, hol tart, és a következő utasításaid megvárják.

## A csevegésben

- A */fill <x1> <y1> <z1> <x2> <y2> <z2> <blokk> [kitöltés] [alakzat]* kitölti a dobozt két sarok között: a *~* a saját helyed, a *~3* három blokkra van tőle. Az *air* törli. Példa: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- Az */undo* visszavon, a */redo* újra megcsinál, mint az **Alt+Z** és az **Alt+Y**.

A többiről lásd: [[guide:commands|parancsok]].

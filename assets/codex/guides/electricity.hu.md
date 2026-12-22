module: rustcraft:electricity
# Elektromosság

Az elektromosság energiát visz a termelő gépektől a felhasználó gépekig. Égess tüzelőt egy [[CombustionGenerator|égéses generátorban]], vagy vedd az energiát a napból, a szélből, a vízből és a viharokból; vezess [[PowerCable|tápkábeleket]] a gépeidhez; tedd el, ami marad, [[Battery|akkumulátorokba]]. Vele az [[InductionFurnace|indukciós kemencék]] saját tüzelő nélkül olvasztanak, egy [[Drill|fúró]] aknát ás a világ aljáig, egy [[TeslaCoil|Tesla-tekercs]] pedig éjjel őrzi a bázisodat.

A teljesítményt wattban (W) mérik: ennyit termel vagy használ egy gép másodpercenként. Az energiát joule-ban (J): ennyi van egy akkumulátorban. A nagy értékek előtagot kapnak: 1 kW az 1000 W, 1 kJ az 1000 J. Egy 1 kW-os gép egy másodperc alatt 1 kJ-t használ el.

A legtöbb géphez [[CopperCoil|réztekercs]] kell, nyolc rézhuzal egy vasrúd körül.

{{recipe CopperCoil}}

## Hálózatok

- Az egymáshoz oldalukkal érő elektromos blokkok össze vannak kötve: kábel kábellel, kábel géppel, gép géppel. Nincs irány, amit elronthatnál.
- Az összes összekötött blokk egy hálózatot alkot. A hálózat minden pillanatban elosztja a fogyasztói között, amit a termelői adnak.
- A nap, a szél és a víz ad először, ingyen. A generátorok csak a maradékért égetnek, és az akkumulátorok töltéséért.
- Amit a fogyasztók nem használnak el, az az akkumulátorokat tölti. Ha a termelők nem adnak eleget, az akkumulátorok pótolják a különbséget.
- Ha még az akkumulátorok sem fedezik, minden fogyasztó ugyanakkora részt kap abból, amit kér, és annyival lassabban dolgozik: a hálózat *ki van éhezve*.
- Az az ingyenes energia, amelyet egy fogyasztó sem használ és egy akkumulátor sem vesz fel, elvész: a turbina attól még forog.
- A kábel világít, amíg a hálózata energiát mozgat.
- Egy hálózat nagyon nagy lehet, de nem végtelen: 32 768 blokk felett egyáltalán semmi sem folyik benne.
- Egy rossz bekötéstől semmi sem robban fel, nem ég le és nem törik el.

{{recipe PowerCable}}

## Termelők

### Égéses generátor

[[CombustionGenerator]] (1,5 kW): bármilyen kemencetüzelőt eléget. Nyisd meg (jobb gomb), és tedd a tüzelőt a helyére, vagy etesd egy [[Funnel|tölcsérrel]] az oldalánál; egy fölé tett tölcsér semmit sem ad neki. Egy tüzelő 20 J-t ad minden ütemért, ameddig egy kemencében égne: egy [[Coal|szén]] 32 kJ, teljes erőn nagyjából 21 másodperc. A generátor csak annyi energiáért éget, amennyit a hálózata felhasznál, így egy szén egy indukciós kemencében ugyanannyi tárgyat olvaszt, mint egy kemencében (8), csak gyorsabban. Égés közben világít és füstöl.

{{recipe CombustionGenerator}}

### Napelem

[[SolarPanel]] (150 W): a nappali fényből termel: délben teljes erővel, reggel és este kevesebbet, éjjel semmit. Az eső a felére, a zivatar a negyedére csökkenti. Szabad ég kell neki: semmilyen blokk nem lehet felette, még üveg sem. 5 másodpercenként ellenőrzi az egét. Délben hat napelem ellát egy indukciós kemencét.

Az [[guide:space|Űrben]], y 1 500 felett a legerősebb a nap: az a napelem, amely látja az eget, bármilyen időben a déli teljesítménye kétszeresét adja, 300 W-ot, amíg egy bolygó el nem árnyékolja. A Naphoz közel többet ad, tőle távol kevesebbet.

{{recipe SolarPanel}}

### Szélturbina

[[WindTurbine]] (1,2 kW): a szélből termel, amely a magassággal erősödik: a tenger szintjén (y 62) és alatta semmit, 64 blokkal a tenger felett (y 126) és feljebb mindent, félúton a felét. Az időjárás szabja meg, ott mennyit kap: derült időben a teljesítménye 60 %-át, esőben 90 %-át, zivatarban 120 %-át. A lassú széllökések ezt fél perc alatt 20 %-kal fel vagy le mozdítják.

A rotorja azelőtt az oldal előtt forog, amelyik rád nézett, amikor leraktad: egy 3 blokk sugarú korong, 7 blokk széles, sarkok nélkül, az oldal előtti cella körül. Tartsd ezt a korongot blokkoktól és más turbinák korongjától szabadon: két egymás melletti turbinának 7 blokk kell egyiktől a másikig. Különben a rotorja nem tud forogni: a turbinának csak az agya látszik, semmit sem termel, és azt írja: *Elzárva*. 2 másodpercenként ellenőrzi a korongját.

{{recipe WindTurbine}}

### Vízkerék

[[WaterWheel]] (legfeljebb 1,28 kW): a mozgó vízből termel. A tengelye oda mutat, ahol a lerakásakor álltál, a 3 blokk széles kereke pedig erre a tengelyre merőlegesen áll: a lapátjai a kerék blokkja körüli 8 cellába merülnek, a kerék síkjában. Minden cella, amelyben folyó víz van, egy pontot ér, amelyikben zuhanó, kettőt; az állóvíz, vagyis a forrás semmit. Egy pont 80 W, tehát mind a nyolc cellában zuhanó vízzel 1,28 kW jön ki. 2 másodpercenként ellenőrzi a vizét.

{{recipe WaterWheel}}

### Villámhárító

[[LightningRod]] (csapásonként 500 kJ): elkapja a villámot. Zivatarban az a villám, amely egy eget látó villámhárítótól 64 blokkon belül csapna le, a legközelebbi ilyen villámhárítóba csap (lásd: [[guide:weather|időjárás]]). Az 500 kJ azonnal a villámhárító hálózatának akkumulátoraiba megy, a 2 kW-os korlátjukon is túl, amennyit csak befogadnak; a többi elvész. Egy csapás megtölt egy akkumulátort és egy másiknak a negyedét: köss kettőt a villámhárítóhoz. Csapás után 5 másodpercig izzik. Ha blokk van felette, vagy jelet kap, semmit sem kap el.

{{recipe LightningRod}}

## Tárolás

[[Battery]] (400 kJ): legfeljebb 2 kW-ot vesz fel és ad le. Az elején négy csík mutatja, mennyire van tele. Tele egy indukciós kemencét nagyjából 8 percig lát el. Ha összetörik, elveszti a töltését.

{{recipe Battery}}

## Gépek

### Indukciós kemence

[[InductionFurnace]] (800 W): tüzelő nélküli kemence. Teljes erőn 5 másodperc alatt olvaszt meg egy tárgyat 4 kJ-ért, kétszer olyan gyorsan, mint egy kemence; kiéhezve lelassul. Az ablaka egy kemencéé, a tüzelő helyén egy energiamérővel. Egy fölé tett tölcsér tölti, egy alá tett üríti, mint a kemencét; egy oldalsó tölcsér semmit sem ad neki. Munka közben világít.

{{recipe InductionFurnace}}

### Fúró

[[Drill]] (2 kW): az alatta lévő 3×3-as oszlopot ássa ki, rétegenként, a világ aljáig. Minden rétegben először a középső körüli nyolc cellát ássa ki, északtól az óramutató járása szerint, aztán a középsőt, ahová fúrócsövet tesz, mielőtt lejjebb megy. Egy blokk 1 kJ-ba kerül, plusz keménységi pontonként 1,5 kJ-ba: a föld 1,75 kJ, a kő 3,25 kJ, teljes erőn másfél másodperc. Egy kőréteg nagyjából 15 másodperc.

Amit kiás, a fúró tetején lévő tárolóba kerül, vagy ha nincs, egy mellette lévőbe: észak, kelet, dél, aztán nyugat. Tároló nélkül a fúró tetejére esik. Törd ki a fúrót, és vele megy a csöve; a csőnek nincs tárgya, és semmit sem ejt.

Sosem kezd olyan rétegbe, amelyet nem tud teljesen kiásni. Megáll, és megmondja, miért:

- ha minden tárolója megtelt: *Tele*;
- víznél, lávánál vagy víz alatti blokknál: *Elárasztva*;
- olyan blokknál, amelyet semmi sem tör össze, mint az alapkő vagy az obszidián: *Törhetetlen blokk*;
- olyan blokknál, amely tárol valamit, mint egy láda, egy kemence vagy egy elektromos gép: *Tárolóba ütközött*;
- olyan helyen, ahol robbanás nem törhet, például egy mod védett területén, egy portálnál, vagy bárhol egy olyan világban, ahol a robbanások nem törnek blokkot: *Árnyékolva*;
- a világ alján: *Elérte az alját*.

Egy operátor megtilthatja a fúrókat: ahol a világ *drilling* szabálya ki van kapcsolva (*/gamerule drilling false*), ott a fúró semmit sem ás, és nem kér energiát: *Szabály tiltja*.

{{recipe Drill}}

### Tesla-tekercs

[[TeslaCoil]] (2 kW): egy bázist őriz. Egy 2 kJ-os tárolót tölt, üresről egy másodperc alatt. Feltöltve, legfeljebb másodpercenként egyszer, lecsap a legközelebbi ellenséges lényre, amelyet a tetejétől 8 blokkon belül lát: egy ív, 6 sebzés (3 szív) és egy kis lökés, amely elhasználja a tárolóját. Sosem csap le játékosra, falusira, szelídített lényre, főellenségre vagy fő őrre.

{{recipe TeslaCoil}}

## Energia messzire

### Villanyoszlopok és légvezetékek

A [[PowerPole|villanyoszlop]] úgy viszi az energiát, mint egy kábel, és légvezetékeket tart. Fogj a kezedbe egy [[WireSpool|huzaltekercset]], és használd egy oszlopon, aztán egy másikon: egy vezeték lóg közöttük, és úgy köti össze a hálózataikat, mintha összeérnének. Minden vezeték egy tekercsbe kerül.

- A két oszlop legfeljebb 32 blokkra lehet egymástól, és semmi tömör nem lehet a vezeték útjában.
- Egy oszlop legfeljebb 4 vezetéket tart. Két egymáshoz érő oszlop már össze van kötve.
- Használj egy tekercset két olyan oszlopon, amelyet vezeték köt össze, és a vezeték lejön: visszakapod a tekercsét.
- Törj össze egy oszlopot, és a vezetékei lejönnek, mindegyik elejti a tekercsét.
- Egy vezeték addig viszi az energiát, amíg mindkét oszlopának chunkja be van töltve.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Megszakítók

A [[Breaker]] úgy viszi az energiát, mint egy kábel, amíg zárva van. Használd (jobb gomb), hogy nyisd vagy zárd. Egy jel nyitva tartja, amíg tart; ha a jel megszűnik, újra zár, hacsak nem kézzel nyitottad ki. Amíg a jel tartja nyitva, a használata csak a kézi nyitást vonja vissza. A nyitott megszakító semmit sem köt össze: kettévágja a hálózatát, és mindkét fele magában működik. Tegyél egyet a bázisod egy része és a többi közé, mellé egy kart, és azzal a részt lekapcsolod.

{{recipe Breaker}}

## A jel

Az elektromosság és a jel együttműködnek:

- Az a termelő vagy gép, amely jelet kap, leáll: a generátor nem éget, a napelem, a turbina vagy a kerék semmit sem termel, a villámhárító nem kap el villámot, az indukciós kemence nem olvaszt, a fúró nem ás, a Tesla-tekercs nem tölt és nem csap le. Egy generátor melletti [[Lever|kar]] lekapcsolja.
- A megszakító, ha jelet kap, kinyílik.
- Az akkumulátor nem áll le. Egy [[Gauge|jelmérő]], amely mögött akkumulátor van, leolvassa, mennyire van tele, ahogy egy ládát is: üresen 0, tele legfeljebb 15.

## A multiméter

Fogj a kezedbe egy [[Multimeter|multimétert]], és célozz egy elérhető elektromos blokkra: a jobb felső sarokban egy kártya mutatja, amit mér.

- A gép: mi az, mit csinál, mennyi energiát ad (+) vagy vesz fel (-), és mennyit tárol.
- A hálózata: a termelt, igényelt és leadott energia, a tárolt energia ahhoz képest, amennyi az akkumulátoraiba fér, az ellátottság (az igényeltnek mekkora részét kapták meg), és hány termelője, tárolója, fogyasztója és vezetéke van.
- Egy grafikon az utolsó 30 másodpercről: oszlopok a termelésnek, jelek az igénynek.

{{recipe Multimeter}}

## A fedélzeten

Egy [[guide:vehicles|járműnek]] saját hálózatai vannak. Az egymáshoz érő elektromos blokkjai úgy vannak összekötve, mint a világban, és működnek, miközben hajózik, gurul vagy repül: kábelek, megszakítók, akkumulátorok, napelemek, égéses generátorok és a lenti alkatrészek. Egy jármű hálózatai sosem kapcsolódnak a világéihoz vagy egy másik járműéihez, még ott sem, ahol a kábeleik összeérnek: csak egy hajócsatlakozó visz át energiát, egy irányban, a partról a hajóra.

- A szélturbináknak, vízkerekeknek, villámhárítóknak, fúróknak, Tesla-tekercseknek, indukciós kemencéknek, levegő-regenerátoroknak és parti aljzatoknak a körülöttük lévő világ kell: járművön semmit sem csinálnak, és azt írják: *Járművön nem*. Ott egy huzaltekercs sem feszít ki vezetéket.
- A fedélzeti napelemnek ég kell maga fölé, a járművön és a világban is. Kevesebbet ad, ahogy a jármű megdől, fejjel lefelé pedig semmit; az Űrben a déli teljesítménye kétszeresét adja, bárhogy is fordul a jármű, egy bolygó árnyékában pedig semmit.
- Egy fedélzeti [[CombustionGenerator|égéses generátor]] a jármű tartályát égeti, a motorjai tüzelőjét, nem egy saját helyét: használj rajta egy tüzelőt (jobb gomb), és a tartályba kerül, mint egy motornál. Amíg a járművet Kreatívban vezetik, semmit sem éget.
- A fedélzeti akkumulátorok a világ mentésekor megtartják a töltésüket, és az ütközéskor letépett akkumulátor is megtartja a sajátját.
- Az a jármű, amely teljesen be nem töltött helyen van, áll, és a hálózatai is.

### Villanymotor

[[ElectricMotor]] (1 kW): úgy hajtja a légcsavarokat és a kerekeket, mint egy [[VehicleEngine|motor]], tüzelő helyett a fedélzeti energiával. Annyit vesz fel, amennyit a hajtás kér, legfeljebb 1 kW-ot, üresjáratban vagy amíg a fék tartja a kerekeket, semmit; teljes erőn olyan erősen hajt, mint egy motor. Ha kevés az energia, annyival gyengébben hajt. A motorok és a villanymotorok összeadják az erejüket: először a motorok adnak, a többit a villanymotorok. Az Űrben egy légcsavar, amelynek nincs mit löknie, semmit sem kér.

{{recipe ElectricMotor}}

### Ionhajtómű

[[IonThruster]] (3 kW): csak energiával tolja el a járművet a fúvókájától, harmad olyan erősen, mint egy [[VehicleThruster|tolóhajtómű]], tüzelő és ergol nélkül, és levegő sem kell neki: az Űrben ugyanúgy tol, mint a földön. A 3 kW-jából annyit vesz fel, amennyit a gáz kér; ha kevés az energia, gyengébben tol. Gyenge, arra való, hogy az Űrben ergol nélkül utazz, a napelemei napfényén: a felszállást hagyd a [[RocketNozzle|rakétafúvókákra]]. A sugara ciánkéken izzik, amíg tol.

{{recipe IonThruster}}

### Hajócsatlakozó és parti aljzat

Egy járművön lévő [[ShipPlug|hajócsatlakozó]] egy, a világban álló [[ShoreSocket|parti aljzatról]] tölti a járművet, egy parti hálózatról: egy dokknál, egy leszállóhelyen, egy állomáson.

- Tedd az aljzatot oda, ahol a hajó áll, a part hálózatára, a csatlakozót pedig a hajóra úgy, hogy az eleje az aljzathoz érjen, amikor a hajó ki van kötve. Egy blokkhoz tett csatlakozó attól elfelé néz; az aljzat feléd néz, amikor lerakod.
- A csatlakozó addig van bedugva, amíg a járműve pihen: lehorgonyozva, vagy másodpercenként fél blokknál lassabban. Ha már be van dugva, csak másodpercenként egy blokk felett jön ki. Kint *Kihúzva*.
- Az energia egy irányba megy, a partról a hajóra: az aljzat legfeljebb 4 kW-ot vesz fel a hálózatából, a csatlakozó pedig egy 8 kJ-os pufferen át úgy adja a fedélzeti akkumulátoroknak és gépeknek, mint egy generátor. A fedélzeten a nap után jön, és azelőtt, hogy a generátorok a tartályt égetnék. Útközben semmi sem keletkezik és semmi sem vész el. Az a hajó, amelynek tele vannak az akkumulátorai, semmit sem vesz fel: az aljzat azt írja: *Tele*.
- Egy aljzat egy csatlakozót lát el. Az elejük egy kattanással kigyullad, amíg energia folyik. Kihúzva a csatlakozó még odaadja, ami a pufferében maradt.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### A kormánynál

Egy akkumulátoros jármű kormányánál a gyorssáv feletti sor az akkumulátorok együttes töltését is mutatja, vagy azt, hogy lemerültek. Ha villanymotorok vagy ionhajtóművek is vannak a fedélzeten, *Kevés az energia* jelenik meg, amikor a kért energia felénél kevesebbet kapnak: az akkumulátorok kifogyóban vannak.

A [[Multimeter|multiméter]] a jármű blokkjait is úgy méri, mint a világéit: célozz egy elérhetőre, a fedélzeten vagy mellőle.

## Amit egy gép mond

| Állapot | Jelentés |
|---|---|
| Működik | Fut: a termelő ad, a gép mindent megkap, amit kér, a kábel vagy a megszakító energiát visz. |
| Tétlen | Nincs dolga: nincs mit olvasztani, a Tesla-tekercs feltöltve vár, a termelő energiája senkinek sem kell, az akkumulátor nem vesz fel és nem ad le, a villámhárító a villámra vár. |
| Kiéhezve | Egy gép, amely kevesebbet kap, mint amennyit kér, és annyival lassabban dolgozik. |
| A jel leállította | Jelet kap. |
| Nincs tüzelő | Egy generátor, amelynek nincs mit égetnie. |
| Nincs ég | Egy napelem vagy villámhárító, amely felett blokk van. |
| Éjszaka | Egy napelem éjjel. |
| Nincs szél | Egy szélturbina a tenger szintjén vagy alatta. |
| Elzárva | Egy szélturbina, amelynek a korongjában blokk vagy egy másik turbina korongja van. |
| Nincs víz | Egy vízkerék, amelynek a tengelye körül nincs folyó vagy zuhanó víz. |
| Tele | Egy akkumulátor, amelybe nem fér több; egy fúró, amelynek a tárolói megteltek; egy [[AirRegenerator|levegő-regenerátor]], amelynek a helyisége tele van levegővel; egy [[ShoreSocket|parti aljzat]], amelynek a hajója nem kér többet. |
| Elárasztva | Egy fúró, amely vizet, lávát vagy víz alatti blokkot ért. |
| Törhetetlen blokk | Egy fúró, amely olyan blokkot ért, amelyet semmi sem tör össze. |
| Tárolóba ütközött | Egy fúró, amely olyan blokkot ért, amely tárol valamit. |
| Árnyékolva | Egy fúró, amely olyan helyet ért, ahol robbanás nem törhet. |
| Elérte az alját | Egy fúró a világ alján. |
| Töltődik | Egy akkumulátor, amely energiát vesz fel. |
| Merül | Egy akkumulátor, amely energiát ad le. |
| Nyitva | Egy nyitott megszakító. |
| Nincs csatlakoztatva | Nem ér hozzá másik elektromos blokkhoz. |
| Túl nagy hálózat | A hálózata túl van a határon: semmi sem folyik. |
| Járművön nem | Egy szélturbina, vízkerék, villámhárító, fúró, Tesla-tekercs, indukciós kemence, levegő-regenerátor vagy parti aljzat egy járművön: a körülötte lévő világ kell neki, és ott semmit sem csinál. |
| Szabály tiltja | Egy fúró egy olyan világban, ahol a *drilling* szabály ki van kapcsolva. |
| Nincs lezárva | Egy [[AirRegenerator|levegő-regenerátor]], amely nem lezárt helyiségbe fúj: befalazva, szabad levegőn vagy egy lyukas helyiségben. Nem kér energiát. |
| Csak járművön | Egy [[ShipPlug|hajócsatlakozó]], egy [[ElectricMotor|villanymotor]] vagy egy [[IonThruster|ionhajtómű]] a világban: csak járművön működik, és itt semmit sem csinál. |
| Kihúzva | Egy [[ShipPlug|hajócsatlakozó]], amelynek az eleje nem ér [[ShoreSocket|parti aljzathoz]], vagy egy aljzat, amelyhez nem ér csatlakozó. A csatlakozó csak addig van bedugva, amíg a járműve pihen: lehorgonyozva vagy majdnem mozdulatlanul. |

## Jó tudni

- Csak a betöltött chunkok blokkjai vesznek részt: egy be nem töltött chunkba nyúló hálózat az ott állók nélkül működik.
- A folyó víz és a láva sosem mossa el az elektromos blokkokat és a fúró csövét: megállnak előttük, mint egy falnál.

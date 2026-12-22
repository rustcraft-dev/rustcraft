module: rustcraft:villages
# Falusiak és kereskedés

Minden faluban nyolc mesterség falusijai élnek: gazdák, kovácsok, térképészek, halászok, pásztorok, könyvtárosok, gyógyítók és kőművesek. Amiből sok van neked, azt [[Coin|érméért]] megveszik, és ételt, eszközöket, páncélt, gyapjút, könyveket, főzeteket, követ árulnak, meg az utat a legközelebbi kazamatához.

## Hogyan kereskedj

- Használj egy falusit (jobb klikk), hogy megnyisd az ajánlatait.
- Egy csere elveszi az árát a leltáradból, és odaadja az árut. Ha nem tudod kifizetni, nem jön létre.
- A kereskedőablak bezárul, ha **5 blokknál** messzebb mész.
- Az első cseréd meghozza a [[page:achievements|Tisztességes ár]] eredményt.

### Érmék

Az érme az egyetlen pénz, és nem barkácsolható. Keress vele úgy, hogy eladsz a falusiaknak, vagy találd meg: a hajóroncsok ládáiban az esetek felében 2–9 van, az elásott kincsekében 8–24, és horgászva egy kincs 4 érme is lehet. Lásd: [[guide:structures|építmények]] és [[guide:fishing|horgászat]].

### Készlet és feltöltés

Minden ajánlatnak van készlete: naponta ennyiszer teljesíti egy falusi. Ha elfogyott, az ajánlat vár. Minden falusi **napkeltekor** tölti fel az összes ajánlatát. A készlet falusinként számít, így két kovács kétszer annyi kardot ad el.

### Szintek

A falusi minden cserével tapasztalatot szerez, a magasabb szintű ajánlataival többet, és **Kezdőből** Tanonccá, Segéddé, Szakértővé, végül **Mesterré** válik. Minden szint megnyitja a hozzá tartozó ajánlatokat: a kereskedőablak mutatja a falusi szintjét, a tapasztalatát és a még zárt ajánlatokat. A lenti ajánlatok sorrendje a szintjüket követi.

## Az ajánlatok

{{table trading.offers | Te adod | Te kapod | Naponta | Útbaigazítás a legközelebbi kazamatához}}

### Útbaigazítás egy kazamatához

A térképész utolsó ajánlata nem tárgy: a csevegésben megmondja, hol a legközelebbi kazamata, bármilyen fajta (rom, kripta vagy szentély), 2048 blokkon belül keresve. A válasz megnevezi a fajtát, a távolságot, a nyolc égtáj egyikét, kriptánál és szentélynél pedig azt is, hány blokkal van feljebb vagy lejjebb. Például: *„A legközelebbi kazamata: kripta, 100 blokkra, irány: észak, 40 blokkal lejjebb”*.

Kazamata nélküli világban a válasz: *„Ebben a világban nem ismert kazamata”*. A kazamatákról bővebben: [[guide:structures|építmények]].

## Falusiak

- Nappal a falusi az otthona körül sétál, és a séták között pihen. **Éjjel hazamegy, és otthon marad.** Átmegy az ajtókon, kereskedés közben pedig egy helyben áll.
- Semmi sem sebezheti a falusit: az ütések, a nyilak és a fröccsenő főzetek sem ártanak neki. Az ellenséges lények nem törődnek a falusiakkal, csak játékosokra vadásznak.

### Mesterségek és munkahelyek

Egy falu minden kis és nagy háza egy falusit kap, aki bent születik, a munkahelyével együtt. A mesterségek a házak építési sorrendjében követik egymást. Mindegyiknek megvan a maga munkahelye: a gazdának a komposztláda, a kovácsnak a kovácspad, a térképésznek a térképasztal, a halásznak a halfüstölő, a pásztornak a szövőszék, a könyvtárosnak az olvasópult, a gyógyítónak a gyógyszerasztal és a kőművesnek a kőfűrész. A többi épületben, például a kovácsműhelyben, a magtárban vagy a szántóföldön, nincs falusi.

### Növekvő falu

Nappal két egymáshoz közeli falusinak gyermeke születik, ha a falu valamelyik ágya mellett nem lakik falusi, mindkettőnek legfeljebb kétnaponta egyszer. A gyermek felnőttként születik a szabad ágy mellett, és olyan munkahely mesterségét kapja, amelyiknél hiányzik a falusi, különben az egyik szülőét. Építs ágyakat és munkahelyeket egy faluba, és növekedni fog.

## A rendelőtábla

Minden falu kútjánál áll egy rendelőtábla. Használd (jobb klikk), hogy elolvasd a ma kitett három rendelést, leadd, amit teljesítettél, és megnézd a hírnevedet. Rendelést a tábla mellett az **/orders take <szám>** paranccsal vállalsz; az **/orders** felsorolja a tieidet, az **/orders drop <szám>** pedig lemond egyről. Egyszerre legfeljebb három lehet nálad.

- **Szállítás**: vidd az árut a táblához, az elveszi.
- **Legyőzés**: győzz le egy bizonyos fajta lényt a rendelés felvétele után.
- **Felfedezés**: menj el egy helyre, aztán gyere vissza. A csevegés szól, amikor odaértél.

A rendelés érmét és **hírnevet** fizet. 15, majd 40 hírnévnél a táblák nagyobb, jobban fizetett rendeléseket tesznek ki.

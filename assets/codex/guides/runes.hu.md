module: rustcraft:magic
# Rúnák

Az éterrúnák izzó jellel vésett kőtáblák. Viselj egyet a leltár aktív kiegészítőhelyén, és nyomd meg a kiegészítő gombot (V), hogy elmondd a varázslatát: lépés a levegőn át, fényoszlop, amely felemel, vagy fényhíd az űr felett. Kézben tartva a rúna semmit sem csinál: a jobb gomb az aktív helyre teszi, ha az szabad. A rúna kiegészítő: sosem kopik el, és pihennie kell egy kicsit, mielőtt újra használhatod; ezt a gyorssáv melletti helye mutatja.

## Éterszilánkok

Minden rúna és a [[LightTether|fénykötél]] is [[EtherShard|éterszilánkból]] készül: négy [[CrystalShard|kristályszilánk]] egy [[Feather|toll]] körül kettőt ad. A kristályszilánk [[Glowcrystal|fénykristályból]] jön, a kristálybarlangokban.

{{recipe EtherShard}}

## A három rúna

| Rúna | Mit csinál | Pihenő |
|---|---|---|
| [[EtherStepRune]] | Egy szempillantás alatt 5 blokkot lépsz a nézésed irányába | 1,2 mp |
| [[RisingColumnRune]] | Fényoszlopot emel a lábadnál 6 másodpercre | 10 mp |
| [[EtherBridgeRune]] | Fénylapokat rak a lábad alá az űr felett 5 másodpercig | 8 mp |

### Az éterlépés rúnája

{{recipe EtherStepRune}}

- 5 blokkot lépsz oda, ahová nézel, akár fel vagy le is, és megtartod a sebességedet: ha esés közben lépsz, tovább esel, ha futás közben, tovább futsz.
- Fal előtt megáll, és portálon sosem megy át. Ha falnak állsz, nem sül el, és nem is kell pihennie.
- A gombot lenyomva tartva csak egyszer sül el: a következő lépéshez nyomd meg újra.
- A lefelé lépés beleszámít az esésed magasságába; a felfelé lépés semmit sem vesz le belőle.

### Az emelkedő oszlop rúnája

{{recipe RisingColumnRune}}

- Az oszlop ott áll, ahol megidézted, 2 blokk a sugara és 20 a magassága, 6 másodpercig, a teteje felé pedig elhalványul.
- Benne járva másodpercenként nagyjából 6 blokkal emel. Lopakodj, hogy lassan leereszkedj. Aki benne esik, sosem sérül meg.
- Ha belesiklasz, felemel, mint a termik, és visszaadja a szárnyad csapásait.
- Az oszlopodat bárki használhatja, nem csak te.

### Az éterhíd rúnája

{{recipe EtherBridgeRune}}

- 5 másodpercig, bárhol jársz az űr felett, egy fénylap kerül a lábad alá, abban a magasságban, ahonnan a hidat megidézted: sétálj ki egy szakadék fölé, és megtart.
- Minden lap 3 másodperccel azután tűnik el, hogy lelépsz róla. Amíg rajta állsz, megmarad.
- Az ugrás a hídra érkezik vissza; lap sosem kerül blokkba, csak a levegőbe.
- A lapok nem bányászhatók és nem vehetők fel, és egyik mentés sem őrzi meg őket.

## A fénykötél

{{recipe LightTether}}

A [[ChainGrapple|láncos csáklya]] fényből újraalkotva. Az aktív helyen viseled, ugyanúgy a kiegészítő gombbal dobod és használod (lásd: [[guide:controls|irányítás]]), ugyanazokkal a szabályokkal, de a sugara akár **28 blokkra** is megkapaszkodik, a lánc 18-ával szemben. Ugyanolyan gyorsan húz, mint a lánc.

## Jó tudni

- Az oszlop és a híd a világ függőlegesét követi: egy [[GravityCrystal|gravitációs kristály]] vonzásában nem idézhetők meg, és nem is pihennek. Az éterlépés bármilyen vonzásban működik.
- Kreatívban repülés közben egyik rúna sem működik.
- A szerverek és a hivatalos hálózat játékai kikapcsolhatják a rúnákat: ez a */gamerule* *blinking* szabálya, lásd: [[guide:commands|parancsok]]. A már megidézett oszlop vagy híd végigfut.

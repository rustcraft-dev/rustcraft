# Játékmódok

Egy világnak létrehozáskor játékmódja, nehézsége és világtípusa van; mindhármat az Egyjátékos képernyő **Új világ** ablakában választod ki (Ctrl + N). A játékmód és a nehézség később egy paranccsal megváltoztatható, a világtípus nem.

## Túlélő és Kreatív

Két fő játékmód van. A Túlélő az alapértelmezett.

|  | Túlélő | Kreatív |
|---|---|---|
| Sebzés | Az esés, a lények, a tűz, a láva, a fulladás és az éhség sebez | Semmi sem sebez |
| Éhség és levegő | Az étel fogy, víz alatt a levegő elfogy | Soha |
| Életerő | Csak akkor tér vissza, ha az étel legalább 18 | Magától tér vissza, 4 mp-enként 1 pont |
| Repülés | Nincs | Van, az F vagy két ugrás kapcsolja; a blokkok úgy állítanak meg, mint gyalog |
| Tárgyak | Bányászod, barkácsolod, találod | A leltár melletti tárgyböngészőből veszed |
| Bűvölés és az üllő | Tapasztalatszintbe kerül | Ingyenes |
| Íj és számszeríj | Lövésenként egy nyílvesszőt vagy számszeríjvesszőt használ | Nem kell lövedék |
| A lények hatásai | A méreg, a lassúság és a többi hat rád | Soha; a főzetek továbbra is hatnak |
| Halál | Mindent elejtesz, ami nálad van | Semmit sem ejtesz el |
| Eredmények | Megszerezhetők | Nem szerezhetők meg; csak a játékidő számít |

Kreatívban a tárgyböngésző katalógusa adja a tárgyakat: egy kattintás teljes köteget tesz a kurzorra, a jobb klikk egy tárgyat, a Shift + klikk teljes köteget a leltáradba. A katalógusra visszaejtett köteg megsemmisül. Ha repülés közben Kreatívból Túlélőbe váltasz, a földre kerülsz.

### Kaland

A harmadik mód, a Kaland olyan Túlélő, amelyben nem törsz és nem raksz le blokkot: se vödör, se tűz, se kapálás, se ültetés. Az ajtók, karok, gombok és székek működnek. A hivatalos hálózat pályái ebben a módban futnak.

### Néző

A negyedik mód, a Néző, láthatatlanul enged körülnézni: mindig repülsz, akár a blokkokon át, senki sem lát, és semmihez sem érsz hozzá. Nem törsz, nem raksz le és nem használsz blokkot, nem ütsz és téged sem ütnek, és semmit sem veszel fel; a lények nem törődnek veled. A **/spectator** kapcsolja be, és újra beírva visszavisz az előző módodba.

### Módváltás

Írd be a csevegésbe (T), hogy **/gamemode creative**, **/gamemode survival** vagy **/gamemode adventure** (vagy **/gamemode spectator**). Csak a saját módodat váltja. Egyjátékos világban mindig használhatod; szerveren operátori jog kell hozzá. Lásd: [[guide:commands|Parancsok]].

Minden játékos módja vele együtt mentődik. A világhoz választott módban az új játékosok indulnak.

## Nehézség

A nehézség a világé, és mindenkire érvényes benne. Meghatározza, mekkorát ütnek az ellenséges lények, és hogy egyáltalán vannak-e. A Normál az alapértelmezett.

| Nehézség | Mit csinál |
|---|---|
| Békés | Nincsenek ellenséges lények. Amelyek már a világban vannak, eltűnnek. A Parázsanya sosem ébred fel. |
| Könnyű | Egy *d* erejű ütés a felét plusz 1-et sebez, lefelé kerekítve, és sosem többet *d*-nél. |
| Normál | Az ütések teljes sebzést okoznak. |
| Nehéz | Az ütések a felével többet sebeznek, lefelé kerekítve. |

Ennyi lesz néhány ellenség ütése életerőpontban (neked 20 van):

{{table game-modes.blows | Lény | Könnyű | Normál | Nehéz}}

Az ellenségek mélyebben is nagyobbat ütnek: lásd: [[guide:depths|A mélység]]. A páncél csökkenti ezeket az ütéseket (lásd: [[page:armour|Páncél]]). A nehézség nem változtat az esésen, a tűzön, a fulladáson és az éhségen.

Módosítás: **/difficulty peaceful**, **easy**, **normal** vagy **hard**. Békésen az ellenségek a következő ütemben eltűnnek.

## Világtípusok

| Típus | Milyen a világ |
|---|---|
| Alapértelmezett | Kontinensek, tengerek és minden biom a szokásos méretben. |
| Nagy biomok | Kétszer akkora biomok, és velük a kontinensek is. |
| Szigetvilág | Szigetek egy széles tengeren szétszórva. |
| Egyetlen biom | Mindenhol egy biom. |

Mindegyikről lásd: [[page:biomes|a biomok]].

Az Új világ ablak az Alapértelmezettet, a Nagy biomokat és a Szigetvilágot kínálja. Egyetlen biomos világot dedikált szerver készít, amikor létrehozza a világát:

**rustcraft-server --world-type single-biome --biome desert**

A biomot a kulcsával nevezed meg, például **plains**, **jungle** vagy **ice_spikes**. A szerver **--world-type**, **--game-mode** és **--difficulty** opciója csak az általa létrehozott világra vonatkozik: egy meglévő világ megtartja a sajátját. Lásd: [[guide:multiplayer|Többjátékos mód]].

Az Új világ ablak Mag mezője egy számot vár 0 és 4294967295 között; üresen hagyva a mag véletlen.

## Lásd még

- [[guide:first-day|Az első napod]] Túlélő módban
- [[guide:health|Életerő és éhség]]
- [[guide:controls|Irányítás]]

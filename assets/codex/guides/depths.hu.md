# A mélység

A föld alatti világ három szintre oszlik, mindegyik nehezebb, mint a fölötte lévő. Minél mélyebbre mész, annál erősebbek és többen vannak az ellenséges lények, és annál jobb, amit ejtenek. Amikor először érsz el egy szintet, a neve megjelenik a képernyőn, és kapsz egy [[page:achievements|eredményt]].

## Kétféle világ

Az **új világ** mély: a köve y 0 alatt homálykőbe vált át, és y -64-nél ér az alapkőig. A mélység bevezetése előtt mentett világ **sekély** marad, ahogy létrejött: az alapkő y 0-n van. A szintek, a láva és az ércek a kettőben más magasságban vannak.

| | Új világ | Régi világ |
|---|---|---|
| Alapkő | y -64, egyenetlenül -60-ig | y 0 |
| Legmélyebb barlangok | y -59 | y 6 |
| Lávatavak | minden barlang y -54-en és lejjebb | minden barlang y 10-en és lejjebb |
| [[Gloomrock]] | y 0 alatt, -2 és 0 között kővel keveredve | nincs |
| Barlangi biomok | y 46-tól -56-ig | nincs |

A barlangok egymástól nagyjából 48 blokkra lévő emeleteken húzódnak. y 48 alatt termekké nyílnak, új világban pedig y 0 alatt hatalmas üregekké tágulnak. Az alapkő nem törhető. Ha y -114 alá zuhansz, kiesel a világból és meghalsz.

## A három szint

Egy hely csak akkor számít föld alattinak, ha valódi talaj van fölötte: a víz, a lomb és a növények nem takarják el az eget, így egy tó feneke egyik szinthez sem tartozik.

| Szint | Új világ | Régi világ | Ellenségek ereje |
|---|---|---|---:|
| Barlangok | y 50 alatt | y 50 alatt | 100 % |
| Mélység | y 0 alatt | y 20 alatt | 150 % |
| Kemence | y -40 alatt | y 12 alatt | 200 % |

### Min változtat az erő

Egy ellenséges lény annak a szintnek az erejét tartja meg, ahol megjelent. Az erő szorzó, felfelé kerekítve:

- az életereje, az ütéseinek sebzése és az érte járó tapasztalat;
- hány ellenség lehet körülötted egyszerre: 10, aztán 15, aztán 20, 64 blokkon belül;
- milyen gyakran jelennek meg: a Barlangokban 2 másodpercenként egy próba, a Mélységben egy, és 50 % eséllyel egy második, a Kemencében kettő;
- hányszor sorsolódik ki a zsákmánya, amikor megölöd: a Barlangokban egyszer, a Mélységben egyszer, és 50 % eséllyel kétszer, a Kemencében kétszer;
- hány őr lehet egy [[guide:structures|kazamatában]].

Ezenfelül a mélyben megölt lény külön zsákmányt is ejthet:

| Szint | Külön zsákmány |
|---|---|
| Barlangok | nincs |
| Mélység | [[IronIngot]], 8-ból 1 |
| Kemence | [[GoldIngot]], 6-ból 1, és [[Diamond]], 20-ból 1 |

### A barlangok ellenségei szintenként

Életerő, egy ütés sebzése Normál nehézségen, és tapasztalat:

{{table depths.hostiles | Ellenség | Barlangok | Mélység | Kemence | {health} életerő • {damage} sebzés • {xp} XP}}

Tető alatt és y 50 alatt a szokásos ellenségek a [[mob:Gnawer|Rágók]] (2–4-es falkákban) és a [[mob:Roller|Gurgulók]]. A Mélységtől lefelé 3 megjelenésből 1 inkább [[mob:Cinderling|Hamvacska]], amely felgyújtó parazsat dobál.

## Barlangi biomok

Új világban az y 46 alatti barlangok öt biom valamelyikéhez tartoznak, vagy egyikhez sem: kettő y 0 felett van, három alatta. A legközelebbit a /locate paranccsal és a nevével találod meg: limestone_halls, glowworm_grottoes, lush_caves, crystal_caves vagy basalt_galleries (lásd: [[guide:commands|parancsok]]). A köztük lévő barlangokban a saját kőzetükből nőnek cseppkövek.

### Mészkőcsarnokok

y 0 és 46 között: sápadt, rétegesen lerakódott mészkőből való csarnokok, a mennyezetről lógó és a padlón álló cseppkövekkel, oszlopokkal, ahol kettő összeért, és tiszta vizű medencékkel.

### Világítóférgek barlangjai

y 0 és 46 között: palabarlangok, amelyek mennyezetéről világítóférgek kék fonalai lógnak a mozdulatlan medencék fölé.

### Buja barlangok

Nyirkos barlangok, a padlójukat és a mennyezetüket [[Moss|moha]] borítja, a padlóban vízmedencék, óriási világító gombák, virágzó bokrok, a mennyezetről pedig akár 6 blokk hosszú [[CaveVine|barlangi indák]] lógnak, némelyiken egy lámpással, amely bevilágítja a barlangot. Békés [[mob:Mossback|Mohahátak]] legelnek itt; a barlanggal együtt jelennek meg, és mohát, néha bőrt ejtenek. A mohától a [[page:alchemy|lepárlóban]] tovább tartanak a főzetek, a barlangi indából pedig fröccsenő méreg készül.

### Kristálybarlangok

[[Geodestone|Geódakővel]] burkolt üregek, átszőve izzó [[Glowcrystal|fénykristály]] erekkel, fa magasságú kristálykévékkel, a padlón és a mennyezeten pedig [[CrystalCluster|kristálycsoportokkal]]. Egy üreg kristálya lila, azúrkék vagy rózsaszín. A kristályok és a csoportok bármivel törnek, és [[CrystalShard|kristályszilánkot]] adnak. Ezeket a barlangokat [[mob:Shardling|Szilánkocskák]] őrzik: néhány már ott van, amikor rátalálsz a barlangra, és a sötétben, geódakövön továbbiak jelennek meg. A kristályok fénye nem engedi, hogy a közelükben ellenség jelenjen meg.

### Bazalttárnák

Csak y -18 alatt, a láva közelében: lépcsős és oszlopos [[Basalt|bazalttárnák]], izzó [[Magma|magmaerekkel]] hasogatva, a padlóban lávamedencékkel. A sötétben, bazalton és magmán [[mob:Slagcrawler|Salakmászók]] jelennek meg; a harapásuk éget. A magmán állva megégsz, hacsak nem lopakodsz. A magma a tűzállóság főzetének hozzávalója.

## Veszélyek

- A **láva** rögtön 4-et sebez, és fél másodpercenként újabb 4-et, amíg benne vagy, vánszorgásig lelassít, és azután is 15 mp-ig égsz, hogy kijutottál. A víz eloltja az égést, de amíg a lávában vagy, nem.
- A **tűz** 4 mp-re meggyújt, másodpercenként 1 sebzéssel. A Hamvacskák parazsa és a Salakmászók harapása is meggyújt.
- **Víz**: 15 mp-re elég levegőd van, utána másodpercenként 2 életerőt vesztesz.
- Az **esés** 3 blokk felett blokkonként 1-et sebez, és a páncél nem tompítja.

## Hogyan készülj fel

- **Fény.** Bármilyen fényforrás 8 blokkon belül, minden tengely mentén, megakadályozza, hogy ellenség jelenjen meg: menet közben tegyél le [[Torch|fáklyákat]] vagy [[Lantern|lámpásokat]], és biztonságos utat hagysz magad mögött.
- **Páncél.** Minden páncélpont 4 %-ot vesz le a lények ütéseiből, a nyilakból, a tűzből és a lávából. Egy teljes vaspáncél 60 %-ot. Lásd: [[page:armour|páncél]] és [[guide:combat|harc]].
- **Tűzállóság.** A [[FireResistancePotion|tűzállóság főzete]] (semleges alap és magma) 3 percre minden tűz-, láva- és magmasebzést megállít: a Kemence előtt idd meg.
- **Vízlégzés.** A [[WaterBreathingPotion|vízlégzés főzete]] (semleges alap és [[Kelp|moszat]]) 3 percig tele tartja a levegődet.
- **Éjjellátás.** Az [[NightVisionPotion|éjjellátás főzete]] (semleges alap és [[RawGlowfin|nyers fényúszó]]) 3 percre kivilágosítja a világot.
- **Víz.** Egy [[WaterBucket|vizesvödör]] eloltja az égést. Ha víz ér egy lávaforrást, obszidián lesz belőle, a folyó lávából pedig zúzottkő. A víz a Hamvacskákat is megöli.
- **Csákány, amellyel visszafelé is átbányászod magad.** Az aranyhoz és a gyémánthoz vascsákány kell; lásd: [[guide:ores|ércek]].
- **Újraéledési pont.** Használj egy hálózsákot, mielőtt lemész: ha meghalsz, ott éledsz újra. Lásd: [[guide:health|életerő]].

Lent, a láva szintjén vár a Parázsanya, a barlangjában. Egy [[DepthsCompass|mélységiránytű]] mutatja az utat. Lásd: [[guide:ember-mother|a Parázsanya]].

# Režim Architekt

Režim Architekt tvaruje svět velkými tahy: podlaha, zeď, kvádr z kamene, skleněná kupole, díra do kopce, budova zkopírovaná a znovu položená o kus dál. Je pro **operátory** v **tvořivém režimu**: ve hře pro jednoho jsi to ty. Zapíná a vypíná se klávesou **Tab**; panel vlevo nahoře ukazuje jeho nastavení a klávesy.

Když je zapnutý, tlačítka myši místo rozbíjení a pokládání kreslí a dosáhnou daleko: asi 128 bloků.

## Kreslení oblasti

- **Dvě kliknutí pravým** staví. První kliknutí začne na stěně, na kterou míříš; pohni zaměřovačem a oblast v rovině té stěny zeleně roste; druhé kliknutí ji položí z bloku, který držíš v ruce.
- **Dvě kliknutí levým** červeně vyřezávají: bloky v oblasti se změní ve vzduch.
- **Alt a dvě kliknutí** modře vybírají a nic nemění.
- Mezi oběma kliknutími **kolečko** oblast zesiluje: nahoru stavbu zvyšuje nebo výřez prohlubuje, dolů naopak. S **Ctrl** se posouvá o 8 bloků na zářez.
- Druhé tlačítko kreslení zruší.

Při kreslení se pod zaměřovačem ukazuje velikost oblasti a počet jejích bloků. Jedna úprava pojme nejvýš 2 097 152 bloků: větší oblast se ukáže červeně a neprojde.

## Výběr

Poslední nakreslená oblast je výběr, modře obtažený. Zamiř na jednu z jeho stěn a otoč kolečkem: stěna se vysune nebo zasune a označí ji křížek. Pak, s **Altem** a písmenem:

- **Alt+F** ho vyplní blokem v ruce, **Alt+D** (nebo **Delete**) ho vyčistí.
- **Alt+R** v něm nahradí každý blok stejný jako ten, na který míříš, blokem v ruce, nebo vzduchem, když máš ruku prázdnou.
- **Alt+C** ho zkopíruje, **Alt+X** vyjme, **Alt+V** vloží: kopie oranžově sleduje zaměřovač, kolečko ji otáčí po čtvrtotáčkách, pravé kliknutí ji položí, kolikrát chceš, a levé vkládání ukončí.
- **Alt+E** ho opakuje: kopie se řadí ve směru, kterým se díváš, kolečko určuje jejich počet (až 64) a pravé kliknutí je položí. Delší zeď, vyšší věž, řada sloupů.
- **Alt+Q** výběr zruší.

Platí písmena, která tvoje klávesnice píše: na klávesnici AZERTY je **Alt+Z** klávesa označená Z.

## Tvary, výplně a masky

- **Alt+S** mění tvar nakreslený v oblasti: kvádr, stojící válec nebo koule. Kresba ukazuje jeho obruče.
- **Alt+H** mění výplň: plné, duté (skořápka silná jeden blok), stěny (bez podlahy a stropu) nebo hrany (kostra).
- **Alt+M** mění masku: přes všechno, jen do vzduchu (co stojí, zůstane), nebo jen přes bloky (vzduch zůstane vzduchem: kopec potažený jiným kamenem).
- **Alt+B** náhodně míchá všechny bloky z lišty, na zem z kamene a štěrku nebo na zeď z omšelých cihel.
- **Alt+A** určuje, jestli vložení položí i svůj vzduch a vyprázdní, co zakryje (přesná kopie, výchozí), nebo nechá, co tam je.

Vyřezávání a čištění mají daný tvar, ale vždycky ho vyprázdní celý.

## Plány

Plán je stavba uložená ve tvém vlastním souboru, kterou můžeš položit v kterémkoli jiném světě: v dalším ze svých světů nebo na serveru, kde jsi operátor.

- Vyber stavbu (**Alt** a dvě kliknutí) a pak **Alt+P** otevře tvoje plány. Napiš název a stiskni **Enter**: výběr se uloží tak, jak je, bloky natočené, jak stojí, i se vzduchem. Schránka se nezmění.
- V jiném světě **Alt+P** a pak **Umístit** vedle plánu: oranžově sleduje zaměřovač jako při vkládání, kolečko ho otáčí a pravé kliknutí ho položí, kolikrát chceš. **Alt+Z** ho vezme zpět.
- Plán je soubor ve složce *blueprints* ve složce hry a jmenuje se stejně jako plán: zkopíruj ho, pošli příteli a ten si ho dá do své. Je to zároveň uložená mapa, kterou může balíček umístit ze své složky *maps*.
- Bloky, které svět, kde ho pokládáš, nemá (z balíčku, který mu chybí), zůstanou prázdné a hra je vyjmenuje. Truhly se položí prázdné a neukládá se nic než bloky.

**Delete** se před trvalým smazáním plánu zeptá.

## Zpět a znovu

**Alt+Z** vezme zpět tvou poslední úpravu, **Alt+Y** ji udělá znovu. Server si pamatuje tvých posledních 32 úprav, dokud zůstáváš ve světě; každý operátor bere zpět jen ty svoje. Velká úprava se pokládá několik sekund: panel ukazuje, jak je daleko, a tvoje další pokyny na ni čekají.

## V chatu

- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape]* vyplní kvádr mezi dvěma rohy: *~* znamená tvoji polohu, *~3* tři bloky od ní. *air* ho vyčistí. Příklad: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- */undo* a */redo* berou zpět a dělají znovu, stejně jako **Alt+Z** a **Alt+Y**.

Ostatní najdeš v průvodci [[guide:commands|příkazy]].

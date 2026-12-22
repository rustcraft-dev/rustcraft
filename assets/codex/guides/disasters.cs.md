module: rustcraft:disasters
# Přírodní katastrofy

Svět může zasáhnout trojí katastrofa: tornádo, sopečná erupce a tsunami. Krajinu opravdu rozbijí a co po nich zbude, zůstane: jizva vyvrácených stromů, nová hora, písečná pláž daleko ve vnitrozemí. Zatím je přivolává jen operátor příkazem */disaster*.

## Jak katastrofu přivolat

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: přivolá ji před tebe. Tornádo vznikne asi 140 bloků daleko, sopka asi 120.
- *[power]*: od 1 do 5, výchozí je 3. U tornáda je to jeho stupeň, EF1 až EF5.
- *[distance]*: jak daleko před tebou, v blocích.
- *[seconds]*: začne o tolik sekund dál, abys hned viděl pozdější chvíli.
- */disaster list*: co řádí, jak dlouho a jak daleko.
- */disaster stop*: hned uklidní všechny katastrofy. Láva vychladne, moře se vrátí na svou hladinu a co je rozbité, zůstane rozbité.

Najednou řádí nejvýš tři. Lišta nahoře na obrazovce ukazuje jméno té nejbližší. Svět bez modulu katastrof příkaz odmítne.

## Každá má pět dějství

Každá katastrofa projde předzvěstí, vzestupem, vrcholem, ústupem a jizvou, tedy tím, co po ní zůstane. Obloha nad ní potemní, zem poblízku se třese a slyšíš ji přicházet už z dálky.

## Tornádo

- Předzvěst: mraky klesnou a točí se nad místem, kde vznikne.
- Dotkne se země a vyrazí zpátky tam, odkud jsi ho přivolal, a projde vedle tebe.
- Vítr trhá, na co dosáhne, nejslabší věci první: listí, rostliny a sklo, pak dřevo a hlínu. Při EF4 a EF5 bere i kámen. V jeho stopě zmizí ze země tráva.
- Co utrhne, létá kolem trychtýře a kus dál padá zpátky v hromadách bloků.
- Hráče i tvory přitahuje ke svému středu a vyhazuje je nahoru. Drž se mimo jeho cestu.

## Erupce

- Předzvěst: zem duní a tam, kde sopka vyroste, žhnou trhliny magmatu.
- Výbuch otevře jícen a rozmetá bloky, pak hora roste z čediče a bloků [[Cinder]] a na vrcholu má kráter.
- Na vrcholu erupce stoupá sloup popela, uvnitř něj bijí blesky, kolem prší magmatické pumy a po svazích tečou řeky lávy. Láva, která dorazí k vodě, se změní v obsidián.
- Po kuželu se ženou pyroklastické proudy: spálí listí, z kmenů udělají [[CharredLog|ohořelé kmeny]], zapálí, co hoří, a popálí každého, koho dostihnou.
- Na krajinu kolem padá a usazuje se [[VolcanicAsh]].
- V jizvě láva ztuhne v čedič. Nová hora zůstane.

## Tsunami

- Potřebuje otevřené moře: aspoň 6 bloků hluboké na 32 blocích, do 300 bloků. Nejdřív se hledá před tebou, pak všude kolem. Bez otevřeného moře se příkaz odmítne.
- Předzvěst: moře ustoupí. Dno leží odhalené, vraky a loďky na písku.
- Pak dorazí na břeh vlna. Stoupá údolími, obtéká kopce a rozbíjí, na co dosáhne: čím je voda rychlejší a hlubší, tím víc. Dřevo odplave s ní.
- Ve vlně plaveš, můžeš se utopit a proud tě unáší.
- Zpětný proud stáhne vodu do moře. V jizvě pokryje zatopenou zem písek a voda zůstane v prohlubních, které ji dokážou udržet.

## Co ušetří

- Podloží a bloky, které žádný výbuch nerozbije.
- Úplně všechno, když je pravidlo *blast_breaking* vypnuté: katastrofy pak nerozbijí nic, sopka ale vyroste i tak.
- Z truhel a dalších kontejnerů, které rozbijí, vypadne jejich obsah.

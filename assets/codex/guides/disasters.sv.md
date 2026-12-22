module: rustcraft:disasters
# Naturkatastrofer

Tre katastrofer kan drabba världen: en tornado, ett vulkanutbrott och en tsunami. De slår sönder landet på riktigt, och det de lämnar blir kvar: ett ärr av uppryckta träd, ett nytt berg, en sandstrand långt inåt land. För tillfället kan bara en operatör kalla fram dem, med */disaster*.

## Kalla fram en

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: kallar fram en framför dig. En tornado bildas ungefär 140 block bort, en vulkan ungefär 120.
- *[power]*: från 1 till 5, 3 som standard. En tornados styrka är dess klass, EF1 till EF5.
- *[distance]*: hur långt fram, i block.
- *[seconds]*: startar den så många sekunder in i förloppet, för att se ett senare skede direkt.
- */disaster list*: vad som rasar, hur långt det kommit och hur långt bort det är.
- */disaster stop*: lugnar alla katastrofer direkt. Lavan svalnar, havet är tillbaka på sin nivå, och det som gått sönder förblir sönder.

Högst tre rasar samtidigt. En mätare högst upp på skärmen nämner den närmaste. En värld utan katastrofmodulen avvisar kommandot.

## Var och en i fem akter

Varje katastrof går genom ett förebud, en uppgång, en kulmen, en nedgång och ett ärr, det den lämnar efter sig. Himlen mörknar över den, marken skakar nära den, och du hör den komma på långt håll.

## Tornadon

- Förebudet: molnen sjunker och vrider sig över platsen där den ska bildas.
- Den tar mark och drar tillbaka mot platsen där du kallade fram den, och passerar bredvid dig.
- Vinden sliter loss det den når, det svagaste först: löv, växter och glas, sedan trä och jord. Vid EF4 och EF5 river den bort sten också. Den skalar av gräset från marken i sin väg.
- Det den sliter loss flyger runt tratten och faller ner längre bort, som högar av block.
- Den drar spelare och varelser mot sin kärna och kastar upp dem. Håll dig ur dess väg.

## Utbrottet

- Förebudet: marken mullrar och sprickor av magma glöder där vulkanen ska resa sig.
- En smäll öppnar kratern och kastar block, sedan sväller berget, av basalt och [[Cinder|slagg]], med en krater på toppen.
- Vid kulmen reser sig en askpelare, blixtar slår inuti den, bomber av magma regnar runt omkring, och floder av lava rinner nerför sluttningarna. Lava som når vatten blir obsidian.
- Pyroklastiska strömmar rusar nerför konen: de bränner löven, förkolnar stammarna till [[CharredLog|förkolnade stockar]], tänder det som brinner, och bränner alla de når.
- [[VolcanicAsh|Vulkanisk aska]] faller över landet runt omkring och blir liggande.
- I dess ärr stelnar lavan till basalt. Det nya berget blir kvar.

## Tsunamin

- Den behöver öppet hav: minst 6 block djupt över 32 block, inom 300 block. Den söker först framför dig, sedan runt om. Utan öppet hav avvisas den.
- Förebudet: havet drar sig tillbaka. Havsbotten ligger bar, med vrak och båtar på sanden.
- Sedan går vågen i land. Den rusar upp genom dalarna, går runt kullar och bryter det den når: ju snabbare och djupare vattnet är, desto mer bryter det. Trä flyter iväg med det.
- I vågen simmar du och kan drunkna, och strömmen bär dig.
- Återsvallet drar vattnet tillbaka till havet. I dess ärr täcker sand marken den översvämmat, och vattnet blir kvar i sänkorna som är djupa nog att hålla det.

## Vad de skonar

- Urberget och blocken som ingen explosion bryter.
- Allt, när regeln *blast_breaking* är av: katastroferna bryter då ingenting, men vulkanen växer ändå.
- Kistor och andra behållare de bryter tappar det de rymde.

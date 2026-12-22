module: rustcraft:disasters
# Natuurrampen

Drie rampen kunnen de wereld treffen: een tornado, een vulkaanuitbarsting en een tsunami. Ze breken het land echt, en wat ze achterlaten blijft: een litteken van losgerukte bomen, een nieuwe berg, een zandstrand ver landinwaarts. Voorlopig roept alleen een operator ze op, met */disaster*.

## Er een oproepen

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: roept er een op voor je uit. Een tornado vormt zich ongeveer 140 blokken verderop, een vulkaan ongeveer 120.
- *[power]*: van 1 tot 5, standaard 3. Bij een tornado is de kracht de schaal, EF1 tot EF5.
- *[distance]*: hoe ver voor je uit, in blokken.
- *[seconds]*: begint zoveel seconden verder, om meteen een later moment te zien.
- */disaster list*: wat er woedt, hoe ver het gevorderd is en hoe ver weg.
- */disaster stop*: legt elke ramp meteen stil. De lava koelt af, de zee is terug op haar peil, en wat gebroken is, blijft gebroken.

Er woeden er hoogstens drie tegelijk. Een balk bovenaan het scherm noemt de dichtstbijzijnde. Een wereld zonder de module van de rampen weigert het commando.

## Elk in vijf bedrijven

Elke ramp kent een voorteken, een opkomst, een hoogtepunt, een afname en een litteken, haar nasleep. De hemel erboven wordt donker, de grond in de buurt beeft, en je hoort haar van ver aankomen.

## De tornado

- Het voorteken: de wolken zakken en draaien boven de plek waar hij zich zal vormen.
- Hij raakt de grond en trekt terug naar waar je hem opriep, vlak langs je.
- De wind rukt los wat hij bereikt, het zwakste eerst: bladeren, planten en glas, dan hout en aarde. Bij EF4 en EF5 gaat ook steen mee. Op zijn pad schuurt hij het gras van de grond.
- Wat hij losrukt, vliegt rond de slurf en valt verderop neer, als hopen blokken.
- Hij trekt spelers en wezens naar zijn kern en gooit ze omhoog. Blijf uit zijn pad.

## De uitbarsting

- Het voorteken: de grond rommelt en scheuren van magma gloeien waar de vulkaan zal oprijzen.
- Een ontploffing opent de krater en slingert blokken weg, dan zwelt de berg op, van basalt en [[Cinder|sintel]], met een krater op de top.
- Op het hoogtepunt stijgt een aszuil op, slaat de bliksem erin, regent het magmabommen rondom, en lopen rivieren van lava de hellingen af. Lava die water bereikt, wordt obsidiaan.
- Pyroclastische stromen razen de kegel af: ze verbranden de bladeren, verkolen de stammen tot [[CharredLog|verkoolde stammen]], steken aan wat brandt, en verbranden iedereen die ze bereiken.
- [[VolcanicAsh|Vulkanische as]] valt op het land eromheen en blijft liggen.
- In het litteken stolt de lava tot basalt. De nieuwe berg blijft.

## De tsunami

- Hij heeft de open zee nodig: minstens 6 blokken diep over 32 blokken, binnen 300 blokken. Hij zoekt eerst voor je uit, dan rondom. Zonder open zee wordt hij geweigerd.
- Het voorteken: de zee trekt zich terug. De zeebodem ligt bloot, met wrakken en boten op het zand.
- Dan komt de golf aan land. Hij loopt de dalen in, gaat om heuvels heen, en breekt wat hij bereikt: hoe sneller en dieper het water, hoe meer het breekt. Hout drijft ermee weg.
- In de golf zwem je en kun je verdrinken, en de stroming voert je mee.
- De terugstroom trekt het water terug naar zee. In het litteken bedekt zand de grond die onderliep, en blijft er water staan in de kuilen die diep genoeg zijn.

## Wat ze sparen

- Bodemgesteente en de blokken die geen ontploffing breekt.
- Alles, als de regel *blast_breaking* uitstaat: de rampen breken dan niets, al groeit de vulkaan nog wel.
- Kisten en andere containers die ze breken, laten vallen wat erin zat.

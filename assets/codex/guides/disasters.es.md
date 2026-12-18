module: rustcraft:disasters
# Desastres naturales

Tres desastres pueden golpear el mundo: un tornado, una erupción volcánica y un tsunami. Rompen de verdad el terreno y dejan huella permanente: una cicatriz de árboles arrancados, una montaña nueva, una playa de arena tierra adentro. De momento solo un operador los invoca, con */disaster*.

## Invocar uno

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: invoca uno delante de ti. Un tornado se forma a unos 140 bloques y un volcán a unos 120.
- *[power]*: de 1 a 5, 3 por defecto. La potencia de un tornado es su categoría, de EF1 a EF5.
- *[distance]*: a qué distancia por delante, en bloques.
- *[seconds]*: lo inicia con esos segundos ya transcurridos, para ver enseguida una fase avanzada.
- */disaster list*: qué desastres azotan, cuánto llevan avanzado y a qué distancia están.
- */disaster stop*: calma al instante todos los desastres. La lava se enfría, el mar vuelve a su nivel y lo roto sigue roto.

Pueden azotar tres a la vez como máximo. Una barra arriba en la pantalla nombra el más cercano. Un mundo sin el módulo de desastres rechaza la orden.

## Cada uno en cinco actos

Todo desastre pasa por un presagio, un ascenso, un clímax, un declive y una cicatriz, su secuela. El cielo se oscurece sobre él, el suelo tiembla cerca y se oye llegar desde lejos.

## El tornado

- El presagio: las nubes bajan y giran sobre el punto donde va a formarse.
- Toca tierra y avanza de vuelta hacia donde lo invocaste, pasando a tu lado.
- El viento arranca lo que alcanza, primero lo más débil: hojas, plantas y cristal, luego madera y tierra. En EF4 y EF5 arranca también piedra. Arranca la hierba del suelo a su paso.
- Lo que arranca gira alrededor del embudo y vuelve a caer más allá en montones de bloques.
- Absorbe a jugadores y criaturas hacia su núcleo y los lanza hacia arriba. Mantente fuera de su trayectoria.

## La erupción

- El presagio: el suelo retumba y grietas de magma brillan donde se alzará el volcán.
- Una explosión abre la chimenea y arroja bloques; luego la montaña se hincha, hecha de basalto y [[Cinder]], con un cráter en la cima.
- En su clímax se alza una columna de ceniza, caen rayos dentro de ella, llueven bombas de magma alrededor y ríos de lava bajan por las laderas. La lava que toca el agua se convierte en obsidiana.
- Flujos piroclásticos descienden a toda velocidad por el cono: queman hojas, carbonizan los troncos en [[CharredLog|troncos carbonizados]], prenden fuego a lo que arde y queman a quien alcanzan.
- [[VolcanicAsh|Ceniza volcánica]] cae sobre las tierras cercanas y las cubre.
- En su cicatriz, la lava se endurece en basalto. La montaña nueva permanece.

## El tsunami

- Necesita mar abierto: al menos 6 bloques de profundidad en 32 bloques, a menos de 300 bloques. Busca primero delante de ti y luego alrededor. Sin mar abierto, se rechaza.
- El presagio: el mar se retira. El fondo marino queda al descubierto, con naufragios y barcas sobre la arena.
- Luego llega la ola a tierra. Remonta los valles, rodea las colinas y rompe lo que alcanza: cuanto más rápida y profunda es el agua, más rompe. La madera flota y se la lleva la corriente.
- Dentro de la ola nadas y puedes ahogarte, y la corriente te arrastra.
- La resaca devuelve el agua al mar. En su cicatriz, la arena cubre el terreno inundado y queda agua en las hondonadas lo bastante hondas para retenerla.

## Qué respetan

- El lecho de roca y los bloques que ninguna explosión rompe.
- Todo, cuando la regla *blast_breaking* está desactivada: los desastres no rompen nada entonces, aunque el volcán sigue creciendo.
- Los cofres y otros contenedores que rompen sueltan su contenido.

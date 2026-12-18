# Agricultura

Tres cultivos crecen en tierra arada: [[Rye]], [[Carrot]] y [[Potato]]. Te alimentan, alimentan a tus animales y se venden al aldeano granjero. Los arbustos de bayas y los brotes crecen en suelo normal.

## Conseguir semillas

Rompe hierba alta. Es la única fuente silvestre de centeno, zanahorias y patatas; los campos y graneros de las aldeas también guardan centeno (mira [[guide:structures|estructuras]]).

{{table farming.grass | Botín de hierba alta | Probabilidad}}

## Arar y plantar

1. Usa una azada en [[Dirt]], [[Grass]], [[Podzol]] o [[Peat]] sin nada encima. Se convierte en tierra arada y la azada se desgasta en 1. Vale cualquier azada: de madera, piedra, bronce, hierro, oro o diamante.
2. Usa centeno, una zanahoria o una patata sobre la tierra arada para plantarlos. Las zanahorias y patatas se plantan en vez de comerse cuando apuntas a tierra arada.

{{recipe WoodenHoe}}

Romper tierra arada devuelve tierra.

## Crecimiento

Los cultivos solo crecen cerca de un jugador: en 4 chunks, o en tu distancia de renderizado si es menor. Cada etapa tiene una probabilidad de avanzar en cada tick aleatorio de su bloque, que llega aproximadamente cada 51 segundos. Los tiempos siguientes son medias calculadas a partir de esas probabilidades; un cultivo concreto puede ir mucho más rápido o más lento.

{{table farming.crops | Cultivo | Etapas | Tiempo medio | Regado | Cosecha madura | {minutes} min}}

{{table farming.stage | Una etapa tarda unos {minutes} minutos, la mitad si está regada. Romper un cultivo antes de madurar devuelve 1 semilla, así que no se pierde nada.}}

### Riego

Un cultivo regado crece **el doble de rápido**. Un cultivo está regado cuando:

- le cae lluvia encima (ve el cielo mientras llueve o nieva), o
- hay agua a menos de **4 bloques** de su suelo en ambas direcciones sobre el terreno, a la altura del suelo o un bloque más arriba.

Ambas cosas juntas no lo aceleran más. Una acequia por el centro de un campo de 9 bloques de ancho lo riega entero. Mira [[guide:weather|clima]] para ver con qué frecuencia llueve.

### Compost

{{recipe Compost}}

Usa [[Compost]] sobre una planta. Un compost:

- hace avanzar un cultivo una etapa,
- madura un arbusto de bayas,
- o hace crecer un brote en su árbol al instante, la mitad de las veces.

La [[Fiber]] sale de la hierba alta y de los juncos.

## Qué hacer con la cosecha

- Tres de centeno hacen [[RyeBread]].
- Asa las patatas en [[BakedPotato|patatas asadas]] en un [[page:smelting|horno]].
- Da centeno a vacas, ovejas, cabras y gallinas; zanahorias a cerdos, conejos y caballos; patatas a cerdos. Mira [[guide:animals|animales]].
- Véndelos a un granjero: 12 de centeno, 10 zanahorias o 10 patatas por una moneda. Mira [[guide:trading|comercio]].

{{recipe RyeBread}}

## Arbustos de bayas

Los [[BerryBush|arbustos de bayas]] silvestres crecen en bosques no cálidos y en la tundra. Rompe uno para llevártelo y plántalo en cualquier tierra (tierra, hierba, podsol, micelio, tierra árida, turba) o en tierra arada. Madura solo en unos 4,3 minutos de media (o al instante con compost). Usa un arbusto maduro para recoger 2 [[Berries]]; luego vuelve a empezar. Romper un arbusto da el arbusto, no sus bayas.

## Brotes y árboles

- Romper hojas da su brote 1 de cada 12 veces.
- Las [[OakLeaves]] también dan un [[AppleSapling]] 1 de cada 60 veces.
- Las [[AppleLeaves]] dan una [[Apple]] 1 de cada 4 veces al romperse. De vez en cuando también cae sola una manzana de hojas de manzano con aire debajo.

Planta un brote en cualquier tierra (tierra, hierba, podsol, micelio, tierra árida, turba) o en tierra arada. Si tiene sitio, crece en un árbol en unos 5 minutos de media, o al instante la mitad de las veces con compost.

| Brote | Crece en |
|---|---|
| [[OakSapling]] | Un roble, tronco de 3 a 5 bloques |
| [[SpruceSapling]] | Una conífera, tronco de 6 a 9 bloques |
| [[WillowSapling]] | Un sauce cuyas hojas cuelgan hacia el suelo |
| [[AcaciaSapling]] | La forma del roble, en acacia |
| [[BirchSapling]] | Un abedul esbelto, tronco de 6 a 8 bloques |
| [[DarkOakSapling]] | Un roble oscuro ancho con tronco de 2 × 2 troncos; uno más pequeño de un solo tronco si no hay sitio al lado |
| [[MapleSapling]] | Un arce con copa ancha y redonda |
| [[LarchSapling]] | Un alerce alto y estrecho, tronco de 9 a 13 bloques |
| [[AppleSapling]] | La forma del roble, troncos de roble con hojas de manzano |
| [[JungleSapling]] | Un árbol de jungla |

## Juncos

Los [[Reed|juncos]] crecen silvestres en la arena junto al mar. No vuelven a crecer ni se extienden; rómpelos para conseguir [[Fiber]]. No hay caña de azúcar.

## Cisterna de lluvia

{{recipe RainCistern}}

Una [[RainCistern]] bajo cielo abierto se llena con la lluvia. Usa un [[Bucket]] en una llena para sacar un [[WaterBucket]], y un cubo de agua en una vacía para llenarla. Te permite llevar agua a un campo lejos de cualquier lago.

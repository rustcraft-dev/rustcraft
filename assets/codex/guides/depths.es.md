# Las profundidades

El subsuelo se divide en tres niveles, cada uno más duro que el anterior. Cuanto más bajas, más fuertes y numerosos son los hostiles, y mejor es lo que sueltan. La primera vez que llegas a un nivel, su nombre aparece en pantalla y consigues un [[page:achievements|logro]].

## Dos tipos de mundo

Un **mundo nuevo** es profundo: su piedra da paso a la roca sombría bajo y 0 y baja hasta el lecho de roca en y -64. Un mundo guardado antes de que llegara el subsuelo profundo sigue siendo **poco profundo**, tal como se generó: lecho de roca en y 0. Los niveles, la lava y los minerales se sitúan a alturas distintas en cada uno.

| | Mundo nuevo | Mundo antiguo |
|---|---|---|
| Lecho de roca | y -64, irregular hasta -60 | y 0 |
| Cuevas más bajas | y -59 | y 6 |
| Lagos de lava | cada cueva en y -54 o más abajo | cada cueva en y 10 o más abajo |
| [[Gloomrock]] | bajo y 0, mezclada con piedra entre -2 y 0 | ninguna |
| Biomas de cueva | y 46 a -56 | ninguno |

Las cuevas se excavan en pisos separados unos 48 bloques. Por debajo de y 48 se abren en cámaras, y en un mundo nuevo se ensanchan en grandes cavernas bajo y 0. El lecho de roca no se puede romper. Si caes por debajo de y -114 sales del mundo y mueres.

## Los tres niveles

Un lugar solo cuenta como subterráneo si tiene terreno real encima: el agua, las hojas y las plantas no tapan el cielo, así que el fondo de un lago no pertenece a ningún nivel.

| Nivel | Mundo nuevo | Mundo antiguo | Fuerza hostil |
|---|---|---|---:|
| Las Cuevas | bajo y 50 | bajo y 50 | 100 % |
| Las Profundidades | bajo y 0 | bajo y 20 | 150 % |
| El Horno | bajo y -40 | bajo y 12 | 200 % |

### Qué cambia la fuerza

Un hostil conserva la fuerza del nivel en el que apareció. La fuerza multiplica, redondeando hacia arriba:

- su salud, el daño de sus golpes y la experiencia que da;
- cuántos hostiles puede haber a tu alrededor a la vez: 10, luego 15 y luego 20 en un radio de 64 bloques;
- con qué frecuencia aparecen: un intento de aparición cada 2 segundos en las Cuevas, uno más un 50 % de probabilidad de un segundo en las Profundidades, dos en el Horno;
- cuántas veces se sortea su botín al matarlo: una vez en las Cuevas, una más un 50 % de probabilidad de dos en las Profundidades, dos en el Horno;
- cuántos guardianes puede albergar una [[guide:structures|mazmorra]].

Además, una baja en lo hondo puede soltar una bonificación:

| Nivel | Botín extra |
|---|---|
| Las Cuevas | ninguno |
| Las Profundidades | [[IronIngot]], 1 de cada 8 |
| El Horno | [[GoldIngot]], 1 de cada 6, y [[Diamond]], 1 de cada 20 |

### Los hostiles de las cuevas, nivel por nivel

Salud, daño de un golpe en dificultad Normal y experiencia:

{{table depths.hostiles | Hostil | Las Cuevas | Las Profundidades | El Horno | {health} PV · {damage} daño · {xp} EXP}}

Bajo techo y por debajo de y 50, los hostiles habituales son [[mob:Gnawer|Roedores]] (en manadas de 2 a 4) y [[mob:Roller|Rodadores]]. Desde las Profundidades hacia abajo, 1 aparición de cada 3 es en su lugar una [[mob:Cinderling]], que lanza brasas que te prenden fuego.

## Biomas de cueva

En un mundo nuevo, las cuevas bajo y 46 pertenecen a uno de cinco biomas, o a ninguno: dos están sobre y 0 y tres por debajo. Encuentra el más cercano con /locate y su nombre: limestone_halls, glowworm_grottoes, lush_caves, crystal_caves o basalt_galleries (mira [[guide:commands|órdenes]]). Las cuevas entre ellos tienen sus propias agujas de roca.

### Salas de caliza

De y 0 a 46: salas de caliza pálida dispuesta en estratos, con agujas colgadas de los techos y alzadas en los suelos, pilares donde dos se unieron y pozas de agua clara.

### Grutas de luciérnagas

De y 0 a 46: grutas de pizarra de cuyos techos cuelgan los hilos azules de las luciérnagas, sobre pozas tranquilas.

### Cuevas frondosas

Cuevas húmedas alfombradas de [[Moss]] en suelos y techos, con pozas de agua en el suelo, setas gigantes luminosas, arbustos en flor y [[CaveVine|enredaderas de cueva]] de hasta 6 bloques colgando de los techos, algunas con un farol que ilumina la cueva. Aquí pastan pacíficos [[mob:Mossback|Lomos de musgo]]; aparecen con la cueva y sueltan musgo y a veces cuero. El musgo alarga las pociones en el [[page:alchemy|alambique]], y la enredadera de cueva prepara veneno arrojadizo.

### Cuevas de cristal

Cavernas con muros de [[Geodestone]], atravesadas por vetas de [[Glowcrystal]] resplandeciente, con haces de cristal altos como árboles y [[CrystalCluster|racimos de cristal]] en suelo y techo. El cristal de una caverna es violeta, azul o rosa. Los cristales y racimos se rompen con cualquier cosa y dan [[CrystalShard|esquirlas de cristal]]. Los [[mob:Shardling|Esquirlines]] custodian estas cuevas: algunos ya están allí al hallar la cueva y aparecen más en la oscuridad sobre piedra de geoda. El brillo de los cristales impide que aparezcan hostiles cerca de ellos.

### Galerías de basalto

Solo bajo y -18, cerca de la lava: galerías de [[Basalt]] en peldaños y pilares, partidas por vetas de [[Magma]] ardiente, con pozas de lava en el suelo. Los [[mob:Slagcrawler|Repta-escorias]] aparecen en la oscuridad sobre basalto y magma; su mordisco quema. Estar de pie sobre magma te quema salvo que vayas agachado. El magma es el ingrediente de la poción de resistencia al fuego.

## Peligros

- **La lava** hace 4 de daño al instante y 4 más cada medio segundo que sigues en ella, te frena casi en seco y te deja ardiendo 15 s tras salir. El agua apaga las llamas, pero no mientras sigas en la lava.
- **El fuego** te prende durante 4 s, 1 de daño por segundo. Las brasas de Pavesa y los mordiscos de Repta-escoria también queman.
- **El agua**: tienes 15 s de aire, luego pierdes 2 de salud por segundo.
- **Las caídas** hacen 1 de daño por bloque más allá de 3, y la armadura no las amortigua.

## Cómo prepararte

- **Luz.** Cualquier fuente de luz a menos de 8 bloques, en cada eje, impide que aparezcan hostiles: coloca una [[Torch]] o un [[Lantern]] a medida que avanzas para dejar terreno seguro atrás.
- **Armadura.** Cada punto de armadura reduce un 4 % los golpes de criaturas, flechas, fuego y lava. Un conjunto completo de hierro reduce un 60 %. Mira [[page:armour|armaduras]] y [[guide:combat|combate]].
- **Resistencia al fuego.** La [[FireResistancePotion]] (base neutra y magma) detiene todo daño por fuego, lava y magma durante 3 minutos: bébela antes del Horno.
- **Respiración acuática.** La [[WaterBreathingPotion]] (base neutra y [[Kelp]]) mantiene tu aire lleno durante 3 minutos.
- **Visión nocturna.** La [[NightVisionPotion]] (base neutra y [[RawGlowfin]]) ilumina el mundo durante 3 minutos.
- **Agua.** Un [[WaterBucket]] apaga las llamas. Una fuente de lava tocada por agua se convierte en obsidiana, y la lava corriente en adoquín. El agua también mata a las Pavesas.
- **Un pico capaz de abrirte paso de vuelta.** El oro y los diamantes requieren un pico de hierro; mira [[guide:ores|minerales]].
- **Un punto de reaparición.** Usa un petate antes de bajar: volverás ahí si mueres. Mira [[guide:health|salud]].

Allá abajo, al nivel de la lava, espera la Madre de las Brasas en su guarida. Una [[DepthsCompass]] señala hacia ella. Mira [[guide:ember-mother|la Madre de las Brasas]].

# Estructuras

El mundo alberga aldeas en la superficie, tres tipos de mazmorras desde la superficie hasta la lava, tres grandes estructuras raras, naufragios en el fondo marino con tesoros enterrados cerca y la guarida de la Madre de las Brasas. Sus cofres se llenan al generar el mundo.

## Cómo funciona el botín

Cada cofre y barril tiene 27 casillas. Cada fila de su tabla se sortea por separado: primero la probabilidad, luego una cantidad entre los dos números. Un cofre puede contener muchas filas o ninguna. Lo que guarda un contenedor queda fijado por la semilla del mundo y su posición.

## Aldeas

Hay como máximo una aldea en cada área de 512 × 512 bloques, con una probabilidad de 4 entre 5. Una aldea necesita terreno seco y bastante llano bajo la altura 76, bien dentro de un bioma con estilo de aldea, lejos de árboles gigantes de jungla. Se extiende como máximo 64 bloques desde su centro.

### Estilos

{{table structures.styles | Estilo | Biomas | Hecha de | Llanura | Muros de tablones de roble, postes de tronco de roble, techos de paja; calles de grava | Sabana | Muros de tapial, postes y suelos de acacia, techos de paja; calles de grava | Desierto | Muros de tapial, suelos de piedra labrada, postes y techos de ladrillo; calles de arena | Nevado | Tablones y troncos de abeto, techos de abeto; calles de grava}}

Las junglas, montañas, picos de hielo, mares y ríos no tienen aldeas.

### Edificios

Un pozo se alza en una plaza en el centro. Las calles parten de 2 a 4 de sus lados, ramificándose hasta 5 veces, con un farol cada 9 bloques. Hasta 14 edificios las bordean:

| Edificio | Frecuencia | Máximo por aldea |
|---|---:|---:|
| Casa pequeña | 40 | sin límite |
| Campo (tierra arada con centeno) | 15 | 4 |
| Casa grande | 14 | sin límite |
| Granero | 10 | 2 |
| Corral | 9 | 2 |
| Forja | 7 | 1 |

“Frecuencia” es el peso con el que se sortea cada edificio, sobre 95.

### Corrales

Cada corral alberga de 2 a 4 animales, elegidos entre los del estilo de la aldea:

- Llanura: [[mob:Sheep]], [[mob:Pig]], [[mob:Chicken]], [[mob:Cow]]
- Sabana: [[mob:Cow]], [[mob:Goat]], [[mob:Chicken]]
- Desierto: [[mob:Goat]], [[mob:Chicken]]
- Nevado: [[mob:Sheep]], [[mob:Rabbit]]

### Aldeanos

Cada casa, pequeña o grande, tiene un aldeano. Sus oficios siguen el orden en que se construyeron las casas: [[mob:Farmer]], [[mob:Smith]], [[mob:Cartographer]], [[mob:Fisher]], [[mob:Shepherd]], [[mob:Librarian]], [[mob:Healer]], [[mob:Mason]], y vuelta a empezar, cada casa con la estación de trabajo de su aldeano. Junto al pozo hay un tablón de encargos. Deambulan cerca de su casa de día y entran de noche. Nada puede herirlos y los hostiles los ignoran. El cartógrafo vende indicaciones hacia la mazmorra más cercana. Mira [[guide:trading|comercio]].

### Botín de aldea: forja

{{table structures.forge | Objeto | Probabilidad | Cantidad}}

### Botín de aldea: granero

{{table structures.granary | Objeto | Probabilidad | Cantidad}}

### Botín de aldea: casas y otros edificios

{{table structures.house | Objeto | Probabilidad | Cantidad}}

## Mazmorras

Cada área de 256 × 256 bloques puede albergar una mazmorra de cada tipo. Su botín mejora cuanto más hondas están. Los mundos guardados antes de que existieran las mazmorras no tienen ninguna.

| Mazmorra | Probabilidad por área | Dónde | Contenedores | Guardias |
|---|---:|---|---|---|
| Ruina | 50 % | En terreno llano y seco, bajo las montañas, lejos de aldeas | 3 cofres, 3 barriles | 4 [[mob:Bramble]], 3 [[mob:Gnawer]] |
| Cripta | 75 % | Junto a una pared de cueva, y 4 a 50 (y 20 a 50 en un mundo antiguo) | 2 cofres, 1 barril | 6 [[mob:Gnawer]] |
| Santuario | 60 % | Junto a una cueva cerca de la lava, y -55 a -47 (y 9 a 17 en un mundo antiguo) | 3 cofres | 4 [[mob:Roller]], 2 [[mob:Cinderling]] |

- **Ruina**: una sala sin techo con muros derruidos. Una [[Ladder]] baja a un sótano.
- **Cripta**: una nave entre dos hileras de tumbas, con una cámara detrás.
- **Santuario**: una sala de pilares de [[Obsidian]] entre dos canales de lava, con un altar al fondo. También contiene un [[GoldBlock]] y dos [[BronzeBlock]]. Está en el [[guide:depths|nivel del Horno]], así que sus guardias son el doble de fuertes.

El área que contiene la guarida de la Madre de las Brasas no tiene cripta ni santuario.

### Guardias

Cada guardia tiene su propio punto en el plano de la mazmorra. Una mazmorra despierta mientras haya un jugador a menos de 36 bloques. Cada 2 segundos tiene entonces 1 probabilidad entre 4 de enviar un guardia a uno de sus puntos, más en los niveles profundos (multiplicado por la fuerza del nivel).

- Los guardias no necesitan oscuridad, a diferencia de otros hostiles.
- Un guardia nunca aparece a menos de 8 bloques de un jugador ni donde un jugador pueda ver el punto.
- Una mazmorra alberga como máximo 5 hostiles a la vez (menos si tiene menos puntos), multiplicado por la fuerza del nivel.
- En Pacífico no aparece nada.

**Para detener a los guardias**, pon una [[Torch]], un [[Lantern]] o una [[Campfire]] encendida a menos de 3 bloques de cada punto, o rellena el punto con cualquier bloque.

### Guardianes

Además de sus guardias, cada mazmorra guarda su propio guardián en su sala principal: un combate intermedio entre los hostiles comunes y la Madre de las Brasas. Aparece cuando un jugador se acerca a menos de 36 bloques, y su salud se muestra en una barra arriba en la pantalla mientras combate.

| Mazmorra | Guardián | Salud | Su poder | Deja |
|---|---|---:|---|---|
| Ruina | [[mob:Thornwarden]] | 90 | Sus espinas ralentizan mucho y envenenan a quien esté en 6 bloques, cada 7 segundos | [[Thornblade]] |
| Cripta | [[mob:HollowKing]] | 70 | Sale de las sombras detrás de un jugador al que no alcanza, cada 6 segundos; su toque debilita | [[GravediggerMattock]] |
| Santuario | [[mob:ObsidianSentinel]] | 120 | El suelo entra en erupción a su alrededor, lanzando y quemando a quien esté en 5 bloques, cada 8 segundos; lanza brasas desde lejos | [[EmberCharm]] |

- Un guardián nunca se aleja más de 20 bloques de donde apareció: si corres más allá, vuelve atrás y se cura.
- Vencido, suelta su objeto, que no se encuentra en ningún otro sitio, y nunca vuelve a esa mazmorra, ni siquiera tras recargar. Cada mazmorra tiene su propio guardián.
- Dejado solo, lejos de cualquier jugador, desaparece y vuelve entero.
- En Pacífico no aparece nada.

### Botín de ruina

{{table structures.ruin | Objeto | Probabilidad | Cantidad}}

### Botín de cripta

{{table structures.crypt | Objeto | Probabilidad | Cantidad}}

### Botín de santuario

{{table structures.sanctuary | Objeto | Probabilidad | Cantidad}}

## Grandes estructuras

Más raras y mucho más grandes que las mazmorras, las grandes estructuras merecen una expedición: cerca de una de cada 30 a 50 áreas de 256 × 256 bloques alberga una de cada tipo, allí donde encaja su terreno. Un área que tiene una no tiene ninguna otra mazmorra. Cada una cuenta con guardias, su propio guardián, cofres y una cámara acorazada amurallada con [[Wardstone]], que nada rompe, tras una [[VaultDoor]] que ninguna mano abre: solo la señal de su acertijo lo hace. Una palanca dentro de cada cámara abre su puerta desde el interior. Un mundo guardado antes de ellas solo las tiene en las áreas aún no generadas.

| Estructura | Dónde | Guardias | Guardián |
|---|---|---|---|
| Templo enterrado | En el desierto, medio bajo la arena | [[mob:Dunelurker]] | [[mob:Dunecaller]] |
| Fortaleza caída | En las montañas, tres pisos de alto | [[mob:Gnawer]], [[mob:Roller]], [[mob:Bramble]] | [[mob:IronCastellan]] |
| Ciudad sumergida | En el fondo marino, al menos a 15 bloques de hondo | [[mob:Drowner]] | [[mob:Tidecaller]] |

- **Templo enterrado**: cuatro obeliscos coronados de oro se alzan en una terraza; una escalera baja por un pozo a un pasillo de trampas. Sus placas de presión activan los eyectores de las paredes, que disparan flechas a tus piernas (camina por el centro), y lo cruza un foso con cactus en el fondo. Luego la gran sala, y en su muro trasero la puerta de la cámara entre cuatro palancas, cada una sobre un eyector y bajo un glifo. Solo una palanca abre la puerta: el templo honra al sol, como sus obeliscos y el mosaico de su sala. Las demás disparan flechas.
- **Fortaleza caída**: una muralla en ruinas con cuatro torres y una casa de guardia alrededor de un patio, y una torre del homenaje: la sala de guardia, los barracones encima y la sala del guardián arriba, con una escalera de mano en su esquina. La cámara sobresale por detrás de esa sala. Su puerta se abre mientras algo pesa sobre la placa del nicho de al lado, demasiado bajo para entrar andando: lanza un objeto dentro.
- **Ciudad sumergida**: casas inundadas alrededor de una plaza, una avenida de columnas rotas y una cúpula de vidrio que retiene su aire. Su entrada es un pasaje inundado bajo su podio, por delante, que emerge en una poza en el centro de su suelo. En la cúpula, la puerta de la cámara se alza entre cuatro palancas bajo cuatro colores; la correcta es el color de la estrella de la plaza. Las demás sueltan agua.

| Guardián | Salud | Su poder | Deja |
|---|---:|---|---|
| [[mob:Dunecaller]] | 100 | Mientras combate, un [[mob:Dunelurker]] surge del suelo a su lado cada 10 segundos si hay menos de 3 cerca; sus golpes ralentizan | [[Sunreaver]] |
| [[mob:IronCastellan]] | 140 | Su escudo para los golpes de frente; cada 5 segundos embiste y debilita mucho a quien esté en 3,5 bloques | [[CastellanSignet]] |
| [[mob:Tidecaller]] | 110 | Cada 7 segundos su resaca arrastra hacia él a quien ve en 12 bloques y lo ralentiza | [[TidePearl]] |

### Botín de templo enterrado

{{table structures.temple | Objeto | Probabilidad | Cantidad}}

### Botín de fortaleza caída

{{table structures.fortress | Objeto | Probabilidad | Cantidad}}

### Botín de ciudad sumergida

{{table structures.sunken_city | Objeto | Probabilidad | Cantidad}}

### Botín de cámara acorazada

Los cofres de las cámaras acorazadas, los más ricos del mundo: pergaminos de encantamientos raros, diamantes y a veces una [[MotherEmber]].

{{table structures.vault | Objeto | Probabilidad | Cantidad}}

## Naufragios y tesoros enterrados

Cada área de 320 × 320 bloques tiene un 70 % de probabilidad de un naufragio, en un fondo marino de 9 a 40 bloques de hondo. Su cofre, bajo la cubierta de popa, siempre contiene un [[TreasureMap]] además de su botín.

El mapa lleva a un cofre enterrado 2 bloques bajo tierra, a entre 24 y 72 bloques del naufragio, en una orilla o aguas someras si hay alguna cerca. Mientras llevas el mapa, el lugar aparece marcado con una cruz roja llamada “X” en tus mapas. Cava allí para hallar el cofre.

### Cofre de naufragio

{{table structures.shipwreck | Objeto | Probabilidad | Cantidad}}

### Tesoro enterrado

{{table structures.treasure | Objeto | Probabilidad | Cantidad}}

## Las maravillas del mar

Los mares de los mundos nuevos también esconden pueblos hundidos, cementerios de barcos, agujeros azules, barreras de coral y mares de los sargazos, a unos pocos kilómetros unos de otros como mucho. Los pueblos hundidos y los cementerios tienen cofres. Mira [[guide:seas|mares e islas]].

## La guarida de la Madre de las Brasas

Cada mundo con mazmorras tiene una guarida, una gran caverna al nivel de la lava alrededor de un lago de lava, donde duerme la jefa del juego. Una [[DepthsCompass]] apunta hacia ella. Mira [[guide:ember-mother|la Madre de las Brasas]].

## Encontrar estructuras

Escribe /locate seguido de un nombre para obtener la más cercana (mira [[guide:commands|órdenes]]):

| Estructura | Orden |
|---|---|
| Aldea | /locate village |
| Ruina | /locate ruin |
| Cripta | /locate crypt |
| Santuario | /locate sanctuary |
| Templo enterrado | /locate temple |
| Fortaleza caída | /locate fortress |
| Ciudad sumergida | /locate sunken_city |
| Naufragio | /locate shipwreck |
| Pueblo hundido | /locate drowned_town |
| Cementerio de barcos | /locate ship_graveyard |

Sin órdenes, explora: una aldea se añade a tus marcadores cuando te acercas a 48 bloques, una mazmorra a 8 bloques y la guarida a 40. El cartógrafo también vende indicaciones a la mazmorra más cercana, e informa de la gran estructura más cercana si conoce una a menos de 2048 bloques. /locate busca una gran estructura hasta a 4096 bloques.

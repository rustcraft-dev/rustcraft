module: space
# Estaciones orbitales

Una estación es una base que gira alrededor de la Tierra. Constrúyela en el espacio abierto, muy por encima del suelo, con cualquier bloque del juego; fúndala con un [[OrbitalCore|núcleo orbital]] y desde entonces viajará por su órbita, con todo su interior, mientras vives a bordo. Mira [[guide:living-in-space|Vivir en el espacio]] para el aire y el traje.

## Fundar una estación

1. Fabrica un [[OrbitalCore|núcleo orbital]] en tierra: hierro, vidrio y cobre.
2. Sube al espacio abierto, pasada la Voûte y antes del anillo de asteroides, y construye allí. Todo lo que quieras incluir en la estación debe tocar el núcleo, cara con cara, a través de otros bloques: paredes, suelos, cofres, máquinas.
3. Haz clic derecho en el núcleo. La pantalla **Fundar una estación** pide un nombre y una órbita, e indica para cada órbita cuánto dura una vuelta, qué velocidad lleva la estación y qué parte de cada vuelta pasa a la sombra de la Tierra.
4. Pulsa **Fundar**. Cada bloque unido al núcleo pasa a la estación, junto con lo que guarden cofres, hornos y baterías. Tú, los demás jugadores alrededor y las naves contiguas vais con ella, a la velocidad que llevabais: nada parece moverse, pero ya estás a bordo.

Una estación admite hasta 50 000 bloques, a menos de 256 bloques de su núcleo en cada dirección. Si no se puede fundar ahí, la pantalla dice por qué: demasiado cerca del suelo, demasiado cerca del anillo o de un planeta, fuera del espacio abierto o demasiado grande.

## Las tres órbitas

- **Baja**: un círculo alrededor de la Tierra que pasa por donde la fundaste, cerca del plano del ecuador. Cuanto más baja es la estación, más corta es su vuelta.
- **Polar**: un círculo por el mismo punto que pasa sobre ambos polos: ve pasar toda la Tierra debajo.
- **Fija**: la estación gira con la Tierra y permanece sobre el mismo punto del suelo, a cualquier altura. Sobre una Tierra que no gira, permanece quieta.

La fracción de sombra importa para los [[SolarPanel|paneles solares]]: una estación a la sombra de la Tierra no saca nada de ellos. Las baterías la sostienen hasta volver al sol.

## Vivir a bordo

Dentro de una estación, todo funciona como en el mundo normal: cofres, hornos, cultivos, electricidad, señal y el modo Arquitecto funcionan como en tierra. Nada pesa y no hay aire, igual que en todo el espacio abierto: sella salas y llénalas, lleva traje fuera y vuela con un jetpack. La Tierra y el sol pasan mientras la estación viaja: en la mayoría de las órbitas la Tierra oculta el sol parte de cada vuelta.

Romper el núcleo no deshace la estación: sigue en su órbita.

## Peso a bordo: el generador de gravedad

Un [[GravityGenerator|generador de gravedad]] da a una sala cerrada el peso del suelo. Fabrícalo con hierro, cobre y una [[Battery|batería]], colócalo en una pared de la sala, con la cara hacia dentro, y aliméntalo con energía.

- Su peso tira siempre hacia abajo, vaya hacia donde vaya la estación: construye suelos, no paredes para estar de pie.
- Gasta 2 kW por cada 1 000 casillas de su sala. Si le llega menos, la sala pesa menos, en proporción; sin energía, nada.
- La sala tiene que estar cerrada: abre una puerta o rompe una pared, y la sala no pesa nada hasta que vuelva a cerrarse. En una estación, una sala puede tener hasta 32 768 casillas, ocho veces más que en el suelo o en el espacio abierto: una nave, un hangar.
- Un [[GravityCrystal|cristal de gravedad]] cercano sigue mandando sobre él. Jugadores, animales y objetos tirados lo notan todos; el HUD muestra cuánto pesas donde pesas menos que en el suelo.

## Hangares

Un hangar deja entrar y salir naves sin perder su aire.

- **Los paneles de hangar** ([[HangarPanel|panel de hangar]]) forman su puerta. Los paneles unidos cara a cara son una sola puerta, sea cual sea su tamaño, hasta 1 024 paneles. Una señal en cualquiera de ellos, una palanca, un botón o un cable, los recoge todos a la vez: un panel recogido es un marco fino que atraviesan jugadores, naves y aire. Cuando la señal se apaga, la puerta vuelve, pero nunca sobre un jugador ni una nave: espera a que el paso esté libre.
- **Las cortinas de aire** ([[HangarCurtain|cortina de aire]]) retienen el aire. Conéctalas a una red eléctrica como cualquier máquina: alimentado, cada bloque es una tenue lámina de luz que mantiene el aire de la sala dentro, mientras jugadores, naves y objetos la atraviesan. Sin energía, o apagada por la señal, una cortina no es más que una abertura. Cada bloque gasta 100 W.

Pon una pared de cortinas justo por dentro de la puerta: abre los paneles y el hangar conserva su aire mientras una nave cruza la cortina. Ciérralos de nuevo antes de que falle la energía.

## El Hilo

Una estación fija se mantiene sobre el mismo lugar del suelo, todo el día: un cable puede unirlos, el Hilo, visible desde el suelo, desde el espacio y desde la estación.

- Coloca un [[OrbitalAnchor|ancla orbital]] dentro de una estación fija, y un [[GroundAnchor|ancla de suelo]] en el suelo justo debajo, a menos de 32 bloques en horizontal del lugar sobre el que se mantiene. Cualquiera de las dos puede ir primero: la segunda que colocas tiende el cable, una línea de luz del suelo a la estación.
- El ancla de suelo necesita el cielo abierto: ningún bloque encima hasta lo alto del mundo, porque el cable sube recto por el aire. Solo se sujeta en el suelo de la Tierra, ni en el cielo ni en otro mundo.
- Una estación sujeta un solo hilo, y un ancla de suelo una sola estación. Una estación que gira alrededor de la Tierra no sujeta ninguno: su cable barrería el suelo.
- Colocada donde no se mantiene ninguna estación fija, un ancla de suelo dice dónde está la más cercana. Rompe cualquiera de las dos anclas y el hilo desaparece hasta que se vuelva a tender.
- El ancla orbital cuesta todo el cable: un núcleo orbital, bloques de diamante y bloques de hierro.

Una vez tendido el cable, transporta:

- Haz clic derecho en cualquiera de las anclas y una cabina sube por el Hilo hasta la estación, o baja por él hasta el suelo, en medio minuto, a través del cielo y del espacio sin pantalla de carga. Los jugadores que están sobre el ancla o justo al lado viajan con ella, hasta cinco por cabina.
- Nadie sale a medio camino: la cabina te sujeta y te da aire. Frena donde el cielo deja paso al espacio y al llegar, y todos quedan de pie junto al ancla del otro extremo, o sobre ella si nada a su lado los sostiene, sin daño.
- Un [[ThreadDock|muelle del Hilo]] colocado contra un ancla (agáchate para poner un bloque contra ella) es un cofre de dos partes. Lo que guardan sus dos filas de arriba viaja por el Hilo, hasta 64 objetos por segundo, a la última fila de los muelles colocados contra el ancla del otro extremo, donde se queda: nada de esa fila se devuelve. Mientras el muelle del otro extremo está lleno, o no hay ninguno, la carga espera.

## Volver

Sal de la estación volando lejos de sus bloques, con un jetpack o una nave: vuelves al espacio abierto, moviéndote aún con la estación. Desde ahí baja a la Tierra como en cualquier viaje espacial. Para regresar a la estación, vuela hacia ella igual que hacia una nave: en cuanto te acerques, vuelves a estar a bordo.

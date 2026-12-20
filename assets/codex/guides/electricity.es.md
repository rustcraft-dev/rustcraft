module: rustcraft:electricity
# Electricidad

La electricidad lleva energía desde las máquinas que la producen hasta las máquinas que la usan. Quema combustible en un [[CombustionGenerator|generador de combustión]], o tómala del sol, el viento, el agua y las tormentas; tiende [[PowerCable|cables eléctricos]] hasta tus máquinas; guarda lo que sobra en [[Battery|baterías]]. Con ella, los [[InductionFurnace|hornos de inducción]] funden sin combustible propio, un [[Drill|taladro]] cava un pozo hasta el fondo del mundo y una [[TeslaCoil|bobina de Tesla]] protege tu base por la noche.

La potencia se cuenta en vatios (W): lo que una máquina produce o consume cada segundo. La energía se cuenta en julios (J): lo que guarda una batería. Los valores grandes llevan prefijo: 1 kW son 1000 W, 1 kJ son 1000 J. Una máquina de 1 kW que funciona durante un segundo consume 1 kJ.

La mayoría de las máquinas se hacen con una [[CopperCoil|bobina de cobre]], ocho cables de cobre alrededor de un lingote de hierro.

{{recipe CopperCoil}}

## Redes

- Los bloques eléctricos que se tocan por una cara quedan conectados: cable con cable, cable con máquina, máquina con máquina. No hay dirección en la que equivocarse.
- Todos los bloques conectados juntos forman una red. En cada instante, la red reparte lo que producen sus productores entre sus consumidores.
- El sol, el viento y el agua dan primero, gratis. Los generadores solo queman para el resto y para cargar las baterías.
- Lo que no usan los consumidores carga las baterías. Cuando los productores no llegan, las baterías cubren la diferencia.
- Cuando ni siquiera las baterías llegan, cada consumidor recibe la misma proporción de lo que pide y trabaja así de más despacio: la red está *sin suministro*.
- La energía gratuita que ningún consumidor usa y ninguna batería toma se pierde: una turbina gira igualmente.
- Un cable brilla mientras su red mueve energía.
- Una red puede ser enorme, pero no infinita: pasados los 32 768 bloques, no circula nada en ella.
- Nada explota, arde ni se rompe por un error de cableado.

{{recipe PowerCable}}

## Productores

### Generador de combustión

[[CombustionGenerator]] (1,5 kW): quema cualquier combustible de horno. Ábrelo (botón derecho) y pon el combustible en su casilla, o deja que un [[Funnel|embudo]] al lado lo alimente; un embudo encima no le entrega nada. Un combustible da 20 J por cada tick que ardería en un horno: un [[Coal|carbón]] contiene 32 kJ, unos 21 segundos a plena potencia. El generador solo quema para la energía que usa su red, así que un carbón funde tantos objetos en un horno de inducción como en un horno normal (8), solo que más rápido. Brilla y echa humo mientras arde.

{{recipe CombustionGenerator}}

### Panel solar

[[SolarPanel]] (150 W): produce energía con la luz del día: toda su potencia al mediodía, menos por la mañana y por la tarde, nada de noche. La lluvia la reduce a la mitad, una tormenta a una cuarta parte. Necesita cielo abierto: ningún bloque encima, ni siquiera vidrio. Comprueba su cielo cada 5 segundos. Seis paneles hacen funcionar un horno de inducción al mediodía.

En el [[guide:space|Vacío]], por encima de y 1 500, el sol es más intenso: un panel que vea el cielo da el doble de su potencia de mediodía, 300 W, con cualquier clima, mientras ningún planeta le haga sombra. Cerca del Sol da más, lejos da menos.

{{recipe SolarPanel}}

### Aerogenerador

[[WindTurbine]] (1,2 kW): produce energía con el viento, que crece con la altura: nada a la altura del mar (y 62) o por debajo, todo a 64 bloques sobre el mar (y 126) y más alto, la mitad a medio camino. El clima fija cuánto aprovecha ahí: 60 % de su potencia con cielo despejado, 90 % con lluvia, 120 % con tormenta. Ráfagas lentas suben o bajan eso un 20 % a lo largo de medio minuto.

Su rotor gira delante de la cara que te miraba al colocarlo: un disco de 3 bloques de radio, de 7 bloques de ancho sin las esquinas, alrededor de la celda delante de esa cara. Mantén ese disco libre de bloques y del disco de otro aerogenerador: dos aerogeneradores lado a lado necesitan 7 bloques entre sí. Si no, su rotor no puede girar: solo muestra el buje, no produce nada y dice *Bloqueado*. Comprueba su disco cada 2 segundos.

{{recipe WindTurbine}}

### Rueda hidráulica

[[WaterWheel]] (hasta 1,28 kW): produce energía con agua en movimiento. Su eje apunta hacia donde estabas al colocarla, y su rueda, de 3 bloques de ancho, gira perpendicular a ese eje: sus palas se hunden en las 8 celdas alrededor del bloque de la rueda, en el plano de esta. Cada una que tenga agua corriente suma un punto, cada una con agua que cae suma dos; el agua quieta, una fuente, no suma nada. Cada punto da 80 W, así que agua cayendo en las ocho celdas da 1,28 kW. Comprueba su agua cada 2 segundos.

{{recipe WaterWheel}}

### Pararrayos

[[LightningRod]] (500 kJ por impacto): atrapa los rayos. Durante una tormenta, un rayo que fuera a caer a menos de 64 bloques de un pararrayos que vea el cielo cae en el pararrayos más cercano en su lugar (mira [[guide:weather|el clima]]). Sus 500 kJ van al instante a las baterías de la red del pararrayos, por encima de los 2 kW que una batería acepta normalmente, hasta donde quepan; el resto se pierde. Un impacto llena una batería y un cuarto de otra: conecta un pararrayos a dos de ellas. El pararrayos brilla al rojo durante 5 segundos tras un impacto. Un pararrayos con un bloque encima, o que recibe la señal, no atrapa nada.

{{recipe LightningRod}}

## Almacenamiento

[[Battery]] (400 kJ): toma y da hasta 2 kW. Su frente muestra cuánta carga tiene en cuatro barras. Llena, hace funcionar un horno de inducción durante unos 8 minutos. Si se rompe, pierde su carga.

{{recipe Battery}}

## Máquinas

### Horno de inducción

[[InductionFurnace]] (800 W): un horno sin combustible. A plena potencia funde un objeto en 5 segundos por 4 kJ, el doble de rápido que un horno; sin suministro va más despacio. Su interfaz es la de un horno, con un indicador de energía donde iría el combustible. Un embudo encima lo llena y un embudo debajo lo vacía, igual que un horno; un embudo al lado no le da nada. Brilla mientras trabaja.

{{recipe InductionFurnace}}

### Taladro

[[Drill]] (2 kW): cava la columna de 3×3 debajo de él, una capa cada vez, hasta el fondo del mundo. En cada capa cava primero las ocho celdas alrededor del centro, desde el norte en sentido horario, y luego el centro, donde coloca un tubo de perforación antes de bajar. Un bloque cuesta 1 kJ más 1,5 kJ por punto de dureza: tierra 1,75 kJ, piedra 3,25 kJ, un segundo y medio a plena potencia. Una capa de piedra tarda unos 15 segundos.

Lo que cava va al contenedor encima del taladro o, si no hay, a uno al lado: norte, este, sur y luego oeste. Sin contenedor ahí, cae encima del taladro. Rompe el taladro y su tubo desaparece con él; el tubo no es un objeto y no suelta nada.

Nunca cava una capa que no pueda cavar entera. Se detiene y dice por qué:

- cuando todos sus contenedores están llenos: *Lleno*;
- ante agua, lava o un bloque bajo agua: *Inundado*;
- ante un bloque que nada rompe, como lecho de roca u obsidiana: *Bloque irrompible*;
- ante un bloque que guarda algo, como un cofre, horno o máquina eléctrica: *Ha tocado un contenedor*;
- ante un lugar que ninguna explosión puede romper, como un área protegida de un mod, un portal o cualquier punto en un mundo donde las explosiones no rompen bloques: *Blindado*;
- en el fondo del mundo: *Ha llegado al fondo*.

Un operador puede prohibir los taladros: en un mundo con la regla *drilling* desactivada (*/gamerule drilling false*), un taladro no cava nada ni pide energía: *Prohibido por una regla*.

{{recipe Drill}}

### Bobina de Tesla

[[TeslaCoil]] (2 kW): protege una base. Carga una reserva de 2 kJ en un segundo desde vacía. Como máximo una vez por segundo, estando cargada, golpea a la criatura hostil más cercana que vea a menos de 8 bloques de su parte superior: un arco de 6 de daño (3 corazones) y un pequeño empujón, que gasta su reserva. Nunca golpea a jugadores, aldeanos, criaturas domadas, jefes ni guardianes.

{{recipe TeslaCoil}}

## Llevar energía lejos

### Postes eléctricos y líneas aéreas

Un [[PowerPole|poste eléctrico]] conduce energía igual que un cable y sostiene líneas aéreas. Lleva una [[WireSpool|bobina de cable]] y úsala en un poste, y luego en otro poste: una línea queda tendida entre ellos y une sus redes como si se tocaran. Cada línea gasta una bobina.

- Los dos postes pueden estar hasta a 32 bloques de distancia, sin nada sólido en medio de la línea.
- Un poste sostiene 4 líneas como máximo. Dos postes que se tocan ya están conectados.
- Usa una bobina sobre dos postes unidos por una línea para quitarla: recuperas la bobina.
- Rompe un poste y sus líneas caen, soltando cada una su bobina.
- Una línea transporta energía mientras los chunks de ambos postes estén cargados.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Disyuntores

Un [[Breaker]] conduce energía como un cable mientras está cerrado. Úsalo (botón derecho) para abrirlo o cerrarlo. Una señal lo abre mientras dura; vuelve a cerrarse cuando la señal desaparece, salvo que lo hayas abierto a mano. Mientras la señal lo mantiene abierto, usarlo solo revierte una apertura manual. Un disyuntor abierto no conecta nada: divide su red en dos y cada lado funciona por su cuenta. Pon uno entre una parte de tu base y el resto, y una palanca al lado apagará esa zona.

{{recipe Breaker}}

## La señal

La electricidad y la señal trabajan juntas:

- Un productor o una máquina que recibe la señal se detiene: un generador deja de quemar, un panel, aerogenerador o rueda no producen nada, un pararrayos no atrapa rayos, un horno de inducción deja de fundir, un taladro deja de cavar y una bobina de Tesla deja de cargar y golpear. Una [[Lever|palanca]] junto a un generador lo apaga.
- Un disyuntor que recibe la señal se abre.
- Una batería no se detiene. Un [[Gauge|indicador de señal]] con una batería detrás lee cuánta carga tiene, igual que lee un cofre: 0 cuando está vacía, hasta 15 cuando está llena.

## El multímetro

Lleva un [[Multimeter]] y apunta a un bloque eléctrico a tu alcance: una ficha arriba a la derecha muestra lo que lee.

- La máquina: qué es, qué está haciendo, la potencia que da (+) o toma (-) y la energía que almacena.
- Su red: la potencia producida, pedida y entregada, la energía almacenada sobre lo que cabría en sus baterías, la satisfacción (qué parte de lo pedido se entregó) y cuántos productores, almacenamientos, consumidores y conductores tiene.
- Un gráfico de los últimos 30 segundos: barras de lo producido y marcas de lo pedido.

{{recipe Multimeter}}

## A bordo

Un [[guide:vehicles|vehículo]] tiene sus propias redes. Sus bloques eléctricos que se tocan se conectan igual que en el mundo, y funcionan mientras navega, rueda o vuela: cables, disyuntores, baterías, paneles solares, generadores de combustión y las piezas siguientes. Las redes de un vehículo nunca se unen a las del mundo ni a las de otro vehículo, ni siquiera si sus cables se tocan: solo un enchufe de nave pasa energía, en un sentido, de la orilla a la nave.

- Aerogeneradores, ruedas hidráulicas, pararrayos, taladros, bobinas de Tesla, hornos de inducción, regeneradores de aire y tomas de muelle necesitan el mundo a su alrededor: en un vehículo no hacen nada y dicen *No en vehículos*. Una bobina de cable no tiende líneas ahí.
- Un panel solar a bordo necesita cielo encima, en el vehículo y en el mundo. Da menos al inclinarse el vehículo y nada boca abajo; en el Vacío da el doble de su potencia de mediodía, mire hacia donde mire el vehículo, y nada a la sombra de un planeta.
- Un [[CombustionGenerator|generador de combustión]] a bordo quema el depósito del vehículo, el combustible de sus motores, no una casilla propia: usa combustible en él (botón derecho) para meterlo en el depósito, igual que en un motor. Mientras el vehículo se conduce en Creativo, no quema nada.
- Las baterías a bordo conservan su carga al guardar el mundo, y una batería arrancada en un choque conserva la suya.
- Un vehículo que está entero donde el mundo no está cargado permanece quieto, y sus redes también.

### Motor eléctrico

[[ElectricMotor]] (1 kW): mueve las hélices y ruedas igual que un [[VehicleEngine|motor]], con energía de a bordo en vez de combustible. Consume lo que pida la marcha, hasta 1 kW, y nada en reposo o con el freno puesto; a plena potencia empuja tan fuerte como un motor. Con falta de energía empuja en proporción menos. Motores de combustión y eléctricos suman su potencia: los de combustión dan primero y los eléctricos el resto. Una hélice en el Vacío, donde no tiene nada contra lo que empujar, no pide nada.

{{recipe ElectricMotor}}

### Propulsor iónico

[[IonThruster]] (3 kW): empuja el vehículo en sentido opuesto a su tobera solo con electricidad, un tercio tan fuerte como un [[VehicleThruster|propulsor]], sin quemar combustible ni ergol y sin necesitar aire: empuja en el Vacío igual que en tierra. Consume de sus 3 kW lo que pida el acelerador; si falta energía empuja menos. Al ser débil, está pensado para viajar por el Vacío sin ergol, con el sol de sus paneles: deja el despegue para las [[RocketNozzle|toberas de cohete]]. Su chorro brilla en cian mientras empuja.

{{recipe IonThruster}}

### Enchufe de nave y toma de muelle

Un [[ShipPlug|enchufe de nave]] en un vehículo lo carga desde una [[ShoreSocket|toma de muelle]] situada en el mundo, en una red de tierra: un muelle, una plataforma de aterrizaje o una estación.

- Coloca la toma donde descansa la nave, en la red de tierra, y el enchufe en la nave donde su frente apoye contra la toma al amarrar. Un enchufe colocado contra un bloque mira hacia fuera; una toma mira hacia ti al colocarla.
- El enchufe está conectado mientras el vehículo reposa: fondeado o a menos de medio bloque por segundo. Una vez enchufado, solo se desconecta al superar un bloque por segundo. Desconectado, marca *Desenchufado*.
- La energía va en un solo sentido, de tierra a la nave: la toma absorbe hasta 4 kW de su red y el enchufe los entrega a las baterías y máquinas de a bordo como un generador, a través de un búfer de 8 kJ. A bordo entra después del sol y antes de que los generadores quemen el depósito. Nada se crea ni se pierde por el camino. Una nave con las baterías llenas no consume nada: la toma marca *Lleno*.
- Una toma alimenta a un enchufe. Sus frentes se iluminan, con un chasquido, mientras fluye energía. Desenchufado, el enchufe sigue entregando lo que quede en su búfer.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### Al timón

Al timón de un vehículo con baterías, la línea sobre la barra rápida suma su carga, todas juntas, o avisa de que están agotadas. Con motores eléctricos o propulsores iónicos a bordo, dice *Falta energía* cuando reciben menos de la mitad de lo que piden: las baterías se están quedando vacías.

El [[Multimeter|multímetro]] lee los bloques de un vehículo igual que los del mundo: apunta a uno a tu alcance, a bordo o desde fuera.

## Qué dice una máquina

| Estado | Significado |
|---|---|
| Funcionando | Marcha bien: un productor aporta, una máquina recibe todo lo que pide, un cable o disyuntor lleva energía. |
| En reposo | No tiene nada que hacer: nada que fundir, una bobina de Tesla cargada esperando, un productor cuya energía nadie necesita, una batería que ni carga ni descarga, un pararrayos esperando un rayo. |
| Sin suministro | Una máquina que recibe menos de lo que pide y trabaja así de más despacio. |
| Parado por la señal | Recibe la señal. |
| Sin combustible | Un generador sin nada que quemar. |
| Sin cielo | Un panel solar o un pararrayos con un bloque encima. |
| Noche | Un panel solar de noche. |
| Sin viento | Un aerogenerador a la altura del mar o más abajo. |
| Bloqueado | Un aerogenerador cuyo disco contiene un bloque o el disco de otro aerogenerador. |
| Sin agua | Una rueda hidráulica sin agua corriente ni cayendo alrededor de su eje. |
| Lleno | Una batería a tope; un taladro con los contenedores llenos; un [[AirRegenerator|regenerador de aire]] cuya sala está llena de aire; una [[ShoreSocket|toma de muelle]] cuya nave no admite más. |
| Inundado | Un taladro que llegó a agua, lava o un bloque bajo agua. |
| Bloque irrompible | Un taladro que llegó a un bloque que nada rompe. |
| Ha tocado un contenedor | Un taladro que llegó a un bloque que guarda algo. |
| Blindado | Un taladro que llegó a un sitio que ninguna explosión puede romper. |
| Ha llegado al fondo | Un taladro en el fondo del mundo. |
| Cargando | Una batería tomando energía. |
| Descargando | Una batería entregando energía. |
| Abierto | Un disyuntor abierto. |
| Sin conectar | No toca ningún otro bloque eléctrico. |
| Red demasiado grande | Su red supera el límite: no circula nada. |
| No en vehículos | Un aerogenerador, rueda hidráulica, pararrayos, taladro, bobina de Tesla, horno de inducción, regenerador de aire o toma de muelle en un vehículo: necesita el mundo a su alrededor y ahí no hace nada. |
| Prohibido por una regla | Un taladro en un mundo con la regla *drilling* desactivada. |
| Sin sellar | Un [[AirRegenerator|regenerador de aire]] que no respira en una sala sellada: tapiado, al aire libre o en una sala con un agujero. No pide energía. |
| Solo en vehículos | Un [[ShipPlug|enchufe de nave]], un [[ElectricMotor|motor eléctrico]] o un [[IonThruster|propulsor iónico]] en el mundo: solo funciona en un vehículo y aquí no hace nada. |
| Desenchufado | Un [[ShipPlug|enchufe de nave]] cuyo frente no apoya en ninguna [[ShoreSocket|toma de muelle]], o una toma sin enchufe. Un enchufe solo conecta mientras su vehículo reposa: fondeado o casi quieto. |

## Conviene saber

- Solo participan los bloques de chunks cargados: una red que se extiende a un chunk sin cargar funciona sin lo que haya allí.
- El agua y la lava corrientes nunca arrastran un bloque eléctrico ni el tubo de un taladro: se detienen contra ellos como contra un muro.

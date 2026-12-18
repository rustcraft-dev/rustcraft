# Vehículos

Barcos, coches, aviones y dirigibles se construyen bloque a bloque y luego se mueven por física: un vehículo flota en el agua que desplaza su casco, rueda sobre sus ruedas y vuela sobre sus alas. Cualquier bloque sirve para construirlo; unas pocas piezas lo ponen en marcha.

## Construir uno

1. Coloca un [[VehicleCore|núcleo del vehículo]] donde quieras empezar: sale de la cuadrícula del mundo y se convierte en un vehículo de un bloque, anclado, para que no caiga mientras construyes.
2. Coloca bloques contra él y contra los bloques ya puestos: pertenecen al vehículo, no al mundo. Rómpelos como cualquier bloque.
3. Coloca un puesto de mando donde va el piloto: mira hacia el frente del vehículo.
4. Usa el núcleo (botón derecho) con la mano vacía, o con una herramienta, para levar el ancla: el vehículo cae, flota o rueda. Úsalo de nuevo para echar el ancla donde esté. Oyes la cadena y una línea sobre la barra rápida indica su estado. Con un bloque en la mano, el botón derecho lo coloca contra el núcleo como contra cualquier bloque.

Cada pieza se fabrica: el explorador de objetos muestra cómo. En Creativo, */vehicle spawn* lanza uno ya hecho delante de ti: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* o *airship*. */vehicle save <nombre>* guarda el vehículo más cercano como plano, que */vehicle spawn <nombre>* vuelve a lanzar.

## Las piezas

| Pieza | Qué hace |
|---|---|
| Puesto de mando | El asiento del piloto; el frente del vehículo es hacia donde mira |
| Motor | Da potencia a hélices y ruedas; más motores, más potencia. Quema combustible |
| Hélice | Empuja hacia donde mira, en el aire y cuatro veces más fuerte en el agua; necesita motor |
| Rueda | Rueda por el suelo, con el eje en su orientación; las de delante del centro giran. Ponlas en las esquinas de la capa inferior: sostienen el casco algo elevado del suelo |
| Ala | Una placa plana que sustenta y estabiliza cuando pasa aire o agua por ella |
| Alerón | Un ala que gira el piloto: timón de profundidad, alerón o timón de dirección según dónde esté |
| Globo | Eleva en el aire y mantiene la altura del vehículo |
| Propulsor | Empuja fuerte hacia donde mira, sin motor; quema combustible el doble de rápido |
| Giroscopio | Mantiene derecho el vehículo y lo hace girar sobre su eje vertical |

Mientras sostienes una pieza, el vehículo más cercano muestra cómo se moverá: su centro de masa (dorado), su frente (blanco), hacia dónde empujan cada hélice (verde) y propulsor (naranja), la sustentación de cada ala (azul) y cada rueda.

## Combustible

Los motores y propulsores queman lo mismo que un horno: [[Coal|carbón]], [[Charcoal|carbón vegetal]], tablones, palos o un cubo de lava. Usa un combustible sobre un motor o propulsor (botón derecho) para echarlo al depósito del vehículo, que almacena veinte carbones; agáchate para colocar un bloque contra él en su lugar. Un motor a plena potencia quema un carbón en 80 segundos, como un horno; en reposo o anclado no quema nada. Sin combustible, motores y propulsores se paran; globos, alas y giroscopios no lo necesitan. Un vehículo lanzado con */vehicle spawn* llega con el depósito lleno, y uno conducido en Creativo no quema nada.

## Flotar

Cada bloque pesa según su material: los tablones flotan, la piedra y el hierro se hunden. El aire encerrado por el casco también cuenta: una bodega amurallada por todos los lados y abierta solo arriba hace flotar un casco pesado, hasta que un agujero en su fondo o paredes deja entrar el agua.

## Barcos

Un barco puede construirse con módulos de casco, cada uno una pieza entera de 3, 5 o 7 bloques de ancho: una proa, tantas secciones como quieras y una popa. Coloca el primero contra el costado de un [[AnchorWinch|molinete del ancla]], el núcleo del barco (usado con la mano vacía echa o leva el ancla, igual que un núcleo del vehículo), y los siguientes contra el anterior. En cubierta van un [[HelmSeat|asiento de timón]], una [[ShipWheel|rueda del timón]] o una [[Wheelhouse|timonera]] —todos puestos de mando mirando a proa—, una [[Cabin|caseta de cubierta]] y [[Lifeboat|botes salvavidas]].

- Un [[OutboardMotor|motor fueraborda]], en el espejo de popa, es motor y hélice a la vez: quema combustible y pivota al girar.
- Una [[ShipScrew|hélice y timón]], bajo la popa, empuja más fuerte que una hélice corriente pero necesita motores; su timón solo gira el barco mientras avanza. Una [[ShipFunnel|chimenea]] equivale a tres motores.
- Un [[SailMast|mástil y vela mayor]] no necesita combustible: avanzar iza la vela y el viento del mar impulsa el barco, mejor de través, algo menos de popa y nada directo contra el viento. El viento va rolando despacio a lo largo de varios días.
- Un [[Foresail|bauprés y foques]] en la proa —un foque y una vela de estay— permite que todas las velas de a bordo ciñan más el viento: un barco con ellos apunta más al viento antes de quedarse proa al viento y navega mejor de ceñida.
- El viento refresca con la lluvia y sopla con más fuerza en tormenta. Las velas toman un rizo, y luego un segundo, cuando arrecia: bajan un poco y empujan menos, de modo que un barco en tormenta navega casi tan rápido como con buena brisa y se mantiene estable.
- Al timón de un barco de vela, la rosa de los vientos en la esquina muestra de dónde viene el viento respecto a la proa, con qué fuerza sopla, el rumbo de navegación (popa cerrada, aleta, través, descuartelar, ceñida, proa al viento), cuánto tiran las velas ahí y los rizos tomados. El catavientos en la punta del mástil ondea con el viento, y el viento riza el agua a tu alrededor, más cuanto más fuerte sopla.

Un tinte usado sobre un casco, timonera, caseta, chimenea o bote salvavidas lo pinta, un tinte por módulo: los tintes azules dan azul marino, blanco y gris claro dan blanco, rojo, naranja, rosa y magenta dan rojo, verde y lima dan verde, negro y gris dan negro, y marrón o amarillo devuelven la madera barnizada. Los cascos toman el color en su obra muerta con una línea de flotación destacada; las casetas en sus paredes con remates a juego. La obra viva, las cubiertas y el latón quedan como están.

Bajo cubierta, un barco puede tener salas. Los cascos de 5 y 7 de ancho tienen piezas huecas: [[HollowHull|secciones de bodega]], un [[HullBulkhead|mamparo]] para cerrar cada extremo de una bodega y una [[HullCompanion|escala de cámara]], cuya escotilla abierta y escalera te bajan y suben. La bodega tiene 2 bloques de alto: camina en ella, construye en ella, pon literas, cofres o una sala de máquinas. El aire encerrado mantiene el barco tan alto como un casco macizo, y la quilla lastrada debajo lo mantiene derecho. Por la escotilla no entra agua, pero un agujero bajo la línea de flotación inunda la bodega.

En mar abierto corre oleaje bajo los barcos: suben y bajan, cabeceando y balanceándose con él, más en un bote pequeño que en un gran buque y aún más con lluvia y tormentas; estanques y bahías estrechas permanecen en calma. Un barco en marcha levanta espuma por la proa y deja una estela blanca que se desvanece detrás. Oyes golpear el agua contra el casco y crujir un casco de madera al mecerse.

Los grandes barcos se construyen con cascos de 9 de ancho: una [[GreatBow|gran proa]], [[GreatHull|secciones de gran casco]] y una [[GreatStern|gran popa]], y bajo cubierta [[GreatHollowHull|grandes secciones de bodega]], un [[GreatBulkhead|gran mamparo]] y una [[GreatCompanion|gran escala de cámara]], cuya bodega tiene 3 bloques de alto. Sobre sus cubiertas:

- Una [[PassengerDeck|cubierta de pasaje]], de siete bloques de ancho y cinco de largo, se apila sobre el techo de la inferior: dos o tres forman las cubiertas de un transatlántico. Un [[ShipBridge|puente]] encima es el puesto de mando, con sus alerones hasta los costados del buque.
- Una [[DeckCrane|grúa de cubierta]]: úsala con la mano vacía y sube lo que guarda el contenedor más cercano en tierra (un cofre en el muelle, a hasta 10 bloques en horizontal y 9 abajo) al contenedor más cercano a bordo, todo lo que quepa; agáchate y úsala para devolver la carga a tierra. Su pluma gira hacia fuera, el gancho baja a por la carga y la trae; tarda unos segundos.
- Una [[SternRamp|rampa de popa]] se alza en la popa como una puerta. Úsala para bajarla: su extremo apoya en el muelle o la orilla de atrás, o cuelga sobre el agua. Sube un coche por ella, páralo en cubierta y el coche viajará con el barco adonde navegue hasta que lo bajes conduciendo. Vuelve a usar la rampa para subirla, si nada estorba.

El `ferry` y el `liner` se construyen así: `/vehicle spawn ferry`, `/vehicle spawn liner`.

## Bajo el mar

Un submarino se construye con cascos de presión, de 5 de ancho por 5 de fondo: una [[PressureBow|proa de submarino]], secciones de [[PressureHull|casco de presión]], una [[PressureStern|popa y hélice de submarino]] para cerrar la fila y, entre medias, [[BallastTank|tanques de lastre]]. Cada sección alberga una sala de 3 de ancho por 2 de alto sobre un suelo de baterías; las secciones en línea la comparten, y un tanque, la proa o la popa la cierran. Los [[PortholeHull|ojos de buey]] dejan ver el mar, una [[ConningTower|torreta]] lleva la vela y la escotilla, y un [[HelmSeat|asiento de timón]] en el suelo de la sala es el puesto de mando. Su molinete, el núcleo, va en cubierta.

- **Inmersión.** Al timón, Agacharse inunda los tanques de lastre: el barco pesa más y desciende. Saltar los vacía y sube. Suelta ambos bajo la superficie y mantiene su profundidad: sus tanques toman o sueltan lo necesario y sus planos lo mantienen a la altura en que soltaste. En la superficie los tanques se quedan como están.
- **La escotilla.** Usa la torreta para abrir o cerrar su escotilla, a popa de la vela, sobre una escalera que baja a la sala. No se abre bajo el agua y los tanques no se inundan mientras esté abierta: ciérrala antes de sumergirte.
- **Respirar.** El aire de la sala cerrada permanece dentro: la tripulación respira a cualquier profundidad y ve el mar por los ojos de buey.
- **La hélice.** El motor eléctrico de popa equivale a tres motores y quema el combustible del barco; el timón dirige.
- **El indicador.** Al timón, la línea sobre la barra rápida indica la profundidad bajo la superficie y lo llenos que están los tanques.
- Un [[Searchlight|reflector]] en cubierta proyecta un haz potente hacia delante mientras el barco navega, bajo el agua a cualquier hora y sobre ella de noche. Úsalo para encenderlo o apagarlo.

Una [[DivingBell|campana de buceo]] cuelga de un pescante en la popa de un barco. Úsala para bajar la campana por su cable hasta un bloque sobre el fondo, 24 bloques abajo como máximo, y otra vez para izarla. La campana conserva su aire a cualquier profundidad: nada hacia su interior para respirar o baja por su cable.

El `submarine` y el `tender`, que lleva campana de buceo, se construyen así: `/vehicle spawn submarine`, `/vehicle spawn tender`. En el recinto de pruebas flotan sobre un foso excavado bastante hondo para sumergirse.

## El puerto

Un puerto se construye con [[QuayStone|piedra de muelle]], rematada con [[QuayEdge|borde de muelle]] junto al agua y [[Bollard|bolardos]] encima para amarrar.

- **Amarrar.** Usa una [[MooringLine|amarra]] en un barco, donde quieras atarla, y luego en un bolardo o una [[MooringBuoy|boya de amarre]] a menos de 24 bloques: una cuerda los une. Cuelga floja mientras el barco está quieto y lo sujeta tensa contra el viento, el oleaje y sus propios motores. Úsala de nuevo en el barco, o con la mano vacía en el poste, para soltarla y recogerla. Un barco admite hasta ocho amarras. Rompe el bolardo o la boya y sus amarras se sueltan y caen allí.
- **Las boyas** se colocan en el agua: su flotador se mece con el oleaje encima.
- Una [[LighthouseLantern|linterna de faro]] brilla siempre y de noche barre el mar con su haz en círculo.
- Una [[Slipway|grada]] es una guía de madera engrasada: un barco sobre ella se desliza a lo largo, en la dirección en que se colocó, alejándose de quien la puso, hasta el agua.
- Un [[ShipGantry|pórtico de naves]] en la cabecera de una grada, junto a su primer bloque o uno encima, construye solo barcos sobre la grada a partir de lo que llevas y de los cofres contiguos (gratis en Creativo), y luego los deja deslizarse al agua.

El recinto de pruebas de vehículos tiene un puerto junto a su dársena: un muelle con barcos amarrados, una boya, un faro en su extremo y una grada con su pórtico.

## Oficios del mar

El mar también da de vivir:

- Un [[TrawlWinch|pórtico de arrastre]] en la popa, mirando hacia delante: úsalo con la mano vacía para largar la red y otra vez para recogerla. Mientras la red se arrastra por popa y el barco avanza en mar abierto, sobre al menos 6 bloques de agua, los peces de mar (bacalao, caballa) entran en los cofres y bodegas de a bordo: más cuanto más rápido arrastra y más hondo es el agua. No coge nada en reposo, en estanques o ríos ni sobre bajíos. El `trawler` lleva uno.
- Una [[CrabPot|nasa]] usada en el agua se hunde hasta el fondo y una boya la señala. Bajo al menos 3 bloques de agua se llena despacio de cangrejos y langostas; usa la boya para subirla y la nasa se queda abajo, cebada de nuevo. Los peces de mar, cangrejos y langostas se cocinan en un horno.
- Una [[TradePost|capitanía]] es un cofre que reparte contratos de entrega: cada día se llena de [[CargoCrate|cajas de carga]] con destino a otras capitanías a al menos 256 bloques, iguales para todos. Ponlas en la capitanía de destino (la descripción de la caja dice cuál): paga en monedas, más cuanto más lejos. Una ruta necesita dos capitanías colocadas por jugadores.
- Un [[Lifeboat|bote salvavidas]] usado con la mano vacía se arría junto a su barco y se convierte en una lancha propia, con fueraborda y asiento: llévalo a tierra o a otro barco, devuélvelo al costado y usa sus calzos vacíos para izarlo a bordo de nuevo.

## Conducir

Siéntate al timón con el botón derecho y déjalo con **Dejar el timón** (F).

| Tecla | Al timón |
|---|---|
| Avanzar, Retroceder | Acelerador, avante o atrás (más lento) |
| Ir a la izquierda, Ir a la derecha | Girar |
| Saltar | Subir: ascender con globos, encabritar con alas; en un coche, sin nada para subir, el freno |
| Agacharse / bajar volando | Hundirse, picar |

Mientras conduces, una línea sobre la barra rápida indica la velocidad, la altura y el combustible restante. En tercera persona la cámara sigue al vehículo entero.

Un coche cuyas ruedas no lo sostienen —dos en un solo lado o una en cada extremo— apoya sobre el casco: el casco roza con el suelo y el coche apenas se mueve. La línea sobre la barra rápida lo avisa; pon ruedas en sus cuatro esquinas.

Un ala horizontal sustenta como si estuviera ligeramente inclinada arriba: un avión construido plano despega en cuanto coge bastante velocidad. Tira arriba para subir antes.

## A bordo

Camina por una cubierta en movimiento como por tierra firme: vas con ella, gira bajo tus pies y tu vista gira con ella. Sal por un costado o deja que escore demasiado y vuelves al mundo, con la velocidad que llevaba.

## Choques

Cuanto más fuerte choca un vehículo, más parte de él se rompe, desde el punto de impacto hacia dentro:

- **Un aterrizaje o un roce** no rompe nada.
- **Un golpe brusco** avería los módulos: un [[IronIngot|lingote de hierro]] repara cada uno.
- **Un golpe fuerte** arranca piezas, las más blandas primero: vidrio y lana antes que madera, madera antes que hierro. Quedan donde caen: desmóntalas como cualquier vehículo, junto con lo que guardaran sus cofres.
- **A toda velocidad**, los módulos estallan en [[HullPlate|placas de casco]] —cuatro se funden de nuevo en un lingote de hierro— y un depósito que aún lleve ergol explota.

Quienes van a bordo también sufren daño y no sobreviven al choque más duro. Las patas de aterrizaje absorben parte del impacto. Dos vehículos que chocan se lo reparten, y el más ligero sufre más. Al timón de una nave, una alarma avisa cuándo frenar. Un vehículo partido en dos continúa como dos vehículos, cada uno con la velocidad que llevaba.

Un vehículo aparta a quien se cruce en su camino; a más de 6 bloques por segundo también le hace daño, más cuanto más rápido vaya.

## Conviene saber

- Un vehículo se detiene donde el mundo no está cargado a su alrededor, y espera.
- Un vehículo en el mundo se guarda con él, en su sitio.

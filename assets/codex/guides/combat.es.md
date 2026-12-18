# Combate

Un golpe solo hace todo su daño cuando tu arma se ha recargado. Espera entre tajos, golpea mientras caes para asestar un golpe crítico y deja que la armadura y el escudo encajen lo que devuelven las criaturas. Todas las armas figuran en la [[page:weapons|página de armas]], y cada pieza de armadura en la [[page:armour|página de armaduras]].

## Cuerpo a cuerpo

Haz clic izquierdo sobre una criatura a tu alcance para golpearla. Una espada, una [[Spear]], la maza y una [[Dagger]] solo golpean: no rompen ningún bloque salvo una cama. El daño de un golpe se calcula en cuatro pasos:

1. **El daño del arma**: 1 a mano desnuda o con cualquier objeto que no sea un arma, más 1 por nivel de Filo.
2. **Efectos**: [[effect:Strength]] suma 3 por nivel y [[effect:Weakness]] resta 2 por nivel, nunca por debajo de 1.
3. **La recarga**: un golpe completo hace el 100 %, y un golpe apresurado solo una quinta parte. Entre medias crece con el cuadrado de la carga: a media recarga hace un 40 %.
4. **Un golpe crítico** multiplica el resultado por 1,5. Todo golpe hace al menos 1.

### Armas y recarga

Mantener el botón pulsado vuelve a golpear en cuanto el arma se recarga. Cambiar a otro objeto reinicia la recarga desde cero. La mano desnuda se recarga en 0,4 s.

{{table combat.melee | Arma | Daño | Recarga | Daño por segundo | Desgaste por golpe | Durabilidad | Ninguno | Nunca se gasta}}

Las espadas hacen 4, las hachas 6 y las demás herramientas 2, más 1 por piedra o bronce, 2 por hierro y 3 por diamante; la madera y el oro no añaden nada. El pico representa también a la pala y la azada, que golpean igual.

### Golpes críticos

Un golpe recargado al menos al 90 % mientras estás **cayendo** (en el aire, descendiendo, sin volar ni nadar) es crítico: **×1,5 de daño**. Salta y golpea al bajar.

### Barridos

Un golpe de espada recargado al menos al 90 % mientras estás **en el suelo** también barre: cualquier otra criatura a menos de 2 bloques del objetivo, y delante de ti, recibe un tercio del daño (al menos 1).

### Alcance y empuje

- Alcanzas a las criaturas a **3 bloques** desde tus ojos, o a **5 con una lanza**.
- Un golpe completo empuja a la criatura a 6 bloques por segundo, y uno apresurado a la mitad. La maza empuja 2,2 veces más lejos.
- Una criatura golpeada no puede volver a sufrir daño durante 0,5 s, y un animal golpeado huye durante 5 s.
- Un golpe a otro jugador se juzga donde lo mostraba tu pantalla, hasta 300 ms atrás: tu ping no te hace fallar a un jugador que golpeaste en pantalla. Si recibe daño, si lo para un escudo o si aún está protegido se evalúa en el momento actual, y un jugador que ya se puso tras una pared o fuera de alcance no recibe el golpe.
- Un golpe confirmado por el servidor detiene la imagen un instante, más tiempo en un golpe crítico, un escudo derribado o un golpe mortal, y lanza chispas en el lado golpeado: blancas, doradas en un crítico, azules si lo paró un escudo y astillas de madera si el escudo cayó. Un golpe que recibes marca su dirección en rojo alrededor de la mira. Cada arma silba al agitarse y deja una estela de su hoja en el color de tu equipo, y el golpe suena según la armadura sobre la que cae.
- La corteza del [[mob:Stumpling]] para los golpes frontales. Un hacha aparta su guardia durante 4 segundos, y las hachas le hacen 1,5 veces su daño.

### Desgaste del arma

Cada golpe que acierta desgasta en 1 una espada, la maza o la [[Dagger]], y en 2 cualquier otra herramienta: un hacha o un pico usados como arma se gastan el doble de rápido. La lanza y el hacha arrojadiza nunca se gastan. Repara las armas gastadas en el [[Anvil]] (mira [[page:enchanting|encantamiento y yunque]]).

## Espadas cruzadas

La regla /gamerule combat elige cómo luchan los jugadores: **crossed** (por defecto) o **classic**. Todo lo anterior corresponde a las reglas clásicas; bajo espadas cruzadas, que usa cada mundo salvo que un operador active classic, las armas luchan así.

### Cadencia

- No hay golpes apresurados: un clic solo golpea cuando el arma se ha recargado, siempre con daño completo. Un clic hasta 0,15 s antes se guarda y golpea en cuanto puede.
- La barra de recarga bajo la mira se vuelve **dorada** al llenarse, durante 0,25 s: un golpe en esa ventana encadena. El tercer golpe encadenado es un **remate**: tarda 0,12 s en prepararse, lo que tu rival ve, empuja el doble de lejos y hacia arriba, aturde más tiempo y hace esperar 0,2 s más al siguiente golpe.
- Un golpe en el aire tras 0,25 s cayendo o saltando es **aéreo**: ×1,25 de daño. Ya no hay críticos de salto.

### Golpe mantenido

Mantén el botón 0,26 s para cargar el golpe mantenido de tu arma; la hoja brilla en dorado para todos. Suelta tras 0,44 s de carga, 0,7 s mantenido en total, y golpea en cuanto el arma esté recargada (mira Arsenal abajo; la espada **embiste**: una estocada de bloque y medio por el suelo, seguida de un golpe pesado, ×1,35 de daño, empuje a 8 bloques por segundo, 45 de postura; si sueltas en el aire, la estocada se cancela). Si sueltas antes, solo sale el primer golpe. Alzar la guardia mientras cargas es una **finta**: te cuesta 15 de postura.

Mientras cargas, caminas a unos dos tercios de tu velocidad, salvo con lanza. El arma se retrae en tu mano y la barra bajo la mira se llena en ámbar; al estar cargada, la barra se vuelve dorada, el arma tiembla y suena un chasquido. Mientras tu clic esté rompiendo el bloque al que apuntas, como un hacha en un árbol, estás minando y nada se carga.

### Guardia y parada

- Mantén el botón de usar con una espada, una lanza o una daga y sin escudo en la mano secundaria para alzar la **guardia**: sube al instante, **reduce a la mitad el daño** de todo golpe procedente de tu mitad delantera, evita que te aturdan y te hace caminar a un tercio de tu velocidad. No detiene proyectiles.
- Una guardia alzada **0,17 s o menos** antes de un golpe es una **parada perfecta**: sigue reduciendo el daño a la mitad, pero sin perder postura, con un destello dorado y un tañido, y tu atacante se tambalea durante 0,6 s. Tu siguiente golpe contra él en 1,1 s es una **réplica**: ×1,5 de daño.
- Un escudo detiene el daño por completo. También sube al instante y pierde la mitad de postura. Su parada perfecta no hace tambalear a nadie, pero devuelve una flecha por donde vino.
- Contra criaturas también la guardia reduce a la mitad un golpe y el escudo lo detiene; una parada perfecta hace que la criatura tarde más en volver a atacar.

### Postura

Tu postura tiene 100 puntos, mostrados bajo la barra de recarga mientras no esté llena. Cada golpe que recibe tu guardia la vacía: 18 por un golpe normal, 30 por un remate, 45 por una estocada, 35 por un hachazo, 40 por un picado o un golpe fuerte de criatura; un hacha drena 1,6 veces más, y un escudo la mitad. Dos hachazos rompen una guardia llena: ninguna otra arma lo logra en dos golpes. Se recupera a 28 por segundo tras 0,9 s sin guardia. Al llegar a 0 tu **guardia se rompe**: te tambaleas 0,95 s, un golpe que recibas en 1,3 s es una réplica, y tu postura vuelve a 55. Esto sustituye los 5 segundos de escudo derribado.

### Aturdimiento

Un jugador golpeado por otro no tiene un instante intocable: en su lugar queda **aturdido**, durante 0,23 s tras un golpe normal, 0,52 s tras un remate y 0,48 s tras un golpe mantenido. Aturdido o tambaleándose no puede golpear, cubrirse ni deslizarse, y se mueve despacio. Cada golpe de una cadena hace un 15 % menos que el anterior (×0,85, ×0,72…), hasta que el objetivo vuelve al suelo y deja de estar aturdido. Los golpes de criaturas, las caídas y el fuego siguen dejando un instante intocable.

### Empuje vivo

- Un golpe **suma** su empuje al movimiento que ya llevabas en vez de reemplazarlo: correr hacia tu rival resta parte del empuje, y un golpe en el aire sobre otro lanza más lejos. Un golpe normal empuja cerca de un bloque y cuarto, y un remate unos nueve. Agacharse ya no lo reduce a la mitad.
- Al salir lanzado, mantén una dirección para desviar el vuelo: a favor vuelas un quinto más lejos, en contra un quinto menos, de lado un poco hacia ese lado.
- **Recuperación**: al salir lanzado, pulsa la tecla de deslizarse y rodar menos de 0,22 s antes de aterrizar y te levantas al instante con una voltereta hacia donde mantengas, saliendo del aturdimiento, cortando la cadena de golpes y con 0,22 s intocable. No hacen falta rodilleras. También reduce la caída a la mitad, pero no en El Paso, donde nada amortigua una caída.
- **Estampado contra la pared**: si sales lanzado contra una pared a más de 6,5 bloques por segundo (un remate, un golpe mantenido, la maza), te estampas contra ella entre polvo y esquirlas: quedas inmovilizado 0,65 s, sin poder moverte ni golpear, y el siguiente golpe que recibas en 1,1 s es una réplica. Las criaturas lanzadas contra una pared por tus golpes también se estampan: quedan quietas un instante y reciben ×1,5 de tu siguiente golpe.

### Golpes con impulso

- **Impulso**: un golpe dado corriendo hacia tu rival golpea más fuerte y empuja más lejos, hasta un 30 % más: nada al paso, más cuanto más rápido vayas hacia él, y el máximo desde 16 bloques por segundo (un deslizamiento cuesta abajo, una embestida de las Alas de Tormenta, un balanceo con el gancho). Un golpe en los 0,4 s tras un rebote en pared gana al menos un 15 %. Un golpe que gana un 10 % o más estalla en brasas cálidas con un golpe sordo más fuerte. La estocada de la espada tiene su propio paso y no gana nada más.
- **Esquiva**: en el suelo con espada, hacha, lanza, maza o daga, la tecla de deslizarse y rodar da un paso de 3 bloques (2 con daga) hacia las teclas que mantienes, o hacia atrás si no mantienes ninguna, y ningún golpe de jugador te alcanza durante 0,15 s. Puedes esquivar desde la guardia, pero no aturdido, y una vez cada 0,65 s. Si pulsas la tecla mientras corres sigues deslizándote si llevas las Grebas de deslizamiento. No hace falta accesorio; donde se prohíben los deslizamientos, también se prohíbe la esquiva.
- **Zancadilla**: deslizarte contra un jugador lo derriba, una vez por deslizamiento: 2 de daño, lanzado hacia arriba y aturdido durante 0,4 s.
- **Picado**: en el aire, al menos a bloque y medio sobre el suelo, mantén Agacharse y haz clic con un arma cuerpo a cuerpo: te lanzas en vertical a 24 bloques por segundo. Donde aterrizas, una onda de choque sacude a cada jugador y criatura en un radio de 2,8 bloques: ×1,2 del daño de tu arma (7 con espada de hierro), 40 de postura a una guardia, 0,56 s de aturdimiento, lanzados arriba y lejos. Ninguna guardia lo para a la perfección. Luego te recuperas durante 0,26 s, sin poder golpear, cubrirte ni esquivar. Un salto desde suelo plano es demasiado bajo para un picado.

### Arsenal

Cada arma tiene su propio golpe rápido, golpe mantenido, picado y botón de usar:

- **Espada**: ligero, ligero, remate; mantenido, la estocada. Un golpe completo en el suelo también barre a los jugadores junto al objetivo y delante de ti: un tercio del daño a cada uno.
- **Hacha**: mantenido, un **hachazo** (×1,25 de daño, 35 de postura, 56 con el peso del hacha): dos rompen una guardia llena. Su picado aplasta el suelo y drena la guardia igual que sus golpes. El botón de usar **engancha** en vez de cubrirse: una guardia o escudo alzados frente a ti se apartan durante 1,5 s, una vez cada 2,5 s.
- **Lanza**: los golpes rápidos llegan a 5 bloques; mantenido, una **carga** cuyo daño crece con tu velocidad hacia el rival, hasta el doble a 13 bloques por segundo (una vez y media corriendo). Su picado es una **zambullida**: ×1,5 de daño en 2 bloques. Su guardia larga empuja hacia atrás a quien la golpea.
- **Maza**: golpes lentos que empujan 2,2 veces más lejos; mantenido, un **temblor** que sacude a cada jugador y criatura en un radio de 3 bloques de tus pies (×0,8 de daño, lanzados arriba), solo en el suelo. Su picado **aplasta** más fuerte desde más alto: +10 % por cada bloque caído pasado bloque y medio, hasta el doble. No tiene guardia (un escudo sigue subiendo), pero mantiene su firmeza al golpear: desde la carga hasta 0,35 s tras el golpe, los golpes que recibes duelen pero no te aturden ni te empujan.
- **[[Dagger]]**: rápida (0,3 s), ligera y **el doble de fuerte por la espalda**: un golpe dentro de un ángulo de 60° justo detrás del rival. Mantenida, se **lanza**: ×1,5 de daño donde impacta, y cae allí como objeto para volver a recogerla. Su picado es el de la espada y su esquiva da pasos de 2 bloques.
- **Escudo en la mano**: un toque **embiste**: poco daño, un empujón y el rival se tambalea 0,25 s.
- **Mano desnuda**: un toque **empuja**: 1 punto y un buen empujón, suficiente para tirar a un rival por un borde.

### Para el público

- **Barras de duelo**: cuando dos jugadores intercambian golpes a menos de 8 bloques durante 3 segundos, sin nadie más en su pelea, aparecen barras arriba en la pantalla: el nombre, la vida y la postura de cada uno, y los golpes encadenados (desde 2, con no más de 1,5 s entre dos). Desaparecen 4 segundos después del último intercambio. Ves tu propio duelo, o el del jugador al que observas, o el más cercano en 32 bloques.
- **Momentos destacados**: una línea a la izquierda de la pantalla durante 4 segundos anuncia quién hizo qué a quién: una parada perfecta respondida con una réplica en 1,5 s, una guardia rota, un estampado contra la pared, un picado y una salida de pista (un jugador arrojado por un borde que cae 4 bloques). Ves los tuyos, los del jugador al que observas y los de 32 bloques alrededor.
- **Cámara de duelo**: cuando la cámara de espectador de un minijuego sigue a un jugador en duelo, encuadra a ambos luchadores de lado, se acerca un instante tras una parada perfecta y ralentiza el golpe mortal.
- **Repetición mortal**: si te derriba otro jugador, ves de nuevo los últimos 3 segundos a través de sus ojos antes de la pantalla de muerte. Salta o haz clic para saltarla.
- **[[mob:TrainingDummy|Muñeco de entrenamiento]]**: un muñeco obtenido de su huevo de aparición, en Creativo, que nunca cae y te muestra sobre la barra rápida el daño de cada golpe y si mantuviste el ritmo de la ventana dorada. Agáchate y haz clic derecho en él para que devuelva golpes despacio y practicar tu guardia y tu parada.
- **Duelo**: en la sala de espera de La Jaula, la opción **Reglas: Duelo** convierte una partida de dos jugadores en un duelo bajo espadas cruzadas: al mejor de 3 rondas, sin empuje para caer ni centro que tomar, sin recuperación de vida, y gana la ronda el último en pie o, al acabarse el tiempo, quien tenga más vida. Su panel lateral cuenta los duelos ganados por cada jugador.

## Armas a distancia

Mantén el botón de usar (clic derecho) para tensar y suéltalo para disparar.

### Arco

Un [[Bow]] se tensa del todo tras 1 segundo; si lo sueltas antes de 0,15 s no dispara nada. La flecha vuela hasta a 42 bloques por segundo y cae en parábola. Cada nivel de Poder suma 1 de daño. Cada disparo gasta una [[Arrow]] y desgasta el arco en 1. Mientras tensas, caminas al 40 % de tu velocidad.

{{table combat.arrows | Tensión | Daño de flecha}}

### Ballesta

Una [[Crossbow]] tarda 1,25 s en cargarse y solo dispara cargada del todo. Su [[Bolt]] siempre hace **11 de daño** y atraviesa a 2 criaturas antes de detenerse en una tercera.

### Hacha arrojadiza

El [[ThrowingAxe]] se echa atrás hasta 0,6 s y se lanza: 4 de daño en un lanzamiento rápido, 8 en uno completo. Cae al suelo como objeto para volver a recogerlo. Cuerpo a cuerpo golpea por 5 al ritmo de un hacha.

### Pociones arrojadizas

[[SplashPoisonPotion]], [[SplashSlownessPotion]] y [[SplashWeaknessPotion]] se lanzan igual que el hacha arrojadiza (0,6 s para un lanzamiento completo) y estallan donde caen. No hacen daño por sí mismas: todo el que esté en un radio de 4 bloques recibe el efecto, completo en el centro y a la mitad en el borde. Mira [[page:alchemy|alquimia]].

Flechas, virotes y hachas arrojadizas golpean tanto a jugadores como a criaturas, y un escudo los detiene. En Creativo, disparar no gasta munición.

## Escudo

Mantén el botón de usar para alzar un [[Shield]]. Tarda 0,25 s en subir y, mientras está alzado, caminas a media velocidad y no puedes correr.

- Detiene todos los golpes y disparos procedentes de tu **mitad delantera**, medidos en plano sobre el suelo.
- Se desgasta según el daño que detiene (al menos 1 por golpe): 336 puntos en total.
- La carga de un [[mob:Roller]] o el golpe de la [[mob:EmberMother]] lo derriban durante 5 segundos.
- Solo funciona **en una mano**: la principal, o la **mano secundaria** mientras la principal lleva una espada, un hacha, una lanza, la maza, una daga o nada, para poder luchar y bloquear a la vez. Dejado en otra casilla de la barra rápida, no hace nada.
- No se puede alzar mientras montas, tensas un arco o llevas comida.

## Armadura

Cada punto de armadura absorbe un **4 %** de un golpe. Cada nivel de Protección en cualquier pieza añade un 1 % más. Los puntos de armadura cuentan hasta 20, y el total nunca supera el 90 %. Lo que se absorbe por debajo de un punto entero se acumula para el siguiente golpe, de modo que la reducción es exacta a la larga.

{{table combat.armour | Material | Casco | Peto | Grebas | Botas | Conjunto | Absorbido | Cuero | Bronce | Hierro | Diamante}}

Un conjunto completo de diamante con Protección III en las cuatro piezas absorbe 76 + 12 = 88 % de un golpe.

### Durabilidad

Cada golpe que la armadura reduce desgasta en 1 cada pieza que llevas puesta.

{{table combat.durability | Material | Casco | Peto | Grebas | Botas | Cuero | Bronce | Hierro | Diamante}}

### Qué no reduce la armadura

La armadura absorbe los golpes y lanzamientos de criaturas, flechas, fuego y lava. No hace **nada** contra caídas, el vacío, el ahogamiento, el hambre ni el veneno. Mira [[guide:health|salud y hambre]].

## Criaturas hostiles y dificultad

La dificultad del mundo cambia con qué fuerza golpean los hostiles. En **Pacífico** no hay ninguno. **Fácil** reduce un golpe aproximadamente a la mitad (la mitad, más 1) y **Difícil** suma la mitad más. Bajo tierra, un hostil nacido en las Profundidades es 1,5 veces más fuerte y uno nacido en el Horno el doble de fuerte, antes de aplicar la dificultad (mira [[guide:depths|las profundidades]]).

{{table combat.strikes | Criatura | Fácil | Normal | Difícil}}

Daño de un golpe en la superficie, en puntos de salud (2 por corazón), antes de armadura. Cada criatura se describe en la [[page:creatures|página de criaturas]].

## Experiencia

Una criatura que matas suelta un orbe de experiencia. Solo los hostiles, el [[mob:Mossback]] y los peces dan experiencia: los demás animales y los aldeanos no dan nada. Los hostiles nacidos en las Profundidades dan 1,5 veces más, y en el Horno el doble.

{{table combat.experience | Criatura | Experiencia}}

Gasta la experiencia en la [[EngravingTable]] y el [[Anvil]].

## Montar en combate

Mientras montas un [[mob:Horse]], un [[mob:Donkey|burro]] o una [[mob:Mule|mula]], tu montura recibe la mitad de cada golpe que una criatura dirija contra ti, redondeando hacia arriba, y tú el resto: un golpe de 3 hace 2 a la montura y 1 a ti. No se puede alzar un escudo en la silla de montar. Mira [[guide:animals|doma, cría y monta]].

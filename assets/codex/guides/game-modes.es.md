# Modos de juego

Un mundo se crea con un modo de juego, una dificultad y un tipo de mundo, todo elegido en el cuadro **Nuevo mundo** de la pantalla Un jugador (Ctrl + N). El modo de juego y la dificultad se pueden cambiar más adelante con una orden; el tipo de mundo no.

## Supervivencia y Creativo

Hay dos modos de juego principales. Supervivencia es el predeterminado.

|  | Supervivencia | Creativo |
|---|---|---|
| Daño | Las caídas, criaturas, fuego, lava, ahogamiento y hambre te hacen daño | Nada te hace daño |
| Hambre y aire | La comida baja y el aire se agota bajo el agua | Nunca |
| Salud | Solo se recupera con 18 de comida o más | Se recupera sola, 1 punto cada 4 s |
| Vuelo | No | Sí, F o saltar dos veces lo activa; los bloques te detienen como a pie |
| Objetos | Minados, fabricados o encontrados | Cogidos del explorador de objetos junto al inventario |
| Encantamiento y yunque | Cuestan niveles de experiencia | Gratis |
| Arcos y ballestas | Gastan una flecha o virote por disparo | No necesitan munición |
| Efectos de criaturas | Se aplican veneno, lentitud y demás | Nunca; las pociones siguen funcionando |
| Muerte | Sueltas todo lo que llevas | No sueltas nada |
| Logros | Se obtienen | No se obtienen; solo cuenta el tiempo jugado |

En Creativo, el catálogo del explorador de objetos entrega objetos: un clic pone una pila entera en el cursor, un clic derecho un objeto y Mayús + clic mete una pila entera en tu inventario. Una pila soltada de vuelta en el catálogo se destruye. Cambiar de Creativo a Supervivencia mientras vuelas te devuelve al suelo.

### Aventura

Un tercer modo, Aventura, es Supervivencia en el que no puedes romper ni colocar bloques: tampoco cubos, fuego, arar ni plantar. Puertas, palancas, botones y sillas siguen funcionando. Es el modo de los mapas de la red oficial.

### Espectador

Un cuarto modo, Espectador, te deja explorar sin ser visto: vuelas siempre, atraviesas bloques, nadie te ve y no tocas nada. No rompes, colocas ni usas bloques, no golpeas ni recibes golpes y no recoges nada; las criaturas te ignoran. **/spectator** lo activa, y de nuevo te devuelve al modo anterior.

### Cambiar de modo

Escribe **/gamemode creative**, **/gamemode survival** o **/gamemode adventure** (o **/gamemode spectator**) en el chat (T). Solo cambia tu propio modo. En un mundo de Un jugador siempre puedes usarlo; en un servidor requiere permisos de operador. Mira [[guide:commands|Órdenes]].

El modo de cada jugador se guarda con él. El modo elegido para el mundo es aquel en el que empiezan los jugadores nuevos.

## Dificultad

La dificultad pertenece al mundo y se aplica a todos los que están en él. Cambia con qué fuerza golpean las criaturas hostiles y si existen siquiera. Normal es la predeterminada.

| Dificultad | Qué hace |
|---|---|
| Pacífico | Sin criaturas hostiles. Las que ya estaban en el mundo desaparecen. La Madre de las Brasas nunca despierta. |
| Fácil | Un golpe de *d* hace la mitad más 1, redondeando hacia abajo, y nunca más que *d*. |
| Normal | Los golpes hacen todo su daño. |
| Difícil | Los golpes hacen la mitad más, redondeando hacia abajo. |

En qué quedan los golpes de algunos hostiles, en puntos de salud (tienes 20):

{{table game-modes.blows | Criatura | Fácil | Normal | Difícil}}

Los hostiles también golpean más fuerte cuanto más bajas: mira [[guide:depths|Las profundidades]]. La armadura reduce estos golpes (mira [[page:armour|Armadura]]). La dificultad no cambia caídas, fuego, ahogamiento ni hambre.

Cámbiala con **/difficulty peaceful**, **easy**, **normal** o **hard**. En Pacífico, los hostiles desaparecen en el siguiente instante.

## Tipos de mundo

| Tipo | Cómo es el mundo |
|---|---|
| Normal | Continentes, mares y todos los biomas a su tamaño habitual. |
| Biomas grandes | Biomas el doble de grandes, y los continentes con ellos. |
| Archipiélago | Islas repartidas por un mar extenso. |
| Bioma único | Un solo bioma en todas partes. |

Mira [[page:biomes|los biomas]] para conocer cada uno.

El cuadro Nuevo mundo ofrece Normal, Biomas grandes y Archipiélago. Un mundo de bioma único lo crea un servidor dedicado al generar su mundo:

**rustcraft-server --world-type single-biome --biome desert**

El bioma se nombra por su clave, como **plains**, **jungle** o **ice_spikes**. Las opciones **--world-type**, **--game-mode** y **--difficulty** del servidor solo se aplican al mundo que crea: un mundo existente conserva los suyos. Mira [[guide:multiplayer|Multijugador]].

El campo de semilla del cuadro Nuevo mundo acepta un número de 0 a 4294967295; si se deja vacío, la semilla es aleatoria.

## Ver también

- [[guide:first-day|Tu primer día]] en Supervivencia
- [[guide:health|Salud y hambre]]
- [[guide:controls|Controles]]

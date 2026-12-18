# El modo Arquitecto

El modo Arquitecto moldea el mundo a grandes trazos: un suelo, un muro, una caja de piedra, una cúpula de cristal, un hueco en una colina, un edificio copiado y colocado más allá. Es para **operadores** en **Creativo**: en Un jugador, ese eres tú. Pulsa **Tab** para activarlo y desactivarlo; un panel arriba a la izquierda muestra sus ajustes y sus teclas.

Mientras está activo, los botones del ratón dibujan en lugar de romper y colocar, y alcanza muy lejos: unos 128 bloques.

## Dibujar una caja

- **Clic derecho dos veces** construye. El primer clic empieza en la cara a la que apuntas; mueve la mira y la caja crece sobre el plano de esa cara, en verde; el segundo clic la coloca con el bloque que llevas en la mano.
- **Clic izquierdo dos veces** talla, en rojo: los bloques de la caja pasan a ser aire.
- **Alt y dos clics** seleccionan, en azul, sin cambiar nada.
- Entre los dos clics, la **rueda** engrosa la caja: hacia arriba levanta una construcción o ahonda un tallado, hacia abajo hace lo contrario. Con **Ctrl** avanza 8 bloques por paso.
- El otro botón descarta el dibujo.

Bajo la mira aparecen el tamaño de la caja y su número de bloques mientras dibujas. Una edición admite como máximo 2 097 152 bloques: una caja más grande se muestra en rojo y se rechaza.

## La selección

La última caja dibujada es la selección, perfilada en azul. Apunta a uno de sus lados y gira la rueda: ese lado se empuja hacia fuera o se tira hacia dentro, y una cruz lo marca. Luego, con **Alt** y una letra:

- **Alt+F** la rellena con el bloque en mano, **Alt+D** (o **Supr**) la vacía.
- **Alt+R** reemplaza, dentro de ella, cada bloque igual al que apuntas por el bloque en mano, o por aire si tienes la mano vacía.
- **Alt+C** la copia, **Alt+X** la corta, **Alt+V** la pega: la copia sigue tu mira en naranja, la rueda la gira un cuarto de vuelta cada vez, un clic derecho la coloca tantas veces como quieras, y un clic izquierdo termina el pegado.
- **Alt+E** la apila: sus copias se alinean hacia donde miras, la rueda las cuenta (hasta 64) y un clic derecho las coloca. Un muro más largo, una torre más alta, una hilera de pilares.
- **Alt+Q** descarta la selección.

Las letras son las que imprime tu teclado: en un teclado AZERTY, **Alt+Z** es la tecla marcada con Z.

## Formas, rellenos y máscaras

- **Alt+S** cambia la forma dibujada en la caja: una caja, un cilindro vertical o una esfera. El dibujo muestra sus anillos.
- **Alt+H** cambia el relleno: macizo, hueco (una cáscara de un bloque de grosor), paredes (sin suelo ni techo) o aristas (un armazón).
- **Alt+M** cambia la máscara: sobre todo, solo en el aire (lo que ya existe se queda), o solo sobre bloques (el aire sigue siendo aire: una colina revestida de otra piedra).
- **Alt+B** mezcla al azar todos los bloques de tu barra rápida, para un suelo de piedra y grava o un muro de ladrillos gastados.
- **Alt+A** elige si un pegado coloca también su aire, vaciando lo que cubre (una copia exacta, por defecto), o deja lo que ya hay.

Tallar y vaciar respetan la forma, pero siempre vacían todo su interior.

## Planos

Un plano es una construcción guardada en un archivo propio, que puedes colocar en cualquier otro mundo: otro de tus mundos o un servidor donde seas operador.

- Selecciona la construcción (**Alt** y dos clics) y luego **Alt+P** abre tus planos. Escribe un nombre y pulsa **Intro**: la selección se guarda tal cual, con los bloques orientados como están y el aire incluido. El portapapeles no cambia.
- En otro mundo, **Alt+P** y luego **Colocar** junto a un plano: sigue tu mira en naranja como al pegar, la rueda lo gira y un clic derecho lo coloca tantas veces como quieras. **Alt+Z** lo deshace.
- Un plano es un archivo de la carpeta *blueprints* de la carpeta del juego, con su nombre como nombre de archivo: cópialo para compartirlo con un amigo, que lo pondrá en la suya. También sirve como mapa guardado, que un pack puede colocar desde su carpeta *maps*.
- Los bloques que no existen en el mundo donde lo colocas (los de un pack que le falta) se dejan vacíos, y el juego los nombra. Los cofres se colocan vacíos y solo se conservan los bloques.

**Eliminar** pide confirmación antes de borrar un plano para siempre.

## Deshacer y rehacer

**Alt+Z** deshace tu última edición y **Alt+Y** la rehace. El servidor guarda tus últimas 32 ediciones mientras permaneces en el mundo; cada operador deshace solo las suyas. Una edición grande tarda unos segundos en colocarse: el panel muestra cuánto lleva y tus siguientes órdenes esperan su turno.

## En el chat

- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape]* rellena la caja entre dos esquinas: *~* marca tu propia posición y *~3* tres bloques desde ella. *air* la vacía. Ejemplo: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- */undo* y */redo* deshacen y rehacen, igual que **Alt+Z** y **Alt+Y**.

Mira las [[guide:commands|órdenes]] para conocer las demás.

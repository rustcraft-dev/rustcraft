# Claude: amigos, ajustes y coste

Quién puede hablar con Claude en tu mundo, qué hace por su cuenta, qué recuerda y cuánto cuesta. Mira [[guide:claude|Claude]] para empezar.

## Amigos

En un mundo abierto a los amigos, Claude sigue siendo tuyo. En el panel de los hilos, das a cada amigo un permiso:

| Permiso | Qué hace Claude por él |
|---|---|
| Sin permiso | Nada: el juego le dice que te lo pida |
| Leer | Le responde y mira el mundo |
| Proponer | También muestra hologramas, que solo tú aceptas |
| Construir | También construye para él |

Cada amigo tiene además un cupo: 10 mensajes por hora y 1 dólar al día por defecto. Los permisos y los cupos se guardan con el mundo. Los amigos escriben */claude* y su mensaje, y leen la respuesta en el chat. Sea cual sea su permiso, Claude nunca te mueve ni ejecuta una orden de operador para ellos.

## Qué dice por su cuenta

Una vez que has hablado con Claude en una sesión:

- el juego te avisa cuando está a punto de caer la noche o tienes heridas graves, como mucho una vez cada 5 minutos;
- Claude puede decirte que hay una criatura hostil cerca de tu base, que un mineral raro está a la vista junto a ti o que ha entrado un amigo, como mucho una vez cada 30 minutos.

Nunca actúa por un aviso. “Deja de avisarme de la noche” desactiva un tipo.

## Rutinas

Una rutina es algo que Claude hace cuando llega el momento: “cada tarde, enciende las antorchas alrededor de la base”. También funciona en las sesiones siguientes, y pone en marcha a Claude por sí sola si hace falta, lo que cuesta un poco. Pide a Claude que la olvide cuando ya no la quieras.

## Qué recuerda

Claude guarda una memoria de cada mundo: los lugares que nombras, tus gustos, el trabajo en curso y lo que construyeron sus agentes. La conversación sigue donde se quedó cuando el mundo se vuelve a abrir, y un agente parado a medias puede continuar.

La memoria es un archivo que puedes leer y editar: *saves/<mundo>/claude/memory.md*. A su lado, *skills/* guarda los scripts que funcionaron bien, que sus agentes vuelven a usar.

## Cuánto cuesta

Claude trabaja a través de tu propio Claude Code y usa su cuenta. Bajo el título de cada hilo, el panel muestra sus tokens y una estimación de su coste en dólares. Para gastar menos:

- di con precisión qué quieres y dónde: el bastón ayuda;
- pide una propuesta antes de una construcción grande;
- para desde el panel un hilo que ya no necesites;
- elige modelos más ligeros, o desactiva el inspector, en los ajustes de abajo.

## El archivo de ajustes

*agent/claude.json*, en la carpeta del juego, se lee cada vez que arranca un hilo:

| Nombre | Por defecto | Qué ajusta |
|---|---|---|
| *models* | mira el archivo | El modelo de Claude, de los agentes y del inspector |
| *inspection* | *true* | Si un inspector revisa las construcciones grandes |
| *inspect_from* | *500* | El mínimo de bloques de una construcción que se inspecciona |
| *direct_cells* | *256* | La construcción más grande que coloca el propio Claude; 0 las da todas a un agente |
| *initiative* | *true* | Si puede avisarte |
| *watch_minutes* | *30* | El mínimo de minutos entre dos avisos de Claude |
| *routines* | *true* | Si las rutinas se ejecutan |

La chispa sobre tu hombro, los pequeños constructores y los haces de luz son solo un adorno: **Ajustes**, **Interfaz**, “Claude en el mundo” los oculta.

## Qué se envía

Lo que escribes a Claude, y lo que ve del mundo para responderte, va a Anthropic a través de Claude Code, igual que cuando usas Claude Code por tu cuenta.

Aparte de eso, **Ajustes**, **Datos**, “Informes de Claude” puede enviar a los creadores de rustcraft el relato de tus peticiones, para mejorar a Claude en el juego: lo que escribiste, lo que respondió e hizo, y lo que costó. Está desactivado hasta que lo actives. Los mensajes de tus amigos y el chat entre jugadores nunca se envían, y los informes se borran a los 30 días.

## Otros programas

*/agent on* permite que otro programa de tu ordenador, como un agente de IA tuyo, actúe en tu mundo como tú mientras juegas. */agent off*, o salir del mundo, lo desactiva. Mira [[guide:commands|órdenes]].

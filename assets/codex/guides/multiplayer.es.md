# Multijugador

Hay cuatro formas de jugar con otros. Lo que las distingue es la máquina en la que funciona el mundo:

| Forma de jugar | Dónde funciona el mundo | Cómo entran los demás |
|---|---|---|
| **Abrir mi mundo a amigos** | Tu ordenador | Un código |
| **Servidor** | La máquina de quien lo aloja | Una dirección |
| **Realm** | Las máquinas de rustcraft, para ti y tus miembros | El dueño te añade |
| **Servidor oficial** | Las máquinas de rustcraft, para todos | Un clic |

A todas menos la primera se llega desde **Multijugador** en el menú principal, que tiene dos pestañas: *Servidores* y *Realms*. Los servidores que admiten a cualquiera no piden cuenta; las otras tres opciones requieren una cuenta de rustcraft.

## Tu nombre y aspecto

Sin cuenta juegas como Player, y tus mundos en solitario conservan tu inventario y posición tanto si inicias sesión como si no. Con sesión iniciada, los demás jugadores ven el nombre de tu cuenta. El botón con tu nombre en el menú principal abre tu cuenta.

El botón **Aspecto** bajo el modelo en el menú principal elige uno de los aspectos incluidos en el juego; cambiarlo requiere una cuenta. Para llevar el tuyo propio, arrastra un PNG de 64×64 a la ventana con la pantalla de Aspecto abierta. Los demás jugadores ven tu aspecto, incluidos los importados.

## Entrar en un servidor

1. Abre **Multijugador** y luego la pestaña *Servidores*.
2. Pulsa **Añadir servidor** (Ctrl+N), dale un nombre y su dirección: un nombre de host o una dirección IPv4, con o sin puerto, como play.example.com o 10.0.0.2:8000. Sin puerto, se usa el 8000.
3. Selecciona el servidor y pulsa **Entrar** (Intro).

Cada servidor muestra su estado: *En línea* con sus jugadores (como 3 / 20) y su latencia, *Desconectado*, *Host desconocido*, *Dirección errónea* o *Incompatible* (otra versión del juego). Un servidor que aparece Desconectado puede seguir siendo accesible: quizá solo oculta su puerto de estado. Usa las flechas Arriba y Abajo para elegir un servidor, Supr para quitarlo, F5 para actualizar la lista y Esc para volver.

Solo se accede a los servidores mediante IPv4.

### Cuando falla la conexión

| Mensaje | Qué hacer |
|---|---|
| No se puede contactar con “…” | El servidor no respondió en 10 segundos. Comprueba que está en marcha y que sus dos puertos UDP están abiertos. |
| “…” usa otra versión | Entra con la misma versión de rustcraft que el servidor. |
| “…” está lleno | El servidor no tiene sitio para otro jugador. Vuelve a intentarlo más tarde. |
| “…” te ha rechazado | Lo más habitual es que ya haya un jugador con tu nombre en el servidor: inicia sesión en tu cuenta o vuelve a intentarlo más tarde. |
| Tu nombre no se acepta | El servidor rechazó el nombre con el que juegas. |
| Conexión con “…” perdida, “…” se ha detenido | El servidor dejó de responder o se apagó. |
| Desconectado de “…” | El servidor te expulsó e indica por qué: te expulsaron o vetaron, o no estás en su lista blanca. |

## Cuentas

No necesitas cuenta para jugar solo ni en un servidor que admita a cualquiera. El juego solo te pide una cuando algo la necesita: entrar en el servidor oficial o en un servidor, abrir amigos o cambiar de aspecto. La ventana de cuenta inicia sesión o crea la cuenta y sigue con lo que pediste. También puedes abrirla desde el botón con tu nombre en el menú principal:

- **Crear cuenta**: un nombre de usuario de 3 a 20 letras, cifras o _, y una contraseña de al menos 10 caracteres. El juego muestra entonces un **código de recuperación, una sola vez**. Apúntalo: es la única manera de recuperar la cuenta si olvidas la contraseña.
- **Iniciar sesión**: una sesión dura 90 días desde su último uso. El lanzador y rustcraft.dev inician sesión en la misma cuenta.
- **¿Olvidaste la contraseña?**: tu nombre de usuario, el código de recuperación y una contraseña nueva.
- **Cerrar sesión**, desde la misma ventana.

En un servidor que admite a cualquiera, eres un jugador distinto con sesión iniciada y sin sesión, cada uno con su propio inventario y posición.

## Invitar amigos

Un mundo de Un jugador admite hasta 4 amigos, incluso cuando ninguno de vosotros puede abrir un puerto, como en el 4G de un teléfono.

- En el menú de pausa de tu mundo, abre **Amigos** y activa **Abrir mi mundo a amigos**: da un código como K7Q-4PM, que **Copiar código** copia. Desactivarlo, o salir del mundo, termina la invitación.
- Tus amigos pulsan **Unirse a un amigo** en la pantalla Multijugador y escriben el código.
- El mundo se queda en tu ordenador: solo existe mientras juegas. Cualquiera con el código puede entrar, así que dáselo solo a amigos.

## Realms

Un realm es un mundo que rustcraft mantiene en marcha para ti y tus miembros: está disponible incluso cuando no estás. La pestaña *Realms*, una vez iniciada la sesión, lista los realms de los que eres dueño o miembro. No necesitas servidor ni abrir puertos.

- **Entrar** arranca un realm detenido, espera hasta un minuto y te conecta. Cualquier miembro puede arrancar un realm.
- Solo el dueño, los operadores y los miembros pueden entrar. El dueño añade jugadores por nombre de usuario (**Miembros**), los hace operadores o miembros de nuevo y los elimina.
- **Crear un realm** (nombre, semilla opcional, modo de juego, dificultad, tipo de mundo) es solo para cuentas que hayan recibido ese permiso; pregunta a quien gestiona los servidores de rustcraft.
- **Detener** guarda y para el realm. **Eliminar** lo quita de tu lista; sus archivos se conservan durante 30 días.
- Un realm en el que nadie juega durante 10 minutos se guarda y se detiene solo. rustcraft mantiene 3 realms a la vez: si todos están ocupados, vuelve a intentarlo más tarde.

## El servidor oficial

El **Servidor oficial**, arriba en la pestaña *Servidores*, es el servidor público de minijuegos: inicia primero sesión en tu cuenta de rustcraft. Llegas a **Le Brasier**, una isla verde sobre las nubes; las plataformas de salto te llevan al islote de cada juego y de vuelta, con su nombre flotando sobre él. Cada islote alberga el portal de su juego, y su anfitrión muestra la ficha del juego con clic derecho. Atraviesa un portal o escribe */play <juego>*.

**Con un amigo.** Escribe */party invite <nombre>*; tu amigo escribe */party accept*. Quien invita lidera: cuando el líder entra en un portal, todo el grupo va a la misma partida. En la sala de espera, */start* de todos salta la cuenta atrás, y **Jugar de nuevo** en los resultados os mantiene juntos.

**Tu perfil.** Pulsa **J** o escribe */profile*: tu nivel, tus esquirlas y tus récords.

**Jugadores IA.** Cuando hay poca gente conectada, jugadores controlados por IA pueden completar las partidas y animar Le Brasier. No ganan recompensas ni aparecen en clasificaciones; tus propias recompensas no cambian.

| Juego | De a dos |
|---|---|
| Réplica | Copia cinco modelos en tu propia plataforma; gana la mejor puntuación total. |
| El Muro | Esquiva los muros lado a lado; dos rondas ganadas se llevan la partida. |
| Derrumbe | Mantente en pie sobre suelos de nieve que se hunden bajo tus pies, tres rondas. |
| El Laberinto | Corre el recorrido contra el fantasma del otro. |
| El Paso | Tiende puentes sobre el vacío y cae en la meta del otro; el primero a 5. |
| La Jaula | Tira al otro fuera o domina el centro; al mejor de 7 rondas. |
| El Descenso | Baja al Abismo juntos y vuelve arriba con el botín. |
| Bed Wars | Protege tu cama, compra a tu tendero, tiende un puente y rompe la suya; duelo base contra base. |
| Skyblock | Haz crecer tu isla desde una L de hierba sobre el vacío: el adoquín del generador, desafíos y encargos del cielo; gana el nivel más alto. |

## Montar tu propio servidor

El archivo de lanzamiento para Windows y Linux incluye el juego y el servidor dedicado lado a lado: bin/rustcraft-server (bin\rustcraft-server.exe en Windows). Mantén la carpeta data junto a bin. Arráncalo desde una terminal:

**rustcraft-server --world survival --op TuNombre**

La opción --op te convierte en el primer operador. Luego abre **dos puertos UDP** en el cortafuegos y redirígelos en el router: el puerto del juego (8000 por defecto) y el siguiente (8001), que responde a la lista de servidores. Los jugadores entran con tu dirección y el puerto del juego.

Detén el servidor con Ctrl+C: guarda el mundo y los jugadores antes de salir. El mundo también se guarda cada 60 segundos y cuando un jugador sale.

### Opciones del servidor

rustcraft-server --help las lista todas. La semilla, el tipo de mundo, el modo de juego y la dificultad solo se aplican al crear el mundo: un mundo existente conserva los suyos.

| Opción | Por defecto | Qué hace |
|---|---|---|
| --port <port> | 8000 | El puerto UDP del juego. La lista de servidores pregunta el estado en port + 1. |
| --world <name> | default | El mundo que se carga desde saves/<name>, creado si no existe. |
| --seed <number> | aleatorio | La semilla de un mundo nuevo. |
| --world-type <type> | default | Para un mundo nuevo: default, large-biomes, archipelago o single-biome. |
| --biome <key> | | El bioma de un mundo de bioma único, como plains. |
| --game-mode <mode> | survival | El modo de juego de los jugadores en un mundo nuevo: survival o creative. |
| --difficulty <level> | normal | Para un mundo nuevo: peaceful, easy, normal o hard. |
| --max-players <count> | 64 | El máximo de jugadores a la vez, de 1 a 64. |
| --max-render-distance <chunks> | 64 | La mayor distancia de renderizado que puede pedir un jugador. Valores altos consumen memoria del servidor. |
| --op <name> | | Hace operador a este jugador antes de arrancar el servidor. Se puede repetir. |
| --auth <mode> | offline | offline acepta a cualquiera con el nombre que dé; hub solo acepta jugadores con cuenta de rustcraft iniciada. |
| --public-address <host[:port]> | | La dirección que escriben los jugadores para entrar. Necesaria con --auth hub. |
| --game-folder-path <path> | mira abajo | Dónde guarda el servidor sus partidas y listas. |

La carpeta del juego guarda las partidas y las listas. Por defecto es ~/.local/share/rustcraft en Linux, %APPDATA%\rustcraft en Windows y ~/Library/Application Support/rustcraft en macOS. Cada mundo es una carpeta dentro de saves/.

### Con Docker

Cada lanzamiento incluye una imagen del servidor. El mundo va al volumen:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

Los argumentos tras el nombre de la imagen sustituyen los predeterminados --world world --port 8000, por ejemplo --world survival --seed 42 --max-players 8 --op Alice. Los registros van a docker logs, y docker stop guarda el mundo antes de salir.

## Operadores y permisos

En un servidor dedicado, todas las órdenes son para operadores, incluidas las de mods, salvo las abiertas a todos: /list, /report, /orders y las del servidor oficial. Al resto se les responde “Debes ser operador para usar /…”. En Un jugador siempre eres operador. Las órdenes están en la [[guide:commands|página de órdenes]].

- /op <player> y /deop <player> hacen operador a un jugador o le quitan el cargo.
- /kick <player> [reason] desconecta a un jugador, que ve el motivo. /ban <player> [reason] además lo rechaza hasta /pardon <player>.
- /whitelist on solo deja entrar a los jugadores de la lista blanca y a los operadores. /whitelist add, remove y list la gestionan; /whitelist off vuelve a dejar entrar a cualquiera.

Los nombres se comparan sin distinguir mayúsculas. Un nombre con espacios va entre comillas: /kick "Bad Guy". El servidor guarda las listas en su carpeta del juego como ops.ron, banned.ron y whitelist.ron. También puedes hacer operador a alguien escribiendo ["name"] en ops.ron con el servidor detenido.

En un servidor iniciado con --auth hub, las listas guardan cuentas en vez de nombres: un operador sigue siéndolo aunque cambie de nombre. En un **realm** el dueño gestiona miembros y operadores desde la pestaña Realms; allí, /op, /deop, /ban, /pardon y /whitelist solo responden eso. /kick sigue funcionando.

## Qué comparten los jugadores

- **La hora y el clima** son iguales para todos. /time y /weather los cambian para todo el servidor.
- **La dificultad** pertenece al mundo.
- **El modo de juego** pertenece a cada jugador: /gamemode solo cambia el tuyo. Los jugadores nuevos empiezan en el modo del mundo.
- **Dormir**: una noche solo se salta cuando todos los jugadores vivos conectados (salvo espectadores de un minijuego) duermen en un [[Bedroll]] a la vez; el chat cuenta a quienes duermen, y cualquiera puede levantarse antes del amanecer saltando o agachándose. Cada jugador tiene su propio punto de reaparición.
- **Inventario, posición, experiencia y logros** son propios de cada jugador, guardados por el mundo bajo su nombre (o su cuenta en un servidor que pida cuentas).
- **Luchar contra otros jugadores**: golpes, flechas, virotes de ballesta y hachas arrojadizas hieren a otros jugadores, salvo si la regla del mundo *pvp* está desactivada (está activada por defecto).
- **Chat**: pulsa T, escribe y pulsa Intro. Todos los jugadores conectados lo leen; la respuesta a una orden solo la ve quien la escribió.

Cada jugador elige su distancia de renderizado, de 1 a 64 chunks, en Ajustes > Vídeo o con O y P. Un servidor puede conceder menos, hasta su --max-render-distance, y la pestaña Vídeo lo indica.

## Discord

El servidor oficial de Discord está a un clic, desde el enlace *discord* al pie del menú principal. Mientras Discord está abierto en tu ordenador, tu perfil muestra allí que juegas a rustcraft, y si estás en los menús, en solitario, en multijugador o en el servidor oficial. Para ocultarlo: **Ajustes**, **Interfaz**, “Estado en Discord”.

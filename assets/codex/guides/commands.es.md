# Órdenes

Las órdenes se escriben en el chat: pulsa **T**, o **/** para abrir el chat con la barra ya escrita. Mientras escribes, el chat sugiere nombres de órdenes, argumentos y nombres de objetos: acepta una sugerencia con **Tab** y muévete entre ellas con **Arriba** y **Abajo**. Una línea que ya sabe que es incorrecta muestra lo que respondería el servidor.

## Quién puede usarlas

- **En Un jugador** puedes ejecutar todas las órdenes.
- **En un servidor**, */list*, */report*, */orders* y las órdenes del servidor oficial (*/party*, */profile*, */workshop*) están abiertas a todo el mundo. Todas las demás, incluidas las añadidas por mods, son para **operadores**; el resto recibe “Debes ser operador para usar /…”. Mira [[guide:multiplayer|multijugador]] para serlo.
- La respuesta a una orden solo le llega a quien la escribió.

## Todas las órdenes

- */time set <dawn|day|noon|dusk|night|midnight|hours>*: salta hacia delante hasta la próxima vez que el reloj marque esa hora; */time add <hours>* deja pasar horas.
- */give <item> <count> [player]*: te da objetos, o se los da al jugador nombrado.
- */gamemode <survival|creative|adventure|spectator>*: cambia tu propio modo de juego.
- */spectator*: te cambia a espectador o te devuelve al modo que tenías.
- */gamerule <rule> [true|false]*: activa o desactiva una regla del mundo, o muestra su estado.
- */weather <clear|rain|thunder> [seconds]*: fija el clima.
- */difficulty <peaceful|easy|normal|hard>*: fija la dificultad del mundo.
- */locate <place>*: encuentra el bioma, aldea, mazmorra, naufragio, maravilla del mar o bioma de cueva más cercano.
- */tp <x> <y> <z>*: te lleva a esas coordenadas; */tp <player>* te lleva hasta un jugador.
- */giant <titan|wyrm|behemoth> [size]*: invoca un gigante delante de ti; */giant kill* abate al más cercano. Mira [[guide:giants|los gigantes]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*: rellena la caja entre dos esquinas con un bloque o *air*; */undo* y */redo* deshacen y rehacen tu última edición. Mira [[guide:architect|el modo Arquitecto]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: cambian bloques sin usar las manos (mira Construcción, más abajo).
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*: invoca criaturas; */kill <all|hostiles|animals|items|mob|id> [radius] [tame]* las elimina (mira Criaturas, más abajo).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: actúan sobre ti o sobre un jugador (mira Jugadores, más abajo).
- */explode*, */lightning*, */sound*, */title*: para montar espectáculo (mira abajo).
- */find <block> [radius]*: indica el bloque más cercano de un tipo, hasta a 128 bloques; */seed* dice la semilla del mundo.
- */agent <on|off>*: en Un jugador, permite que un programa de tu ordenador, un agente de IA como Claude Code, actúe en tu mundo como tú mientras juegas: ver dónde estás, leer bloques, construir, ejecutar órdenes, escribir en el chat. Cada construcción suya es una edición que */undo* deshace. Desactivado hasta que lo enciendes; */agent off* o salir del mundo lo desactiva.
- */claude <message>*: en un mundo tuyo, habla con Claude, que construye contigo, juega a tu lado o toma tus controles cuando se lo pides; a secas, */claude* abre sus hilos. Necesita Claude Code en tu ordenador. Mira [[guide:claude|Claude]].
- */list*: nombra a los jugadores conectados. Abierta a todos.
- */report <player> <reason>*: denuncia a un jugador ante los moderadores del servidor oficial. Abierta a todos.
- */bug [qué ha fallado]*: guarda lo que el ordenador sabe de un error que acabas de ver, para quien lo busque: la película del último minuto y, del lado del servidor (el tuyo, en un jugador), toda la partida desde que se abrió, que puede repetirse paso a paso. Va a *bug-reports/* de la carpeta del juego y no se envía a ninguna parte. Abierta a todos.
- */op <player>*, */deop <player>*: hace operador a un jugador, o le quita el cargo.
- */kick <player> [reason]*: desconecta a un jugador.
- */ban <player> [reason]*, */pardon <player>*: expulsa definitivamente a un jugador, o levanta el veto.
- */track lay <layout>*, */track lift [all]*, */track list*: tiende una vía de tren, la levanta o lista las vías; */train spawn <car>*, */train remove*, */train list*: pone un vagón en la vía más cercana, lo quita o lista los trenes. Mira [[guide:trains|los trenes]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <player>*: gestiona la lista blanca.
- */transfer <player> <host:port>*: envía a un jugador a otro servidor.
- */vehicle <spawn|save|anchor|remove|list> [name]*: bota un vehículo desde un plano delante de ti, guarda el más cercano como plano, lo fondea o suelta, lo quita o los lista. Mira [[guide:vehicles|los vehículos]].
- */station list*, */station tp <station>*, */station found <name> <low|polar|fixed>*, */station unlink <station>*: lista las estaciones orbitales, te lleva a una, funda una o suelta su Hilo. Mira [[guide:orbital-stations|las estaciones orbitales]].
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*, */disaster stop*, */disaster list*: invoca un desastre, lo detiene o dice cuál azota. Mira [[guide:disasters|los desastres]].
- */orders*, */orders take <number>*, */orders drop <number>*: los encargos del tablón de aldea más cercano. Abierta a todos. Mira [[guide:trading|el comercio]].
- */reload*: vuelve a leer los archivos de contenido: bloques, objetos, recetas, criaturas.
- */packs*: los packs del juego, cuáles tiene activos el mundo, sus versiones y el estado de sus mods; */modules*: los módulos oficiales activos y desactivados en el mundo, y su experiencia.
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*: escribe la caja entre las dos esquinas como mapa guardado, en *saved_maps/* de la carpeta del juego, para incluirlo en un pack.
- */party*, */profile*, */workshop*: en el servidor oficial (mira abajo).

Las palabras entre *<corchetes angulares>* son obligatorias; *[reason]* puede omitirse. *a|b* significa una de las palabras.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

La cantidad es obligatoria y debe ser un número entero mayor que 0. Los objetos van a ti, quien escribió la orden, o al jugador que nombres después: */give oak_log 64 Alice*. Lo que no cabe en tu inventario cae a tus pies, hasta 36 pilas más; todo lo que pase de ahí se pierde, y la respuesta dice cuánto.

### Nombres de objetos

El nombre de un objeto es su nombre en inglés en minúsculas, con guiones bajos por espacios: [[OakLog]] es *oak_log*, [[IronIngot]] es *iron_ingot*. No importan las mayúsculas, así que *OakLog* también funciona. El chat sugiere nombres mientras escribes.

Algunos objetos tienen un nombre de orden distinto del nombre que ves:

{{table commands.renamed | Objeto | Nombre de orden}}

Todos los objetos están en la [[page:items|página de objetos]].

## /time

*/time set day* (o *noon*) salta al próximo mediodía, */time set night* (o *midnight*) a la próxima medianoche, *dawn* y *dusk* a las 6 y las 18 horas; un número indica una hora del día: */time set 7.5*. */time add 3* deja pasar tres horas. La hora es la del lugar donde estás: en un mundo redondo cada lugar tiene la suya (mira [[guide:weather|día, noche y clima]]). El reloj nunca retrocede, y en un servidor la hora cambia para todos.

## /weather

*/weather clear*, */weather rain* o */weather thunder* activa ese clima durante lo que duraría por sí solo, o los segundos que digas (*/weather rain 600*), y luego el ciclo sigue con normalidad. Se aplica a todo el mundo.

## /gamemode

*/gamemode creative*, */gamemode survival* o */gamemode adventure* cambia solo tu propio modo de juego. No importan las mayúsculas. Salir de Creativo mientras vuelas te hace aterrizar. */spectator* te cambia a espectador, donde vuelas atravesando bloques sin ser visto y sin tocar nada; escrito de nuevo, te devuelve al modo que tenías. Mira [[guide:game-modes|modos de juego]].

## /gamerule

*/gamerule hunger false* desactiva una regla del mundo y *true* la vuelve a activar; */gamerule hunger* muestra su valor. Todas las reglas salvo *keep_inventory* están activas en un mundo nuevo, a menos que su panel de Reglas dijera otra cosa, y el mundo las guarda al salvarse.

- *hunger*: la comida baja. Desactivada, se mantiene llena.
- *natural_regen*: la salud se recupera sola. Desactivada, solo curan las pociones.
- *fall_damage*: las caídas hacen daño.
- *mob_spawning*: las criaturas aparecen solas. Desactivada, solo aparecen con huevos de aparición.
- *item_drops*: lo que se rompe o muere suelta sus objetos, y los muertos sueltan los suyos. Desactivada, nada suelta objetos y los muertos conservan su inventario.
- *keep_inventory*: desactivada por defecto. Activada, los muertos conservan su inventario y su experiencia; lo que se rompe o muere sigue soltando objetos: */gamerule keep_inventory true*.
- *daylight_cycle*: el día avanza. Desactivada, la hora del día se detiene.
- *weather*: el clima cambia solo. Desactivada, se queda como está.
- *pvp*: los jugadores pueden hacerse daño entre sí.
- *combat*: cómo luchan los jugadores con sus armas, *crossed* (espadas cruzadas, por defecto) o *classic*: */gamerule combat classic*. Classic mantiene las reglas antiguas: golpes apresurados, críticos de salto, un instante intocable tras cada golpe y un hacha que derriba escudos.
- *derailing*: un tren conducido demasiado rápido en una curva se sale de sus [[guide:trains|vías]] y rompe lo que encuentra. Desactivada, no descarrila.

Una regla por familia de movimientos, que los juegos de la red oficial ajustan para cada partida (sin encaramarse en un recorrido de parkour, nada que salve a un jugador echado de una arena):

- *sliding*: el deslizamiento, el salto largo al salir de él y la voltereta. Desactivada, Deslizarse / rodar no hace nada y una caída dura duele al instante.
- *mantling*: se sube automáticamente a un borde de uno o dos bloques de alto. Desactivada, te detiene.
- *wall_kicking*: Saltar en el aire contra una pared rebota en ella.
- *gliding*: las alas se abren. Desactivada, no se abren y un planeo las pliega.
- *flapping*: los poderes de las alas: los aleteos, la embestida de las [[StormWings]], suspenderse con las [[VeilWings]] y los aletazos de un guiverno montado. Desactivada, las alas solo planean y el guiverno planea hacia abajo.
- *grappling*: el garfio de un gancho de cadena o de un amarre de luz se engancha. Desactivada, no se lanza y una cadena tendida se suelta.
- *ziplining*: los jugadores se cuelgan de las tirolinas. Desactivada, no se coge el cable y quien va colgado se suelta.
- *bouncing*: las setas saltarinas te lanzan hacia arriba. Desactivada, sus sombreros solo amortiguan la caída.
- *blinking*: las runas de éter (paso de éter, columna ascendente y puente de éter). Desactivada, no se lanza ninguna runa; una columna o un puente ya lanzados siguen su curso.
- *climbing*: los [[IceAxe|piolets]] se clavan en las paredes. Desactivada, no se clavan y quien escala se suelta.
- *air_jumping*: la [[GustAnklet]] da un salto extra en el aire. Desactivada, pulsar Saltar en el aire no lo hace.
- *rocketing*: las [[RocketBoots]] empujan al mantener Saltar en el aire. Desactivada, no empujan nada.
- *slow_falling*: la [[DownCape]] frena una caída al mantener Saltar. Desactivada, no frena nada.
- *charged_jumping*: las [[SpringSoles]] cargan un salto al mantener Agacharse en el suelo y aumentan el rebote. Desactivada, el salto es normal.
- *slamming*: los [[AnvilHeels]] caen en impacto al pulsar Agacharse en el aire. Desactivada, no lo hacen.
- *gusting*: el [[GustBellows]] sopla al pulsar la tecla de accesorio. Desactivada, no sopla nada.
- *dashing*: el [[DashBracer]] embiste al pulsar la tecla de accesorio. Desactivada, no lo hace.
- *jetpacking*: el [[Jetpack|jetpack]] empuja y frena donde pesas poco. Desactivada, no empuja nada.
- *magnetising*: las [[MagneticBoots|botas magnéticas]] te sujetan a lo que tocas a la deriva. Desactivada, no se agarran y sueltan.
- *auto_stepping*: con controles táctiles, subes un bloque andando sin saltar. Desactivada, saltas.
- *finger_aiming*: con controles táctiles, se puede apuntar a los bloques con el dedo. Desactivada, todos apuntan con la mira.

## /difficulty

*/difficulty peaceful*, *easy*, *normal* o *hard* fija la dificultad del mundo. Pacífico elimina toda criatura hostil en el siguiente instante. Cómo cambia la dificultad el daño de los hostiles está en la [[guide:combat|página de combate]].

## /locate

*/locate* encuentra el lugar más cercano de un tipo y responde con sus coordenadas y distancia, por ejemplo: “La aldea más cercana está en 412 -880, a 976 bloques”. Una búsqueda puede tardar un momento; la respuesta llega cuando acaba.

| Orden | Encuentra | Las coordenadas de |
|---|---|---|
| */locate biome <biome>* | Un bioma, en 4096 bloques | Una columna suya (X y Z) |
| */locate village* | Una aldea, en 4096 bloques | Su centro (X y Z) |
| */locate ruin* | Una ruina, en 2048 bloques | Su puerta (X, Y y Z) |
| */locate crypt* | Una cripta, en 2048 bloques | Su puerta (X, Y y Z) |
| */locate sanctuary* | Un santuario, en 2048 bloques | Su puerta (X, Y y Z) |
| */locate temple* | Un templo enterrado, en 4096 bloques | Su entrada (X, Y y Z) |
| */locate fortress* | Una fortaleza caída, en 4096 bloques | Su entrada (X, Y y Z) |
| */locate sunken_city* | Una ciudad sumergida, en 4096 bloques | Su entrada (X, Y y Z) |
| */locate shipwreck* | Un naufragio, en 2048 bloques | Su cofre (X, Y y Z) |
| */locate drowned_town* | Un pueblo hundido, en 4096 bloques | Su lugar (X, Y y Z) |
| */locate ship_graveyard* | Un cementerio de barcos, en 4096 bloques | Su lugar (X, Y y Z) |
| */locate blue_hole* | Un agujero azul, en 4096 bloques | Su lugar (X, Y y Z) |
| */locate barrier_reef* | Una barrera de coral, en 4096 bloques | Su lugar (X, Y y Z) |
| */locate sargasso_sea* | Un mar de los sargazos, en 4096 bloques | Su lugar (X, Y y Z) |
| */locate lush_caves* | Cuevas frondosas, en 2048 bloques | Un punto en ellas (X, Y y Z) |
| */locate crystal_caves* | Cuevas de cristal, en 2048 bloques | Un punto en ellas (X, Y y Z) |
| */locate basalt_galleries* | Galerías de basalto, en 2048 bloques | Un punto en ellas (X, Y y Z) |
| */locate limestone_halls* | Salas de caliza, en 2048 bloques | Un punto en ellas (X, Y y Z) |
| */locate glowworm_grottoes* | Grutas de luciérnagas, en 2048 bloques | Un punto en ellas (X, Y y Z) |

- Las cuevas frondosas, las cuevas de cristal y las galerías de basalto solo existen en mundos profundos.
- Un mundo creado sin aldeas ni mazmorras responde que no tiene ninguna.
- Las maravillas del mar solo existen en los mundos que tienen los nuevos mares. Mira [[guide:seas|mares e islas]].
- Mira [[guide:structures|estructuras]] para ver qué guardan las aldeas y mazmorras.

### Claves de biomas

*/locate biome* recibe la clave de un bioma, como */locate biome jungle*. Un bioma añadido por un mod se escribe con su espacio de nombres, como *mymod:name*; los del juego base también admiten *rustcraft:jungle*.

{{table commands.biomes | Bioma | Clave}}

## /tp

*/tp 412 70 -880* te lleva allí, con los pies a altura 70: un número entero en X o Z es el centro del bloque. Una coordenada escrita *~* es tu posición actual, y *~10* o *~-10* tantos bloques desde ella: */tp ~ ~50 ~* te eleva 50 bloques. Elige una altura sobre el suelo, o aparecerás enterrado; las coordenadas que responde */locate* son un buen comienzo.

*/tp Alice* te lleva donde esté Alice, incluso a una pared si camina sobre una; un nombre con espacios va entre comillas: */tp "Bad Guy"*.

## Construcción

Estas órdenes cambian bloques igual que el [[guide:architect|modo Arquitecto]], sin sus herramientas: cada una es una edición que */undo* deshace. Las coordenadas admiten *~*, igual que en */tp*.

- */fill 0 64 0 10 70 10 stone hollow*: tras el bloque, en este orden y cada opción si la quieres, las celdas rellenadas (*solid*, *hollow*, *walls*, *outline*), la forma (*cuboid*, *cylinder*, *sphere*) y las celdas que pueden cambiar (*all*, *empty* para las vacías, *blocks* para las ocupadas).
- */setblock ~ ~ ~5 oak_door@south*: coloca un bloque; una puerta o una cama salen enteras.
- */replace 0 64 0 10 70 10 stone glass*: cambia cada bloque de un tipo por otro dentro de una caja; *air* vale en ambos lados.
- */copy 0 64 0 10 70 10*, y luego */paste 40 64 0 90 skip_air*: copia una caja y la coloca con su esquina inferior allí, girada 90, 180 o 270 grados, omitiendo las celdas vacías si dices *skip_air*. */cut* copia y luego vacía.
- */stack 0 64 0 10 70 10 east 3*: repite una caja tres veces hacia *north*, *south*, *east*, *west*, *up* o *down*.
- */blueprint save hut 0 64 0 10 70 10* guarda una caja en tu carpeta del juego, */blueprint load hut* la copia lista para */paste* en cualquier mundo, y */blueprint list* los lista.

Un bloque se nombra como en */give*, con su orientación tras una *@* si tiene: *oak_stairs@north*. Varios separados por comas hacen una mezcla: *stone,stone,cobblestone* es dos tercios piedra.

## Criaturas

- */summon sheep*: una oveja donde apuntas, o justo delante. */summon wolf 3 ~ ~ ~10 tame*: tres lobos domados diez bloques al sur. *baby* la hace cría y *still* la deja quieta donde está. Hasta 64 a la vez; los jefes aparecen a su manera, y los gigantes con */giant*.
- */kill hostiles*: elimina las criaturas hostiles en 64 bloques, o en el radio que indiques: */kill sheep 20*. *items* limpia lo que hay en el suelo. Jefes, monturas con jinete y criaturas domadas se quedan, y la respuesta indica cuántas se salvaron y por qué. Para eliminar también tus propias criaturas domadas, nombra su especie y añade *tame*: */kill wolf 8 tame*. Las de otros jugadores siempre se quedan. El id de una criatura, que Claude puede leer, elimina solo a esa.

## Jugadores

- */effect swiftness 60 2*: el efecto, sus segundos, su nivel y un jugador si no es para ti: */effect swiftness 60 2 Alice*. */effect clear* los quita todos.
- */heal*: devuelve toda la salud y la comida.
- */clear dirt*: te quita un objeto; */clear all* todo salvo los accesorios que llevas puestos.
- */enchant sharpness 3*: encanta el objeto en tu mano, a su nivel máximo si no pones ninguno.
- */spawnpoint*: volverás aquí al morir, hasta que duermas en una cama; */spawnpoint 0 64 0* para otro lugar.

## Para el espectáculo

- */explode ~ ~ ~20 6*: una explosión de esa potencia allí, 4 equivale a una TNT, 12 como máximo. */undo* no la repara.
- */lightning ~10 ~*: cae un rayo en el bloque más alto de una columna.
- */sound mob/sheep/cry1*: reproduce un sonido para los jugadores a tu alrededor, con volumen de 0 a 4 si quieres.
- */title Se abren las puertas | a medianoche*: muestra un título en cada pantalla y, tras la *|*, una línea debajo.

## En el servidor oficial

Están abiertas a todos y solo funcionan en el servidor oficial.

- */party invite Alex*: invita a Alex a tu grupo; Alex responde */party accept*. Quien invita lidera: cuando el líder toma un portal, todo el grupo entra en la misma partida. */party list* muestra el grupo, */party leave* sale de él y el líder puede usar */party kick* con un miembro.
- */profile*: abre tu perfil: tu nivel, tus esquirlas y tus récords.
- */workshop*: abre el Taller de cosméticos; */workshop buy <cosmetic>*, */workshop equip <cosmetic>* y */workshop unequip <kind>* hacen lo mismo desde el chat.

## /list

*/list* responde con los jugadores conectados, en orden alfabético: “2 jugadores conectados: Alex, Steve”. Cualquiera puede usarla.

## /report

En el servidor oficial, */report Alex insultos en el chat* envía una denuncia sobre Alex, que debe estar conectado, a sus moderadores; el motivo es obligatorio, hasta 200 caracteres. Cualquiera puede usarla, unas pocas veces por hora. En otros servidores responde que solo está disponible en el servidor oficial. En todo servidor, el chat admite como máximo 5 mensajes cada 10 segundos por jugador.

## Órdenes de operador

Gestionan quién puede jugar en un servidor dedicado.

- */op Alex*, */deop Alex*: hacen operador a Alex o le quitan el cargo.
- */kick Alex demasiado ruido*: desconecta a Alex, que ve “Te han expulsado del servidor: demasiado ruido”.
- */ban Alex vandalismo*: desconecta a Alex y lo rechaza a partir de entonces, con el motivo. */pardon Alex* levanta el veto.
- */whitelist on* y */whitelist off*: activada, solo los jugadores de la lista blanca y los operadores pueden entrar. */whitelist add Alex*, */whitelist remove Alex* y */whitelist list* la gestionan.

Los nombres se comparan sin distinguir mayúsculas. Salvo en */kick*, no hace falta que el jugador esté conectado. Un nombre con espacios va entre comillas: */ban "Bad Guy"*. En un reino, los miembros se gestionan desde la pestaña Reinos y solo funciona */kick*.

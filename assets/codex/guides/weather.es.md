# Día, noche y clima

Un día en rustcraft dura 20 minutos: 10 de noche y luego 10 de día. De vez en cuando el cielo se cubre para traer lluvia o tormenta eléctrica.

## El día

El ciclo empieza al anochecer:

| En el ciclo | Qué ocurre |
|---|---|
| 0 min | Anochecer: empieza la noche |
| 5 min | Medianoche |
| 10 min | Amanecer: empieza el día |
| 15 min | Mediodía |
| 20 min | Anochecer de nuevo |

Un mundo nuevo empieza 75 segundos después del amanecer, así que tu primer día te deja algo menos de 9 minutos antes de que oscurezca. Mira [[guide:first-day|tu primer día]].

En un mundo redondo, cada lugar tiene su propia hora del día, como en la Tierra real: cuando es mediodía donde estás, es medianoche en el otro lado del planeta, y el sol sale antes cuanto más al este vayas. La noche cae según la hora de cada lugar, para hostiles, camas, aldeanos y máquinas. Cerca de los polos el sol se mantiene bajo todo el día. Desde el espacio ves el lado diurno y el lado nocturno del planeta.

## Cuándo salen los hostiles

Un hostil necesita un punto oscuro para aparecer:

- a cielo abierto, solo de noche;
- bajo techo o bajo tierra, a cualquier hora del día;
- y nunca con una fuente de luz (una [[Torch]], un farol, una hoguera, un horno encendido, fuego, lava…) a menos de 8 bloques en cada eje.

De noche aparecen [[mob:Stumpling|Toconcillos]] sobre la hierba, y en los bosques la mitad son [[mob:Bramble|Zarzas]] en su lugar. Por encima de y 110, la mitad de las apariciones nocturnas son [[mob:GustOwl|Búhos de las ráfagas]]. Los [[mob:Drowner|Ahogadores]] no necesitan oscuridad: surgen de agua de al menos 3 bloques de profundidad, el doble de a menudo de noche. Al amanecer, los Toconcillos vuelven a hundirse en el suelo. Los demás hostiles permanecen hasta que los mates o te alejes mucho (96 bloques).

Seguir vivo desde el primer minuto de una noche hasta el amanecer te da *Aún aquí al alba*, pero no si pasaste la noche durmiendo.

## Dormir

Usa un [[Bedroll]] para fijarlo como punto de reaparición, a cualquier hora del día. Usado de noche, también te acuesta a dormir. Cuando todos los jugadores conectados duermen, la noche termina al instante y sale el sol.

{{recipe Bedroll}}

Lana de cualquier color hace un petate de ese color.

## Clima

Un mundo nuevo empieza despejado. Luego el clima cambia por sí solo:

| Clima | Dura | Viene después |
|---|---|---|
| Despejado | 10 a 100 min | Lluvia (2 de cada 3) o tormenta eléctrica (1 de cada 3) |
| Lluvia | 5 a 15 min | Despejado |
| Tormenta eléctrica | 5 a 15 min | Despejado |

### Rayos

Durante una tormenta eléctrica cae un rayo cada 3 a 15 segundos, a entre 16 y 160 bloques de un jugador. Se ve y se oye hasta a 1500 bloques. El rayo es sobre todo vista y sonido: no prende fuego a nada. Pero busca a quien planea con las [[Elytra]] a cielo abierto, uno de cada cuatro rayos: la descarga quema dos corazones y, si sobrevives, tus alas salen convertidas en las [[StormWings]], cargadas del todo. Una tormenta carga las Alas de Tormenta que llevas puestas, enteras en ocho segundos.

### Lluvia y nieve

{{table weather.precipitation | Cae nieve en lugar de lluvia en {biomes}. | No cae nada en {biomes}. | En todo lo demás llueve, y la lluvia pasa a ser nieve por encima de y 122 aproximadamente, en las cumbres altas. | y}}

La lluvia y la nieve son solo el aspecto del clima. Sus efectos son iguales en todos los biomas, desiertos incluidos, dondequiera que un bloque no tenga nada salvo cielo encima.

### En el mar

El oleaje de mar abierto crece con el clima: suave con el cielo despejado, más alto con lluvia, hasta un bloque y medio en una tormenta eléctrica. El viento también refresca, y los barcos cabecean y se balancean con fuerza, pero siguen respondiendo al timón. Cerca de la orilla el agua está más tranquila. Mira [[guide:seas|mares e islas]].

### Qué hace la lluvia

A cielo abierto, mientras llueve o hay tormenta:

- apaga a un jugador en llamas, salvo que siga en la lava;
- apaga bloques de fuego;
- riega los cultivos, que crecen el doble de rápido, igual que con agua a menos de 4 bloques. Ambas cosas juntas no los aceleran más. Mira [[guide:farming|agricultura]];
- mata a las [[mob:Cinderling|Pavesas]], que entonces no sueltan nada;
- llena una [[RainCistern]]. Usa un [[Bucket]] en una llena para obtener un [[WaterBucket]]: agua incluso donde no hay cerca;
- apaga una [[Campfire]]. Vuélvela a encender con una antorcha, un [[Flint]] o [[FlintAndSteel]].

## Órdenes

En un servidor requieren ser operador; en un mundo de Un jugador siempre puedes usarlas. Mira [[guide:commands|órdenes]].

| Orden | Qué hace |
|---|---|
| /time set day | Adelanta el reloj al próximo mediodía |
| /time set night | Adelanta el reloj a la próxima medianoche |
| /weather clear | Despeja el cielo |
| /weather rain | Inicia la lluvia |
| /weather thunder | Inicia una tormenta eléctrica |

El reloj solo avanza. Un clima fijado por orden dura tanto como uno natural de su tipo.

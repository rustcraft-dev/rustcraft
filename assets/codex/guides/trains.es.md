# Trenes

Un ferrocarril propio, sobre vías que se curvan: tiende la línea, coloca una locomotora y sus vagones, enciende el hogar y conduce. Todo el mundo a bordo camina, se sienta, duerme y cocina mientras pasa el paisaje. Los trenes no tienen nada que ver con los [[Rail|raíles]] y las vagonetas, que siguen funcionando como siempre.

## En cinco minutos

- Fabrica un [[TrackLayer|tendedor de vías]] y lleva [[Rail|raíles]] en el inventario.
- Con el tendedor de vías en la mano, haz clic derecho en el suelo donde empieza la línea, avanza, haz clic derecho adonde debe ir, y así sucesivamente.
- Coloca una [[LocomotiveCrate|locomotora]] en la vía mirando hacia donde debe partir, y luego un [[CoachCrate|vagón de pasajeros]] pegado detrás. Se enganchan solos.
- Haz clic derecho en la [[SteamBoiler|caldera]] con carbón en la mano unas cuantas veces.
- Haz clic derecho en el [[VehicleHelm|puesto de mando]] de la cabina para sentarte, y empuja hacia delante.

## Tender la vía

{{recipe TrackLayer}}

- **Clic derecho** fija el inicio. Cada clic derecho siguiente tiende la vía hasta donde apuntas, en un arco que sale de la vía anterior sin ángulo brusco. Lo ves antes de tenderlo: verde si se puede tender, rojo si no, y la línea sobre la barra rápida dice por qué.
- **Clic izquierdo** descarta el inicio. Haz clic derecho cerca del extremo de una vía para continuar desde ahí. Apunta al extremo de otra vía para unirte a ella: así se cierra un bucle.
- **Agachado y clic derecho** levanta el tramo al que apuntas y devuelve sus raíles. Una vía bajo un tren permanece.
- Un raíl tiende dos bloques de vía. En Creativo no cuesta nada.
- Un tramo sube un 4 % como máximo, es decir, 4 bloques cada 100, y una curva tiene un radio mínimo de 24 bloques. Apunta más lejos para una curva más amplia.
- El terreno se prepara solo bajo la vía: se excava en una colina, se rellena sobre un hoyo o se salva con un puente y sus pilares sobre un valle o el agua. No cuesta nada y no salen bloques de ello. Los cofres y otros bloques con contenido se quedan donde están: quítalos tú mismo, porque un tren se detiene ante ellos.

## Los vagones

- [[LocomotiveCrate]]: una caldera y una cabina con su puesto de mando.
- [[CoachCrate]]: asientos a lo largo de un pasillo.
- [[SleepingCarCrate]]: camas y un horno.
- [[FreightCarCrate]]: cofres.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Coloca una caja en una vía con sitio para todo el vagón. Dos vagones que se encuentran despacio se enganchan, y puedes pasar de uno a otro por las puertas de sus extremos. Haz clic derecho en un [[Coupler|enganche]] con la mano vacía para soltar los vagones detrás de él.

Un vagón está hecho de bloques normales: rómpelos, coloca otros, píntalo entero. Cofres, barriles, hornos y camas funcionan a bordo mientras circula. Pasas la noche durmiendo en una cama a bordo, pero no reapareces en ella tras morir: para entonces estará muy lejos.

### Construir el tuyo

- Pon un [[Bogie|bogie]] en una vía: ya es un vagón de un bloque de largo. Construye sobre él y alrededor.
- Pon un segundo bogie en línea con el primero, unos bloques más allá: ahora el vagón toma las curvas con ambos, como un vagón largo.
- Un [[Coupler|enganche]] en cada extremo, alineado con los bogies, le permite unirse a un tren.
- Con una [[SteamBoiler|caldera]] y un [[VehicleHelm|puesto de mando]], es una locomotora.
- Mantenlo en cinco bloques de ancho como máximo, o rozará contra los túneles.

## Conducir

- **Avanzar, retroceder**: un punto más o menos del regulador: cuatro hacia delante y dos hacia atrás.
- **Izquierda, derecha**: el camino a tomar en el próximo desvío.
- **Saltar**: frena mientras lo mantengas pulsado.
- **Agacharse**: el silbato.
- **Dejar el timón** (F): te levanta del asiento.

Cada punto del regulador es una velocidad, 6 bloques por segundo más que el anterior. El regulador se queda donde lo dejas: ajústalo, levántate y date un paseo por el tren. Frena solo ante el final de la vía, ante un bloque sobre ella y ante otros vagones. Sin nadie al mando, también frena para las curvas.

- **El fuego**: la caldera quema todo lo que quema un horno. La presión tarda unos veinte segundos en subir y cae cuando se apaga el fuego. Cuanto más tiras, antes se acaba el combustible.
- **La carga**: una caldera reparte su fuerza entre todos los vagones. Para un tren largo o una cuesta, pon dos.
- **Las curvas**: cuanto más cerrada es la curva, más despacio se toma: 24 bloques por segundo con radio 48, y 17 con radio 24. La línea sobre la barra rápida te avisa. Un cuarto más rápido que eso, con alguien al mando, el tren se sale de las vías.

## Fuera de las vías

Un tren que descarrila sigue avanzando por el terreno como puede y rompe lo que encuentra. Sus vagones siguen allí: haz clic derecho en cada uno con el tendedor de vías, cerca de una vía, para volver a ponerlo encima. La regla *derailing* desactiva los accidentes: */gamerule derailing false*.

## Órdenes

Para operadores: */track lay 100 left 60 90* tiende cien bloques rectos y luego un cuarto de círculo de radio 60 a la izquierda; */track lift* levanta el tramo más cercano; */train spawn locomotive* pone un vagón listo en la vía más cercana, y */train remove* quita el vagón más cercano.

module: rustcraft:magic
# Runas

Las runas de éter son tablillas de piedra talladas con un glifo luminoso. Lleva una en la casilla activa de accesorio del inventario y pulsa la tecla de accesorio (V) para lanzar su hechizo de paso: un paso por el aire, una columna de luz que te eleva o un puente de luz sobre el vacío. Una runa en la mano no hace nada: el botón derecho la pone en la casilla activa si está libre. Una runa es un accesorio: nunca se gasta, y reposa un instante antes de poder lanzarse de nuevo, como muestra su casilla junto a la barra rápida.

## Esquirlas de éter

Todas las runas, y el [[LightTether]], se fabrican con [[EtherShard|esquirlas de éter]]: cuatro [[CrystalShard|esquirlas de cristal]] alrededor de una [[Feather]] hacen dos. Las esquirlas de cristal salen del [[Glowcrystal]], en las cuevas de cristal.

{{recipe EtherShard}}

## Las tres runas

| Runa | Qué hace | Reposo |
|---|---|---|
| [[EtherStepRune]] | Te adelanta 5 bloques hacia donde miras, en un parpadeo | 1,2 s |
| [[RisingColumnRune]] | Alza una columna de luz a tus pies durante 6 segundos | 10 s |
| [[EtherBridgeRune]] | Tiende losas de luz bajo tus pies sobre el vacío durante 5 segundos | 8 s |

### Runa del paso de éter

{{recipe EtherStepRune}}

- Avanzas 5 bloques hacia donde miras, también arriba y abajo, conservando la velocidad que llevabas: un paso en plena caída sigue cayendo, un paso corriendo sigue corriendo.
- Se detiene antes de una pared y nunca atraviesa un portal. Frente a una pared no se lanza y no entra en reposo.
- Mantener la tecla la lanza una vez: vuelve a pulsarla para el siguiente paso.
- Un paso hacia abajo cuenta en la altura de tu caída; un paso hacia arriba no resta nada de ella.

### Runa de la columna ascendente

{{recipe RisingColumnRune}}

- La columna queda donde la lanzaste, de 2 bloques de radio y 20 de alto, durante 6 segundos, difuminándose hacia lo alto.
- Entrar en ella te eleva a unos 6 bloques por segundo. Agáchate para bajar despacio. Una caída dentro de ella nunca hace daño.
- Al planear dentro, te eleva como una térmica y devuelve a tus alas sus aleteos.
- Cualquiera puede subir en tu columna, no solo tú.

### Runa del puente de éter

{{recipe EtherBridgeRune}}

- Durante 5 segundos, allá donde camines sobre el vacío, aparece una losa de luz bajo tus pies a la altura desde la que lanzaste el puente: camina sobre un barranco y te sostiene.
- Cada losa se desvanece 3 segundos después de dejarla. Quédate encima y permanece.
- Un salto cae de vuelta sobre el puente; nunca se coloca una losa dentro de un bloque, solo en el aire.
- Las losas no se pueden minar ni recoger, y no se guardan al salvar el mundo.

## El amarre de luz

{{recipe LightTether}}

El [[ChainGrapple|gancho de cadena]] rehecho en luz. Se lleva en la casilla activa y se lanza y usa igual, con la tecla de accesorio (mira [[guide:controls|los controles]]), bajo las mismas reglas, pero su haz se agarra hasta a **28 bloques** de distancia, frente a los 18 de la cadena. Tira tan rápido como la cadena.

## Conviene saber

- La columna y el puente se alzan según el arriba del mundo: bajo el tirón de un [[GravityCrystal|cristal de gravedad]] no se lanzan y no entran en reposo. El paso de éter funciona sea cual sea la atracción.
- No se lanza ninguna runa mientras vuelas en Creativo.
- Los servidores y los juegos de la red oficial pueden desactivar las runas: la regla *blinking* de */gamerule*, en las [[guide:commands|órdenes]]. Una columna o un puente ya lanzados siguen su curso.

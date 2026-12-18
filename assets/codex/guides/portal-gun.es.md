module: rustcraft:portals
# Pistola de portales

La [[PortalGun|pistola de portales]] abre dos portales, uno azul y otro naranja: entra en uno y sales por el otro, conservando tu velocidad, y ves a través de ellos. El botón de ataque dispara el portal azul, y el botón de usar el naranja.

{{recipe PortalGun}}

## Dónde se abre un portal

Un portal mide 2 bloques de ancho y 3 de alto, en una pared, un suelo o un techo. Sus 6 celdas de pared deben ser bloques sólidos enteros (no vidrio, hojas ni placas antiportales), sin nada sólido en las 6 de delante. Un portal se cierra si su pared cambia. Volver a disparar un color mueve su portal.

## Disparos cercanos y lejanos

- **Cercano**: un bloque a menos de 128 bloques recibe el impacto al instante, donde apuntas.
- **Lejano**: más allá de 128 bloques el disparo sigue volando, de 0,4 a 4 segundos según la distancia, hasta lo que veas: una montaña en el horizonte, un planeta en el cielo, la Tierra vista desde una luna. Donde cae, un portal sin sitio en la cara golpeada se ajusta al suelo o pared más cercano en 8 bloques. El bloque al que apuntas queda perfilado hasta donde el mundo esté cargado a tu alrededor.
- Un disparo lejano que no abre ningún portal explica por qué sobre la barra rápida: ardió en el sol, no había sitio, el mundo allí no estaba listo, el lugar está protegido o la pistola no tenía carga.

## Cargas

En Supervivencia, cada disparo lejano gasta una carga de la pistola; los cercanos son gratis, y en Creativo lo son todos.

- La pistola guarda 8 cargas, mostradas en la barra bajo su icono y en su descripción. Una pistola recién hecha está vacía.
- Para cargarla, dispárala contra una [[Battery|batería]] al alcance de tu mano: la pistola se enchufa y toma tantas cargas como pague la energía de la batería, a 50 kJ por carga, sin abrir portal allí. Una batería llena carga una pistola vacía. Mira [[guide:electricity|electricidad]] para llenar baterías.
- Las cargas se quedan en la pistola vaya adonde vaya, y se guardan con ella.

## Entre mundos

Un portal puede estar en un mundo distinto del de su gemelo: en un planeta y en la Tierra, en la Luna y en los planetas de su cielo. A través de él ves ese mundo tal como está allí, su cielo, su sol y su noche, y lo atraviesas hacia él, bajo su peso y su aire. Las criaturas y objetos caídos también cruzan; los vehículos se detienen en el muro del portal. El terreno alrededor de tus portales sigue cargado mientras no estás.

## Conviene saber

- Un disparo lejano de un jugador que no es operador no abre portales a menos de 16 bloques del punto de inicio de un servidor.
- Una partida en la que los jugadores solo pueden construir en sus zonas limita también sus disparos lejanos a ellas.
- El alcance de los disparos lejanos lo fija la regla *portal_gun_reach* de */gamerule* (0, por defecto, sin límite; 128 solo disparos cercanos), en las [[guide:commands|órdenes]]. Los juegos de la red oficial mantienen la pistola de corto alcance salvo que el juego indique lo contrario.

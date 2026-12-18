# Minerales

Los minerales se reparten por la piedra (y por la [[Gloomrock]] debajo) en pequeños grupos y vetas rectas. Cada mineral tiene su propia franja de altura: el carbón, el cobre y el estaño son comunes y altos, el hierro está en medio, y el oro y los diamantes son profundos y raros.

Las alturas dependen del mundo. Un **mundo nuevo** es profundo: su lecho de roca está en y -64. Un mundo guardado antes de que llegara el subsuelo profundo es **poco profundo**: su lecho de roca está en y 0, y sus minerales se aprietan en la piedra por encima. Mira [[guide:depths|las profundidades]] para las capas de cada tipo.

## Todos los minerales

“Intentos” es cuántos grupos o vetas del mineral empiezan en cada chunk de piedra de 16 × 16 × 16 dentro de su franja. Una veta puede desviarse hasta 7 bloques desde su inicio, así que el mineral aparece algo fuera de la franja.

{{table ores.spread | Mineral | Mundo nuevo: y | Intentos | Mundo antiguo: y | Intentos | Grupo | Veta | Vetas | {from} a {to} | -}}

En un mundo nuevo, el oro y los diamantes no se reparten por igual en su franja. El oro conserva 4 de cada 5 intentos en y -32 y por debajo, pero solo 2 de cada 5 por encima. Los diamantes conservan 4 de cada 5 intentos en y -42 y por debajo, y solo 6 de cada 100 por encima: casi todos están entre y -58 y -42.

El cobre y el estaño nunca sustituyen a otro mineral. Los demás minerales sí: un mineral más raro gana un bloque al que lleguen dos.

## Minado y fundición

Cada mineral exige un pico al menos del nivel indicado abajo. Con uno más débil, o sin pico, el bloque se rompe y no suelta nada.

{{table ores.mining | Mineral | Pico necesario | Suelta | Funde en | Cualquiera | Madera u oro | Piedra o bronce | Hierro | Diamante | -}}

- El mineral de carbón y el mineral de diamante dan su recurso directamente, junto con experiencia: 1 punto por carbón, 5 por diamante.
- El mineral de cobre, estaño, hierro y oro se sueltan a sí mismos. Fúndelos en un [[Furnace]] (10 s cada uno); su experiencia sale entonces del horno.
- El estaño exige un pico de piedra, así que el [[StonePickaxe]] va antes del bronce: tres lingotes de cobre y un lingote de estaño hacen 4 de [[BronzeIngot]].
- El oro y los diamantes exigen un [[IronPickaxe]].

## Pizarra y caliza

Dos rocas crecen en grandes bolsas de 20 a 27 bloques en vez de grupos, en ambos tipos de mundo. Admiten cualquier pico y se sueltan a sí mismas, para construir.

| Roca | y | Bolsas por chunk |
|---|---|---:|
| [[Slate]] | 5 a 30 | 12 |
| [[Limestone]] | 40 a 100 | 8 |

Bajo y 0 en un mundo nuevo la roca es [[Gloomrock]]. Minada, suelta [[CobbledGloomrock]], que se vuelve a fundir en roca sombría.

## Encontrar diamantes

- En un mundo nuevo, cava hasta **y -42 y más abajo**, hasta -58. Eso queda dentro del [[guide:depths|nivel del Horno]] (bajo y -40), donde los hostiles son el doble de fuertes, y justo encima de la lava que llena cada cueva en y -54 y por debajo.
- En un mundo antiguo, los diamantes están entre y 5 y 16.
- Un grupo de diamantes tiene de 2 a 6 bloques y hay como máximo un intento por chunk: excava túneles largos a la misma altura en lugar de cavar hacia abajo.
- También aparecen diamantes en cofres. Un cofre de santuario contiene de 1 a 3 diamantes el 55 % de las veces, y un tesoro enterrado el 60 % (mira [[guide:structures|estructuras]]). Un hostil abatido en el nivel del Horno suelta uno 1 de cada 20 veces.

## Encontrar oro

- En un mundo nuevo, el oro está de y -60 a -8, y es el doble de común en y -32 y por debajo. En un mundo antiguo, busca entre y 5 y 32.
- Los hostiles abatidos en el nivel del Horno sueltan un [[GoldIngot]] 1 de cada 6 veces, y los cofres de santuarios y tesoros enterrados abundan en lingotes de oro.

## Grava y pedernal

La [[Gravel]] se rompe con cualquier cosa, más rápido con pala, y suelta un [[Flint]] en vez de sí misma 1 de cada 10 veces. La grava cubre los fondos de mares y lagos más profundos. El pedernal sirve para hacer [[Arrow|flechas]], la [[Spear]] y [[FlintAndSteel]].

El pedernal también cae de [[mob:Roller|Rodadores]] (1 de cada 5) y [[mob:Cinderling|Pavesas]] (1 de cada 10).

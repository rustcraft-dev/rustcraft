module: rustcraft:bosses
# La Madre de las Brasas

{{table ember-mother.facts | Salud | {health}, +{extra} por jugador extra | Golpe | 7, cada 1,5 s | Brasa | 2, y quemadura | Experiencia | 500 | Botín | [[EmberHeart]], 10 a 12 [[MotherEmber]], [[Elytra]] | Dónde | Su guarida, al nivel de la lava}}

La [[mob:EmberMother]] duerme en una isla en medio de un lago de lava, en una caverna en el fondo del mundo. Hay una en cada mundo con mazmorras, y una vez vencida nunca regresa. Es el combate más difícil del juego: ven con tu mejor armadura y resistencia al fuego.

## Encontrar la guarida

Fabrica una [[DepthsCompass]]: su aguja apunta hacia la guarida. Gira sin parar en un mundo sin ella, y también cuando estás a menos de 4 bloques del centro de la guarida. Conseguir una te da el logro [[page:achievements|Apunta hacia abajo]].

{{recipe DepthsCompass}}

- La guarida está a unos cientos de bloques del centro del mundo: una de sus coordenadas, x o z, queda entre 320 y 704 bloques de 0. Se coloca bajo terreno elevado.
- Su suelo está al nivel de la lava: y -54 en un mundo nuevo (y 10 en un mundo anterior al subsuelo profundo). Cava hacia la aguja o sigue las cuevas, que se abren a la guarida al encontrarse con ella. Mira [[guide:depths|las profundidades]] para ver qué espera por el camino.
- Acercarte a menos de 40 bloques la marca en tu mapa. Entrar en ella te da [[page:achievements|A su puerta]].

## La guarida

- Una caverna redonda de 30 bloques de radio y 16 de alto, con paredes irregulares hasta los 36 bloques.
- En el centro, un lago de lava de unos 12 bloques de radio, con una isla de 4 bloques donde duerme. Una calzada de 3 bloques de ancho cruza el lago desde dos lados opuestos (este y oeste).
- El suelo alrededor del lago es de obsidiana y pizarra.
- Ocho braseros, una [[Campfire]] sobre un pilar de [[HewnStone]], forman un anillo a 25 bloques del centro.
- Dentro no aparece ninguna criatura salvo las Pavesas que ella invoca.

## Despertar y dormir

- Despierta cuando un jugador en Supervivencia entra en la guarida. Los jugadores en Creativo no la despiertan, y en Pacífico nunca despierta.
- Dormida, nada le hace daño.
- Si no queda nadie dentro durante **5 segundos**, vuelve a dormirse, **totalmente curada**, y sus Pavesas, brasas y fuegos desaparecen. Salir a curarte te cuesta el combate.
- Su barra de salud se muestra a todo jugador dentro de la guarida o a menos de 6 bloques de ella.

### Salud y jugadores

{{table ember-mother.health | Tiene {health} de salud, más {extra} por cada jugador después del primero, contando el máximo de jugadores que estuvieron dentro a la vez desde que despertó. Más jugadores también le permiten invocar más Pavesas.}}

{{table ember-mother.scaling | Jugadores | Salud | Pavesas a la vez | {players} o más | {health} +{extra} c/u}}

## Fase 1: el asedio

Mientras tiene más de la mitad de su salud, lucha desde lejos en ciclos de 15 segundos.

- Durante 9 segundos flota en la orilla, fuera del lago, a unos 9 bloques del jugador más cercano. Cada 2,25 segundos lanza una ráfaga de **3 brasas**: una hacia ti y dos a menos de 1,5 bloques de ti.
- Una brasa hace **2** (en Normal), te prende fuego 3 segundos y luego te da Quemadura I durante 6 segundos. Un escudo alzado hacia ella lo detiene todo.
- Durante los últimos **6 segundos** de cada ciclo baja al suelo a descansar. Esa es tu ventana para golpear cuerpo a cuerpo.
- Cada 8 segundos saca una [[mob:Cinderling]] del lago, salvo que ya haya suficientes fuera (mira la tabla de arriba).

### Pavesas

Flotan a 2 bloques de altura, se mantienen a unos 6 bloques de distancia y lanzan sus propias brasas. Tienen 10 de salud. Tocar agua las mata al instante. Mátalas entre sus ráfagas o se acumularán mientras luchas.

## Fase 2: furia

Por debajo de la mitad de su salud deja de invocar Pavesas y va a por ti.

- Embiste a 3,8 bloques por segundo y te sigue hasta 10 bloques por encima del suelo, así que hacer pilares no te salva.
- A su alcance (2,4 bloques) golpea por **7** con gran empuje cada 1,5 segundos. Su golpe derriba un escudo alzado durante 5 segundos.
- Cada 2,5 segundos prende fuego hasta a 10 celdas del suelo entre 1,5 y 5 bloques a su alrededor. Como máximo arden 40 de sus fuegos a la vez; los más antiguos se apagan.
- Si te alejas más de 6 bloques, sigue lanzándote ráfagas de brasas.

### En todo momento

- Los golpes no la empujan hacia atrás.
- Destruye todos los bloques a su paso sobre el suelo, salvo cofres, barriles, hornos, alambiques y lecho de roca. No puedes encerrarla con muros.
- Permanece a menos de 24 bloques del centro de la guarida.

### Daño según dificultad

| Ataque | Fácil | Normal | Difícil |
|---|---:|---:|---:|
| Su golpe | 4 | 7 | 10 |
| Su brasa | 2 | 2 | 3 |

La armadura absorbe su parte de ambos. Mira [[guide:combat|combate]].

## Cómo combatirla

### Qué traer

- **Armadura:** un conjunto completo de diamante ([[DiamondChestplate]] y el resto) absorbe el 76 % de cada golpe; el de hierro, el 60 %. Mira [[page:armour|armaduras]].
- **[[FireResistancePotion|Pociones de resistencia al fuego]]:** te hacen inmune a la lava, al fuego y a la quemadura de sus brasas (no a los 2 del impacto en sí). Una dura 180 segundos, y 360 preparada con [[Moss]]. Trae varias. Mira [[page:alchemy|alquimia]].
- **[[HealingPotion|Pociones de curación]]** y [[RegenerationPotion|pociones de regeneración]], ya que no puedes salir a curarte sin que ella también se cure.
- **Comida** que llene bien, como [[Stew]] o [[RoastBeef]]: la salud solo vuelve sola con la barra de comida casi llena.
- **Un [[Bow]] y muchas [[Arrow|flechas]]**, para la primera fase, cuando guarda las distancias.
- **Un [[Shield]]** para parar las brasas y sus golpes; cada golpe que para lo derriba 5 segundos.
- **Tu mejor espada**, como una [[DiamondSword]], con Filo si puedes, y una [[StrengthPotion]] para la furia.
- **Un [[WaterBucket]]**: mata a cualquier Pavesa que toque, y el agua vertida sobre lava quieta la convierte en obsidiana.
- **Un [[Bedroll]]** puesto cerca de la guarida para reaparecer cerca si mueres. Tus objetos caen donde moriste y desaparecen tras 5 minutos.

### Táctica

1. Bebe resistencia al fuego antes de entrar y quédate en la orilla, fuera de la calzada.
2. En la primera fase, alza el escudo contra sus ráfagas y dispárale con el arco.
3. Cuando baje a descansar, corre y golpea hasta que vuelva a elevarse.
4. Mata cada Pavesa según sale, antes de que se le sume la siguiente.
5. En la furia, sigue moviéndote lejos de sus fuegos, golpea tras cada uno de sus golpes y bebe curación pronto. No puedes huir de ella mucho rato: acábalo.

## Recompensas

- Suelta el [[EmberHeart]], un bloque que da luz 12, y un orbe de **500 de experiencia**.
- Suelta de diez a doce [[MotherEmber|Brasas madre]]: en un [[Anvil]], cada una templa una herramienta o pieza de armadura de diamante en equipo forjabrasa, que dura el doble y nunca arde. Un conjunto entero reduce a la mitad lo que dejan pasar el fuego y la lava. Mira [[guide:progression|Progresión]].
- Suelta sus alas, las [[Elytra]]: llevadas en la casilla de espalda, te permiten planear y nunca se gastan. Pulsa Saltar mientras caes para abrirlas, y otra vez planeando para aletear tres veces; el aire caliente sobre lava, fuego y magma te eleva y te devuelve los aleteos.
- Toda la lava de la guarida se convierte en [[Obsidian]].
- Sus Pavesas, brasas y fuegos desaparecen.
- Cada jugador dentro de la guarida ve un mensaje de victoria y consigue [[page:achievements|La última brasa]].
- Nunca vuelve a aparecer en ese mundo.

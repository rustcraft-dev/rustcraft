# Salud y hambre

En Supervivencia tienes **10 corazones** (20 puntos de salud) y **10 muslos** de comida (20 puntos). La comida es lo que devuelve la salud, y todo lo que haces la va gastando poco a poco. En Creativo no sufres daño ni tienes hambre.

## Salud

La salud se recupera sola, **1 punto cada 4 segundos**, pero solo mientras tu comida esté en **18 o más** (9 muslos llenos). Cada punto curado así cuesta 6 de agotamiento, así que curarse es lo que más rápido vacía una barra de comida llena. Por debajo de 18 de comida, solo te curan pociones y efectos de comida.

- Una [[HealingPotion]] da 4 puntos al instante por nivel; una [[RegenerationPotion]] cura con el tiempo.
- La [[FishChowder]] da [[effect:Regeneration]] II durante 10 s, y el [[GrilledGlowfin]] da [[effect:Regeneration]] I durante 8 s. Mira [[page:effects|efectos de estado]].

### Invulnerabilidad

Tras un golpe ignoras los siguientes durante **0,5 segundos**. El vacío, el hambre y el veneno no esperan: te dañan incluso entonces.

## Hambre

El hambre tiene dos partes. La **comida** es la fila de muslos que ves. La **saturación** es una reserva oculta encima de ella que se gasta primero. Empiezas, y reapareces, con la comida llena y 5 de saturación.

Tus esfuerzos se suman como **agotamiento**. Cada 4 de agotamiento quita 1 punto de saturación, o 1 punto de comida cuando se acaba la saturación.

| Qué haces | Agotamiento |
|---|---:|
| Correr por el suelo | 0,1 por bloque |
| Moverte en agua o lava | 0,01 por bloque |
| Saltar | 0,05 |
| Saltar corriendo | 0,2 |
| Romper un bloque | 0,005 |
| Un golpe que acierta a una criatura | 0,1 |
| Recibir daño | 0,1 por golpe |
| Curar 1 punto de salud | 6 |

Caminar no cuesta nada, y volar tampoco. Correr 40 bloques cuesta un punto de saturación o de comida.

### Correr y pasar hambre

- Necesitas **7 de comida o más** para correr: con 6 o menos (3 muslos) no puedes.
- Sin **nada de comida** te mueres de hambre: 1 de daño cada 4 segundos. El hambre **puede matarte**.

## Comer

Sostén la comida y mantén pulsado el botón de usar (clic derecho) durante 1,6 segundos: un objeto por uso. Si sueltas antes del final no comes nada.

- No puedes comer con la barra de comida llena, salvo que la comida dé además un efecto.
- La comida llega hasta 20. La saturación sube, pero nunca por encima de tu comida: come cuando tu barra esté baja para aprovecharla toda.
- Las sopas y guisos como la [[MushroomSoup]] devuelven su [[Bowl]].
- Un [[MilkBucket]] elimina todos los efectos de estado y devuelve el [[Bucket]]. No se puede beber si no tienes ningún efecto.

Lo que recupera cada alimento está en la [[page:food|página de comida]].

## Caídas

Una caída de 3 bloques o menos no hace daño. A partir de ahí recibes **1 punto por bloque**, redondeado al bloque más cercano, así que una caída de 23 bloques te mata con toda la salud. La armadura no amortigua el golpe. En El Paso una caída hace dos veces y media más daño: 12 bloques matan.

{{table health.falls | Caída (bloques) | Daño | Corazones | Los 10}}

- Caer en el agua, subir a una [[Ladder]] o volar reinicia la caída.
- Montar un [[mob:Horse]] resta 3 bloques a tu caída.
- Una caída hiere a los animales y a las criaturas hostiles igual que a ti, salvo [[mob:Cat]] y [[mob:Chicken]]. Tu montura recibe el mismo daño que tú.
- Con las [[KneePads]], pulsar Deslizarse / rodar justo al aterrizar, un poco antes o después, te hace **rodar** hacia delante: los bloques más allá de los 3 seguros cuentan la mitad, y la voltereta convierte parte de la caída en velocidad. Mira [[guide:controls|Controles]].
- Una caída mortal en los 3 segundos tras un golpe de una criatura se atribuye a esa criatura: “te ha tirado por un borde”.

## Aire y ahogamiento

Aguantas la respiración durante **15 segundos**, mostrados como 10 burbujas de 1,5 s cada una. El aire solo baja mientras tus *ojos* estén dentro del agua o la lava, y se recupera en 2,5 s en cuanto vuelves a respirar. Sin aire recibes **2 de daño cada segundo**.

Una [[WaterBreathingPotion]] evita que el aire baje. Agacharte baja tus ojos, así que puede meter tu cabeza bajo una superficie sobre la que normalmente respirarías.

## Fuego, lava y magma

| Fuente | Daño | Ardiendo después |
|---|---|---|
| Tocar fuego | 1 al instante, luego 1 cada segundo mientras ardes | Al menos 4 s |
| Lava | 4 al instante, luego 4 cada 0,5 s mientras estés dentro | Al menos 15 s |
| [[Magma]] | Como tocar fuego, mientras estás de pie encima sin agacharte | Al menos 4 s |

- La lava también te frena al 30 % de tu velocidad.
- Tocar agua apaga el fuego, y también la lluvia sobre tu cabeza a cielo abierto. Ninguna de las dos funciona mientras sigues en la lava.
- La armadura sí reduce el daño por fuego y lava.
- Una [[FireResistancePotion]] te hace inmune al fuego, la lava y el magma.

## El vacío

Caer por debajo de **Y -114**, 50 bloques bajo el fondo del mundo, te mata al instante en Supervivencia, tengas la salud y armadura que tengas. En Creativo simplemente vuelves al punto de inicio del mundo.

## Muerte

La pantalla de muerte dice qué te mató:

| Causa | Mensaje |
|---|---|
| Una caída | Has chocado contra el suelo demasiado fuerte |
| Una caída en los 3 s tras el golpe de una criatura | … te ha tirado por un borde |
| Una criatura | Te ha matado … |
| Una flecha | … te ha disparado, o Te ha alcanzado una flecha |
| Fuego o quemaduras | Has ardido en llamas |
| Lava | Has intentado nadar en lava |
| Sin aire | Te has quedado sin aire |
| Sin comida | Te has muerto de hambre |
| El vacío | Te has caído del mundo |

El veneno por sí solo nunca mata: se detiene en 1 punto de salud.

### Qué sueltas

- Todo lo que llevabas: todas las casillas del inventario, tu armadura, la cuadrícula de fabricación y la pila en tu cursor. Se queda donde moriste durante **5 minutos**, y luego desaparece.
- Toda tu experiencia se pierde. Un orbe con **la mitad**, como máximo 400 puntos, queda donde moriste.
- El lugar de tu muerte queda marcado en tu mapa.
- En Creativo no sueltas nada.

## Reaparición y el petate

Vuelves con toda la salud, toda la comida, 5 de saturación y todo el aire, sin arder y sin efectos de estado.

Reapareces en tu [[Bedroll]] si has usado uno, o si no en el punto de inicio del mundo. Un petate es una cama de dos bloques de largo, con la almohada lejos de ti. Usarlo, de día o de noche, lo convierte en tu punto de reaparición (“Punto de reaparición guardado”). Si desde entonces se ha roto, vuelves al punto de inicio del mundo y el juego te avisa.

De noche o con tormenta, usar un petate también te acuesta en él, salvo que haya un monstruo cerca o duerma otro jugador, y la pantalla se funde a negro al dormirte. Salta o agáchate para levantarte antes del amanecer; recibir daño también te despierta. Cuando todos los jugadores vivos conectados duermen, la hora pasa al amanecer, la tormenta escampa y todos se levantan junto a su cama. Una noche dormida no cuenta para el logro “Aún aquí al alba”.

## Consejos

- Mantén la comida en 18 o más antes de un combate, o no te curarás entre golpes.
- La carne asada llena mucho más que la cruda: cocínala en un [[page:smelting|horno]].
- Vierte agua en un pozo profundo o baja por una escalera de mano en lugar de saltar. Mira también [[guide:combat|combate]] para la armadura y [[guide:depths|las profundidades]] para los lagos de lava.

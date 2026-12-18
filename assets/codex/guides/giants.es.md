# Gigantes

Tres familias de criaturas mucho más grandes que cualquier otra, de 8 a 128 bloques: el [[mob:Titan]], la [[mob:EmberWyrm]] y el [[mob:Behemoth]]. Cada una aparece a cualquier tamaño, la misma criatura escalada, para que veas qué escala encaja mejor. Un gigante transforma el terreno que atraviesa: los pies de un titán aplastan el bosque, el aliento de una sierpe le prende fuego y la carga de un behemot abre una carretera a través de él. De momento nunca aparecen solos: alguien los invoca.

## Invocar uno

- */giant titan*, */giant wyrm* o */giant behemoth*, seguido de un tamaño en bloques si quieres uno, invoca un gigante a una vez y media su tamaño delante de ti, mirándote; una sierpe aparece en el aire allá arriba. Sin tamaño, toma el tamaño de su modelo. El tamaño se mantiene entre 8 y 128.
- */giant kill* abate al gigante más cercano a ti: cae y deja su botín como si hubiera muerto en combate.
- En un servidor son órdenes de operador; en Un jugador puedes usarlas. Mira [[guide:commands|órdenes]].
- En Creativo, cada familia tiene cuatro huevos de aparición en la pestaña Criaturas, del más pequeño al más grande:

{{table giants.eggs | Gigante | Huevo | Tamaño | Salud}}

El tamaño de un titán o un behemot es su altura de pie; el de una sierpe, su envergadura. Su salud crece más deprisa que su tamaño: al doble de grande cuesta casi el triple abatirlo.

## Se sienten de lejos

- Un gigante se ve tan lejos como el terreno, y más lejos aún según su tamaño: asoma por encima del horizonte de los chunks visibles.
- Sus pasos sacuden tu vista, más fuerte cuanto más grande es y más cerca estás. Los oyes un instante después de sentirlos, porque el sonido tarda en llegar; su voz se oye hasta a ocho veces su tamaño.
- Mientras combate, los jugadores cercanos ven su barra: su nombre, su tamaño y su salud.

## Qué rompen

Un gigante atraviesa plantas, hojas y madera, y rompe vidrio y todo lo que cede al tacto. Desde 24 bloques aplasta también el suelo (tierra, arena, grava), desde 48 la piedra, pero nunca el lecho de roca, la obsidiana ni lo que guarda objetos (cofres, hornos). Desde 40 bloques sus huellas se hunden en el terreno. Nada de lo que rompe suelta objetos.

La regla *giant_breaking* del mundo (Reglas avanzadas, o */gamerule giant_breaking false*) deja el mundo intacto: los gigantes no rompen nada, no prenden fuego ni forman túmulos, aunque sus golpes siguen doliendo.

## El Titán de los Túmulos

Neutral: deambula lejos y se detiene a mirar alrededor. Se vuelve contra quien lo golpea, o contra quien se queda a sus pies durante 3 segundos, y ruge. Luego elige su golpe según lo lejos que estés:

- a sus pies, da un **pisotón**: alza un pie muy alto y lo estrella contra el suelo, abre un cráter y te lanza hacia arriba;
- un poco más lejos, hace un **barrido** con el puño a la altura de la rodilla, aplastando lo que atraviesa y lanzándote lejos;
- más lejos aún, **lanza** un peñasco: lo arranca del suelo delante de él, dejando un hoyo, y el peñasco estalla donde cae.

Cada golpe tarda en llegar, más cuanto más grande es el titán: vigila su pie, su brazo y sus manos en el suelo, y apártate. Abatido, cae hacia delante aplastando los árboles bajo él, y su cuerpo se convierte en un túmulo, un largo montículo de piedra, adoquín y grava cubierto de hierba, con minerales en su corazón: hierro, oro desde 32 bloques y diamantes desde 64.

## La Sierpe de Brasa

Hostil: vuela en círculos muy alto sobre el lugar donde fue invocada y caza a cualquier jugador en Supervivencia que se acerque. Ruge y hace **pasadas rasantes**: baja en picado para pasar rozándote y **escupe fuego** al pasar, un cono que prende los árboles y el suelo y quema a quien esté dentro, luego remonta y gira para la siguiente pasada. Después el fuego se extiende solo.

Tras tres pasadas **aterriza** en un terreno elevado cerca de ti: la ráfaga de sus alas te empuja atrás, muerde si estás a su alcance, ruge y vuelve a despegar. En el suelo es el momento de golpearla. Por debajo de la mitad de su salud regresa antes. Abatida, cae del cielo, abre un cráter donde impacta y aplasta los árboles donde yace.

## El Behemot de Piedra

Territorial: pasta y trota. Se vuelve contra quien lo golpea o se acerca demasiado, ruge y escarba el suelo. Luego **embiste** recto hacia donde estabas, mucho más rápido de lo que anda, abriendo paso por todo lo que su tamaño puede romper y lanzando alto y lejos a quien se cruce.

Una embestida que choca contra algo que no puede romper, o contra una pendiente demasiado empinada, lo **aturde** unos segundos: su momento débil, cuando tus golpes le hacen el doble de daño. Un behemot pequeño se aturde contra una colina de tierra; uno más grande solo contra piedra o un acantilado. Abatido, cae de costado.

## Qué sueltan

Un gigante abatido deja hierro, además de oro desde 32 bloques y diamantes desde 64, más cuanto más grande sea, y una gran cantidad de experiencia. Los jugadores cercanos cuando cae cuentan como vencedores. Un titán deja también su túmulo.

## Conviene saber

- Un gigante no lucha contra nadie en un mundo en Pacífico ni contra un jugador en Creativo.
- Sus golpes duelen más cuanto más grande es, pero ningún golpe quita más de 36 puntos de salud antes de aplicar la dificultad: un jugador con armadura completa sobrevive a uno.
- Un gigante nunca desaparece. Al volver a cargar el mundo ha olvidado su combate y empieza tranquilo.

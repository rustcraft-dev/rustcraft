module: rustcraft:villages
# Aldeanos y comercio

Cada aldea tiene aldeanos de ocho oficios: granjeros, herreros, cartógrafos, pescadores, pastores, bibliotecarios, curanderos y canteros. Compran lo que te sobra por [[Coin|monedas]] y venden comida, herramientas, armaduras, lana, libros, pociones, piedra y el camino hacia la mazmorra más cercana.

## Cómo comerciar

- Usa un aldeano (clic derecho) para abrir sus ofertas.
- Un intercambio toma lo que cuesta de tu inventario y te entrega la mercancía. Se rechaza si no puedes pagarlo.
- La ventana de comercio se cierra si te alejas más de **5 bloques**.
- Tu primer intercambio te da el logro [[page:achievements|Un precio justo]].

### Monedas

Las monedas son el único dinero y nada las fabrica. Gánalas vendiendo a aldeanos o encuéntralas: los cofres de naufragios guardan de 2 a 9 la mitad de las veces, los tesoros enterrados de 8 a 24, y un tesoro de pesca puede dar 4 monedas. Mira [[guide:structures|estructuras]] y [[guide:fishing|pesca]].

### Existencias y reposición

Cada oferta tiene unas existencias: cuántas veces la hace un aldeano en un día. Al agotarse, la oferta espera. Cada aldeano repone todas sus ofertas **al amanecer**. Las existencias se cuentan por aldeano, así que dos herreros venden el doble de espadas.

### Niveles

Un aldeano gana experiencia con cada intercambio, más con las ofertas de sus niveles superiores, y sube de **Novato** a Aprendiz, Oficial, Experto y **Maestro**. Cada nivel desbloquea sus ofertas: la ventana de comercio muestra el nivel del aldeano, su experiencia y las ofertas aún bloqueadas. El orden de las ofertas siguientes es el de sus niveles.

## Las ofertas

{{table trading.offers | Das | Recibes | Al día | Indicaciones hacia la mazmorra más cercana}}

### Indicaciones a una mazmorra

La última oferta del cartógrafo no entrega ningún objeto: te dice en el chat dónde está la mazmorra más cercana, de cualquier tipo (ruina, cripta o santuario), buscada en un radio de 2048 bloques. La respuesta indica el tipo, la distancia, uno de ocho rumbos y, para criptas y santuarios, cuántos bloques arriba o abajo. Por ejemplo: *“La mazmorra más cercana es una cripta, a 100 bloques al norte, 40 bloques abajo”*.

En un mundo sin mazmorras la respuesta es *“No se conoce ninguna mazmorra en este mundo”*. Lee más sobre mazmorras en [[guide:structures|estructuras]].

## Aldeanos

- De día un aldeano pasea cerca de su casa y descansa entre paseos. **De noche entra en su casa y se queda allí.** Atraviesa puertas y se queda quieto mientras comercia.
- Nada puede herir a un aldeano: golpes, flechas y pociones arrojadizas lo dejan intacto. Los hostiles ignoran a los aldeanos y solo persiguen jugadores.

### Oficios y estaciones de trabajo

Cada casa pequeña o grande de una aldea recibe un aldeano, nacido en ella, con su estación de trabajo. Los oficios se reparten por turnos en el orden en que se construyeron las casas. Cada uno tiene su estación de trabajo: el compostador del granjero, el banco de herrero del herrero, la mesa de cartas del cartógrafo, el ahumador de pescado del pescador, el telar del pastor, el atril de lectura del bibliotecario, la mesa de remedios del curandero y la sierra de piedra del cantero. Otros edificios, como la forja, el granero o los campos, no tienen aldeano.

### Una aldea que crece

De día, dos aldeanos cercanos tienen un hijo si hay una cama en su aldea sin aldeano viviendo junto a ella, como máximo una vez cada dos días cada uno. El hijo nace adulto, junto a la cama libre, y toma el oficio de una estación de trabajo de la aldea sin aldeano de ese oficio, o si no el de uno de sus padres. Construye camas y estaciones de trabajo en una aldea y crecerá.

## El tablón de encargos

Junto al pozo de cada aldea hay un tablón de encargos. Úsalo (clic derecho) para leer los tres encargos que publica hoy, entregar los que hayas cumplido y ver tu reputación. Acepta un encargo con **/orders take <número>** junto al tablón; **/orders** lista los tuyos y **/orders drop <número>** abandona uno. Puedes llevar tres como máximo.

- **Entregar**: lleva la mercancía al tablón, que la recoge.
- **Abatir**: vence criaturas de un tipo después de aceptar el encargo.
- **Explorar**: ve hasta un lugar y vuelve. El chat te avisa al llegar.

Un encargo paga monedas y **reputación**. Con 15 de reputación, y luego con 40, los tablones publican encargos más grandes y mejor pagados.

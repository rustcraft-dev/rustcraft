# Trens

Uma ferrovia sua, sobre trilhos que fazem curvas: assente a linha, coloque uma locomotiva e seus vagões, acenda o fogo e dirija. Todos a bordo caminham, sentam, dormem e cozinham enquanto a paisagem passa. Os trens não têm relação com [[Rail|trilhos]] comuns e carrinhos de mina, que continuam funcionando como sempre.

## Em cinco minutos

- Faça um [[TrackLayer|assentador de trilhos]] e leve [[Rail|trilhos]] no inventário.
- Com o assentador de trilhos na mão, clique com o botão direito no chão onde a linha começa, ande adiante, clique com o botão direito onde ela deve ir e repita.
- Coloque uma [[LocomotiveCrate|locomotiva]] no trilho, apontando para onde deve partir, e depois um [[CoachCrate|vagão de passageiros]] logo atrás. Eles se acoplam sozinhos.
- Clique com o botão direito na [[SteamBoiler|caldeira]] com carvão na mão, algumas vezes.
- Clique com o botão direito no [[VehicleHelm|leme]] na cabine para sentar e acelere para frente.

## Assentando o trilho

{{recipe TrackLayer}}

- **Botão direito** define o início. Cada clique seguinte com o botão direito assenta o trilho até onde você mira, em um arco contínuo sem ângulo brusco em relação ao trecho anterior. Você vê a prévia antes de assentar: verde quando é possível, vermelho quando não é, e a linha acima da barra de acesso rápido diz o motivo.
- **Botão esquerdo** cancela o ponto inicial. Clique com o botão direito perto da ponta de um trilho para continuar dali. Mire na ponta de outro trilho para unir os dois: é assim que se fecha um circuito.
- **Agachar e botão direito** remove o trecho em que você mira e devolve seus trilhos. Um trilho sob um trem permanece no lugar.
- Um trilho assenta dois blocos de via. No criativo, não custa nada.
- Um trecho sobe no máximo 4 %, ou seja, 4 blocos a cada 100, e uma curva tem raio mínimo de 24 blocos. Mire mais longe para uma curva mais aberta.
- O terreno sob o trilho é preparado automaticamente: cortado através de morros, aterrado sobre depressões, apoiado em uma ponte com pilares sobre vales ou água. Nada é cobrado por isso, e nenhum bloco é dropado. Baús e outros blocos com conteúdo são deixados onde estão: retire-os você mesmo, pois um trem para diante deles.

## Os vagões

- [[LocomotiveCrate]]: uma caldeira e uma cabine com leme.
- [[CoachCrate]]: assentos ao longo de um corredor.
- [[SleepingCarCrate]]: camas e uma fornalha.
- [[FreightCarCrate]]: baús.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Coloque um caixote sobre um trilho, com espaço para o vagão inteiro. Dois vagões que se encontram devagar se acoplam, e você passa de um para o outro pelas portas nas extremidades. Clique com o botão direito em um [[Coupler|engate]] com a mão vazia para soltar os vagões atrás dele.

Um vagão é feito de blocos comuns: quebre-os, coloque outros, repinte tudo. Baús, barris, fornalhas e camas funcionam a bordo enquanto o trem anda. Você passa a noite em uma cama a bordo, mas não renasce nela após morrer: ela já estará longe até lá.

### Construindo o seu

- Coloque um [[Bogie|truque]] em um trilho: ele já é um vagão de um bloco de comprimento. Construa sobre ele e ao redor dele.
- Coloque um segundo truque alinhado ao primeiro, alguns blocos adiante: o vagão agora faz as curvas usando ambos, como um vagão longo.
- Um [[Coupler|engate]] em cada ponta, alinhado aos truques, permite acoplá-lo a um trem.
- Com uma [[SteamBoiler|caldeira]] e um [[VehicleHelm|leme]], ele vira uma locomotiva.
- Mantenha no máximo cinco blocos de largura, ou vai raspar nos túneis.

## Dirigindo

- **Frente, trás**: aumenta ou reduz um estágio do acelerador: quatro para frente, dois de ré.
- **Esquerda, direita**: escolhe o caminho no próximo desvio.
- **Pular**: freia enquanto você mantiver pressionado.
- **Agachar**: apito.
- **Sair do leme** (F): sai do assento.

Cada estágio é uma velocidade, 6 blocos por segundo a mais que o anterior. O acelerador fica onde você o deixar: ajuste-o, levante-se e caminhe pelo trem. Ele freia sozinho antes do fim do trilho, diante de um bloco na via e diante de outros vagões. Sem ninguém no leme, ele também reduz a velocidade para as curvas.

- **O fogo**: a caldeira queima o mesmo que uma fornalha. A pressão leva cerca de vinte segundos para subir e cai quando o fogo apaga. Quanto mais forte você puxa, mais rápido o combustível acaba.
- **A carga**: uma caldeira divide sua força entre todos os vagões. Em um trem longo, ou em subida, coloque duas.
- **As curvas**: quanto mais fechada a curva, mais devagar ela é feita: 24 blocos por segundo em raio 48, 17 em raio 24. A linha acima da barra de acesso rápido avisa você. Um quarto mais rápido que isso, com alguém no leme, o trem sai dos trilhos.

## Fora dos trilhos

Um trem que descarrila segue pelo terreno como pode e quebra o que encontra. Seus vagões continuam lá: clique com o botão direito em cada um com o assentador de trilhos, perto de um trilho, para colocá-lo de volta. A regra *derailing* desativa acidentes: */gamerule derailing false*.

## Comandos

Para operadores: */track lay 100 left 60 90* assenta cem blocos em linha reta e depois um quarto de círculo de raio 60 para a esquerda; */track lift* remove o trecho mais próximo; */train spawn locomotive* coloca um vagão pronto no trilho mais próximo, e */train remove* remove o vagão mais próximo.

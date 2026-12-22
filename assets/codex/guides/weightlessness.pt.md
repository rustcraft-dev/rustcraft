module: rustcraft:air_mobility
# Gravidade zero

Bem acima do mundo fica o Vazio, onde nada puxa você, e nele estão a Pâle e os planetas, que puxam com menos do que o peso do mundo: veja [[guide:space|A Voûte e o Vazio]]. Alguns jogos e servidores também criam salas sem gravidade.

## À deriva

Onde você não pesa quase nada, você fica à deriva. A interface informa isso no canto superior esquerdo, abaixo dos efeitos de estado: seu peso como fração do peso do mundo, *Sem peso*, ou que as botas estão segurando você.

- Você mantém sua velocidade: nada freia você além daquilo em que você esbarra.
- Você nunca pousa e não sofre dano de queda.
- As teclas de andar não fazem nada. Pressione Pular enquanto toca um bloco, de qualquer lado, para se impulsionar dele na direção em que olha, na velocidade de caminhada.
- Itens derrubados flutuam onde param; flechas voam em linha reta.

## O propulsor a jato

O [[Jetpack|propulsor a jato]] vai nas costas, no lugar das asas. Ele só impulsiona onde você pesa pouco, metade do peso do mundo ou menos: no Vazio, em uma sala sem gravidade, na Pâle, nunca no chão do mundo.

| Tecla | Impulso |
|---|---|
| Mover para frente, Mover para trás | Na direção em que você olha |
| Mover para a esquerda, Mover para a direita | Para os lados |
| Pular, Agachar | Para cima e para baixo em relação aos seus pés |
| Nenhuma tecla | Os estabilizadores freiam você até parar |

- Os estabilizadores começam ligados. Pressione a tecla deles (*Alternar amortecedores (mochila a jato, nave)* nos controles) para desligá-los e deslizar sem frear; a interface mostra o estado deles ao lado da barra.
- São trinta segundos de combustível, gastos ao impulsionar e ao frear. A barra acima do lado direito da barra de acesso rápido mostra o que resta; ela recarrega em cinco segundos em pé onde há gravidade do mundo, ou preso pelas botas magnéticas.
- Outros jogadores veem as chamas e ouvem o sibilo.

{{recipe Jetpack}}

## As botas magnéticas

As [[MagneticBoots|botas magnéticas]] vão em um espaço passivo. Onde você fica à deriva, ou pesa metade do peso do mundo ou menos, como na Pâle, toque um bloco com qualquer lado do corpo e elas se prendem com um estalo metálico: aquela face vira seu chão e você anda nela com seu peso total, com a câmera girando junto com você.

- Elas seguram enquanto o bloco sob seus pés continuar ali: se você andar para fora da borda dele, elas soltam e você segue à deriva no ritmo em que andava.
- Um toque em Pular também solta: você salta da face e depois fica à deriva. Segurar Pular no momento em que elas prendem, para subir com o propulsor a jato, não solta: pressione de novo.
- De volta ao peso do mundo, elas soltam.

{{recipe MagneticBoots}}

## Bom saber

- Ambos são feitos de ferro meteórico, um minério encontrado apenas no espaço: veja [[MeteoricIronIngot|ferro meteórico]].
- Servidores e jogos da rede oficial podem desativá-los: as regras *jetpacking* e *magnetising* de */gamerule*, em [[guide:commands|comandos]].

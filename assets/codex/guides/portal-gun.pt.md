module: rustcraft:portals
# Arma de portais

A [[PortalGun|arma de portais]] abre dois portais, um azul e um laranja: entre por um e saia pelo outro, mantendo sua velocidade, e veja através deles. O botão de atacar dispara o portal azul; o botão de usar dispara o laranja.

{{recipe PortalGun}}

## Onde um portal abre

Um portal tem 2 blocos de largura por 3 de altura, em uma parede, piso ou teto. Suas 6 células de apoio precisam ser blocos sólidos inteiros (não vidro, folhas ou revestimento à prova de portais), sem nada sólido nas 6 células à frente. O portal fecha se a parede mudar. Disparar a mesma cor novamente move o portal.

## Disparos próximos e distantes

- **Próximo**: um bloco a até 128 blocos é atingido imediatamente, conforme você mira.
- **Distante**: acima de 128 blocos o disparo continua voando, de 0,4 a 4 segundos conforme a distância, até o que você estiver vendo: uma montanha no horizonte, um planeta no céu, a Terra vista de uma lua. Onde ele aterrissa, um portal sem espaço na face atingida se ajusta ao piso ou parede mais próximo em até 8 blocos. O bloco mirado é contornado até onde o mundo estiver carregado ao seu redor.
- Um disparo distante que não abre portal informa o motivo acima da barra de acesso rápido: queimou no sol, não havia espaço, o mundo ali não estava pronto, o local é protegido ou a arma estava sem carga.

## Cargas

No modo sobrevivência, cada disparo distante consome uma carga da arma; disparos próximos são gratuitos, e no criativo todos os disparos são gratuitos.

- A arma guarda 8 cargas, mostradas pela barra abaixo dela no espaço do inventário e na dica do item. Uma arma recém-fabricada começa vazia.
- Para carregá-la, dispare contra uma [[Battery|bateria]] ao alcance da mão: a arma se conecta e absorve tantas cargas quanto a energia da bateria permitir, 50 kJ por carga, sem abrir portal ali. Uma bateria cheia carrega completamente uma arma vazia. Veja [[guide:electricity|eletricidade]] para carregar baterias.
- As cargas permanecem na arma por onde ela for e são salvas junto com ela.

## Entre mundos

Um portal pode ficar em outro mundo diferente do seu par: em um planeta e na Terra, na Lua e nos planetas do céu. Por ele você vê o outro mundo como ele está naquele momento, seu céu, seu sol e sua noite, e atravessa diretamente para lá, sob sua gravidade e seu ar. Criaturas e itens largados também atravessam; veículos param na parede do portal. O terreno ao redor dos seus portais permanece carregado enquanto você está longe.

## Bom saber

- Um disparo distante de um jogador que não é operador não abre portal a menos de 16 blocos do ponto de renascimento de um servidor.
- Um jogo em que os jogadores só podem construir em suas próprias zonas também restringe os disparos distantes a essas zonas.
- O alcance dos disparos distantes é definido pela regra *portal_gun_reach* de */gamerule* (0, o padrão, sem limite; 128 apenas para disparos próximos), em [[guide:commands|comandos]]. Os jogos da rede oficial mantêm a arma apenas com disparos próximos, salvo indicação contrária.

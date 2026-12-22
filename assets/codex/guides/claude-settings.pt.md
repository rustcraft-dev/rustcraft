# Claude: amigos, configurações e custo

Quem pode falar com o Claude no seu mundo, o que ele faz por conta própria, o que ele lembra e quanto custa. Veja [[guide:claude|Claude]] para começar.

## Amigos

Em um mundo aberto aos amigos, o Claude continua sendo seu. No painel das conversas, você dá uma permissão a cada amigo:

| Permissão | O que o Claude faz por eles |
|---|---|
| Sem permissão | Nada: eles são avisados de que devem pedir a você |
| Ler | Responde a eles e olha o mundo |
| Propor | Também mostra hologramas, que só você aceita |
| Construir | Também constrói para eles |

Cada amigo também tem uma cota: 10 mensagens por hora e 1 dólar por dia, por padrão. As permissões e as cotas ficam guardadas com o mundo. Os amigos digitam */claude* e sua mensagem, e leem a resposta no chat. Seja qual for a permissão deles, o Claude nunca move você nem executa um comando de operador para eles.

## O que ele diz por conta própria

Depois que você fala com o Claude em uma sessão:

- o jogo avisa quando a noite está para cair ou quando você está muito ferido, no máximo uma vez a cada 5 minutos;
- o Claude pode avisar que uma criatura hostil está perto da sua base, que há um minério raro à mostra ao seu lado ou que um amigo entrou, no máximo uma vez a cada 30 minutos.

Ele nunca age por causa de um aviso. "Pare de me avisar sobre a noite" encerra um tipo de aviso.

## Rotinas

Uma rotina é algo que o Claude faz quando chega a hora: "toda noite, acenda as tochas em volta da base". Ela vale também nas sessões seguintes e inicia o Claude sozinha se for preciso, o que custa um pouco. Peça ao Claude para esquecê-la quando não a quiser mais.

## O que ele lembra

O Claude guarda uma memória de cada mundo: os lugares a que você dá nome, seus gostos, o trabalho em andamento e o que os agentes dele construíram. A conversa continua de onde parou quando o mundo é aberto de novo, e um agente parado no meio do trabalho pode prosseguir.

A memória é um arquivo que você pode ler e editar: *saves/<mundo>/claude/memory.md*. Ao lado dele, *skills/* guarda os scripts que funcionaram bem, que os agentes usam de novo.

## Quanto custa

O Claude trabalha por meio do seu próprio Claude Code e usa a conta dele. Abaixo do título de cada conversa, o painel mostra os tokens e uma estimativa do custo em dólares. Para gastar menos:

- diga exatamente o que você quer, e onde: o cajado ajuda;
- peça uma proposta antes de uma construção grande;
- pare, pelo painel, uma conversa de que não precisa mais;
- escolha modelos mais leves ou desligue o inspetor, nas configurações abaixo.

## O arquivo de configurações

*agent/claude.json*, na pasta do jogo, é lido sempre que uma conversa começa:

| Nome | Padrão | O que define |
|---|---|---|
| *models* | veja o arquivo | O modelo do Claude, dos agentes e do inspetor |
| *inspection* | *true* | Se um inspetor examina as construções grandes |
| *inspect_from* | *500* | O mínimo de blocos de uma construção inspecionada |
| *direct_cells* | *256* | A maior construção que o próprio Claude faz; 0 passa todas para um agente |
| *initiative* | *true* | Se ele pode avisar você |
| *watch_minutes* | *30* | O mínimo de minutos entre dois avisos do Claude |
| *routines* | *true* | Se as rotinas são executadas |

A centelha sobre o seu ombro, os pequenos construtores e os feixes de luz são só visuais: **Configurações**, **Interface**, "Claude no mundo" os oculta.

## O que é enviado

O que você escreve para o Claude, e o que ele vê do mundo para responder, vai para a Anthropic pelo Claude Code, como quando você mesmo usa o Claude Code.

Fora isso, **Configurações**, **Dados**, "Relatórios do Claude" pode enviar aos criadores do rustcraft o relato dos seus pedidos, para melhorar o Claude no jogo: o que você escreveu, o que ele respondeu e fez, e quanto custou. Fica desligado até você ligar. As mensagens dos seus amigos e o chat entre jogadores nunca são enviados, e os relatórios são apagados depois de 30 dias.

## Outros programas

*/agent on* permite que outro programa do seu computador, como um agente de IA seu, aja no seu mundo como você enquanto você joga. */agent off*, ou sair do mundo, desliga isso. Veja [[guide:commands|comandos]].

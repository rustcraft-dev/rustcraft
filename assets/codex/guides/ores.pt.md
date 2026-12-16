# Minérios

Os minérios ficam espalhados pela pedra (e pela [[Gloomrock]] abaixo dela) em pequenos aglomerados e veios retos. Cada minério tem sua própria faixa de alturas: carvão, cobre e estanho são comuns e altos, ferro fica no meio, ouro e diamantes são fundos e raros.

As alturas dependem do mundo. Um **mundo novo** é profundo: sua rocha matriz fica em y -64. Um mundo salvo antes de o subsolo profundo chegar é **raso**: sua rocha matriz fica em y 0, e seus minérios ficam espremidos na pedra acima dela. Veja [[guide:depths|as profundezas]] para as camadas de cada tipo.

## Todos os minérios

"Tentativas" é quantos aglomerados ou veios do minério começam em cada chunk de pedra de 16 x 16 x 16 na sua faixa. Um veio pode se desviar até 7 blocos de onde começa, então o minério aparece um pouco além da faixa.

{{table ores.spread | Minério | Mundo novo: y | Tentativas | Mundo antigo: y | Tentativas | Aglomerado | Veio | Veios | {from} a {to} | -}}

Em um mundo novo, ouro e diamantes não são distribuídos igualmente em sua faixa. O ouro mantém 4 tentativas em 5 em y -32 e abaixo, mas apenas 2 em 5 acima. Diamantes mantêm 4 tentativas em 5 em y -42 e abaixo, e apenas 6 em 100 acima: quase todos ficam entre y -58 e -42.

Cobre e estanho nunca substituem outro minério. Os outros minérios podem: um minério mais raro vence o bloco que dois deles alcançarem.

## Mineração e fundição

Todo minério precisa de uma picareta de pelo menos o nível abaixo. Com uma mais fraca, ou sem picareta, o bloco quebra e não derruba nada.

{{table ores.mining | Minério | Picareta necessária | Derruba | Funde em | Qualquer | Madeira ou ouro | Pedra ou bronze | Ferro | Diamante | -}}

- Minério de carvão e minério de diamante dão seu recurso na hora, junto com experiência: 1 ponto para carvão, 5 para um diamante.
- Minérios de cobre, estanho, ferro e ouro derrubam a si mesmos. Funda-os em uma [[Furnace]] (10 s cada); a experiência deles sai da fornalha.
- Estanho precisa de uma picareta de pedra, então uma [[StonePickaxe]] vem antes do bronze: três lingotes de cobre e um lingote de estanho fazem 4 [[BronzeIngot]].
- Ouro e diamantes precisam de uma [[IronPickaxe]].

## Ardósia e calcário

Duas rochas crescem em grandes bolsões de 20 a 27 blocos em vez de aglomerados, nos dois tipos de mundo. Elas aceitam qualquer picareta e derrubam a si mesmas, para construção.

| Rocha | y | Bolsões por chunk |
|---|---|---:|
| [[Slate]] | 5 a 30 | 12 |
| [[Limestone]] | 40 a 100 | 8 |

Abaixo de y 0 em um mundo novo, a rocha é [[Gloomrock]]. Minerada, ela derruba [[CobbledGloomrock]], que funde de volta em rocha sombria.

## Encontrando diamantes

- Em um mundo novo, cave até **y -42 e abaixo**, descendo até -58. Isso fica dentro da [[guide:depths|camada da Fornalha]] (abaixo de y -40), onde os hostis são duas vezes mais fortes, e logo acima da lava que preenche toda caverna em y -54 e abaixo.
- Em um mundo antigo, diamantes ficam entre y 5 e 16.
- Um aglomerado de diamante tem de 2 a 6 blocos e há no máximo uma tentativa por chunk: escave túneis longos em uma mesma altura em vez de cavar para baixo.
- Diamantes também aparecem em baús. Um baú de santuário contém de 1 a 3 diamantes 55 % das vezes, e um tesouro enterrado 60 % das vezes (veja [[guide:structures|estruturas]]). Um hostil morto na camada da Fornalha derruba um 1 vez em 20.

## Encontrando ouro

- Em um mundo novo, o ouro fica de y -60 a -8, e é duas vezes mais comum em y -32 e abaixo. Em um mundo antigo, procure entre y 5 e 32.
- Hostis mortos na camada da Fornalha derrubam um [[GoldIngot]] 1 vez em 6, e os baús de santuários e tesouros enterrados são ricos em lingotes de ouro.

## Cascalho e sílex

[[Gravel]] quebra com qualquer coisa, mais rápido com uma pá, e derruba um [[Flint]] em vez de si mesmo 1 vez em 10. O cascalho cobre o fundo de mares e lagos mais profundos. O sílex faz [[Arrow|flechas]], a [[Spear]] e [[FlintAndSteel]].

Sílex também cai de [[mob:Roller|Roladores]] (1 em 5) e [[mob:Cinderling|Cinzeiros]] (1 em 10).

module: space
# Les stations orbitales

Une station est une base qui tourne autour de la Terre. Bâtissez-la dans l'espace libre, haut au-dessus du sol, avec tous les blocs du jeu ; fondez-la avec un [[OrbitalCore|noyau orbital]], et dès lors elle file sur son orbite, avec tout ce qu'elle contient, pendant que vous vivez à bord. Voyez [[guide:living-in-space|Vivre dans l'espace]] pour l'air et la combinaison.

## Fonder une station

1. Fabriquez un [[OrbitalCore|noyau orbital]] au sol : fer, verre et cuivre.
2. Montez dans l'espace libre, au-delà de la Voûte et avant l'anneau d'astéroïdes, et bâtissez-y. Tout ce que vous voulez dans la station doit toucher le noyau, face contre face, à travers d'autres blocs : murs, planchers, coffres, machines.
3. Faites un clic droit sur le noyau. L'écran **Fonder une station** demande un nom et une orbite, et donne pour chaque orbite la durée d'un tour, la vitesse de la station et la part de chaque tour qu'elle passe dans l'ombre de la Terre.
4. Appuyez sur **Fonder**. Chaque bloc relié au noyau entre dans la station, avec ce que contiennent les coffres, les fourneaux et les batteries. Vous, les autres joueurs autour et les vaisseaux à côté partez avec elle, à la vitesse que vous aviez : rien ne semble bouger, mais vous êtes désormais à bord.

Une station tient jusqu'à 50 000 blocs, à 256 blocs au plus de son noyau de chaque côté. Là où elle ne peut pas être fondée, l'écran dit pourquoi : trop près du sol, trop près de l'anneau ou d'une planète, hors de l'espace libre, ou trop grande.

## Les trois orbites

- **Basse** : un cercle autour de la Terre passant par l'endroit de la fondation, proche du plan de l'équateur. Plus la station est basse, plus son tour est court.
- **Polaire** : un cercle par le même endroit qui passe au-dessus des deux pôles : elle voit défiler toute la Terre sous elle.
- **Fixe** : la station tourne avec la Terre et reste au-dessus du même endroit du sol, à toute hauteur. Au-dessus d'une Terre qui ne tourne pas, elle reste immobile.

La part d'ombre compte pour les [[SolarPanel|panneaux solaires]] : une station dans l'ombre de la Terre n'en tire rien. Les batteries prennent le relais.

## Vivre à bord

À l'intérieur, une station est le monde ordinaire : coffres, fourneaux, cultures, énergie, signal et mode Architecte marchent comme au sol. Rien ne pèse et il n'y a pas d'air, comme partout dans l'espace libre : scellez des pièces et remplissez-les, portez une combinaison dehors, volez au jetpack. La Terre et le soleil défilent au fil du voyage : sur la plupart des orbites, la Terre cache le soleil une partie de chaque tour.

Casser le noyau ne défait pas la station : elle reste sur son orbite.

## Le poids à bord : le générateur d'aplomb

Un [[GravityGenerator|générateur d'aplomb]] donne à une pièce close le poids du sol. Fabriquez-le avec du fer, du cuivre et une [[Battery|batterie]], posez-le dans un mur de la pièce, sa face tournée vers l'intérieur, et alimentez-le.

- Son poids tire toujours vers le bas, où que la station aille : bâtissez des planchers, pas des murs où se tenir.
- Il prend 2 kW pour 1 000 cases de sa pièce. Mal alimentée, la pièce pèse moins, en proportion ; sans courant, rien.
- La pièce doit être close : ouvrez une porte ou cassez un mur, et elle ne pèse plus rien jusqu'à ce qu'elle soit refermée. Dans une station, une pièce peut compter jusqu'à 32 768 cases, huit fois ce qu'elle peut au sol ou dans l'espace libre : une salle, un hangar.
- Un [[GravityCrystal|cristal de gravité]] proche l'emporte toujours sur lui. Joueurs, animaux et objets lâchés le sentent tous ; l'interface dit combien vous pesez là où c'est moins qu'au sol.

## Hangars

Un hangar laisse entrer et sortir les vaisseaux sans perdre son air.

- Les **panneaux de hangar** ([[HangarPanel|panneau de hangar]]) font sa porte. Des panneaux joints face à face forment une seule porte, de n'importe quelle taille, jusqu'à 1 024 panneaux. Un signal sur l'un d'eux, levier, bouton ou fil, les rentre tous à la fois : un panneau rentré n'est plus qu'un cadre fin que joueurs, vaisseaux et air traversent. Quand le signal cesse, la porte revient, mais jamais sur un joueur ou un vaisseau : elle attend que la voie soit libre.
- Les **rideaux d'air** ([[HangarCurtain|rideau d'air]]) gardent l'air. Reliez-les à un réseau électrique comme toute machine : alimenté, chaque bloc est une nappe de lumière pâle qui garde l'air de la pièce, tandis que joueurs, vaisseaux et objets la traversent. Sans courant, ou arrêté par le signal, un rideau n'est qu'une ouverture. Chaque bloc prend 100 W.

Posez un mur de rideaux juste derrière la porte : ouvrez les panneaux, et le hangar garde son air pendant qu'un vaisseau traverse le rideau. Refermez-les avant que le courant ne manque.

## Le Fil

Une station fixe se tient au-dessus du même endroit du sol, tout le jour : un câble peut les joindre, le Fil, qu’on voit du sol, de l’espace et de la station.

- Pose une [[OrbitalAnchor|ancre orbitale]] dans une station fixe, et une [[GroundAnchor|ancre au sol]] sur le sol juste en dessous, à moins de 32 blocs de l’endroit au-dessus duquel elle se tient. L’une ou l’autre peut venir d’abord : la seconde posée tend le câble, une ligne de lumière du sol à la station.
- L’ancre au sol veut le ciel ouvert : aucun bloc au-dessus d’elle jusqu’en haut du monde, car le câble monte tout droit dans l’air. Elle ne tient que sur le sol de la Terre, ni dans le ciel ni sur un autre monde.
- Une station tient un seul fil, et une ancre au sol une seule station. Une station qui tourne autour de la Terre n’en tient aucun : son câble balaierait le sol.
- Posée là où aucune station fixe ne se tient, une ancre au sol dit où se tient la plus proche. Casse l’une des ancres et le fil disparaît jusqu’à ce qu’on la repose.
- L’ancre orbitale coûte tout le câble : un noyau orbital, des blocs de diamant et des blocs de fer.

Une fois le câble tendu, il porte :

- Clic droit sur l’une des ancres, et une cabine monte le Fil jusqu’à la station, ou le descend jusqu’au sol, en une demi-minute environ, à travers le ciel et l’espace sans écran de chargement. Les joueurs debout sur l’ancre ou tout contre elle montent aussi, jusqu’à cinq par cabine.
- Personne ne descend en route : la cabine te tient et te donne de l’air. Elle ralentit là où le ciel laisse place à l’espace et en arrivant, et tout le monde est posé debout près de l’ancre d’en face, ou dessus si rien ne le porte à côté, sans un bleu.
- Un [[ThreadDock|quai du Fil]] posé contre une ancre (accroupis-toi pour poser un bloc contre elle) est un coffre en deux parties. Ce que tiennent ses deux rangées du haut part le long du Fil, jusqu’à 64 objets par seconde, dans la dernière rangée des quais contre l’ancre de l’autre bout, où il reste : rien de cette rangée n’est renvoyé. Tant que le quai d’en face est plein, ou qu’il n’y en a pas, les marchandises attendent.

## Revenir

Quittez la station en vous en éloignant, au jetpack ou en vaisseau, assez loin de ses blocs : vous voilà dans l'espace libre, toujours lancé à la vitesse de la station. De là, redescendez vers la Terre comme de tout voyage dans l'espace. Pour revenir à la station, volez jusqu'à elle comme jusqu'à un vaisseau : une fois tout près, vous êtes de nouveau à bord.

# Véhicules

Bateaux, voitures, avions et dirigeables se construisent bloc par bloc, puis la physique les anime : un véhicule flotte sur l’eau que sa coque déplace, roule sur ses roues, vole sur ses ailes. N’importe quel bloc peut en faire partie ; quelques pièces le font avancer.

## En construire un

1. Pose un [[VehicleCore|cœur de véhicule]] là où tu veux commencer : il quitte la grille du monde et devient un véhicule d’un bloc, ancré, pour ne pas tomber pendant que tu construis.
2. Pose des blocs contre lui, puis contre ces blocs : ils appartiennent au véhicule, pas au monde. Ils se cassent comme n’importe quel bloc.
3. Place une barre là où le pilote s’assoit : elle regarde vers l’avant du véhicule.
4. Utilise le cœur (bouton droit) la main vide, ou avec un outil, pour lever l’ancre : le véhicule tombe, flotte ou roule. Utilise-le encore pour jeter l’ancre là où il est. Tu entends la chaîne, et une ligne au-dessus de la barre d’objets dit laquelle des deux. Avec un bloc en main, le bouton droit le pose contre le cœur, comme contre n’importe quel bloc.

Chaque pièce se fabrique : le navigateur d’objets montre comment. En Créatif, */vehicle spawn* lance un véhicule tout prêt devant toi : *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* ou *airship*. */vehicle save <nom>* garde le véhicule le plus proche comme plan, que */vehicle spawn <nom>* relance.

## Les pièces

| Pièce | Ce qu’elle fait |
|---|---|
| Barre | Le siège du pilote ; l’avant du véhicule est là où elle regarde |
| Moteur | Donne sa puissance aux hélices et aux roues ; plus de moteurs, plus de puissance. Brûle du carburant |
| Hélice | Pousse dans son sens, dans l’air, et quatre fois plus fort dans l’eau ; il lui faut un moteur |
| Roue | Roule au sol, son axe dans son sens ; celles de l’avant tournent. Mets-les aux coins de la couche du bas : elles tiennent la coque un peu au-dessus du sol |
| Aile | Une plaque qui porte et stabilise quand l’air ou l’eau la traverse |
| Volet | Une aile que le pilote braque : gouverne de profondeur, aileron ou gouvernail selon sa place |
| Ballon | Porte dans l’air et tient l’altitude du véhicule |
| Propulseur | Pousse fort dans son sens, sans moteur ; brûle deux fois plus vite |
| Gyroscope | Garde le véhicule droit et le fait pivoter |

Quand tu tiens une pièce, le véhicule le plus proche montre comment il va bouger : son centre de masse (or), son avant (blanc), le sens de poussée de chaque hélice (vert) et de chaque propulseur (orange), la portance de chaque aile (bleu) et chaque roue.

## Le carburant

Les moteurs et les propulseurs brûlent ce que brûle un fourneau : [[Coal|charbon]], [[Charcoal|charbon de bois]], planches, bâtons, un seau de lave. Utilise un combustible sur un moteur ou un propulseur (bouton droit) pour en verser un dans le réservoir du véhicule, qui tient vingt charbons ; accroupi, tu poses un bloc contre lui à la place. Un moteur à pleine puissance brûle un charbon en 80 secondes, comme un fourneau ; au ralenti ou à l’ancre, un véhicule ne brûle rien. À sec, ses moteurs et ses propulseurs s’arrêtent ; les ballons, les ailes et les gyroscopes n’en ont pas besoin. Un véhicule lancé par */vehicle spawn* part le plein fait, et un véhicule piloté en Créatif ne brûle rien.

## Flotter

Chaque bloc pèse le poids de sa matière : les planches flottent, la pierre et le fer coulent. L’air enfermé par la coque compte aussi : une cale fermée de tous côtés et ouverte seulement par le haut fait flotter une coque lourde, jusqu’à ce qu’un trou dans son fond ou ses flancs laisse entrer l’eau.

## Les bateaux

Un bateau peut se construire en modules de coque, chacun une pièce de coque entière de 3, 5 ou 7 blocs de large : une étrave, autant de sections que tu veux, une poupe. Pose la première contre le flanc d’un [[AnchorWinch|guindeau]], le cœur du bateau (utilisé à main nue, il mouille ou lève l’ancre, comme un Cœur de véhicule), et les suivantes contre la précédente. Sur le pont vont un [[HelmSeat|poste de pilotage]], une [[ShipWheel|barre à roue]] ou une [[Wheelhouse|timonerie]], des barres tournées vers l’avant, un [[Cabin|rouf]] et des [[Lifeboat|canots de sauvetage]].

- Un [[OutboardMotor|moteur hors-bord]], sur le tableau arrière, est un moteur et une hélice en un : il brûle du carburant et pivote quand tu tournes.
- Une [[ShipScrew|hélice et son safran]], sous la poupe, pousse plus fort qu’une hélice mais demande des moteurs ; son safran ne fait tourner le bateau que s’il avance. Une [[ShipFunnel|cheminée]] est un moteur qui en vaut trois.
- Un [[SailMast|mât et sa grand-voile]] ne demandent aucun carburant : avancer hisse la voile, et le vent du large pousse le bateau, au mieux vent de travers, un peu moins vent arrière, et pas du tout face au vent. Le vent tourne lentement en quelques jours.
- Un [[Foresail|beaupré et ses voiles d’avant]] à la proue, un foc et une trinquette, fait porter toutes les voiles du bord plus près du vent : un bateau qui en a un remonte plus haut avant d’être bout au vent, et va mieux au près.
- Le vent fraîchit sous la pluie, et souffle le plus fort dans un orage. Les voiles prennent un ris, puis un second, à mesure qu’il fraîchit : elles descendent un peu et poussent moins, si bien qu’un bateau dans la tempête avance à peu près comme par bonne brise, et reste debout.
- À la barre d’un bateau à voiles, la rose des vents dans le coin montre d’où vient le vent par rapport à l’étrave, sa force, l’allure (vent arrière, grand largue, vent de travers, bon plein, au près, bout au vent), ce que portent les voiles à cette allure, et les ris pris. La flamme en tête de mât flotte au vent, et le vent strie l’eau autour de toi, d’autant plus qu’il souffle fort.

Une teinture utilisée sur une coque, une timonerie, un rouf, une cheminée ou un canot de sauvetage le peint, une teinture par module : les teintures bleues donnent le bleu marine, blanche et gris clair le blanc, rouge, orange, rose et magenta le rouge, verte et vert clair le vert, noire et grise le noir, et marron ou jaune ramènent le bois verni. Les coques prennent la couleur sur leurs œuvres mortes, avec une ligne de flottaison qui s’en détache ; les superstructures sur leurs parois, avec un liseré assorti. L’antifouling, les ponts et le laiton restent comme ils sont.

Sous le pont, un bateau peut avoir des pièces. Les coques de 5 et 7 blocs ont des pièces creuses : des [[HollowHull|sections de cale]], une [[HullBulkhead|cloison étanche]] pour fermer chaque bout d’une cale, et une [[HullCompanion|descente]], dont l’écoutille ouverte et l’échelle te mènent en bas et te ramènent. La cale fait 2 blocs de haut : marches-y, construis-y, mets-y des couchettes, des coffres ou une salle des machines. L’air qu’elle enferme fait flotter le bateau aussi haut qu’une coque pleine, et la quille lestée dessous le garde droit. L’eau n’entre pas par l’écoutille, mais un trou sous la ligne de flottaison noie la cale.

Au large, une houle court sous les bateaux : ils montent, tanguent et roulent avec elle, un petit bateau plus qu’un grand navire, et plus encore sous la pluie et l’orage ; les mares et les baies étroites restent calmes. Un bateau en route jette des embruns par l’étrave et laisse derrière lui un sillage d’écume qui s’efface. On entend l’eau claquer sur la coque, et une coque en bois grincer quand elle roule.

Les grands navires se construisent avec les coques de 9 blocs : une [[GreatBow|étrave de grand navire]], des [[GreatHull|coques de grand navire]] et une [[GreatStern|poupe de grand navire]], et sous le pont des [[GreatHollowHull|sections de cale de grand navire]], une [[GreatBulkhead|cloison étanche de grand navire]] et une [[GreatCompanion|descente de grand navire]], dont la cale fait 3 blocs de haut. Sur leur pont :

- Un [[PassengerDeck|pont de cabines]], de 7 blocs de large et 5 de long, s’empile sur le toit de celui du dessous : deux ou trois font les ponts d’un paquebot. Une [[ShipBridge|passerelle]] au sommet est la barre, ses ailerons jusqu’aux flancs du navire.
- Une [[DeckCrane|grue de pont]] : utilise-la la main vide et elle hisse ce que tient le contenant à terre le plus proche (un coffre sur le quai, à 10 blocs autour et 9 en dessous au plus) dans le contenant de bord le plus proche, autant qu’il en tient ; utilise-la accroupi pour ramener la cargaison à terre. Sa flèche pivote, son crochet descend prendre la charge et la porte de l’autre côté ; elle est occupée quelques secondes.
- Une [[SternRamp|rampe arrière]] se dresse en porte à la poupe. Utilise-la pour l’abaisser : son bout vient se poser sur le quai ou la rive derrière, ou pend au-dessus de l’eau. Monte une voiture dessus, arrête-toi sur le pont, et la voiture voyage avec le navire, où qu’il aille, jusqu’à ce que tu en redescendes. Utilise encore la rampe pour la relever, si rien ne la gêne.

Le `ferry` et le `liner` sont construits ainsi : `/vehicle spawn ferry`, `/vehicle spawn liner`.

## Sous la mer

Un sous-marin se construit en coques épaisses, de 5 de large et 5 de haut : une [[PressureBow|étrave de sous-marin]], des sections de [[PressureHull|coque épaisse]], une [[PressureStern|poupe et hélice de sous-marin]] pour fermer la coque, et entre elles des [[BallastTank|caisses de ballast]]. Chaque section abrite une pièce de 3 de large et 2 de haut sur un plancher de batteries ; des sections bout à bout la partagent, et une caisse de ballast, l’étrave ou la poupe la ferme. Des [[PortholeHull|hublots]] laissent voir la mer, un [[ConningTower|kiosque]] porte la voile et l’écoutille, et un [[HelmSeat|poste de pilotage]] sur le plancher de la pièce sert de barre. Son guindeau, le cœur, se pose sur le pont.

- **Plonger.** À la barre, s’accroupir remplit les ballasts : le bateau s’alourdit et descend. Sauter les chasse, et il remonte. Lâche les deux sous la surface et il garde sa profondeur : ses ballasts prennent ou rendent ce qu’il faut, et ses barres de plongée le tiennent à la hauteur où tu l’as lâché. En surface, les ballasts restent comme ils sont.
- **L’écoutille.** Utilise le kiosque pour ouvrir ou fermer son écoutille, derrière la voile, au-dessus d’une échelle qui descend dans la pièce. Elle ne s’ouvre pas sous l’eau, et les ballasts ne se remplissent pas tant qu’elle est ouverte : ferme-la avant de plonger.
- **Respirer.** L’air de la pièce fermée y reste : l’équipage respire à toute profondeur, et voit la mer par les hublots.
- **L’hélice.** Le moteur électrique de la poupe vaut trois moteurs et brûle le carburant du bateau ; le safran le dirige.
- **Le profondimètre.** À la barre, la ligne au-dessus de la barre d’objets donne la profondeur sous la surface et le remplissage des ballasts.
- Un [[Searchlight|projecteur]] sur le pont jette un faisceau puissant devant le bateau quand il fait route, sous l’eau à toute heure et au-dessus la nuit. Utilise-le pour l’éteindre ou l’allumer.

Une [[DivingBell|cloche de plongée]] pend d’un bossoir au tableau arrière d’un bateau. Utilise-le pour descendre la cloche sur son câble jusqu’à un bloc au-dessus du fond, 24 blocs au plus, et encore pour la remonter. La cloche garde son air à toute profondeur : nage dedans pour respirer, ou descends le long de son câble.

Le `submarine` et le `tender`, qui porte une cloche de plongée, sont construits ainsi : `/vehicle spawn submarine`, `/vehicle spawn tender`. Sur le terrain d’essai, ils flottent au-dessus d’une fosse creusée assez profond pour plonger.

## Le port

Un port se construit en [[QuayStone|pierre de quai]], bordée de [[QuayEdge|bordure de quai]] le long de l’eau, avec des [[Bollard|bollards]] pour s’y amarrer.

- **S’amarrer.** Utilise une [[MooringLine|amarre]] sur un bateau, là où tu veux la tourner, puis sur un bollard ou une [[MooringBuoy|bouée de mouillage]] à moins de 24 blocs : un cordage les relie. Il pend mou tant que le bateau ne bouge pas, et le retient, tendu, contre le vent, la houle et ses propres moteurs. Utilise-la de nouveau sur le bateau, ou à main nue sur le poste, pour larguer l’amarre et la reprendre. Un bateau prend jusqu’à huit amarres. Casse le bollard ou la bouée, et ses amarres cassent et tombent là.
- **Les bouées** se posent dans l’eau : leur flotteur monte et descend avec la houle.
- Une [[LighthouseLantern|lanterne de phare]] éclaire tout le temps, et la nuit elle balaie la mer d’un faisceau qui tourne.
- Une [[Slipway|cale de lancement]] est un chemin de bois graissé : un bateau posé dessus y glisse, dans le sens où elle a été posée, en s’éloignant de qui l’a posée, et part par son bout dans l’eau.
- Un [[ShipGantry|portique de montage]] en tête d’une cale de lancement, à côté de son premier bloc ou un bloc au-dessus, n’y construit que des bateaux, avec ce que tu portes et les coffres à côté de lui (en Créatif pour rien), puis les laisse glisser dans l’eau.

L’exposition des véhicules a un port le long de son bassin : un quai où des bateaux sont amarrés, une bouée, un phare à son bout et une cale de lancement avec son portique.

## Les métiers de la mer

La mer fait aussi vivre :

- Un [[TrawlWinch|portique de chalut]] à la poupe, tourné vers l’avant : utilise-le la main vide pour filer le chalut, et encore pour le virer. Tant que le chalut traîne derrière et que le bateau fait route en pleine mer, sur 6 blocs d’eau au moins, des poissons de mer (cabillauds, maquereaux) arrivent dans les coffres et les cales du bord : d’autant plus qu’il chalute vite et que l’eau est profonde. Il ne prend rien à l’arrêt, dans les mares et les rivières, ni sur les hauts-fonds. Le `trawler` en porte un.
- Un [[CrabPot|casier à crabes]] utilisé sur l’eau coule jusqu’au fond, et une bouée le signale. Sous 3 blocs d’eau au moins, il se remplit lentement de crabes et de homards ; utilise la bouée pour le relever, et le casier reste au fond, appâté de nouveau. Poissons de mer, crabes et homards se cuisent au four.
- Une [[TradePost|capitainerie]] est un coffre qui propose des contrats de livraison : chaque jour, il se remplit de [[CargoCrate|caisses de fret]] à livrer à d’autres capitaineries à 256 blocs au moins, les mêmes pour tous. Mets-les dans la capitainerie à laquelle elles sont destinées (l’infobulle de la caisse dit laquelle) : elle paie en pièces, d’autant plus que la route est longue. Une route demande deux capitaineries, posées par des joueurs.
- Un [[Lifeboat|canot de sauvetage]] utilisé la main vide est mis à l’eau à côté de son navire et devient une embarcation à part entière, avec un hors-bord et un poste de pilotage : mène-le à terre ou vers un autre navire, ramène-le le long du bord, et utilise ses chantiers vides pour le hisser à bord.

## Piloter

Assieds-toi à la barre avec le bouton droit, et quitte-la avec **Quitter les commandes** (F).

| Touche | À la barre |
|---|---|
| Avancer, Reculer | Les gaz, en avant ou en arrière (moins vite) |
| Gauche, Droite | Tourner |
| Sauter | Monter : s’élever sur des ballons, cabrer sur des ailes ; sur une voiture, qui n’a rien pour monter, le frein |
| S’accroupir / descendre en vol | Descendre, piquer |

Pendant que tu pilotes, une ligne au-dessus de la barre d’action donne la vitesse, l’altitude et le carburant qui reste. À la troisième personne, la caméra suit tout le véhicule.

Une voiture que ses roues ne portent pas, deux d’un même côté ou une à chaque bout, repose sur sa coque : la coque frotte le sol et la voiture avance à peine. La ligne au-dessus de la barre d’action le dit ; mets des roues à ses quatre coins.

Une aile posée à plat porte comme si elle était un peu cabrée : un avion construit à plat décolle dès qu’il va assez vite. Cabre pour monter plus tôt.

## À bord

Marche sur un pont en mouvement comme sur la terre ferme : tu vas avec lui, il tourne sous tes pieds et ta vue tourne avec lui. Descends par le bord, ou laisse-le trop pencher, et te voilà de nouveau dans le monde, avec la vitesse qu’il avait.

## Les chocs

Plus un véhicule frappe fort, plus il casse, à partir du point touché :

- **Un atterrissage ou une bosse** ne casse rien.
- **Un choc rude** met des modules en panne : un [[IronIngot|lingot de fer]] répare chacun.
- **Un choc violent** détache des morceaux, les plus tendres d’abord : le verre et la laine avant le bois, le bois avant le fer. Ils restent où ils tombent : démonte-les comme tout véhicule, avec ce que contiennent leurs coffres.
- **À pleine vitesse**, les modules éclatent en [[HullPlate|tôles de coque]], dont quatre redonnent un lingot de fer, et un réservoir qui contient encore de l’ergol explose.

L’équipage est blessé aussi, et ne survit pas au crash le plus violent. Les pieds d’atterrissage encaissent une partie du choc. Deux véhicules qui se heurtent le partagent, et le plus léger souffre le plus. À la barre d’un vaisseau, une alarme dit quand freiner. Un véhicule coupé en deux continue en deux véhicules, chacun avec la vitesse qu’il avait.

Un véhicule écarte qui se trouve sur son chemin ; à plus de 6 blocs par seconde, il le blesse aussi, d’autant plus qu’il va vite.

## Bon à savoir

- Un véhicule s’arrête là où le monde n’est pas chargé autour de lui, et attend.
- Un véhicule est sauvegardé avec le monde, à sa place.

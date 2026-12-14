# Trains

Un chemin de fer à soi, sur des voies qui tournent en vraies courbes : trace la ligne, poses-y une locomotive et ses voitures, allume le feu et conduis. À bord, tout le monde se promène, s’assoit, dort et fait la cuisine pendant que le paysage défile. Les trains n’ont rien à voir avec les [[Rail|rails]] des wagonnets, qui continuent comme avant.

## En cinq minutes

- Fabrique un [[TrackLayer|poseur de voie]] et garde des [[Rail|rails]] dans tes poches.
- Le poseur de voie en main, clic droit au sol là où la ligne commence, avance, clic droit là où elle doit aller, et ainsi de suite.
- Pose une [[LocomotiveCrate|locomotive]] sur la voie, tournée vers là où elle doit partir, puis une [[CoachCrate|voiture]] juste derrière. Elles s’attellent toutes seules.
- Clic droit sur la [[SteamBoiler|chaudière]] avec du charbon en main, plusieurs fois.
- Clic droit sur la [[VehicleHelm|barre]] de la cabine pour t’asseoir, puis avance.

## Poser la voie

{{recipe TrackLayer}}

- **Clic droit** fixe le départ. Chaque clic droit suivant prolonge la voie jusqu’à l’endroit visé, d’un seul arc qui quitte la voie précédente sans angle. Tu la vois avant de la poser : verte quand elle passe, rouge quand elle ne passe pas, et la ligne au-dessus de la barre d’objets dit pourquoi.
- **Clic gauche** oublie le départ. Clic droit près du bout d’une voie pour repartir de là. Vise le bout d’une autre voie pour la rejoindre : c’est ainsi qu’une boucle se ferme.
- **S’accroupir et clic droit** enlève la section visée et rend ses rails. Une voie sous un train reste en place.
- Un rail pose deux blocs de voie. En Créatif, la voie ne coûte rien.
- Une section monte de 4 % au plus, soit 4 blocs sur 100, et une courbe a un rayon de 24 blocs au moins. Vise plus loin pour une courbe plus large.
- Le terrain se prépare tout seul sous la voie : il est creusé dans une colline, comblé dans un creux, franchi sur un pont avec ses piles au-dessus d’une vallée ou de l’eau. Cela ne coûte rien, et aucun bloc n’en sort. Les coffres et les autres blocs qui contiennent quelque chose restent en place : enlève-les toi-même, car un train s’arrête devant.

## Les voitures

- [[LocomotiveCrate]] : une chaudière, et une cabine avec sa barre.
- [[CoachCrate]] : des sièges le long d’un couloir.
- [[SleepingCarCrate]] : des lits et un fourneau.
- [[FreightCarCrate]] : des coffres.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Pose la caisse sur une voie, avec assez de place pour toute la voiture. Deux voitures qui se touchent doucement s’attellent, et l’on passe de l’une à l’autre par les portes des bouts. Clic droit sur un [[Coupler|attelage]], la main vide, pour laisser partir les voitures qui sont derrière.

Une voiture est faite de blocs ordinaires : casse, ajoute, change tout. Les coffres, les tonneaux, les fourneaux et les lits servent à bord, même en marche. On passe la nuit dans un lit à bord, mais on n’y revient pas après une mort : il sera déjà loin.

### Construire la sienne

- Pose un [[Bogie|bogie]] sur une voie : c’est déjà une voiture, longue d’un bloc. Construis dessus et autour.
- Pose un second bogie dans l’alignement du premier, quelques blocs plus loin : la voiture prend alors les courbes par les deux, comme une longue voiture.
- Un [[Coupler|attelage]] à chaque bout, dans l’alignement des bogies, lui permet d’entrer dans un train.
- Avec une [[SteamBoiler|chaudière]] et une [[VehicleHelm|barre]], c’est une locomotive.
- Ne dépasse pas cinq blocs de large, sinon elle frottera dans les tunnels.

## Conduire

- **Avancer, reculer** : un cran de régulateur de plus, ou de moins : quatre en avant, deux en arrière.
- **Gauche, droite** : la voie à prendre au prochain aiguillage.
- **Sauter** : freine tant que la touche est tenue.
- **S’accroupir** : le sifflet.
- **Quitter les commandes** (F) : quitte le siège.

Chaque cran est une vitesse, de 6 blocs par seconde de plus que le précédent. Le régulateur reste où tu le laisses : règle-le, lève-toi et promène-toi dans le train. Il freine tout seul avant le bout de la voie, avant un bloc posé dessus et avant d’autres voitures. Sans personne à la barre, il ralentit aussi pour les courbes.

- **Le feu** : la chaudière brûle tout ce que brûle un fourneau. La pression met une vingtaine de secondes à monter et retombe quand le feu s’éteint. Plus tu tires fort, plus le combustible part vite.
- **La charge** : une chaudière partage sa force entre toutes les voitures. Pour un long train, ou dans une pente, mets-en deux.
- **Les courbes** : plus la courbe est serrée, plus on la prend doucement : 24 blocs par seconde à un rayon de 48, 17 à un rayon de 24. La ligne au-dessus de la barre d’objets te prévient. Un quart plus vite que cela, avec quelqu’un à la barre, et le train quitte les rails.

## Hors des rails

Un train qui déraille continue sur le terrain comme il peut, et casse ce qu’il rencontre. Ses voitures sont toujours là : clic droit sur chacune avec le poseur de voie, près d’une voie, pour la remettre dessus. La règle *derailing* supprime les accidents : */gamerule derailing false*.

## Commandes

Pour les opérateurs : */track lay 100 left 60 90* pose cent blocs tout droit, puis un quart de cercle de rayon 60 vers la gauche ; */track lift* enlève la section la plus proche ; */train spawn locomotive* met une voiture prête sur la voie la plus proche, et */train remove* enlève la voiture la plus proche.

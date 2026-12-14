# Prototype de serveur d’API réseau

## Objectif

Permettre à l’application qui contrôle la MOTU 828 de démarrer dans un second mode où elle sert de serveur sur le réseau local. Le but à terme est de piloter la 828 depuis une télécommande physique, notamment un ESP32.

Le serveur exposera les sources sonores et les sorties disponibles — moniteurs, casque 1, casque 2, puis les éventuelles sorties ajoutées plus tard — sans obliger les clients à connaître les détails internes de CueMix.

## Modes de fonctionnement

- Le mode actuel de l’application reste disponible.
- Un second mode démarre le serveur d’API.
- Un mode hybride combinant les deux est une possibilité ultérieure, pas un besoin du premier prototype.
- Le choix du mode se fera au démarrage. La syntaxe précise des options n’est pas encore définie.

## Interfaces et opérations

Le serveur proposera deux interfaces, toutes deux en lecture et en écriture :

- **REST**, pour consulter l’état et envoyer des commandes ;
- **WebSocket**, pour consulter l’état et envoyer des commandes ; c’est le transport privilégié pour la télécommande ESP32, notamment pour les contrôles interactifs à haute fréquence.

Le WebSocket est envisagé comme un relais simplifié au-dessus de la connexion WebSocket CueMix. Du point de vue de la conception, il s’agit aussi de modéliser une API et des messages de commande/état de type pub/sub. REST et WebSocket devront réutiliser le même modèle de contrôle plutôt que diverger dans leur comportement.

WebSocket est bidirectionnel : le client peut envoyer une commande et recevoir sa réponse, mais le serveur peut aussi envoyer de lui-même un changement d’état. Le protocole devra rendre ces deux types de messages faciles à distinguer.

Le modèle envisagé combine les **actions** envoyées par les clients, auxquelles le serveur répond directement, et les **changements d’état** publiés par le serveur aux clients. Après un `toggleMute` de Headphones #2, la réponse indique le résultat connu de la commande et l’événement d’état diffuse l’état observé à tous les clients. Les deux flux réutilisent la même source d’état CueMix. Une absence de confirmation peut laisser le résultat indéterminé.

Ce modèle de messages reste à concevoir proprement avant l’implémentation : types de messages, association d’une réponse à sa commande, erreurs et resynchronisation après reconnexion ou événement manqué. La diffusion d’état est visée dès le premier essai WebSocket, sans supposer d’emblée un protocole complexe.

REST sera utilisé pour les commandes ponctuelles et les essais, notamment les commandes déclenchées par des switchs. Le WebSocket sera privilégié pour les contrôles interactifs ou fréquents, comme un potentiomètre de volume, et pour recevoir les mises à jour d’état. Pour un contrôle continu, il faudra probablement limiter la fréquence d’envoi côté client et ne garder que la valeur la plus récente lorsque plusieurs changements s’accumulent, plutôt que transmettre chaque variation brute. Les valeurs de cadence et la stratégie exacte restent à mesurer et définir.

Pour la première version, le contrôle du mute de **Headphones #2** proposera les deux opérations : basculer l’état (`toggleMute`) ou fixer explicitement l’état souhaité (`setMute`, activé/désactivé). La réponse vise à retourner l’état observé dans CueMix lorsque c’est possible, sans présenter un envoi comme une confirmation. Les deux opérations seront accessibles via le modèle de contrôle commun ; leur exposition exacte en REST et WebSocket, ainsi que les formats des messages, restent à préciser. Les autres contrôles ne font pas partie du premier essai.

## Proposition de protocole minimal à discuter

Une seule connexion WebSocket par client transportera les commandes, réponses et états de l’ensemble des sources et sorties. Chaque message identifiera l’entité concernée. La connexion de chaque client est distincte de l’unique connexion de notre serveur à CueMix. Multiplier les connexions par source compliquerait notamment l’authentification et les reconnexions ; si nécessaire plus tard, des abonnements filtrés pourront fonctionner sur la même connexion. L’isolation d’un flux très fréquent, tel qu’un vumètre, pourra être étudiée séparément si elle devient nécessaire.

Une seule URL WebSocket (par exemple `/api/v1/ws`) pourrait servir ces échanges. Les « canaux » seraient des catégories de messages, pas nécessairement des connexions ou des files séparées. Pour le premier essai, chaque client authentifié recevrait automatiquement l’état de Headphones #2 : pas de mécanisme d’abonnement explicite à implémenter d’emblée. Chemin et formats ci-dessous sont des propositions, pas une API existante.

1. **État initial** : à la connexion et après chaque reconnexion, le serveur envoie un instantané de son dernier état observé. `null` signifie inconnu, notamment au démarrage ou si la connexion CueMix est perdue ; il ne signifie pas « démute ».

   ```json
   {"type":"state","output":"headphones2","muted":false}
   ```

2. **Commande** : le client choisit un identifiant unique parmi ses commandes en attente. Il permet de reconnaître la réponse, même si d’autres messages arrivent entre-temps.

   ```json
   {"type":"command","id":"42","action":"toggleMute","output":"headphones2"}
   {"type":"command","id":"43","action":"setMute","output":"headphones2","muted":true}
   ```

3. **Réponse** : elle revient uniquement au client demandeur avec le même `id`. Exemple de résultat lorsque l’état demandé a été observé :

   ```json
   {"type":"result","id":"43","status":"observed","muted":true}
   ```

   Une erreur indique par exemple un état initial inconnu pour un toggle. Si aucune confirmation n’est observée dans le délai prévu ou si la connexion est coupée, le résultat est **indéterminé**, et non un échec certain : la commande a pu être appliquée. Les codes et délais restent à définir.

4. **Événement d’état** : le serveur envoie un message `state` à tous les clients connectés lorsqu’il observe un changement, même s’il vient de CueMix ou d’un autre client. La réponse et l’événement peuvent arriver dans n’importe quel ordre ; le client les distingue par leur `type`. L’instantané initial et les événements doivent être ordonnés sans laisser de changement perdu entre les deux.

Le serveur doit traiter de façon cohérente les commandes concurrentes pour une même sortie, en particulier les toggles. Un état observé après une commande ne prouve pas nécessairement qu’elle en est la cause : CueMix ou un autre client peut avoir changé le même réglage. Il faut vérifier ce que CueMix confirme réellement avant de promettre une corrélation fiable. Une commande `setMute` répétée vise le même état ; un `toggleMute` répété peut l’inverser deux fois.

REST pourrait exposer la lecture et les mêmes deux actions sur la même session, mais ses routes et sa réponse restent à concevoir. La synchronisation par instantané suppose que le serveur puisse obtenir un état CueMix à jour : son comportement si l’état est indisponible ou reste périmé doit être vérifié.

## Authentification et jeton

L’accès sera protégé par un jeton généré par l’application et stocké dans le Trousseau Apple. Les clients devront s’authentifier pour lire l’état comme pour envoyer des commandes.

Un flag au démarrage permettra de régénérer le jeton ; le nouveau jeton remplacera celui du Trousseau et invalidera l’ancien. Le nom et le format du flag, ainsi que le mécanisme de présentation du jeton par les clients, restent à définir.

Le but est un accès sur le réseau local. Un accès sans authentification a été évoqué comme possibilité, mais le choix retenu est le jeton ; ne pas exposer un serveur non authentifié par défaut. Les paramètres précis d’écoute réseau restent à décider.

## Réutilisation du code existant

L’API doit réutiliser le modèle de commandes et le mapping CueMix déjà présents, sans recopier la logique mute ni les identifiants du protocole dans les handlers REST/WebSocket. `ControlCommand` représente déjà `SetMute` et `ToggleMute` pour `Headphones2`, et `protocol::encode_action` / `decode_event` savent encoder l’écriture et décoder son événement d’état.

Le serveur aura une session/appareil CueMix unique, propriétaire d’une connexion et d’un `ControlState` : elle reçoit les commandes normalisées de tous les clients, les applique, envoie les trames, reçoit les événements CueMix et publie l’état aux clients concernés. C’est précisément cette session partagée qui permet de multiplexer plusieurs clients derrière une seule connexion CueMix. REST et WebSocket sont des façades vers cette session ; ils ne créent pas chacun leur propre connexion CueMix et ne réimplémentent pas le contrôle. 

Cette passerelle ressemble à un **proxy avec traduction** : dans un sens, elle traduit les commandes de notre API vers CueMix ; dans l’autre, elle interprète les événements CueMix et diffuse les changements d’état utiles. Ce n’est pas un simple relais de trames : elle maintient un état partagé et expose un protocole propre aux clients. Le serveur accepte une connexion WebSocket par client, distincte de sa connexion WebSocket vers CueMix. Les commandes REST rejoignent la même session.

Le code actuel est organisé autour du binaire CLI et son traitement d’événements/commande est en partie dans `main.rs`. Le travail consiste donc à faire évoluer cette orchestration pour qu’elle serve la CLI et les clients réseau, avec une seule autorité sur la connexion et l’état — pas à créer un contrôle parallèle.

Attention : l’application met actuellement à jour son état local lors de l’application de la commande, avant de savoir si l’écriture réseau a réussi. Le serveur devra distinguer une commande envoyée de l’état ensuite observé/confirmé par un événement CueMix ; un toggle échoue aussi si l’état mute initial est inconnu.

## Limites du périmètre initial

- Pas de mode hybride à implémenter d’emblée.
- Pas de protocole pub/sub sophistiqué dans la première version ; seule la diffusion des changements d’état utiles est prévue.
- Le protocole CueMix est non officiel : l’API publique doit exposer des opérations utiles au contrôle de la 828, pas des identifiants ou octets CueMix.
- Les commandes disponibles dépendront des capacités effectivement connues et validées pour la 828.

## Questions à trancher en réalisant le prototype

- Quel est le schéma commun de l’état exposé et quelles autres commandes seront prises en charge ensuite ?
- Quelles routes REST et quelle URL/chemin WebSocket adopter ?
- Quels canaux WebSocket exposer (par exemple les changements d’état), et comment le client s’y abonne-t-il ?
- Quel protocole de messages WebSocket adopter, en séparant clairement commandes/réponses et événements serveur ?
- Comment le client fournit-il le jeton, et comment l’ESP32 le stocke-t-il ?
- Sur quelle adresse et quel port le serveur écoute-t-il ?
- Comment corréler une réponse à sa commande et resynchroniser l’état initial ou après une reconnexion / perte d’événement ?
- Quelle est la syntaxe des options de démarrage pour le mode serveur et la régénération du jeton ?

# Architecture et responsabilités

## Principe directeur

Les responsabilités doivent rester séparées : la télécommande physique ne connaît pas les détails propriétaires de CueMix, et les interfaces utilisateur ne construisent pas directement les paquets du protocole MOTU. Les échanges CueMix observés sont non officiels ; ils doivent rester isolés et remplaçables.

## État actuel

Le prototype `828-remote` est un programme Rust lancé sur l’ordinateur où fonctionne CueMix 5. Il se connecte au WebSocket local de CueMix et contrôle le trim MONITOR. Il propose aussi des contrôles Mute et MONO dont les identifiants sont documentés, mais dont l’effet matériel reste à valider.

Le code est réparti par responsabilité : `src/command.rs` définit l’enum `ControlCommand`, l’état de contrôle et le trait synchrone `Command`, qui applique une intention et produit éventuellement une action abstraite. Le parseur CLI et le décodeur clavier traduisent leurs déclencheurs en cette même enum ; ils ne construisent pas de trames. `src/protocol.rs` centralise les identifiants CueMix nommés, l’encodage des actions et le décodage des événements. `src/main.rs` orchestre les déclencheurs, le transport WebSocket et les événements clavier ; `src/ui.rs` dessine l’interface de contrôle Ratatui compacte et centrée. Ainsi, une future source réseau pourra appeler la même couche de commandes sans dépendre des touches ni du protocole binaire.

L’identifiant MONITOR MONO `139a0000` est confirmé par l’utilisateur. Son effet matériel, sa polarité et l’état initial transmis restent à valider sur la carte ; le mute `139b0000` reste lui aussi non validé.

## Briques cibles

### 1. Interfaces de commande

- **CLI locale (existante)** : paramètres de connexion, commandes ponctuelles (`up`, `down`, `mute`, `unmute`) et interface Ratatui compacte et centrée avec une commande de volume MONITOR rotative, l’affichage des dB et l’état MUTE/MONO. Présente les états et les erreurs à l’utilisateur.
- **API réseau (future)** : reçoit des commandes de la télécommande ESP32 et retourne l’état utile. Elle expose des opérations métier stables, pas des identifiants CueMix ni des octets de protocole.
- Les interfaces appellent la couche de contrôle ; elles ne parlent pas directement au WebSocket CueMix.

### 2. Contrôle métier

Définit des opérations indépendantes du moyen de transport, par exemple : régler le niveau MONITOR, augmenter/diminuer le niveau, activer/désactiver le mute, basculer le MONITOR mono/stéréo, consulter l’état connu. Cette couche porte les limites, la sémantique et les conversions d’unités.

La relation `dB = -trim` est une observation empirique confirmée pour la configuration actuelle de l’utilisateur, pas une règle officielle MOTU. Les valeurs d’état inconnues doivent rester inconnues : ne pas inventer un état pour effectuer un toggle (mute ou mono).

### 3. Adaptateur CueMix 5 (existant, à isoler)

Seule brique autorisée à connaître le WebSocket CueMix, ses identifiants binaires, le format des paquets et leur interprétation. Elle traduit les opérations métier en messages CueMix, maintient la connexion et remonte les événements/états. Elle doit tolérer l’absence de réponse, les déconnexions et les valeurs non reconnues.

Les identifiants et trames non documentés officiellement restent confinés dans cet adaptateur et sont référencés dans `cuemix-protocol.md`. Les contrôles non validés sur le matériel doivent être marqués comme tels.

### 4. Service passerelle (futur)

Tourne sur l’ordinateur connecté à CueMix 5. Il relie l’API réseau à la couche de contrôle, et donc à l’adaptateur CueMix. Il ne doit pas devenir un second endroit où l’on réimplémente le protocole MOTU. L’exposition réseau, l’authentification éventuelle et le choix du transport (HTTP, WebSocket ou autre) restent à spécifier avant son implémentation.

Le programme actuel n’est pas encore un proxy réseau : il contrôle CueMix localement et ne relaie pas les requêtes d’un autre appareil.

### 5. Télécommande ESP32 (future)

Lit les potentiomètres et boutons, applique le traitement matériel nécessaire (par exemple filtrage et anti-rebond), puis envoie des commandes métier via l’API réseau. Elle ne contient ni identifiants CueMix, ni logique de paquets propriétaires, ni décision sur la traduction des paramètres CueMix.

## Schéma

```mermaid
flowchart LR
    CLI["CLI locale<br/>(existante)"] <--> CTRL["Contrôle métier<br/>(à extraire)"]
    CTRL <--> ADAPTER["Accès CueMix 5<br/>(à isoler)"]
    ADAPTER <--> CQM["CueMix 5"]
    CQM <--> MOTU["MOTU 828"]

    ESP["Télécommande ESP32<br/>(future)"] <-.-> API["API réseau<br/>(future)"]
    API <-.-> GW["Service passerelle<br/>(futur)"]
    GW <-.-> CTRL
```

Les traits pleins représentent le chemin local actuel ; les pointillés représentent les briques réseau à construire. Les flèches dans les deux sens représentent les commandes vers la carte et les états remontés vers les interfaces.

La CLI locale réutilise le contrôle métier et l’adaptateur, sans passer par l’API réseau.

## Règles d’évolution

- Ne pas coupler l’ESP32 au protocole propriétaire CueMix.
- Ne pas faire dépendre la logique métier des touches clavier, du transport réseau ou des octets CueMix.
- Centraliser les identifiants, encodages et décodages CueMix dans l’adaptateur.
- Séparer l’état confirmé par CueMix de l’état simplement demandé par une interface.
- Tester les conversions, limites, états inconnus et encodages sans matériel ; documenter séparément les validations matérielles.
- Ne choisir le protocole réseau, l’authentification et le déploiement du service passerelle qu’au moment de spécifier cette brique.

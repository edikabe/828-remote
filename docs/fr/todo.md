# TODO

## À faire

- [x] Documenter le protocole de communication local avec CueMix 5 : [notes de protocole](cuemix-protocol.md).
- [x] Configurer l’hôte, le port et le numéro de série avec les options CLI ou des variables d’environnement.
- [x] Ajouter un mode interactif au clavier avec affichage du niveau MONITOR et pas large de 3 dB via Maj+flèche.
- [x] Remplacer l’affichage sur une ligne par un carrousel Ratatui compact et centré pour MONITOR, HEADPHONES #1 et HEADPHONES #2, avec un écran LCD inspiré de la 828 et un cadran dB à arc cyan représentant le réglage de volume (pas un vumètre), le suivi du MUTE par sortie (HP1 `0404000a` et HP2 `0404000c` confirmés par trace) et le MONO de MONITOR ; les bascules mute casque exigent un état connu, HP1 n’a pas de contrôle MONO et aucun mapping mono HP2 n’est connu à ce stade.
- [x] Mémoriser la dernière sortie sélectionnée comme état local dans `$XDG_STATE_HOME/remote-828/last-output` ou le dossier d’état de repli du système, puis la restaurer au lancement ; utiliser MONITOR en l’absence d’état sauvegardé.
- [x] Vérifier empiriquement dans CueMix la conversion MONITOR utilisée par le programme : trim 0–100 affiché comme 0 à −100 dB (correspondance rapportée par l’utilisateur, non officielle).
- [x] Ajouter les commandes `mute` / `unmute` et la bascule interactive `m` pour le mute MONITOR.
- [ ] Vérifier sur la 828 la polarité, l’état initial et l’effet réel de l’identifiant mute `139b0000`.
- [ ] Vérifier les trims casque HP1 `1388000f` / `1388000b` et HP2 `1388000d` / `13880009`, la nécessité des deux écritures et la conversion `dB = -trim` sur la carte.
- [x] Confirmer l’identifiant mute Headphones #1 `0404000a` grâce à la trace ; deux bascules du mute CueMix ont émis les valeurs d’état `01` puis `00`.
- [x] Confirmer l’identifiant mute Headphones #2 `0404000c` grâce à la trace ; deux bascules du mute CueMix ont émis les valeurs d’état `01` puis `00`.
- [ ] Tester sur la 828 les écritures mute `m` du programme pour MONITOR, HP1 et HP2, et confirmer leur effet audible ainsi que leur polarité ON/OFF.
- [x] Ajouter la bascule MONITOR mono/stéréo (`toggle-mono` / touche `o`), en exigeant un état initial connu.
- [x] Confirmer l’identifiant MONITOR MONO `139a0000` (confirmation utilisateur).
- [ ] Vérifier sur la 828 la polarité, l’effet matériel et l’état initial de MONITOR MONO `139a0000` (l’identifiant lui-même est confirmé).
- [x] Confirmer avec l’utilisateur que Headphones #1 ne possède pas de contrôle MONO ; l’interface affiche `N/A` et n’envoie aucune commande.
- [ ] Tracer ou vérifier autrement si Headphones #2 possède un contrôle MONO ; le mapping CueMix-Bridge examiné ne contient pas d’entrée mono HP2, donc l’interface affiche actuellement `N/A`.
- [x] Ajouter la commande passive `trace` pour afficher en hexadécimal les trames WebSocket binaires reçues.
- [x] Ajouter le filtre optionnel `trace --events` pour les événements de paramètre candidats de cinq octets, en conservant les ID inconnus et le mode brut.
- [x] Utiliser `trace` pendant deux bascules du mute Headphones #1 ; l’événement a été diffusé au client passif, le proxy n’a donc pas été nécessaire pour identifier l’ID.

- [x] Identifier le chemin de contrôle réseau officiel : CueMix 5 via le réseau local, avec la 828 connectée en Ethernet (voir [les notes réseau](network-protocol.md)).
- [ ] Lire le guide utilisateur et valider sur la 828 les prérequis précis : découverte réseau, adressage et sécurité/mot de passe.
- [x] Tester avec CueMix 5 les commandes `up` / `down` sur la 828 ; l’utilisateur confirme le fonctionnement du volume MONITOR.
- [ ] Déterminer si MOTU propose une API tierce supportée ; sinon préciser les risques d’utiliser le WebSocket local non documenté de CueMix 5.
- [x] Valider sur la 828 l’identifiant MONITOR `13930000`, le format des messages/valeurs et l’effet réel sur les sorties moniteurs (confirmation utilisateur).
- [x] Choisir Rust pour le programme de contrôle.
- [x] Créer un premier CLI Rust local avec les commandes `up` et `down` (compilation et essai matériel validés).
- [ ] Définir les spécifications de la télécommande physique : ESP32, potentiomètres, boutons et boîtier imprimé en 3D.

# Réseau et contrôle de la MOTU 828 récente

## Contrôle réseau officiel

La MOTU 828 récente se connecte au réseau par **Ethernet**. La documentation MOTU indique que CueMix 5 peut contrôler l’interface depuis d’autres ordinateurs ou appareils mobiles connectés au même réseau local. Le Wi-Fi est celui du réseau auquel ces appareils et l’ordinateur utilisant CueMix 5 sont connectés ; la 828 elle-même est reliée par Ethernet.

CueMix 5 permet de contrôler les réglages et le mixage. La documentation commerciale mentionne la gestion de l’accès réseau et la possibilité de définir un mot de passe.

## Programme actuel et portée du WebSocket local

Le prototype `828-remote` se connecte au WebSocket local utilisé par CueMix 5, sur l’ordinateur où tourne l’application. L’endpoint est de la forme `ws://127.0.0.1:1281/<numéro-de-série>`. Le fonctionnement du contrôle MONITOR a été confirmé localement sur la 828 de l’utilisateur.

Cet endpoint est une interface locale non documentée par MOTU, pas une API réseau officiellement supportée. `127.0.0.1` désigne la machine qui exécute CueMix 5 ; cela ne prouve pas qu’un client distant puisse joindre directement le WebSocket, ni que modifier l’hôte suffise. Le format des messages et les contrôles effectivement validés sont décrits dans [Protocole de communication avec CueMix 5](protocole-cuemix.md).

## Prérequis identifiés et points à vérifier

- La 828 doit être alimentée et connectée par Ethernet au réseau local.
- L’ordinateur qui héberge/utilise CueMix 5 doit avoir accès à ce réseau ; les appareils de contrôle sans fil doivent être sur le même réseau.
- CueMix 5 doit être installé et fonctionner sur l’ordinateur qui exécute le prototype local.
- Vérifier les réglages de découverte réseau et le mot de passe dans CueMix 5 / la configuration de la 828.
- La méthode exacte de découverte et d’adressage, ainsi que les éventuelles restrictions réseau, restent à valider avec le guide utilisateur et sur l’appareil.

## État des connaissances

| Sujet | État |
|---|---|
| Contrôle opérateur via CueMix 5 sur le réseau local | Confirmé par MOTU |
| Connexion de la 828 au réseau | Ethernet |
| Connexion locale du prototype au WebSocket de CueMix 5 | Fonctionnement confirmé sur la 828 de l’utilisateur |
| Accès distant direct au WebSocket local | Non établi ; ne pas supposer qu’il est accessible sur le réseau |
| API publique documentée/supportée par MOTU pour un client tiers | Non identifiée |
| Contrôle MONITOR via le WebSocket local | Identifiant, écriture et effet confirmés sur la 828 de l’utilisateur ; détails dans [les notes de protocole](protocole-cuemix.md) |
| MIDI CC ou autre commande MIDI pour le contrôle MONITOR | Non confirmé ; ne pas supposer |
| Découverte, authentification et adressage précis | À vérifier dans le guide et sur l’appareil |

## Prochaines vérifications

1. Consulter le [guide utilisateur de la 828](https://motu.com/en-us/products/828/getting-started/) et les informations CueMix 5.
2. Tester CueMix 5 depuis un ordinateur et un appareil sur le même réseau ; noter la configuration Ethernet, la découverte et les options de sécurité.
3. Vérifier si MOTU documente ou supporte une interface tierce pour CueMix 5.
4. Ne développer un accès réseau direct depuis l’ESP32 qu’après avoir spécifié une passerelle, son authentification et son modèle de sécurité ; ne pas exposer directement le WebSocket local.

## Sources officielles

- [Page produit MOTU 828](https://motu.com/en-us/products/828/) — fonctionnalités de la 828 et sécurité réseau.
- [Spécifications MOTU 828](https://motu.com/en-us/products/828/specs/) — contrôle Wi-Fi via CueMix 5 sur le réseau et réglages de mixage.
- [Démarrage et téléchargements MOTU 828](https://motu.com/en-us/products/828/getting-started/) — guide utilisateur et logiciel CueMix 5.

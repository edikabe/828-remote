# Protocole de communication avec le démon CueMix 5

## Périmètre

`828-remote` ne communique pas directement avec la MOTU 828. Il se connecte au service WebSocket local (démon) utilisé par CueMix 5, qui relaie ensuite les réglages vers l’interface. L’endpoint utilisé par le prototype est de la forme `ws://127.0.0.1:1281/<numéro-de-série>` ; le numéro de série est un paramètre de routage, pas un secret d’authentification.

MOTU documente le contrôle de la 828 avec CueMix 5 sur le réseau local, mais ne publie pas de spécification pour ce WebSocket local ni pour ses trames binaires. L’endpoint en loopback ne prouve pas qu’un client distant puisse joindre directement ce service. Le prototype doit donc être lancé sur la machine où CueMix 5 fonctionne ; toute utilisation avec un hôte distant reste à vérifier.

## Messages observés

Les messages binaires observés utilisent un identifiant de paramètre sur quatre octets. Une écriture simple a la forme :

```text
[identifiant (4 octets)] [00] [taille du payload (1 octet)] [valeur]
```

Pour le trim MONITOR, le prototype envoie une valeur sur un octet :

```text
13 93 00 00 00 01 <trim>
```

Les événements MONITOR reçus par le programme comportent cinq octets : l’identifiant sur quatre octets, puis la valeur sur un octet. Ce format est observé et implémenté pour les paramètres utilisés par le prototype ; il ne constitue pas une grammaire générale officiellement publiée par MOTU.

## Paramètres actuellement utilisés

| Paramètre | Identifiant | Encodage / état | Validation |
|---|---|---|---|
| Trim MONITOR | `13930000` | Valeur sur 1 octet, bornée à 0–100 ; plus le trim est bas, plus le niveau est fort | Confirmé fonctionnel par l’utilisateur sur sa 828 |
| MONITOR mono/stéréo | `139a0000` | Valeur binaire observée dans l’événement ; bascule autorisée uniquement si l’état est connu | Identifiant confirmé par l’utilisateur ; polarité et effet matériel restent à vérifier |
| Mute MONITOR | `139b0000` | Valeur binaire observée dans l’événement ; bascule autorisée uniquement si l’état est connu | Identifiant, polarité et effet matériel restent à vérifier |

Le programme affiche `dB = -trim`. Cette correspondance a été vérifiée empiriquement par l’utilisateur dans CueMix 5 sur sa configuration ; ce n’est pas une conversion officielle publiée par MOTU.

Les identifiants, encodages et décodages sont centralisés dans `src/protocol.rs`. Les intentions de contrôle sont définies séparément dans `src/command.rs`, sans identifiants ni octets CueMix.

## Limites et précautions

- Le WebSocket et le format binaire sont non documentés officiellement, susceptibles de changer et sans garantie de compatibilité entre versions de CueMix 5 ou modèles MOTU.
- La présence d’un service local ne signifie pas qu’il soit accessible depuis le réseau. Ne pas exposer ce WebSocket directement à Internet ou à un réseau non fiable.
- La découverte, l’authentification, les permissions, la négociation de version et une requête générale de l’état initial ne sont pas spécifiées ici.
- Les bascules mute et mono exigent un état connu ; le programme refuse de deviner cet état. Les contrôles qui ne figurent pas dans le tableau n’ont pas été validés sur la 828 de l’utilisateur.
- Le support officiel du contrôle réseau via CueMix 5 ne constitue pas une garantie de support pour l’API WebSocket locale utilisée par le prototype.

## Références officielles

- [Présentation de la MOTU 828](https://motu.com/en-us/products/828/)
- [Spécifications de la MOTU 828](https://motu.com/en-us/products/828/specs/)
- [Guide de démarrage et téléchargements](https://motu.com/en-us/products/828/getting-started/)

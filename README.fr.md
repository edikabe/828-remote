# 828-remote — télécommande réseau pour MOTU 828

**Langues :** [English](README.md) · Français · [Español](README.es.md) · [Deutsch](README.de.md)

<p align="center">
  <img src="https://cdn-data.motu.com/django_prod/filer_public/47/c7/47c7aa30-d21f-4d4f-954f-8c663ecf3644/828-hero-on-black-bkgnd2.jpg" width="800" alt="Interface audio MOTU 828">
</p>
<p align="center"><sub>Image officielle du produit : <a href="https://motu.com/en-us/products/828/">page produit MOTU 828</a></sub></p>

## Présentation

Ce projet vise à développer une télécommande déportée pour la MOTU 828 récente (modèle 2024, et non l’ancien modèle). L’objectif à terme est de contrôler la carte son à travers le réseau.

## Remerciements

Un grand merci au projet communautaire [CueMix-Bridge](https://github.com/RadekPilich/CueMix-Bridge), dont l’analyse du code a fourni des informations précieuses sur le protocole CueMix et le format des messages. CueMix-Bridge est un projet non officiel et MOTU ne documente ni ne garantit ce protocole. Voir les [notes sur le protocole CueMix 5](docs/fr/cuemix-protocol.md) pour les détails techniques et les limites.

## Première étape : prototype local en Rust

Le programme **828-remote** se connecte au WebSocket de CueMix 5. Le paquet Cargo s’appelle `remote-828`, car Rust n’autorise pas les noms de paquet commençant par un chiffre. Sans commande, il ouvre un carrousel Ratatui compact et centré pour MONITOR et HEADPHONES #1, avec un cadran dB en arc cyan inspiré de celui du display frontal de la 828. L’arc montre le réglage de volume, pas un vumètre audio. L’état Mute/Mono dépend de la sortie sélectionnée. ←/→ sélectionne la sortie ; ↑/↓ règle son volume, `m` bascule son mute et `o` bascule MONITOR entre mono et stéréo. Le mono Headphones #1 est indisponible faute d’identifiant connu. Le maintien de ↑/↓ répète toutes les 250 ms dès que le terminal signale la répétition et accélère jusqu’à 2/3/5 dB après 1/3/5 secondes ; Maj+↑/↓ ajuste de 3 dB. `q` ou Échap quitte.

La correspondance `dB = -trim` a été confirmée empiriquement par l’utilisateur sur sa 828. Il s’agit d’une observation, pas d’une spécification officielle du protocole MOTU.

```sh
mise install
mise run build
mise run control --
mise run control -- interactive
```

La touche `m` bascule le mute de la sortie sélectionnée uniquement si son état a été reçu de CueMix ; les états MONITOR et HEADPHONES #1 sont suivis séparément. Les identifiants trim Headphones #1 `1388000f`/`1388000b` et mute `0404000a` proviennent du mapping communautaire CueMix-Bridge et restent à valider sur cette 828. Aucun identifiant mono Headphones #1 n’a été trouvé : `o` n’envoie donc aucune commande pour ce panneau. L’identifiant MONITOR MONO `139a0000` a été confirmé par l’utilisateur, mais son effet/polarité matériel et l’identifiant mute MONITOR `139b0000` restent à vérifier. Les commandes ponctuelles `mute`/`unmute` et `toggle-mono` ciblent toujours MONITOR ; `up` et `down` restent disponibles.

Le numéro de série indiqué dans les exemples (`828E0000XX`) est fictif ; remplace-le par le tien avec `--serial` ou `MOTU_SERIAL`. L’application utilise par défaut `127.0.0.1:1281` :

```sh
mise run control -- --host 192.168.1.20 --port 1281 --serial 828E0000XX interactive
mise run control -- --host 127.0.0.1 --port 1281 --serial 828E0000XX up
mise run control -- mute
mise run control -- unmute
mise run control -- toggle-mono
```

La configuration peut également être fournie par variables d’environnement :

```sh
export MOTU_HOST=127.0.0.1
export MOTU_PORT=1281
export MOTU_SERIAL=828E0000XX
mise run control -- up
```

Remplace le numéro fictif par le tien. `MOTU_HOST`, `MOTU_PORT` et `MOTU_SERIAL` sont utilisés sauf si l’option CLI correspondante les remplace. Sinon, `MOTU_WS_URL='ws://127.0.0.1:1281/828E0000XX'` remplace l’URL complète, y compris les options de connexion CLI. Pour afficher l’aide : `mise run control -- --help`.

Le contrôle MONITOR et les commandes `up` / `down` ont été confirmés fonctionnels par l’utilisateur sur sa 828. Les autres paramètres CueMix n’ont pas encore été validés. Voir les [notes sur le protocole de communication CueMix 5](docs/fr/cuemix-protocol.md).

## Objectif à terme

Construire une télécommande physique comprenant notamment :

- un ESP32 ;
- des potentiomètres et des boutons ;
- un boîtier conçu pour être imprimé en 3D (PLA ou autre matériau).

## Documentation

- [Architecture et responsabilités des composants](docs/fr/architecture.md)
- [Protocole de communication avec CueMix 5](docs/fr/cuemix-protocol.md)
- [Notes sur le protocole réseau](docs/fr/network-protocol.md)
- [Liste des tâches du projet](docs/fr/todo.md)

Les spécifications et les décisions du projet seront consignées dans des fichiers Markdown au fil de son évolution.

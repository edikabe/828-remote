# 828-remote — control remoto en red para MOTU 828

**Idiomas:** [English](README.md) · [Français](README.fr.md) · Español · [Deutsch](README.de.md)

## Descripción

Este proyecto tiene como objetivo desarrollar un control remoto para la MOTU 828 reciente (modelo de 2024, no el modelo antiguo). El objetivo a largo plazo es controlar la interfaz de audio a través de una red.

## Agradecimientos

Muchas gracias al proyecto comunitario [CueMix-Bridge](https://github.com/RadekPilich/CueMix-Bridge), cuyo código proporcionó información valiosa sobre el protocolo de CueMix y el formato de los mensajes. CueMix-Bridge no es oficial y MOTU no documenta ni garantiza este protocolo. Consulta las [notas del protocolo de CueMix 5](docs/protocole-cuemix.md) para conocer los detalles técnicos y las limitaciones.

## Primer paso: prototipo local en Rust

El programa **828-remote** se conecta al WebSocket de CueMix 5. El paquete Cargo se llama `remote-828` porque Rust no permite que los nombres de paquete comiencen con un número. Si no se especifica ningún comando, el programa inicia en modo interactivo: ↑ sube el nivel MONITOR 1 dB, ↓ lo baja y Mayús+↑/↓ cambia el nivel 3 dB. Pulsa `m` para alternar el mute de MONITOR, `o` para alternar MONITOR entre mono y estéreo, y `q` o Esc para salir. La pantalla muestra el nivel en dB, el trim bruto de CueMix (0–100) y el estado de Mute/Mono (ON/OFF, o `?` si se desconoce).

El usuario confirmó empíricamente en su 828 la correspondencia `dB = -trim`. Es una observación, no una especificación oficial del protocolo MOTU.

```sh
mise install
mise run build
mise run control --
mise run control -- interactive
```

La tecla interactiva `m` alterna el mute de MONITOR solo si CueMix ha enviado su estado actual. Los comandos puntuales `mute` y `unmute` fuerzan respectivamente el mute activado y desactivado. `toggle-mono` alterna MONITOR entre mono y estéreo solo cuando se conoce el estado actual. El usuario confirmó que el ID MONITOR MONO `139a0000` es correcto; su efecto en el hardware, polaridad y comportamiento del estado inicial aún deben verificarse en la 828. El ID de Mute `139b0000` y su comportamiento tampoco están verificados. También están disponibles los comandos puntuales `up` y `down`.

El número de serie de ejemplo (`828E0000XX`) es ficticio; reemplázalo por el tuyo con `--serial` o `MOTU_SERIAL`. De forma predeterminada, la aplicación usa `127.0.0.1:1281`:

```sh
mise run control -- --host 192.168.1.20 --port 1281 --serial 828E0000XX interactive
mise run control -- --host 127.0.0.1 --port 1281 --serial 828E0000XX up
mise run control -- mute
mise run control -- unmute
mise run control -- toggle-mono
```

Las opciones de conexión `--host`, `--port` y `--serial` también se pueden definir con `MOTU_HOST`, `MOTU_PORT` y `MOTU_SERIAL`. `MOTU_WS_URL` reemplaza la URL completa. Para ver la ayuda, ejecuta `mise run control -- --help`.

El control MONITOR y los comandos `up` / `down` han sido confirmados como funcionales por el usuario en su 828. Los demás parámetros de CueMix todavía no se han validado. Consulta las [notas sobre el protocolo de comunicación de CueMix 5](docs/protocole-cuemix.md).

## Objetivo a largo plazo

Construir un control remoto físico con componentes como:

- un ESP32;
- potenciómetros y botones;
- una carcasa diseñada para impresión 3D (PLA u otro material).

## Documentación

- [Arquitectura y responsabilidades de los componentes](docs/architecture.md)
- [Protocolo de comunicación con CueMix 5](docs/protocole-cuemix.md)
- [Notas sobre el protocolo de red](docs/protocole-reseau.md)

Las especificaciones y decisiones del proyecto se documentarán en archivos Markdown a medida que avance el proyecto.

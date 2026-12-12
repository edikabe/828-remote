# Red y control de la MOTU 828 reciente

## Control oficial por red

La MOTU 828 reciente se conecta a la red por **Ethernet**. La documentación de MOTU indica que CueMix 5 puede controlar la interfaz desde otros ordenadores o dispositivos móviles conectados a la misma red local. El Wi-Fi lo proporciona la red a la que están conectados esos dispositivos y el ordenador que ejecuta CueMix 5; la propia 828 se conecta por Ethernet.

CueMix 5 permite controlar los ajustes y la mezcla. La información comercial de MOTU menciona la gestión del acceso a la red y la posibilidad de establecer una contraseña.

## Programa actual y alcance del WebSocket local

El prototipo `828-remote` se conecta al WebSocket local utilizado por CueMix 5 en el ordenador donde se ejecuta la aplicación. El endpoint tiene la forma `ws://127.0.0.1:1281/<número-de-serie>`. El control MONITOR se confirmó localmente en la 828 del usuario.

Este endpoint es una interfaz local no documentada, no una API de red con soporte oficial de MOTU. `127.0.0.1` se refiere al equipo que ejecuta CueMix 5; no demuestra que un cliente remoto pueda acceder directamente al WebSocket ni que baste con cambiar el host. El formato de los mensajes y los controles validados se describen en [Protocolo de comunicación con el daemon CueMix 5](cuemix-protocol.md).

## Requisitos identificados y cuestiones pendientes

- La 828 debe estar encendida y conectada a la red local por Ethernet.
- El ordenador que aloja/ejecuta CueMix 5 debe tener acceso a la red; los dispositivos de control inalámbricos deben estar en la misma red.
- CueMix 5 debe estar instalado y funcionando en el ordenador que ejecuta el prototipo local.
- Comprobar los ajustes de descubrimiento de red y la contraseña en CueMix 5 / la configuración de la 828.
- El método exacto de descubrimiento y direccionamiento, así como las posibles restricciones de red, aún deben verificarse con el manual y el dispositivo.

## Conocimientos actuales

| Tema | Estado |
|---|---|
| Control del usuario mediante CueMix 5 en la red local | Confirmado por MOTU |
| Conexión de la 828 a la red | Ethernet |
| Conexión local del prototipo al WebSocket de CueMix 5 | Funcionamiento confirmado en la 828 del usuario |
| Acceso remoto directo al WebSocket local | No establecido; no se debe suponer que es accesible por la red |
| API pública para terceros documentada o respaldada por MOTU | No identificada |
| Control MONITOR mediante el WebSocket local | ID, escritura y efecto confirmados en la 828 del usuario; detalles en las [notas del protocolo](cuemix-protocol.md) |
| MIDI CC u otro comando MIDI para este control | No confirmado; no se debe suponer |
| Descubrimiento, autenticación y direccionamiento exactos | Pendientes de verificación con el manual y el dispositivo |

## Próximas comprobaciones

1. Consultar el [manual de usuario de la 828](https://motu.com/en-us/products/828/getting-started/) y la información de CueMix 5.
2. Probar CueMix 5 desde un ordenador y un dispositivo en la misma red; anotar la configuración Ethernet, el descubrimiento y las opciones de seguridad.
3. Comprobar si MOTU documenta o respalda una interfaz para terceros para CueMix 5.
4. Desarrollar acceso directo desde el ESP32 solo después de especificar una pasarela, su autenticación y el modelo de seguridad; no exponer directamente el WebSocket local.

## Fuentes oficiales

- [Página de producto de MOTU 828](https://motu.com/en-us/products/828/) — funciones de la 828 y seguridad de red.
- [Especificaciones de MOTU 828](https://motu.com/en-us/products/828/specs/) — control Wi-Fi mediante CueMix 5 en la red y funciones de mezcla.
- [Inicio y descargas de MOTU 828](https://motu.com/en-us/products/828/getting-started/) — manual de usuario y software CueMix 5.

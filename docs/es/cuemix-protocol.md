# Protocolo de comunicación con el daemon de CueMix 5

## Alcance

`828-remote` no se comunica directamente con la MOTU 828. Se conecta al servicio WebSocket local (daemon) que utiliza CueMix 5, que después transmite los ajustes a la interfaz. El endpoint del prototipo tiene la forma `ws://127.0.0.1:1281/<número-de-serie>`; el número de serie es un parámetro de enrutamiento, no un secreto de autenticación.

MOTU documenta el control de la 828 con CueMix 5 a través de la red local, pero no publica una especificación para este WebSocket local ni para sus tramas binarias. El endpoint de loopback no demuestra que un cliente remoto pueda acceder al servicio. Por tanto, el prototipo debe ejecutarse en el ordenador donde funciona CueMix 5; el uso de un host remoto aún debe verificarse.

## Mensajes observados

Los mensajes binarios observados usan un ID de parámetro de cuatro bytes. Una escritura sencilla tiene esta forma:

```text
[ID de parámetro (4 bytes)] [00] [tamaño del payload (1 byte)] [valor]
```

Para el trim MONITOR, el prototipo envía un valor de un byte:

```text
13 93 00 00 00 01 <trim>
```

Los eventos MONITOR recibidos por el programa tienen cinco bytes: el ID de cuatro bytes seguido de un valor de un byte. Este formato se ha observado e implementado para los parámetros usados por el prototipo; no es una gramática general publicada oficialmente por MOTU.

## Parámetros utilizados actualmente

| Parámetro | ID | Codificación / estado | Validación |
|---|---|---|---|
| Trim MONITOR | `13930000` | Valor de 1 byte, limitado a 0–100; un trim más bajo produce un nivel más alto | El usuario confirmó su funcionamiento en su 828 |
| MONITOR mono/estéreo | `139a0000` | Valor binario observado en el evento; solo se permite alternar cuando se conoce el estado | ID confirmado por el usuario; la polaridad y el efecto físico aún deben verificarse |
| Mute MONITOR | `139b0000` | Valor binario observado en el evento; solo se permite alternar cuando se conoce el estado | El ID, la polaridad y el efecto físico aún deben verificarse |

El programa muestra `dB = -trim`. El usuario verificó empíricamente esta relación en CueMix 5 con su configuración; no es una conversión oficial publicada por MOTU.

Los IDs, codificadores y decodificadores están centralizados en `src/protocol.rs`. Las intenciones de control se definen por separado en `src/command.rs`, sin IDs ni bytes CueMix.

## Límites y precauciones

- MOTU no documenta oficialmente el WebSocket ni el formato binario; pueden cambiar y no se garantiza la compatibilidad entre versiones de CueMix 5 o modelos MOTU.
- La existencia de un servicio local no implica que sea accesible por la red. No expongas directamente este WebSocket a Internet ni a una red no confiable.
- Aquí no se especifican el descubrimiento, la autenticación, los permisos, la negociación de versiones ni una consulta general del estado inicial.
- Los cambios de Mute y MONO requieren un estado conocido; el programa se niega a adivinarlo. Los controles que no aparecen en la tabla no se han validado en la 828 del usuario.
- El soporte oficial del control de red mediante CueMix 5 no garantiza el soporte de la API WebSocket local que utiliza este prototipo.

## Referencias oficiales

- [Página de producto de MOTU 828](https://motu.com/en-us/products/828/)
- [Especificaciones de MOTU 828](https://motu.com/en-us/products/828/specs/)
- [Guía de inicio y descargas de MOTU 828](https://motu.com/en-us/products/828/getting-started/)

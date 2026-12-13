# TODO

## Tareas pendientes

- [x] Documentar el protocolo de comunicación local con CueMix 5: [notas del protocolo](cuemix-protocol.md).
- [x] Permitir configurar el host, el puerto y el número de serie mediante opciones CLI o variables de entorno.
- [x] Añadir un modo interactivo con teclado, visualización del nivel MONITOR y un paso amplio de 3 dB con Mayús+Flecha.
- [x] Sustituir el estado de una sola línea por un carrusel Ratatui compacto y centrado para MONITOR, HEADPHONES #1 y HEADPHONES #2, con pantalla LCD inspirada en la 828 e indicador de dB con arco cian para el ajuste de volumen (no es un medidor de audio), seguimiento MUTE por salida (ID HP1 `0404000a` y HP2 `0404000c` confirmados por traza) y MONO de MONITOR; los mutes de auriculares solo se alternan con estado conocido, HP1 no tiene control MONO y por ahora no se conoce ningún mapping MONO para HP2.
- [x] Guardar la última salida seleccionada como estado local en `$XDG_STATE_HOME/remote-828/last-output` o en el directorio de estado alternativo del sistema y restaurarla al iniciar; usar MONITOR si aún no hay estado guardado.
- [x] Verificar empíricamente en CueMix la conversión MONITOR usada por el programa: trim 0–100 mostrado como 0 a −100 dB (correspondencia comunicada por el usuario, no oficial).
- [x] Añadir los comandos `mute` / `unmute` y la tecla interactiva `m` para el mute MONITOR.
- [ ] Verificar en la 828 la polaridad, el estado inicial y el efecto real del ID mute `139b0000`.
- [ ] Verificar los ID de trim de auriculares HP1 `1388000f` / `1388000b` y HP2 `1388000d` / `13880009`, si se requieren ambas escrituras y la conversión `dB = -trim` en el hardware.
- [x] Confirmar el ID de mute Headphones #1 `0404000a` mediante la traza; dos cambios de mute en CueMix emitieron los valores de estado `01` y después `00`.
- [x] Confirmar el ID de mute Headphones #2 `0404000c` mediante la traza; dos cambios de mute en CueMix emitieron los valores de estado `01` y después `00`.
- [ ] Probar en la 828 las escrituras mute `m` de la aplicación para MONITOR, HP1 y HP2, y confirmar su efecto audible y polaridad ON/OFF.
- [x] Añadir la alternancia MONITOR mono/estéreo (`toggle-mono` / tecla `o`), exigiendo que se conozca el estado inicial.
- [x] Confirmar el ID MONITOR MONO `139a0000` (confirmación del usuario).
- [ ] Verificar en la 828 la polaridad, el efecto físico y el estado inicial de MONITOR MONO `139a0000` (el ID está confirmado).
- [x] Confirmar con el usuario que Headphones #1 no tiene control MONO; la interfaz lo marca como `N/A` y no envía comandos.
- [ ] Capturar traza o verificar de otro modo si Headphones #2 tiene control MONO; el mapping CueMix-Bridge inspeccionado no contiene una entrada MONO HP2, así que la interfaz muestra `N/A` por ahora.
- [x] Añadir el comando pasivo `trace` para mostrar en hexadecimal los frames binarios WebSocket recibidos.
- [x] Añadir el filtro opcional `trace --events` para candidatos a eventos de parámetros de cinco bytes, conservando los ID desconocidos y el modo raw.
- [x] Usar `trace` al alternar dos veces el mute de Headphones #1; el evento llegó al cliente pasivo, por lo que no hizo falta un proxy para identificar el ID.

- [x] Identificar la vía oficial de control por red: CueMix 5 en la red local, con la 828 conectada por Ethernet (véanse las [notas de red](network-protocol.md)).
- [ ] Leer el manual de usuario y validar en la 828 los requisitos exactos: descubrimiento de red, direccionamiento y seguridad/contraseña.
- [x] Probar los comandos `up` / `down` con CueMix 5 en la 828; el usuario confirmó que funciona el volumen MONITOR.
- [ ] Determinar si MOTU ofrece una API de terceros respaldada; si no, documentar los riesgos del WebSocket local no documentado de CueMix 5.
- [x] Validar en la 828 el ID MONITOR `13930000`, el formato de mensajes/valores y el efecto real en las salidas de monitor (confirmación del usuario).
- [x] Elegir Rust para el programa de control.
- [x] Crear un primer CLI local en Rust con los comandos `up` y `down` (compilación y prueba física confirmadas).
- [ ] Definir las especificaciones del mando físico: ESP32, potenciómetros, botones y carcasa impresa en 3D.

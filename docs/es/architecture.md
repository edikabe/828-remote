# Arquitectura y responsabilidades

## Principio rector

Las responsabilidades deben mantenerse separadas: el mando físico no debe conocer los detalles propietarios de CueMix y las interfaces de usuario no deben construir directamente los paquetes del protocolo MOTU. Los intercambios observados de CueMix no son oficiales y deben permanecer aislados y ser reemplazables.

## Estado actual

El prototipo `828-remote` es un programa Rust que se ejecuta en el ordenador donde funciona CueMix 5. Se conecta al WebSocket local de CueMix y ofrece un carrusel MONITOR / HEADPHONES #1 / HEADPHONES #2. El volumen y el mute corresponden a la salida seleccionada; el mute solo se alterna cuando se conoce su estado. La traza capturó en la 828 del usuario los ID mute HP1 `0404000a` y HP2 `0404000c`; el programa sigue ambos estados y puede enviar escrituras, aunque aún falta probar su efecto desde la aplicación. El usuario confirma que HP1 no tiene control mono; no se conoce actualmente un mapping mono HP2, así que la interfaz marca MONO como no disponible en ambas salidas de auriculares. El usuario confirmó ambos mappings trim de auriculares: HP1 `1388000f`/`1388000b` y HP2 `1388000d`/`13880009`, incluida la escritura de ambos ID. La conversión a dB de auriculares sigue siendo provisional.

El código está separado por responsabilidades: `src/command.rs` define el enum `ControlCommand`, el estado de control y el trait síncrono `Command`, que aplica una intención y puede producir una acción abstracta. El analizador de CLI y el decodificador del teclado traducen sus activadores al mismo enum; ninguno construye tramas. `src/protocol.rs` centraliza los identificadores CueMix con nombre, la codificación de acciones y la decodificación de eventos. `src/main.rs` coordina los activadores, el transporte WebSocket y los eventos del teclado; `src/ui.rs` dibuja el carrusel de salidas Ratatui compacto y centrado; `src/preferences.rs` persiste el último panel seleccionado. Si no hay preferencias, la aplicación abre MONITOR. El archivo contiene solo el nombre de la salida como dato de estado local: `$XDG_STATE_HOME/remote-828/last-output` si está definida `XDG_STATE_HOME`; en caso contrario, macOS usa `~/Library/Application Support/remote-828/last-output`, Windows `%LOCALAPPDATA%\remote-828\last-output` y otros sistemas `~/.local/state/remote-828/last-output`. No guarda el número de serie de la tarjeta. Así, una futura entrada de red podrá llamar a la misma capa de comandos sin depender del teclado ni del protocolo binario.

El usuario confirmó el ID MONITOR MONO `139a0000`. Su efecto en el hardware, la polaridad y el estado inicial recibido aún deben verificarse; el ID Mute `139b0000` tampoco está validado.

## Componentes previstos

### 1. Interfaces de comandos

- **CLI local (existente):** parámetros de conexión, comandos puntuales (`up`, `down`, `mute`, `unmute`) y un carrusel Ratatui compacto y centrado con pantalla LCD inspirada en el display frontal de la 828. Su indicador de dB con arco cian se inspira en el dial de salida del panel frontal de la 828 y representa el ajuste de volumen, no datos de un medidor de audio; un vúmetro estéreo vertical centrado sustituye las pestañas de entrada/salida sin uso y muestra los niveles de salida en tiempo real en una escala dB no lineal provisional (−∞, −48, −24, −12, 0), con más espacio visual intencionado para los niveles altos. El estado MUTE/MONO se mantiene por salida; el MUTE de auriculares solo se alterna cuando se conoce su estado, y MONO no está disponible en las salidas de auriculares. Presenta al usuario el estado y los errores.
- **API de red (futura):** recibe comandos del mando ESP32 y devuelve el estado útil. Expone operaciones de dominio estables, no IDs CueMix ni bytes del protocolo.
- Las interfaces llaman a la capa de control; no se comunican directamente con el WebSocket de CueMix.

### 2. Control de dominio

Define operaciones independientes del transporte, por ejemplo: seleccionar una salida, ajustar su nivel y mute, alternar MONITOR entre mono y estéreo y consultar el estado de cada salida. Esta capa gestiona límites, semántica y conversiones de unidades.

La relación `dB = -trim` se confirmó empíricamente solo para MONITOR; su aplicación a las salidas de auriculares es provisional hasta validarla en el hardware, y la interfaz antepone `~` a esos valores en dB. No es una regla oficial de MOTU. Los estados desconocidos deben seguir siendo desconocidos: no se debe inventar un estado para alternar Mute o MONO.

### 3. Adaptador de CueMix 5 (existente, por aislar)

Es el único componente autorizado a conocer el WebSocket de CueMix, sus IDs binarios, el formato de los paquetes y su interpretación. Decodifica las tramas de medidor `17 70` observadas en niveles relativos por salida; los offsets de bytes están documentados en `cuemix-protocol.md`. Traduce las operaciones de dominio a mensajes CueMix, mantiene la conexión y comunica los eventos/estados. Debe tolerar la ausencia de respuestas, las desconexiones y los valores desconocidos.

Los IDs y las tramas que MOTU no documenta oficialmente permanecen confinados en este adaptador y se describen en `cuemix-protocol.md`. Los controles que no se hayan validado en el hardware deben indicarse como tales.

### 4. Servicio de pasarela (futuro)

Se ejecuta en el ordenador conectado a CueMix 5. Enlaza la API de red con la capa de control y, por tanto, con el adaptador CueMix. No debe convertirse en un segundo lugar donde se vuelva a implementar el protocolo MOTU. Antes de implementarlo habrá que especificar la exposición a la red, una posible autenticación y el transporte (HTTP, WebSocket u otro).

El programa actual aún no es un proxy de red: controla CueMix localmente y no retransmite solicitudes de otro dispositivo.

### 5. Mando ESP32 (futuro)

Lee potenciómetros y botones, aplica el procesamiento de hardware necesario (por ejemplo, filtrado y eliminación de rebotes) y envía comandos de dominio mediante la API de red. No contiene IDs CueMix, lógica de paquetes propietarios ni decisiones sobre la conversión de parámetros CueMix.

## Diagrama

```mermaid
flowchart LR
    CLI["CLI local<br/>(existente)"] <--> CTRL["Control de dominio<br/>(por extraer)"]
    CTRL <--> ADAPTER["Acceso a CueMix 5<br/>(por aislar)"]
    ADAPTER <--> CQM["CueMix 5"]
    CQM <--> MOTU["MOTU 828"]

    ESP["Mando ESP32<br/>(futuro)"] <-.-> API["API de red<br/>(futura)"]
    API <-.-> GW["Servicio de pasarela<br/>(futuro)"]
    GW <-.-> CTRL
```

Las líneas continuas representan el flujo local actual; las discontinuas, los componentes de red que se construirán. Las flechas bidireccionales representan los comandos enviados a la interfaz y el estado devuelto a las interfaces de usuario.

La CLI local reutiliza el control de dominio y el adaptador sin pasar por la API de red.

## Reglas de evolución

- No acoplar el ESP32 al protocolo propietario de CueMix.
- No hacer que la lógica de dominio dependa de las teclas, del transporte de red ni de los bytes CueMix.
- Centralizar los IDs, codificadores y decodificadores CueMix en el adaptador.
- Separar el estado confirmado por CueMix del estado simplemente solicitado por una interfaz.
- Probar conversiones, límites, estados desconocidos y codificaciones sin hardware; documentar aparte las validaciones en el dispositivo.
- Elegir el protocolo de red, la autenticación y el despliegue de la pasarela al especificar ese componente.

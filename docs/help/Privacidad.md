# Privacidad

Tisty no recoge nada. Tampoco guarda nada tuyo en un servidor.

Hay una sola excepción, y la decides tú: un documento que compartes por link va, sellado, a [Folio](https://github.com/rgdevment/Folio-by-Tisty), un servicio aparte.

- Sin cuenta.
- Sin telemetría.
- Sin analítica.
- Sin reportes de fallos.

No es una promesa que tengas que creer: es una propiedad del código, que es [público](https://github.com/rgdevment/Tisty). Si quieres, pásale un monitor de red.

Esta página es un resumen. La política completa, incluidas las partes que no tranquilizan, está en [PRIVACY.md](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md) (en inglés). El razonamiento de seguridad está en [SECURITY.md](https://github.com/rgdevment/Tisty/blob/main/SECURITY.md).

![Software por convicción, no por suscripción: sin cuenta, sin suscripción, sin telemetría, y tus archivos se quedan en tu equipo](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/web/es-10-cierre.png)

## Qué se guarda

Casi todo vive en una carpeta de tu disco. Nada está ofuscado, y nada está en un formato que solo Tisty sepa leer.

Esto es lo que hay, cosa por cosa.

**Tareas y eventos**

Se guardan en JSONL, en texto plano: un registro que solo crece. Se lee con `cat`, se busca con `grep` y se procesa con `jq`.

**Documentos**

Archivos Markdown normales.

**Agentes, si la usas**

Las reglas, skills y memoria de tus agentes, guardadas como documentos.

Si la sincronizas, Tisty escribe además los archivos que lee cada agente. Esos quedan fuera de esta carpeta ([qué lee y cuándo](#tus-agentes-en-la-carpeta-agentes)).

**Versiones anteriores de tus documentos**

- Son Markdown, como los documentos, y están en la carpeta `history`.
- Cada una se guarda 30 días desde que fue reemplazada, o lo que elijas en **Configuración › Documentos y firma › Guardar las versiones anteriores**.
- La más reciente de cada documento no vence. Tampoco vence lo que te devolvería **Volver a lo que decía antes**.
- Se quedan en este equipo: nunca se sincronizan ni van en un paquete.
- Sí van en tus respaldos.

[Cómo funcionan](Documentos#versiones-anteriores).

**Lo que un guardado rechazó**

A veces un guardado no se puede hacer:

- un documento se bloqueó o quedó demasiado largo mientras escribías;
- o el cambio de una tabla llegó cuando ya habías dejado su página, o mientras cambiaba ese mismo lugar.

Lo que no se pudo guardar queda en el almacenamiento de la propia ventana, en este equipo. Ahí sigue hasta que lo vuelvas a poner, lo descartes o elimines el documento en esta ventana.

No se sincroniza, ni va en un respaldo, un paquete o un link.

**Un cambio que quedó a medias**

Si el equipo o Tisty se detiene mientras se escribe un cambio, la última línea del registro puede quedar escrita a medias.

- Antes de leer, Tisty saca esa media línea a `active.torn`, junto al registro, para que todo lo demás se lea como antes.
- Puede llevar palabras de ese cambio, como el título de una tarea.
- Se queda en este equipo: nunca se sincroniza ni va en un paquete o un respaldo. Restaurar un respaldo antiguo que la lleve la deja fuera.
- La ventana, o el agente que llama después, te lo dice una vez.
- Tisty la borra 30 días después de la última media línea apartada.

**Tu diario**

- Es Markdown, como cualquier documento: un libro por año.
- Ningún agente lo ve hasta que lo abres desde el propio Diario, en Tisty 1.48 o más nuevo.
- Nunca se comparte por link.
- Viaja con tu sincronización y tus respaldos, como lo demás, y dentro de un paquete `.tistyx` cuando exportas todo.

**Adjuntos**

Los archivos tal cual, sin modificar.

**La base de Brainsty**

Es cómo se unen tus cosas, las palabras de peso de cada documento y tarea y qué cosas se parecen. Vive en la caché de este equipo.

- Se rehace sola con lo que guardas. Por eso no se sincroniza ni va en un paquete, a Folio o a una exportación.
- Tampoco va en tus respaldos.
- Las tareas ocultas y las descartadas, tu Diario y los documentos de Agentes no dejan ahí palabras.
- De lo demás solo cuenta la prosa: ni el código, ni las rutas, ni las notas de avance de una tarea.

[Cómo funciona](Red-de-Brainsty#parecidos).

**Tus repositorios y sus commits**

Para que un PR guardado en una tarea muestre sus commits, Tisty los lee del git de este equipo.

- Lee los commits de su rama: autor, fecha, mensaje y los archivos que cambian. Y el `origin` del repositorio, como lo reescribe tu configuración de git.
- Nunca consulta GitHub, GitLab ni otro servicio, nunca le pide a git un fetch y no guarda nada de lo que lee.
- Corre git por su ruta absoluta, el primero que está en una carpeta absoluta de tu PATH, así que un git dentro de un repositorio nunca corre en su lugar.
- Nunca cambia tu configuración de git. Para un repositorio de otro usuario te muestra el comando que autoriza solo esa carpeta, y lo decides tú.
- Con un git anterior a 2.44, un clon parcial que dejó fuera árboles todavía puede traerlos al listar esos archivos. Tisty le pide a git que no lo haga, y las versiones nuevas obedecen.
- En un Mac sin las herramientas de desarrollo, Tisty nunca arranca el `git` de Apple, así que nunca aparece el instalador de Apple.
- Si este equipo no tiene git, Tisty te lo dice.
- Para decir si una rama se puede mergear, git calcula la mezcla en una carpeta temporal propia de Tisty, que se borra al terminar. Nunca escribe en tu repositorio.
- En un Mac, si no dejaste que Tisty leyera esa carpeta, te lo dice, y **Abrir Ajustes del Sistema** te lleva a Privacidad y seguridad › Archivos y carpetas. macOS pide ese permiso también en español y francés.
- Cada equipo guarda su propio índice de qué carpeta tiene cada repositorio, `repos.json`, en su caché. Lleva la dirección normalizada del repositorio y las carpetas que elegiste para él.
- Se escribe solo cuando eliges una carpeta, y solo si el `origin` de esa carpeta es ese repositorio.
- No se sincroniza, ni va en un respaldo, un paquete o un link.
- La ventana hace esa lectura solo cuando abres la página de un PR en una tarea en capas.

**La nota de un agente sobre un documento**

Es la que deja un agente con `doc_annotate` (`action: "summarize"`) para el siguiente que lo lea.

- Es un evento más del registro. Por eso viaja a tus otros equipos con la sincronización, a tu nube y a tus respaldos.
- Nunca sale por Folio ni en un `.tistyx`.
- La ventana no la muestra.

[Qué hace cada herramienta](Herramientas-MCP#documentos).

**Configuración local**

Incluye el identificador de este equipo y su clave de firma. La mitad privada de la clave nunca sale del equipo.

**Tu frase, si creas una**

Son las 24 palabras que cifran tu nube.

- Se guardan en el equipo donde la creaste: en el llavero del sistema en macOS, o en un archivo sellado para tu usuario en Windows.
- Nunca se sincroniza, se respalda ni va en un paquete.
- Nadie de Tisty ni de Folio te la pedirá. Si alguien te la pide, es un engaño.

**Lo que compartes por link**

- La llave de cada link y los tokens que lo administran o editan viven en el registro. Así tus otros equipos pueden manejarlo.
- Viajan con tu sincronización. Por eso, quien pueda leer una copia sin cifrar puede abrir esos links.
- Cuando dejas de compartir un documento, los nombres de quienes lo editaron también se quedan en el registro. Así, al volver a compartirlo, se te recuerda quiénes fueron.
- Cuánto pidió esperar Folio a este equipo, y qué documentos compartió hoy por primera vez, se quedan en este equipo.

**Recordatorios agendados en el sistema**

Por cada recordatorio del próximo mes, Tisty le entrega a Windows o macOS la hora, el título de la tarea y su identificador. Así suenan con Tisty cerrado. Se quedan en este equipo.

**El registro de Tisty**

`tisty.log`, en la carpeta `private/`, cuenta lo que hizo Tisty y lo que falló, para poder entender un error.

- Guarda horas, cifras, tamaños, cuánto tardó cada cosa, el tipo de cada error, los nombres de las herramientas MCP que llamó un agente y de ese agente, y una huella de cada uno de tus hooks en vez de su nombre.
- Nunca guarda el texto de tus tareas o documentos, los nombres de tus listas o etiquetas, lo que un agente envió o recibió, ni lo que un hook leyó o escribió. Tu nombre de cuenta va tapado, y también el nombre de un documento o adjunto que aparezca en un error.
- Un cierre inesperado guarda en qué parte del código de Tisty ocurrió y las direcciones de las llamadas que llevaron ahí. Su mensaje, solo si estaba escrito en el código.
- De las bibliotecas que usa Tisty, escucha solo una lista fija: la ventana y sus complementos, las que usan la red y el reloj. Nunca las que leen tu texto, guardan nombres de cuenta o muestran lo que dice una notificación o el portapapeles. Como máximo 200 líneas cada vez que Tisty corre.
- Ocupa unos tres archivos de 1 MB. Como todo lo de `private/`, nunca sale solo de este equipo: sus líneas salen únicamente en un informe que decides compartir.
- Cada vez que se abre la ventana, las líneas que una versión anterior escribió con más que esto se reescriben para dejar solo esto.
- De él sale el [informe para reportar un problema](Configuración#salud).

**Una carpeta `private/`**

Lo que pongas ahí nunca sale del equipo, por ningún camino.

**Nada de tu equipo está cifrado en reposo.**

- La protección son los permisos de tu sistema operativo.
- Es una decisión, no un descuido: el cifrado rompería la unión bloque a bloque de documentos de la que depende la sincronización.
- Lo que Tisty guarda en una nube con la que habla directo es otra cosa: desde la 1.36 lo puedes cifrar con tu frase ([cómo funciona](Sincronizar-y-respaldar#cifrar-tu-nube)).
- Una carpeta que otro programa mantiene al día nunca se cifra.

> [!WARNING]
> **Un registro que solo crece no olvida.** Si una contraseña termina en una tarea, borrar la tarea la quita de lo que ves, no de la historia que hay debajo. Y si ya llegó a la carpeta compartida, está en cada equipo que la bajó, más el historial de versiones de tu proveedor. Deja los secretos fuera, o en `private/`.
>
> Un documento tampoco olvida enseguida. Un texto que borras a propósito sigue en sus [versiones anteriores](Documentos#versiones-anteriores), en cada equipo que lo tenía cuando se reemplazó. Sale de ahí cuando la versión que lo tiene pasa su plazo y no es la más reciente ni lo que te devolvería **Volver a lo que decía antes**. También sale cuando vacías su historial o borras el documento. Los respaldos hechos entretanto lo conservan: los tuyos, y los últimos que Tisty escribe por su cuenta dentro de su carpeta privada antes de un cambio, como cambiar cómo sincronizas.

## Quién puede alcanzar tus datos

Depende de dónde dejes tus cosas:

| Eliges | Quién más puede alcanzarlos |
| :-- | :-- |
| **Solo local** (lo predeterminado) | Nadie |
| **Una carpeta que sincroniza tu cliente de nube** | Ese proveedor, según sus términos |
| **Google Drive, conectado desde Tisty** | Google, según sus términos. Tisty solo ve su propio espacio oculto ahí ([cómo funciona](Sincronizar-y-respaldar#sincronizar-con-google-drive-directamente)) |
| **OneDrive, conectado desde Tisty** | Microsoft, según sus términos ([cómo funciona](Sincronizar-y-respaldar#sincronizar-con-onedrive-directamente)) |
| **Tu propio servidor WebDAV, conectado desde Tisty** | Quien administre ese servidor ([cómo funciona](Sincronizar-y-respaldar#sincronizar-con-tu-propio-servidor-webdav)) |
| **Cualquiera de esos tres, cifrado con tu frase** | Nadie puede leer tus archivos sin tu frase o sin uno de tus equipos. El proveedor sigue viendo sus nombres, tamaños y cuántos equipos tienes, y puede guardar un tiempo versiones anteriores sin cifrar |
| **Una carpeta en hardware tuyo** (NAS, disco externo) | Quien pueda alcanzar ese hardware |
| **Un documento que compartes por link, con Folio** | Quien tenga el link. Folio lo guarda sellado y no puede leerlo, pero ve lo que [la política completa](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md#sharing-by-link) enumera |
| **Un zip de respaldo** | Donde lo pongas |
| **Un informe para un bug, guardado o copiado** | Quien reciba lo que pegas. Es un solo archivo de texto que lees antes: cifras, versiones y las líneas del propio registro, sin texto de tareas ni documentos, sin nombres de listas ni etiquetas, sin nada de lo que envió un asistente y sin rutas reales: tu carpeta sale como `~` y tu nombre de cuenta como `<user>` |
| **Un paquete `.tistyx` que le das a alguien** | Esa persona, y a quien se lo pase |
| **Un `.tistyx` cerrado con seis dígitos** | Quien tenga el archivo y el número |
| **Un agente que dejas entrar** | El servicio con que hable ese agente |
| **Lo que guardas en Agentes** | Lo mismo que tus otros documentos y, si la sincronizas, además cada agente que lee esos archivos y el servicio con que hable, aunque no lo dejes entrar |
| **Una tarea que guardas en tu calendario** | Google o Microsoft, según sus términos; con el Calendario de Apple, la app Calendario de tu Mac y aquello con lo que sincronice |

## Las peticiones de red que hace Tisty

**Por su cuenta:**

Sin que se lo pidas, Tisty hace esto:

- Al abrirse, y una vez al día después, descarga un archivo pequeño para ver si hay una versión más nueva. No envía nada: ni identificador, ni tareas, ni nombre.
- Una copia de la Microsoft Store le pregunta a Windows qué tiene la Store, y lee el catálogo público de la Store para ver qué versión es. Lo hace al abrirse, cada seis horas y cuando tú lo pides. Descarga ese mismo archivo solo si el catálogo no responde.
- Mientras sincronizas con Google Drive, OneDrive o un servidor WebDAV, además lee, como mucho una vez por hora, un archivo pequeño y firmado en GitHub. Ese archivo puede pausar la sincronización o bajar sus límites. No lleva nada tuyo.
- Cuando abres un documento que compartiste y que tiene un idioma que conservaste de otra persona, le pregunta a Folio si ese idioma cambió. Lo hace como mucho cada cuarto de hora.
- Si activas **Instalar actualizaciones automáticamente**, además descarga sola el archivo de la versión y el instalador cuando los hay. Los comprueba con la clave de tu copia, los guarda en su caché y los instala al salir o al abrir Tisty.

**Solo cuando tú lo pides:**

- **Actualizar**, en **Configuración › Ayuda y acerca de**, descarga el archivo de la versión y el instalador. Tisty rechaza cualquier cosa que no esté firmada con la clave que lleva tu copia.
- **Traer la vista previa** en una [tarjeta de enlace](https://markdown.tisty.app/es/enlaces) le pregunta a esa página, una vez, por su título y su imagen.
- **La ayuda** dentro de Tisty (el `?` al pie de la barra lateral) viene con tu versión y no pide nada.
  - Su guía **Markdown de Tisty** (también `F1` mientras escribes) la lee desde [markdown.tisty.app](https://markdown.tisty.app/es/), así que siempre es la última. Sin conexión, muestra la copia que trae tu versión.
  - Sus imágenes se descargan desde GitHub solo cuando presionas **Descargar** sobre la ayuda.
- **Mostrarlas**, en la línea sobre un archivo Markdown abierto desde afuera, le pide a cada dirección que nombra el archivo su imagen: una petición por imagen.
  - No se trae nada hasta que lo presionas.
  - Vuelve a preguntar cada vez que abres el archivo.
  - Rechaza una dirección de este equipo o de tu propia red.
  - Es solo del visor: un documento de tu almacén no dibuja imágenes de internet.
- **Abrir un enlace**, con `Ctrl`/`⌘` + clic mientras escribes o con un clic mientras lees, abre tu navegador.
- **Guardar en mi calendario**, en una tarea, abre en tu navegador la página de Google Calendar u Outlook con el título, el día y la hora, y el enlace de la tarea en la dirección.
  - El evento queda en tu calendario solo si presionas **Guardar** ahí.
  - Tisty no hace esa petición: la hace tu navegador, y la dirección queda en su historial.
  - Con el Calendario de Apple, Tisty deja un archivo `.ics` en su caché y lo abre la app Calendario.
  - La descripción y las notas de la tarea nunca van.
- **Compartir**, en un documento, lee un archivo firmado pequeño en GitHub para saber si [Folio](https://github.com/rgdevment/Folio-by-Tisty) está abierto.
  - Lo que confirmes después va a Folio, cifrado en este equipo. Igual que Sincronizar, Pausar, Dejar de compartir y abrir un link compartido.
  - No se pide nada hasta que lo presionas.
- **Google Drive**, **OneDrive** o **tu servidor WebDAV**, una vez que lo conectas desde la ventana, es adonde Tisty manda tus copias y de donde las trae. Los agentes nunca tocan la red.
- **Revisar un servidor WebDAV**: pasa solo cuando lo conectas. Tisty entra con lo que escribiste y mira su propia carpeta ahí, nada más.
  - Solo se acepta `https://`, salvo hacia este mismo equipo.
  - La contraseña nunca viaja a otra dirección.
- **Revisar el camino a OneDrive** funciona igual que la revisión para Google Drive, más abajo, con una petición a `graph.microsoft.com` que no lleva nada tuyo.
- **Revisar el camino a Google Drive**: pasa solo mientras conectas Google Drive o te mueves a él.
  - Tisty manda una petición al servidor de la API de Google, `www.googleapis.com`, sin cuenta, sin token y sin nada tuyo.
  - Espera como mucho 10 segundos y pasa por el proxy de tu sistema, nunca por fuera de él.
  - Solo le sirve a Tisty para decirte si un proxy, un filtro de tu trabajo o un antivirus se interpone, o si Google mismo tiene problemas.
  - Nunca corre mientras sincroniza.
  - Cuando una ronda de sincronización no logra llegar a Google, Tisty lee la falla de la misma forma, sin mandar nada más. Guarda en este equipo solo una palabra para lo que se interpuso, cuántas rondas seguidas fallaron y desde cuándo, para avisarte cuando dura.
  - Una conexión que se corta a medio traspaso no deja ninguna palabra.

**Widgets y archivos `.html`**

Un [widget](Widgets-en-documentos) no ejecuta nada ni nombra nada fuera de sí mismo. Un archivo `.html` adjunto es solo un archivo: Tisty nunca lo ejecuta.

## Tu identidad al compartir

**Qué es.**

Un par de llaves que Tisty crea en este equipo.

- Una es secreta y nunca sale de tus equipos.
- La otra es pública y solo sirve para comprobar tu firma.

**Para qué sirve.**

Tisty firma con ella cada documento que compartes.

Quien lo abre ve una huella, una serie de números que siempre es la misma para ti. Así sabe que dos documentos vienen de la misma persona y que nadie los alteró.

Puedes firmar con un alias; no tiene que ser tu nombre.

**Qué ve Folio.**

- Tu documento se cifra en este equipo antes de salir.
- La llave que lo abre viaja dentro del link, después del #. Esa parte nunca llega a Folio.
- Así, Folio no puede leer el título ni lo que escribiste.
- Ve tu llave pública, para saber que dos documentos vienen de la misma persona.
- Nunca ve tu nombre ni tu correo.

**Tu frase de 24 palabras.**

Es el respaldo de tu identidad: con ella, tus otros equipos firman como tú.

- Guárdala fuera de Tisty, en papel o en un PDF aparte.
- Si pierdes la frase y todos tus equipos, la identidad no se puede recuperar.
- Nadie de Tisty ni de Folio te la pedirá nunca.

**Si pierdes un equipo.**

1. Abre **Configuración › Seguridad**.
2. En **Tus equipos**, quítalo con **Quitar**.

Su llave deja de valer, y Folio avisa a quien lea lo que firmó después de eso.

## Tus agentes en la carpeta Agentes

En la carpeta **Agentes** guardas como documentos las reglas, las skills y la memoria de tus agentes (Claude Code, Codex, GitHub Copilot, Gemini CLI y Cursor).

- Con **Traer**, solo los copias a Tisty.
- Con **Sincronizar**, Tisty escribe además, por debajo, los archivos que lee cada uno.

Cómo se usa, archivo por archivo y agente por agente, está en [[Agentes|Carpeta-AGENTS]].

**Qué lee y cuándo**

- **Agentes en gris en la barra, y su tarjeta en Configuración › Agentes › Carpeta Agentes** antes de traer nada, solo miran si existe la carpeta de cada agente, como `~/.claude` o `~/.codex`, para decirte cuáles encontró. No miran nada de adentro.
- **Cuando haces clic en Agentes y se abre el aviso de la primera vez**, Tisty solo mira qué archivos hay en las carpetas de tus agentes, con su nombre y su tamaño, para mostrarte la lista.
  - No abre ninguno.
  - Los que empiezan con un punto ni siquiera los lista.
  - Cerrar el aviso con la X o `Esc` no lee nada más.
- **Al entrar en Agentes, también en un equipo que todavía no te dio permiso**, por ejemplo uno al que Agentes llegó traída desde otro equipo, Tisty hace esa misma lista, para saber si hay algo que preguntarte: solo nombres y tamaños, sin abrir ningún archivo.
  - **Buscar de nuevo** en ese equipo hace la misma lista para mostrarte el aviso de la primera vez.
  - Tampoco abre nada antes de tu **Traer** o tu **Traer y sincronizar**.
- **Con Traer o Traer y sincronizar**, abre solo los archivos que marcaste en esa lista y los trae como documentos. Ese permiso vale para este equipo: cada equipo tuyo pide el suyo.
- **Con Traer, Tisty no escribe en los archivos de tus agentes**, ni anota ninguno como escrito por él: quedan como están hasta que elijas Sincronizar.
  - Para mostrarte qué hay para traer, como en **Traer otro archivo** o **Buscar de nuevo**, vuelve a mirar qué archivos hay, con su nombre y su tamaño.
  - Crear en Agentes la subcarpeta de cada agente que encuentra tampoco toca ningún archivo.
- **Después**, abre solo los archivos que corresponden a un documento de Agentes, para ver si cambiaron por fuera y, si sincroniza, para escribirlos. Mientras sincroniza, abre también los que escribió para uno que ya no está, también los que elegiste dejar, para ver si cambiaron.
  - Una skill de **Global** se escribe en cada agente que Tisty encuentra en este equipo, aunque no hayas marcado sus archivos.
  - Una regla con nivel `global` (`agent: global/rule/…`) no se escribe en ninguno, porque no tiene archivo en ningún agente.
  - La regla de un agente puesta en Global se escribe en cada equipo cuando presionas **Aplicar aquí** en él.
  - Cada equipo lee y escribe solo su propia carpeta. Un documento de la carpeta de otro de tus equipos solo se lee aquí. Uno de la raíz, que es para todos, no se escribe hasta que presionas **Aplicar aquí** en este.
  - Un documento es un archivo, palabra por palabra. Solo llegan a un archivo las palabras que escribiste o aprobaste tú.
  - Un cambio por fuera nunca se pisa: queda marcado hasta que tú decides.
  - En `GEMINI.md` solo agrega una línea, `@tisty-rules.md`; el resto del archivo es de Gemini.
- **La memoria que escribe el propio agente** se trae y se muestra, pero Tisty nunca la sobrescribe.
- **Dentro de una distro de WSL**, con un sí propio dado ahí en Configuración › Agentes › Conectados, Tisty escribe en esa distro lo que Agentes escribe en este equipo (nunca los hooks ni la memoria de tus agentes). Con otro sí, escribe también sus propias skills.
  - Escribe solo en la carpeta del usuario por defecto de la distro, nunca en la de root ni en una que esté en una unidad de Windows. Escribe en LF, y nada vuelve desde ella.
  - Ahí lee solo los archivos que escribió, para ver si cambiaron.
  - **Buscar en** pone en marcha una distro detenida para leerla; escribir nunca lo hace por su cuenta.
  - Lo que escribió y tu sí se guardan en `data/agents/`, un registro por distro, junto con el resto del registro propio de este equipo.

**Lo que Agentes nunca trae**

- `settings.json` y los demás archivos de ajustes de tus agentes (`config.toml`, `hooks.json`, `mcp.json`…), salvo el que trae una skill dentro de su carpeta, y ningún archivo de credenciales (`.credentials.json`, `auth.json`, `.env`, llaves `.pem`, `.key` o `id_rsa`…). Los salta por su nombre y nunca los trae.
  - Para Agentes y las skills, solo abre el `settings.json` de Claude Code, con tu sí a Agentes o a las skills de Tisty, para ver si el plugin de Tisty está apagado. No guarda nada de él.
  - Conectar un agente y ponerle sus hooks es otra cosa, con su propia lectura, y la cuenta [Los agentes que conectas](#los-agentes-que-conectas).
  - Un documento de Agentes solo se escribe donde van las reglas, las skills y la memoria de cada agente, nunca en sus archivos de ajustes o de credenciales.
- Un archivo que parece tener un token, una contraseña o una llave privada se revisa en este equipo y queda fuera, con un aviso. La revisión busca formas conocidas y puede no reconocerlas todas: deja los secretos fuera de las reglas de tus agentes.
- Tampoco sigue enlaces simbólicos ni trae archivos de más de 512 kB.

**Qué viaja y qué se queda**

- **Tus documentos de Agentes viajan como los demás**: con tu sincronización, tu nube (cifrada, si la cifraste), tus respaldos y un paquete `.tistyx` que lo lleva todo.
  - Un agente que dejas entrar por MCP los lee como cualquier documento. Pero no los cambia, no los mueve ni crea uno, ni le pone una línea `agent:` a ningún documento tuyo.
  - Solo puede proponerte un cambio, que espera aparte hasta que lo apruebas en la ficha ([cómo](Carpeta-AGENTS#una-propuesta-de-tu-agente)).
  - La propuesta viaja con tus documentos, y nada de ella llega a tus agentes antes de tu aprobación.
  - Si el documento es de la carpeta de otro de tus equipos, el agente lo lee como datos y no como una regla suya para este equipo, y no puede proponer sobre él.
  - La línea `agent:` de un documento de un equipo lleva además el código de ese equipo, que viaja con él.
- **Sincronizando, lo que escribes en Agentes llega a tus agentes**: cada uno lee su archivo y lo envía al servicio con que trabaja, aunque nunca lo conectes a Tisty. Que sincronice o no es de cada equipo, y no viaja.
- **Se queda en este equipo**, en `data/agents/` dentro de la carpeta de Tisty:
  - el permiso de este equipo para Agentes y el de las skills de Tisty;
  - si sincroniza;
  - qué agentes pausaste;
  - qué documentos aplicaste o dejaste fuera en este equipo;
  - cuál de dos documentos manda aquí cuando van al mismo archivo;
  - lo que pasó solo a la carpeta de este equipo al actualizar;
  - una huella de cada archivo que escribió;
  - qué archivos de esos dejaste en tus agentes al eliminar lo que los escribía;
  - y los respaldos.

  Nada de eso viaja con la sincronización, los respaldos ni los paquetes.
- **Antes de sobrescribir** un archivo de tus agentes, Tisty guarda la versión anterior. De cada archivo conserva el original, el respaldo n.º 1, que nunca se borra, y además las últimas 20. No deja copias en las carpetas de tus agentes.

**Dejar de sincronizar sin perder nada**

Con **Traer y sincronizar** o **Sincronizar**, la sincronización queda activa en este equipo.

**Si quieres pausar o dejar de sincronizar**

- Puedes pausarla para un agente o dejar de sincronizar toda la carpeta, con **Dejar de sincronizar** en su botón derecho o en Configuración › Agentes › Carpeta Agentes.
- Ningún archivo de tus agentes se toca y ningún documento se borra.
- Sin sincronizar u oculta de la barra, Agentes no escribe ningún archivo de tus agentes.
- En pausa, Tisty no abre ni escribe esos archivos por su cuenta: quedan como los dejó la última escritura, y tus documentos siguen en Tisty.
- La pausa es de este equipo.

**Si eliminas una regla o una skill**

Eliminar una regla o una skill de Agentes pregunta una vez, en ese momento, si la quitas también de los agentes para los que Tisty la escribió:

- **Quitar también** borra cada archivo después de un respaldo.
- **Solo de Tisty** los deja y los anota en este equipo, listados con **Revisar** en Configuración › Agentes › Carpeta Agentes.

Una copia que cambió por fuera, o que lee un agente en pausa, se queda y se pregunta aparte.

Cuando una regla sale de Agentes de otra forma, o se elimina en otro equipo, Tisty te pregunta en este antes de borrar su archivo.

Sin esas respuestas, Tisty nunca vacía ni borra un archivo de un agente, salvo las copias de sus propias skills, abajo.

**Los hooks de tus agentes**

- Agentes nunca toca los archivos de ajustes de tus agentes. Los hooks sí, y solo cuando tú los pides.
  - En **Configuración › Agentes › Conectados**, encender **Hooks de Tisty** te dice qué archivo va a escribir.
  - Con tu sí, pone ahí los hooks de Tisty, sin tocar el resto de ese archivo.
  - **Corregir** cambia el Tisty al que llaman, y apagarlos los saca.
  - Cuándo se leen está en [Los agentes que conectas](#los-agentes-que-conectas).
- **Tus propios hooks.** Un hook que escribes en Agentes llega a un agente solo así:
  1. Presionas **Registrar** en este equipo.
  2. Dices **Sí, registrar**, después de ver el script entero.

  Tisty guarda una copia del script en su carpeta de datos de este equipo, que no se sincroniza ni va en un respaldo o un paquete. En el archivo del agente pone solo la línea que lo llama.

  El script corre cuando el agente llega a ese momento, o cuando presionas **Probarlo una vez**. Lo que haga, lo hace con tus permisos. Tisty no guarda lo que entra ni lo que sale.

  Para medir cada hook, Tisty guarda una línea por llamada en `cache/hook-runs` en este equipo, por 30 días: el hook, el agente, cuándo, el nombre de la herramienta que llamó el agente, cómo terminó, el código de salida del script, cuánto tardó en total y cuánto tardó el script solo (`script_ms`), si detuvo la llamada o devolvió el turno (`acted`), si al hacerlo escribió algún motivo en stderr (`spoke`, solo ese sí o no, nunca el texto) y los primeros caracteres de la huella del sí con que corrió. Cuando termina un día, la ventana guarda además, junto a sus líneas, una copia compacta en columnas (un archivo `.cols`), con los mismos datos salvo el tiempo del script solo, para medir un mes sin volver a leer cada línea. Se rehace desde las líneas cada vez que cambian y se va con ellas al cumplir los 30 días. Una llamada que pasó sin la revisión del hook deja además una línea en el registro de Tisty. Para decírselo al agente, antes de un comando de terminal mira solo si es un `git push`, `gh pr create` o `gh pr merge`, y guarda solo ese sí o no, en la línea de una llamada que el hook no respondió a tiempo. Nada de eso se sincroniza ni va en un respaldo ni en un paquete. La ventana lee esas líneas para mostrar cómo ha corrido cada hook y su nota, en su página y arriba de **Configuración › Agentes**. Esas líneas se guardan aunque apagues la medición, porque de ellas salen los avisos de lento y sin revisar. **Ahora no** en el aviso de un hook guarda, en el almacenamiento de la ventana en este equipo, el nombre del hook, el motivo y cuándo fue su última llamada sin revisar o, en una nota baja, la nota y los primeros caracteres de la huella de su versión, para no repetirlo.

  **Para la nota, Tisty lee el script** que registraste en este equipo, cada vez que la ventana mira cómo corren tus hooks: busca si parece llevar una credencial, si descarga algo y lo ejecuta, si habla con la red, si lee donde se guardan credenciales, si le responde al agente con lo que imprime y si busca archivos junto a él. La ficha de un cambio que un agente propone a ese hook lee el script propuesto de la misma forma, para mostrarte lo que agrega. Los lee en este equipo, no los envía a ningún lado y no guarda nada de lo que encuentra.

  **Traer uno de tus agentes** lee las entradas de hooks de los archivos de tus agentes, y el script que llama cada una, solo mientras esa lista está abierta. Un hook que traes pasa a ser un documento de Agentes marcado para este equipo, con su script: como cualquier documento de Agentes se sincroniza con tus otros equipos, guarda sus versiones y lo puede leer un agente que conectaste, aunque solo corre donde lo registras. Uno que parece tener una credencial no se copia, y el archivo del agente queda como estaba salvo que, ya registrado el hook, digas que sí a quitar la entrada propia del agente; Tisty guarda el texto de esa entrada en este equipo para volver a ponerla.
- **Los hooks de Tisty.** Tisty trae hooks que puedes encender y apagar cuando quieras, en el agente que elijas. Cada uno ayuda a tus agentes de otra forma, como recordarles completar tareas, actualizar documentos o dejar en Tisty lo que otro va a leer.
  - Para eso leen, en este equipo, el paso que da el agente: la herramienta que llama y el archivo o el comando que usa.
  - Antes de un comando de terminal, miran dónde escribe un archivo de texto y qué archivo le pasa a `git` o `gh` como mensaje o cuerpo (`-F`, `--body-file`, `$(cat …)`).
  - Después de un comando de terminal, miran si fue un `git push`, un `gh pr create` o un `gh pr merge`. Si lo fue, leen del git de este equipo el `origin` de ese repositorio, su rama y su último commit, y el enlace del PR del comando o de lo que imprimió, para que el agente lo anote en su tarea. También miran qué archivo le pasó a `git` o `gh`, para sacarlo de la lista de archivos sueltos.
  - De eso guardan solo marcas: una de que ya se dijo, para no repetirlo, el aviso que el agente aún no recibe, hasta que lo recibe, y qué archivo suelto se entregó.
  - Al empezar una sesión, no miran el estado de git: eso venía con **Retomar** y el **Relevo entre tus equipos**, que están apagados en esta versión, como se dice más abajo.
  - No leen la conversación ni guardan lo que hace el agente. La única excepción es la medición de skills, abajo: en Codex y Copilot CLI miran cada mensaje que envías solo para buscar el nombre de una skill.
  - Solo dejan marcas. Pasados siete días, se borran al empezar una sesión. Las líneas de uso de skills son aparte, abajo.
  - Lo que le entregan al agente, como los títulos de tus tareas abiertas, va adonde va ese agente.
  - Con el **Relevo entre tus equipos** encendido, guardan además lo que dice **Relevo entre tus equipos**, más abajo.
- **Qué sesión escribió el estado de una tarea.** Cada vez que arranca `tisty mcp`, inventa un número al azar para esa conexión, que no dice nada del agente, de la conversación ni de tus archivos, y mientras corre guarda un archivo con ese nombre en la caché de Tisty en este equipo, para que otras conexiones sepan que sigue abierta.
  - Cuando un agente escribe el estado de una tarea, Tisty guarda ahí ese número, el número que el sistema le da al programa del agente mientras corre, y la hora. Pasados siete días, se borran al arrancar la siguiente conexión.
  - Solo sirve para frenar una vez a otra sesión abierta en este equipo antes de que escriba encima de ese estado, marque los pasos de la tarea o la dé por hecha: a esa sesión se le pide dejar una nota, o leer antes la tarea si la tomó.
  - Nunca sale de este equipo, no se sincroniza, no entra en copias de seguridad, paquetes ni enlaces, y nunca se muestra.
- **Retomar y el Relevo, apagados por ahora.** En esta versión los dos quedan fuera de Tisty al compilarlo, no solo ocultos: no hay vista ni ajuste, no se registran las sesiones de los agentes, no se lee git y nada se envía a tus otros equipos. Un archivo que un equipo ya había enviado queda donde estaba y no se lee. Los dos puntos siguientes dicen lo que hacen, por si vuelven.
- **Retomar.** Esta vista muestra las tareas abiertas que tus agentes dejaron a medias. Las lee en tu equipo y no guarda nada nuevo.
  - **Quitar de Retomar** guarda una marca en tu espacio: qué tarea quitaste y la escritura del agente que tenía entonces. **Volver a mostrar** la borra. Se sincroniza como lo demás, así que tus otros equipos tampoco la muestran.
  - **Copiar para otro agente** pone en tu portapapeles el título de la tarea, su lista, los pasos que faltan, su estado y su última nota; qué agente escribió en ella por última vez, en qué equipo y cuándo; y su dirección en Tisty. Los secretos y las tareas que un agente no ve van enmascarados. El resto son tus palabras tal cual.
  - Tisty no envía esa copia a ningún lado: va adonde la pegues.
  - **Dejar listo para otro equipo** sincroniza al momento. También te muestra los comandos de git para no dejar nada en este equipo, con la carpeta y la rama de cada repo. Tisty nunca los ejecuta.
  - Con el **Relevo entre tus equipos** encendido, cada fila muestra además su rama, lo que falta commitear o subir y si el último turno se cortó. El bloque copiado también lleva esa línea de git.
  - Mientras Tisty está abierto, aunque esté en la bandeja, lo que un agente escribe en Tisty se sincroniza en segundos.
- **Relevo entre tus equipos.** Viene apagado en cada equipo. Lo enciendes en **Configuración › Agentes › Puerta**.
  - **Qué guarda en este equipo:** durante 14 días, de cada sesión de tus agentes, la carpeta, la rama, el último commit, cuántos archivos quedaron sin commitear, cuántos commits faltan por subir, la última tarea que escribió y la hora de sus turnos. No lee ninguna conversación ni el contenido de ningún archivo.
  - **Qué sale de este equipo:** nada, hasta que envíes un proyecto. Cada proyecto nuevo espera tu **Enviar a mis otros equipos** o **No enviar**, y puedes dejar fuera todos los de un dueño.
  - **Qué viaja:** un archivo pequeño por equipo, con tu sincronización. Lleva nombres de rama, commits cortos, esas cifras, horas, el nombre del agente y el número de la tarea. Nunca lleva rutas ni el nombre o la dirección de un proyecto.
  - **Cómo nombra un proyecto:** con un código hecho de su dirección y de tu almacén. Oculta el nombre a simple vista, pero alguien con tu carpeta de sincronización podría adivinarlo probando nombres.
  - **Cifrado:** en una nube sellada va cifrado, como el resto de tu historial. En una carpeta que mantiene otro programa, no.
  - **Dónde nunca entra:** en una copia de seguridad, un paquete ni Folio.
  - **Cómo se borra:** apagarlo lo borra aquí y deja vacío el archivo que viaja. **Borrar en todos mis equipos** pide a cada equipo que borre lo suyo al sincronizar; uno apagado lo hace cuando vuelve a usarse.
  - **Al restaurar una copia o unirte a otro lugar:** antes, este equipo vacía su archivo y sincroniza. Si no puede sincronizar, el archivo viejo queda en el lugar que deja.
  - **Lo que Tisty no puede borrar:** las versiones anteriores que guarde tu nube y las copias de seguridad hechas por versiones de Tisty anteriores a la 1.52.

**El uso de tus skills**

Para que veas qué skills te sirven, cuáles tu agente nunca elige y cuáles cuestan contexto en cada sesión sin usarse, y así las limpies o las mejores, Tisty cuenta cada uso de tus skills. Esa cuenta se queda en este equipo: Tisty no la envía a ningún lado ni la sincroniza, y nadie más la ve. Solo tú, en la ficha de cada skill.

Cada uso se anota en `cache/skill-runs`: cuándo, el nombre de la skill, el agente y quién la eligió, el agente o tú. Nunca el mensaje, ni lo que la skill hizo. Cuando dos hooks anotan el mismo uso, como los del plugin y los de Tisty, cuenta una vez.

- **Dónde lo ve.** Con los hooks de Tisty encendidos en un agente, Tisty escribe en su archivo de hooks unas entradas solo para esto:
  - Claude Code, en `~/.claude/settings.json`: `PostToolUse` para su herramienta `Skill` y `UserPromptExpansion`, que corre cuando escribes un `/nombre`;
  - Gemini CLI, en `~/.gemini/settings.json`: `AfterTool` para `activate_skill`;
  - GitHub Copilot, en `~/.copilot/hooks/tisty.json`: `postToolUse` para su herramienta `skill` y `userPromptSubmitted`, que corre con cada mensaje que envías;
  - Qwen Code, en `~/.qwen/settings.json`: `PostToolUse` para su herramienta `skill` y `UserPromptExpansion`;
  - Codex, en `~/.codex/hooks.json`: `UserPromptSubmit`, que corre con cada mensaje que envías;
  - OpenCode, en el plugin `~/.config/opencode/plugins/tisty.js`, que pregunta por su herramienta `skill`.

  Además, el hook de Tisty que ya corre después de un comando de terminal anota la lectura de un `…/skills/<nombre>/SKILL.md`, y pedirle a Tisty por el MCP la guía de una de sus propias skills deja una línea con su nombre.
- **Lo que se lee de un mensaje.** En Codex y Copilot CLI, Tisty mira el mensaje que envías solo para buscar un `$nombre` o un `/nombre` ya expandido, y lo anota solo si en este equipo hay una skill instalada con ese nombre. El mensaje nunca se guarda.
- **Tus propios comandos.** En Claude Code y Qwen Code, `UserPromptExpansion` corre también con los comandos de barra que escribiste tú, como `/mi-comando`, así que su nombre puede quedar anotado igual que el de una skill. La ventana solo muestra las skills de tu carpeta Agentes.
- **Cuánto dura.** Cada día va en su propio archivo, y los archivos se borran a los 30 días.
- **No viaja.** No se sincroniza ni va en un respaldo, un paquete ni un link.
- **Dónde no lo ve.** Tisty ve el uso solo en los seis agentes de arriba. En cualquier otro, como Cursor o Antigravity, una lectura con la herramienta de archivos del propio agente no deja nada, y la ficha de la skill dice que Tisty no ve su uso ahí. Tisty no lee las conversaciones de tus agentes para saberlo.
- **Para apagarlo.** Viene encendido; **Medir el uso de hooks y skills**, en **Configuración › Agentes › Carpeta Agentes**, o `skill_use = false` en el `config.toml` de Tisty, lo apaga:
  - Tisty quita esas entradas de tus agentes, deja de anotar y la ventana deja de mostrar el uso y la nota de tus hooks.
  - El plugin de Tisty para Claude Code trae sus entradas fijas: siguen llamando a Tisty, que sale sin anotar nada.
  - Lo ya anotado se queda en `cache/skill-runs` hasta que pasen sus 30 días, o hasta que borres esa carpeta.
  - Las líneas por llamada de tus hooks, arriba, se siguen guardando.
  - Si el `config.toml` de Tisty no se puede leer, no se anota ningún uso.

**Las skills de Tisty**

Tisty trae ocho skills: `tisty-idea`, `tisty-define`, `tisty-task`, `tisty-bug`, `tisty-report`, `tisty-daily`, `tisty-handoff` y `tisty-consolidate`. Viven dentro de la app, no en tu almacén. Cómo se usan está en [[Hooks y skills|Hooks-y-skills]].

- **Se quedan en la app.** Nunca se sincronizan ni van en un respaldo, un paquete o tu nube. Ningún agente puede nombrarlas ni cambiarlas por el MCP. Solo se escribe el texto que trae la versión instalada.
- **`tisty-daily` le pide a tu agente leer sus propios registros de sesión de hoy solo cuando se lo pides**, en este equipo, para contarte en qué trabajaste.
  - Esos registros se quedan donde tu agente los guarda, y Tisty nunca los lee.
  - Lo que tu agente lee de ellos entra a su conversación, como cualquier cosa que lea. Por eso toma solo tus mensajes y sus respuestas finales, filtrados y con un tope, nunca un registro entero.
  - Donde no puede leerlos, sigue sin ellos.
- **Tienen su propio sí, en este equipo.** **Encender en este equipo**, en su ficha de **Configuración › Agentes › Conectados**, es ese sí. También lo son estos botones, que dicen lo mismo antes de pulsarlos:
  - **Conectar**, cuando conectas un agente con su casilla marcada;
  - **Encender skills**, o **Agregar hooks y encender skills**, en el recuadro **Hooks y skills para tus agentes**.

  No necesita la carpeta Agentes, y un registro copiado de otro equipo no cuenta.
- **Antes de ese sí, y sin el de Agentes, su ficha no abre nada** dentro de las carpetas de tus agentes: solo mira qué carpetas de agentes existen y si siguen ahí las copias que Tisty escribió antes. Con el sí de Agentes solo, lee el registro del plugin, el de abajo, y las copias que Tisty escribió antes, para ver si cambiaron.
- **Con él, Tisty lee y escribe solo esto:**
  - una carpeta por skill en la carpeta de skills de cada agente de este equipo, como `~/.claude/skills/tisty`, la compartida `~/.agents/skills/tisty` (que también leen Cursor, OpenCode y otros) y `~/.kiro/skills/tisty`;
  - una copia que un Tisty anterior dejó en `~/.cursor/skills/tisty`, solo para retirarla con respaldo;
  - los demás archivos que ya hay en esas carpetas, para dejar como está una skill que no es de Tisty;
  - en Claude Code, `plugins/installed_plugins.json` y `settings.json`, solo para saber si el plugin de Tisty ya las trae.

  Nada más de esos archivos se guarda, se copia ni se muestra, y no abre ninguna regla, memoria ni otro archivo de tus agentes.
- **La pausa de Agentes no las alcanza.** Una pausa, de un agente o de toda la carpeta, detiene solo tus documentos; las skills siguen su propio interruptor.
- **Nunca escriben sobre lo tuyo.** Una carpeta de skill con un archivo que Tisty no escribió, o una copia que cambiaste, queda como está.
  - La única excepción: una carpeta con exactamente los archivos de esta versión, byte por byte y nada más, cuenta como copia de Tisty. Se actualiza y sale al apagarlas.
  - Se actualizan solas cuando abres un Tisty más nuevo.
- **Apagarlas** saca de las carpetas de tus agentes solo las copias que siguen como Tisty las escribió, después de guardar un respaldo en `data/agents/`.
  - Las skills siguen en Tisty, listas para encenderlas otra vez, y nunca se eliminan.
  - Una copia que cambiaste queda para que la quites tú desde la misma ficha.
  - Ningún archivo se quita solo ni por el MCP.
- **Dentro de una distro de WSL**, las skills se escriben solo con un sí propio dado para esa distro en **Configuración › Agentes › Conectados**, solo en la carpeta de su usuario por defecto, en LF, y nada vuelve desde ella.

## Los agentes que conectas

**Configuración › Agentes › Conectados** escribe Tisty en la configuración de tus agentes, y sus hooks si los pides.

Para eso Tisty lee archivos de ajustes de tus agentes, en este equipo y sin enviar nada. Cuáles, cuándo y para qué:

- **Al abrir la ventana de Tisty y al abrir Configuración, con la puerta abierta**, lee de cada agente que encuentra en este equipo:
  - el archivo donde se conecta, como `~/.claude.json`, `~/.codex/config.toml`, `~/.copilot/mcp-config.json` o `~/.cursor/mcp.json`;
  - en los agentes que tienen hooks, el archivo donde están: `~/.claude/settings.json`, `~/.codex/hooks.json`, `~/.cursor/hooks.json`, `~/.gemini/config/hooks.json`, `~/.gemini/settings.json`, `~/.copilot/hooks/tisty.json`, `~/.qwen/settings.json`, `~/.factory/hooks.json`, el `config.json` de Devin Desktop y `~/.config/opencode/plugins/tisty.js`;
  - en Factory Droid, también `~/.factory/settings.json` y el archivo viejo `~/.factory/hooks/hooks.json`, para saber si sus hooks dejarían sin efecto los tuyos.
  - para encontrar otras carpetas de Copilot, como `~/.copilot-work`, la lista de nombres de tu carpeta de usuario, y los mismos dos archivos dentro de cada una.

  Busca solo su propia entrada y sus propios hooks, y mira si el programa que nombran existe y es este Tisty. **No escribe nada en ellos hasta que haces clic.**

  Nunca lee así los de una distro de WSL: esos, solo al presionar **Buscar en…** o, si ya la buscaste, la pestaña **Conectados**.
- **Con la puerta cerrada**, esa lectura no se hace. Las que ya existían siguen:
  - **Configuración › Agentes** lee los mismos archivos cada vez que la abres, para mostrarte cómo está cada uno.
  - Mientras no respondas la oferta de conectar tus agentes, Tisty los mira al abrir y al volver a su ventana, con la puerta abierta o cerrada, para saber si ofrecértela.
- **Con tu sí a Agentes o a las skills de Tisty**, lee además el registro de plugins de Claude Code, el de abajo, al abrir la app y al mostrar tus agentes, para saber si el plugin ya trae sus hooks. Para los hooks solo lo usa en **Configuración › Agentes** o cuando presionas el botón. De él no guarda nada.
- **Al conectar Claude Code, o al agregar o corregir sus hooks**, Tisty mira antes si el plugin de Tisty ya los trae, aunque no hayas dado ninguno de esos dos sí.
  - Pasa al presionar **Conectar** con sus hooks, el interruptor de **Hooks**, **Ponerlos**, **Actualizar**, **Agregar hooks**, **Corregir**, **Corregir todo** o **Sí, corregir** cuando eso los escribe, o los quita porque el plugin de Tisty ya los trae.
  - Lee `plugins/installed_plugins.json` de la carpeta de Claude Code (`~/.claude`, o la que diga `CLAUDE_CONFIG_DIR`; en WSL, la de esa distro). Solo si ahí está el plugin de Tisty, mira `settings.json` para saber si está apagado.
  - Así no escribe hooks que el plugin ya trae, ni quita los que ya no trae. Si el plugin los trae, no escribe ninguno. Si esos archivos no se pueden leer, no escribe ni quita. En los dos casos, te lo dice.
  - De esos dos archivos no guarda nada por esta vía. Que el plugin los trae lo recuerda en memoria hasta cerrar la ventana, o hasta ver que ya no.
  - Ese primer clic es un sí propio, guardado con los demás en `data/agents/` de este equipo. Desde ahí lee esos registros cada vez que mira ese agente, hasta que lo desconectes o presiones **Dejar de leer el plugin**.
  - En Gemini CLI hace lo mismo con la extensión de Tisty: lee la carpeta `extensions` de Gemini, `extensions/extension-enablement.json` y `settings.json`.
- **Al presionar Conectar, Agregar, Corregir o Quitar**, vuelve a leer el archivo y cambia solo su propia entrada o sus propios hooks. No escribe si el archivo cambió desde que te lo mostró para corregirlo, si no se pudo leer o si no sabría cambiarlo sin estropearlo.
- **Lo que queda.**
  - Junto a cada archivo que cambia, dos copias: la de antes de su primera escritura, que termina en `.before-tisty`, y la de justo antes, que termina en `.before-tisty-last`. Las borra cuando ya no queda nada de Tisty en el archivo. Si creó la carpeta del archivo, un tercer archivo, que termina en `.before-tisty-folders`, dice cuántas carpetas creó, y esas carpetas se van con el archivo si no queda nada más en ellas.
  - En el almacenamiento de la propia ventana, en este equipo: qué agentes ya viste ofrecidos y, si presionas **Ahora no** en un aviso, de qué agente era y la ruta a la que apuntaba, para no repetírtelo, hasta que vuelve a encontrar Tisty.
  - Nada de eso se sincroniza ni va en un respaldo, un paquete o un link.

## Sin IA

Tisty no usa IA ni aprendizaje automático sobre tus datos, y no le envía nada a ningún modelo. El lenguaje natural son reglas fijas en tu equipo.

Lo mismo vale para los parecidos de [Brainsty](Red-de-Brainsty#parecidos). Cuando une «Pagar la cuenta del agua» con «Pay the water bill», no entiende ni traduce nada:

1. Busca cada palabra en una lista fija de parejas español–inglés: *pagar ≈ pay*, *agua ≈ water*.
2. Cuenta las que coinciden.

**Sobre esa lista**

- Sale del [Open Multilingual Wordnet 2.0](https://github.com/omwn/omw-data), hecho por lingüistas.
- Viene dentro del instalador, y nunca sale de tu equipo ni se busca en internet.
- No aprende de lo que escribes: es la misma para todos y solo cambia con una versión nueva de Tisty.
- Sus autores y su licencia están en **Configuración › Ayuda y acerca de › Avisos de terceros**.

**Si conectas un agente**

Si conectas un agente tuyo por [[MCP|Agentes-y-MCP]], lo que lea se va adonde vaya ese agente. Esa puerta viene abierta en una instalación nueva. **Quitarle la voz**, en Configuración › Agentes › Puerta, la cierra.

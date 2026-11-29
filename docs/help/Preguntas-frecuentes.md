# Preguntas frecuentes

## Lo básico

**¿Tisty es gratis?**
Sí, Tisty es gratis y lo seguirá siendo, bajo la licencia AGPL-3.0. Sin cuentas ni telemetría, y en constante desarrollo y mejora. Los [términos comerciales](https://github.com/rgdevment/Tisty/blob/main/docs/COMMERCIAL.md) existen solo para organizaciones que no pueden cumplir la AGPL.

**¿Necesita cuenta o conexión?**
Ninguna de las dos. Por su cuenta, Tisty solo pregunta si hay una versión más nueva, y no envía nada para hacerlo; si activas las actualizaciones automáticas, además la descarga. Cuando sincronizas con una nube o compartes un documento, además lee los pocos archivos pequeños que lista [[Privacidad]]. Desconecta el equipo de la red y todo lo demás funciona igual. Mira [[Privacidad]].

**¿Necesito un agente de IA?**
No. Todo lo que trae Tisty está desde el principio: tareas en lenguaje natural con sus pasos, documentos enlazados, Ideas, el Diario y [[Brainsty|Red-de-Brainsty]]. También funciona sin agente, a la manera tradicional: tus notas, documentos y tareas, a mano y a tu ritmo. Por ejemplo, guardas las visitas de Rina al veterinario en un documento y su próxima vacuna como una tarea que suena la tarde anterior: ningún agente ve nada de eso hasta que conectes uno, el día que quieras, como cuenta [[Agentes y MCP|Agentes-y-MCP]].

**¿Dónde se guardan mis datos?**
Casi todo, en una carpeta de tu propio disco. **Configuración › Almacenamiento** muestra la ruta, y **Mostrar carpeta** la abre. Mira [Instalación](Instalación#dónde-viven-tus-datos).

**¿Qué pasa con mis notas si Tisty desaparece?**
Se quedan donde están: Markdown y texto plano, que se leen con `cat`, se buscan con `grep` y se abren con cualquier editor.

**¿Puedo exportar mis tareas?**
No hay un botón de exportar porque no hay nada que convertir: ya son archivos abiertos. Los documentos son Markdown en `docs/`. Las tareas viven en `store/`, una carpeta por equipo, como un historial que solo crece, con un evento JSON por línea, así que cualquier herramienta las lee. Por ejemplo, cada tarea que se creó alguna vez:

```sh
cat store/*/*.tisty | jq -c 'select(.op == "task.add") | {id, title: .d.title}'
```

Eso es el historial, no el estado de hoy: un evento posterior renombra, termina o mueve una tarea. Para ver las tareas como están ahora, pídeselas a tu agente por [[MCP|Agentes-y-MCP]], o **Crear respaldo…**, en **Configuración › Copias**, escribe un zip con todo. Si necesitas un formato concreto para llevarte Tisty a otro lado, dilo en un issue.

**¿Mis datos están cifrados?**
En tu disco no, por decisión: la protección son los permisos de tu sistema operativo, y los archivos se pueden leer con herramientas que ya tienes. En una nube con la que Tisty habla directo, sí pueden estarlo: mira [Cifrar tu nube](Sincronizar-y-respaldar#cifrar-tu-nube). [PRIVACY.md](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md) explica por qué.

**¿Puedo usarlo con mi equipo de trabajo?**
No como un tablero compartido. Tisty es de una persona por diseño: sin asignaciones, sin permisos, sin una base de datos compartida. Cada persona guarda sus propias tareas, documentos y agente, y cuando alguien necesita lo que sabes, le entregas el documento con Folio, cifrado y firmado. Mira [Compartir](Documentos#compartir).

**¿Hay app móvil? ¿Linux?**
No hay app móvil: Tisty es un programa de escritorio para Windows y macOS. Tus documentos son Markdown en una carpeta, así que un teléfono que llegue a esa carpeta puede leerlos y editarlos con cualquier app. Tampoco hay versión para Linux; un agente que corre en Linux dentro de Windows, con WSL, llega a Tisty igual desde Configuración › Agentes › Conectados, y cada distro puede recibir las reglas de Agentes y las skills de Tisty con su propio sí.

**¿Los recordatorios suenan con Tisty cerrado?**
Sí, desde la 1.48, mientras el equipo esté encendido: Tisty los agenda en Windows o macOS, y un clic en el aviso abre la tarea. Mira [Recordatorios](Reparto-y-recordatorios#recordatorios).

**¿Tisty puede avisarme en el teléfono?**
Por sí solo, no. **Guardar en mi calendario**, en una tarea con fecha, la deja en Google Calendar, Outlook o el Calendario de Apple, y ahí te avisa tu calendario. Mira [En tu calendario](Reparto-y-recordatorios#en-tu-calendario).

**¿Hay un diario, o notas diarias?**
Sí, desde la 1.48: **Diario** en la Biblioteca, un libro por año con una página por mes y una sección por día. Mira [Diario](Documentos#diario).

**¿Mi agente puede leer mi diario?**
No, hasta que presionas **Solo tú** arriba en el Diario y dice **Abierto a los agentes**; aun así solo agrega al final de hoy, cuando se lo pides. **Diario** no empieza tu diario mientras alguno de tus equipos use un Tisty anterior a la 1.48, y desde que existe, un equipo con una versión anterior deja de sincronizar antes de recibirlo.

**¿Funciona con un lector de pantalla?**
Que se sepa, no. Toda la ventana funciona con el teclado y ese camino está probado, pero nunca se ha probado con un lector de pantalla real. Si usas uno, un [reporte](https://github.com/rgdevment/Tisty/issues) que diga dónde falla sería de lo más útil.

## IA y agentes

**¿Cómo le doy a mi agente de IA una memoria entre sesiones?**
Conecta Tisty por MCP, como muestra [[Agentes y MCP|Agentes-y-MCP]]: Configuración › Agentes conecta GitHub Copilot, Claude Code, Codex, Cursor… y [[cada uno de los otros que conoce|Agentes-y-MCP#conectar-un-agente]]. Desde ahí, el agente empieza cada sesión preguntando qué cambió desde la anterior, anota su trabajo como tareas con pasos y bitácora, y guarda lo que aprende en documentos. La próxima sesión, en cualquier proyecto, parte de ahí. Mira [Un día con tu agente](Agentes-y-MCP#un-día-con-tu-agente).

**¿Reemplaza a CLAUDE.md, AGENTS.md o una carpeta memory-bank?**
Para lo que cambia, sí; para lo que no, no. Las instrucciones que casi no se mueven (cómo compilar, las convenciones) van en los archivos que tu repositorio ya le entrega al agente. Lo que se mueve (el avance, las decisiones, lo descartado, lo que falta) va en Tisty, donde queda fechado, buscable, se lee una sección a la vez y no se pierde entre ramas, equipos ni proyectos.

Y los archivos de tu carpeta personal, como `~/.claude/CLAUDE.md` o `~/.codex/AGENTS.md`, la carpeta [[Agentes|Carpeta-AGENTS]] los trae a Tisty como documentos, si se lo pides. **Traer** solo los copia; **Sincronizar** además escribe en ellos lo que cambias en Tisty, con un respaldo antes. Los archivos de tu repositorio no los toca.

**¿Mi agente puede cambiar mis reglas en la carpeta Agentes?**
No por su cuenta. Las lee como cualquier documento, pero un cambio suyo queda como propuesta: en la ficha ves lo **Aprobado** y lo **Propuesto**, y solo con **Aprobar el cambio** llega a los archivos de tus agentes, en cada equipo donde Agentes sincroniza y lo aplicaste. Mira [[Una propuesta de tu agente|Carpeta-AGENTS#una-propuesta-de-tu-agente]].

**¿Tisty usa IA?**
No. Tisty no es IA ni la lleva dentro. Eso no va a cambiar. El lenguaje natural son reglas en tu equipo. Si usas un agente propio, Tisty deja una [[puerta MCP|Agentes-y-MCP]]: viene abierta y la cierras cuando quieras.

**Mi agente dejó de ver Tisty después de moverlo o reinstalarlo.**
Sigue apuntando al de antes. Con la puerta abierta, la ventana te lo dice, **Claude Code ya no encuentra Tisty**, con **Ver y corregir**: presiona **Corregir**, sal del agente del todo y ábrelo otra vez. Mira [Cuando un agente deja de encontrar Tisty](Agentes-y-MCP#cuando-un-agente-deja-de-encontrar-tisty).

**Un agente dice que una de sus tareas está hecha. ¿La cerró?**
No. Nada de lo que hace un agente cierra una tarea. La marca, con su cuenta en la bitácora, y la tarea espera en **Por confirmar** hasta que decidas. Mira [[Qué puede hacer un agente|Qué-puede-hacer-un-agente]].

**¿Un agente puede escribir encima de un documento que estoy editando?**
Solo encima de la versión que leyó. Para reemplazar un documento entero tiene que devolver la huella del texto que leyó; si escribiste entretanto, no se escribe nada y tiene que volver a leer. Lo que reemplazó queda guardado como una versión en su historial, y desde **Ver el historial** vuelves a ella cuando quieras ([Versiones anteriores](Documentos#versiones-anteriores)). Además, la ventana te ofrece volver atrás de inmediato, solo cuando esa copia está exactamente una escritura atrás, que es la única vez en que puede hacer lo que dice. Si intentas guardar encima de un cambio que no habías visto, te pregunta cuál se queda.

## Documentos

**¿Puedo traer mis notas desde otra app?**
Los documentos sí: *Importar un documento* toma `.md`, `.markdown`, `.txt`, `.html` o de Word (`.docx`), de a uno, y lo pasa a Markdown: de Word a Markdown, de HTML a Markdown, de Obsidian a Markdown. Pegar desde Word, Google Docs o una página web también lo convierte. Un `.tistyx` de otro Tisty se desempaca entero. Las tareas hay que escribirlas. Mira [Documentos](Documentos#importar).

**¿Puedo leer un archivo Markdown sin traerlo a Tisty?**
Sí: elige Tisty en **Abrir con**, o sigue un enlace `tisty://open?path=…`. Se abre en solo lectura en un visor liviano propio, hasta 1 MB, y **Editar** trae una copia cuando quieras. Mira [Documentos](Documentos#abrir-un-archivo-markdown-de-afuera).

**¿Puedo enlazar un documento desde afuera, o pasárselo a mi agente?**
Sí: **Copiar enlace**, en **Exportar** o en el menú del documento, te da una dirección `tisty://doc/…?id=…`. Al seguirla, el documento se abre en solo lectura en el visor ligero de un equipo que lo tenga, y tu agente lee o cambia ese mismo documento sin buscarlo. Mira [Documentos](Documentos#el-enlace-de-un-documento).

**Un documento se abrió solo para leer y yo no lo pedí.**
Lo bloqueaste, está archivado (o lo está su carpeta), o lo está una página suya (o su documento). La barra del pie dice cuál es. Un documento con etiquetas HTML no queda solo para leer: se abre, se edita y se guarda entero. Mira [El editor Markdown](Editor-Markdown#cuando-un-documento-se-abre-solo-para-leer).

**¿Los diagramas y las fórmulas necesitan internet?**
No. Los dos se dibujan con código que va dentro de Tisty: no se descarga nada, no se carga ninguna fuente de ninguna parte y funcionan con la red desconectada. Los dos siguen siendo Markdown que GitHub también dibuja. Mira [diagramas, fórmulas y widgets](https://markdown.tisty.app/es/diagramas-formulas-y-widgets) en la guía de Markdown de Tisty.

**¿Por qué sobrevive el ancho de las columnas de mi tabla, y dónde se guarda?**
En lo larga que se dibuja la raya bajo el encabezado. Mira [tablas](https://markdown.tisty.app/es/tablas) en la guía de Markdown de Tisty.

**¿Puedo volver a lo que decía un documento hace unos días?**
Sí, en el equipo donde se cambió: **Ver el historial**, en la fila **Historial** del panel junto al documento, lista sus versiones anteriores, **Qué cambió** te muestra en rojo y verde qué es distinto de lo de ahora, y **Volver a esta versión** la recupera. Tisty guarda una cuando alguien escribe después de 30 minutos sin cambios o cuando cambia quien escribe, tú o un agente, así que lo que reemplazó tu agente siempre queda aparte. Se guardan 30 días por defecto, no se sincronizan y **Vaciar el historial** las borra de ese equipo. Mira [Documentos](Documentos#versiones-anteriores).

**¿En qué se diferencia la red de Brainsty del grafo de Obsidian?**
El grafo de Obsidian muestra enlaces entre notas. Brainsty une documentos y tareas, con el estado de cada tarea y su historia, y la misma red le sirve a tu agente como índice para buscar sin leerlo todo. Dibuja con líneas lo que está escrito (enlaces, tarjetas, páginas, partes, de dónde nació una tarea y etiquetas), y lo escrito pesa más que una etiqueta al acomodarse; las carpetas y las listas dan el color, no son puntos. Con una curva ámbar aparte, lo que Tisty cree que se parece: porque comparte palabras, porque una tiene un error de tipeo o porque una es la traducción de la otra, y siempre dice por qué. Se abre en el panel de contenido, junto a la barra lateral, con una leyenda de sus colores, y no gasta nada cuando pasas a otra vista. Mira [[La red de Brainsty|Red-de-Brainsty]].

**¿Brainsty usa IA para saber qué se parece?**
No. Usa reglas fijas y una lista de palabras: dos palabras poco comunes en común, una palabra a un solo cambio de otra, como *imrpesora* e *impresora*, o una pareja de un diccionario español–inglés hecho por lingüistas, como *pagar ≈ pay*. No entiende ni aprende de lo que escribes, solo lee la prosa (nunca el código, las rutas ni los archivos de tus agentes), y todo corre en tu equipo. Mira [Sin IA](Privacidad#sin-ia).

**¿Brainsty sube algo a la nube?**
No. La red se calcula en cada equipo y se rehace sola: no se sincroniza, ni va a Folio, a un `.tistyx`, a una exportación o a un respaldo. Lo que viaja son tus documentos y tareas, como siempre. Lo mismo vale para lo que Brainsty anota como parecido: mira [La red de Brainsty](Red-de-Brainsty#parecidos).

## Sincronización

**¿Puedo usarlo en dos equipos?**
Sí, a través de una carpeta que ya sincronizas o directamente con tu Google Drive, tu OneDrive o tu servidor WebDAV. Mira [[Sincronizar y respaldar|Sincronizar-y-respaldar]].

**Cambié algo en un equipo y no aparece en el otro.**
Casi siempre el programa de la nube no está corriendo, está en pausa o no sincroniza esa carpeta. La lista completa está en [Sincronizar y respaldar](Sincronizar-y-respaldar#cambié-algo-en-un-equipo-y-no-aparece-en-el-otro).

**¿Puedo sincronizar con Google Drive sin el programa de Google?**
Sí, desde la 1.30: **Configuración › Sincronización › Activar… › Tu servicio de nube › Google Drive › Conectar**. Tisty pide solo un espacio oculto propio en tu Drive, no ve nada más ahí y te dice en su tarjeta cuando algo anda mal. Qué significa cada aviso está en [Sincronizar y respaldar](Sincronizar-y-respaldar#sincronizar-con-google-drive-directamente).

**¿Dónde están mis copias en Google Drive, y cómo las borro?**
En un espacio oculto de tu Drive que solo abre Tisty. Desconectar las conserva, y también *Desconectar de Drive* en **Google Drive › Configuración › Administrar apps**, que solo retira el acceso de Tisty. Solo **«Eliminar datos ocultos de la app»** ahí, o **Borrar para siempre mis copias en Google Drive** en Tisty, las borra, y ese espacio no tiene papelera.

**¿Puedo sincronizar con OneDrive sin el programa de Microsoft?**
Sí, desde la 1.31: **Configuración › Sincronización › Activar… › Tu servicio de nube › OneDrive › Conectar**. Tisty guarda sus copias en *Aplicaciones › Tisty*, una carpeta que puedes ver en tu OneDrive; déjasela a Tisty. Mira [Sincronizar y respaldar](Sincronizar-y-respaldar#sincronizar-con-onedrive-directamente).

**¿Puedo sincronizar con mi propio servidor?**
Sí, desde la 1.32, por WebDAV: Nextcloud, ownCloud, Synology y otros. En **Configuración › Sincronización › Activar… › Tu servicio de nube › WebDAV** escribes la dirección del servidor, tu usuario y una contraseña, y Tisty revisa el servidor antes de conectarse; no se abre ningún navegador. La contraseña queda en este equipo, guardada por el sistema, y las copias van a una carpeta *Tisty* del servidor. Solo se acepta `https://`, salvo hacia este mismo equipo. Mira [Sincronizar y respaldar](Sincronizar-y-respaldar#sincronizar-con-tu-propio-servidor-webdav).

**¿Puedo cifrar mi nube?**
Sí, desde la 1.36, con Google Drive, OneDrive o WebDAV: **Configuración › Seguridad › Cifrar mi nube…** cifra lo que Tisty guarda ahí con una frase de 24 palabras que solo tú conoces, así que el proveedor ya no puede leer tus tareas ni tus documentos. Una carpeta que otro programa mantiene al día no se cifra. Tus otros equipos reciben la llave solos; uno nuevo se autoriza con veinte dígitos que escribes en un equipo que ya tiene la llave, o con tu frase. El proveedor sigue viendo los nombres y tamaños de los archivos, cuántos equipos tienes y, por un tiempo, versiones anteriores sin cifrar. Sin la frase o sin uno de tus equipos, nadie puede abrirla, ni siquiera Tisty. Mira [Cifrar tu nube](Sincronizar-y-respaldar#cifrar-tu-nube).

**Reinstalé Tisty y mi nube está cifrada. ¿Cómo vuelvo a sincronizar?**
En dos pasos que te muestra la tarjeta de tu nube: **Reconectar** y, después, **Abrir mi nube con la frase**, o esperar a que otro de tus equipos encendido le entregue la llave. Mira [Volver a sincronizar en un equipo](Sincronizar-y-respaldar#volver-a-sincronizar-en-un-equipo).

**Tisty dice que algo está bloqueando Google Drive.**
Un proxy, un filtro de tu trabajo o un antivirus se interpone entre este equipo y Google, o revisa las conexiones seguras de modo que Tisty no puede confiar en ellas. Mientras tanto, tu trabajo queda a salvo en este equipo. En una red de trabajo, pide a quien la administra que deje pasar a Tisty; en tu propio equipo, permite a Tisty en tu antivirus. Nunca rodees por tu cuenta la protección de tu empresa. Qué significa cada aviso está en [Sincronizar y respaldar](Sincronizar-y-respaldar#cuando-algo-se-interpone-con-google).

**Uno de mis equipos dejó de sincronizar después de una actualización.**
Actualiza el que quedó atrás. Un equipo solo lee lo que entiende, así que los dos dejan de sincronizar en ambos sentidos hasta que coinciden. Un equipo que sigue con Tisty 1.30 a 1.33 se detiene y te pide actualizarlo en vez de escribir encima de uno más nuevo. No se pierde nada, y lo que escribas entretanto se queda en ese equipo. Un equipo que sigue con un Tisty anterior a la 1.48 también se detiene donde sincronizas un [Diario](Documentos#diario), antes de recibir nada de él. Desde la 1.51 las carpetas bajan seis niveles, así que cada equipo que sincroniza necesita la 1.51 o una más nueva.

## Comparación

**¿En qué se diferencia de Obsidian, Notion o Todoist?**
Tisty guarda tareas y documentos en un solo almacén con un solo buscador, y terminar una tarea guarda todo lo que juntó en vez de esconderlo. El README tiene [una tabla comparativa](https://github.com/rgdevment/Tisty/blob/main/LEEME.md#alternativas-a-obsidian-notion-y-todoist) que también dice en qué es mejor cada uno de los otros.

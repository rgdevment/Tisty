# Privacidad

Hoy Tisty no envía estadísticas de uso; si algún día eso cambia, te lo preguntará antes. Tampoco guarda nada tuyo en un servidor.

Hay una excepción, y la decides tú: un documento que compartes por link va, sellado, a [Folio](https://github.com/rgment-dev/Folio-by-Tisty), un servicio aparte.

- Sin cuenta.
- Sin anuncios.
- Sin reportes de fallos.

Lo que hace hoy no es una promesa que tengas que creer: es una propiedad del código, que es [público](https://github.com/rgment-dev/Tisty). Si quieres, pásale un monitor de red.

Esta página es un resumen. Cada detalle, incluidas las partes que no tranquilizan, está en [PRIVACY.md](https://github.com/rgment-dev/Tisty/blob/main/PRIVACY.md) (en inglés), el único lugar donde se mantiene. El razonamiento de seguridad está en [SECURITY.md](https://github.com/rgment-dev/Tisty/blob/main/SECURITY.md).

![Software por convicción, no por suscripción: sin cuenta, sin suscripción, sin telemetría, y tus archivos se quedan en tu equipo](https://raw.githubusercontent.com/rgment-dev/Tisty/main/assets/screens/web/es-10-cierre.png)

## Qué se guarda

Casi todo vive en una carpeta de tu disco, en formatos que puedes leer sin Tisty:

- **Tareas y eventos**: JSONL de texto plano, un registro que solo crece.
- **Documentos, tu diario y la carpeta Agentes**: archivos Markdown. Las versiones anteriores de un documento se quedan en este equipo, en su carpeta `history`.
- **Adjuntos**: los archivos tal cual.

Junto a ellos, solo en este equipo, Tisty guarda cachés que puede rehacer, su propio log sin texto tuyo y la llave de firma de este equipo. Las llaves de lo que compartes por link viven en el registro y viajan con tu sincronización y tus respaldos, así que quien lea una copia sin cifrar puede abrir esos links. Una carpeta `private/` nunca sale del equipo.

**Nada en tu equipo está cifrado en reposo**: la protección son los permisos de tu sistema operativo. Lo que Tisty guarda en una nube a la que llega directo se puede cifrar con tu frase ([cómo funciona](Sincronizar-y-respaldar#cifrar-tu-nube)).

> [!WARNING]
> **Un registro que solo crece no olvida.** Si una contraseña termina en una tarea, borrar la tarea la quita de lo que ves, no de la historia que hay debajo, ni de los equipos y la nube a los que ya llegó. Deja los secretos fuera, o en `private/`.

[Todo lo que se guarda, y dónde](https://github.com/rgment-dev/Tisty/blob/main/PRIVACY.md#what-is-stored-and-how).

## Quién puede alcanzar tus datos

Depende de dónde guardes tus cosas:

| Eliges | Quién más puede alcanzarlos |
| :-- | :-- |
| **Solo local** (lo predeterminado) | Nadie |
| **Una carpeta que sincroniza tu cliente de nube** | Ese proveedor, según sus términos |
| **Google Drive, OneDrive o tu servidor WebDAV, conectados desde Tisty** | Ese proveedor o quien administre ese servidor ([cómo funciona](Sincronizar-y-respaldar)) |
| **Cualquiera de esos tres, cifrado con tu frase** | Nadie puede leer tus archivos sin tu frase o uno de tus equipos |
| **Un documento que compartes por link, a través de Folio** | Quien tenga el link. Folio lo guarda sellado y no puede leerlo |
| **Un zip de respaldo, un paquete `.tistyx` o un reporte de un fallo** | Donde lo pongas, y quien lo reciba de ti |
| **Un agente al que le abres la puerta** | El servicio con el que hable ese agente |
| **Una tarea que guardas en tu calendario** | Google, Microsoft o el Calendario de Apple, según sus términos |
| **Un documento que compartes con un complemento en vez de Folio** (cuando se puedan instalar complementos) | Los servidores que ese complemento nombró y tú aprobaste, según sus términos |

[Cada opción en detalle](https://github.com/rgment-dev/Tisty/blob/main/PRIVACY.md#the-part-that-is-not-everything-stays-local).

## Las peticiones de red que hace Tisty

**Por su cuenta**, Tisty revisa si hay una versión nueva, y solo dice qué versión usa. Sincronizar con una nube que conectas, y un documento que tiene link, suman revisiones propias. La revisión de versión no lleva nada tuyo; sincronizar lleva tu almacén a la nube que elegiste.

**Todo lo demás espera por ti**: **Actualizar** (o la descarga que sigue sola si activas **Instalar actualizaciones automáticamente**), la vista previa de un link, la guía de Markdown, las imágenes de la ayuda, las imágenes de un archivo abierto desde fuera y compartir por link.

[Cada petición, qué pide, cuándo y cada cuánto](https://github.com/rgment-dev/Tisty/blob/main/PRIVACY.md#the-request-tisty-makes-on-its-own).

## Actualizaciones

Tisty busca una versión nueva en este orden, y pasa a la siguiente dirección si una no responde, manda un archivo cuya firma no es válida o manda uno más viejo que el último que aceptó:

1. Tu fuente propia, si pusiste una en *Ayuda y acerca de* › **Fuente propia de actualizaciones**.
2. `www.tisty.app/update/`.
3. `rgment.dev/update/tisty/`.
4. `raw.githubusercontent.com/rgment-dev/Tisty/manifest/`.
5. Las direcciones que anunció un manifiesto firmado.

Una copia de la Microsoft Store pregunta a Windows y al catálogo público de la tienda, al abrir Tisty y cada seis horas. Usa estas direcciones solo si el catálogo no responde. [Cómo funciona](https://github.com/rgment-dev/Tisty/blob/main/PRIVACY.md#if-tisty-came-from-the-microsoft-store).

- **Qué ve cada una**: la dirección de red de este equipo y `tisty/<versión>`. Nada más.
- **Quién es**: los dos dominios pasan por Cloudflare y redirigen a GitHub; raw y las descargas son de GitHub. Quien mantiene Tisty ve cuántas consultas de versión llegan, por versión y país.
- **Cada cuánto**: al abrir Tisty y, mientras está abierto, cuando ya pasó un día desde la última respuesta. **Buscar actualizaciones** consulta todas las direcciones y se queda con la más nueva.
- **Todo va firmado**: el manifiesto y los archivos del canal con SLH-DSA y con Ed25519, las dos, y el instalador con su propia clave. Un archivo con una firma que no es válida nunca se usa, así que una dirección equivocada solo puede fallar.
- **Para desactivarlo**: apaga **Buscar actualizaciones automáticamente** en *Ayuda y acerca de*. Tisty solo pregunta cuando presionas **Buscar actualizaciones**.

[Cada petición en detalle](https://github.com/rgment-dev/Tisty/blob/main/PRIVACY.md#the-request-tisty-makes-on-its-own).

## Tu identidad al compartir

Un par de llaves que Tisty crea en este equipo firma cada documento que compartes. La secreta nunca sale de tus equipos; la pública permite comprobar tu firma. Puedes firmar con un alias.

Tu documento se cifra en este equipo antes de salir, y la llave que lo abre viaja en el link, después del `#`, que nunca llega a Folio. Tu frase de 24 palabras es el respaldo de esa identidad: guárdala fuera de Tisty, y nadie de Tisty ni de Folio te la pedirá nunca.

[Qué ve Folio](https://github.com/rgment-dev/Tisty/blob/main/PRIVACY.md#sharing-by-link).

## Tus agentes en la carpeta Agentes

La carpeta **Agentes** guarda las reglas, skills y memoria de tus agentes como documentos. **Traer** solo copia los archivos que marcas; **Sincronizar** además escribe, en este equipo, los archivos que lee cada agente, y cada agente envía lo que lee al servicio con el que trabaja. No hace ninguna petición de red, deja fuera los archivos de ajustes de tus agentes (salvo uno que una skill lleve en su propia carpeta) y los archivos de credenciales que reconoce por su nombre o su forma, y nunca escribe encima de un cambio hecho fuera.

[Qué lee, cuándo y qué viaja](https://github.com/rgment-dev/Tisty/blob/main/PRIVACY.md#your-assistants-files-in-agents) · [Cómo usarla](Carpeta-AGENTS).

## Los agentes que conectas

**Configuración › Agentes › Conectados** lee los archivos de ajustes de tus agentes en este equipo, para mostrar cómo está cada uno, y escribe la entrada y los hooks de Tisty cuando haces clic. Al abrir la ventana con la puerta abierta, también pone al día los hooks que escribió un Tisty anterior, y te dice en qué agentes. Los hooks de Tisty leen el paso que da un agente, no la conversación: en Codex y Copilot CLI miran cada mensaje que envías solo para buscar el nombre de una skill. Guardan en este equipo marcas y las líneas que miden tus hooks y skills, hasta 30 días, y la carpeta de un repositorio desde el que un agente hizo push.

[Qué archivos, cuándo y para qué](https://github.com/rgment-dev/Tisty/blob/main/PRIVACY.md#the-agents-you-connect) · [La puerta que le abres a un agente](https://github.com/rgment-dev/Tisty/blob/main/PRIVACY.md#the-door-you-can-open-for-an-assistant).

## Complementos

Todavía no se pueden instalar complementos. Para los que vendrán, y para los propios de Tisty:

- **Solo los servidores que aprobaste.** Un complemento corre en un marco propio que solo carga sus propios archivos, con WebRTC bloqueado. Si apruebas su permiso de red, Tisty envía sus peticiones por él, siempre por `https` y solo a los servidores que nombró, nunca a tu propia red, aunque la dirección de tu router en internet cuenta como externa. Sin ese permiso no envía nada fuera de tu equipo, y si se lo quitas deja de enviar al momento.
- **Cómo sincronizas.** Con su permiso, ve si este equipo sincroniza con una carpeta, con una nube o con nada, y cuándo fue la última vez. Nunca la carpeta, el proveedor ni la cuenta. Con otro permiso puede iniciar una sincronización mientras trabaja para ti, una vez por minuto y 30 veces al día como mucho, nunca mientras la pausaste, sin conexión o con una decisión pendiente, y solo sabe si algo se movió.
- **Sus ajustes son tuyos.** Los cambias en Configuración › Complementos; el complemento solo los lee. Se quedan en este equipo, nunca van a un documento y se borran al quitarlo.
- **Solo lo que aprobaste.** Lee las listas y carpetas que aprobaste, y nunca tu diario, salvo que apruebes el diario mismo.
- **Compartir con un complemento.** Folio sigue siendo lo predeterminado. Un complemento puede ofrecer otra forma solo con sus permisos de compartir y de red aprobados, y solo si lo eliges. Entonces recibe el texto y el título del documento para sus propios servidores, según sus propios términos. Si no puede compartir, no se envía nada.
- **El directorio de la comunidad.** Explorarlo y buscar en él ocurre en tu equipo. Solo pide la lista firmada a GitHub, o a la dirección que pongas, y el archivo con los textos largos que esa lista nombra, cuando presionas **Actualizar el directorio**, y el paquete y su firma a la dirección del propio complemento cuando presionas **Instalar**. Ninguna petición lleva nada tuyo, aunque quien responde ve tu dirección de red. Si la lista dice que una versión que tienes instalada se retiró por seguridad, o por incumplir los términos, Tisty la pausa en tu equipo y te dice el motivo, y tú decides si la enciendes otra vez o la quitas. Ninguna versión lo pide todavía.
- **Tus agentes leen sus guías.** Cuando un agente lo pide, `tisty mcp` lee la guía de cada complemento al que permitiste ofrecer una, desde este equipo, y la sirve solo mientras coincida con lo que aprobaste.

[Qué lee y qué envía cada uno](https://github.com/rgment-dev/Tisty/blob/main/PRIVACY.md#plugins).

## Sin IA

Tisty no usa IA ni aprendizaje automático sobre tus datos, y no envía nada a ningún modelo. El lenguaje natural son reglas fijas en tu equipo, y lo que [Brainsty](Red-de-Brainsty#parecidos) encuentra parecido sale de una lista fija de palabras en español e inglés que viene con Tisty y no aprende de lo que escribes.

Si conectas un agente tuyo por [[MCP|Agentes-y-MCP]], lo que lea va donde vaya ese agente. Esa puerta viene abierta en una instalación nueva. **Quitarle la voz**, en Configuración › Agentes › Puerta, la cierra.

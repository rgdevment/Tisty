// What the generated pages say around the calls: the words of each call are in docs/plugins/reference.
export const TOPICS = [
  {
    page: { en: "api-tasks", es: "api-tareas" },
    areas: ["tasks"],
    title: { en: "Tasks", es: "Tareas" },
    is: { en: "Calls to read the person's tasks, create new ones and leave notes on them.", es: "Llamadas para leer las tareas de la persona, crear otras y dejarles notas." }
  },
  {
    page: { en: "api-documents", es: "api-documentos" },
    areas: ["docs"],
    title: { en: "Documents", es: "Documentos" },
    is: { en: "Calls to read, search, create and change the person's documents.", es: "Llamadas para leer, buscar, crear y modificar los documentos de la persona." }
  },
  {
    page: { en: "api-links", es: "api-enlaces" },
    areas: ["links"],
    title: { en: "Links", es: "Enlaces" },
    is: { en: "Calls to read how tasks, documents, tags and files are connected.", es: "Llamadas para leer cómo se conectan las tareas, los documentos, las etiquetas y los archivos." }
  },
  {
    page: { en: "api-linked-files", es: "api-archivos-externos" },
    areas: ["linked"],
    title: { en: "Files outside Tisty", es: "Archivos fuera de Tisty" },
    is: { en: "Calls to read and write the files outside Tisty that the person approves.", es: "Llamadas para leer y escribir los archivos fuera de Tisty que la persona autoriza." }
  },
  {
    page: { en: "api-blocks", es: "api-bloques" },
    areas: ["block", "sheet"],
    title: { en: "Blocks and sheets", es: "Bloques y hojas" },
    is: { en: "Calls for a page that shows a block inside a document, or a whole document.", es: "Llamadas para una página que muestra un bloque dentro de un documento, o un documento completo." }
  },
  {
    page: { en: "api-cards", es: "api-tarjetas" },
    areas: ["card", "tree"],
    title: { en: "Cards and sidebar", es: "Tarjetas y barra lateral" },
    is: { en: "Calls to show the folder of agents, with a card on each document and rows in the sidebar.", es: "Llamadas para mostrar la carpeta de agentes, con una tarjeta en cada documento y filas en la barra lateral." }
  },
  {
    page: { en: "api-interface", es: "api-interfaz" },
    areas: ["ui", "notices"],
    title: { en: "Interface", es: "Interfaz" },
    is: { en: "Calls to open, copy and save things in Tisty, update the entries of the plugin and show notices.", es: "Llamadas para abrir, copiar y guardar elementos en Tisty, actualizar las opciones del plugin y mostrar avisos." }
  },
  {
    page: { en: "api-events", es: "api-eventos" },
    areas: ["command", "capture", "events", "look", "ping"],
    title: { en: "Commands and events", es: "Comandos y eventos" },
    is: { en: "Calls Tisty makes to the plugin when the person runs a command, captures a text or something changes.", es: "Llamadas que Tisty hace al plugin cuando la persona ejecuta un comando, captura un texto o algo cambia." }
  },
  {
    page: { en: "api-storage", es: "api-datos" },
    areas: ["store", "settings"],
    title: { en: "Data and settings", es: "Datos y ajustes" },
    is: { en: "Calls to keep the plugin's own data and read the settings the person chose.", es: "Llamadas para guardar los datos del plugin y leer los ajustes que eligió la persona." }
  },
  {
    page: { en: "api-system", es: "api-sistema" },
    areas: ["network", "permissions", "processes", "platform"],
    title: { en: "Network, permissions and system", es: "Red, permisos y sistema" },
    is: { en: "Calls to connect to a site, check a permission and run a script on the computer.", es: "Llamadas para conectarse a un sitio, comprobar un permiso y ejecutar un script en el equipo." }
  },
  {
    page: { en: "api-sharing", es: "api-compartir" },
    areas: ["share", "sync"],
    title: { en: "Sharing and sync", es: "Compartir y sincronizar" },
    is: { en: "Calls to share a document through a service and start a sync.", es: "Llamadas para compartir un documento mediante un servicio e iniciar una sincronización." }
  },
  {
    page: { en: "api-agents", es: "api-agentes" },
    areas: ["agents"],
    title: { en: "Agents", es: "Agentes" },
    is: { en: "Calls to see and manage the rules, skills and hooks of the person's agents.", es: "Llamadas para ver y administrar las reglas, las skills y los hooks de los agentes de la persona." }
  }
];

export const LABELS = {
  title: { en: "API: {0}", es: "API: {0}" },
  types: { en: "Types", es: "Tipos" },
  typesIntro: { en: "Types used by calls of more than one topic. The types of a single topic are at the end of its page.", es: "Tipos que usan las llamadas de varios temas. Los tipos de un solo tema están al final de su página." },
  sharedTypes: { en: "The types that several topics share are in [Types]({0}).", es: "Los tipos que comparten varios temas están en [Tipos]({0})." },
  permission: { en: "Permission", es: "Permiso" },
  permissions: { en: "Permissions", es: "Permisos" },
  since: { en: "Since", es: "Desde" },
  sinceSaid: { en: "API {0} (Tisty {1})", es: "API {0} (Tisty {1})" },
  noPermission: { en: "none", es: "ninguno" },
  and: { en: "and", es: "y" },
  or: { en: "or", es: "o" },
  partly: { en: "Some uses also need {0}.", es: "Algunos usos requieren además {0}." },
  fromTisty: { en: "Tisty makes this call. The plugin receives it with `{0}`.", es: "Tisty hace esta llamada. El plugin la recibe con `{0}`." },
  parameters: { en: "Parameters", es: "Parámetros" },
  noParameters: { en: "It takes no parameters.", es: "No lleva parámetros." },
  response: { en: "Response", es: "Respuesta" },
  nothing: { en: "It returns no data (`null`).", es: "No devuelve datos (`null`)." },
  returns: { en: "It returns {0}.", es: "Devuelve {0}." },
  plugged: { en: "The plugin answers with {0}.", es: "El plugin responde con {0}." },
  pluggedNothing: { en: "The plugin answers with no data.", es: "El plugin responde sin datos." },
  limits: { en: "Limits", es: "Límites" },
  errors: { en: "Errors", es: "Errores" },
  may: { en: "The plugin can refuse the call with one of these reasons:", es: "El plugin puede rechazar la llamada con uno de estos motivos:" },
  name: { en: "Name", es: "Nombre" },
  type: { en: "Type", es: "Tipo" },
  required: { en: "Required", es: "Obligatorio" },
  yes: { en: "Yes", es: "Sí" },
  no: { en: "No", es: "No" },
  description: { en: "Description", es: "Descripción" },
  limit: { en: "Limit", es: "Límite" },
  value: { en: "Value", es: "Valor" },
  reason: { en: "Reason", es: "Motivo" },
  cause: { en: "Cause", es: "Causa" },
  meaning: { en: "Meaning", es: "Significado" },
  todo: { en: "What to do", es: "Qué hacer" },
  topic: { en: "Topic", es: "Tema" },
  calls: { en: "Calls", es: "Llamadas" },
  allows: { en: "What it allows", es: "Qué permite" },
  usedBy: { en: "Calls that use it", es: "Llamadas que lo usan" },
  optionalOnly: { en: "only as optional", es: "solo como opcional" },
  minimal: { en: "Minimal", es: "Mínimo" },
  medium: { en: "Medium", es: "Medio" },
  risky: { en: "Risky", es: "Riesgoso" },
  critical: { en: "Critical", es: "Crítico" },
  waits: { en: "Response time", es: "Tiempo de respuesta" },
  waitsPerson: { en: "No limit. Tisty answers once the person decides.", es: "Sin límite. Tisty responde cuando la persona decide." },
  waitsWrite: { en: "No limit. Tisty answers once the change is saved or refused.", es: "Sin límite. Tisty responde cuando el cambio se guarda o se rechaza." },
  often: { en: "{0} calls every {1}", es: "{0} llamadas cada {1}" },
  oftenLabel: { en: "Frequency", es: "Frecuencia" },
  seconds: { en: "{0} seconds", es: "{0} segundos" },
  second: { en: "1 second", es: "1 segundo" },
  minutes: { en: "{0} minutes", es: "{0} minutos" },
  minute: { en: "1 minute", es: "1 minuto" },
  pixels: { en: "{0} pixels", es: "{0} píxeles" },
  most: { en: "Maximum: {0}.", es: "Máximo: {0}." },
  mostCharacters: { en: "Maximum: {0} characters.", es: "Máximo: {0} caracteres." },
  mostItems: { en: "Maximum: {0} items.", es: "Máximo: {0} elementos." }
};

export const LIMITS = {
  runningAtOnce: { en: "Calls of the plugin running at the same time, of any kind", es: "Llamadas del plugin en curso al mismo tiempo, de cualquier tipo" },
  timeoutMs: { en: "Time to respond", es: "Tiempo para responder" },
  callsAtOnce: { en: "Calls of this kind at the same time", es: "Llamadas de este tipo al mismo tiempo" },
  apartMs: { en: "Minimum time between two calls", es: "Tiempo mínimo entre dos llamadas" },
  callsADay: { en: "Calls per day", es: "Llamadas por día" },
  requests: { en: "Requests at the same time", es: "Solicitudes al mismo tiempo" },
  answerMs: { en: "Time for the site to respond", es: "Tiempo para que el sitio responda" },
  questionsUntilTistyOpens: { en: "Questions until Tisty is opened again", es: "Preguntas hasta que Tisty se vuelva a abrir" },
  agents: { en: "Agents", es: "Agentes" },
  timeoutSecondsMost: { en: "Time a hook can run", es: "Tiempo de ejecución de un hook" },
  aboutCharacters: { en: "Characters of the description", es: "Caracteres de la descripción" },
  lines: { en: "Lines compared", es: "Líneas comparadas" },
  documents: { en: "Documents", es: "Documentos" },
  aboveMost: { en: "Space above the drawing", es: "Espacio sobre el dibujo" },
  lettersMost: { en: "Width of the drawing, in `em`", es: "Ancho del dibujo, en `em`" },
  svgCharacters: { en: "Characters of the SVG", es: "Caracteres del SVG" },
  sourceCharacters: { en: "Characters of the block", es: "Caracteres del bloque" },
  heightLeast: { en: "Minimum height", es: "Altura mínima" },
  heightMost: { en: "Maximum height", es: "Altura máxima" },
  documentBytes: { en: "Size of the document", es: "Tamaño del documento" },
  bodyCharacters: { en: "Characters per response", es: "Caracteres por respuesta" },
  itemsAtOnce: { en: "Items per response", es: "Elementos por respuesta" },
  blocks: { en: "Blocks per response", es: "Bloques por respuesta" },
  names: { en: "Names in the manifest", es: "Nombres en el manifiesto" },
  fileBytes: { en: "Size of the file", es: "Tamaño del archivo" },
  files: { en: "Files", es: "Archivos" },
  eachFileTogetherBytes: { en: "Size of each file, when several are sent", es: "Tamaño de cada archivo, si se envían varios" },
  togetherBytes: { en: "Total size of the files", es: "Tamaño total de los archivos" },
  decisions: { en: "Decisions per response", es: "Decisiones por respuesta" },
  edges: { en: "Links per response", es: "Enlaces por respuesta" },
  nodes: { en: "Nodes per response", es: "Nodos por respuesta" },
  widthMost: { en: "Width of the picture", es: "Ancho de la imagen" },
  headers: { en: "Headers", es: "Encabezados" },
  sentBytes: { en: "Size of what is sent", es: "Tamaño de lo que se envía" },
  runMs: { en: "Time the script can run", es: "Tiempo de ejecución del script" },
  scriptBytes: { en: "Size of the script", es: "Tamaño del script" },
  textCharacters: { en: "Characters of the text", es: "Caracteres del texto" },
  keys: { en: "Names kept", es: "Nombres guardados" },
  storeBytes: { en: "Total size of the data", es: "Tamaño total de los datos" },
  valueBytes: { en: "Size of each value", es: "Tamaño de cada valor" },
  pageCharacters: { en: "Characters of the task's page", es: "Caracteres de la página de la tarea" },
  noteCharacters: { en: "Characters of each note", es: "Caracteres de cada nota" },
  bytes: { en: "Size of the rows", es: "Tamaño de las filas" },
  levels: { en: "Levels", es: "Niveles" },
  rows: { en: "Rows", es: "Filas" }
};

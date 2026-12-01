const words = {
  wiredListen: ["Listening", "Escucha"],
  wiredRan: ["Last used: {name}", "Último uso: {name}"],
  wiredNeverRan: ["No sessions yet", "Aún sin sesiones"],
  wiredPartsWhat: [
    "Listening: the agent reads and writes your tasks and documents. Hooks: at the start it gets what it left open and, at the end, it is reminded to note what it did. Skills: they power it up to create tasks, documents, daily notes and ideas in Tisty. Open an agent to turn each part on or off.",
    "Escucha: el agente lee y escribe tus tareas y documentos. Hooks: al empezar recibe lo que dejó abierto y, al terminar, se le recuerda anotar lo hecho. Skills: lo potencian para crear tareas, documentos, diarios e ideas en Tisty. Abre un agente para encender o apagar cada parte.",
  ],
  wiredUpdate: ["Update", "Actualizar"],
  wiredUpdateTitle: ["Update the hooks of {name}", "Actualizar los hooks de {name}"],
  wiredListenKnob: ["Listening for {name}", "Escucha de {name}"],
  wiredListenOut: [
    "Turning listening off disconnects {name} from Tisty: its hooks go too. Tisty's skills stay in their folder.",
    "Apagar la Escucha desconecta a {name} de Tisty: se quitan también sus hooks. Las skills de Tisty quedan en su carpeta.",
  ],
  wiredHooksKnob: ["Hooks for {name}", "Hooks de {name}"],
  wiredHooksAddTitle: ["Add Tisty's hooks to {name}", "Poner los hooks de Tisty en {name}"],
  wiredHooksAdd: ["Add them", "Ponerlos"],
  wiredHooksPausedAll: [
    "Paused for every agent in Door",
    "En pausa para todos los agentes en Puerta",
  ],
  wiredListenSaid: ["Tisty as an MCP server · {name}", "Tisty como servidor MCP · {name}"],
  wiredHooksTitle: ["Hooks", "Hooks"],
  wiredHooksMine: ["Tisty wrote them in {name}.", "Tisty los escribió en {name}."],
  wiredHooksNone: ["Tisty's hooks are not in {name}.", "Los hooks de Tisty no están en {name}."],
  wiredHooksBrought: [
    "The Tisty plugin brings them, so Tisty doesn't write its own.",
    "Los trae el plugin de Tisty, así que Tisty no escribe los suyos.",
  ],
  wiredHooksBroughtExtension: [
    "The Tisty extension brings them, so Tisty doesn't write its own.",
    "Los trae la extensión de Tisty, así que Tisty no escribe los suyos.",
  ],
  wiredSkillsTitle: ["Skills", "Skills"],
  wiredSkillsSaid: ["Tisty's, in {name}", "Las de Tisty, en {name}"],
  wiredSkillsAllOn: ["On for every agent", "Encendidas para todos los agentes"],
  wiredSkillsAllOff: ["Off for every agent", "Apagadas para todos los agentes"],
  wiredSkillsAlso: ["Also read by {name}", "También la leen {name}"],
  wiredSkillsAlsoMore: [
    "Also read by {name} and {other} more",
    "También la leen {name} y {other} más",
  ],
  wiredSkillsChange: ["Change", "Cambiar"],
  ownHooksSome: ["In {name} of {other} agents", "En {name} de {other} agentes"],
  ownAsksSaid: ["Needs you: {name}", "Pide tu atención: {name}"],
  ownNeedLine: ["{name}: {other}", "{name}: {other}"],
  ownNeedAstray: [
    "its connection points somewhere else. Fix it in Agents.",
    "su conexión apunta a otro lado. Arréglala en Agentes.",
  ],
  ownNeedTwoServers: [
    "it has two Tisty servers. Remove Tisty's entry in Agents.",
    "tiene dos servidores de Tisty. Quita la entrada de Tisty en Agentes.",
  ],
  ownNeedHooksTwice: [
    "it has Tisty's hooks twice. Remove them in Agents.",
    "tiene los hooks de Tisty dos veces. Quítalos en Agentes.",
  ],
  ownNeedHooksStray: [
    "its hooks point to a file that is not Tisty. Fix them in Agents.",
    "sus hooks apuntan a un archivo que no es Tisty. Arréglalos en Agentes.",
  ],
  ownNeedHooksLeft: [
    "it is not connected, but Tisty's hooks are still there. Remove them in Agents.",
    "no está conectado, pero los hooks de Tisty siguen ahí. Quítalos en Agentes.",
  ],
  ownNeedHooksNewest: [
    "it lacks Tisty's newest hooks. Update them in Agents.",
    "le faltan los hooks más nuevos de Tisty. Actualízalos en Agentes.",
  ],
  ownNeedApprove: [
    "approve its hooks in Codex with /hooks.",
    "aprueba sus hooks en Codex con /hooks.",
  ],
  wiredLeftHooks: [
    "Tisty isn't connected, but its hooks are still in {name}.",
    "Tisty no está conectado, pero sus hooks siguen en {name}.",
  ],
  wiredHooksOut: ["Remove them", "Quitarlos"],
  joinGives: [
    "Tisty gives {name} its listening: it can read and write in your Tisty.",
    "Tisty le da a {name} su escucha: puede leer y escribir en tu Tisty.",
  ],
  joinGivesAll: [
    "Tisty gives these agents its listening: they can read and write in your Tisty.",
    "Tisty les da a estos agentes su escucha: pueden leer y escribir en tu Tisty.",
  ],
  joinGivesSkills: [
    "It adds Tisty's skills, which power it up to create tasks, documents, daily notes and ideas in Tisty.",
    "Pone las skills de Tisty, que lo potencian para crear tareas, documentos, diarios e ideas en Tisty.",
  ],
  joinGivesHooks: [
    "And its hooks, which help keep the progress up to date: at the start the agent gets what it left open and, at the end, it is reminded to note what it did. One of them can pause a call to ask whether some notes belong in Tisty.",
    "Y sus hooks, que ayudan a mantener el avance al día: al empezar, el agente recibe lo que dejó abierto y, al terminar, se le recuerda anotar lo hecho. Uno de ellos puede frenar una llamada para preguntarle si unas notas van en Tisty.",
  ],
  joinParts: ["Choose by parts", "Elegir por partes"],
  welcomeAgents: ["Do you use AI agents?", "¿Usas agentes de IA?"],
  welcomeAgentsWhy: [
    "Turn on listening, skills and hooks to help them work with Tisty.",
    "Activa la escucha, las skills y los hooks para ayudarles a trabajar con Tisty.",
  ],
  welcomeAgentsFound: ["Found on this computer", "Encontré en este equipo"],
  welcomeAgentsNone: ["I found no agents on this computer.", "No encontré agentes en este equipo."],
  welcomeAgentsNoneHow: [
    "If you say yes, Tisty is ready: when you install one, you connect it with one click in Settings › Agents.",
    "Si dices que sí, Tisty queda listo: cuando instales uno, lo conectas con un clic en Configuración › Agentes.",
  ],
  welcomeAgentsListen: [
    "Listening: they can read and write your tasks and documents.",
    "Escucha: pueden leer y escribir tus tareas y documentos.",
  ],
  welcomeAgentsSkills: [
    "Skills: they power them up to create tasks, documents, daily notes and ideas.",
    "Skills: los potencian para crear tareas, documentos, diarios e ideas.",
  ],
  welcomeAgentsHooks: [
    "Hooks: they keep their progress up to date. At the start they get what they left open and, at the end, they are reminded to note what they did.",
    "Hooks: mantienen su avance al día. Al empezar reciben lo que dejaron abierto y, al terminar, se les recuerda anotar lo hecho.",
  ],
  welcomeAgentsFine: [
    "Tisty writes only its own lines in each agent's files. In Claude Code and Gemini CLI it first reads its plugin's or extension's records, so as not to connect or hook them twice. Change it whenever you want in Settings › Agents.",
    "Tisty escribe solo sus propias líneas en los archivos de cada agente. En Claude Code y Gemini CLI lee antes el registro de su plugin o extensión, para no conectarlos ni ponerles hooks dos veces. Lo cambias cuando quieras en Configuración › Agentes.",
  ],
  welcomeAgentsLater: [
    "Change it whenever you want in Settings › Agents.",
    "Lo cambias cuando quieras en Configuración › Agentes.",
  ],
  welcomeAgentsNo: ["No, thanks", "No, gracias"],
  welcomeAgentsYes: ["Yes, turn them on", "Sí, actívalos"],
  welcomeAgentsWorking: ["Connecting…", "Conectando…"],
  welcomeAgentsDone: ["Ready", "Listo"],
  welcomeAgentsOn: ["connected to Tisty", "conectado con Tisty"],
  welcomeAgentsOnWith: ["connected; {name}", "conectado; {name}"],
  welcomeAgentsTrust: [
    "connected; approve its hooks in Codex with /hooks",
    "conectado; apruébalos en Codex con /hooks",
  ],
  welcomeAgentsOpen: [
    "Agents can use Tisty now. When you install one, connect it in Settings › Agents.",
    "Los agentes ya pueden usar Tisty. Cuando instales uno, lo conectas en Configuración › Agentes.",
  ],
  welcomeAgentsRestart: [
    "Quit each agent completely and open it again for it to read this.",
    "Cierra cada agente del todo y ábrelo otra vez para que lo lea.",
  ],
  welcomeAgentsGo: ["Start", "Empezar"],
  tistySkillsHooksGo: ["See in Agents", "Ver en Agentes"],
  wiredByPlugin: [
    "The Tisty plugin already connects Claude Code, so Tisty didn't write its own entry.",
    "El plugin de Tisty ya conecta Claude Code, así que Tisty no escribió su propia entrada.",
  ],
  wiredRecordUnread: [
    "{name} could not be read, and it tells whether the Tisty plugin already connects Claude Code, so nothing was written.",
    "{name} no se pudo leer, y dice si el plugin de Tisty ya conecta Claude Code, así que no se escribió nada.",
  ],
  wiredListenPlugin: [
    "The Tisty plugin brings it, so Tisty doesn't write its own.",
    "La trae el plugin de Tisty, así que Tisty no escribe la suya.",
  ],
  wiredTwoServers: [
    "The Tisty plugin connects it too, so Claude Code has two Tisty servers. Remove Tisty's own entry from {name} to keep the plugin's: the file keeps a copy beside it, ending in .before-tisty-last.",
    "El plugin de Tisty también lo conecta, así que Claude Code tiene dos servidores de Tisty. Quita la entrada de Tisty de {name} para dejar la del plugin: el archivo guarda una copia al lado, que termina en .before-tisty-last.",
  ],
  wiredLeave: ["Remove Tisty's entry", "Quitar la entrada de Tisty"],
  wiredLeft: [
    "Removed. Claude Code keeps the plugin's server: quit it completely and open it again.",
    "Quitada. Claude Code se queda con el servidor del plugin: sal de él del todo y ábrelo otra vez.",
  ],
  wiredForget: ["Stop reading the plugin", "Dejar de leer el plugin"],
  wiredForgot: [
    "Tisty no longer reads the plugin's records. Claude Code is still connected through the plugin.",
    "Tisty ya no lee el registro del plugin. Claude Code sigue conectado por el plugin.",
  ],
  welcomeAgentsByPlugin: [
    "already connected by the Tisty plugin",
    "ya lo conecta el plugin de Tisty",
  ],
} as const satisfies Record<string, readonly [string, string]>;

type Key = keyof typeof words;

const side = (n: 0 | 1) =>
  Object.fromEntries(Object.entries(words).map(([key, said]) => [key, said[n]])) as Record<
    Key,
    string
  >;

export const connectedEn = side(0);
export const connectedEs = side(1);

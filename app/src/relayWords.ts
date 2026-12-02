const words = {
  relayTitle: ["Pick up here", "Continúa aquí"],
  relayWhy: [
    "Open tasks an agent wrote in last, on any of your computers.",
    "Tareas abiertas en las que un agente escribió último, en cualquiera de tus equipos.",
  ],
  relayAgent: ["An agent", "Un agente"],
  relayHere: ["on this computer", "en este equipo"],
  relayOn: ["on {name}", "en {name}"],
  relayElsewhere: ["on another computer", "en otro equipo"],
  relaySteps: ["{name} of {other} steps", "{name} de {other} pasos"],
  relayNext: ["next: {name}", "siguiente: {name}"],
  relayStale: [
    "Its state is older than its steps or notes.",
    "Su estado es anterior a sus pasos o notas.",
  ],
  relayCopy: ["Copy for another agent", "Copiar para otro agente"],
  relayCopyTitle: [
    "Copies where this task stood, to paste in any agent, even one without Tisty",
    "Copia dónde quedó esta tarea, para pegarla en cualquier agente, aunque no tenga Tisty",
  ],
  relayCopied: ["Copied", "Copiado"],
  relayNotLeft: [
    "That task is no longer open, so there is nothing to copy.",
    "Esa tarea ya no está abierta, así que no hay nada que copiar.",
  ],
  relayNotCopied: [
    "It could not be copied to the clipboard.",
    "No se pudo copiar al portapapeles.",
  ],
  relayHide: ["Hide", "Ocultar"],
  relayHand: ["Hand over", "Pasar el relevo"],
  relayHandTitle: [
    "Syncs now, so another computer sees these tasks, and shows what to check in git",
    "Sincroniza ahora, para que otro equipo vea estas tareas, y muestra qué revisar en git",
  ],
  relayHanding: ["Syncing…", "Sincronizando…"],
  relayHanded: ["Done: your tasks travel now.", "Listo: tus tareas ya viajan."],
  relayHandFailed: [
    "It did not sync; the line at the bottom of the window says why.",
    "No se sincronizó; la línea del pie de la ventana dice por qué.",
  ],
  relayNoSync: [
    "This computer does not sync, so another one won't see these tasks.",
    "Este equipo no sincroniza, así que otro no verá estas tareas.",
  ],
  relaySetUpSync: ["Set up sync", "Configurar la sincronización"],
  relayGit: [
    "Tisty doesn't know what stayed in git. Before you leave, in the repository's folder:",
    "Tisty no sabe qué quedó en git. Antes de irte, en la carpeta del repo:",
  ],
  relayGitThen: [
    "If something is left, commit it and push it. Tisty never runs these.",
    "Si quedó algo, haz commit y push. Tisty nunca los ejecuta.",
  ],
  relaySynced: ["Synced {name}", "Sincronizado {name}"],
  relayNeverSynced: ["Not synced yet", "Aún sin sincronizar"],
  relayDetached: ["No branch", "Sin rama"],
  relayUncommitted: ["Not committed: {name}", "Sin commit: {name}"],
  relayNotPushed: ["Not pushed: {name}", "Sin subir: {name}"],
  relayNeverPushed: ["Never pushed", "Nunca subida"],
  relayRemoteGone: ["Its remote branch is gone", "Su rama remota ya no existe"],
  relayAllPushed: ["All pushed", "Todo subido"],
  relayCut: ["The turn was cut at {name}.", "El turno se cortó a las {name}."],
  relayRun: [
    "Before you leave, run this in a terminal:",
    "Antes de irte, corre esto en una terminal:",
  ],
  relayMain: [
    "This is the main branch. Check it before you leave:",
    "Es la rama principal. Revísala antes de irte:",
  ],
  relayClean: ["Nothing was left in git.", "No quedó nada en git."],
  relayNeverRuns: ["Tisty never runs them.", "Tisty nunca los ejecuta."],
  relayCopyCommands: ["Copy the commands", "Copiar los comandos"],
  relayConnect: ["Connect and continue", "Conectar y continuar"],
  relayConnectWhy: [
    "These tasks come from another computer, and no agent is connected to Tisty on this one yet.",
    "Estas tareas vienen de otro equipo, y en este aún no hay un agente conectado a Tisty.",
  ],
  relayConnected: [
    "{name} is connected: open it in the repository's folder and it starts with your open tasks. With another agent, copy the task.",
    "{name} está conectado: ábrelo en la carpeta del repo y arranca con tus tareas abiertas. Con otro agente, copia la tarea.",
  ],
} as const satisfies Record<string, readonly [string, string]>;

type Key = keyof typeof words;

const side = (n: 0 | 1) =>
  Object.fromEntries(Object.entries(words).map(([key, said]) => [key, said[n]])) as Record<
    Key,
    string
  >;

export const relayEn = side(0);
export const relayEs = side(1);

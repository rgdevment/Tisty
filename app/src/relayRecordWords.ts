const words = {
  relayRecordTitle: ["Relay between your computers", "Relevo entre tus equipos"],
  relayRecordWhy: [
    "For carrying on a project on another computer: its agent learns how git was left here. Off until you turn it on.",
    "Para seguir un proyecto en otro equipo: su agente sabe cómo quedó git aquí. Apagado hasta que lo enciendas.",
  ],
  relayRecordHereOnly: [
    "Kept on this computer only. Nothing travels until you send a project.",
    "Solo en este equipo. Nada viaja hasta que envíes un proyecto.",
  ],
  relayRecordTravels: [
    "What you sent travels with your sync to your other computers.",
    "Lo que enviaste viaja con tu sincronización a tus otros equipos.",
  ],
  relayRecordPendingOne: ["1 new project not sent", "1 proyecto nuevo sin enviar"],
  relayRecordPendingMany: ["{name} new projects not sent", "{name} proyectos nuevos sin enviar"],
  relayRecordPendingWhat: [
    "It stays on this computer until you send it or leave it out.",
    "Se queda en este equipo hasta que lo envíes o lo dejes fuera.",
  ],
  relayRecordSend: ["Send to my other computers", "Enviar a mis otros equipos"],
  relayRecordKeepOut: ["Don't send", "No enviar"],
  relayRecordLetIn: ["Allow again", "Permitir de nuevo"],
  relayRecordSee: ["See what is kept", "Ver lo guardado"],
  relayRecordHide: ["Hide what is kept", "Ocultar lo guardado"],
  relayRecordHereTitle: ["On this computer", "En este equipo"],
  relayRecordElsewhereTitle: ["From your other computers", "De tus otros equipos"],
  relayRecordNothing: [
    "Nothing kept yet. It fills in as your agents work.",
    "Aún no hay nada guardado. Se llena mientras tus agentes trabajan.",
  ],
  relayRecordUnknownProject: [
    "a project this computer does not have",
    "un proyecto que este equipo no tiene",
  ],
  relayRecordUnknownComputer: ["Another computer", "Otro equipo"],
  relayRecordDetached: ["no branch", "sin rama"],
  relayRecordFigures: [
    "{name} uncommitted · {other} not pushed",
    "{name} sin commitear · {other} sin subir",
  ],
  relayRecordOpenTurn: ["turn not ended", "turno sin terminar"],
  relayRecordSent: ["travels", "viaja"],
  relayRecordOnlyHere: ["only here", "solo aquí"],
  relayRecordLeftOutTitle: ["Never sent", "Nunca se envían"],
  relayRecordLeaveOutRule: [
    "An owner or project, like github.com/acme",
    "Un dueño o proyecto, como github.com/acme",
  ],
  relayRecordLeaveOutAdd: ["Leave out", "Dejar fuera"],
  relayRecordWipe: ["Delete on all my computers", "Borrar en todos mis equipos"],
  relayRecordWipeLead: [
    "Tisty deletes it here at once and asks each of your computers to delete its own when it next syncs.",
    "Tisty lo borra aquí al momento y pide a cada uno de tus equipos que borre lo suyo al sincronizar.",
  ],
  relayRecordWipeOne: [
    "A computer that is off deletes it when it runs again; older Tisty releases keep the copies they carried until then.",
    "Un equipo apagado lo borra cuando vuelve a correr; las versiones viejas de Tisty guardan hasta entonces las copias que llevaron.",
  ],
  relayRecordWipeTwo: [
    "Earlier versions your cloud keeps, and backups made by Tisty releases before 1.52, cannot be deleted from Tisty.",
    "Las versiones anteriores que guarda tu nube y las copias de seguridad hechas por versiones de Tisty anteriores a la 1.52 no se pueden borrar desde Tisty.",
  ],
  relayRecordWipeGo: ["Delete everywhere", "Borrar en todos"],
  relayRecordWiped: [
    "Deleted here. Your other computers delete theirs when they sync.",
    "Borrado aquí. Tus otros equipos borran lo suyo al sincronizar.",
  ],
  relayRecordWipedHereOnly: [
    "Deleted here. This computer has no history in your sync yet, so it could not ask the others; delete it from one that has.",
    "Borrado aquí. Este equipo aún no tiene historial en tu sincronización, así que no pudo pedírselo a los demás; bórralo desde uno que lo tenga.",
  ],
  relayRecordWipedBy: [
    "Deleted from {name}, so it was turned off here.",
    "Se borró desde {name}, así que aquí se apagó.",
  ],
  relayRecordWipedElsewhere: [
    "Deleted from another computer, so it was turned off here.",
    "Se borró desde otro equipo, así que aquí se apagó.",
  ],
  relayRecordOnTitle: [
    "Turn on relay between your computers?",
    "¿Encender el relevo entre tus equipos?",
  ],
  relayRecordOnLead: [
    "While an agent works, Tisty notes on this computer its branch, last commit, files not committed and commits not pushed. It keeps this for 14 days and reads no conversation.",
    "Mientras trabaja un agente, Tisty anota en este equipo su rama, su último commit, los archivos sin commitear y los commits sin subir. Lo guarda 14 días y no lee ninguna conversación.",
  ],
  relayRecordOnOne: [
    "Nothing leaves this computer until you send a project. File paths and project names never travel.",
    "Nada sale de este equipo hasta que envíes un proyecto. Nunca viajan rutas de archivos ni nombres de proyectos.",
  ],
  relayRecordOnTwo: [
    "Your cloud may keep earlier versions even after they are deleted. Tisty cannot delete those.",
    "Tu nube puede guardar versiones anteriores aunque se borren. Tisty no puede borrarlas.",
  ],
  relayRecordOnGo: ["Turn on", "Encender"],
} as const satisfies Record<string, readonly [string, string]>;

type Key = keyof typeof words;

const side = (n: 0 | 1) =>
  Object.fromEntries(Object.entries(words).map(([key, said]) => [key, said[n]])) as Record<
    Key,
    string
  >;

export const relayRecordEn = side(0);
export const relayRecordEs = side(1);

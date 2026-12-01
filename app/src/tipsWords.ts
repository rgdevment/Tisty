const words = {
  tipsLabel: ["Did you know…?", "¿Sabías que…?"],
  tipsOk: ["OK", "OK"],
  tipsNever: ["Don't show again", "No volver a mostrar"],
  tipsOff: ["Turn off tips", "Apagar los consejos"],
  tipsLocal: ["Stays on this computer", "No sale de este equipo"],
  tipsHow: ["How to use it", "Cómo usarla"],
  tipsCopy: ["Copy", "Copiar"],
  tipsCopied: ["Copied", "Copiado"],
  tipsWriteIn: ["Type it like this in {name}:", "Escríbelo así en {name}:"],
  tipsSayTo: ["Say this to {name}:", "Dile esto a {name}:"],
  tipsYourAgent: ["your agent", "tu agente"],
  tipsHint: [
    "{name} calls the shortcut; the rest is your own words.",
    "{name} llama al atajo; lo demás son tus palabras.",
  ],
  tipsHintSaid: [
    "With that phrase your agent knows what to do; the rest is your own words.",
    "Con esa frase tu agente sabe qué hacer; lo demás son tus palabras.",
  ],
  tipsSaidLead: ["Use the {name} skill.", "Usa la skill {name}."],
  tipsSaidStep: ["«Use the {name} skill»", "«Usa la skill {name}»"],
  tipsTypeLead: ["For example, type:", "Por ejemplo, escribe:"],
  tipsSetting: ["Tips", "Consejos"],
  tipsSettingWhy: [
    "«Did you know…?» about what you use most. It is worked out on this computer and never leaves it.",
    "«¿Sabías que…?» según lo que más usas. Se calcula en este equipo y no sale de aquí.",
  ],
  tipsAgain: ["Tips already seen", "Consejos ya vistos"],
  tipsAgainWhy: [
    "The ones you closed for good can show up again, one a week at most.",
    "Los que cerraste para siempre pueden volver a salir, uno por semana como máximo.",
  ],
  tipsAgainGo: ["Show them again", "Mostrarlos otra vez"],
  tipsAgainDone: ["They can show up again", "Pueden volver a salir"],

  tipSkillTaskTitle: [
    "Your idea already has a place to start",
    "Tu idea ya tiene por dónde empezar",
  ],
  tipSkillTaskBody: [
    "Tell your agent what you want to do and it leaves in Tisty the project's document and a task with its parts, each with steps you can check.",
    "Cuéntale a tu agente qué quieres hacer y te deja en Tisty el documento del proyecto y una tarea con sus partes, cada una con pasos que puedes comprobar.",
  ],
  tipSkillTaskSay: [
    "Let's build it, the family cookbook",
    "Construyámoslo, el recetario de la familia",
  ],
  tipSkillTaskHow1: [
    "Start the message with {name} and go on with what you want to do.",
    "Empieza el mensaje con {name} y sigue con lo que quieres hacer.",
  ],
  tipSkillTaskHow2: [
    "Your agent leaves the document and the task with its parts in Tisty.",
    "Tu agente deja en Tisty el documento y la tarea con sus partes.",
  ],
  tipSkillTaskHow3: [
    "Look them over; the work comes after, step by step.",
    "Revísalos; el trabajo viene después, paso a paso.",
  ],
  tipSkillTaskWhy: [
    "You see it because your agent created tasks in Tisty on several days.",
    "Lo ves porque tu agente creó tareas en Tisty en varios días.",
  ],

  tipSkillDefineTitle: [
    "Half-baked idea? Let it interview you",
    "¿Idea a medio cocinar? Deja que te entreviste",
  ],
  tipSkillDefineBody: [
    "Your agent asks one thing at a time, each with its recommendation, and at the close leaves a document you can read in a few minutes and the plan made from what you decided.",
    "Tu agente te pregunta una cosa a la vez, cada una con su recomendación, y al cerrar te deja un documento que se lee en pocos minutos y el plan armado con lo que decidiste.",
  ],
  tipSkillDefineSay: [
    "Interview me about the trip to Chiloé",
    "Entrevístame sobre el viaje a Chiloé",
  ],
  tipSkillDefineHow1: [
    "Start with {name} and the subject you want to pin down.",
    "Empieza con {name} y el tema que quieres aclarar.",
  ],
  tipSkillDefineHow2: [
    "Answer one question at a time; say «let's stop here» whenever you like.",
    "Responde una pregunta a la vez; di «paremos aquí» cuando quieras.",
  ],
  tipSkillDefineHow3: [
    "Open the definition and its plan in Tisty: what was decided, what is still open and what comes first.",
    "Abre en Tisty la definición y su plan: lo que se decidió, lo que sigue abierto y lo que va primero.",
  ],
  tipSkillDefineWhy: [
    "You see it because your agent wrote or edited documents in Tisty on several days.",
    "Lo ves porque tu agente escribió o editó documentos en Tisty en varios días.",
  ],

  tipSkillIdeaTitle: [
    "Good ideas don't knock first: ask it to keep them",
    "Las buenas ideas no avisan: pídele que las guarde",
  ],
  tipSkillIdeaBody: [
    "When you ask, your agent keeps it in your Ideas as one short name that brings it back; the detail waits for when you define it.",
    "Cuando se lo pides, tu agente la guarda en tus Ideas como un nombre corto que te la trae de vuelta; el detalle espera a cuando la definas.",
  ],
  tipSkillIdeaSay: [
    "Save this idea: a cookbook with grandma's recipes",
    "Guarda esta idea: un recetario con las recetas de la abuela",
  ],
  tipSkillIdeaHow1: [
    "Start with {name} and tell the idea in your own words.",
    "Empieza con {name} y cuenta la idea con tus palabras.",
  ],
  tipSkillIdeaHow2: [
    "Your agent writes it in Ideas as a short name, and you can change it.",
    "Tu agente la anota en Ideas como un nombre corto, y puedes cambiárselo.",
  ],
  tipSkillIdeaHow3: [
    "When you want to give it shape, go on with {name}.",
    "Cuando quieras darle forma, sigue con {name}.",
  ],
  tipSkillIdeaWhy: [
    "You see it because you already have several notes in Ideas.",
    "Lo ves porque ya tienes varias notas en Ideas.",
  ],

  tipSkillDailyTitle: [
    "Before you switch off, see what you moved today",
    "Antes de apagar, mira lo que avanzaste hoy",
  ],
  tipSkillDailyBody: [
    "Your agent tells you in a few lines what moved today in Tisty, list by list, with a link to each task and document.",
    "Tu agente te cuenta en pocas líneas qué se movió hoy en Tisty, lista por lista, con un enlace a cada tarea y documento.",
  ],
  tipSkillDailySay: ["What did I move forward today?", "¿Qué avancé hoy?"],
  tipSkillDailyHow1: [
    "At the end of the day, type {name} and your question.",
    "Al terminar el día, escribe {name} y tu pregunta.",
  ],
  tipSkillDailyHow2: [
    "Read the summary: a few lines per list, or grouped as you ask.",
    "Lee el resumen: unas líneas por lista, o agrupado como pidas.",
  ],
  tipSkillDailyHow3: [
    "Want to keep it? Ask it to write it in your Diary, if you opened it to your agents.",
    "¿Quieres guardarlo? Pídele que lo anote en tu Diario, si lo abriste a tus agentes.",
  ],
  tipSkillDailyWhy: [
    "You see it because you closed tasks on several days.",
    "Lo ves porque cerraste tareas en varios días.",
  ],

  tipEarlierTitle: [
    "You can see what an agent changed in a document, and go back",
    "Puedes ver qué cambió un agente en un documento, y volver atrás",
  ],
  tipEarlierBody: [
    "Tisty keeps earlier versions of each document, with what left and what arrived.",
    "Tisty guarda versiones anteriores de cada documento, con lo que se fue y lo que llegó.",
  ],
  tipEarlierHow1: ["Open the document.", "Abre el documento."],
  tipEarlierHow2: [
    "In the panel beside it, «History» › «See the history».",
    "En el panel de al lado, «Historial» › «Ver el historial».",
  ],
  tipEarlierHow3: [
    "Pick a version: «Compare» shows what changed and «Go back to this version» brings it back.",
    "Elige una versión: «Comparar» muestra qué cambió y «Volver a esta versión» la recupera.",
  ],
  tipEarlierWhy: [
    "You see it because an agent edited several of your documents this week.",
    "Lo ves porque un agente editó varios de tus documentos esta semana.",
  ],

  tipQuickTitle: ["Jot things down without opening Tisty: {name}", "Anota sin abrir Tisty: {name}"],
  tipQuickBody: [
    "It opens a small window from any program. Type and press Enter; Tab switches between task, idea and diary.",
    "Abre una ventana pequeña desde cualquier programa. Escribe y presiona Enter; con Tab cambias entre tarea, idea y diario.",
  ],
  tipQuickSay: ["Pay the light bill on Friday #home", "Pagar la luz el viernes #casa"],
  tipQuickGo: ["See shortcuts", "Ver atajos"],
  tipQuickWhy: [
    "You see it because you created tasks on several days.",
    "Lo ves porque creaste tareas en varios días.",
  ],

  tipNaturalTitle: ["Write the task the way you'd say it", "Escribe la tarea como la dirías"],
  tipNaturalBody: [
    "Tisty understands the day, the time and the tag, so there's no need to fill in each field.",
    "Tisty entiende el día, la hora y la etiqueta: no hace falta llenar cada campo.",
  ],
  tipNaturalSay: ["Call the bank tomorrow at 9 #work", "Llamar al banco mañana a las 9 #trabajo"],
  tipNaturalWhy: [
    "You see it because most of your tasks have no date.",
    "Lo ves porque la mayoría de tus tareas no tiene fecha.",
  ],

  tipPaletteTitle: ["Go anywhere with {name}", "Ve a cualquier parte con {name}"],
  tipPaletteBody: [
    "Find documents, tasks and folders by their name, without leaving the keyboard.",
    "Busca documentos, tareas y carpetas por su nombre, sin soltar el teclado.",
  ],
  tipPaletteHow1: [
    "Press {name} and type part of the name.",
    "Presiona {name} y escribe parte del nombre.",
  ],
  tipPaletteHow2: ["Start with «>» to see actions.", "Empieza con «>» para ver acciones."],
  tipPaletteHow3: ["Enter opens what you picked.", "Enter abre lo que elegiste."],
  tipPaletteWhy: [
    "You see it because you already keep many documents.",
    "Lo ves porque ya guardas muchos documentos.",
  ],

  tipBrainstyTitle: [
    "See how everything you keep connects",
    "Mira cómo se conecta todo lo que guardas",
  ],
  tipBrainstyBody: [
    "Brainsty draws your documents, tasks and tags as a network, and shows you what was left loose.",
    "Brainsty dibuja tus documentos, tareas y etiquetas como una red, y te muestra lo que quedó suelto.",
  ],
  tipBrainstyGo: ["Open Brainsty", "Abrir Brainsty"],
  tipBrainstyWhy: [
    "You see it because you already keep many documents.",
    "Lo ves porque ya guardas muchos documentos.",
  ],
} as const satisfies Record<string, readonly [string, string]>;

type Key = keyof typeof words;

const side = (n: 0 | 1) =>
  Object.fromEntries(Object.entries(words).map(([key, said]) => [key, said[n]])) as Record<
    Key,
    string
  >;

export const tipsEn = side(0);
export const tipsEs = side(1);

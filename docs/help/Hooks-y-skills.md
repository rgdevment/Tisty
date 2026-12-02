# Hooks y skills

Conectar un agente le da las herramientas de Tisty, pero no la costumbre de usarlas: al empezar no sabe dónde quedó, y al terminar se le olvida anotar. Para eso hay dos piezas más. Los **hooks** mantienen su avance al día: al empezar una sesión recibe lo que dejó abierto, y al terminar un turno se le recuerda anotar lo hecho. Las **skills de Tisty** le enseñan a trabajar con Tisty: retomar, ordenar y dejar el trabajo listo para el próximo.

Ninguna de las dos es obligatoria. Sin ellas, tu agente usa las mismas herramientas cuando se lo pides, y Tisty le pregunta igual si dejó su tarea al día. Y si prefieres trabajar sin agente, nada de esta página te hace falta.

Cómo conectar un agente está en [[Agentes y MCP|Agentes-y-MCP]]; una sesión llamada por llamada, en [[Cómo trabaja un agente|Cómo-trabaja-un-agente]].

## En corto

| | Hooks | Skills de Tisty |
| :-- | :-- | :-- |
| **Qué son** | Comandos que tu agente corre solo en algunos momentos de una sesión | Ocho carpetas con un `SKILL.md` que tu agente lee cuando lo que le pides calza con ellas |
| **Qué hacen** | Le traen sus tareas abiertas al empezar, le devuelven un turno una vez si trabajó sin escribir en Tisty, y le preguntan una vez antes de guardar notas en un archivo propio | Le enseñan a guardar ideas, a definir un proyecto y dejar su plan, a convertirlo en una tarea con sus partes, a registrar un bug, a escribir el informe de algo auditado o investigado, a contarte lo que hiciste hoy, a ordenar un documento y a dejar el trabajo listo para la próxima sesión |
| **Qué agentes** | Claude Code, Codex, Cursor, Antigravity CLI, Gemini CLI, GitHub Copilot, Qwen Code, Factory Droid, Devin Desktop y OpenCode | Claude Code, Cursor, Codex, GitHub Copilot, Gemini CLI, DeepSeek Harness, OpenCode, Kilo Code, Factory Droid, Amp, Qwen Code, Roo Code, Windsurf, Devin Desktop, Kiro, Cline y Antigravity |
| **Cómo llegan** | Con el agente, al conectarlo: un solo sí para la conexión, los hooks y las skills | El mismo sí. Valen para todo el equipo |
| **Dónde los ves** | **Configuración › Agentes › Conectados**, en la fila del agente, que se abre con un interruptor por parte | Lo mismo, y su propia ficha |
| **Cómo se detienen** | **Recordarle al empezar y al terminar cada turno**, en **Puerta**, los pausa en todos los agentes. El interruptor de **Hooks**, en la fila del agente, los saca de ese agente | **Apagar en este equipo**, en su ficha. Siguen en Tisty |
| **Con el plugin de Tisty** | El plugin de Claude Code y la extensión de Gemini CLI traen los suyos, y Tisty no escribe ninguno | Tisty las escribe igual: el plugin no trae ninguna desde la 1.7.0 |

Las dos valen solo en el equipo donde las enciendes: en otro equipo lo decides allá.

## Al abrir Tisty por primera vez

La bienvenida termina con una pregunta: **¿Usas agentes de IA?** Muestra los agentes que encontró en este equipo, qué hace cada parte, en una línea cada una, y cada archivo que escribiría su sí, antes de que respondas.

- **Sí, actívalos** deja que los agentes usen Tisty y conecta a cada agente encontrado, con sus hooks y las skills de Tisty. Después, **Listo** dice qué pasó, una línea por agente: «conectado con Tisty», «conectado; sus hooks ya los trae el plugin de Tisty» o, en Codex, «conectado; apruébalos en Codex con /hooks».
- **No, gracias** no escribe nada.

Si no encontró agentes, la pregunta sale igual: con un sí, Tisty queda listo, y cuando instales uno lo conectas con un clic. En los dos casos lo cambias después en **Configuración › Agentes**.

## La fila de cada agente

En **Configuración › Agentes › Conectados**, arriba de la lista, se dice una sola vez qué hace cada parte: la **Escucha**, los **hooks** y las **skills**. Cada agente conectado tiene una fila de una línea, con las partes que tiene encendidas:

> **Claude Code** · Escucha · Hooks · Skills

La fila solo tiene color cuando te pide algo: un punto ámbar junto al nombre y, debajo, qué hacer. Por ejemplo, «Apruébalo en Codex con /hooks.», unos hooks que apuntan a otro Tisty, con **Corregir**, o unos a los que les falta el más nuevo, con **Actualizar**. Dos servidores de Tisty, o hooks que corren dos veces, se avisan en rojo. Lo demás, como un agente recién conectado que aún no tuvo una sesión, no lleva color.

Al presionar la fila se abren sus tres partes, cada una con su archivo:

| Parte | Qué muestra | Cómo se apaga |
| :-- | :-- | :-- |
| **Escucha** | Tisty como servidor MCP, el archivo donde está escrito y lo que el agente ha escrito en Tisty | Su interruptor desconecta el agente, después de mostrarte los archivos. Se quitan también sus hooks; las skills quedan en su carpeta |
| **Hooks** | Quién los escribió y dónde, y cuándo corrieron por última vez | Su interruptor los quita solo de ese agente. Al encenderlo, te dice qué archivo va a escribir y los pone cuando aceptas |
| **Skills** | La carpeta donde están, qué otros agentes la leen y si están encendidas | **Cambiar** abre su ficha. Se encienden o se apagan para todos los agentes de este equipo, porque una carpeta como `~/.agents/skills` la leen muchos agentes a la vez |

Así, para tener todo en Claude Code y en Codex solo las skills, abre Codex y apaga **Hooks**.

Bajo **Hooks**, una línea dice cuándo corrieron:

| La línea dice | Qué pasa |
| :-- | :-- |
| **Último uso** y una hora | La última sesión que empezó en este equipo corrió los hooks de Tisty |
| **Aún sin sesiones** | Sus hooks están, pero ninguna sesión los ha corrido todavía. En Codex, corren cuando los apruebas con `/hooks`, y hasta entonces la fila te lo pide |
| **En pausa para todos los agentes en Puerta** | **Recordarle al empezar y al terminar cada turno** está apagado |

Un agente dentro de WSL no muestra último uso: sus hooks guardan su registro dentro de la distro. Cuando los hooks los trae el plugin o la extensión de Tisty, **Hooks** no tiene interruptor y lo dice: «Los trae la extensión de Tisty, así que Tisty no escribe los suyos.».

Unos hooks que apagas, o que rechazaste en [Hooks y skills para tus agentes](#al-conectar-un-agente), no se vuelven a ofrecer: se encienden con su interruptor.

## Los hooks

### Qué hacen

- **Al empezar una sesión**, el agente recibe las tres últimas tareas abiertas en que escribió cualquiera de tus agentes, en este equipo o en otro que ya sincronizó, la más nueva primero, con quién escribió cada una y dónde, cuántos pasos lleva cada una y el siguiente, lo que se movió desde entonces y lo que apremia. También recibe una línea con cómo está git en la carpeta de la sesión (rama, archivos sin commitear, commits sin subir), y un aviso cuando el estado de la tarea de esa carpeta es más viejo que sus últimas ediciones, para que otro agente u otra cuenta siga aunque el turno se haya cortado. Los commits que otro equipo no subió no se ven. Con el **Relevo entre tus equipos** encendido en los dos, sí: en un proyecto que enviaste, el agente sabe también cómo quedó git en el otro equipo y si este ya tiene su último commit. Cómo encenderlo está en [[Agentes y MCP|Agentes-y-MCP]]. Son unos 2.000 caracteres, y llegan aunque el agente no llame a Tisty.
- **Al terminar un turno que editó archivos y no escribió nada en Tisty**, le devuelve el turno una vez: si eso era trabajo de una tarea, que lo deje en un solo `task_edit_steps` (`action: "tick"` o `"set_state"`). Si el agente lo deja pasar, el hook calla hasta que vuelva a llamar a Tisty.
- **Cuando un turno dejó todos los pasos de su tarea marcados** sin decirla hecha, le devuelve el turno una vez para que haga `task_resolve` (`outcome: "done"`) con la prueba. Nunca con una tarea tuya.
- **Después de un `git push`, un `gh pr create` o un `gh pr merge`**, si en esa sesión el agente ya usó Tisty, le pregunta si terminó un paso o la tarea. En Claude Code, Devin Desktop y OpenCode la pregunta llega en el acto; en los demás agentes, al terminar el turno.
- **Antes de guardar notas en un archivo propio**, si va a crear un archivo de texto fuera de un repo, o a proponer por su cuenta una tarjeta de tarea en la aplicación de Claude sin haber escrito antes en Tisty en esa sesión, le pregunta una vez si va en Tisty, como cuenta la sección que sigue.

Lo que no edita archivos, como planificar o investigar, el hook del final no lo ve: ahí queda la pregunta que Tisty hace en sus propias respuestas, que llega a cualquier agente. Qué miran y qué queda está en [[Privacidad]].

### Antes de guardar notas en un archivo propio

Un agente con Tisty delante a veces deja el encargo para otro en un `.md`, donde nadie lo va a buscar. Este hook se lo pregunta **antes**, una sola vez, y lo deja pasar si insiste.

| Qué va a dejar | Qué le nombra Tisty |
| :-- | :-- |
| Algo que hacer: un encargo, un plan, lo que sigue otro día | Una tarea: `task_create`, o `task_note` y `task_edit_steps` con `state` en la que ya existe |
| Algo que se vuelve a leer: un análisis, un contrato, una decisión | Un documento: `workspace_search` y luego `doc_edit` o `doc_create` |
| Una tarjeta de tarea por su cuenta, en la aplicación de Claude | Una tarea: `task_create` en su lista, o `task_note` |

**Mira archivos de texto nuevos**: `.md`, `.markdown`, `.txt`, `.rst`, `.adoc`, `.org`, y los que se llaman `HANDOFF`, `NOTES`, `TODO`, `PLAN`, `PROMPT` o `BRIEF`, sin extensión. Editar uno que ya existe no pregunta. De un comando mira solo dónde escribe lo que él mismo dice (`echo … > nota.md`, `cat > nota.md`, `tee`, `Set-Content`).

**No pregunta** por el código, ni por archivos dentro de una carpeta de proyecto (una con `.git`, `package.json`, `Cargo.toml` y similares), una bóveda de notas (`.obsidian`, `.logseq`), una carpeta temporal o de configuración, `node_modules`, las notas que las sesiones se dejan entre ellas (`side-session-notes`), ni por el cuerpo de un pull request (`*.pr.md`), un `README`, una `LICENSE`, un `AGENTS.md` o un `requirements.txt`. Tampoco por los recordatorios, la lista de pasos del turno ni los subagentes.

Pregunta **una vez por sesión y carpeta**, y tres carpetas por sesión como mucho. Lo tiene todo agente con los hooks de Tisty; GitHub Copilot no ve los archivos escritos con `apply_patch`, y solo Claude Code tiene tarjetas de tarea. En Cursor sale de los hooks propios de Cursor, no de los de Claude Code, que Cursor también corre. Claude Desktop no tiene hooks, y un agente en la nube no corre los de tu equipo.

**Ejemplo.** Marisol le pide a Claude Code un resumen de lo que falta «para que lo siga Codex». El agente va a crear `encargo.md` en sus Documentos; el hook lo detiene una vez y le dice que una nota que alguien va a leer después va en Tisty. Entonces lo deja en una tarea, con sus pasos, y le da a Marisol el título:

```json
task_create { "title": "Cerrar la migración de pagos", "for": "agent", "list": "Trabajo",
  "steps": ["Probar los reintentos", "Avisar al proveedor"] }
```

Si Marisol hubiera pedido justo ese archivo, el agente repite la misma llamada y se crea.

### Dónde se escriben

| Agente | Archivo |
| :-- | :-- |
| **Claude Code** | `~/.claude/settings.json` |
| **Codex** | `~/.codex/hooks.json` |
| **Cursor** | `~/.cursor/hooks.json` |
| **Antigravity CLI** | `~/.gemini/config/hooks.json`, bajo el nombre `tisty` |
| **Gemini CLI** | `~/.gemini/settings.json` |
| **GitHub Copilot** (su línea de comandos y las sesiones de Copilot en VS Code) | un archivo propio, `~/.copilot/hooks/tisty.json` |
| **Qwen Code** | `~/.qwen/settings.json` |
| **Factory Droid** | `~/.factory/hooks.json` |
| **Devin Desktop** | su `config.json`: `%APPDATA%\devin\config.json` en Windows, `~/.config/devin/config.json` en macOS y Linux |
| **OpenCode** | un plugin propio, `~/.config/opencode/plugins/tisty.js` |

Tisty escribe solo sus propias entradas y deja el resto del archivo como está, con los mismos dos respaldos que la conexión: `.before-tisty`, la primera versión que vio, y `.before-tisty-last`, la de justo antes. Un archivo que no puede leer, no lo toca. El archivo de OpenCode es solo de Tisty; si ya hay uno con ese nombre que Tisty no escribió, lo deja como está.

No hace falta reiniciar el agente para los hooks: los toma en su próxima sesión.

### Se mantienen al día

Al abrirse con la puerta abierta, Tisty mira los hooks que escribió en tus agentes; en Claude Code y Gemini CLI, solo después del sí de las skills o el de Agentes. Los que siguen tal como los dejó una versión anterior se ponen al día en su lugar, y una tarjeta en la barra lateral lo dice: «Tisty puso al día sus hooks en Claude Code». «Los que cambiaste a mano siguen igual.» En Codex suma «Apruébalo en Codex con /hooks.», porque Codex vuelve a preguntar después de cada cambio.

Si los cambiaste, la fila dice «Le faltan los hooks más nuevos de Tisty, que le ayudan a mantener su avance al día. Actualízalos para tenerlos.», en ámbar, y **Actualizar** los escribe todos otra vez como los de Tisty: un tiempo o un filtro que les cambiaste vuelve al de Tisty.

### Cuando apuntan a otro Tisty

Los hooks guardan la ruta del Tisty que los puso. Si mueves Tisty o cambias de instalador, siguen llamando al de antes. La fila lo dice:

| La fila dice | Qué pasa |
| :-- | :-- |
| **Usan un Tisty que ya no existe** | «Sus hooks apuntan a `C:\…\tisty.exe`, que ya no existe». **Corregir** los apunta aquí |
| **Usan otro Tisty** | Ese otro sigue en este equipo. **Corregir** los apunta aquí, si quieres |
| **Escritos a tu manera** | «Corre Tisty con hooks escritos a tu manera. Tisty los deja como están y no agrega otros al lado.» |
| **No se pudo leer** | Tisty no pudo leer su archivo, así que no lo toca |

**Corregir** te muestra el archivo y espera tu **Sí, corregir**. Cambia solo el programa al que llaman: los matchers, los tiempos y un envoltorio tuyo quedan como estaban.

### Pausarlos o quitarlos

- **Recordarle al empezar y al terminar cada turno**, en **Configuración › Agentes › Puerta**, los pausa en todos los agentes sin tocar ningún archivo. **Hooks**, al abrir la fila de cada agente, dice entonces «En pausa para todos los agentes en Puerta».
- **Quitarle la voz**, en la misma **Puerta**, cierra la puerta: con ella cerrada, los hooks también callan.
- El interruptor de **Hooks**, al abrir la fila de un agente, saca solo sus hooks; el de **Escucha** saca la conexión y los hooks de Tisty.
- Una fila que no está conectada pero conserva los hooks de Tisty dice «Tisty no está conectado, pero sus hooks siguen en …», con **Quitarlos**.

### Cuando los trae el plugin o la extensión

El plugin de Tisty para Claude Code y la extensión de Tisty para Gemini CLI traen sus propios hooks, en sus propios archivos. Cuando Tisty sabe que los traen, no escribe ninguno, para que no corran dos veces, y **Hooks**, al abrir la fila, dice «Los trae el plugin de Tisty, así que Tisty no escribe los suyos.». En Gemini CLI, la extensión cuenta mientras esté instalada, activa para tu carpeta de usuario en `extension-enablement.json` y con sus hooks sin apagar en los ajustes de Gemini.

Si ya tenías los de Tisty antes de instalar el plugin o la extensión, la fila te avisa: «El plugin de Tisty también los trae, así que corren dos veces. Quita estos para dejar los del plugin.», con **Quitarlos**.

El plugin de Claude Code también conecta Claude Code con Tisty. Mientras está encendido, Tisty no escribe su propia entrada en `~/.claude.json`: la fila lo muestra conectado, y **Escucha**, al abrirla, dice «La trae el plugin de Tisty, así que Tisty no escribe la suya.». Si están las dos, de antes, la fila avisa que Claude Code tiene dos servidores de Tisty, nombra el archivo y ofrece **Quitar la entrada de Tisty**, que la saca y deja al lado una copia que termina en `.before-tisty-last`. Dentro de una distro de WSL, Tisty no marca a Claude Code como conectado por el plugin: **Conectar** avisa que el plugin ya lo conecta y no escribe nada.

Los registros del plugin y de la extensión son archivos de tu agente, así que Tisty los lee solo con un sí tuyo: el de las [skills de Tisty](#las-skills-de-tisty), el de la carpeta [[Agentes|Carpeta-AGENTS]] o tu primer clic para conectar, completar o corregir ese agente, cuya pregunta los nombra. Desde ahí los lee cada vez que mira ese agente. Apagar su **Escucha**, o **Dejar de leer el plugin** al abrir su fila, retira ese último sí.

## Tus propios hooks

Además de los de Tisty, puedes escribir los tuyos: un script que tu agente corre en un momento que eliges, por ejemplo uno que detiene un `rm -rf` antes de que corra.

### Crear uno

1. En la barra lateral, **Agentes › Global › Hooks**, presiona **+**.
2. **Nuevo hook** pide el nombre, el tipo de script (`.ps1`, `.sh`, `.py` o `.js`), **Cuándo** (al empezar una sesión, al enviar un mensaje, antes o después de una herramienta, al terminar un turno), las herramientas (terminal, escribir archivos, MCP o cualquiera), los segundos como máximo y los agentes. **Solo este equipo** viene marcado: así nace en la carpeta de tu equipo; sin marcar, en Global, para todos.
3. **Crear** abre su página. El script va en el bloque de código, y el disparador en sus líneas `hook-`: `hook-event`, `hook-tools`, `hook-timeout` y `hook-agents`. Si una de esas líneas falta, se repite o no se entiende, el hook no se registra.

### Registrar

**Registrar**, bajo el hook, te muestra el script entero y los archivos que va a tocar: «Registrar guard.ps1 en este equipo». Con **Sí, registrar**, Tisty guarda el script en este equipo, en la carpeta de datos de Tisty, y pone en cada agente elegido una sola línea que lo llama: `tisty run-hook --name guard.ps1 --agent codex`.

- **Es un sí por hook y por equipo.** **Aplicar aquí** nunca registra un hook, y en otro equipo se pregunta de nuevo.
- **Si su texto cambia**, deja de correr hasta que lo registres otra vez, en cada equipo: la fila dice «Cambió desde que lo registraste: no corre hasta que lo registres de nuevo».
- **Si lo eliminas o lo archivas**, Tisty lo saca de cada agente.
- **Codex** lo corre solo después de que lo apruebes en él: «Apruébalo en Codex con /hooks».

| Agente | Dónde | Lo que no tiene |
| :-- | :-- | :-- |
| **Claude Code** | `~/.claude/settings.json` | |
| **Codex** | `~/.codex/hooks.json` | |
| **Cursor** | `~/.cursor/hooks.json` | |
| **GitHub Copilot** | `~/.copilot/hooks/tisty.json` | Herramientas MCP |
| **Antigravity CLI** | `~/.gemini/config/hooks.json`, bajo `tisty-` y el nombre | Al enviar un mensaje |
| **Gemini CLI** | `~/.gemini/settings.json` | |
| **Qwen Code** | `~/.qwen/settings.json` | |
| **Factory Droid** | `~/.factory/hooks.json` | |
| **Devin Desktop** | su `config.json` | |

OpenCode corre solo los hooks de Tisty: los tuyos no se ofrecen ahí. En Factory Droid, un hook tuyo queda sin registrar por las mismas razones que los de Tisty, que cuenta [Casos que conviene conocer](#casos-que-conviene-conocer), y **Verificar** dice qué mover.

### Lo que recibe y lo que devuelve

El script recibe por su entrada lo mismo que manda el agente, más `TISTY_HOOK_EVENT` y `TISTY_HOOK_AGENT`.

- **Termina con 0:** deja pasar.
- **Termina con 2 antes de una herramienta:** la detiene, y el agente lee lo que escribió en stderr. Tisty lo traduce a lo que entiende cada agente.
- **Termina con 2 al terminar un turno:** le devuelve el turno al agente una vez, con lo que escribió en stderr para que siga, por ejemplo «Tu respuesta salió en inglés: escríbela en español». Al terminar el turno que sigue, el hook corre igual pero ya no lo devuelve, así que nunca queda dando vueltas. Si el agente no dice si ya siguió por un hook ni nombra su sesión, Tisty deja terminar el turno.
- **Se le vence el tiempo:** Tisty lo detiene, deja pasar y avisa: siempre con una línea en stderr, y, una vez por sesión para cada hook, con un aviso corto donde el agente puede leerlo. Antes de una herramienta lo lee Claude Code; después de una herramienta, Claude Code y Devin; al empezar una sesión, todos.
- **Cualquier otra cosa**, un error o un intérprete que falta: deja pasar.

Cuando un hook tuyo no corre como está escrito, porque no está registrado, cambió, le falta el intérprete, no arrancó o se le venció el tiempo, Tisty además lo anota en el registro de este equipo, una vez por sesión y motivo: el nombre del hook, el agente, la distro si la hay y el motivo, nunca el script ni lo que escribió. También anota cuando no logra sacar de sus agentes un hook que eliminaste.

En Windows, `.ps1` corre con Windows PowerShell, `.sh` con el bash de Git (nunca con el de WSL), `.py` con `py -3` y `.js` con Node. Con la puerta de los agentes cerrada, no corre ninguno.

### En una distro de WSL

Bajo el hook, cada distro de WSL de este equipo tiene su propia fila, «Ubuntu · WSL», con su **Registrar** y su **Verificar**. Es otro sí, aparte del de este equipo, y la fila aparece mientras el hook se puede registrar aquí. Con **Sí, registrar**, Tisty guarda el script para esa distro, en LF y sin BOM, y escribe en los agentes de la distro la misma línea, con la distro al final: `tisty.exe run-hook --name guard.sh --agent claude-code --wsl <id>`.

- **Corre dentro de la distro**, con su Linux: `.sh` con `bash`, `.py` con `python3`, `.js` con `node` y `.ps1` con `pwsh`, en la carpeta en que trabaja el agente, así que ve las rutas `/home/...` y el git de la distro. Mientras corre, una copia queda en `~/.cache/tisty/hooks`, y se borra al terminar.
- **El intérprete se busca en el PATH básico de la distro**, sin tu perfil ni las variables del agente: un `node` instalado con nvm no aparece. Si falta, deja pasar y lo dice.
- **Pide los programas de Windows encendidos en la distro** (`[interop] enabled`), como los hooks de Tisty, que también llaman a `tisty.exe` por `/mnt/c`. Mirar la fila no pone en marcha la distro; **Registrar** y **Verificar** sí.
- **Si cambias su texto**, deja de correr en la distro hasta que lo registres de nuevo ahí. **Si lo eliminas o lo archivas**, Tisty lo saca de los agentes de la distro.

### Verificar

**Verificar** dice, agente por agente, lo que hay hoy en su archivo: «Registrado, corre este Tisty», «No está en su archivo», «Corre otro Tisty», «Escrito a tu manera: queda como está» o «No tiene ese momento». **Probarlo una vez** corre el script de verdad, en este equipo o, desde la fila de una distro, dentro de ella, con una muestra de lo que mandaría el agente, y te dice cómo terminó: «Terminó con 2: detiene la llamada» antes de una herramienta, o «Terminó con 2: devuelve el turno una vez» al terminar un turno, con lo que escribió. Antes de registrarlo te muestra el script y pide **Correrlo**. Un agente puede ver otro PATH que Tisty: lo que corre en la prueba puede no correr allá.

Ningún agente crea, cambia ni propone un hook: por el MCP se rechaza siempre.

## Las skills de Tisty

Una skill es una carpeta con un `SKILL.md`: tu agente lee su descripción siempre, y el resto solo cuando lo que le pides calza con ella. Tisty trae ocho, dentro de la app:

| Skill | Qué le enseña a tu agente | Pídele a tu agente |
| :-- | :-- | :-- |
| `tisty-idea` | Guardar una idea cuando lo pides, como un nombre corto en Ideas que la trae de vuelta; el detalle espera a su definición | «Guarda esta idea» |
| `tisty-define` | Entrevistarte sobre lo que quieres definir, una pregunta a la vez con su recomendación, primero las ramas importantes; al cerrar deja un documento de definición legible y el plan armado con lo que decidiste | «Entrevístame sobre esto» |
| `tisty-task` | Convertir un proyecto definido en su documento de diseño y una tarea con sus partes, cada uno nombrando al otro; sobre una definición que ya tiene plan, sigue desde ese plan | «Construyámoslo» |
| `tisty-bug` | Registrar un bug cuando lo pides como una tarea bien formada, con qué falla y cómo verlo; cuando bloquea una tarea, el estado de esa tarea lo dice. Nunca lo arregla | «Registra este bug» |
| `tisty-report` | Dejar lo auditado o investigado como un documento que cualquiera puede leer, con cada hallazgo y su evidencia | «Escribe el informe de la auditoría» |
| `tisty-daily` | Lo que hiciste hoy, en pocas líneas por lista, o como pidas, desde Tisty y las sesiones de hoy de tu agente. Solo lee, salvo que pidas el diario | «¿Qué hice hoy?» |
| `tisty-handoff` | Dejar el trabajo listo para la próxima sesión, en una tarea y nunca en un archivo suelto | «Deja esto listo para el próximo agente» |
| `tisty-consolidate` | Ordenar un documento: primero un diagnóstico, y nada se borra. Solo cuando la nombras | «/tisty-consolidate Presupuesto 2027» |

Cada una lee la conversación entera antes de escribir y guarda lo que importa con tus palabras: qué se decidió y por qué, qué se descartó, qué sigue abierto, el error exacto o la evidencia tal como apareció. Lo que nadie dijo, lo pregunta en vez de inventarlo, y lo que dejó en Tisty te lo nombra con un enlace que lo abre. Un agente que no lee skills recibe el mismo texto de Tisty cuando lo pide.

Las frases no tienen que ser exactas. Le hablas a tu agente con tus palabras, salvo con `tisty-consolidate`, que llamas por su nombre: en Claude Code solo corre cuando se la nombra, como `/tisty-consolidate`. `tisty-idea` actúa solo cuando le pides guardar una idea, nunca por su cuenta, y `tisty-bug` solo cuando le pides registrar un bug: si tu agente se topa con uno, te lo propone en una línea y espera. `tisty-report` deja el informe de algo ya investigado, nunca un informe de estado. `tisty-define` pregunta antes de crear una carpeta para la definición, y `tisty-daily` lee de sus sesiones de hoy solo tus mensajes y sus respuestas finales, filtrados y con un tope. La cadena es idea → definición → tarea: una etiqueta por proyecto, compartida por la idea, la definición, su plan, el documento y las tareas, y cuando se archiva una tarea desde una idea, la idea sale de la hoja Ideas.

«¿En qué estábamos?» no tiene una skill propia: el hook que corre al empezar una sesión ya le entrega al agente sus tareas abiertas, y las instrucciones propias de Tisty le dicen que empiece con `workspace_catch_up`. **Cada agente retoma lo suyo**: va a lo último que dejó él, no otro; para seguir lo que dejó otro, nombra la tarea por su título.

`tisty`, `tisty-catch-up` y `tisty-plan`, que pasó a ser `tisty-define`, se retiraron: Tisty quita por su cuenta las copias que dejó en las carpetas de tus agentes, salvo que las hayas cambiado.

**No son los pedidos listos.** Tisty también le entrega a tu agente [ocho pedidos](Agentes-y-MCP#pedidos-listos-y-menciones-con-) que se usan como comandos, como `/mcp__tisty__pick_up`. Un pedido lo escribes tú; una skill la elige tu agente cuando le hablas con tus palabras. Hacen el mismo trabajo, salvo `tisty-consolidate`: el pedido `tidy` (y su nombre antiguo `consolidate`) ordena lo que Tisty guarda, y la skill ordena un solo documento que nombras.

**No son documentos tuyos.** Viven dentro de la app, no en tu almacén: no viajan a tus otros equipos, no salen en una búsqueda, en [[Brainsty|Red-de-Brainsty]], en el historial ni en una exportación, y ningún agente puede nombrarlas ni cambiarlas por el MCP.

### Dónde van

| Agente | Carpeta |
| :-- | :-- |
| **Claude Code** | `~/.claude/skills/tisty-idea/`, `~/.claude/skills/tisty-define/`, `~/.claude/skills/tisty-task/`, `~/.claude/skills/tisty-bug/`, `~/.claude/skills/tisty-report/`, `~/.claude/skills/tisty-daily/`, `~/.claude/skills/tisty-handoff/`, `~/.claude/skills/tisty-consolidate/` |
| **Codex**, **GitHub Copilot**, **Gemini CLI**, **DeepSeek Harness** y **Cursor** | `~/.agents/skills/…`, una sola copia que leen todos |
| **OpenCode**, **Kilo Code**, **Factory Droid**, **Amp**, **Qwen Code**, **Roo Code**, **Windsurf** y **Devin Desktop** | la misma `~/.agents/skills/…`, que también leen |
| **Kiro** | `~/.kiro/skills/…` |
| **Cline** | `~/.cline/skills/…` |
| **Antigravity** | `~/.gemini/config/skills/…`, o `~/.gemini/antigravity/skills/…` cuando solo está esa carpeta de Antigravity |

`~` es tu carpeta de usuario: `C:\Users\tú` en Windows y `/Users/tú` en macOS. La ficha muestra solo las carpetas de los agentes que tienes en este equipo, y la fila de la carpeta compartida nombra a cada agente que la lee, como «Codex · Copilot · OpenCode»: encenderlas o apagarlas ahí vale para todos.

Esto vale solo para las ocho skills de Tisty. Tus propias skills de la carpeta [[Agentes|Carpeta-AGENTS]] se escriben para Claude Code, Codex, GitHub Copilot, Gemini CLI, Cursor y DeepSeek Harness, como cuenta esa página.

**Dentro de WSL.** Cada distro que aparece en **Conectados** tiene su propia fila **Skills de Tisty**, con su propio sí. Tisty escribe solo en la carpeta del usuario por defecto de esa distro, en LF, y nunca pone en marcha por su cuenta una distro detenida.

### Encenderlas

Llegan con el sí que conecta un agente, o con el de la bienvenida. También puedes encenderlas desde su ficha: **Cambiar**, en **Skills**, al abrir la fila de un agente, la abre.

La ficha dice qué son, **Dónde van en este equipo**, con una fila por carpeta, y, plegado, **Cómo se usan**. Su sí dice qué escribe y qué lee Tisty: una carpeta por skill, los archivos que ya hay en esas carpetas para no escribir nunca sobre uno tuyo, y en Claude Code el registro de su plugin, para saber si el plugin trae sus hooks. **Encender en este equipo** las escribe; tu agente las ve desde su próxima sesión. Al pie, «De Tisty 1.50.0» dice de qué versión son las que tienes.

**No necesitan la carpeta Agentes.** Si nunca abriste [[Agentes|Carpeta-AGENTS]], o la tienes sin sincronizar, las skills llegan igual a todos los agentes de este equipo: su sí es otro y más chico.

### Lo que dice cada carpeta

| La ficha dice | Qué pasa |
| :-- | :-- |
| **Al día** | La copia de esa carpeta es la de esta versión de Tisty |
| **Por escribir** | Encendidas, se escribe en la próxima vuelta, como al abrir una versión nueva |
| **Una skill que no es de Tisty: se deja como está** | En esa carpeta ya hay una skill con el mismo nombre, o un archivo que Tisty no escribió. Esa skill entera queda fuera |
| **Cambiada fuera de Tisty: se deja como está** | Editaste o borraste un archivo de la copia de Tisty. Se queda como la dejaste, y ya no se actualiza |
| **La carpeta es un enlace: se deja como está** | La carpeta, alguna de las que la contienen o un archivo suyo es un enlace simbólico o un junction. Tisty no escribe a través de él |
| **No se puede leer: se deja como está** | Tisty no pudo leer o escribir un archivo de esa carpeta |

Al abrir la fila de cada agente, **Skills** lo resume: **Encendidas para todos los agentes** o **Apagadas para todos los agentes**, qué otros agentes leen esa carpeta y, cuando no está todo bien, **Por poner al día**, **No todas al día** o **Aquí no**, con una línea que dice por qué.

Si tienes en la carpeta **Agentes** una skill tuya con el mismo nombre, como tu propia `tisty-handoff`, la tuya gana, en todos los agentes, si este equipo ya dio su sí en Agentes: «Ya tienes en Agentes una skill llamada tisty-handoff, así que la de Tisty no se agrega.».

### Se actualizan solas

Cuando actualizas Tisty, la próxima vez que lo abres escribe la versión nueva de cada skill en las carpetas que están **Al día**. Una copia que cambiaste, o una carpeta que no es de Tisty, no se toca.

### Apagarlas

**Apagar en este equipo**, en su ficha, te dice antes qué hace: «Apagarlas saca de las carpetas de tus agentes las copias intactas de Tisty, con respaldo, y las skills siguen en Tisty, listas para encenderlas otra vez. Una copia que cambiaste se queda en esta ficha.».

- **Apagar no es borrar.** Las skills siguen dentro de Tisty, y **Encender en este equipo** las vuelve a poner.
- **Nada las elimina.** No hay **Eliminar** ni en la ficha ni en la carpeta Agentes, y ningún agente puede quitarlas por el MCP.

### En la carpeta Agentes

Si usas la carpeta [[Agentes|Carpeta-AGENTS]], **Agentes › Global** muestra una fila fija bajo **De Tisty**, **Skills y hooks**, con un punto: verde cuando alguna está encendida, gris hueco cuando están apagadas, y ámbar solo cuando un agente te pide algo, como aprobar sus hooks en Codex. Unos hooks puestos en algunos agentes y no en otros no son un aviso. Un clic abre **Tisty en tus agentes**, un resumen de las dos partes, como «Hooks: en 4 de 6 agentes», con lo que te pide cada agente y **Ver en Agentes**, que te lleva a **Conectados**.

- **No tiene menú.** No es un documento.
- **Traer no las trae.** Si encendiste las skills antes de abrir Agentes, sus copias aparecen como **propio de Tisty**, y nunca entran como documentos tuyos.
- **La pausa de Agentes no las alcanza.** Pausar un agente, o dejar de sincronizar toda la carpeta, vale para tus documentos. Las skills de Tisty siguen su propio sí.

### Con el plugin de Tisty

- **Claude Code.** Desde su 1.7.0, el plugin de Tisty no trae skills: Tisty las escribe en `~/.claude/skills` esté o no el plugin, así que cada una está una sola vez y siempre es la que sirve tu Tisty.
- **Un plugin anterior.** Un plugin de Tisty anterior a la 1.7.0, en Claude Code o Cursor, todavía trae skills propias, y tu agente también las muestra, como una segunda `tisty-handoff`. La ficha lo dice: «Un plugin de Tisty anterior a la 1.7.0, en Claude Code o Cursor, trae skills propias: actualízalo para que cada una salga una sola vez.». Al actualizar el plugin, se van.

## Al conectar un agente

**Conectar con Tisty**, en la fila de un agente, pregunta una vez y nombra las tres partes:

> **Conectar Claude Code con Tisty**
>
> Tisty le da a Claude Code su escucha: puede leer y escribir en tu Tisty.
> Pone las skills de Tisty, que lo potencian para crear tareas, documentos, diarios e ideas en Tisty.
> Y sus hooks, que ayudan a mantener el avance al día: al empezar, el agente recibe lo que dejó abierto y, al terminar, se le recuerda anotar lo hecho. Uno de ellos puede frenar una llamada para preguntarle si unas notas van en Tisty.
>
> Escribe en: `~/.claude.json` · `~/.claude/settings.json` · `~/.claude/skills`
>
> **Conectar** · **Ahora no** · **Elegir por partes**

- **Elegir por partes** muestra los hooks y las skills como casillas, con lo que hace cada uno, para quien quiera solo la escucha.
- **Conectar los 3 detectados** hace lo mismo con todos a la vez. También con los de WSL.
- **Si los hooks no se pueden agregar**, porque su archivo no se pudo leer o el plugin o la extensión ya los traen, el agente queda conectado igual y Tisty te lo dice, sin hooks dos veces. **Si las skills no se pueden encender**, lo mismo.
- A un agente sin hooks, como DeepSeek Harness o Kiro, se le ofrecen solo las skills.

Sal del agente del todo y ábrelo otra vez para que vea Tisty.

Si ya tienes agentes conectados y a alguno le faltan los hooks o las skills, **Configuración › Agentes** también los ofrece sobre las pestañas, en **Hooks y skills para tus agentes**, con el mismo sí y los archivos escritos antes. **Ahora no**, o desmarcar una parte, hace que no se vuelva a ofrecer.

## Un caso de punta a punta

Yisset usa Codex, que conectó a Tisty hace meses, sin hooks. Hoy instala Claude Code en el mismo equipo.

1. **Conecta Claude Code.** En **Configuración › Agentes › Conectados**, presiona **Conectar con Tisty** en su fila, lee las tres partes y los archivos, y presiona **Conectar**. La fila dice «Escucha · Hooks · Skills» y, al abrirla, **Hooks** dice «Aún sin sesiones». Sale de Claude Code y lo abre otra vez.
2. **Le da un encargo.** Yisset le pide planear la exportación del informe mensual. El agente la anota como una tarea con cuatro pasos, y esa tarde lee el formato, marca el primer paso y deja el estado.
3. **«¿En qué estábamos?».** Al día siguiente, al abrir la sesión, el hook le entrega a Claude Code las tareas abiertas que escribió en este equipo, y **Hooks**, en su fila, ya dice «Último uso: 09:12». Las instrucciones propias de Tisty le dicen al agente que empiece con `workspace_catch_up` y abra la tarea en que estaba; el estado va primero, con lo decidido el día anterior.
4. **Trabaja y marca.** Con la exportación lista, marca los dos pasos y el estado en un solo `task_edit_steps`. Si se le hubiera olvidado, el hook le habría devuelto el turno una vez, porque editó archivos sin escribir nada en Tisty.
5. **«Deja esto listo para el próximo agente».** La skill `tisty-handoff` le pide dejarlo en la tarea, no en la conversación: el estado al día y una nota con lo que descartó, el paso siguiente y la rama.
6. **Codex sigue.** La fila de Codex dice «Escucha · Skills»: Yisset nunca le puso hooks, y los deja así; Codex lee igual las skills de Tisty, porque quedaron en la carpeta compartida `~/.agents/skills`. Nombra la tarea por su título, y Codex lee el estado y la nota de Claude Code antes de seguir.
7. **Semanas después, el plugin.** Yisset instala el plugin de Tisty en Claude Code. Su fila avisa «El plugin de Tisty también los trae, así que corren dos veces. Quita estos para dejar los del plugin.»; presiona **Quitarlos**. Las skills siguen donde las escribió Tisty, en `~/.claude/skills`: el plugin no trae ninguna.

Lo que ve en Tisty por el camino, la fila de la tarea, su estado y **Por confirmar**, está en [[Cómo trabaja un agente|Cómo-trabaja-un-agente]].

## Casos que conviene conocer

- **En otro equipo.** Los hooks y las skills se deciden en cada equipo: un sí en la casa no vale en el trabajo.
- **Antes de cualquier sí**, el de las skills o el de Agentes, Tisty no abre nada dentro de las carpetas de tus agentes fuera de los archivos donde se conecta y escribe sus hooks: del resto solo mira cuáles existen. Los registros del plugin o de la extensión los lee solo desde tu primer clic para conectar, completar o corregir ese agente.
- **Con la puerta cerrada.** Las skills siguen en las carpetas de tus agentes, pero toda llamada a Tisty se rechaza y los hooks callan.
- **Sin carpeta de inicio.** Cuando el agente corre Tisty sin una carpeta de inicio que pueda encontrar, el hook no corre y lo dice en stderr: «Tisty: the hook could not find this account's home folder, so it did not run.»
- **Codex** corre los hooks solo después de que los apruebes en él: «Apruébalo en Codex con /hooks.». Cada vez que Tisty los cambia, Codex vuelve a preguntar.
- **Claude Desktop** no tiene hooks ni skills, y le llega solo la pregunta en las respuestas de Tisty. **DeepSeek Harness**, **Kilo Code**, **Amp**, **Roo Code**, **Windsurf**, **Kiro** y **Cline** no tienen hooks, pero reciben las skills. **Devin Desktop** tiene los hooks y lee las skills de `~/.agents/skills`.
- **Factory Droid.** Tisty no agrega hooks mientras dejarían sin efecto hooks tuyos, y la fila dice qué caso es: hooks tuyos de uno de esos momentos en `~/.factory/settings.json`, que mueves a `~/.factory/hooks.json`; Droid que todavía lee el antiguo `~/.factory/hooks/hooks.json`; o un momento que quedó como lista vacía en `~/.factory/hooks.json`.
- **Devin Desktop** guarda sus hooks en su `config.json`. Cuando corre los hooks de la configuración de Claude Code, Tisty los responde como de Devin, y devuelve un turno una sola vez.
- **OpenCode** corre los hooks de Tisty con su plugin, `~/.config/opencode/plugins/tisty.js`.
- **Gemini CLI** corre los hooks solo en las carpetas en que confiaste. Su extensión de Tisty también los trae, y Tisty la reconoce como al plugin de Claude Code: mientras la extensión está encendida, Tisty no escribe sus propios hooks y la fila dice que los trae la extensión, así que no hay nada que agregar a mano. Si la apagas para tu carpeta de usuario, deja de contar y Tisty escribe sus hooks.
- **Cursor** también corre los hooks de Claude Code. Aunque salten los dos, Tisty devuelve el turno una sola vez.
- **GitHub Copilot** puede gastar una petición premium en el turno devuelto.
- **Una build de desarrollo** de Tisty no trae skills: la ficha lo dice, y **Encender en este equipo** queda apagado.
- **Si Tisty perdió su registro**, por ejemplo al reinstalar el sistema, al encender las skills reconoce como suyas las copias que son idénticas, byte a byte, a las de esta versión. Cualquier otra sigue siendo tuya.

## Lo que leen y lo que viaja

- **Los hooks** escriben solo sus entradas en el archivo nombrado. Al abrir Tisty y al abrir Configuración, con la puerta abierta, Tisty lee esos archivos y el de la conexión, para ver si apuntan a este Tisty y están al día; escribe solo sus propias entradas intactas, y te lo dice. En Claude Code y Gemini CLI lee además los registros del plugin o de la extensión, con el sí de las skills o el de Agentes, o después de tu primer clic en ese agente. Las marcas de cada sesión, y la hora del último inicio de sesión, quedan en la caché de este equipo y no se sincronizan. Lo que le entregan al agente al empezar, los títulos de algunas tareas, viaja a donde viaje ese agente.
- **Las skills** escriben solo una carpeta por skill. Leen los archivos de esas carpetas, para no escribir sobre uno tuyo, y en Claude Code el registro de su plugin, para saber si trae sus hooks. Nada más de tus agentes se abre.
- **El sí de las skills** se guarda en `data/agents/` dentro de la carpeta de Tisty, en este equipo. No viaja con la sincronización, los respaldos ni los paquetes. Los hooks no guardan un sí aparte: Tisty sabe si están leyendo su archivo.

Todo, archivo por archivo, está en [[Privacidad]].

## Para seguir

- [[Agentes y MCP|Agentes-y-MCP]]: conectar un agente, la puerta, los pedidos listos y lo que cuesta.
- [[Cómo trabaja un agente|Cómo-trabaja-un-agente]]: una sesión entera, llamada por llamada.
- [[Qué puede hacer un agente|Qué-puede-hacer-un-agente]]: su palabra sobre tus tareas y **Por confirmar**.
- [[Agentes: reglas, skills y memoria|Carpeta-AGENTS]]: tus propias reglas y skills, escritas una vez para todos tus agentes.
- [[Herramientas MCP|Herramientas-MCP]]: cada herramienta que usan las skills.

# Paso a paso con tu agente de IA

Esta hoja es una página de la guía. Cuenta cómo trabajar con un agente de IA en Tisty:

- cómo conectarlo;
- cómo darle o quitarle la voz;
- cómo hacer que no se le olvide anotar;
- cómo pasar el trabajo entre agentes y equipos;
- qué le enseñan las skills de Tisty;
- qué puede hacer y qué no;
- cómo pedirle las cosas.

## Conectarlo

**Configuración › Agentes › Conectados** encuentra los agentes que tienes instalados, como Claude Code, Codex, GitHub Copilot, Cursor o Gemini CLI, y dice cómo está cada uno:

- **Conectado**: ya abre este Tisty.
- **Sin conectar**: **Conectar** escribe Tisty en la configuración de ese agente, y solo toca su propia línea.
- **Apunta a otro Tisty**: una copia que ya no está. **Corregir** te muestra qué va a escribir y, con tu sí, lo apunta aquí. La ventana también te avisa.
- **Usa tu otra instalación de Tisty**: otra copia que sigue en este equipo, como la de la Store y la de winget a la vez. Las dos funcionan, así que nada cambia solo; **Corregir** la trae a esta si quieres.
- **Escrito a tu manera**: tiene una entrada de Tisty que Tisty no puede comprobar, y la deja como la escribiste.
- **No se pudo leer**: Tisty no pudo leer su archivo, así que no lo toca.
- **Puede que esté**: solo quedó su carpeta, así que quizás ya no está instalado.
- **A mano**: guarda su configuración en un formato que Tisty no escribe, y la fila muestra qué pegar.

**Conectar los 3 detectados**, con los que haya, conecta de una vez todos los que esperan. Si el tuyo no aparece, el buscador bajo la lista lo encuentra entre los que Tisty conoce.

Al conectar un agente, Tisty le pone también sus hooks y las skills de Tisty, si ese agente los usa, como Claude Code, Codex, Cursor, Qwen Code u OpenCode. Quedan encendidos, y esta página los cuenta más abajo.

- Antes de escribir nada, Tisty te muestra los archivos, con una casilla para dejar fuera cada uno.
- Lo que desmarcas queda apagado, con su interruptor bajo la fila del agente.
- Codex corre los hooks solo después de que los apruebes en él con `/hooks`. Su fila te lo recuerda.
- En Factory Droid, Tisty no agrega hooks si con eso dejaría sin efecto hooks tuyos. La fila te dice qué mover.

Después, cierra el agente del todo y ábrelo de nuevo: lee su configuración al abrirse. Si prefieres hacerlo a mano, con un plugin o dentro de WSL, cada forma está en [agentes y MCP](https://www.tisty.app/es/ayuda/agentes-y-mcp/).

## Darle o quitarle la voz

Tisty le deja una puerta a tu agente, y la manejas tú. Viene abierta al instalar, y en **Configuración › Agentes › Puerta** la cierras con **Quitarle la voz**: mientras está cerrada, todo lo que intente un agente se rechaza y no lee ni escribe nada. **Dejar que un agente anote** la abre otra vez. Si uno intenta entrar con la puerta cerrada, la ventana te avisa («Claude Code intentó entrar») y **Dejarlo entrar** la abre ahí mismo.

Nada escucha hasta que conectas uno: el agente arranca Tisty cuando lo necesita, en este equipo, sin puerto ni cuenta.

> [!WARNING]
> Lo que un agente lee se lo lleva al servicio con el que trabaja, y eso vale también para lo que le llega al empezar cada sesión con los hooks, más abajo. Más en [privacidad](https://www.tisty.app/es/ayuda/privacidad/).

## Que no se le olvide anotar

Un agente concentrado en el código se olvida de Tisty. Hay dos ayudas, y las dos se apagan en **Configuración › Agentes › Puerta**.

**Pedirle que deje su tarea al día.** Llega a todos los agentes, aunque solo cuando llaman a Tisty.

- Si el agente sigue trabajando y la tarea que abrió lleva diez minutos sin una palabra suya, o mientras escribe otras tres cosas, la siguiente respuesta de Tisty le pide una vez que marque lo que hizo.
- Si terminó, le pide que lo diga, con la prueba.

**Los hooks.** Hacen que Tisty le hable a tu agente en ciertos momentos, aunque el agente nunca lo llame. Los corren Claude Code, Codex, Cursor, Antigravity CLI, Gemini CLI, GitHub Copilot, Qwen Code, Factory Droid, Devin Desktop y OpenCode. Desde su próxima sesión, y mientras la puerta esté abierta:

- Al empezar cada sesión, el agente recibe:
  - las últimas tareas abiertas en que escribió cualquiera de tus agentes, en este equipo o en otro que ya sincronizó, con quién escribió cada una y dónde;
  - cómo está git en la carpeta de la sesión;
  - lo que se movió y lo que apremia.
- Si un turno editó archivos sin anotar nada en Tisty, le devuelven el turno una vez para que marque lo que terminó.
- Si un turno dejó marcados todos los pasos de su tarea sin decir que la terminó, también se lo devuelven una vez. Nunca pasa con una tarea tuya.
- Después de un `git push`, un `gh pr create` o un `gh pr merge`, le preguntan si terminó un paso o la tarea. En Claude Code, Devin Desktop y OpenCode, al momento; en los demás, al terminar el turno.

Para ponerlos, quitarlos o pausarlos:

- Llegan con el agente al conectarlo.
- En un agente que conectaste antes, abre su fila: el interruptor de **Hooks** te dice qué archivo va a escribir y los pone ahí. Ese mismo interruptor los saca.
- **Recordarle al empezar y al terminar cada turno** los pausa sin quitarlos.
- OpenCode los recibe como un plugin propio, `~/.config/opencode/plugins/tisty.js`.
- Los que dejó una versión anterior de Tisty, si no los cambiaste, se ponen al día al abrir Tisty.

**Relevo entre tus equipos.** Sirve para cuando empiezas un proyecto en un equipo y sigues en otro: el agente del segundo equipo sabe cómo quedó git en el primero.

- Viene apagado. Lo enciendes en **Configuración › Agentes › Puerta**, en cada equipo donde lo quieras usar.
- Encendido, mientras trabaja un agente, Tisty anota en este equipo:
  - en qué rama quedó y su último commit;
  - cuántos archivos quedaron sin commitear y cuántos commits faltan por subir;
  - en qué tarea trabajaba y si su último turno terminó o quedó cortado.

  Lo guarda 14 días.
- Nada sale de este equipo sin tu permiso. Cada proyecto nuevo aparece en esa misma fila con dos botones: **Enviar a mis otros equipos** o **No enviar**. También puedes dejar fuera de una vez todos los proyectos de un dueño, por ejemplo `github.com/acme`.
- Lo que apruebas viaja con tu sincronización. Cuando un agente abre ese proyecto en otro de tus equipos, con el relevo encendido allí también, ve cómo quedó en este y si ya tiene el último commit. Si todo está al día, no le dice nada.
- Nunca viajan rutas de archivos ni nombres de proyectos: solo nombres de rama, cifras, horas, el nombre del agente y el número de la tarea.
- **Ver lo guardado** te muestra todo lo anotado, de aquí y de tus otros equipos.
- Para borrarlo:
  - al apagarlo se borra lo de este equipo, y tus otros equipos dejan de verlo cuando sincronizan;
  - **Borrar en todos mis equipos** lo borra en cada uno la próxima vez que sincronice. Un equipo apagado lo borra cuando vuelve a usarse.
- Tu nube puede guardar versiones anteriores de los archivos aunque se borren. Eso depende de ella, no de Tisty. Más en [privacidad](https://www.tisty.app/es/ayuda/privacidad/).

## Que sepa cómo trabajar: las skills de Tisty

Tisty trae ocho skills que le enseñan a tu agente a trabajar con él. No hay comandos que aprender: le hablas con tus palabras y tu agente sabe qué hacer. La excepción es `tisty-consolidate`, que llamas por su nombre.

| Skill | Qué hace | Pídele a tu agente |
| --- | --- | --- |
| `tisty-idea` | Guarda una idea cuando se lo pides, con un nombre corto en Ideas que te la recuerda. El detalle espera a que la definas | «Guarda esta idea» |
| `tisty-define` | Te entrevista sobre lo que quieres definir: una pregunta a la vez, con su recomendación, y primero lo importante. Al cerrar deja un documento claro con la definición y el plan que sale de lo que decidiste | «Entrevístame sobre esto» |
| `tisty-task` | Convierte un proyecto ya definido en su documento de diseño y una tarea con sus partes, cada uno enlazado al otro. Si la definición ya tiene plan, sigue desde ese plan | «Construyámoslo» |
| `tisty-bug` | Registra un bug cuando se lo pides, como una tarea con qué falla y cómo verlo. Si bloquea otra tarea, el estado de esa tarea lo dice. Nunca lo arregla | «Registra este bug» |
| `tisty-report` | Deja lo que se auditó o investigó en un documento que cualquiera puede leer, con cada hallazgo y su evidencia | «Escribe el informe de la auditoría» |
| `tisty-daily` | Te cuenta lo que hiciste hoy en pocas líneas por lista, o como le pidas, a partir de Tisty y de las sesiones de hoy de tu agente. Solo lee, salvo que le pidas anotarlo en tu diario | «¿Qué hice hoy?» |
| `tisty-handoff` | Deja el trabajo listo para la próxima sesión, en una tarea y nunca en un archivo suelto | «Deja esto listo para el próximo agente» |
| `tisty-consolidate` | Ordena un documento: primero te da un diagnóstico, y no borra nada. Solo actúa cuando la nombras | «/tisty-consolidate Presupuesto 2027» |

Todas leen la conversación entera antes de escribir, y guardan lo que importa con tus palabras:

- qué se decidió y por qué;
- qué se descartó;
- qué sigue abierto;
- el error exacto o la evidencia, tal como apareció.

Lo que nadie dijo, lo preguntan en vez de inventarlo. `tisty-define` pregunta antes de crear una carpeta para la definición. `tisty-daily` lee de las sesiones de hoy solo tus mensajes y las respuestas finales del agente, filtrados y con un límite.

**Cómo encenderlas.** Llegan con el sí que conecta un agente. Para revisarlas o encenderlas después:

1. En **Configuración › Agentes › Conectados**, abre la fila de un agente.
2. En **Skills**, presiona **Cambiar**. Se abre su ficha, que dice dónde van en este equipo y qué lee Tisty para escribirlas.
3. **Encender en este equipo** es su sí.

Tienen su propio sí y no necesitan la carpeta Agentes. Tisty las escribe en la carpeta de skills de tus agentes:

- `~/.claude/skills`, para Claude Code;
- `~/.agents/skills`, la carpeta del estándar Agent Skills. La comparten Codex, Copilot, Gemini, DeepSeek Harness y Cursor, y también la leen OpenCode, Kilo Code, Factory Droid, Amp, Qwen Code, Roo Code, Windsurf y Devin Desktop;
- la carpeta `skills` de Kiro, Cline y Antigravity.

Algunas cosas que conviene saber:

- **Se actualizan solas** con cada versión de Tisty. Nunca pisan una skill tuya con el mismo nombre ni una copia que cambiaste.
- **Valen solo en este equipo.** En otro equipo lo decides allá. Si pausas Agentes, las skills siguen: tienen su propio interruptor.
- **En WSL**, cada distro aparece en **Configuración › Agentes › Conectados**, por ejemplo «Ubuntu · WSL», con **Reglas y skills de Agentes** y **Skills de Tisty**, cada una con su propio sí. Tisty solo escribe hacia la distro y no trae nada de vuelta. Nunca toca sus hooks ni la memoria de los agentes. Si la distro está detenida, espera a que arranque. Tus propios hooks, más abajo, se registran en ella con su propio sí.
- **Apagar en este equipo** las saca de las carpetas de tus agentes, con un respaldo. No se eliminan: siguen en Tisty, listas para encenderlas otra vez.
- **Con el plugin de Tisty** en Claude Code, los hooks ya vienen en el plugin, y su fila dice **Los trae el plugin de Tisty**. Las skills, en cambio, las escribe Tisty igual.

**Un ejemplo.** Yisset conecta Claude Code y deja marcados sus hooks y las skills.

- Al otro día, al empezar la sesión, el agente recibe sus tareas abiertas. Abre la que estaba haciendo, «Exportar el reporte mensual a CSV», y sigue desde su **Estado**.
- Antes de irse, Yisset le dice «Deja esto listo para el próximo agente». El agente marca los pasos, pone el estado al día y deja una nota con lo que descartó.
- Eso queda en la tarea. Otro día, en Codex, Yisset nombra la tarea por su título, y Codex lee ahí mismo el estado y la nota.
- Si el plan se agota a mitad de un turno, Yisset abre Codex en la misma carpeta. Codex ya recibe esa tarea, qué agente la escribió, cómo está git ahí y si su estado es más viejo que las últimas ediciones.
- Los commits sin subir de otro equipo no se ven, salvo que ese proyecto viaje con el relevo entre tus equipos, más arriba. Entonces Codex sabe cuántos son.

**Cambiar de agente a mitad de una tarea.** Cuando un agente se queda sin plan a medio camino, o te cambias de cuenta o de equipo, abre **Retomar**, el reloj de arena en la fila de vistas de la barra lateral. Su número cuenta lo nuevo y se apaga al abrir la vista.

- Trae todas las tareas abiertas en que un agente escribió último, en cualquiera de tus equipos.
- Cada una dice quién escribió, dónde, cuánto avanzó y cuál es su siguiente paso.
- **Copiar para otro agente** deja en tu portapapeles dónde quedó esa tarea. Puedes pegarla en cualquier agente, aunque no tenga Tisty.
- **Dejar listo para otro equipo** sincroniza al momento, para que tu otro equipo la vea, y te recuerda revisar `git status`. Tisty nunca ejecuta git.
- En un equipo donde aún no hay un agente conectado, **Conectar y continuar** te lleva a **Configuración › Agentes** para conectar uno.

Todo, caso por caso y con las llamadas del agente, está en [hooks y skills](https://www.tisty.app/es/ayuda/hooks-y-skills/).

## Tus propios hooks

Además de los de Tisty, puedes escribir los tuyos: un script que tu agente corre en un momento que eliges.

1. En la barra lateral, **Agentes › Global › Hooks**, presiona **+**. Le das un nombre, el tipo de script (`.ps1`, `.sh`, `.py` o `.js`), el momento (al empezar una sesión, al enviar un mensaje, antes o después de una herramienta, al terminar un turno), las herramientas y los agentes. Nace como **Solo este equipo**.
2. Escribe el script en su página, como cualquier documento.
3. **Registrar** te muestra el script entero y los archivos que va a tocar, y **Sí, registrar** lo pone en cada agente elegido.
   - Es un sí por hook y por equipo. Si cambias su texto, vuelve a preguntarlo, en cada equipo.
   - Cada distro de WSL tiene su propia fila bajo el hook, con su propio sí. Ahí el script corre dentro de la distro, con su Linux.
4. **Verificar** dice, agente por agente, si está en su archivo y si corre este Tisty. **Probarlo una vez** corre el script de verdad, con una muestra de lo que mandaría el agente, y te dice cómo terminó.

El script recibe lo que manda el agente, más `TISTY_HOOK_EVENT` y `TISTY_HOOK_AGENT`. Lo que pasa depende de cómo termina:

- con 0, deja pasar;
- con 2 antes de una herramienta, la detiene, y el agente lee lo que el script escribió en stderr;
- con 2 al terminar un turno, le devuelve el turno una vez con ese mismo texto, nunca dos veces seguidas.

Con la puerta cerrada, no corre. Solo tú creas o cambias un hook, en Tisty; ningún agente puede. OpenCode corre solo los hooks de Tisty, así que los tuyos no se ofrecen ahí.

## Lo que lee: Brainsty

Tu agente no lee todo lo que guardas: lo recorre. Con `workspace_search` busca tareas y documentos por sus palabras, con el Archivo junto a lo demás y primero lo que tiene esas palabras en su título, y mira un proyecto entero agrupado en bloqueado, en curso, esperándote y sin empezar (una parte cuyo estado empieza con «Bloqueada:» cuenta como bloqueada). Con `workspace_read` pide la ficha de un documento (`view: "card"`: sus secciones con sus líneas, quién lo cita y sus decisiones vigentes primero) y después lee solo la sección que necesita, o solo lo que resaltaste o pusiste en negrita (`view: "marks"`). Si vuelve a leer algo que no cambió, Tisty le dice solo eso, sin mandarle el texto otra vez. En la ficha le llega aparte, en `guessed`, lo que Tisty cree que se parece y nadie enlazó, con las palabras que lo dicen: lee los dos antes de unir nada. Es la misma red que tú ves dibujada en **Brainsty: todo unido**, una página de esta guía.

Al retomar una tarea, lo primero que le llega es su **Estado**, el que ves en su página, y solo las notas escritas después. Si los pasos cambiaron o llegaron notas después del estado, Tisty le avisa que quedó viejo. Cada llamada, con un extracto de lo que Tisty responde, está en [cómo trabaja un agente](https://www.tisty.app/es/ayuda/como-trabaja-un-agente/).

## Lo que puede hacer

- Proponer tareas con sus pasos, sus partes y su fecha, ponerles un recordatorio y anotar en su bitácora. Cada tarea es del agente o tuya, nunca de los dos: lo que solo tú puedes hacer, como probarlo a mano, publicar o hacer merge, te lo pasa a una tarea tuya, una por tarea, que nunca deja abierta la suya.
- Marcar los pasos que terminó y, en la misma llamada, dejar el **Estado** de la tarea en su página: lo hecho, lo que falta, lo decidido y lo descartado. Tú también lo lees, y la sesión siguiente parte de ahí.
- Trabajar cualquier tarea como un documento, también las tuyas: su descripción, su página, su título, su lista y sus pasos abiertos.
- Escribir documentos, agregar a uno, corregir un pasaje o una tabla, y ordenarlos en carpetas y páginas.
- Nombrar una tarea o un documento por su título exacto entre comillas: Tisty lo convierte en un enlace, como cuando lo haces tú, y lo dudoso se lo devuelve para que decida.
- Anotar ideas en Ideas cuando se lo pides, y ordenarlas contigo: una idea que convierte en tarea o anexa a un documento sale de la hoja, como cuando lo haces tú.
- Marcar un documento o una idea que ya cumplió su vida, con el porqué: tú lo borras, lo archivas o le quitas la marca.
- Decir que una tarea o un paso está listo: la tarea queda en **Por confirmar** hasta que tú la terminas o la devuelves con **Sigue pendiente**; los pasos te esperan con **Marcarlos** o **Todavía no**, y mientras tanto la lista los cuenta aparte, con un ◆: **1/3 ◆1**. En cada lista sus tareas van en **Lo hace el agente**, aparte de **Te toca**, con las primeras líneas de su prueba y la rama o el pull request; con dos o más ya hechas, **Confirmar las N hechas** las confirma a la vez.
- Buscar y leer lo que hay, incluido el Archivo.
- Leer tu Diario y agregar al final de hoy, con su firma, solo si lo abres a los agentes desde el propio Diario y se lo pides.

Todo lo que escribe va firmado con el nombre del programa por el que habló: «por Claude Code», «por Codex». En **Configuración › Agentes › Cómo se ve su firma** eliges, para la lista de tareas y para dentro de una tarea, si se ve su nombre, «por un agente» o solo un pequeño ◆, con una vista previa de cada uno.

## Lo que no puede

- Cerrar, reabrir ni borrar una tarea, ni borrar un documento o una idea.
- Marcar un paso tuyo o terminar una tarea tuya: solo dice que están listos, y tú tomas su palabra o no.
- Mover un día que pusiste tú.
- Escribir por su cuenta en la carpeta Agentes: un cambio a tus reglas o skills queda como propuesta, y solo llega a tus agentes si lo apruebas en la ficha. Lo cuenta **Agentes: las reglas de tus agentes**, una página de esta guía.
- Vaciar el historial de un documento ni leer las versiones anteriores de tu diario. Sí puede listar las versiones de un documento, leer una y volver a ella, como tú desde **Ver el historial**; lo cuenta [la portada de esta guía](tisty:guide), en **Volver a lo que decía antes**.
- Leer una tarea que ocultaste. Una que descartaste la ve solo como tu decisión de no hacerla, con su título, el día y el motivo que quedó anotado, y no la vuelve a proponer salvo que se lo pidas. Donde enlazaste cualquiera de las dos, lee solo «a task out of sight».
- Crear listas ni poner rutinas: sin una de tus listas, lo que anota entra en la bandeja.
- Escribir encima de lo que cambiaste mientras él pensaba: se le pide que vuelva a leer.
- Ver tu Diario mientras dice **Solo tú**, ni cambiar lo que escribiste en él cuando lo abres.

Para cerrar y borrar no hay herramienta: no es que esté escondida, es que no existe. Lo demás se rechaza o queda como su palabra, y se le dice por qué. Todo, regla por regla, está en [qué puede hacer un agente](https://www.tisty.app/es/ayuda/que-puede-hacer-un-agente/).

## Cómo pedírselo

Háblale como a una persona: «anota esto como tarea para el viernes», «guarda esta decisión en el documento del proyecto», «¿cómo lo resolvimos la otra vez?». Además, Tisty le entrega ocho pedidos listos, que tu agente muestra como comandos; en Claude Code están en el menú de `/`. `consolidate`, el nombre viejo de `tidy`, sigue funcionando igual.

| Pedido | Qué hace |
| --- | --- |
| `pick_up` | Retoma donde quedó: lo que cambió y la tarea en la que estaba |
| `leave_off` | Deja la tarea lista para retomarla: pasos marcados y su estado |
| `plan_task` | Planifica un trabajo como una tarea con pasos |
| `solved_before` | Busca en el Archivo cómo se resolvió algo antes |
| `keep_decision` | Guarda una decisión en el documento de su tema |
| `brainstorm` | Hace una lluvia de ideas contigo y anota las que te quedas |
| `sort_ideas` | Ordena las ideas que esperan, sin cambiar nada hasta que lo digas |
| `tidy` | Revisa lo que guarda Tisty, una carpeta, una lista o un tema a la vez, y propone arreglos: resúmenes viejos, enlaces que no llevan a ninguna parte, documentos repetidos y estados que quedaron atrás. Hace solo lo que apruebas y nunca borra |

Cada uno acepta una palabra detrás. Por ejemplo, `/mcp__tisty__tidy Cocina` revisa solo la carpeta Cocina:

- tu agente te muestra lo que encontró, numerado y con el arreglo que haría;
- contestas «1 y 2», y hace solo esos dos;
- lo viejo nunca se borra: queda marcado, y lo borras tú.

Una pasada entera, llamada por llamada, está en [agentes y MCP](https://www.tisty.app/es/ayuda/agentes-y-mcp/).

Con las skills y los hooks de Tisty encendidos, casi no necesitas los comandos:

- al empezar una sesión, tu agente ya recibe sus tareas abiertas y se pone al día, que es lo que hace `pick_up`;
- «Deja esto listo para el próximo agente» hace lo de `leave_off`.

Para ordenar lo que guardas, sí escribe el pedido `tidy`.

Y con `@` le pasas un documento por su título.

## Lo que conviene evitar

- Pedirle que borre: marca lo que ya cumplió su vida, y borrarlo es tuyo, de un clic.
- Esperar que cierre una tarea: cuando dice que terminó, la tarea te espera en **Por confirmar**.
- Conectar el mismo agente de dos formas, con el plugin y desde Configuración: vería cada herramienta dos veces.
- Olvidar reiniciar el agente después de conectarlo: lee su configuración al abrirse. Los hooks, en cambio, corren desde su próxima sesión.

Lo que hace cada herramienta está en [herramientas MCP](https://www.tisty.app/es/ayuda/herramientas-mcp/).

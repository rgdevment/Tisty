# El reparto y los recordatorios

Las prioridades ordenan lo que importa; el reparto decide **cuándo**.

## Un río de días

El reparto es un río de días que recorres con el scroll, no una semana que pasas página a página:

- **Cada día es una fila**, y la fila crece con lo que lleva: un viernes cargado es alto, un martes libre es una línea.
- **Lo que escribiste sin día** espera en la bandeja **Sin día**, a la izquierda. Arrástralo a un día, o devuélvelo para quitarle el día.
- **Si sueltas una tarea en un día que ya lleva dos**, Tisty te lo dice y te ofrece el siguiente día libre. Nunca insiste.

## El mes

El botón **Mes** está para mirar, no para repartir: los mismos días dispuestos en cuadrícula. Presiona un día y llegas a él en el río.

Tisty no ve el calendario que llevas en otra parte, así que un cuadro vacío es solo un cuadro sin nada escrito, nunca una promesa de que el día está libre.

## Tareas que se repiten

Las tareas que se repiten vuelven de a una, así que el archivo muestra que lo hiciste doce veces. Cuenta lo que **tocaba** y no solo lo que cerraste: una rutina dice *26 de 30*, con cuatro fechas sin registro.

Marcar una con días de atraso te ofrece esas fechas perdidas en vez de darlas por olvidadas: marca las que sí hiciste y el hueco se cierra.

Cómo escribir una repetición (`cada martes`, `cada 3 días`, `hasta el 30 de septiembre`) está en [Lenguaje natural](Lenguaje-natural#repetir).

## Recordatorios

Un recordatorio es una hora que eliges, y suena **en tus equipos y en ningún otro lado**, aunque Tisty esté cerrado: cada equipo que sincroniza tu Tisty da su propio aviso, y ningún servidor ni teléfono lo hace. Es una notificación del sistema y un sonido corto que puedes apagar en **Configuración › Tareas y avisos › Avisos**. Para que te avise también en el teléfono, [guarda la tarea en tu calendario](#en-tu-calendario).

- **Con Tisty cerrado**, el aviso lo da el sistema. Cada vez que abres Tisty, y con cada recordatorio que pones, cambias o quitas, Tisty deja agendados en Windows o macOS los avisos de hasta un mes, primero los más cercanos y como mucho 256 en Windows y 64 en un Mac, y el sistema los muestra a su hora; el resto se agenda las próximas veces que Tisty esté abierto. Sin internet y sin servidor.
- **El sistema tiene que dejar que Tisty avise.** En un Mac, el primer recordatorio hace que macOS pregunte si Tisty puede enviar notificaciones. Si dices que no ahí, o apagas las notificaciones de Tisty en la configuración del sistema, no se agenda nada y nada suena con Tisty cerrado.
- **El equipo tiene que estar encendido.** Con el equipo apagado no suena nada, y Windows descarta el aviso si el equipo sigue apagado cinco minutos después de su hora.
- **Suena una sola vez.** Con Tisty abierto, el aviso es el mismo del sistema y la ventana no repite otro. Si el equipo estuvo dormido a esa hora con Tisty abierto, Tisty te lo da al despertar.
- **Un clic en el aviso** abre Tisty en esa tarea.
- **Lo que llega con Tisty cerrado**, como un recordatorio que pone tu agente o uno de otro equipo, se agenda la próxima vez que Tisty se abre. Por eso, la primera vez que tienes un recordatorio y Tisty no arranca ya con el equipo, te ofrece abrirse al iniciar sesión; lo cambias cuando quieras en **Configuración › Aspecto y ventana › Iniciar con el equipo**. Si Windows le quitó el inicio a Tisty, desde el Administrador de tareas o desde Configuración → Aplicaciones → Inicio, Tisty no te lo ofrece, y esa fila queda en gris con la nota **Lo tiene el sistema** y **Abrir Configuración de Windows**, para volver a activarlo ahí.
- **El sonido** es el de las notificaciones del sistema. Si apagas el tono corto, el aviso llega en silencio; si apagas la notificación del sistema, Tisty no agenda nada.
- **Recordatorios importantes**, apagado de fábrica en **Configuración › Tareas y avisos › Avisos**: con él encendido, un recordatorio puede atravesar «No molestar» si lo permites en el sistema. Tisty no cambia nada del sistema por su cuenta: la fila lleva la nota **Lo tiene el sistema** con el paso, y **Abrir la configuración del sistema** te abre esa pantalla. Con **Una notificación del sistema** apagada, el interruptor queda gris y la nota **Falta algo** te ofrece **Encenderla** primero.
  - **Windows 11** (build 22546 o más nuevo): en Configuración › Sistema › Notificaciones › Tisty, permite las notificaciones importantes. Windows también puede preguntártelo en un aviso la primera vez; permítelo ahí también.
  - **macOS**: en Ajustes del Sistema › Notificaciones › Tisty, deja encendidas las notificaciones urgentes, y en Concentración permite las urgentes en cada modo que uses.
  - Si la opción sale como no disponible, este equipo o esta copia de Tisty no lo permite. Tisty no usa **alertas críticas**, las que suenan incluso en silencio: Apple las reserva a apps de salud, seguridad y emergencias.

## En tu calendario

Una tarea con fecha se guarda en tu calendario con un botón, y desde ahí te avisa tu calendario, también en el teléfono.

- **Elige tu calendario una vez en cada equipo**, en **Configuración › Tareas y avisos › Tu calendario**: Google Calendar, Outlook.com o Hotmail, Outlook del trabajo o la escuela, o el Calendario de Apple. Si no eliges ninguno, Tisty te pregunta cada vez cuál usar, y no guarda la respuesta.
- **En la tarea, presiona Guardar en mi calendario.** Con Google y Outlook, tu navegador abre el evento ya lleno: el título, el día y la hora, y el enlace de la tarea en Tisty. Tú presionas **Guardar** ahí. El aviso es el que tu calendario pone a cada evento.
- **El Calendario de Apple**, solo en un Mac, abre el evento en la app Calendario con los recordatorios de la tarea. Si la tarea no tiene, avisa media hora antes, o la tarde anterior si es de día completo, siempre que esa hora no haya pasado.
- **Qué fecha usa:** el día de la tarea, o su vencimiento si no tiene día. Con hora, queda como un evento de media hora, que termina a la hora del vencimiento cuando es lo único que tiene; sin hora, como uno de día completo. Una tarea que se repite guarda solo su próxima vez.
- **Sin cuentas ni claves:** Tisty no se conecta a tu calendario y solo recuerda el que elijas en Configuración.

> [!NOTE]
> **El evento no sigue a la tarea.** Si después cambias la fecha en Tisty, el evento se queda donde estaba: muévelo tú en tu calendario.

# Tareas en documentos

Lo que sé de un tema vive en su documento. El trabajo que hice sobre ese tema vive en sus tareas.
Durante mucho tiempo, esos dos mundos no se tocaban. Abría «Auto» para ver cuándo cambié los neumáticos, y la respuesta estaba en una tarea cerrada que tenía que ir a buscar aparte.
Ahora el documento cita la tarea, y la tarea recuerda el documento donde nació.

Esta página cuenta tres cosas:

- Citar una tarea en un documento, como una tarjeta que se mantiene al día sola.
- Crear una tarea nueva sin salir del documento que estás escribiendo.
- Volver desde la tarea al lugar donde nació.

Enlazar un documento con otro está en [[Enlazar documentos|Enlazar-documentos]].

![Las tarjetas de «Renovar el seguro del auto» y «Cambiar los neumáticos del auto» en el documento «Auto», cada una con su lista, Finanzas, y «1 de 3 pasos»; la segunda, además, con su fecha](https://raw.githubusercontent.com/rgment-dev/Tisty/main/app/src-tauri/resources/guide/es/tarjeta.png)

## Cuándo te sirve

- **El historial de una cosa.** «Auto» cita «Cambiar los neumáticos», cerrada en marzo, y «Renovar el seguro», abierta. El documento cuenta qué se hizo y qué falta.
- **Un plan que se cumple.** Un documento «Viaje al sur» tiene una sección por día. En cada una está la tarea que la hace realidad: «Reservar el alojamiento en Puerto Varas», «Arrendar el auto».
- **Las actas de una reunión.** En el acta del condominio aparece «hay que pedir presupuesto para la reja». Lo anotas como tarea ahí mismo, y la tarea queda citada en el acta.
- **Una tarea grande con su documento.** El documento de un proyecto cita cada parte de su tarea. Así lees en un solo lugar cómo va.

## Citar una tarea que ya existe

1. En un documento, en una línea vacía, escribe `/`.
2. En **Tarea**, elige **Una tarea**.
3. Sigue con unas palabras de su título: `neumáticos`. Tisty busca entre las abiertas y las archivadas.
4. Presiona `Enter`. La tarjeta queda sola en su párrafo.

La tarjeta lee la tarea cada vez que se dibuja. Por eso nunca se queda vieja:

| Si la tarea… | La tarjeta muestra |
| :-- | :-- |
| está abierta | su título, su lista y sus fechas («Auto · hoy · vence mié, 25 nov 18:30»), el círculo para marcarla y «2 de 5 pasos» |
| tiene un paso que un agente dice que hizo | lo cuenta aparte, hasta que [tomes su palabra](Qué-puede-hacer-un-agente#su-palabra-sobre-tus-propias-tareas): «1 de 3 pasos · 1 por confirmar» |
| tiene partes | cuántas están cerradas: «1 de 3 partes» |
| se completó | «Hecha» y «cerrada el 14 de marzo de 2026» |
| se descartó con **No lo haré** | «No se hará» |
| se borró, o todavía no llega a este equipo | las palabras con que la citaste y «Esa tarea no está en esta máquina» |

**En Markdown**

La tarjeta queda como `![Cambiar los neumáticos](tisty:task/…)`.

## Trabajar desde la tarjeta

- **Un clic la abre**, también si está archivada.
- **El círculo la marca hecha** mientras sigue abierta. Una rutina con días sin hacer se abre en su lista. Ahí eliges qué días hiciste.
- **El contador de pasos los despliega.** Marca uno ahí mismo y aparece marcado en la página de la tarea. Los pasos siguen desplegados aunque la tarjeta se vuelva a dibujar.
- **Una tarea cerrada se lee, pero no cambia** desde el documento. No se reabre ni se desmarca un paso. Eso se hace en su página.

## Crear una tarea sin salir del documento

1. En el documento, ponte donde va la tarea.
2. Escribe `/` y elige **Tarea** › **Una tarea nueva**.
   O escribe `/tarea nueva`: `Enter` abre **Tarea** en ella, y `Enter` otra vez abre el campo.
3. Se abre ahí el mismo campo de la captura rápida.
4. Escribe la tarea como la dirías: `Pedir presupuesto de la reja el lunes #condominio !planificar @Casa`.
   Las marcas se pintan mientras escribes. `/` dentro del campo ofrece lo mismo que en la captura: una fecha, una lista, una prioridad.
5. Presiona `Enter`. Se crea la tarea con su fecha, su lista, sus etiquetas y su prioridad. Su tarjeta queda en ese lugar del documento.

![El campo de «Una tarea nueva» abierto en el Acta de noviembre del condominio: «Llamar al administrador mañana 10:00 #condominio !», con la etiqueta y la fecha ya pintadas debajo](https://raw.githubusercontent.com/rgment-dev/Tisty/main/assets/screens/help/es-tarea-nueva.png)

- **`Esc` la deja ir** sin crear nada.
- `Enter` en una línea vacía no crea nada. El campo dice «Hace falta un título» y sigue abierto.
- **Un segundo `Enter`** mientras se está creando no crea otra.
- **Deshacer** en el documento quita la tarjeta, pero no la tarea. Borrarla sigue siendo decisión tuya.
- **Las reglas son las de siempre**: `@lista`, `#etiqueta`, `!prioridad`, fechas y repeticiones en palabras. Están en [[Lenguaje natural|Lenguaje-natural]].

## De dónde nació: Nació en

Una tarea creada desde un documento recuerda el documento y la sección donde la escribiste.

1. Abre la tarea.
2. Junto a su página, la fila **Nació en** nombra ese documento y esa sección.
3. Un clic abre el documento.

Una tarea que salió de una idea de Ideas muestra lo mismo.

![La página de «Revisar las bisagras de la reja», ya hecha: su descripción con el enlace al Acta de noviembre, su historial y Nació en, que nombra el Acta de noviembre](https://raw.githubusercontent.com/rgment-dev/Tisty/main/assets/screens/help/es-nacio-en.png)

**Enlazado desde**

En la misma fila está **Enlazado desde**: los documentos y las tareas que citan o mencionan esta, con la sección donde lo hacen.
Si son muchos, ves doce. **Ver las…** trae el resto.
Lo cuenta [[Enlazar documentos|Enlazar-documentos#quién-lo-enlaza-enlazado-desde]].

## En la página de una tarea: una parte

La página de una tarea también es un documento.
Ahí, **Una tarea nueva** no crea una tarea suelta: crea una **parte** de esa tarea.

- La parte cuelga de ella y va en su misma lista, salvo que en la frase nombres otra con `@`.
- Su tarjeta queda donde la escribiste, igual que cuando conviertes un paso en parte con **↗**.

**Dónde no se ofrece**

- En la página de una parte: una parte no tiene partes.
- En la página de una rutina.

Cómo funcionan las partes está en [[Tareas|Tareas#pasos-y-partes]].

## Un documento que se va con su tarea

El documento de un proyecto puede nombrar su tarea madre, en una línea de su front matter: `with_task: <el id de la tarea>`. Las skills de Tisty la escriben cuando arman el proyecto. También puedes nombrarla tú, en el panel del documento, en **Datos**, bajo «Tarea madre», con **Nombrar una tarea**.

- Mientras la tarea está abierta, el documento sigue en la biblioteca.
- Cuando la tarea se cierra, el documento se va al archivo con ella.
- Si reabres la tarea, el documento vuelve.

Solo cuenta una tarea propia, nunca la parte de otra, y el id completo de la tarea, no su título. Una línea escrita después de cerrar la tarea espera hasta que se cierre otra vez, o hasta que pulses **Confirmar** bajo «Tarea madre».

## Un ejemplo: el acta del condominio

Es martes. Escribes el acta de la reunión del condominio, con Jaime y Yisset.

1. En la sección **Reja del estacionamiento** escribes lo que se habló. Llega el «hay que…»: escribes `/tarea nueva` y presionas dos veces `Enter`.
2. Escribes `Pedir presupuesto de la reja el lunes #condominio !planificar` y presionas `Enter`. La tarjeta queda en el acta. En **Próximo** aparece la tarea para el lunes.
3. Más abajo, en **Jardines**, citas una tarea del año pasado: `/`, **Tarea**, **Una tarea**, `poda`. Eliges «Contratar la poda de los árboles», archivada. Su tarjeta dice «cerrada el 12 de septiembre de 2026».
4. El lunes abres la tarea desde **Hoy**. Junto a su página, **Nació en** nombra el acta y la sección **Reja del estacionamiento**. Un clic, y estás leyendo lo que se habló.
5. Cuando pides los tres presupuestos, marcas los pasos desde la tarjeta del acta, sin abrir la tarea. El acta muestra «3 de 3 pasos».

## Lo que conviene saber

- **Fuera de Tisty queda solo la frase.** Folio, el PDF, Word, la página web y el Markdown estándar guardan de la tarjeta solo las palabras con que la citaste. Nada de la tarea sale con el documento. El visor liviano, el que abre un `.md` sin traerlo, muestra la tarea como esas palabras y los documentos como tarjetas.
- **Lo oculto queda fuera de la red.** Piensa en una tarea que ocultaste o descartaste, aunque un documento la cite:
  - No aparece en la red de Brainsty, ni las páginas que cuelgan de ella.
  - No llega a tus agentes. Hay una excepción: una tarea que descartaste la ven como tu decisión de no hacerla, con su título, su día y el motivo que quedó anotado.
  - En el documento, su tarjeta sigue ahí para ti.
  - Donde citaste cualquiera de las dos, tu agente lee solo «a task out of sight». Si reescribe el documento, tu cita vuelve intacta.

  Mira [[Lo que conviene saber|Red-de-Brainsty#lo-que-conviene-saber]] y [[Cómo trabaja un agente|Cómo-trabaja-un-agente]].

- **Dos tareas de la misma sección** nacen las dos ahí, y las dos lo dicen en **Nació en**.
- **Una tarjeta en otro equipo** muestra la tarea en cuanto la tarea llega a ese equipo. Antes, dice que no está en esta máquina.
- **Tu agente también cita.** Cuando un agente escribe el id de una tarea solo en su párrafo, Tisty lo vuelve la tarjeta de esa tarea. Mira [[Cómo trabaja un agente|Cómo-trabaja-un-agente]].

## Para seguir

- [[Enlazar documentos|Enlazar-documentos]]: `[[`, secciones, vista previa y **Enlazado desde**.
- [[La red de Brainsty|Red-de-Brainsty]]: cada cita es una línea sólida entre el documento y la tarea.
- [[Tareas]]: la página de una tarea, sus pasos y sus partes.
- [Otros documentos y páginas en la guía de Markdown de Tisty ↗](https://markdown.tisty.app/es/otros-documentos-y-paginas)

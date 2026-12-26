# Complementos

Un complemento agrega una función a Tisty, como el diario o el mapa de Brainsty.
Tisty trae cinco, ya encendidos. No tienes que hacer nada para usarlos.
Si uno no te sirve, lo apagas o lo eliminas. Tus tareas y documentos quedan como están.

## Los cinco que trae Tisty

| Complemento | Para qué sirve | Más |
| :-- | :-- | :-- |
| **Diario** | Escribir lo que pasó cada día, con notas cortas pegadas | [Diario](Documentos#diario) |
| **Ideas** | Guardar ideas sueltas en una hoja, hasta que alguna se vuelve tarea o va a un documento | [Ideas](Documentos#ideas) |
| **Brainsty** | Ver en un mapa cómo se enlazan tus tareas y documentos | [La red de Brainsty](Red-de-Brainsty) |
| **Diagramas** | Dibujar los diagramas de tus documentos y editarlos en su ventana | [Diagramas](Diagramas) |
| **Agentes** | Ordenar las reglas, skills y hooks de tus asistentes de IA | [Agentes](Carpeta-AGENTS) |

Tus tareas, tus documentos, la sincronización y la conexión de tu agente no son complementos: están siempre.

## Encender, apagar o eliminar

En **Configuración › Complementos**, la lista **Instalados** tiene una fila para cada uno, con su interruptor. Al lado dice cuántos usas, por ejemplo **Encendidos: 4 de 5**.

- **Apagarlo**: usa su interruptor. Vale al momento, solo en este equipo, y sigue apagado aunque cierres Tisty o lo actualices.
- **Encenderlo**: usa el mismo interruptor. Vuelve como lo dejaste, sin reiniciar.
- **Eliminarlo**: abre el menú **«…»** de su fila y elige **Eliminar**. Se borran sus archivos, sus permisos y lo que guardó. No vuelve solo cuando actualizas Tisty.
- **Volver a instalarlo**: debajo de la lista, en **De Tisty, sin instalar**, presiona **Instalar** junto a su nombre. No hace falta internet. Tisty te muestra lo que necesita y, aparte, lo opcional, sin marcar: marca lo que quieras darle y presiona **Instalar**.

La marca azul **Oficial** junto a un nombre dice que lo hizo Tisty.

## Instalar otros complementos

**Explorar complementos**, en **Configuración › Complementos**, abre el directorio de Tisty.

1. Presiona **Actualizar el directorio** para traer la lista. Solo se descarga cuando presionas ese botón.
2. Busca por nombre, palabra clave o autor, y abre uno para ver qué hace y qué pide.
3. Presiona **Instalar**, revisa sus permisos y confirma.

El directorio muestra solo los de Tisty hasta que enciendas **Permitir complementos de la comunidad**, en **Configuración › Complementos**. Viene apagado.

Los complementos de la comunidad los hacen otras personas. Los del directorio pasaron una revisión automática y van firmados, para que nadie los cambie en el camino. Aun así pueden tener fallos: instala uno solo si confías en su autor. Si apagas ese interruptor, los de la comunidad se detienen y no se abren hasta que lo enciendas.

Con el interruptor encendido también puedes instalar uno que no está en el directorio, con **Instalar desde un archivo…**. Tisty no lo revisó.

¿Quieres crear uno? Empieza por la [guía para desarrolladores](https://github.com/rgment-dev/Tisty/blob/main/docs/plugins/es/index.md).

## Qué pasa con lo tuyo al apagar o eliminar uno

Tus tareas y documentos quedan como están. Esto es lo que cambia:

- **Tu diario y tus ideas** siguen en tu Biblioteca. Se abren y se editan como cualquier documento Markdown, y la captura rápida ya no ofrece ese modo.
- **Tus diagramas** se ven como un bloque de código dentro del documento. Al encender **Diagramas**, vuelve el dibujo.
- **Los enlaces** entre tus tareas y documentos siguen funcionando. Sin **Brainsty** solo deja de verse el mapa.
- **Tus reglas, skills y hooks** siguen en su carpeta y se abren como cualquier documento, sin su tarjeta ni los botones de sincronizar. Tisty deja de escribir en los archivos de tus asistentes, que quedan como estaban. La conexión de tus asistentes con Tisty no cambia. Tampoco pueden proponerte cambios en esa carpeta; lo que ya te habían propuesto lo puedes aprobar o descartar.

Al eliminarlo se pierde además lo que el complemento guardaba aparte, como lo que escribiste en el **Diario** y todavía no enviaste.

> [!NOTE]
> Apagar o eliminar **Agentes** no quita tus hooks: tus asistentes los siguen ejecutando. Para detener uno, antes usa [**Quitarlo de los agentes**](Hooks-y-skills#registrar) en su página.
>
> Al encender **Agentes** otra vez, Tisty vuelve a escribir donde quedó. Si mientras tanto cambiaste un archivo a mano, no lo reemplaza sin preguntarte.

## Los permisos

Un permiso dice qué puede hacer un complemento, como leer tus documentos o crear una tarea. Tisty lo comprueba cada vez.

Los cinco de Tisty vienen con todos sus permisos ya dados. Si eliminas uno y lo instalas otra vez, eliges de nuevo los opcionales.
Ninguno de los cinco pide conectarse a internet.

**Para verlos o retirarlos**

1. En **Configuración › Complementos**, abre el menú **«…»** de su fila y elige **Configurar**.
2. En **Permisos dados** está cada uno, con su motivo y un interruptor.
3. Apaga el que quieras retirar. Vale desde ese momento.

- Los que dicen **Necesario** le hacen falta para funcionar. Si retiras uno, el complemento queda **En pausa** hasta que se lo devuelves en esa misma ventana, en **Necesita**.
- Los demás son opcionales: sin ellos funciona igual, con algo menos. Los que no le diste están en **También puedes darle**.

**Si una versión nueva pide permisos nuevos**

Su fila dice **En pausa** y el complemento no se abre hasta que respondas, aunque lo nuevo sea opcional.
Mientras tanto, Tisty hace lo mismo sin él.
Presiona **Ver qué pide**, en esa fila: verás primero lo nuevo y, debajo, los permisos que ya tiene. Marca lo opcional que quieras darle y presiona **Actualizar**.
Si la versión nueva solo deja de pedir algo, Tisty no te pregunta.

## Si uno se detiene

Si un complemento deja de responder, Tisty lo apaga y sigue funcionando sin él.

- Su fila dice **Detenido** · «Dejó de responder y Tisty lo apagó.».
- Si lo tenías a la vista, un aviso abajo a la derecha te lo dice, por ejemplo **Brainsty se cerró**.
- Para abrirlo otra vez, usa su interruptor, o **Volver a encender** en ese aviso.

En un Mac, uno que se queda trabado puede trabar también la ventana de Tisty. Si pasa, cierra Tisty y ábrelo otra vez.

Lo que ya estaba guardado no cambia. Si tenías algo sin guardar en la ventana de un diagrama, la ventana te ofrece **Copiar**, y la principal de Tisty guarda otra copia hasta que la cierres. Solo se pierde el nombre que estabas escribiendo en ese momento.

Si Tisty no puede arrancar mientras carga uno, arranca sin él. Su fila dice **Falló**, y lo enciendes con su interruptor.

## No es el plugin de Tisty

El **plugin de Tisty** para Claude Code es otra cosa: se instala en tu agente, no en Tisty, y lo conecta. Lo cuenta [Con un plugin](Agentes-y-MCP#con-un-plugin).

# Revisión

La revisión comienza cuando abres el pull request. El estado **Community plugin** del pull request indica en qué etapa está.

## Etapas

| Etapa | Qué ocurre | Cuándo |
| :-- | :-- | :-- |
| 1. Autorización | Un moderador autoriza la revisión. Se pide siempre en la primera versión y, en las siguientes, solo en los casos que indican [las reglas](reglas.md#revisión). | Cuando un moderador lo revisa |
| 2. Compilación y revisión | Tisty compila el plugin desde tu commit y lo revisa, sin ejecutar sus pruebas. | De 1:00 a 7:00, hora de Chile, de uno en uno |
| 3. Aprobación | Un moderador aprueba la versión, si [las reglas](reglas.md#revisión) lo exigen. | Cuando un moderador lo revisa |
| 4. Aceptación | El pull request se integra automáticamente. | Cada media hora |
| 5. Publicación | Tisty compila el plugin otra vez, lo firma y lo agrega al directorio. | Cada hora |

Cada autorización o aprobación tiene su alcance:

- **Autorización:** permite agregar más commits, mientras sean del mismo plugin y del mismo repositorio.
- **Aprobación:** vale para un solo commit. Si subes otro, o si la revisión automática detiene la versión después, hace falta una nueva.

El plugin aparece en Tisty cuando la persona actualiza el directorio.

## Estados

GitHub muestra estos textos en inglés, junto a **Community plugin**:

| Estado | Qué significa y qué hacer |
| :-- | :-- |
| `a moderator has to let its first version run` | Un moderador debe autorizar la revisión. Espera. |
| `it comes from another repository or account than before` | Un moderador debe autorizar el cambio de repositorio o de cuenta. Espera. |
| `who proposes it is neither the owner of its repository nor who proposed the last one` | Un moderador debe autorizar la revisión y, después, aprobar la versión. Espera. |
| `it is not what a moderator let run` | El plugin propuesto ya no es el que se autorizó. Espera otra autorización o vuelve al plugin y al repositorio que se autorizaron. |
| `it is being built and checked` | El plugin se está compilando y revisando. Espera. |
| `it waits for its turn` | Se revisan a la vez los cinco pull requests más antiguos de cada autor. Cierra los que ya no necesites. |
| `its description has to show it` | Faltan imágenes. Agrega imágenes o un video en **Evidence**. |
| `a moderator has to approve its last commit` | Un moderador debe aprobar la versión. El texto indica el motivo. Espera. |
| `it did not pass` | La versión no pasó. Abre los detalles y consulta [Si no pasa la revisión](#si-no-pasa-la-revisión). |
| `An automatic check stopped this version` | Consulta [Si la revisión automática la detiene](#si-la-revisión-automática-la-detiene). |
| `a moderator has to let it run again` | Un moderador debe autorizar otra vez la revisión. Espera. |
| `a moderator asked for changes` | Un moderador pidió cambios. Lee su comentario en el pull request. |
| `it conflicts with main` | La rama tiene un conflicto. Incorpora los cambios de `main`. |
| `it passed, and the checks of this pull request have yet to` | La versión pasó. Faltan comprobaciones que inicia un responsable de Tisty. Espera. |

## Si no pasa la revisión

| Motivo | Solución |
| :-- | :-- |
| La etiqueta no corresponde al commit | Sube la etiqueta `v<versión>` o corrige el commit en `source.json`. |
| El repositorio o la cuenta no coinciden con `source.json` | Obtén los números otra vez, como en el [paso 1](proponer.md#paso-1-obtén-los-datos-de-la-versión). |
| `manifest.json` no es el del commit | Cópialo otra vez desde el commit de la etiqueta. |
| *Check* no se ejecutó en ese commit o no terminó bien | Corrige el plugin en `main`, espera a que *Check* termine y crea una versión nueva. |
| El identificador ya existe | Elige otro. |
| La versión ya existe o no es mayor que la anterior | Aumenta el número de versión. |
| Un servicio no respondió | Espera. Se intenta otra vez de forma automática. |
| Falló otra comprobación | Corrige el plugin y crea una versión nueva. |

Si el error está solo en `source.json` o en la copia de `manifest.json`, corrige el archivo y súbelo con la misma versión. Si está en el plugin, crea una versión nueva:

1. Corrige el plugin, aumenta el número de versión y crea la etiqueta, como en [Prepara tu plugin](preparar.md#paso-4-crea-la-versión).
2. En la misma rama, copia el nuevo `manifest.json` y escribe el nuevo commit en `source.json`.
3. Sube los cambios y pon el número nuevo en el título del pull request.

## Si la revisión automática la detiene

El pull request recibe este comentario:

> An automatic check stopped this version. It may be for security, coherence or development reasons. Please check it and send it for review again.

El mensaje es igual para todos y no indica el motivo, porque explicarlo ayudaría a evadir la revisión. No es una acusación, y una persona revisa cada caso.

1. Revisa el plugin, `manifest.json`, `CHANGELOG.md` y el texto del pull request.
2. Corrige lo necesario y propón una versión nueva en el mismo pull request.
3. Espera a que un moderador autorice otra vez la revisión. Cada commit nuevo necesita esa autorización, también en otro pull request, hasta que se acepte una versión del plugin.

Si no encuentras nada que corregir, dilo en un comentario. Un moderador puede aprobar la versión como está.

## Qué significa la firma

La firma indica que el plugin se compiló desde el commit propuesto y que no ha cambiado desde entonces. La revisión busca problemas conocidos y puede no detectar otros. No significa que Tisty respalde el plugin.

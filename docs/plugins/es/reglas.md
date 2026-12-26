# Reglas para los plugins

Estas reglas se aplican a los plugins que se publican en el directorio de Tisty. Un plugin que no las cumple no se publica. Si ya está publicado, se retira.

## Requisitos

| Requisito | Qué se pide |
| :-- | :-- |
| **Código público** | El código está en un repositorio público de GitHub. Tisty compila el plugin a partir de ese código. |
| **Licencia** | El plugin usa una de las licencias admitidas. Si incluye código o recursos de otras personas, sus licencias lo permiten. |
| **Descripción completa** | Explica qué hace el plugin. Si envía datos, indica cuáles, a qué sitio y para qué. |
| **Permisos justificados** | El plugin pide solo los permisos que usa e indica el motivo de cada uno. |
| **Pruebas** | Cubren al menos el 80 % del código y pasan en Windows y macOS. |
| **Registro de cambios** | Cada versión nueva describe sus cambios en `CHANGELOG.md`. |
| **Tamaño** | El paquete comprimido pesa 2 MB como máximo. |

## Qué no se permite

- Ocultar u ofuscar código, o descargarlo durante la ejecución.
- Evadir los permisos, el aislamiento o la revisión.
- Enviar datos a sitios que no están en el manifiesto.
- Usar los datos de una persona para un fin distinto del declarado.
- Presentar el plugin como oficial o respaldado por Tisty.
- Copiar el nombre, el icono o la descripción de otro plugin.
- Mostrar publicidad.

## Qué se permite con condiciones

| Caso | Condición |
| :-- | :-- |
| **Conexión a internet** | El manifiesto nombra cada sitio, y la persona decide si lo autoriza. |
| **Librerías de terceros** | El manifiesto indica su versión exacta y su licencia. |
| **Código de otro plugin** | Su licencia lo permite, y el README indica de cuál proviene. |
| **Servicios de pago** | La descripción lo informa. |
| **Medición de uso** | Viene desactivada, y solo la persona puede activarla. |
| **Código escrito con IA** | Cumple las mismas reglas, y el autor responde por él. |

## Revisión

Todas las versiones pasan por una revisión automática. En estos casos también interviene un moderador:

| Versión | Qué hace el moderador |
| :-- | :-- |
| La primera de cada plugin | Autoriza el inicio de la revisión |
| La primera, si pide un permiso [riesgoso o crítico](permisos.md#niveles-de-riesgo) | La aprueba antes de publicarla |
| Una nueva que pide un permiso crítico | La aprueba antes de publicarla |
| Una nueva que pide más permisos o más alcance | La aprueba antes de publicarla |
| Una que viene de otro repositorio o de otra cuenta | Autoriza la revisión y la aprueba |
| La primera, si quien abre el pull request no es dueño del repositorio | La aprueba antes de publicarla |
| Una nueva, si quien abre el pull request no es dueño del repositorio ni propuso la versión anterior | Autoriza la revisión y la aprueba |
| Una que quedó detenida en la revisión automática | Decide si se revisa otra vez o si la aprueba |

Las demás se publican automáticamente al pasar la revisión.

## Responsabilidad

El autor responde por el plugin y por los datos que maneja. Pasar la revisión no significa que Tisty respalde o garantice el plugin.

## Retiro de un plugin

- **Por solicitud del autor:** se retira en un máximo de 7 días.
- **Por un reporte:** Tisty avisa al autor, que tiene 7 días para responder. Si hay riesgo para alguien, se retira de inmediato.
- **Por seguridad o por no cumplir las reglas:** se retira del directorio, y cada equipo que tiene el plugin lo pone en pausa la próxima vez que actualiza el directorio. Cada persona decide si lo vuelve a activar.

## Compartir un plugin fuera del directorio

También puedes compartir tu plugin como carpeta o como archivo `.zip`. Estas reglas no se aplican en ese caso, y Tisty advierte a quien lo instala que el plugin no está verificado.

# Referencia de la API

La API tiene 100 llamadas, agrupadas por tema. La mayoría las hace el plugin a Tisty con `call`. Las demás las hace Tisty al plugin, que las recibe con `onAsked` u `onCommands`.

<!-- reference:groups -->

La tabla de temas se muestra en la guía web, y se genera a partir de [`openrpc.json`](https://github.com/rgment-dev/Tisty/blob/main/packages/tisty-api/contract/openrpc.json). En el repositorio, los textos de cada llamada están en [`reference/es`](https://github.com/rgment-dev/Tisty/tree/main/docs/plugins/reference/es).

## Cómo leer una ficha

Cada llamada indica:

- **Permiso:** el que el plugin necesita y su [nivel de riesgo](permisos.md#niveles-de-riesgo).
- **Desde:** la versión de la API en la que apareció.
- **Parámetros y respuesta:** con su tipo. Los tipos propios de cada tema están al final de su página.
- **Límites:** cuántas veces se puede usar y cuánto puede tardar.
- **Errores:** los motivos por los que Tisty puede rechazarla. [Errores y límites](errores.md) los explica todos.

## Formatos comunes

| Dato | Formato |
| :-- | :-- |
| Identificador | Texto. Trátalo como un valor opaco y no lo construyas. |
| Día | `2026-12-21` |
| Día con hora | `2026-12-21T09:30`, en la zona horaria del equipo |
| Instante | `2026-12-21T18:08:00Z` |

## Especificación OpenRPC

La API completa está disponible en formato [OpenRPC](https://open-rpc.org), para generar código o usarla con otras herramientas: [`openrpc.json`](https://github.com/rgment-dev/Tisty/blob/main/packages/tisty-api/contract/openrpc.json).

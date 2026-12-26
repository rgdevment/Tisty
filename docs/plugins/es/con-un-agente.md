# Crear un plugin con un agente de IA

Puedes crear un plugin con Claude Code, GitHub Copilot, Codex, Cursor u otro agente. Las [reglas](reglas.md) son las mismas, y el autor responde por el resultado.

## Documentación para agentes

Un agente puede leer estos recursos directamente:

| Recurso | Contenido |
| :-- | :-- |
| [`docs/plugins/es`](https://github.com/rgment-dev/Tisty/tree/main/docs/plugins/es) | Esta guía, en Markdown |
| [`openrpc.json`](https://github.com/rgment-dev/Tisty/blob/main/packages/tisty-api/contract/openrpc.json) | La especificación de la API en formato [OpenRPC](https://open-rpc.org) |
| `sdk/README.md` | El manual del SDK, incluido en cada proyecto |
| `sdk/api.d.ts` | Los tipos de todas las llamadas, incluidos en cada proyecto |

## Cómo empezar

1. Crea el proyecto, como en [Crea tu primer plugin](primer-plugin.md#paso-1-crea-el-proyecto).

2. Abre la carpeta con tu agente y describe el plugin. Por ejemplo:

   ```text
   Lee README.md y sdk/README.md de este proyecto, y las reglas de
   https://github.com/rgment-dev/Tisty/blob/main/docs/plugins/es/reglas.md
   Quiero un plugin que muestre las tareas vencidas agrupadas por lista.
   Pide solo los permisos necesarios. Escribe las pruebas y ejecuta
   npm run check hasta que termine sin errores.
   ```

3. Instala el plugin en Tisty y pruébalo.

## Qué revisar antes de publicar

- **Permisos:** que el plugin use todos los que pide y que los motivos sean reales.
- **Descripción:** que diga lo que el plugin hace, sin agregar funciones que no existen.
- **Red:** que solo se conecte a los sitios necesarios.
- **Pruebas:** que comprueben el comportamiento, y no solo que el código se ejecute.
- **SDK:** que no haya cambios en `sdk/`.

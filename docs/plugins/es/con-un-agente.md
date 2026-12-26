# Crear un plugin con un agente de IA

Puedes crear un plugin con Claude Code, GitHub Copilot, Codex, Cursor u otro agente. Las [reglas](reglas.md) son las mismas, y el autor responde por el resultado.

## Documentación para agentes

Esta guía también está disponible en formatos que un agente lee directamente:

| Recurso | Contenido |
| :-- | :-- |
| [`llms.txt`](https://plugins.tisty.app/llms.txt) | El índice de la guía |
| [`llms-full.txt`](https://plugins.tisty.app/es/llms-full.txt) | La guía completa en un archivo |
| Cualquier página con `.md` al final | La misma página en Markdown |
| [`openrpc.json`](https://plugins.tisty.app/openrpc.json) | La especificación de la API en formato [OpenRPC](https://open-rpc.org) |

Cada página tiene además un botón para copiarla en Markdown.

## Cómo empezar

1. Crea el proyecto con la plantilla:

   ```sh
   npm create tisty-plugin mi-plugin
   ```

2. Abre la carpeta con tu agente y describe el plugin. Por ejemplo:

   ```text
   Lee https://plugins.tisty.app/es/llms-full.txt y el README de este proyecto.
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

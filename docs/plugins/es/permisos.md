# Permisos

Un permiso autoriza al plugin a leer datos o realizar una acción. El plugin declara los que necesita, y la persona decide cuáles autoriza. Puede retirarlos en cualquier momento.

## Cómo pedir un permiso

Declara cada permiso en `permissions`, dentro de `manifest.json`:

```json
"permissions": [
  {
    "id": "tasks.read",
    "required": true,
    "why": "Show your open tasks."
  },
  {
    "id": "network.fetch",
    "required": false,
    "hosts": ["api.example.com"],
    "why": "Get today's weather from api.example.com."
  }
]
```

| Campo | Descripción |
| :-- | :-- |
| `id` | El permiso que se pide. |
| `required` | Indica si el plugin lo necesita para funcionar. |
| `why` | El motivo, en un máximo de 200 caracteres. La persona lo lee antes de decidir. |

## Obligatorios y opcionales

| Tipo | Al instalar | Si la persona lo retira |
| :-- | :-- | :-- |
| **Obligatorio** | Sin él, el plugin no se instala. | El plugin queda en pausa. |
| **Opcional** | Aparece sin marcar. La persona elige si lo autoriza. | El plugin sigue funcionando, sin esa función. |

`docs.locked`, `notices.show` y `agents.sessions` solo se pueden pedir como opcionales.

Si una versión nueva pide otro permiso, el plugin queda en pausa hasta que la persona responda, aunque el permiso sea opcional.

## Niveles de riesgo

| Nivel | Qué permite | Ejemplos |
| :-- | :-- | :-- |
| **Mínimo** | Leer tareas y documentos, o agregar partes a la interfaz | `tasks.read`, `docs.read`, `ui.views` |
| **Medio** | Crear o modificar contenido, o copiar y guardar archivos | `tasks.write`, `docs.write`, `ui.save` |
| **Riesgoso** | Conectarse a internet, leer documentos reservados o recibir la captura rápida | `network.fetch`, `docs.private`, `ui.capture` |
| **Crítico** | Acceder a archivos fuera de Tisty, modificar los agentes o ejecutar programas | `linked.read`, `agents.write`, `processes.run` |

Para publicar en el directorio, un moderador aprueba la primera versión que pide un permiso riesgoso y todas las que piden uno crítico. Las [reglas](reglas.md#revisión) indican los demás casos. Si el plugin se instala desde una carpeta o un `.zip`, la persona los acepta uno por uno.

## Limitar el alcance

Algunos permisos llevan un campo que define su alcance. En unos es opcional y en otros es obligatorio.

| Campo | Limita el permiso a… | Permisos | Obligatorio |
| :-- | :-- | :-- | :-- |
| `list` | Una lista de tareas | `tasks.read`, `tasks.write`, `tasks.journal` | No |
| `folder` | Una carpeta de documentos | `docs.read`, `docs.write` | No |
| `hosts` | Los sitios indicados | `network.fetch` | Sí |
| `event` | Un tipo de cambio: `tasks`, `docs`, `links` o `sync` | `events.hear` | Sí |
| `kind` | Un tipo de documento | `docs.private`, `ui.sheets`, `ui.sheets-others` | Sí |

En `list` y `folder` se escribe un nombre propuesto, como `"folder": "Recetas"`, y la persona elige la lista o la carpeta real. Un alcance menor da más confianza a quien instala el plugin.

Para usar dos alcances del mismo permiso, declara el permiso dos veces. Por ejemplo, `events.hear` con `"event": "tasks"` y otra vez con `"event": "docs"`.

## Recomendaciones

- **Pide solo lo necesario.** `npm run check` rechaza un permiso que el plugin no usa.
- **Escribe un motivo concreto.** «Obtener el clima de hoy desde api.example.com», y no «Necesario para funcionar».
- **Usa permisos opcionales** para las funciones secundarias.
- **Contempla el rechazo.** Explica a la persona qué función no está disponible y por qué.

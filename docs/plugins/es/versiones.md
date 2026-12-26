# Versiones nuevas y retiro

## Publicar una versión nueva

1. Aumenta el número de versión en `manifest.json` y en `package.json`.
2. [Describe los cambios](#describir-los-cambios) en `CHANGELOG.md`.
3. Haz commit de los cambios en `main`, súbelos con `git push`, espera a que *Check* termine bien y crea la etiqueta, como en [Prepara tu plugin](preparar.md#paso-4-crea-la-versión).
4. En tu copia de Tisty, crea una rama desde la última versión de `main`:

   ```sh
   git fetch upstream main
   git switch --no-track -c chore/<id>-1.1.0 upstream/main
   ```

5. En `community-plugins/<cuenta>/<id>/`, copia el nuevo `manifest.json` y escribe el nuevo commit en `source.json`.
6. Haz commit y sube la rama:

   ```sh
   git add community-plugins
   git commit -m "chore(plugins): update <id> to 1.1.0"
   git push -u origin chore/<id>-1.1.0
   ```

7. Abre el pull request como en [Propón tu plugin](proponer.md#paso-4-abre-el-pull-request), con el mismo título del commit. En **Evidence**, muestra lo que cambió.

Una versión publicada no se puede modificar. Para corregir algo, publica otra.

## Describir los cambios

Desde la segunda versión, `CHANGELOG.md` debe tener una sección con el número de la versión:

```md
## 1.1.0

- Shows the tasks of the week, and no longer only those of today.
- Asks for `network.fetch`, to read the weather from api.example.com.
```

Incluye siempre:

- Cada permiso nuevo o con más alcance, y para qué se usa.
- Cada sitio nuevo al que se conecta.
- Cada función que cambia o desaparece.

Todo cambio de comportamiento debe estar en esta sección.

## Permisos nuevos

Si la versión pide un permiso nuevo, un moderador la aprueba antes de publicarla. En los equipos que ya tienen el plugin, este queda en pausa hasta que la persona responde.

## Cambiar de cuenta o de repositorio

- **Si tu cuenta cambia de nombre,** el plugin sigue en la misma carpeta. En la siguiente versión, escribe la dirección nueva en `repository`. Un moderador aprueba esa versión.
- **Si el plugin pasa a otro repositorio o a otra cuenta,** un moderador autoriza y aprueba esa versión.
- **Si propone la versión alguien que no es dueño del repositorio ni propuso la anterior,** un moderador también la autoriza y la aprueba.

## Retirar un plugin

Puedes pedir el retiro en cualquier momento. Abre un [issue](https://github.com/rgment-dev/Tisty/issues/new/choose) o escribe a <rgdevment@tisty.app> con `[PLUGIN]` en el asunto. El plugin deja de ofrecerse en un máximo de 7 días.

El retiro no elimina el plugin de los equipos que ya lo tienen. Las [reglas](reglas.md#retiro-de-un-plugin) explican los demás casos.

## Informar de un problema

Si un plugin causa daño o hace algo distinto de lo que dice, escribe a <rgdevment@tisty.app> con `[PLUGIN]` en el asunto. Incluye el nombre y la versión. No abras un issue público.

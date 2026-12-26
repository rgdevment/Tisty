# Propón tu plugin

Un plugin se propone con un pull request en el [repositorio de Tisty](https://github.com/rgment-dev/Tisty). Agrega dos archivos que indican qué plugin es y qué commit se debe compilar. El código permanece en tu repositorio.

**Requisitos**

- El plugin [preparado](preparar.md), con su versión etiquetada
- [Git](https://git-scm.com) y [GitHub CLI](https://cli.github.com) (`gh`)

En los comandos, reemplaza estos valores:

| Valor | Qué es |
| :-- | :-- |
| `<cuenta>` | La cuenta dueña del repositorio del plugin, en minúsculas |
| `<repositorio>` | El nombre de ese repositorio |
| `<id>` | El identificador del plugin |
| `<usuario>` | Tu usuario de GitHub, donde queda tu copia de Tisty |

## Paso 1: Obtén los datos de la versión

En la carpeta de tu plugin, ejecuta:

```sh
git rev-parse "v1.0.0^{commit}"
gh api repos/<cuenta>/<repositorio> --jq '.id, .owner.id'
```

El resultado son tres valores: el commit de la versión, el número del repositorio y el número de la cuenta.

## Paso 2: Prepara tu copia de Tisty

Fuera de la carpeta del plugin, ejecuta estos comandos. Crean una copia de Tisty en tu cuenta y descargan solo lo necesario:

```sh
gh repo fork rgment-dev/Tisty --clone --default-branch-only -- --filter=blob:none --sparse
cd Tisty
git sparse-checkout set community-plugins
git fetch upstream main
git switch --no-track -c chore/<id> upstream/main
```

La próxima vez solo necesitas los dos últimos comandos, con otro nombre de rama.

## Paso 3: Agrega los dos archivos

Crea la carpeta `community-plugins/<cuenta>/<id>/` con estos archivos:

- **`manifest.json`**: una copia exacta del que está en el commit de la versión.
- **`source.json`**: los tres valores del paso 1.

  ```json
  { "commit": "<40 caracteres>", "repositoryId": 123456789, "accountId": 1234567 }
  ```

No modifiques ningún otro archivo. Cada pull request es para un solo plugin.

## Paso 4: Abre el pull request

1. Guarda y sube los archivos:

   ```sh
   git add community-plugins
   git commit -m "chore(plugins): add <id> 1.0.0"
   git push -u origin chore/<id>
   ```

2. Abre esta dirección, con tu usuario de GitHub:

   ```text
   https://github.com/rgment-dev/Tisty/compare/main...<usuario>:chore/<id>?expand=1&template=plugin.md
   ```

3. Usa como título la misma línea del commit: `chore(plugins): add <id> 1.0.0`.
4. Completa la descripción. En **Evidence**, agrega imágenes o un video del plugin en funcionamiento.

## Paso 5: Acepta los términos

La primera vez, un bot pide aceptar los [términos para creadores de plugins](https://github.com/rgment-dev/Tisty/blob/main/PLUGIN_TERMS.md). Léelos y responde en un comentario:

```text
I have read the Plugin Creator Terms and I hereby sign them
```

Tu código sigue siendo tuyo. La aceptación vale para todos tus plugins.

Después comienza la [revisión](revision.md).

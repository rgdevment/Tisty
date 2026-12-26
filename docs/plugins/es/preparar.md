# Prepara tu plugin

Antes de publicar un plugin en el directorio de Tisty, completa su información, publica el código y prepara la primera versión. Necesitas una cuenta de GitHub y [GitHub CLI](https://cli.github.com) (`gh`) con la sesión iniciada.

## Paso 1: Completa la información

Las personas leen estos datos antes de instalar el plugin. Se definen en `manifest.json`, y sus [traducciones](idiomas.md#textos-del-manifiesto) van en `locales/`:

| Campo | Qué escribir | Máximo |
| :-- | :-- | :-- |
| `name` | El nombre del plugin | 60 caracteres |
| `description` | Qué hace, en una frase | 300 caracteres |
| `about` | Una explicación más completa. Es opcional. | 1000 caracteres |
| `categories` | Una o dos [categorías](manifiesto.md#categorías) | 2 |
| `keywords` | Palabras para la búsqueda. Es opcional. | 8 palabras |

Un ejemplo de descripción:

| Evita | Prefiere |
| :-- | :-- |
| El mejor plugin para organizar tu vida | Agrupa las tareas vencidas por lista y permite cambiar su fecha |
| Se conecta con tu calendario | Muestra los eventos de hoy de Google Calendar. Envía a Google la fecha consultada. |

## Paso 2: Escribe el README

El README se incluye en el plugin y en su repositorio. Explica qué hace el plugin, qué datos usa, a qué sitios se conecta y qué librerías incluye.

## Paso 3: Publica el repositorio

1. Escribe la dirección del repositorio en `repository`, dentro de `manifest.json`.
2. Haz commit de los cambios y crea un repositorio público en GitHub:

   ```sh
   git add .
   git commit -m "feat: first version"
   gh repo create mi-plugin --public --source . --push
   ```

La plantilla incluye un flujo de trabajo llamado *Check*, que ejecuta `npm run check` en Windows y macOS. Comprueba en la pestaña **Actions** que termine bien. No modifiques ese flujo: el directorio exige el de la plantilla.

## Paso 4: Crea la versión

1. Escribe el número de versión en `manifest.json` y en `package.json`. Debe ser el mismo.
2. Haz commit del cambio en `main`, súbelo con `git push` y espera a que *Check* termine bien.
3. Crea una etiqueta en ese mismo commit, con una `v` antes del número:

   ```sh
   git tag v1.0.0
   git push origin v1.0.0
   ```

No muevas una etiqueta que ya propusiste. Para corregir algo, crea una versión nueva.

## Lista de comprobación

- [ ] `npm run check` termina sin errores.
- [ ] Probaste el plugin en Tisty.
- [ ] La descripción dice qué hace y qué datos envía.
- [ ] Cada permiso tiene un motivo concreto.
- [ ] El repositorio es público y *Check* terminó bien en `main`.
- [ ] La etiqueta está en el commit que pasó *Check*.
- [ ] Tienes imágenes o un video del plugin en funcionamiento, sin datos personales.

El siguiente paso es [proponer el plugin](proponer.md).

# Mantener el plugin al día

La API y Tisty comparten la versión principal. Un plugin creado para la API 1.0 funciona en Tisty 1.61 y en todas las versiones 1 posteriores.

## Compatibilidad

El manifiesto indica dos versiones:

| Campo | Significado |
| :-- | :-- |
| `api` | La versión de la API para la que se escribió el plugin |
| `tisty` | La primera versión de Tisty en la que funciona, como `>=1.61.0` |

Dentro de una misma versión principal, no se elimina ni se restringe ninguna llamada. Lo que dejará de existir en la siguiente se anuncia antes: `npm run check` lo indica y dice qué usar en su lugar.

## Actualizar el SDK

La carpeta `sdk/` es de Tisty. Para obtener la última versión publicada:

```sh
npm run update
npm run check
```

Revisa los cambios antes de guardarlos en Git.

No modifiques los archivos de `sdk/`, porque la revisión del directorio rechaza un SDK modificado:

- Para agregar una función, crea un archivo en `src/` que la use.
- Para cambiar un estilo, escríbelo en tu propia hoja de estilos.

Si ya modificaste un archivo, la actualización se detiene. `npm run update -- --anyway` reemplaza esos archivos y descarta tus cambios.

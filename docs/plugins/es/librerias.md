# Librerías

Usa una librería solo si resuelve algo que no conviene escribir de nuevo, y explica el motivo en el README. Cada librería aumenta el tamaño del plugin y lo que hay que revisar.

## Agregar una librería

1. Instálala como dependencia:

   ```sh
   npm install d3-force
   ```

2. Declárala en `bundles`, dentro de `manifest.json`, con su versión exacta y su licencia. Declara también sus dependencias:

   ```json
   "bundles": [
     { "name": "d3-force", "version": "3.0.0", "license": "ISC" }
   ]
   ```

3. Agrega el permiso `libraries.bundled`, con `"required": true`.

Al compilar, las licencias se copian en `NOTICES.txt`. El paquete comprimido puede pesar 2 MB como máximo.

## Licencias admitidas

- MIT, ISC, BSD-2-Clause y BSD-3-Clause
- Apache-2.0 y MPL-2.0
- LGPL-3.0, GPL-3.0 y AGPL-3.0

MIT, ISC, BSD-2-Clause y BSD-3-Clause también se admiten con los [AI Reciprocity Terms](https://rgment.dev/art). Si tu librería usa otra licencia compatible, pide que se agregue en los [issues de Tisty](https://github.com/rgment-dev/Tisty/issues).

La licencia del plugin también debe estar en esta lista. Indica la misma en `manifest.json`, `package.json` y `LICENSE`.

## Código copiado

Si copias código o iconos de otro proyecto, agrega su licencia en un archivo junto al manifiesto, como `icons-notice.txt`.

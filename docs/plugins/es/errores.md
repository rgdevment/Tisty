# Errores y límites

Cuando Tisty rechaza una llamada, el SDK lanza un error `Refused`. Su propiedad `why` tiene uno de estos valores. [Comunicación con Tisty](comunicacion.md#manejar-un-error) explica cómo manejarlos.

## Motivos de rechazo

<!-- reference:errors -->

La tabla se muestra en la guía web. En el repositorio, los motivos están en [`errors.json`](https://github.com/rgment-dev/Tisty/blob/main/docs/plugins/reference/es/errors.json) y sus códigos, en [`rules.json`](https://github.com/rgment-dev/Tisty/blob/main/npm/create-plugin/template/sdk/rules.json).

## Límites generales

Estos límites se aplican a todo el plugin. Algunas llamadas tienen además los suyos, indicados en su ficha.

| Límite | Valor |
| :-- | :-- |
| Tamaño de un mensaje | 1 000 000 de caracteres |
| Llamadas en curso al mismo tiempo | 32 |
| Mensajes por segundo | 200 |

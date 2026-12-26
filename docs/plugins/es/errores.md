# Errores y límites

Cuando Tisty rechaza una llamada, el SDK lanza un error `Refused`. Su propiedad `why` tiene uno de estos valores. [Comunicación con Tisty](comunicacion.md#manejar-un-error) explica cómo manejarlos.

## Motivos de rechazo

<!-- reference:errors -->

## Límites generales

Estos límites se aplican a todo el plugin. Algunas llamadas tienen además los suyos, indicados en su ficha.

| Límite | Valor |
| :-- | :-- |
| Tamaño de un mensaje | 1 000 000 de caracteres |
| Llamadas en curso al mismo tiempo | 32 |
| Mensajes por segundo | 200 |

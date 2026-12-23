# Páginas, saltos de página y PDF

## Un documento con páginas

Un año de actas. Un libro por capítulos. La vida de un perro contada año a año.
Eso no cabe en una sola hoja. Tampoco en una carpeta de papeles sueltos que nada ata.

Una **página** es un documento como cualquier otro, con una sola diferencia: dice de qué documento es.
Es el mismo archivo `.md` en el disco y tiene la misma salida.
Hay un nivel y no más: una página no tiene páginas.
Bajo la página de una tarea no se puede colgar nada, y la página de una tarea no se puede colgar bajo un documento.

### Agregar una página

**Si la página es nueva**

1. Escribe `/` donde quieras que empiece ese capítulo.
2. Elige **Una página nueva**.

**Si la página ya está escrita**

1. Escribe `/` donde quieras que empiece ese capítulo.
2. Abre **Página o documento**.
3. Elige **Una página que ya existe**.

La página queda nombrada ahí mismo.
Se dibuja como una tarjeta con su título, sus primeras palabras y su lugar en el libro.

**Desde el árbol**

Suelta un documento encima de otro. Se vuelve página suya.

> [!IMPORTANT]
> El orden en que las páginas están nombradas en el texto es el orden en que van: en el árbol, en la exportación y al imprimir.
> Para mover un capítulo, abre **Páginas**, bajo la hoja. Luego:
>
> - usa las flechas de su fila;
> - o presiona `Alt` y una flecha sobre la fila;
> - o corta y pega su bloque.

### El índice

1. Bajo la hoja del documento, busca la fila **Páginas**.
2. Un clic la abre y muestra el índice.
3. Arriba ves las páginas que el texto nombra, numeradas.
4. Tras una raya ves las que el texto no nombra.
5. Cada una de esas tiene **Ponerla en el texto**, para darle su lugar.

**Dentro de una página**

- Arriba ves de qué documento es y en qué lugar va.
- Tienes flechas a sus hermanas.
- Abajo tienes el paso a la siguiente.

**Un enlace no es lo mismo que una tarjeta**

Un enlace a una página en medio de un párrafo la señala sin darle lugar.
Es como una nota al pie: señala un capítulo sin serlo.
Una página de la que solo hablaste así espera bajo la raya. Ahí sigue hasta que le pongas su tarjeta.

### Archivar una página

1. Haz clic con el botón derecho en la página.
2. Elige **Archivar**. Se archiva sola, sin el resto.

La página no deja su documento. Se queda donde vive, atenuada y con el icono del archivo.
Se lee, pero no se escribe.

**Si archivas el documento entero**

Todas las páginas se van con él.
Si lo desarchivas, cada una vuelve como estaba. La que habías apartado tú sigue apartada.

## Salto de página

**Para ver el documento en hojas**

1. En el panel del documento, enciende **Hojas**.
2. Elige su papel: **A4**, **Carta** u **Oficio** (de 216 × 330 mm).
3. Si las quieres apaisadas, enciende **Horizontal**. Si no, van verticales.

Una hoja que se llena pasa sola a la siguiente. En pantalla, igual que en papel.

- Un documento que ya pedía **Tabloide** lo conserva.
- Las hojas vienen apagadas hasta que las enciendes.
- Al apagarlas, el papel sigue elegido, y su PDF sale en él.
- Lo que eliges viaja con el archivo en sus [propiedades](https://markdown.tisty.app/es/propiedades).
- En un documento que solo se lee, **Hojas** no aparece. El papel que elijas ahí cambia solo cómo lo ves y su PDF. El archivo queda como estaba.

**Para cortar la hoja tú**

1. Mientras escribes, presiona `Ctrl`/`⌘` + `Enter`.
2. Queda una raya sola en su línea (`---`).

Esa raya corta siempre la hoja, con hojas o sin ellas.
Con hojas encendidas, se marca como **Salto de página**.

Cómo se escribe, y qué entra como uno desde LaTeX, Word o una página web, está en la [guía de Markdown](https://markdown.tisty.app/es/saltos-de-pagina).

## Diseños de documento

La receta que cocinas y el acta de una reunión no tienen por qué verse iguales.
Un diseño cambia cómo se ve ese documento, sin tocar ni una palabra.

1. Abre el panel del documento.
2. Bajo el papel, busca la fila de líneas de color. Cada línea es un diseño.
3. Para leer su nombre, deja el puntero sobre una, o llega con `Tab`.
4. La más gruesa es la que lleva el documento.
5. Presiona otra para cambiarlo.

| Diseño | Cómo se ve |
| --- | --- |
| **Predeterminado** | El que trae todo documento al nacer |
| **Bosque** | Verdes, con una línea bajo el título |
| **Coral** | Cálido, con una barra bajo el título |
| **Fiordo** | Azules y grises |
| **Violeta** | Violetas, con una barra bajo el título |
| **Propio** | Fondo, títulos, cuerpo y letra, a tu gusto |

Cada uno tiene sus colores claros y los oscuros, y sigue a la ventana.
Sirve con hojas o sin ellas.
Cambia la letra, el título, los encabezados y la cabecera de las tablas. Los diagramas conservan sus colores.

**Un ejemplo**

1. Abre **Vacunas de Rina**.
2. Presiona la línea de **Bosque**.
3. Pon la ventana en oscuro. El papel queda verde oscuro y los títulos, verde claro.
4. Presiona **Predeterminado**, la primera. Vuelve a como estaba.

**Para armar el tuyo: Propio**

1. En el panel, presiona su línea, la última.
2. Elige un fondo.
3. Elige el color de los títulos y el del cuerpo.
4. Elige una de nueve letras.

Por ejemplo, **Arena**, **Vino**, **Café** y **Lora** para un recetario.
Cada color trae su claro y su oscuro. Cualquiera de ellos se lee bien con los demás.
Los tamaños no cambian.
Las letras vienen con Tisty, así que no se descarga nada.

**Lo que conviene saber**

- **Desde el texto:** un enlace a `tisty:design/coral`, o a cualquiera de los otros, le pone ese diseño al documento al presionarlo. La guía inicial los trae para probar. `tisty:design/tisty` vuelve.
- **Las notas, el código, los diagramas y los widgets** conservan sus colores en todos los diseños.
- **En papel y en el PDF** sale con los colores claros sobre papel blanco. También desde una ventana en oscuro.
- **Con páginas**, un documento lleva un solo diseño y sus páginas también lo llevan: en pantalla, impresas y compartidas. Se elige en el documento. En una página no hay nada que elegir.
- **En varios idiomas**, el diseño es el mismo en todos. Elegir uno, o unir un idioma, se lo pone a los demás. Una propiedad tuya llamada `design` queda como la escribiste.
- **En su propia ventana**, la que solo lee, la hoja también lleva el diseño. Ahí no hay nada que elegir.
- **En el archivo** es una línea de sus [propiedades](https://markdown.tisty.app/es/propiedades): `design: bosque` o `design: own/arena/vino/cafe/lora`.
  - Con la primera línea del panel, **Predeterminado**, no hay ninguna.
  - Un nombre que Tisty no conoce queda escrito, y el documento se ve como **Predeterminado**.
  - Si un documento tuyo ya tenía una propiedad propia con uno de esos cuatro nombres, como `design: coral`, ahora surte efecto. Para quitarlo, presiona la primera línea del panel o ponle otro nombre a la propiedad.
  - Una propiedad tuya con cualquier otro valor queda como está, hasta que elijas otro diseño en ese documento.

## El PDF propio de Tisty

Tisty hace su propio PDF y te lo muestra antes de exportarlo.

1. En el panel del documento, abre **Exportar**.
2. **Vista previa del PDF** te lo muestra.
3. **Exportar a PDF…** lo guarda.

**Lo que lleva el PDF**

- Papel **A4**, **Carta** u **Oficio**, en vertical u horizontal.
- Sus propios márgenes.
- [La fecha del documento](Documentos#la-fecha-del-documento) bajo su título, sin la hora de edición, salvo con **Hojas** encendido.
- Sus imágenes van dentro. Cualquier otro adjunto queda nombrado donde está.
- Si quieres, **Portada con autor, versión y fechas**: una primera página con el título, quién lo escribió, su versión y cuándo se creó y se escribió por última vez. Un PDF sale de Tisty para siempre, así que lo que va dentro lo decides tú.
- Si quieres, **Pie discreto «Generado con Tisty»**: una línea pequeña en gris, al final, que enlaza al sitio de Tisty.
- La página con todo lo que dibuja en pantalla: el color del código, los avisos, los diagramas, los widgets, las fórmulas y los iconos.
- La letra que tiene con **Hojas** encendido.

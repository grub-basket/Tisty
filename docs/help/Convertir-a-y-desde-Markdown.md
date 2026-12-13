# Convertir a y desde Markdown

Tisty convierte a Markdown lo que traes de Word, HTML, Google Docs, texto enriquecido, texto plano y notas de Obsidian.
También convierte Markdown a Word, HTML, PDF y Markdown estándar.
No hay que instalar ningún conversor.
Todo lo que entra termina en [Markdown de Tisty](https://markdown.tisty.app/es/), y todo lo que sale parte de él.
El archivo que traes no se toca.

## De Word a Markdown (`.docx` a `.md`)

Tienes dos caminos:

- En el árbol, usa **Importar un documento** y elige el `.docx`.
- O copia desde Word y pega en un documento.

**Lo que entra**

- Los títulos, listas, tablas, enlaces, colores e imágenes.
- Un color pasa al rotulador más cercano de la paleta.
- Las imágenes entran como adjuntos.
- Las líneas en una letra de máquina, como Courier o Consolas, entran como código.
- Un `.docx` que exportó Tisty trae de vuelta su fecha: la línea bajo el título vuelve a las propiedades como `date:`.

## De HTML a Markdown

Tienes dos caminos:

- Importa una página `.html` o `.htm`.
- O pega lo que copiaste de una página web o de un correo.

Se conservan los títulos, listas, negritas, enlaces, tablas y palabras de color.
Lo que el HTML dice y Markdown no sabe decir pasa a Markdown o a texto.
Una página que exportó Tisty trae de vuelta su fecha como `date:`, igual que un `.docx`.

## De Google Docs a Markdown

1. Copia desde Google Docs.
2. Pega en un documento.

Entra como una página web: títulos, listas, enlaces, tablas y colores.

## De texto enriquecido a Markdown

Copias texto con su formato, de una página web, un correo o un procesador de texto.
Al pegarlo, conserva sus títulos, listas, negritas, enlaces, tablas y palabras de color.
Un color pasa al rotulador más cercano de la paleta.

**Si son filas de una planilla**

Las filas copiadas de Excel, Numbers o Google Sheets, o un CSV, entran como tabla.

## De texto plano a Markdown

Importa un archivo `.txt`, o pega.

- Una tabla que una terminal dibujó con líneas (`┌─┬─┐`) pasa a ser una tabla de Markdown.
- Las líneas que se leen como código, copiadas de un editor de código o de una terminal, entran como bloque de código.
- Salvo que el cursor ya esté dentro de un bloque de código.

## De Obsidian a Markdown

Importa la nota. Sus formas propias pasan a las estándar:

- Sus avisos pasan al más cercano de los cinco tipos, sin plegado.
- Los `%%comentarios%%` pasan a `<!-- -->`.
- `![[archivo]]` pasa a una imagen o un enlace al archivo.
- Una nota nombrada por su título (`[[Plan]]`, `[[Plan|el plan]]`, `![[Plan]]`) pasa a un enlace o una tarjeta al documento de aquí que lleva ese título.
- El front matter, las notas al pie y todo lo demás que el lenguaje acepta queda tal como venía.

**Si ningún documento lleva ese título, o lo llevan varios**

Queda como referencia con su nombre, y Tisty te lo dice.
Importa primero la otra nota: así sus enlaces la encuentran.

## Lo que entra con él

**Imágenes y archivos**

El documento nombra imágenes y archivos que están a su lado, en su misma carpeta o en una de más adentro.

- Entran con él y quedan guardados en Tisty.
- El texto apunta a esas copias.
- Uno que no está, o que queda fuera de esa carpeta, se queda como texto.
- Tisty te dice cuántos no se pudieron traer.

**Otras notas**

Otra nota que enlaza no se copia como archivo.

- Si un documento de aquí ya lleva su título, queda enlazada.
- Si no, su nombre queda como referencia, y Tisty te recuerda importarla por separado.

**Enlaces de afuera**

Un enlace a una página web, un correo u otra app (`tel:`, `obsidian://`…) sigue siendo enlace.

**Lo que Markdown de Tisty no tiene**

Lo que no tiene palabra en Markdown de Tisty se convierte al entrar.
Da igual si viene de un archivo tuyo más antiguo, de una importación o de un agente que escribe en Markdown corriente.
La [guía](https://markdown.tisty.app/es/lo-que-queda-fuera-del-lenguaje) lo detalla.

## De Markdown a Word (`.md` a `.docx`)

1. Abre el menú del documento.
2. Elige **Exportar** y luego **Exportar como Word…**.

Hace un `.docx` con sus títulos, listas, tablas, enlaces, rotuladores e imágenes dentro.
El código va en Consolas, para que vuelva a entrar como código si lo importas de nuevo.
Cada página y cada salto de página empieza una hoja nueva.
Bajo el título va [la fecha del documento](Documentos#la-fecha-del-documento), salvo con **Hojas** activado.

## De Markdown a HTML

En el menú del documento, elige **Exportar** y luego **Exportar como HTML…**.
Hace una sola página web que viaja sola: el documento y sus páginas en orden, con el aspecto de la página y sus imágenes dentro.
Bajo el título va la fecha del documento, salvo con **Hojas** activado.

## De Markdown a PDF

Tisty imprime su propio PDF, con sus páginas, saltos de página y tamaño de papel.
Mira [Páginas y PDF](Páginas-y-PDF#el-pdf-propio-de-tisty).

## De Markdown a Markdown estándar

**Para copiarlo**

En el menú del documento, elige **Copiar** y luego **Copiar como Markdown**.
Te da Markdown estándar, como lo leen GitHub y CommonMark, listo para cualquier otro editor.

**Para guardarlo como archivos**

En el menú del documento, elige **Exportar** y luego **Exportar como Markdown…**.
Hace lo mismo, como archivos en una carpeta, con sus páginas y adjuntos al lado.

**Lo que cambia al salir**

- Las formas propias de Tisty pasan a las estándar: `:::tip` pasa a `> [!TIP]` y `:::details` a `<details>`.
- Un salto de línea simple sigue siendo salto.
- Un enlace a otro documento queda como su texto. Al exportar, un enlace a una página del mismo documento apunta al archivo de esa página.
- Todas las etiquetas del documento, las de `tags:` y los `#hashtags`, quedan en el front matter.

Más formas de sacar documentos, como un `.tistyx` para otro Tisty, están en [Documentos](Documentos#sacar-documentos).

# El editor Markdown

Un documento en Tisty es texto tuyo.
Se guarda como un archivo `.md` normal: lo escribes aquí y lo puedes leer con cualquier otro programa.
Si mañana borras Tisty, tus documentos siguen abriéndose en cualquier editor de texto, en GitHub o en otra app de notas.

## Escribir donde lees

Escribes sobre la misma página que lees, la que dibuja Tisty.
No hay un modo de edición aparte ni bloques que se abren.

**Haz clic donde quieras y escribe**

1. Haz clic en cualquier parte de la página. El cursor queda donde hiciste clic.
2. Escribe.

La página se vuelve a dibujar mientras escribes, igual a como se lee, se imprime y se comparte.
Lo que escribes se guarda sobre la marcha.

**Las marcas no se ven**

La negrita se ve en negrita y un título se ve como título.
El Markdown sigue debajo. La vista **Markdown** lo muestra tal cual.

**Si conoces Markdown, también puedes escribirlo**

Las marcas que tecleas se vuelven lo que dicen:

- `#` y un espacio al empezar una línea la hacen título.
- `[ ]` y un espacio la hacen casilla.

En la página de una tarea el `#` queda como texto, porque ahí cada título es una sección.

**La primera línea es el título**

No hay que ponerle nombre en ninguna parte.
Lo que escribas arriba es como se llama.

**Enter y `Shift` + `Enter`**

- Enter empieza un párrafo nuevo.
- `Shift` + `Enter` solo salta de línea.
- En una lista, Enter empieza otro elemento del mismo tipo.
- En una cita, con Enter la cita sigue.
- En el código, Enter salta de línea.
- Un título no lleva saltos de línea. Ahí `Shift` + `Enter` empieza un párrafo, como Enter.
- Enter en un elemento vacío sale de la lista. Si estaba dentro de otro, sube un nivel.
- Enter en una línea de cita vacía sale de la cita.
- Enter al inicio de un bloque abre una línea encima de él.

**`Tab` y `Shift` + `Tab` en una lista**

- `Tab` mete un elemento de la lista bajo el de arriba.
- `Shift` + `Tab` lo saca.
- En el código, `Tab` sangra con dos espacios.

**`Retroceso` al inicio de un elemento**

1. La primera vez quita su casilla.
2. Después quita su viñeta o su número, y la línea queda como texto.

Los elementos que tenía debajo suben un nivel y siguen como lista bajo ese texto.
Al inicio de un título o de una cita, `Retroceso` quita el `#` o el `>`. La línea también queda como texto.
La primera línea sigue siendo el título.

**Marca una casilla con un clic**

También la de una nota adhesiva.
Una nota adhesiva se escribe por dentro y se arrastra desde su papel, su cinta o su chinche.

**Un clic sobre una imagen o un diagrama lo abre en grande**

Ahí puedes acercarlo, moverlo y pasar al siguiente.

**Para quitar una imagen o un archivo de la página**

Un archivo que se ve en la página es, por ejemplo, un PDF, un audio o un video.

- Presiona `Supr` justo antes, o `Retroceso` justo después.
- O haz clic derecho y elige **Eliminar imagen** o **Quitar de la página**.

Si iba solo en su línea, la línea se va con él.

**Un diagrama**

- Al pasar el puntero trae su propia barra: **Exportar** y **Abrir en la ventana de diagramas**.
- Un clic abre su código justo bajo el dibujo, y el dibujo sigue lo que escribes. `Esc` lo cierra y deja el bloque elegido. Lo que cambiaste es un solo paso de deshacer.
- Un doble clic lo abre en la [[ventana de diagramas|Diagramas]].
- Con el teclado: ↑ o ↓ lo eligen al pasar, y `Enter` abre su código.

**Un widget**

- **Ver código** lo abre en su [[ventana|Widgets-en-documentos]], con el código al lado de lo que dibuja.
- También trae **Abrir aparte**.

**Una fórmula**

- La que va en su propio bloque abre su código justo debajo, con un clic o su **Ver código**, como un diagrama. `Esc` lo cierra, y lo que cambiaste es un solo paso de deshacer.
- La que va dentro de una línea se abre en esa misma ventana, con un clic. Lo que escribes se dibuja al lado y se guarda en su lugar.
**Editar**, en las propiedades del panel, las abre igual.

**El código se escribe tal cual**

- Dentro de un bloque de código no hay formatos ni corrector.
- La `/` es solo una barra.
- Sus líneas van numeradas al lado del texto, no dentro. Así, copiar se lleva el código y nada más.
- La etiqueta de su esquina, como «rust» o «yaml», abre la lista de lenguajes. Ahí eliges con qué colores se dibuja.

**Para abrir un bloque de código escribiendo**

1. Escribe `` ``` `` al empezar una línea. Se abre un bloque de código que se cierra solo.
2. En su primera línea, escribe el nombre de un lenguaje, como `rust`.
3. Presiona Enter. Ese pasa a ser su lenguaje.

**Un salto de página no se escribe ni se mueve**

- Para quitarlo, presiona `Retroceso` al inicio del bloque que lo sigue, o `Supr` al final del que lo precede. El resto queda como estaba.
- Lo que escribes justo después de él empieza en una línea nueva debajo.

**Una tabla, un diagrama, un widget, una fórmula, una sección plegable, una nota adhesiva o una tarjeta sola en su línea se va entera**

- Para quitarla, presiona `Retroceso` al inicio del bloque que la sigue, o `Supr` al final del que la precede.
- **Deshacer** la devuelve.
- Una imagen o un archivo solo en su línea también se va con esas mismas teclas.

**Un código y un aviso**

Tienen palabras propias, así que esas teclas no los tocan.
Para quitarlos, usa **Borrar bloque**, en su asa (**Borrar aviso** en un aviso).
Dentro de una lista, `Supr` al final de la línea de un ítem no toca una tabla, un código, un diagrama o un aviso que siga dentro del ítem.

**Deshacer y rehacer**

- `Ctrl`/`⌘` + `Z` deshace.
- `Ctrl`/`⌘` + `Shift` + `Z`, o `Ctrl`/`⌘` + `Y`, rehace.
- Solo actúan en el documento que tienes delante.
- Lo que escribes se deshace un tramo corto a la vez: hasta un punto o unas cinco palabras. Una pausa o un Enter también empiezan otro paso.
- Cuando la página convirtió lo que escribiste en otra cosa, como `## ` en un título, el primer `Ctrl`/`⌘` + `Z` te devuelve las teclas tal como las escribiste.
- Cuando un paso se lleva buena parte del documento, una línea bajo la página lo dice y ofrece **Deshacer** y **Ver el historial**.
- Lo que escribiste en la vista Markdown se deshace de una vez al volver.

**Copiar y cortar**

`Ctrl`/`⌘` + `C` y `Ctrl`/`⌘` + `X` copian y cortan las palabras elegidas, como el clic derecho.
También copian y cortan los bloques elegidos con `Esc`, y `Ctrl`/`⌘` + `D` los duplica justo debajo.

- Otra app las recibe con su formato, o como palabras simples, sin las marcas dentro de la línea, como las comillas invertidas del código; una lista conserva sus guiones y números, y un diagrama o un widget va como su código, en su bloque `mermaid` o `widget`.
- Al pegarlas en un documento de Tisty quedan igual, con sus marcas.

**Los espacios y las líneas en blanco quedan como los escribes**

También varios seguidos.

**Arrastra las palabras elegidas**

1. Elige unas palabras.
2. Arrástralas a otro lugar de la página. Una línea muestra dónde caen.
3. Suéltalas. Se mueven ahí.

`Ctrl`/`⌘` + `Z` las devuelve.

## La barra de formato

1. Elige unas palabras.
2. Encima aparece una barra pequeña con:
   - **Negrita**, **cursiva**, **subrayado**, **tachado**, **código** y **enlace**.
   - **Cuatro rotuladores**: amarillo, verde, azul y rosa.
3. Presiona un formato. Envuelve las palabras elegidas.

- Si las palabras cruzan varias líneas, cada una lleva el suyo.
- Si lo presionas sobre palabras que ya lo tienen, se lo quita.
- Dentro del código la barra no aparece.

**Para poner un enlace**

1. Presiona **Enlace**.
2. Escribe la dirección en el campo que aparece. `Esc` lo cancela.

- Una dirección como `tisty.app` recibe su `https://`.
- Sin palabras elegidas, la dirección queda como sus palabras.
- Sobre un enlace ya escrito, `Ctrl`/`⌘` + `K` muestra su dirección para cambiarla, sin tocar sus palabras.
- Un clic en un enlace pone el cursor en sus palabras. `Ctrl`/`⌘` + clic lo abre.

**Sin nada elegido**

1. Presiona el atajo de un formato.
2. El formato empieza con la próxima tecla: lo que escribes ya sale en negrita o en cursiva.
3. Vuelve a presionarlo para salir de él.

Un espacio al final de las palabras también queda fuera.

**Los atajos**

- `Ctrl`/`⌘` + `B`, `I` y `U`: la negrita, la cursiva y el subrayado.
- `Ctrl`/`⌘` + `Shift` + `X`: el tachado.
- `Ctrl`/`⌘` + `Shift` + `C`: el código.
- `Ctrl`/`⌘` + `K`: un enlace.

**El botón derecho en la página**

- Sobre una palabra mal escrita, ofrece las palabras del corrector del sistema, con **Agregar «…» al diccionario**.
- También ofrece **Pegar** y **Pegar sin formato**.
- Sobre palabras elegidas, además: **Cortar**, **Copiar** y los mismos formatos.
- Sin nada elegido: **Insertar** y las acciones del bloque donde está.

## El menú `/`

**Para abrirlo**

1. Escribe `/` al empezar una línea, en una línea en blanco o después de un espacio.
2. Sale el menú de lo que cabe.

Dentro de una palabra o de un código, la `/` es solo una barra.
`Ctrl`/`⌘` + `/` lo abre en cualquier punto. También lo abre el **+** que espera junto a un bloque.

**Para elegir**

1. Sigue escribiendo para filtrar.
2. Muévete con ↑ ↓.
3. Presiona Enter para agregarlo.

Esc lo cierra. Si lo cierras sin elegir, la `/` queda escrita.

**Lo que trae**

Arriba tiene un buscador y los bloques más usados como accesos.
Una fila con una lista propia la abre con →.
Viene en cuatro grupos:

- **Texto**: párrafo, títulos, cita y **Aviso**. **Aviso** trae los cinco avisos: Nota, Consejo, Importante, Aviso y Cuidado, y la nota adhesiva de Idea.
- **Listas**: viñetas, números y etapas.
- **Insertar**:
  - una tabla, que se abre en su primer título;
  - **Imagen o archivo**;
  - un bloque de código;
  - **Diagrama**: un diagrama nuevo, que abre la [[ventana de diagramas|Diagramas]], una copia de un diagrama existente o un bloque Mermaid como texto;
  - una fórmula;
  - un widget;
  - una **sección plegable**, un título que pliega lo que tiene debajo;
  - un salto de página.

  La fórmula, el widget y el bloque Mermaid llegan con un ejemplo ya dibujado. Lo que escribas después sigue en un renglón debajo.

- **Enlazar**:
  - una página nueva;
  - **Página o documento**: otro documento, un documento nuevo o una página que ya existe, dibujados como tarjeta;
  - **Tarea**;
  - **Etapa de la tarea**;
  - un icono, buscado por lo que dibuja.

  Escribe parte del nombre de un documento, y Enter toma el primero que aparece.

## Mover bloques

**El asa**

1. Pasa el puntero junto a un bloque. Aparece un asa a su izquierda.
2. Arrástrala para llevar el bloque a otro lugar.

- Un título se lleva su sección entera.
- Cerca del borde de arriba o de abajo, la página se desplaza sola.
- En una hoja demasiado angosta para dejar margen, el asa y el **+** no aparecen. `Ctrl`/`⌘` + `/` y `Alt` + ↑ ↓ (`Ctrl` + `Alt` en un Mac) siguen sirviendo.

**Su menú**

Haz clic en el asa. Ofrece **Subir bloque**, **Bajar bloque**, **Duplicar bloque** y **Borrar bloque**.
En un título, las cuatro actúan sobre su sección entera, como al arrastrarlo.
**Borrar bloque** se lleva todo lo que hay bajo él, hasta el próximo título de su nivel o de uno más alto.

En un aviso el menú también ofrece **Tipo de aviso** y **Quitar el aviso y dejar el texto**, y **Borrar bloque** se llama ahí **Borrar aviso**.

Para quitar solo el título:

1. Elígelo con `Esc`.
2. Presiona `Supr`.

**El teclado**

`Alt` + ↑ ↓ (`Ctrl` + `Alt` en un Mac) sube o baja el bloque donde está el cursor, o el elemento de la lista donde está.

**Elegir bloques enteros**

1. `Esc` elige el bloque donde está el cursor; en una lista, el elemento, y otro `Esc` la lista entera.
2. `Shift` + ↑ ↓ suma los de arriba o de abajo.

Con los bloques elegidos:

- `Supr` o `Retroceso` los borran.
- `Alt` + ↑ ↓ (`Ctrl` + `Alt` en un Mac) los mueve juntos.
- `Ctrl`/`⌘` + `C` o `X` los copia o los corta.

`Esc` otra vez (con el bloque entero ya elegido), un clic o cualquier otra tecla los sueltan.

## Enriquecido y Markdown

Un documento se ve de dos maneras. Las dos escriben el mismo archivo.

- **Enriquecido** es la página dibujada, la que se lee, se imprime y se comparte. Ahí se escribe casi todo.
- **Markdown** muestra el texto tal como está guardado, con todas sus marcas a la vista: los `**`, el `#`, el `>`, las rayas de una tabla.

La vista Markdown sirve para:

- los cambios que cruzan varios bloques;
- escribir un diagrama como texto;
- cambiar las letras de un código en línea o de una etiqueta. En la página son una sola pieza donde el cursor no entra.

**Para cambiar entre las dos**

- Usa el **⋯** a la derecha del título, o `Ctrl`/`⌘` + `E`.
- El **⋯** se va con el texto al bajar.
- Con **Hojas** encendidas, o en un documento de Agentes, está en la barra de arriba.
- En una tarea, **Ver Markdown** en su columna hace lo mismo. **Ver enriquecido** vuelve.

**En la vista Markdown**

- **El menú `/`, los atajos y las etiquetas** funcionan igual que en la página. La diferencia: un bloque se mueve con `Alt` + ↑ ↓ también en un Mac, como una línea en un editor de código.
- La barra trae además el tipo de línea, **Tabla** y **Diagrama**.
- El botón derecho ofrece **Elegir bloque**, **Duplicar bloque**, subirlo, bajarlo y borrarlo.
- **Un elemento vacío termina la lista.** Enter en una viñeta, un número o una casilla vacíos sale de la lista con una línea en blanco.
- **Retroceso justo después de la marca de una línea** (el `#` de un título, una viñeta, el `>` de una cita) vuelve la línea a texto.

## Mientras escribes

**Las etiquetas se ofrecen después de `#`**

Las que ya usas aparecen bajo el cursor. Así una etiqueta nunca se escribe de dos maneras.

1. Escribe `#`.
2. Elige una con ↑ ↓.
3. Presiona Tab o Enter para escribirla.

Esc cierra la lista. Enter sin elegir sigue empezando un párrafo.

**Enlaza un documento**

Escribe `[` dos veces para ver tus documentos. Tras el nombre de uno, `#` ofrece sus títulos. Mira [[Enlazar documentos|Enlazar-documentos]].

**Adjunta un archivo**

Haz una de estas cosas:

- Arrástralo a la página.
- Pégalo. También sirve una captura en el portapapeles.
- Elige **Imagen o archivo** en el menú `/`.

Queda en su propia línea, después del bloque donde lo sueltas o del bloque donde está el cursor.
Se guarda dentro de Tisty con el documento.
No queda como un enlace a una ruta de tu disco, que se rompe cuando mueves el archivo.
Un archivo puede pesar hasta 650 MB.

**Pega con su formato**

Lo que copias de una página web, un correo o un procesador de texto conserva sus títulos, listas, negritas, enlaces, tablas y palabras de color.
Queda escrito en el Markdown de Tisty. Un color pasa al rotulador más cercano de la paleta.

- Un bloque pegado, como una lista o un título, empieza en su propia línea.
- Dentro de una cita, sigue en la cita.

**El texto plano también conserva su forma**

- Una tabla que una terminal dibujó con líneas (`┌ │ ├`) pasa a ser una tabla.
- Las líneas que se leen como código, copiadas de un editor de código o de una terminal, entran como bloque de código.
- Esto último no pasa si el cursor ya está dentro de un bloque de código.
- Una línea que empieza con `#`, `-`, `1.` o `>` pasa a ser título, lista o cita. Una línea bajo la página lo dice y ofrece **Pegar como texto** para dejarla tal cual.

| Atajo | Qué hace |
| :-- | :-- |
| `Ctrl`/`⌘` + `B` | Negrita |
| `Ctrl`/`⌘` + `I` | Cursiva |
| `Ctrl`/`⌘` + `U` | Subrayado |
| `Ctrl`/`⌘` + `Z` · `Ctrl`/`⌘` + `Shift` + `Z` o `Ctrl`/`⌘` + `Y` | Deshacer · rehacer |
| `Enter` · `Shift` + `Enter` | Párrafo nuevo · salto de línea |
| `Ctrl`/`⌘` + `/` | Abrir el menú de bloques donde está el cursor |
| `Alt` + ↑ ↓ (`Ctrl` + `Alt` en un Mac) | Subir o bajar el bloque o el elemento donde está el cursor |
| `Esc` · `Shift` + ↑ ↓ | Elegir el bloque entero · sumar los de al lado |
| `Tab` · `Shift` + `Tab` | Meter o sacar un elemento de la lista |
| `Ctrl`/`⌘` + `E` | Cambiar entre Enriquecido y Markdown |
| `Ctrl`/`⌘` + `Shift` + `X` · `Shift` + `C` · `K` | Tachado · código · enlace |
| `Ctrl`/`⌘` + `Enter` | Salto de página |
| `Ctrl` + `Shift` + `V` (`⌘` + `Option` + `Shift` + `V` en un Mac) | Pegar sin formato |

**El ancho de la página**

La página sigue el ancho de la ventana, hasta el ancho del documento.
Ese ancho lo fijas con **Ancho del texto**, en su menú **⋯**: **Estrecho**, **Normal**, **Ancho** o **Completo**.
Un documento en que nunca lo fijaste se abre en **Estrecho**, unas 70 letras por línea.
Una sección plegable que dejaste abierta sigue abierta cuando vuelves, en este equipo.
El aspecto de papel queda para Hojas y la impresión.

**El tamaño del texto**

`Ctrl`/`⌘` + `+` agranda el texto, `Ctrl`/`⌘` + `-` lo achica y `Ctrl`/`⌘` + `0` lo devuelve a su tamaño.
Alcanza a todo lo que se lee en una página: documentos, tareas y ayuda.
También lo eliges en **Configuración › Aspecto y ventana › Tamaño del texto**, de 80 % a 175 %.
Se guarda en este equipo y no cambia el documento.
Cuando la ventana es lo bastante ancha, se abre una columna al lado. Muestra qué es el documento, sus etiquetas, su índice y el camino a su PDF.

## Tablas

Una tabla se escribe en la misma página.

**Haz clic en una celda**

1. Haz clic en la celda y escribe.
2. `Enter` la guarda y baja a la celda de abajo; un clic afuera la guarda. `Esc` la deja como estaba.

- Enter en la última fila sale de la tabla a una línea nueva debajo.
- En una tabla dentro de una lista o de una cita, Enter solo cierra la celda.
- Su título se escribe igual.
- Una tabla creada desde el menú `/` se abre así de inmediato, en su primer título.

La celda muestra sus palabras sin marcas.
Al elegir palabras en ella, aparece encima una barra. Pone o quita negrita, cursiva, subrayado, tachado, código o un rotulador a toda la celda.

**El menú `⋯` de una fila y de una columna**

Desde ahí puedes:

- moverla;
- duplicar o quitar una fila;
- insertar una columna a cada lado, o quitarla;
- ordenar o filtrar por ella, y totalizarla;
- cambiarle el nombre;
- darle un **tipo**: número, dinero, porcentaje, fecha, duración, sí o no, opción, etiquetas, valoración, documento, dirección web, correo o teléfono;
- fijar su **Ancho**;
- **Graficar esta tabla**: un gráfico de barras de la columna bajo la tabla, en un bloque `mermaid`;
- abrirla con **Editar como Markdown**, como texto en su propia ventana, con la tabla dibujada al lado.

El dinero lleva su moneda.
Una columna puede resumirse al pie:

- en las de números: suma, promedio, mínimo o máximo;
- en las de fechas: mínimo y máximo;
- en cualquiera: conteo.

**Arrastra una fila o una columna**

- Arrástrala por su asa para ponerla en otro lugar.
- **Nueva fila**, bajo la tabla, agrega una al final.

**Una celda con tipo se escribe como su tipo pide**

- Una fecha: un calendario. También puedes escribir «el próximo viernes».
- Una opción: las opciones de la propia columna, cada una con su color.
- Una valoración: estrellas.
- Sí o no: un clic.
- Un documento: un buscador.

**Un valor que no está escrito como pide su tipo**

Por ejemplo, «pronto» en una columna de fechas.
Conserva lo que escribiste y se muestra con una línea ondulada debajo.

**Ordena y filtra desde el título de una columna**

Ese orden y esos filtros son solo en pantalla y no tocan el archivo.
**Guardar este orden** escribe las filas en ese orden.

**Con el teclado**

- Tab y Shift + Tab recorren las celdas de una tabla. Tab pasada la última empieza una fila nueva.
- `Alt` + ↑ ↓ con una celda abierta (`Ctrl` + `Alt` en un Mac) sube o baja su fila.
- `Alt` + `Enter` en una celda abierta abre el menú de su columna. `Esc` vuelve a la celda.
- El clic derecho, `Shift` + `F10` o la tecla de menú en una celda abren su menú: las palabras del corrector, cortar, copiar y pegar, y su **Fila** y su **Columna**.
- `Alt` + `F10` con palabras elegidas en una celda va a su barra de formato.

**Arrastra el borde de una columna**

En la tabla de la página, arrastra el borde de una columna para ensancharla o angostarla.
El ancho se escribe como los guiones de su raya, diez píxeles cada uno.

**En la vista Markdown**

- `Alt` + ↑ ↓ mueve la fila donde está el cursor.
- `Alt` + ← → mueve su columna.
- En un Mac, la columna usa `Ctrl` + `Alt` + ← →; la fila sigue con `Alt` + ↑ ↓.
- El menú **Tabla** de la barra agrega, quita y mueve filas y columnas, alinea una columna, ordena y le da un tipo.

**Las filas copiadas de Excel, Numbers o Google Sheets**

Al pegarlas, entran como tabla. Un CSV también.

Una tabla más ancha que la página se desplaza hacia el lado.
Sus copias en PDF y Word conservan todas las columnas.
Cómo se escribe un tipo en el archivo está en los [tipos de columna](https://markdown.tisty.app/es/tablas#tipos-de-columna) de la guía.

## Lo que cabe en un documento

Todo lo que lleva un documento es Markdown normal, con unas pocas palabras cortas propias de Tisty.
Vale desde la negrita y las listas hasta los avisos, los rotuladores, los iconos, las tablas, los diagramas, las fórmulas, los widgets, el código y las páginas.
Por eso el archivo sobrevive sin Tisty.

Nunca necesitas saber cómo se escribe: el menú `/` y la barra lo escriben todo por ti.
Si quieres verlo, está en la [guía de Markdown de Tisty](https://markdown.tisty.app/es/), con sus ejemplos dibujados. También está en la ayuda de Tisty.
En la vista Markdown, `F1` sobre una marca abre su parte.

**Un enlace web solo en su línea**

Se dibuja como tarjeta, hecha con la dirección misma: el nombre del sitio y las palabras que escribiste.
No se descarga nada para dibujarla.

1. Presiona **Traer la vista previa**.
2. Tisty le pide a esa página, una sola vez, su título, su descripción y la imagen que ofrece.
3. Guarda la respuesta en este equipo, para no volver a preguntar.

Tisty no lee más de la página de lo que necesita: una página no decide cuánto de tu equipo ocupa.

## Lo que Tisty no sabe decir

Algunas cosas de Markdown que vienen de otra parte no tienen palabra en Tisty. Son las etiquetas HTML.
Un documento que las lleva se abre, se edita y se guarda entero. No se corta nada.

1. Bajo ese bloque, la página dice qué parte no está en el lenguaje Tisty.
2. Presiona **Corregir** para cambiarla de un clic.

La lista completa está en la guía de Markdown de Tisty, en [lo que queda fuera del lenguaje](https://markdown.tisty.app/es/lo-que-queda-fuera-del-lenguaje).

## El modo enfoque y la barra de herramientas

El **modo enfoque** (`Ctrl`/`⌘` + `Shift` + `F`, o la paleta) te deja a solas con la página.

- Se van la barra lateral, la columna junto a la página y sus márgenes.
- Un contador de palabras tenue queda al pie de la hoja y se oculta mientras escribes.
- `Esc` sale, cuando nada en la página lo espera, y el mismo atajo también.
- No se guarda: Tisty siempre abre con la barra lateral. Sus opciones están en [Configuración › Aspecto y ventana](Configuración#aspecto-y-ventana).

La **barra de herramientas** no se ve hasta que la buscas.

- Deja el mouse sobre la franja encima de la hoja, o presiona `Ctrl`/`⌘` + `F1`, y una fila de íconos aparece sobre la página: negrita, cursiva, subrayado, tachado, código, enlace, el marcador amarillo, título, listas, casillas, tabla, deshacer y rehacer. **Más herramientas** guarda el resto.
- Al escribir se va. Su chinche, o **Fijar la barra de herramientas** en la paleta, la deja fija.
- Con `Ctrl`/`⌘` + `F1`, ← → la recorren y `Esc` vuelve al texto.
- No aparece en el modo enfoque, en el modo lector, en una página bloqueada ni en la vista Markdown.

## Cuando un documento se abre solo para leer

La barra al pie del documento dice por qué.

**Está en el archivo**

Archivar un documento, o la carpeta en que está, lo cierra a la escritura.
Vale tanto desde la ventana como desde un agente.
Desarchívalo y se vuelve a escribir.

**Lo bloqueaste**

**Bloquear**, en el menú del documento, lo cierra a la escritura. También a un agente.
Para abrirlo de nuevo, usa **Desbloquear**, en ese menú o en la barra al pie.

**Estás en el modo lector**

**Leer sin editar**, en la paleta, o `Ctrl`/`⌘` + `Shift` + `R`, muestra la misma página sin cursor ni asas. Nada de lo que pulses la cambia.
**Editar** aparece arriba al mover el mouse y te devuelve a escribir. Un documento bloqueado se lee igual, pero solo vuelve a escribirse con **Desbloquear**.
En un documento que se lee así, los encabezados de una tabla siguen ordenando y filtrando lo que ves.

**Una página suya está archivada, o lo está el documento que la contiene**

Mira [Páginas y PDF](Páginas-y-PDF).

## Sin conexión, siempre

Los diagramas, las fórmulas, el color del código y los widgets se dibujan con código que viaja dentro de Tisty.
No se descarga nada y no se carga ninguna fuente de afuera.
Todo funciona con el cable desenchufado.

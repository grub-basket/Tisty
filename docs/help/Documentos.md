# Documentos

Los documentos guardan lo que vas a volver a consultar.
No vencen y no se marcan como hechos.
Viven junto a las tareas.

- Son archivos Markdown normales.
- El buscador también los lee.
- Una tarea puede apuntar a un documento.
- Un documento nunca crea tareas por su cuenta. Solo cuando tú haces una desde él.

La primera vez que abres Tisty, la guía que Tisty escribe trae una página con una de cada cosa que cabe en un documento.
Así lo ves todo antes de escribir una línea.

Cómo se escribe en uno está en [[El editor Markdown|Editor-Markdown]].
Todo lo que puede llevar (avisos, tablas, diagramas, fórmulas, widgets, código) está en la [guía de Markdown de Tisty](https://markdown.tisty.app/es/).

## ¿Tarea o documento?

Lo que vas a hacer es una tarea. Lo que vas a volver a consultar es un documento.
La idea completa, con un ejemplo, está en [¿Tarea o documento?](Tareas#tarea-o-documento).

## Crear uno

1. En la barra lateral, busca la **Biblioteca**.
2. En su encabezado, presiona **+ Nuevo**. Siempre está a la vista.
3. Si estás dentro de una carpeta, el documento se crea ahí.
4. Escribe. La primera línea del documento es su título: no hay que ponerle nombre.

Lo que escribes llega al disco con cada tecla, así que un documento vuelve a abrirse con todas sus palabras aunque Tisty o el equipo se detengan justo después.

**Más opciones en la flecha**

La flecha junto a **+ Nuevo** trae **Diagrama nuevo**, **Carpeta nueva** y lo demás.

- **Diagrama nuevo** crea un documento con un diagrama y abre la [[ventana de diagramas|Diagramas]].
- **Carpeta nueva** crea una carpeta para agruparlos. Una carpeta puede tener carpetas dentro, hasta seis niveles.

**Varios a la vez**

1. Elige varias filas con `Ctrl`/`⌘` o `Shift` + clic.
2. Muévelas, archívalas o bórralas juntas.

**Mover entre carpetas**

`Ctrl`/`⌘` + `X` y `V` mueven un documento entre carpetas.

**Borrar**

- Un documento borrado vuelve con **Deshacer** durante 10 segundos. Después espera 30 días en la **Papelera**, en todos tus equipos: la abres desde el menú **+** de la Biblioteca o desde la paleta, y ahí lo restauras o lo borras ya.
- Pasados los 30 días, cada equipo espera a oír a los demás de la lista antes de borrarlo, para que no se pierda una restauración hecha sin conexión; si un equipo ya no lo usas, quítalo de la lista en **Almacén**.
- Si borras una carpeta que tiene algo, Tisty te pregunta qué pasa con eso:
  - **Moverlo a «…»**: a la carpeta de arriba.
  - **Moverlo a Sin carpeta**.
  - **Moverlo a otra carpeta…**
  - **Eliminarlo también**.

Ideas guarda solo ideas y el Diario solo sus días: no se mueve nada más dentro.

## La fecha del documento

Bajo el título, un documento dice el día del que habla: el de una reunión, la fecha de una carta.
Al lado, solo en pantalla, va cuándo se editó por última vez.

- Mientras no eliges una, muestra el día en que se creó el documento, en gris.
- **Cambiarla:** haz clic en la fecha y elige otro día en el calendario. **Quitar** vuelve al día en que se creó.
- Queda escrita en sus propiedades como `date: 2026-12-06`. Si eliges el día en que se creó, la línea se quita.
- Todos los idiomas de un documento dicen la misma fecha: cambiarla en uno la cambia en los demás, salvo en uno bloqueado, que conserva la suya.
- También va bajo el título en el PDF, la página web y el Word, sin la hora de edición.
- Con **Hojas** encendido no se dibuja ninguna fecha, ni en pantalla ni en papel. La vista **Markdown** tampoco la dibuja.
- Un documento bloqueado o archivado muestra su fecha pero no deja cambiarla.
- Un documento de agente no tiene.

## Ideas

Una idea que llega en medio de otra cosa todavía no tiene dónde ir.
Anótala así, sin abrir la ventana ni elegir una carpeta:

1. Presiona `Ctrl` + `Shift` + `Space`.
2. Presiona `Tab` para cambiar de **Tarea** a **Idea**.
3. Escribe la idea, hasta 140 caracteres.
4. Presiona `Enter`. La idea cae en **Ideas**, con su fecha.

**Otras formas de anotarla**

- La idea puede tener su atajo propio. Úsalo en vez de los pasos 1 y 2.
- En **Configuración › Tareas y avisos** eliges los dos atajos.
- El atajo de la idea queda apagado hasta que lo elijas, porque `Ctrl` + `Alt` es AltGr en muchos teclados.
- Sin teclado, toca el **+** al final de la fila de vistas. Abre la misma captura.

![Ideas como notas adhesivas de colores, cada una con su fecha y su minuto, escritas a mano: Fotos del viaje a la Patagonia en el diario, Calendario de Rina con colores por tipo de visita, Medir el costo de cada herramienta del MCP en tokens](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/es-ideas-light.webp)

**Se ve como notas pegadas en una hoja**

Las notas están un poco torcidas, son de distintos colores y tienen letra de mano: son ideas del momento.
La más nueva va primero.

- Para cambiar una, presiónala.
- **Nueva idea** agrega otra.
- La **×** la quita.
- Para cambiarla de lugar, arrástrala por su borde sobre otra nota. Queda en ese lugar.
- También puedes presionar `Alt` (`Ctrl` + `Alt` en un Mac) y una flecha sobre ella.
- Al moverla, sigue tan torcida como estaba.

**Ordénalas después**

Cada nota tiene dos botones:

- **Anexar a un documento** la agrega al final del documento que elijas. Queda como la misma nota adhesiva, con su fecha y su color, junto al texto.
- **Convertir en tarea** la guarda como tarea. Se lee como cualquier captura rápida, con sus fechas, listas y etiquetas.

En los dos casos, la idea sale de la hoja.
Junto a Ideas, la Biblioteca muestra cuántas esperan todavía.

**Tu agente de IA también las ordena**

- Si se lo pides, anota ideas, anexa una a un documento o la convierte en tarea. La idea sale de la hoja igual que cuando lo haces tú.
- Las que da por viejas solo las marca. La nota lleva un ◆ con el motivo:
  - **Borrarla** la quita.
  - **Quitar la marca** la conserva.
  - La franja sobre la hoja hace lo mismo con todas, de un clic.
- Ideas también lleva el ◆ en la Biblioteca.

**Ideas es un documento normal**

- Está anclado arriba en la Biblioteca. Está ahí desde la primera vez que abres Tisty, aunque todavía no tengas ninguna idea.
- Se crea cuando lo abres o con la primera idea que anotas desde la captura rápida o que anota tu agente.
- Si no lo usas, ocúltalo desde su menú (clic derecho o Shift+F10), igual que **Diario**.
- En la barra lateral se llama siempre **Ideas** y lleva una ampolleta, diga lo que diga su título. Así no lo confundes con **Brainsty**, justo arriba.
- Si lo creaste cuando se llamaba «Lluvia de ideas», por dentro su título sigue igual. Solo cambia cómo lo nombra la barra.
- Puedes abrirlo y cambiar sus notas.
- No se mueve, no se duplica, no se exporta, no se archiva ni se elimina. Cada idea vive en él, y sin él Tisty empezaría otro vacío. Si lo intentas, su menú te lo dice.

**El archivo sigue siendo Markdown.**

- Cada idea queda escrita en él como una nota adhesiva `[!IDEA]`, con su fecha y su color. Es la misma nota que puede llevar cualquier documento.
- La primera línea de cada `[!IDEA]` dice el día y el minuto en que llegó, y su color.
- El color se elige al crearla y no cambia aunque la muevas.
- **Ver Markdown** muestra el texto, solo para leer.
- Una idea es texto suelto. Las tablas y los diagramas van en un documento propio.
- Cualquier documento con `view: notes` en sus [propiedades](https://markdown.tisty.app/es/propiedades) se ve igual.

## Diario

Lo que pasó hoy, en la casa o en el trabajo, tiene un solo lugar: **Diario**, casi al principio de la Biblioteca.

No es una nota por día, que serían 365 documentos al año. Es un libro por año:

- Un libro por año: **Diario 2026**.
- Una página por mes: **Noviembre**.
- Una sección por día: **Domingo 15**, en el idioma de la app.

Hoy va arriba.
Un día en el que no escribiste nunca aparece.

![El Diario el viernes 20: arriba el recuadro ¿Qué pasó hoy? y, debajo, la línea de días, 19, 17, 15, 12, 8 y 3, cada uno con lo escrito y las tareas cerradas ese día plegadas, como 2 tareas cerradas; en la barra, Diario 2026 con una página por mes](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/es-diario-light.webp)

**Escribir hoy**

1. En la Biblioteca, toca **Diario**. Se abre en hoy.
2. Arriba ves el cuadro «¿Qué pasó hoy?». Escribe ahí.
3. Guarda con `Ctrl`/`⌘` + `Enter` o con el botón redondo.

**Diario en la Biblioteca abre hoy.** La primera vez en el año crea el libro de ese año y la página del mes. El día nace cuando escribes en él.
Bajo la fila, los años y sus meses se abren como cualquier libro.

**Pegar una nota**

1. Junto al cuadro de arriba, toca el botón de nota, **Pegar nota**.
2. El cuadro se vuelve una nota adhesiva de hasta 140 caracteres.
3. Escribe y guárdala con `Enter`. Queda a la derecha de hoy, con el minuto en que llegó.

**Se lee como una línea de días, no como una página.**

- Lo encabeza la fecha de hoy.
- Cada día muestra su número y su día de la semana junto a lo que escribiste.
- El más nuevo va arriba.

**Un día se corrige donde está**

1. Haz clic en lo que escribiste ese día. Se vuelve una caja con tus palabras en Markdown.
2. Corrige lo que quieras.
3. Guarda con `Ctrl`/`⌘` + `Enter` o **Guardar**. Sigues en la línea de días.
4. Para dejarlo como estaba, usa `Esc` o **Cancelar**.

- Las notas adhesivas del día quedan fuera de la caja. Al guardar, siguen después de las palabras, en su orden.
- Si vacías la caja, el día queda solo con sus notas. Si no tiene ninguna, desaparece.

**La × de una nota**

Aparece al pasar el cursor sobre la nota.
Quita la nota después de preguntarte, porque el diario no guarda una copia.

**La × de una entrada**

Aparece al pasar el cursor, junto a la línea con el minuto y el nombre de quien la escribió.
Borra esa entrada después de preguntarte: desde esa línea hasta la siguiente entrada o nota del día, o hasta el final del día.
Sirve, por ejemplo, para una que un agente dejó en el día equivocado.

**Desde cualquier parte**

- En la captura rápida, `Tab` pasa de **Tarea** a **Idea** y después a **Diario**. **Diario** escribe en hoy sin abrir la ventana.
- En una nota de Ideas, **Anexar a un documento** ofrece primero **Diario de hoy**.

**Las tareas que terminaste ese día**

- Se pliegan bajo lo que escribiste, como «3 tareas cerradas».
- Cada una se abre con un clic.
- Una tarea que descartaste no sale.
- Un día en el que no escribiste no muestra ninguna.
- Solo se ven. Nunca se escriben en el texto.

**Solo tú.**

Ningún agente ve tu diario hasta que tú lo abres a los agentes.

1. Arriba del diario, presiona **Solo tú**.
2. Ahora dice **Abierto a los agentes**.
3. Para guardarlo solo para ti otra vez, púlsalo de nuevo.

Abierto, un agente lo lee.
Solo cuando se lo pides, agrega al final de hoy, o de un día pasado que nombres, bajo una línea con el minuto y su nombre.
Nunca cambia lo que escribiste.

**Si tienes varios equipos**

- La puerta es una sola para todos los años y para todos tus equipos.
- Solo la conoce Tisty 1.48 o más nuevo.
- Por eso **Diario** no empieza tu diario mientras alguno de tus equipos use una versión anterior. Te dice cuál: actualízalo o quítalo de tus equipos.
- Desde que existe un diario, un equipo con una versión anterior deja de sincronizar antes de recibir nada de él. Te pide actualizarlo.

**Nunca se comparte por link**

- El diario no tiene panel lateral ni **Compartir**, y Folio lo rechaza.
- Sí viaja con tu sincronización y con tus respaldos, como cualquier documento.

**El archivo sigue siendo Markdown**

Es un libro con `diary: on` en sus [propiedades](https://markdown.tisty.app/es/propiedades), y sus páginas son los meses.
Tisty nunca escribe en él por su cuenta.

## Redescubrir lo olvidado

Lo que guardaste y no volviste a abrir vuelve solo a la vista.

1. Presiona **Biblioteca**.
2. Sobre **Sin carpeta** ves **Hace tiempo que no abres** y **Un documento al azar**.

**Hace tiempo que no abres**

- Lista los documentos que no abriste en este equipo y que nadie escribió en 60 días.
- El más olvidado va primero, con su carpeta y hace cuánto.
- Muestra cinco. **Ver los N** despliega el resto.
- Al pasar el puntero, dice si cuenta desde la última vez que lo abriste aquí o desde la última vez que se escribió.

**Un documento al azar**

Abre uno que no hayas abierto esta semana.

**Cuenta lo que abres aquí**

- El día en que abres un documento se anota solo en este equipo. No viaja con tu sincronización.
- Abrir una página cuenta para su documento.
- Abrir uno de sus idiomas cuenta para todos.
- Antes de esta función no había registro. Por eso, al principio cuenta el día en que se escribió.

**No salen**

- los archivados,
- los que un agente marcó como pasados, que ya esperan tu decisión,
- el Diario,
- Ideas,
- la guía de Tisty.

**Con el botón derecho**

Cada uno tiene su menú de siempre: archívalo si ya cumplió.

## Carpetas

**Todas las carpetas nacen plegadas**

Así, un almacén con cientos de documentos es un puñado de filas hasta que vas a buscar.

**El filtro**

1. Escribe en el filtro del encabezado de la Biblioteca.
2. Quedan solo las carpetas y los documentos cuyo nombre contiene lo que escribes. No mira acentos ni mayúsculas.
3. Las carpetas de arriba de cada uno quedan abiertas.
4. `Esc` lo cierra.

Una carpeta que coincide conserva todo lo que tiene.

**Cuando las tareas toman el espacio**

La Biblioteca se pliega a su título y una franja. La franja dice:

- cuántos documentos se escribieron hoy y esta semana,
- cuántas carpetas hay,
- cuántos marcó un agente como pasados.

La flecha junto a su título le devuelve el espacio.

**Archiva una carpeta entera**

Cuando el asunto terminó, archívala con el botón derecho.

- Baja al estante de **Archivados**, al pie del árbol.
- Conserva su icono, sus subcarpetas y sus páginas tal como las dejaste.
- Ahí se lee y se exporta, pero no se escribe ni entra nada nuevo.

**Desarchívala**

Vuelve igual.
Los documentos que habías archivado a mano ahí siguen archivados.

### Ocultar una carpeta de la barra

Hay carpetas que no quieres archivar, porque lo que tienen sigue vigente.
Pero tampoco necesitas verlas cada vez que abres Tisty.
Ocultar una la saca de la barra lateral en este equipo. No toca nada de lo que tiene.

Te sirve cuando:

- **Usas un equipo para cada cosa.** En el computador del trabajo no necesitas **Casa**, con las vacunas de Rina y el cumpleaños de Lucas, y en el de la casa no necesitas **Trabajo / Clientes**.
- **La barra creció de más.** Una carpeta que consultas dos veces al año, como **Trámites**, puede salir de la vista sin archivarse.
- **No usas el Diario o Ideas** y prefieres no verlos arriba de la Biblioteca.

**Ocultarla:**

1. En la barra lateral, botón derecho sobre la carpeta y **Ocultar de la barra**.
2. La carpeta sale de la barra sin dejar rastro: no queda ninguna fila ni una sección de ocultas.

**Volver a verla:**

1. Abre **Configuración › Aspecto y ventana**.
2. Baja hasta **Carpetas ocultas**. Lleva la marca **Solo este equipo** y dice: «Las carpetas que ocultaste de la barra en este equipo. Conservan todo lo que tienen, y la búsqueda, la paleta y «Mover a» las siguen encontrando.».
3. Cada carpeta oculta es una fila con su camino entero, como **Trabajo / Clientes**, y el botón **Volver a mostrar**.
4. Presiona **Volver a mostrar**. La carpeta vuelve a la barra, en su lugar.

Si no ocultaste ninguna, la sección dice «No hay carpetas ocultas.».

**Un ejemplo.**

1. En el computador del trabajo, botón derecho sobre **Casa** y **Ocultar de la barra**.
2. **Casa** y todo lo que tiene adentro, como **Casa / Rina**, salen de la barra.
3. Una tarde, Marisol te pide el carnet de vacunas de Rina.
4. Lo escribes en el buscador de arriba de la barra. Aparece, aunque **Casa** esté oculta, y lo abres desde ahí.

En el computador de la casa, **Casa** sigue en la barra como siempre.

Lo que conviene saber:

- **Es de este equipo.** Lo que ocultas no viaja con tu sincronización. En tus otros equipos la carpeta sigue a la vista, y cada equipo oculta lo suyo.
- **No se borra ni se mueve nada.** La carpeta conserva sus documentos y sus subcarpetas. La búsqueda, la paleta y **Mover a** la siguen encontrando. Puedes mover un documento a una carpeta oculta, y entra igual.
- **Se oculta de tu vista, no de tu agente.** Tu agente de IA sigue leyendo y escribiendo en una carpeta oculta, y Brainsty la sigue dibujando. Lo que tu agente nunca alcanza es otra cosa:
  - una tarea que ocultaste (una que descartaste la ve solo como tu decisión de no hacerla),
  - tu Diario, mientras no lo abras,
  - los documentos de Agentes, donde solo propone.
- **El filtro de la barra la muestra.** Mientras escribes en el filtro de la Biblioteca, las carpetas ocultas aparecen también. Así un resultado nunca queda escondido. Al cerrar el filtro con `Esc`, vuelven a ocultarse.
- **Una subcarpeta sola.** Puedes ocultar **Trabajo / Clientes** y dejar **Trabajo** a la vista. Su fila en Carpetas ocultas nombra el camino entero, para que sepas cuál es.
- **El Diario e Ideas también.** Botón derecho sobre **Diario** o sobre **Ideas** y **Ocultar de la barra**. En Carpetas ocultas aparecen con su nombre. **Volver a mostrar** los devuelve arriba de la Biblioteca.
- **Una carpeta archivada no se oculta.** En el estante de **Archivados** la opción aparece apagada: ya está fuera de tu camino.
- **Agentes nunca queda oculta y sincronizando.** Su botón derecho siempre ofrece **Ocultar de la barra**, y el de sus subcarpetas también. Si Agentes sincroniza, antes te pide dejar de sincronizar: eliges **Dejar de sincronizar y ocultar** o **Cancelar**. Oculta, Agentes no sincroniza: no escribe ningún archivo de tus agentes. Lo cuenta [Ocultarla de la barra](Carpeta-AGENTS#ocultarla-de-la-barra).

## Etiquetas

Un documento lleva etiquetas igual que una tarea.

1. Escribe `#contrato` en medio de una frase.
2. El documento queda bajo esa etiqueta.

La etiqueta vive en la frase, no en una cabecera escondida.
Si llevas el archivo a otro editor, la etiqueta va con él.

- La pantalla de **Etiquetas** muestra las tareas bajo una etiqueta y, debajo, los documentos.
- Presionar una etiqueta dentro de un documento abre justo eso.
- Una nota traída de otra parte con `tags:` en sus [propiedades](https://markdown.tisty.app/es/propiedades) también queda bajo esas etiquetas.
- Cómo se escribe una etiqueta, con qué letras y qué no cuenta como una, está en la [guía de Markdown](https://markdown.tisty.app/es/etiquetas).

## Enlazar documentos

Todo esto, con capturas y un ejemplo de principio a fin, está en [[Enlazar documentos|Enlazar-documentos]].
Aquí va lo esencial.

Un documento suelto se olvida. Uno enlazado se vuelve a encontrar.

1. En un documento, escribe `[[`.
2. Sigue con unas palabras del título del otro documento.
3. Tisty te ofrece los que calzan: primero los que empiezan así y después los escritos hace poco. Con `[[` solo, te muestra los últimos que escribiste.
4. Presiona `Enter`. Queda un enlace como `[Viajes](tisty:doc/…)`.

Los `[[ ]]` no quedan escritos.
El enlace apunta al documento, no a su nombre. Si lo renombras, el enlace sigue llegando.

- **A una sección**: sigue el título con `#` (`[[Viajes#hot`) y elige uno de sus encabezados. El enlace abre el documento justo ahí. Si esa sección ya no existe, lo abre al comienzo.
- **Vista previa**: deja el puntero sobre un enlace a otro documento. Ves sus primeras líneas, o la sección a la que apunta, sin moverte de donde estás.
- **Quién lo enlaza**: el panel junto al documento tiene la fila **Enlazado desde**. Ahí está cada documento y cada tarea que lo cita o lo menciona y, en un documento, las secciones donde lo hace. Un clic lo abre en esa sección. Tisty arma esta lista en segundo plano, así que un enlace recién escrito aparece a los pocos segundos.
- `[[#2]]` sigue nombrando el segundo paso, como siempre.

## Citar una tarea

Con capturas, la tabla de lo que muestra la tarjeta en cada caso y un ejemplo completo: [[Tareas en documentos|Tareas-en-documentos]].

Lo que sabes de un tema vive en su documento. El trabajo que hiciste sobre él vive en sus tareas.
Cita la tarea en el documento y la encuentras donde la vas a buscar.
Por ejemplo, «Auto» muestra «Cambiar los neumáticos», cerrada en marzo. Un clic te lleva a cómo se resolvió.

1. En el documento, escribe `/`.
2. En **Tarea**, elige **Una tarea**.
3. Sigue con unas palabras de su título. Tisty busca entre las abiertas y las archivadas.
4. Presiona `Enter`. Queda una tarjeta como `![Cambiar los neumáticos](tisty:task/…)`, sola en su párrafo.

- **Siempre al día**: la tarjeta lee la tarea cada vez que se dibuja. Muestra su título, su lista, sus fechas y cuántos pasos y partes lleva hechos. Si está cerrada, muestra el día en que se cerró.
- **Un clic la abre**, también si está archivada.
- **Mientras sigue abierta**, el círculo de la tarjeta la marca hecha. El contador de pasos los despliega para tacharlos ahí mismo. Una tarea cerrada se lee, pero ya no cambia desde el documento.
- **Si ya no está**, porque la borraste o todavía no llega a esta máquina, la tarjeta muestra las palabras con que la citaste. Y avisa que no está.
- **Fuera de Tisty** (Folio, PDF, Word, Markdown estándar) queda solo esa frase: nada de la tarea sale con el documento.
- **Quién la cita**: junto a la página de la tarea, **Enlazado desde** reúne los documentos y las tareas que la citan o la mencionan, con la sección donde lo hacen.

## Crear una tarea desde un documento

Las tareas nacen leyendo y escribiendo.
En un acta o en un plan aparece «hay que…». Salir del documento para anotarlo te hace perder el hilo.

1. En el documento, escribe `/`.
2. En **Tarea**, elige **Una tarea nueva**.
3. Escríbela como en la captura rápida: `Llamar al vet el lunes #Rina !hacer`.
4. Presiona `Enter`. La tarea se crea con su fecha, su lista, sus etiquetas y su prioridad. Su tarjeta queda en ese lugar del documento.

- **Las mismas reglas que la captura rápida**: `@lista`, `#etiqueta`, `!prioridad`, fechas y repeticiones en palabras. Las marcas se pintan mientras escribes. `/` dentro del campo ofrece lo mismo que allá.
- **`Esc` la deja ir** sin crear nada. Una línea vacía no crea una tarea, y si algo falla el documento queda como estaba.
- **La tarea recuerda dónde nació**: junto a su página, **Nació en** nombra el documento y la sección, y un clic te lleva de vuelta.
- **Deshacer** en el documento quita la tarjeta, pero no la tarea: borrarla sigue siendo decisión tuya.
- **En la página de una tarea**, **Una tarea nueva** crea una parte de esa tarea, en su misma lista salvo que nombres otra.

## Adjuntos

Puedes adjuntar un archivo a un documento o a la página de una tarea.
Por ejemplo, la foto del veterinario, el PDF del seguro o la grabación de una reunión.

1. Arrastra o pega el archivo en el documento o en la página de la tarea.
2. Se guarda tal cual, dentro de Tisty.

- Una tarea admite archivos de hasta 650 MB, igual que un documento.
- El adjunto viaja con el documento cuando lo exportas.

**Cómo se ve**

Un adjunto se dibuja como lo que es:

- una imagen, tal cual,
- un sonido o un video, con su reproductor,
- cualquier otro archivo, también una página `.html`, como una tarjeta con su tipo y su tamaño.

**Sonidos y videos**

- Si ya está en este equipo, se reproduce desde aquí, sin tocar tu nube.
- Si todavía está solo en tu nube, muestra **Traer de tu nube** con su tamaño. Se descarga solo cuando lo presionas. Una vez aquí, se queda.
- Si no puede llegar (sin conexión, o porque nunca terminó de subir), el reproductor dice por qué y ofrece **Reintentar**.
- Una imagen que no puede llegar avisa de la misma forma.

**El menú de una tarjeta**

Toca el **⋯** de una tarjeta para:

- guardar una copia,
- convertir la tarjeta en un enlace simple,
- quitarla de la página.

En la tarjeta de una página, además, puede hacerla un documento propio.

## Páginas

Un documento largo por partes es un solo documento con páginas.
Por ejemplo, un año de actas o un libro por capítulos.
Mira [Páginas y PDF](Páginas-y-PDF).

## Varios idiomas

Un documento puede estar en varios idiomas.
Cada idioma es un documento propio, pero Tisty los muestra como uno solo, en el idioma de la app.

**Cambiar de idioma**

- Usa el selector del panel del título. Si cerraste el panel, está sobre la hoja.
- Al cambiar, quedas en la misma sección.
- Desde cuatro idiomas, el selector pasa a ser un solo botón, sobre la hoja y en el panel por igual. Muestra el idioma que ves y cuántos hay, y los lista todos con su código.
- Desde nueve idiomas, un campo busca uno por su nombre o su código.

**Traducir**

1. En el menú del documento, elige **Traducir a…**.
2. Si el documento todavía no dice su idioma, Tisty te lo pregunta.
3. Elige el idioma. Tisty escribe una copia de su texto y sus páginas en ese idioma, lista para traducir sección por sección.

**Unir dos documentos que ya tienes**

1. Usa **Unir con su otro idioma…**. Funciona en cualquier orden.
2. Tisty te pregunta el idioma de cada uno por su nombre.

**Separar de sus idiomas** los vuelve a separar.

**Lo que conviene saber**

- Los idiomas de un documento están en una misma carpeta. Se mueven, se archivan y se borran juntos.
- La búsqueda los encuentra una sola vez, abiertos en el idioma donde cayó la palabra.
- Al exportar un documento, sus propiedades llevan `translationKey:`. Al volver a importarlo, se une otra vez a los demás.
- Comparten [la fecha bajo el título](#la-fecha-del-documento). Mientras no se elige una, todos muestran el día en que se creó el primero. Un idioma que se une toma la fecha del grupo, o trae la suya si el grupo no tiene.

## Importar

1. En el árbol, elige **Importar un documento**.
2. Elige un archivo `.md`, `.markdown`, `.txt`, `.html`, `.htm` o de Word (`.docx`).
3. Tisty lo trae. Entran de uno en uno.

- Una página web o un documento de Word entra en el Markdown de Tisty, con sus títulos, listas, enlaces, tablas y colores.
- Un color pasa al rotulador más cercano de la paleta.
- Las imágenes de un Word entran con él, como adjuntos.
- Una página web o un Word que exportó Tisty trae de vuelta su fecha: la línea bajo el título vuelve a sus propiedades como `date:`.
- Un `.tistyx` de otro Tisty se desempaca entero.

Word, HTML, Google Docs, texto enriquecido, texto plano y notas de Obsidian entran todos como Markdown, con sus imágenes y archivos.
[Convertir a y desde Markdown](Convertir-a-y-desde-Markdown) cuenta cada forma de entrar.

Las tareas hay que escribirlas: no hay importador para la lista de tareas de otro programa.

## Abrir un archivo Markdown de afuera

Tisty no necesita quedarse con un archivo para mostrarlo.

1. En un archivo `.md` o `.markdown`, elige Tisty en **Abrir con**, o sigue un enlace `tisty://open?path=…`.
2. El archivo se abre en **solo lectura**, en un visor liviano propio, con la barra de título del sistema.

- Tisty nunca se pone como programa predeterminado.
- El archivo no entra a tu almacén.

El visor lee hasta 1 MB, cerca de un millón de caracteres. Si un archivo pesa más, te avisa.

**La columna junto a la página**

- Tiene **Editar**, **Ver Markdown** (`Ctrl`/`⌘` + `Shift` + `M`), los títulos del archivo y sus detalles: su carpeta, peso, fecha y propiedades.
- Desde **Ver Markdown**, **Ver el documento** te regresa.
- Mientras la columna está abierta, la página se corre para dejarle lugar y se angosta si hace falta. Así la columna nunca tapa el texto.
- En una ventana angosta, la barra lateral se pliega primero a sus iconos, para que la columna conserve su lugar.
- Solo si ni así cabe, la columna se pliega. Su botón en la barra (`Ctrl`/`⌘` + `\`) la abre.

**La barra**

- **Buscar en el texto** (`Ctrl`/`⌘` + `F`).
- El tema.
- **Más**, que además trae texto más grande y más pequeño, **Copiar el Markdown**, **Imprimir** y **Mostrar en la carpeta**.

El tema y tu lugar en el archivo se recuerdan.

**Lee el archivo como se escribió para otros programas.**

- Un encabezado centrado sigue centrado.
- Una insignia queda en su línea.
- Las líneas que un editor cortó por columnas se juntan.
- `#ff0000` o `[[x]]` quedan como palabras.
- Los diagramas y las fórmulas se dibujan, y también un [widget](Widgets-en-documentos), porque nada en él se ejecuta.

**Las imágenes**

- Las imágenes junto al archivo se muestran si están en su carpeta o más abajo.
- Las imágenes de internet esperan. Una línea sobre la página dice cuántas hay, y **Mostrarlas** las trae.
- Vuelve a preguntar cada vez que abres el archivo ([qué envía eso](Privacidad#las-peticiones-de-red-que-hace-tisty)).

**Los enlaces**

- Un enlace a otro `.md` de al lado se abre en la misma ventana, con **Volver** (`Alt` + ←).
- Un enlace a la web abre tu navegador.

**Editar**

1. Toca **Editar**.
2. Tisty hace una copia en tu almacén, escrita en Markdown de Tisty, y la abre.
3. El archivo sigue igual y el visor se cierra.

- Un archivo de más de 500 KB se puede leer pero no editar. **Editar** lo dice.
- Si un archivo de al lado no pudo venir, el visor sigue abierto y dice cuántos.

**En un Tisty todavía sin configurar**

- El archivo se lee de inmediato.
- **Editar** no hace ninguna copia: trae la bienvenida, y el visor dice que primero la termines.
- Cuando la bienvenida termina, la copia se hace y se abre.

Un enlace `tisty://open` solo llega a un archivo de texto legible de este equipo.

### Un documento en una ventana aparte

Puedes ver un documento en solo lectura junto a tu trabajo.

1. En el panel del documento, toca **Abrir en una ventana aparte**, el botón junto al título.
2. Se abre en el mismo visor ligero que abre un archivo de afuera.

En esa ventana:

- **Índice y detalles** (`Ctrl`/`⌘` + `\`) abre una columna con sus títulos, su carpeta, su peso y cuándo cambió.
- **Ver Markdown** (`Ctrl`/`⌘` + `Shift` + `M`) cambia entre la página dibujada y su texto.
- **Más** tiene **Buscar en el texto**, texto más grande y más pequeño, **Copiar el Markdown**, **Copiar enlace** e **Imprimir**.
- Sus widgets, imágenes, sonidos, videos y tarjetas de archivo se ven como en la ventana principal. Un clic en una tarjeta de archivo la abre con su programa.
- Un enlace o una tarjeta a otro documento o a una tarea lo abre en la ventana principal. El [enlace de un documento](#el-enlace-de-un-documento) se abre en otra ventana aparte.
- **Editar** te lleva al documento en la ventana principal. Si lo cambias ahí, la ventana aparte lo vuelve a leer cuando regresas a ella.
- Su PDF, sus hojas y sus exportaciones se hacen desde la ventana principal.

### El enlace de un documento

Cada documento tuyo tiene un enlace.
Sirve para llegar a él desde un chat, una nota, el navegador o tu agente.

**Copiar el enlace**

Usa **Copiar enlace**. Está en tres lugares:

- en **Exportar**, en el panel del documento,
- en el menú del documento, en el árbol,
- en **Más**, en la ventana aparte.

Se ve así:

`tisty://doc/personal/viajes/plan-de-verano?id=k7tq2mzw-0012`

**Qué hace**

- **Abre el documento en solo lectura** en el visor ligero, no en el editor. También si está archivado.
- Si una ventana aparte ya lo muestra, la trae al frente.
- Con Tisty cerrado, se abre solo esa ventana.

**Solo cuenta el `id`.**

- Las carpetas y el título van en palabras para quien lee el enlace: en minúsculas, sin tildes y con guiones.
- Por eso sigue llegando si renombras o mueves el documento.
- Una página lleva primero el nombre de su documento: `tisty://doc/trabajo/actas/marzo?id=…`.

**Dentro de un documento**

- En un documento o en la página de una tarea, escríbelo como enlace de Markdown: `[Plan de verano](tisty://doc/…?id=…)`. Se abre como cualquier otro enlace.
- Pegado solo, queda como texto.
- Para ir de un documento a otro mientras escribes sigue sirviendo `[[`, que abre en la ventana principal ([Enlazar documentos](#enlazar-documentos)).

**Tu agente** lo toma tal cual. Pásale el enlace y lee o cambia ese mismo documento sin buscarlo.

**Dónde abre y quién lo lee**

- **Solo abre en un equipo que tiene el documento**, es decir, uno de tus equipos con tu almacén.
- Donde no está, la ventana se abre y lo dice.
- Para dárselo a otra persona, compártelo por [Folio](#compartir).
- **Dentro de un documento compartido por Folio no viaja**: un enlace de Markdown llega como sus palabras. Una dirección escrita sola llega tal cual, con sus carpetas y su título.
- **Quien lo recibe lee** los nombres de las carpetas y el título.

**Un ejemplo**

Preparas con tu agente el viaje de verano.

1. Abres «Plan de verano», en la carpeta Personal / Viajes.
2. En **Exportar**, eliges **Copiar enlace**.
3. Se lo pegas en el chat: «Revisa las fechas de los vuelos en tisty://doc/personal/viajes/plan-de-verano?id=k7tq2mzw-0012».

Tu agente no lo busca: lo pide por su enlace,

```json
{ "name": "workspace_read", "arguments": { "doc": "tisty://doc/personal/viajes/plan-de-verano?id=k7tq2mzw-0012" } }
```

y Tisty le contesta con ese mismo documento, `"doc": "k7tq2mzw-0012"`, `"title": "Plan de verano"`, `"folder": "Personal / Viajes"`, con su texto.

- Si después lo llamas «Vacaciones de verano» y lo mueves a Familia, el mismo enlace sigue llegando a él.
- Si se lo pegas a tu agente en otro equipo que no tiene tu almacén, Tisty le dice que ahí no hay ningún documento con ese id.

## Versiones anteriores

Cada documento guarda en este equipo lo que decía antes de cambiar, como un historial de versiones.
Abres la lista, lees cómo estaba y, si te sirve, vuelves a eso.
Vale también para las páginas de tus tareas.
Lo hice para el día en que un cambio, tuyo o de un agente, se llevó algo que todavía necesitabas.

### Cuándo te sirven

- **Un agente reescribió de más.** Le pediste a tu agente que ordenara «Paseos de Rina» y lo dejó sin los horarios. La versión de antes de su escritura está en la lista. Ves qué cambió y vuelves a ella.
- **Borraste un párrafo y a la semana lo necesitas.** Quitaste de «Cumpleaños de Lucas» la lista de invitados porque ya estaba cerrada. Ahora Marisol pregunta quién venía. Una versión de antes de ese cambio todavía la tiene, aunque el documento haya seguido cambiando.
- **Quieres ver cómo estaba algo un día concreto.** Cada versión lleva su fecha, así que lees el plan como estaba el martes sin tocar el de hoy.
- **Escribiste algo que no debía quedar guardado.** Borras el texto y después vacías el historial de ese documento (más abajo).

### Ver una versión y volver a ella

1. Abre el documento. En el panel junto a él, la fila **Historial** dice **en este equipo**.
2. Presiona **Ver el historial**. En la página de una tarea, el botón es **Versiones de esta página**.
3. A la izquierda queda la lista, la más nueva primero. Cada fila dice:
   - cuándo se escribió esa versión (solo la hora si fue hoy),
   - quién la escribió (**tú**, **un agente** o el nombre de su programa, como **Claude Code**),
   - cuánto pesa.
4. Haz clic en una para leerla a la derecha, tal como se veía.
5. Presiona **Volver a esta versión**, arriba de lo que lees. Te pregunta antes.
6. El documento vuelve a decir lo que decía en ella. Lo que dice ahora queda guardado.
7. El documento muestra **Volvió a la versión de** y la fecha, con **Volver a lo que decía antes**. Si elegiste la equivocada, ese botón deshace la vuelta.

En la página de una tarea vuelven las palabras, no el estado de la tarea:

- ningún paso se quita ni cambia su casilla,
- un paso que esa versión nombra y la tarea ya no tiene vuelve como paso nuevo.

Si todavía no hay ninguna, la lista lo dice. Tisty guarda una cada 10 minutos mientras se escribe, antes de un cambio grande y cuando cambia quien escribe.

### Ver qué cambió

Antes de volver a una versión, puedes ver exactamente qué cambió, en un documento o en la página de una tarea:

1. Elige una versión en la lista.
2. Presiona **Qué cambió**, arriba de lo que lees. La compara con lo que el documento dice ahora.
3. Arriba, una línea dice qué se compara, como «De la versión de 16:10 a lo que dice ahora». También dice cuántos bloques cambiaron: **Lo que se fue** y **Lo que llegó**, cada uno con su número.
4. Si no hay diferencias, dice **Dicen lo mismo: no cambió nada.**

**Comparar dos versiones entre sí**

1. Con una versión elegida, presiona **Comparar** en otra fila de la lista.
2. Se lee siempre de la más vieja a la más nueva, en el orden que sea que las elijas. La línea de arriba dice, por ejemplo, «De la versión de 16:10 a la de 17:45».
3. **Comparar** otra vez en esa fila vuelve a comparar con lo de ahora.
4. **Qué cambió** apaga la comparación.

**Cómo se lee la comparación**

- Es una sola página, dibujada como siempre, que abre en el primer cambio.
- Lo que se fue sale en rojo y lo que llegó en verde, uno encima del otro.
- Dentro de un párrafo, un ítem, una celda o una línea de código que cambió, las palabras de antes van tachadas y las nuevas, resaltadas.
- Lo que solo cambia la forma de escribir, y no lo que dice, no cuenta como cambio: los fines de línea, el número de un ítem en una lista numerada y los espacios de una tabla.

**Un ejemplo**

Claude Code reescribió el párrafo de horarios de «Paseos de Rina» y no sabes qué tocó.

1. Abres **Ver el historial**.
2. Eliges la versión de antes de su cambio y presionas **Qué cambió**.
3. El párrafo viejo aparece en rojo y el nuevo en verde. Dentro de él, «a las 8:00» va tachado y «temprano», resaltado.
4. Arriba dice **Lo que se fue: 1** y **Lo que llegó: 1**.
5. Ya sabes que solo cambió eso. Vuelves con **Volver a esta versión**, o copias la hora y te quedas con lo demás.

**Lo que conviene saber**

- **Solo versiones de este equipo.** Una fila de otro equipo no tiene **Comparar**, porque su texto no está aquí.
- **Lo de ahora es lo guardado.** Si lo que escribiste todavía no se pudo guardar, no se compara, y la ventana te lo dice. Resuélvelo primero y vuelve a comparar.
- **Un documento demasiado largo.** A veces lo distinto entre las dos versiones es tan grande que marcarlo tomaría demasiado: unos 4.000 bloques distintos por lado. Entonces la vista lo dice y ofrece **Ver la versión entera**. Un cambio chico en un documento largo siempre se marca, porque lo que las dos versiones tienen igual al comienzo y al final no cuenta.

### Cuándo se guarda una versión

No en cada tecla ni en cada guardado. Lo que había queda como versión cuando alguien escribe en el documento:

- **cada 10 minutos**: si la última versión tiene 10 minutos o más;
- **antes de un cambio grande**: un guardado que quita más del 30 % del documento o más de 2.000 caracteres;
- **siendo otro que quien escribió la última vez**: tú después de un agente, un agente después de ti, o dos agentes distintos.

**Un ejemplo**

1. A las 9:00, Mario abre el acta de la reunión de ayer y la corrige durante veinte minutos, sin pausas largas.
2. Quedan dos versiones: la de ayer y la de las 9:10. Los demás guardados de esos veinte minutos no dejan otra.
3. A las 11:00 vuelve a corregirla. Lo que decía a las 9:20 queda como versión.
4. A las 11:05, Claude Code agrega un resumen. Lo que Mario había dejado queda como otra versión, porque cambió quien escribe.
5. A las 11:07, Mario borra por error la mitad del acta. Antes de guardarse, lo que decía queda como versión.

**Dónde se guarda**

- Una versión es el texto entero del documento tal como estaba, en un archivo Markdown dentro de la carpeta `history` de tus datos.
- Los adjuntos no entran: se quedan donde siempre.
- Lo que llega de tus otros equipos sigue la misma regla, con la hora y el autor de quien lo escribió allá.

### Cuánto tiempo se guardan

**30 días** por defecto.
Se cuentan desde que la versión fue reemplazada, no desde que la escribiste.
Así siempre puedes volver a como estaba el documento al comienzo del plazo.

**Cambiar el plazo**

1. Abre **Configuración › Documentos y firma › Historial de documentos**.
2. En **Guardar las versiones anteriores**, elige **1 día**, **5 días**, **15 días** o **30 días**.

- Cada equipo tiene el suyo.
- Al abrir Tisty, como mucho una vez al día, se van las versiones que pasaron el plazo. Un plazo más corto se aplica en esa revisión.
- Por ejemplo, si pasas de 30 a 5 días, en la siguiente revisión se borran las versiones reemplazadas hace más de 5 días. Las de los últimos 5 se quedan.

Dos se quedan siempre, tengan la edad que tengan:

- **La más reciente.** La última versión anterior de cada documento no vence, aunque el documento lleve meses sin cambiar. Un documento quieto conserva siempre su vuelta atrás.
- **La que deshace el último cambio:** lo que te devolvería **Volver a lo que decía antes**.

### Vaciar el historial

1. Al pie de la lista, presiona **Vaciar el historial**.
2. Te pregunta antes, porque no se puede deshacer.
3. Se borran de este equipo todas las versiones anteriores de ese documento, también la que permite deshacer el último cambio.

Lo que el documento dice ahora queda como está.

**Para qué sirve**

Para un texto que borraste a propósito.
Por ejemplo, pegaste en «Datos del seguro» un número que no debía quedar ahí y lo quitaste.
Mientras no vacíes el historial, ese número sigue en la versión de antes.

- Vacía el historial.
- Si sincronizas, hazlo también en cada equipo donde ese texto alcanzó a estar, porque cada uno guarda sus propias versiones.
- Los respaldos que hiciste entretanto lo conservan. Mira [Privacidad](Privacidad#qué-se-guarda).

### En tus otros equipos

**Las versiones no se sincronizan.**

Cada equipo guarda lo que se reemplazó en él, también lo que reemplazó un cambio llegado de otro equipo.
Y las poda con su propio plazo.

- **Una versión que guarda otro equipo** aparece en la lista mientras dura el plazo. Sale como **No está en este equipo; lo guarda** y el nombre de ese equipo, por ejemplo «No está en este equipo; lo guarda Portátil de Mario». Su texto está solo allá, así que aquí no se lee ni se recupera: ábrela en ese equipo.
- **Un equipo nuevo empieza sin versiones anteriores,** aunque reciba todos tus documentos. Lo que ese equipo cambie desde ahí, lo guarda.
- **Para llevarlas a otra máquina,** usa un [respaldo](Sincronizar-y-respaldar#respaldos). El zip las lleva, y restaurarlo cambia las de ese equipo por las que trae.

### Casos especiales

- **Borrar un documento para siempre**, al vaciar la papelera o pasados sus 30 días, borra también sus versiones, en cada equipo. Si quieres conservar una, vuelve a ella o cópiala antes.
- **Una página de tarea** tiene sus propias versiones, en **Versiones de esta página**. Volver a una trae sus palabras, nunca quita pasos (más arriba).
- **El [Diario](#diario)** también guarda versiones en este equipo, que cuentan para lo que guarda tu equipo y tus respaldos, pero su vista no tiene la fila **Historial**: no se listan desde la ventana.
- **Un documento archivado o bloqueado, y la página de una tarea cerrada,** muestran sus versiones pero no ofrecen **Volver a esta versión**. Para volver a una:
  - desarchiva o desbloquea el documento (o su carpeta archivada, o el documento bloqueado del que es página),
  - o reabre la tarea con **Reabrir**.
- **Restaurar un respaldo** cambia las versiones de este equipo por las del zip, y su plazo vuelve a contar desde ese día.
- **Tu agente nunca lee las versiones del Diario**, ni con el Diario abierto a los agentes. Las de cualquier otro documento sí puede listarlas, leerlas y volver a ellas, pero no vaciar el historial: mira [[Herramientas MCP|Herramientas-MCP#versiones-anteriores-de-un-documento]].
- **Cada página de un libro y tu hoja de [Ideas](#ideas)** guardan sus propias versiones, como cualquier documento. La fila de una página dice **Historial**; **Versiones de esta página** es solo de la página de una tarea.
- **Un documento de la carpeta [[Agentes|Carpeta-AGENTS]]** guarda sus versiones igual. Su ficha las abre con **Historial**, que también lista las copias del archivo de tu agente tal como estaba en disco, guardadas solo en este equipo. Su comparación con lo **Aprobado** lee de este historial. Si lo vacías, o la versión aprobada pasa el plazo, la ficha te pide leer el texto entero antes de aprobar.
- **Compartir o exportar** un documento nunca lleva sus versiones: ni un enlace de Folio, ni un `.tistyx`, ni una exportación. Solo un respaldo completo las lleva.
- **Al actualizar desde un Tisty sin historial,** la copia que cada documento guardaba de su texto anterior pasó sola a ser su primera versión.

### Con tu agente

También vuelves atrás sin abrir la lista.
Cuando algo escribe en el documento que tienes abierto, la barra te ofrece **Volver a lo que decía antes**.

Puedes pedírselo a tu agente en tus palabras: «vuelve “Paseos de Rina” a como estaba antes de tu cambio de ayer».

- Un agente lista, lee y recupera las mismas versiones.
- Nunca puede vaciarlas: eso es tuyo.
- Lo hace con `workspace_read` y `doc_edit` (`mode: "restore"`).

Cómo lo hace, con ejemplos, está en [Herramientas MCP](Herramientas-MCP#versiones-anteriores-de-un-documento).

## Sacar documentos

Un documento sale entero.
Cada conversión está en [Convertir a y desde Markdown](Convertir-a-y-desde-Markdown).

**Las formas de sacarlo**

- **Copiar como Markdown**: Markdown estándar, listo para cualquier otro editor.
- **Exportar como Markdown…**, en el menú del documento, lo escribe en la carpeta que elijas. Quedan archivos de Markdown estándar, con sus páginas y adjuntos al lado. Un enlace a una de sus páginas apunta al archivo de esa página.
- **De Markdown a HTML**: **Exportar como HTML…**, en el menú del documento, hace una sola página web que viaja sola.
- **De Markdown a Word**: **Exportar como Word…** hace un `.docx` con sus títulos, listas, tablas e imágenes. Cada diagrama entra como la imagen que muestra la página; los widgets y las fórmulas van como su código.
- **Exportar para Tisty…** lo guarda en un archivo `.tistyx`. Además lleva lo que Markdown no sabe decir: las carpetas con su orden, icono y color, de qué documento cuelga cada página, qué está archivado y el alias con que se firmó. Incluye un `README.txt`, para que quien lo reciba pueda leer los documentos sin Tisty y sepa dónde encontrar Tisty si quiere lo demás.
- **De Markdown a PDF**: mira [Páginas y PDF](Páginas-y-PDF#el-pdf-propio-de-tisty).

**Exportarlos todos**

Tisty te pregunta para quién son:

- **Para dárselo a alguien**: sale abierto, y lo lee quien tenga el archivo.
- **Para otro equipo mío**: sale cerrado con seis dígitos, para que nadie más lo lea.

Un documento o una carpeta salen abiertos sin preguntar.

**Con tu identidad, el paquete sale firmado**

Cuando ya tienes tu identidad (**Configuración › Seguridad**), todo paquete sale firmado con tu llave.

- Otro Tisty tuyo lo toma como tuyo, cerrado o no.
- El Tisty de otra persona lo toma como escrito por ti. Muestra tu nombre con tu huella, para que pueda compararla con la que tú ves.
- Si algo de adentro cambió en el camino, entra como de un extraño, y Tisty avisa que la firma no calza.
- Un Tisty donde nadie ha creado ni escrito todavía una identidad pregunta antes de abrir un paquete firmado:
  - Si escribes primero tu frase, en **Configuración › Seguridad**, llega como tuyo.
  - Si lo abres igual, llega como de quien lo firmó, para siempre.

**Sin tu identidad, el paquete sale sin firma**

- Uno abierto entra como de otra persona, aunque lo hayas escrito tú. La excepción es el mismo almacén que lo hizo.
- Uno cerrado, cuando el número lo abre, pregunta si lo cerraste tú:
  - **Lo cerré yo** lo trae como tuyo.
  - **Me lo dio otra persona** lo trae como de un extraño.
- Si vuelve al mismo almacén que lo cerró, no pregunta: el almacén lo reconoce por su sello.

**Quién editó lo que compartiste**

Un paquete firmado lleva además quién editó cada documento que compartiste por Folio.

- Los detalles del documento los muestran en **Quién lo editó**, cada uno con su huella, según quien te pasó el paquete.
- Nada comprueba si esas llaves se retiraron después.

En cualquier caso, ni una línea de la historia viaja dentro.

## Con tu agente

Los documentos son donde el agente de IA que conectas por [[MCP|Agentes-y-MCP]] guarda lo que sabe.
Cómo los lee es lo que lo mantiene barato.

- **Un documento vivo por tema.** Abre con lo que rige hoy. Después vienen el tema, lo que queda fuera de alcance, las decisiones fechadas con su porqué y su historia. Una decisión reemplazada queda tachada, no borrada. El agente respeta las decisiones en vez de reabrirlas.
- **Se corrige en su lugar.** El agente reescribe el pasaje que cambió en vez de apilar una segunda copia junto a la primera. Y no puede escribir encima de una versión que cambiaste después de que la leyó.
- **Primero el índice, después una sección.** El agente lee los títulos de un documento y cuánto pesa cada sección. Después pide solo la parte que necesita. Un documento pedido entero que pasa de unos 12 000 caracteres vuelve como su índice.
- **Páginas para lo largo.** Ninguna escritura lleva más de 64 000 caracteres. Así, una bitácora larga queda en temas y páginas, no como un muro de texto.
- **Un resumen para el siguiente.** Después de leer un documento largo, el agente puede dejar un resumen. El próximo agente elige con él. Si el documento cambia, el resumen queda marcado como desactualizado.

Más en [Un día con tu agente](Agentes-y-MCP#un-día-con-tu-agente).

## Compartir

![Comparte lo que sabes, cifrado: se cifra en tu equipo antes de salir y va firmado por ti, se abre en cualquier navegador sin cuenta y se va solo tras los días sin uso que elijas](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/web/es-08-folio.png)

Cuando otra persona necesita lo que sabes (tu PO, el QA que llega al proyecto, otro equipo), le entregas el documento.
Compartir pasa por Folio, un servicio aparte de Tisty.

**Compartir un documento**

1. En el panel junto al documento, busca la fila **Compartido** y presiona **Compartir…**.
2. Tisty lee un archivo firmado pequeño para saber si Folio ya abrió.

**Si Folio todavía no abrió**

- Tisty te lo dice, con un enlace a [tisty.cl](https://tisty.cl).
- Nada de tu documento sale de este equipo.
- Las salidas de más arriba siguen sirviendo para entregárselo a alguien.

**Si ese archivo no se puede alcanzar**

Tisty lo dice y ofrece reintentar.

**Si Folio ya abrió**

1. Si este equipo todavía no tiene tu identidad, primero la creas. Es la llave que firma lo que compartes, respaldada con tu frase de 24 palabras.
2. La primera vez, aceptas los términos de Folio.
3. Eliges qué puede hacer la otra persona y cuánto dura.
4. Recibes un link.

**Un documento en varios idiomas**

Los idiomas aparecen con una casilla cada uno:

- El que compartes siempre va.
- Puedes dejar fuera otro tuyo.
- Uno escrito por otra persona se queda aquí.

**Si Folio cambia sus términos**

Compartir y Sincronizar te piden aceptar los nuevos apenas se puedan verificar.
Mientras tanto, sigues compartiendo con los que aceptaste.

**Enviar los cambios**

Cuando un documento ya está compartido, su fila tiene **Sincronizar**. Nada sube hasta que lo presionas.

- Envía solo lo que cambió.
- Si nada cambió, solo trae una versión más nueva que haya enviado otra persona.
- Folio acepta una nueva versión de cada documento tras una espera corta.
- También acepta unos pocos documentos nuevos al día, contando cada documento que cita.
- Mientras dura una espera, el botón dice cuánto falta y si hay cambios pendientes.
- Antes de compartir, el diálogo te avisa si un documento y lo que cita no caben hoy.

**Quiénes lo editaron**

Su fila dice quién lo creó, quién lo editó por última vez y todos los que lo editaron.

- Cada uno aparece con el nombre que eligió, firmado por su propia llave.
- Un ✓ marca al creador de Tisty.
- Quien edita con el link de editar elige entre su alias y su nombre.

**Quitar el poder de editar**

Para quitárselo a todos los que tienen el link:

1. Presiona **Cambiar el link de editar**.
2. El link de ellos deja de enviar versiones. Se quedan con sus copias.
3. Dale el link nuevo a quienes deban seguir editando.

**Si te llegó por un link de lectura**

Lo que te llegó sigue siendo una copia tuya.
Sincronizar le trae las versiones nuevas.
Solo un link de editar te deja enviar las tuyas.

**Si vuelves a compartirlo**

Si dejas de compartir un documento que otros editaron y después lo vuelves a compartir, el diálogo te recuerda primero quiénes fueron.

**Los idiomas de un documento compartido**

- En un documento compartido para editar, cada idioma tiene su propio link de editar.
- El link que entregas los alcanza todos: quien lo abre edita todos los idiomas que compartiste.
- **Cambiar el link de editar** los cambia todos de una vez.
- Abrir un link, de leer o de editar, trae todos los idiomas del documento, hasta 20, unidos como uno solo.
- Muestra el idioma en que usas Tisty, si el documento lo tiene.
- Un idioma que no dice pertenecer a ese documento, o que su dueño no revisó, se queda en Folio.
- Sincronizar trae aparte la versión más nueva de cualquiera de sus idiomas, como hace con el documento.

**Un idioma que suma otra persona espera tu revisión.**

Alguien que edita con tu link de editar suma un idioma.
Ese idioma queda como propuesta: quienes leen no lo ven hasta que lo mantengas.

1. La fila **Compartido** nombra cada idioma así: «Inglés lo sumó alguien que edita y espera que lo revises».
2. Presiona **Revisar Inglés…**. Lo ves como lo guarda Folio: quién lo sumó, su título, sus palabras y sus imágenes.
3. Elige:
   - **Mantener** firma esa misma versión.
   - **Dejar fuera** lo aparta. Solo tú puedes volver a leerlo, con **Volver a revisar Inglés…**.
4. Tu decisión sale con el próximo **Sincronizar**.

Lo que conviene saber:

- Si el idioma cambia después de mantenerlo, la fila lo dice. **Revisar los cambios en Inglés…** muestra la versión nueva frente a la que mantuviste.
- Quien sumó el idioma ve en su fila si todavía no lo revisas, si lo mantienes o si lo dejaste fuera.
- Quienes leen ven, junto a un idioma que sumó otra persona, quién lo tradujo y quién lo revisó.
- **Cambiar el link de editar** nombra los idiomas de otros que mantienes y ofrece **Cambiarlo y dejarlos fuera**.
- **Traducir a…** bajo el link de editar de otra persona avisa que el idioma nuevo será una propuesta que revisa su dueño.

## Tu alias

1. Abre **Configuración › Documentos y firma**.
2. Escribe un alias. Es opcional, y lo eliges tú.
3. Cada documento queda firmado con él. Lo que llega de otra persona conserva el suyo.

Tu alias viaja con tu sincronización y dentro de cualquier paquete.
Elige un nombre que no te moleste que otros lean.
Nunca se te pide tu nombre real.

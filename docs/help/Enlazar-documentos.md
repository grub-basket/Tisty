# Enlazar documentos

Durante años guardé lo que sabía en notas sueltas.
Lo difícil no era escribirlas. Era volver a encontrarlas cuando una nota necesitaba a otra.
La ficha del veterinario sabía el horario. La ficha de Rina sabía sus vacunas. Nada las unía.
En Tisty, un documento nombra a otro con dos corchetes. Y el otro sabe quién lo nombró.

En esta página ves cómo:

- enlazar un documento con otro, o con una sección de otro;
- ver adónde lleva un enlace sin salir de donde estás;
- saber quién enlaza a un documento.

Citar una tarea dentro de un documento, y crear una desde ahí, está en [[Tareas en documentos|Tareas-en-documentos]].
Todo lo que enlazas entra en [[la red de Brainsty|Red-de-Brainsty]].

![El menú que abren dos corchetes en la ficha de Rina, antes de escribir nada más: los documentos que puedes enlazar, uno por línea](https://raw.githubusercontent.com/rgdevment/Tisty/main/app/src-tauri/resources/guide/es/enlazar.png)

## Cuándo te sirve

- **Un tema que se apoya en otro.** «Rina» nombra a «Veterinaria» cuando cuenta la vacuna anual. Quien lee la ficha de Rina llega en un clic al horario de Marisol.
- **Un índice propio.** Un documento «Casa» enlaza a «Seguro del auto», «Condominio» y «Recetas». Es una puerta de entrada que armas tú.
- **Una decisión con su fuente.** Las actas del condominio enlazan a la sección del reglamento que se discutió. No al reglamento entero.
- **Saber qué se rompe si cambias algo.** Antes de reescribir «Veterinaria», mira **Enlazado desde**. Te dice qué documentos y qué tareas la nombran.

## Enlazar a otro documento

Quieres que una frase lleve a otro documento.

1. En el documento, ponte donde quieres el enlace y escribe `[[`.
2. Sigue con unas palabras del título: `[[vete`.
3. Tisty te ofrece hasta ocho documentos que calzan. Cada uno lleva su carpeta al lado.
4. Elige uno con las flechas y `Enter`, o con un clic.

Queda un enlace con el título del documento, así:

```markdown
[Veterinaria](tisty:doc/…)
```

Los `[[ ]]` no quedan escritos: eran solo la forma de pedirlo.

**Qué te ofrece el menú**

- No mira acentos ni mayúsculas.
- Primero salen los que empiezan así. Después, los que escribiste hace poco.
- Con `[[` solo, te muestra los últimos que escribiste.
- No te ofrece el documento que estás escribiendo, ni los archivados.
- Un documento en varios idiomas aparece una vez, en el idioma de la app.

**Si después cambias el nombre**

El enlace apunta al documento, no a su nombre.
Si mañana lo renombras «Veterinaria de Rina y Roger», el enlace sigue llegando.
El texto que se ve es el que había cuando lo escribiste. Lo cambias como cualquier otra palabra.

**Dónde funciona**

Funciona igual en la página que lees y escribes.
También en la vista **Markdown** (`Ctrl`/`⌘` + `E`), donde ves el enlace con todas sus marcas.

## Enlazar a una sección

Una sección es lo que hay bajo un título del documento. Para llegar justo ahí:

1. Escribe `[[`, unas palabras del título del documento y `#`: `[[Veterinaria#`.
2. Tisty te muestra los títulos de ese documento.
3. Sigue escribiendo para acotar: `[[Veterinaria#hor`.
4. Presiona `Enter`. Queda un enlace como `[Veterinaria › Horarios](tisty:doc/…#horarios)`.

Se abre como cualquier enlace y llega a esa sección:

- `Ctrl` + clic, o `⌘` + clic en un Mac;
- un clic a secas, donde solo se lee.

**Si la sección ya no existe**

Quizás cambiaste su título o la borraste.
El enlace no se rompe: abre el documento al comienzo.

## Ver adónde lleva, sin irte

1. Deja el puntero sobre un enlace a otro documento.
2. Aparece su vista previa: las primeras líneas del documento.
3. Si el enlace apunta a una sección, ves esa sección.

Te sirve para confirmar que es el que buscabas.
O para leer un dato rápido sin perder el lugar donde estabas escribiendo.

![La vista previa del enlace a «Veterinaria», abierta sobre la ficha de Rina: sus secciones Vacunas, Horarios y Contacto](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/help/es-vista-previa.png)

**Para abrirlo, en un documento que puedes escribir**

- Un clic deja el cursor en el enlace, para que lo corrijas.
- `Ctrl` + clic (`⌘` + clic en un Mac) lo abre.

**Para abrirlo, en uno que solo se lee**

Por ejemplo, una tarea cerrada o un documento archivado.
Basta un clic.

## Quién lo enlaza: Enlazado desde

1. Abre el documento.
2. En el panel de al lado, busca la fila **Enlazado desde**.
3. Ves cada documento y cada tarea que lo cita o lo menciona.
4. En un documento, ves también bajo qué sección lo hace («En: Vacunas»).
5. Un clic abre ese documento en esa sección.

![El panel junto a «¿Qué es Tisty?»: arriba su índice y, debajo, Enlazado desde con 4 documentos, cada uno con la sección donde lo enlaza, como «Brainsty: todo unido», «En: La red»](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/help/es-enlazado-desde.png)

- **Cuenta las dos formas.** Un enlace dentro de una frase es una mención. Una tarjeta, sola en su párrafo, es una cita. Las dos aparecen aquí. La página de una tarea tiene la misma fila.
- **Se arma en segundo plano.** Tisty lee cómo se enlazan tus documentos sin frenar lo que haces. Un enlace recién escrito aparece a los pocos segundos.
- **La primera vez.** Mientras lee, la fila dice «Tisty todavía está leyendo cómo se enlazan tus documentos».
- **Si nadie lo enlaza.** La fila dice «Todavía ningún documento ni tarea enlaza aquí».
- **Doce a la vista.** Si muchos lo enlazan, ves los primeros doce. **Ver las 15**, con la cifra real, muestra el resto.
- **Nunca se nombra a sí mismo.** Un documento que se enlaza a sí mismo no aparece en su propia fila.

## Un ejemplo: la ficha de Rina

Marisol, la veterinaria, cambió sus horarios. Quieres que la ficha de Rina lleve a ellos.

1. Abres «Rina».
2. En la sección **Vacunas** escribes: «La anual toca en noviembre; los horarios de la consulta están en ».
3. Sigues con `[[Veterinaria#hor`.
4. Presionas `Enter`. La frase termina en el enlace **Veterinaria › Horarios**.
5. Dejas el puntero sobre el enlace. La vista previa muestra la tabla de horarios. Confirmas que el sábado abre hasta las 13:00.
6. Abres «Veterinaria». En el panel, **Enlazado desde** ya nombra «Rina», con «En: Vacunas».
7. Meses después renombras «Veterinaria» a «Veterinaria de Rina y Roger». El enlace de la ficha sigue llevando a la misma sección.

## Lo que conviene saber

- **`[[#2]]` es otra cosa.** Un número detrás de `#` sigue nombrando el segundo paso de la página de una tarea. O la segunda etapa de una lista de esa hoja, como siempre.
- **Dos corchetes con un nombre suelto.** Escribes `[[La cartilla de Rina]]` tal cual, sin elegir del menú. Queda como una ficha con ese nombre, sin enlazar. Si exactamente un documento lleva ese título, Brainsty lo cuenta igual como mención. Así llegan, por ejemplo, las notas que traes de Obsidian: mira [[Convertir a y desde Markdown|Convertir-a-y-desde-Markdown]].
- **En otro equipo.** El enlace viaja con el documento al sincronizar. Si el otro documento todavía no llega a ese equipo, el enlace queda escrito tal cual. Abre en cuanto el documento llega.
- **Un documento archivado** sigue abriéndose desde un enlace que ya existía. Se lee, pero no se escribe hasta que lo desarchivas. Para enlazarlo de nuevo con `[[`, desarchívalo primero.
- **Fuera de Tisty.** **Copiar como Markdown** y **Exportar como Markdown…** dejan un enlace a otro documento como su texto. Es porque `tisty:doc/…` no significa nada en otro editor. Al exportar, un enlace a una de las páginas del documento se conserva y apunta al archivo de esa página. El PDF y Word muestran el texto del enlace.
- **Una tarjeta en vez de un enlace.** Quieres que otro documento se vea como tarjeta, con su título y sus primeras palabras. En el menú `/`, abre **Página o documento** y elige **Un documento**. O deja el enlace solo en su párrafo. Mira [[Documentos]].
- **Lo que enlaza tu agente.** Un agente nombra un documento por su título exacto entre comillas. Tisty lo enlaza al guardar, igual que si lo hubieras hecho tú: mira [[Cómo trabaja un agente|Cómo-trabaja-un-agente]].

## Para seguir

- [[Tareas en documentos|Tareas-en-documentos]]: citar una tarea como tarjeta viva y crear una con `/`.
- [[La red de Brainsty|Red-de-Brainsty]]: todos tus enlaces dibujados juntos.
- [[El editor|Editor-Markdown]]: el menú `/`, la barra y los atajos al escribir.
- [Enlaces](https://markdown.tisty.app/es/enlaces) y [referencias](https://markdown.tisty.app/es/referencias) en la guía de Markdown de Tisty ↗

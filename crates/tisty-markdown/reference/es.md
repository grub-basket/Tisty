# Markdown de Tisty

Un documento de Tisty es un archivo `.md` normal. Lo que lleva es Markdown: CommonMark con lo que le agrega GitHub, más unas pocas palabras cortas propias de Tisty para lo que Markdown no sabe decir: el color de un rotulador, un subrayado, un icono, una sección que se pliega. Esta página las reúne todas: para qué sirve cada una, cómo queda escrita en el archivo, cómo se lee y las reglas chicas que deciden cuándo cuenta. La ayuda sobre las tareas, los agentes por MCP y el resto de Tisty está en [www.tisty.app/es/ayuda](https://www.tisty.app/es/ayuda/).

Nada de esto hay que aprenderlo de memoria. El menú `/` y la barra del editor lo escriben todo por ti; esto es lo que encuentras si abres el archivo en otra parte, o si quieres escribirlo a mano.

## De un vistazo

| Qué | Se escribe | GitHub | CommonMark |
| :-- | :-- | :-: | :-: |
| [Propiedades](#propiedades) | `---` `title:` `tags:` … `---` | como tabla | como raya y texto |
| [Títulos](#títulos) | `# Título` … `###### Título` | sí | sí |
| [Negrita, cursiva, tachado, código](#negrita-cursiva-tachado-y-código) | `**n**` `*c*` `~~t~~` `` `c` `` | sí | salvo `~~t~~` |
| [Subrayado](#subrayado) | `++palabras++` | no | no |
| [Rotuladores](#rotuladores) | `==palabras==` `==palabras=={green}` | no | no |
| [Enlaces](#enlaces) | `[palabras](https://…)` `[palabras][uno]` `https://…` | sí | salvo una `https://…` suelta |
| [Saltos de línea](#párrafos-y-saltos-de-línea) | una línea por línea | las junta | las junta |
| [Espacios seguidos](#párrafos-y-saltos-de-línea) | `uno   dos` | los junta | los junta |
| [Líneas en blanco de más](#párrafos-y-saltos-de-línea) | un párrafo con solo `&nbsp;` | sí | sí |
| [Listas y etapas](#listas) | `- elemento` `1. elemento` `- [ ] etapa` | sí | listas, no etapas |
| [Citas y avisos](#citas-y-avisos) | `> palabras` `> [!NOTE]` | sí | citas, no avisos |
| [Secciones plegables](#secciones-plegables) | `:::details Título` … `:::` | no | no |
| [Etiquetas](#etiquetas) | `#contrato` | como texto | como texto |
| [Iconos](#iconos) | `::dog orange::` | no | no |
| [Emojis](#emojis) | `🎉` o `:tada:` | sí | solo `🎉` |
| [Otros documentos y páginas](#otros-documentos-y-páginas) | `![Título](tisty:doc/…)` | no | no |
| [Adjuntos](#adjuntos) | `![Etiqueta](archivo-1a2b3c4d.pdf)` | no | no |
| [Referencias](#referencias) | `[[Nombre]]` `[[#2]]` | no | no |
| [Notas al pie](#notas-al-pie) | `[^1]` … `[^1]: nota` | sí | no |
| [Código](#bloques-de-código) | ` ```lenguaje title="nombre" ` | sí | sí |
| [Diagramas](#diagramas-fórmulas-y-widgets) | ` ```mermaid ` | sí | como código |
| [Fórmulas](#diagramas-fórmulas-y-widgets) | ` ```math ` `$x$` `$$x$$` | sí | no |
| [Widgets](#diagramas-fórmulas-y-widgets) | ` ```widget ` | como código | como código |
| [Tablas](#tablas) | `\| a \| b \|` | sí | no |
| [Tipos de columna](#tipos-de-columna) | `\| Precio {money CLP sum} \|` | como texto | no |
| [Saltos de página](#saltos-de-página) | `---` | como raya | como raya |
| [Comentarios y entidades](#comentarios-y-entidades) | `<!-- nota -->` `&copy;` | sí | sí |

Donde la tabla dice *no*, un lector que sigue solo GitHub o solo CommonMark muestra las palabras tal como están escritas, así que no se pierde nada: `++palabras++` se sigue leyendo, y `::dog::` sigue siendo un perro.

## Propiedades

Un bloque de propiedades al principio del archivo, entre dos líneas `---`, como lo escriben muchas herramientas de Markdown (también se le dice front matter):

```markdown
---
title: Vacunas de Rina
tags: [rina, veterinaria]
fuente: la libreta de la veterinaria
---
```

- Se guarda tal como está escrito. La página no lo muestra: las propiedades aparecen en el panel de al lado, bajo **Detalles**, donde **Editar** lo abre en su propia ventana, tal como está escrito.
- `title:` es el [título](#el-título) del documento.
- `date:` es el día del que habla el documento, como `2026-12-06`, y puede llevar su hora después. Se muestra bajo el título, en pantalla y en el PDF, la página web y el Word, salvo con **Hojas** encendido; un documento que no la tiene muestra el día en que se creó. El calendario bajo el título la escribe, y elegir el día en que se creó la quita. Todos los idiomas de un documento dicen la misma.
- `tags:` (o `tag:`) guarda el documento bajo cada una, igual que escribir `#rina` en una frase: es la misma etiqueta de las dos maneras. Sirve una lista entre corchetes, palabras separadas por comas o un `- elemento` por línea, con `#` o sin él.
- `fuente:`, en el ejemplo de arriba, es una propiedad tuya, como cualquier otra que escribas: Tisty la guarda y la muestra en **Detalles**, pero no lee nada de ella. Dónde nació una tarea no es una propiedad. Cuando creas una tarea con **Una tarea nueva** en «Veterinaria», o conviertes en tarea una idea de Ideas, Tisty guarda en la tarea el documento y la sección de donde salió, como `archivo#sección`. Ese origen es lo que nombra la fila **Nació en** de la tarea, y lo que la dibuja junto a ese documento en Brainsty. El origen que da un agente al anotar una tarea, el id de un mensaje o el enlace de un hilo, solo dice dónde lo leyó: no nombra ningún documento y no dibuja nada.
- El bloque solo cuenta al principio: la primera línea es `---`, la de abajo tiene palabras, y lo cierra un `---` o `...`. En cualquier otra parte, `---` es un [salto de página](#saltos-de-página).
- `paper:` es la hoja en que se imprime el documento: `letter` (Carta), `folio` (Oficio, 216 × 330 mm) o `tabloid` (Tabloide), y A4 cuando no está. **Papel** en el panel ofrece A4, Carta y Oficio; `tabloid` se conserva si está escrito, y solo entonces se ofrece. `sheets: on` dibuja la página en esas hojas, y `orientation: landscape` las pone en horizontal. **Papel** y **Hojas** en el panel las escriben, y al quitarlas no queda nada escrito.
- `design:` es cómo se ve el documento: `bosque`, `coral`, `fiordo` o `violeta`, uno propio, y el de siempre cuando no está. Uno propio dice su fondo, sus títulos, su cuerpo y su letra, como `own/arena/vino/cafe/lora`; un nombre que Tisty no conoce ahí se lee como el primero de su lista. Fondo `papel`, `arena`, `durazno`, `rosa`, `lavanda`, `cielo`, `menta` o `salvia`; títulos `grafito`, `vino`, `teja`, `ocre`, `pino`, `petroleo`, `anil` o `ciruela`; cuerpo `tinta`, `cafe`, `noche`, `musgo`, `uva` o `humo`; letra `sans` (la del sistema), `inter`, `atkinson`, `nunito`, `grotesk`, `source_serif`, `lora`, `fraunces` o `caveat`. Cada uno tiene sus colores claros y los oscuros, y sigue a la ventana; se imprime con los claros, sobre papel blanco. Las líneas de color del panel la escriben, y con la primera, **Default**, no queda nada escrito. Un nombre que Tisty no conoce queda escrito y no hace nada. Un enlace a `tisty:design/coral` le pone ese diseño al documento al presionarlo.
- `lang:` es el idioma en que está escrito el documento, con una etiqueta como `es`, `en` o `pt-BR`. Un documento en varios idiomas es un documento por idioma, que Tisty muestra como uno solo con un selector entre ellos: **Traducir a…** escribe la copia para traducir con su `lang:`, y **Unir con su otro idioma…** pregunta el que le falte a cada documento, nombrándolo. `translationKey:` es lo que un idioma lleva fuera de Tisty para encontrar a los demás cuando vuelve; Tisty lo escribe al salir y lo lee al entrar.
- `agent:` marca un **documento de agente**: una regla, una skill o la memoria de un agente de IA. Dentro de la carpeta **Agentes**, y solo mientras sincroniza, Tisty lo escribe en el archivo que ese agente lee; en cualquier otra parte la línea se guarda pero no se escribe nada. El valor es `nivel/tipo/nombre`, como `claude/rule/CLAUDE.md` o `global/skill/pdf/SKILL.md`. El nivel es `global` (va a todos los agentes) o uno solo (`claude`, `codex`, `copilot`, `gemini`, `cursor`, `dsh`); el tipo es `rule`, `skill`, `memory` o `hook` (un hook solo en el nivel `global`); el nombre es la ruta del archivo dentro de la carpeta del agente. Después pueden ir marcas que conservan el archivo byte a byte: `crlf`, `as-is`, `bom` y `open-end`, como en `agent: [copilot/rule/copilot-instructions.md, crlf, bom]`, y `on-` seguido del identificador de un equipo lo escribe solo en ese. La página no lo muestra: el documento se abre en su propia ficha, que muestra el tipo, el destino, el estado y los respaldos sobre el texto. El cuerpo es el archivo tal cual: si es código va en un bloque de código, y si el archivo trae sus propias propiedades, como un `SKILL.md`, se muestran como campos.
- Fuera de esas, Tisty solo escribe `task:`, una vez, en el documento de una tarea, y `agent:` al traer el archivo de un agente o con **Documento nuevo** en **Global** o en la carpeta de un agente. Ningún agente escribe ni cambia una línea `agent:`. Una etiqueta que agrega va en el texto como `#etiqueta`.
- Un bloque de más de 4 KiB, con más de 32 propiedades o con un valor de más de 500 caracteres se guarda tal cual, pero no se lee nada de él. Solo se leen propiedades simples: `clave: valor`, una lista entre corchetes o líneas `- elemento`.

### Las propiedades de una tarea

Una tarea y un documento guardan palabras, pero por razones distintas. Una tarea termina: es algo por hacer, y cuando se hace pasa al archivo, donde se sigue encontrando y leyendo —qué se intentó, qué funcionó, cómo se resolvió—. Un documento perdura: una receta, un procedimiento, una referencia, las notas de un cliente; se consulta una y otra vez, crece con los años y rara vez se archiva. Lo que hay que hacer es una tarea; lo que se va a volver a consultar es un documento.

Las palabras de una tarea viven en un documento propio, que lleva una línea fija con la tarea a la que pertenece. Lo que cambia seguido se queda con la tarea, así que marcarla desde el celular nunca mueve el documento: el día, la fecha límite, los recordatorios, la lista, la prioridad y cómo se repite. Cuando el documento sale de Tisty —exportado o leído por un agente— todo eso sale escrito como propiedades, y un documento que entra con ellas se las pasa a su tarea.

```markdown
---
task: 01M563T6T541A3Q2PP5YQW5XK1
scheduled: 2026-09-28
due: 2026-10-03
remind: [2026-10-02T09:00]
list: casa
priority: do
repeat: every year from due
tags: [salud]
---
```

- `task:` es el id de la tarea. Tisty lo escribe una vez, al crear el documento, y nunca lo cambia.
- `scheduled:` es el día en que se piensa hacer; `due:` es el día en que vence. Un día solo, `2026-10-03`; un día y una hora donde estás, `2026-10-02T09:00`; o uno fijo a una zona, `2026-10-02T09:00[Europe/Madrid]`.
- `remind:` es una lista de días con hora.
- `list:` es el nombre de la lista, y `priority:` es `do`, `decide`, `delegate` o `minor`.
- `repeat:` se escribe de una sola manera, para que siempre se lea igual: `every week from due`, `every 2 months from done until 2026-12-31`. `from due` cuenta desde la fecha que tenía; `from done`, desde el día en que se completó.
- `tags:` funciona como en cualquier documento.

## El título

La primera línea con palabras es el título del documento, salvo que sus [propiedades](#propiedades) digan otro con `title:`. No hay que ponerle nombre en ninguna parte. Para encontrarla, Tisty se salta la marca de un aviso y las vallas de código.

```markdown
# Vacunas de Rina
```

## Títulos

Seis niveles, de `#` a `######`, siempre seguidos de un espacio. El menú `/` ofrece los tres primeros.

```markdown
## Vacunas

### Antirrábica
```

- `# Hola` es un título; `#Hola`, sin espacio, es una [etiqueta](#etiquetas).
- Para empezar una línea con un `#` que no sea ninguna de las dos, escribe `\#`.

## Párrafos y saltos de línea

Una línea en blanco empieza un párrafo nuevo. Un salto de línea simple se queda como salto: lo que escribes en la línea siguiente se dibuja en la línea siguiente, en el mismo párrafo.

```markdown
Una línea termina donde tú la terminas.
Esta línea es del mismo párrafo, una más abajo.

Este ya es un párrafo nuevo.
```

GitHub junta esas dos líneas en una cuando muestra un archivo; Tisty las deja separadas. Una barra invertida al final de la línea la corta en todas partes.

Escribiendo en un bloque, `Enter` deja esa línea en blanco y empieza un párrafo, y `Shift` + `Enter` corta la línea con una barra invertida al final, que la corta en cualquier lector. En un título, que no admite cortes, empieza la línea siguiente.

Varios espacios seguidos dentro de una línea se quedan como los escribes, y Tisty los dibuja todos. GitHub y CommonMark los juntan en uno; al exportar a Markdown estándar, Tisty escribe los que sobran como `&nbsp;` para que se vean igual. Al principio y al final de una línea, al final de un párrafo y en los bordes de una celda no cuentan, y cuatro espacios al empezar una línea la vuelven código.

Varias líneas en blanco seguidas cuentan como una, así que cada línea en blanco de más se guarda como un párrafo que solo tiene `&nbsp;`. Escribiendo, `Enter` sobre una línea en blanco lo escribe por ti, fuera de listas, citas y tablas, y la primera letra que escribes en él ocupa su lugar. Lo que llega de otra parte con `<br>` (pegado, importado o enviado por un agente) se convierte al entrar: un `<br>` solo en su línea pasa a ser uno de esos párrafos, y uno entre palabras corta la línea con la barra invertida. El `<br>` que alguien escribe a mano en un documento queda como está.

Para escribir una línea que si no empezaría otra cosa (un título, una lista, una cita), pon una barra invertida delante: `\#`, `\-`, `1\.`, `\>`.

## Negrita, cursiva, tachado y código

```markdown
**Negrita**, *cursiva*, ***las dos a la vez***, ~~tachado~~ y `código suelto`.
```

- Una marca que toca un espacio por dentro no es marca: `** negrita **` queda tal cual, y `5 * 3` también.
- Una palabra unida con guiones bajos, como `snake_case` o `__dunder__`, no es cursiva ni negrita.
- Entre comillas invertidas no cuenta nada más: una etiqueta, un rotulador o un emoji ahí dentro es solo texto.

## Subrayado

Markdown no tiene subrayado, así que Tisty usa dos signos más.

```markdown
++subrayado++
```

- Exactamente dos `+` a cada lado. Las palabras de dentro no pueden empezar ni terminar con un espacio.
- Por fuera, las paredes no pueden tocar una letra, un dígito ni otro `+`, así que `C++`, `i++` y `a ++ b ++ c` nunca son subrayados.
- Un subrayado no puede cruzar el borde de una negrita ni de un enlace: las dos paredes quedan dentro del mismo.
- Los demás lectores muestran `++subrayado++` tal cual. Cuando un documento sale de Tisty como Markdown llano (**Copiar como Markdown**, o escrito en una carpeta), `++subrayado++` se escribe como `<ins>subrayado</ins>`, que casi todos los lectores subrayan.

## Rotuladores

Un destacado, en un color. El amarillo es el de siempre; cualquier otro color se nombra entre llaves justo después de la pared que cierra.

```markdown
==amarillo==, ==verde=={green}, ==azul=={blue} y ==rosa=={pink}.
```

La barra ofrece cuatro rotuladores (**amarillo**, **verde**, **azul** y **rosa**) y el archivo acepta ocho colores más: `red`, `orange`, `amber`, `teal`, `indigo`, `purple`, `brown` y `gray`. Los colores se escriben en inglés.

- Exactamente dos `=` a cada lado: `===` y más largos son otra cosa. Las palabras de dentro no pueden empezar ni terminar con un espacio.
- El color va pegado al `==` que cierra, sin espacio: `==palabras=={green}`. `=={yellow}` es lo mismo que no poner color.
- Un color que la paleta no tiene, como `{chartreuse}`, deja un rotulador amarillo con `{chartreuse}` escrito detrás, a la vista.
- Un rotulador no puede cruzar el borde de una negrita ni de un enlace.
- Cuando el documento sale de Tisty como Markdown llano, los rotuladores se escriben como `<mark>`, para que otros lectores los sigan pintando.

## Enlaces

```markdown
Un [enlace a una web](https://github.com/rgdevment/Tisty), una dirección
entre ángulos <https://github.com/rgdevment/Tisty>, y un correo
igual: <rina@example.com>.
```

Un enlace solo en su propio párrafo se muestra como una tarjeta, con la letra y el color de su sitio:

```markdown
https://github.com/rgdevment/Tisty
```

- Una dirección web escrita sola, `https://github.com/rgdevment/Tisty`, también es un enlace. Un punto, una coma o un paréntesis que cierra justo después no son parte de ella.
- Un enlace también se puede escribir por referencia, con su dirección dicha una vez en una línea propia, en cualquier parte del documento:

  ```markdown
  El [mapa del paseo][parque] y la [veterinaria][vet].

  [parque]: https://example.com/parque
  [vet]: https://example.com/vet "Abre los sábados"
  ```

- La página muestra cada definición donde está escrita, como una línea pequeña con su etiqueta y su dirección. Para cambiarla, pasa a la vista Markdown.
- Un enlace todavía sin dirección, `[palabras]()`, se lee como sus palabras.
- Solo se siguen las direcciones web, `mailto:` y el `tisty:` propio. Cualquier otro esquema se lee como texto.
- Una dirección con espacios va entre ángulos: `[clip](<C:/Users/yo/un clip.mkv>)`.
- Un enlace abre tu navegador solo cuando haces clic en él.
- En [Brainsty](https://www.tisty.app/es/ayuda/red-de-brainsty/) una dirección web no dibuja ninguna línea: la red tiene solo lo que está dentro de Tisty.

## Listas

```markdown
- Correa
- Bolsas
  - Las verdes
- Agua

1. Ponerle la correa
2. Caminar hasta el parque

3. Una lista numerada conserva el número con que empieza
```

- Las viñetas son `-`, `*` o `+`; los números, `1.` o `1)`. Sangra un elemento para anidarlo.
- Un elemento puede empezar con palabras o con otro bloque (una cita, un título, una imagen, una valla), tal como lo dice Markdown.

### Etapas

Una lista de casillas que se marcan. No son tareas de Tisty: no se cierran, no tienen fecha y no salen en *Hoy*.

```markdown
- [x] Llevar la cartilla de Rina
- [ ] Preguntar por la pastilla de las garrapatas
```

`[ ]` está abierta, `[x]` (o `[X]`) está marcada. Un clic en la casilla la marca. En la página de una tarea, en cambio, cada casilla es un paso de esa tarea.

## Citas y avisos

Una cita es una línea que empieza con `>`.

```markdown
> Lo que no está escrito, no ocurrió.
```

Un aviso es una cita cuya primera línea nombra su tipo entre corchetes. Cinco tipos, cada uno con su color:

```markdown
> [!NOTE]
> Para lo que conviene saber, sin urgencia ninguna.

> [!TIP]
> Para el atajo que descubriste por las malas.

> [!IMPORTANT]
> Para lo que no se puede pasar por alto.

> [!WARNING]
> Para lo que puede salir mal si no miras.

> [!CAUTION]
> Para lo que no tiene vuelta atrás.
```

- El tipo se escribe en inglés y se lee en mayúsculas o minúsculas: `[!note]` es una nota. En pantalla se llaman Nota, Consejo, Importante, Aviso y Cuidado.
- GitHub quiere la marca sola en su línea; Tisty también acepta palabras detrás, `> [!TIP] Lleva el rollo de repuesto.`, y esas palabras pasan a ser la primera línea del aviso.
- Un tipo que Tisty no conoce, como `[!FOO]`, deja una cita normal.
- Dentro de un aviso cabe casi todo (listas, código, rayas, una sección) siempre que cada línea lleve su `>`.
- Los mismos cinco tipos también se pueden escribir como lo hacen otras herramientas, como un bloque entre `:::tip` y un `:::` solo; Tisty lo dibuja como el mismo aviso.
- Al copiar como Markdown estándar, un aviso `:::tip` pasa a `> [!TIP]`, como lo escribe GitHub.

### Notas adhesivas

Un sexto tipo, `[!IDEA]`, es una nota pegada en la hoja. Su primera línea, después de la marca, dice cuándo se escribió (`2026-11-12`, o `2026-11-12 09:12` con la hora), su color y el lado en que va:

```markdown
> [!IDEA] 2026-11-12 09:12 · blue · right
> Probar con harina integral.
```

- Tisty la dibuja como una nota adhesiva, con letra de mano, un poco torcida y sujeta con cinta o chinche. Una primera línea que dice una fecha, un color o un lado nunca se muestra como palabras; una que no dice ninguno es el comienzo de la nota.
- Las partes van en cualquier orden, separadas por ` · `, y ninguna es obligatoria. El color es uno de `pink`, `coral`, `orange`, `yellow`, `lime`, `green`, `teal`, `cyan`, `blue`, `lavender`, `violet` o `magenta`; sin color, la nota lleva el color de la hoja dentro de una línea punteada.
- `right` o `left` la deja al costado de los párrafos que siguen, con el texto rodeándola; sin lado, va entre los bloques que la rodean.
- Dentro caben imágenes y todo lo que cabe en un aviso, siempre que cada línea lleve su `>`.
- En Brainsty un `[!IDEA]` en cualquier documento une ese documento a Ideas, como estructura: «Rina», con una nota adhesiva sobre su camita nueva, cuelga de la hoja.
- La hoja Ideas escribe así cada una de sus ideas, y anexar una a un documento la lleva entera, a la derecha.
- Obsidian la muestra como un aviso de tipo idea, y GitHub como una cita. Exportada como Markdown estándar sale como un `[!NOTE]`, sin su primera línea.

## Secciones plegables

Un título en el que haces clic para abrir o plegar lo que hay debajo. Elige **Sección plegable** en el menú `/`, o escríbela:

```markdown
:::details La cartilla completa de Rina

Nació en 2023. Séxtuple y antirrábica cada marzo.

- Desparasitación cada tres meses

:::
```

- La línea que abre, `:::details` y su título, va como párrafo propio: una línea en blanco antes y otra después. Lo mismo el `:::` que cierra.
- Sin su `:::` de cierre no es sección: las dos líneas quedan tal como están escritas.
- Una sección empieza plegada. Sin título después de `:::details`, muestra uno vacío.
- Las secciones se anidan. Cualquier línea `:::palabra` abre un contenedor que cierra el siguiente `:::` solo, así que una sección dentro de otra, o un bloque `:::tip` escrito por otra herramienta, nunca se roba la valla de cierre. `details` se pliega y los cinco tipos de aviso dibujan un aviso; cualquier otro bloque `:::palabra` muestra sus líneas tal como están escritas.
- También funcionan dentro de un aviso.
- GitHub muestra las dos vallas como texto y todo lo de en medio desplegado. Tisty también dibuja un bloque `<details>` escrito en HTML, como los escribe GitHub, pero eso es HTML, que queda [fuera del lenguaje](#lo-que-queda-fuera-del-lenguaje).
- Al copiar como Markdown estándar, una sección `:::details` pasa a un bloque `<details>`.

## Etiquetas

Una palabra después de `#` archiva el documento bajo esa etiqueta. Vive en la frase, así que viaja con el archivo.

```markdown
Refuerzo en marzo #rina #veterinario
```

- `#Hola` es una etiqueta; `# Hola`, con espacio, es un título.
- Se quitan los acentos y las mayúsculas: `#Camión` y `#camion` son una sola etiqueta, `camion`. Un guion bajo pasa a ser guion: `#mi_etiqueta` es `mi-etiqueta`.
- Los acentos solo se quitan en los alfabetos latino, griego, cirílico, hebreo y árabe, donde una letra existe sin ellos. En otras escrituras esas marcas son parte de la palabra y se quedan: `#हिन्दी` guarda sus vocales.
- Dos caracteres como mínimo, uno de ellos una letra: `#1234` es un número de ticket, no una etiqueta, y `#a` tampoco. `#2026x` sí lo es.
- Un `#` pegado a lo que va antes no es etiqueta: `C#`, `bg-#fff`, `pagina.html#arriba` y el ancla en la dirección de un enlace no cuentan.
- Nada dentro de código es etiqueta, ni tampoco el `#2` de una [referencia](#referencias) como `[[#2]]`.
- Un documento guarda sus primeras 64 etiquetas.
- Al copiar como Markdown estándar, todas las etiquetas del documento, las de `tags:` y las escritas con `#`, quedan en el front matter.
- Mientras escribes, al teclear `#` se te ofrecen las etiquetas que ya usas, para que una etiqueta nunca se escriba de dos maneras.
- En Brainsty cada etiqueta es un nodo propio, y cada documento o tarea que la lleva, escrita con `#` o en `tags:`, se une a él con una línea de etiqueta: `#vet` junta a «Rina» y a «Veterinaria» alrededor de un mismo punto.

## Iconos

Un icono marca una línea sin gastar un título en ella. Elige **Un icono** en el menú `/` y búscalo por lo que dibuja, en español: «perro», «moto», «puño». Se escribe entre dos puntos dobles, con un color opcional después de un espacio:

```markdown
::dog orange:: Vacunas de Rina
::star:: Listo
```

- El nombre es uno del juego de Tisty, en inglés: en minúsculas y con guiones (`dog`, `bone`, `heart`, `rocket-thing`). El buscador los conoce todos, y un agente los lista con `workspace_help` (`kind: "markdown"`, `topic: "icons"`).
- Los colores son `red`, `orange`, `amber`, `green`, `teal`, `blue`, `indigo`, `purple`, `pink`, `brown` y `gray`.
- Un icono no puede tocar una letra ni un dígito: `a::star::b` queda tal cual.
- Un nombre o un color que Tisty no tiene queda tal como está escrito, `::nada::` incluido.
- Los demás lectores muestran `::dog orange::` como texto. Cuando el documento sale de Tisty como Markdown llano, un icono se escribe como un pedacito de HTML cuyas palabras son su nombre entre dos puntos, `:dog:`.

## Emojis

Un emoji conviene escribirlo tal cual: 🎉. Un código que GitHub conoce, como `:tada:`, `:+1:` o `:dog:`, también se dibuja como su emoji, y queda escrito como código.

- Un código no puede tocar una letra, un dígito ni otros dos puntos: `10:30:00` y `a:tada:b` quedan tal cual.
- Uno que Tisty no conoce queda como texto.

## Otros documentos y páginas

Otro documento se nombra por su identificador después de `tisty:doc/`. El menú `/` los escribe por ti (**Un documento**, **Un documento nuevo**, **Una página que ya existe**, **Una página nueva**).

```markdown
![La cartilla de Rina](tisty:doc/01JC4M7Q3B8YH2A9K6TN5VXZRD)

Los [paseos de octubre](tisty:doc/01JC4M9F2W7DQ1E3S8RB6PKMHT) fueron mejor.
```

- Con `!` delante y sola en su párrafo, es una **tarjeta**: el título actual del documento, sus primeras palabras y, si es una página, su lugar en el libro. Las palabras entre corchetes son solo lo que muestran otros lectores.
- Lo mismo dentro de una frase es una palabra en la que puedes hacer clic.
- Un enlace puede llegar a un encabezado del otro documento, con su ancla después de `#`, escrita como la escribe GitHub: `[Viajes › Hoteles](tisty:doc/01JC4M9F2W7DQ1E3S8RB6PKMHT#hoteles)`. Si ese encabezado ya no está, abre el documento al comienzo. Escribir `[[` en un documento escribe estos enlaces por ti.
- Al copiar como Markdown estándar, un enlace a otro documento queda como su texto.
- **Copiar enlace**, en el panel de un documento, da otra dirección, `tisty://doc/<carpetas>/<título>?id=<archivo>`, hecha para llegar a él desde afuera: un chat, el navegador o tu agente. Al seguirla, el documento se abre en solo lectura en una ventana aparte; escrita como enlace en un documento, `[Paseos](tisty://doc/personal/paseos-de-rina?id=k7tq2mzw-0012)`, se abre con `Ctrl`/`⌘` + clic, y una suelta queda como texto. Una que manda tu agente, suelta o como enlace, Tisty la vuelve una referencia a él, con el título del documento cuando llegó suelta. Solo cuenta el `id`, así que sigue llegando aunque lo renombres o lo cambies de carpeta. Mira [El enlace de un documento](https://www.tisty.app/es/ayuda/documentos/#el-enlace-de-un-documento).
- Las páginas de un documento van en el orden en que sus tarjetas las nombran: en el árbol, al exportar y al imprimir.
- En una página, solo la tarjeta le da su lugar en el libro; un enlace en una frase la señala sin colocarla. Mira [Páginas y PDF](https://www.tisty.app/es/ayuda/paginas-y-pdf/).
- Un `[`, `]` o `\` en un título se escribe con una barra invertida delante.
- Una tarea se nombra igual, por su identificador después de `tisty:task/`, y el menú `/` la escribe por ti (**Una tarea**), abierta o archivada, o la crea ahí mismo con las reglas de la captura rápida (**Una tarea nueva**). Como tarjeta, en cualquier documento, muestra su título de ahora, su lista, sus fechas, cuántos pasos y partes lleva hechos y cuántos pasos esperan que confirmes lo que dijo un agente, y la abre; mientras sigue abierta, la marca hecha y tacha sus pasos. Si la tarea no está en esta máquina, quedan sus palabras y un aviso. Otros lectores reciben solo sus palabras.

**Lo que Brainsty dibuja con estas marcas.** [Brainsty](https://www.tisty.app/es/ayuda/red-de-brainsty/) dibuja cada documento, página, tarea, etiqueta y adjunto como un nodo, y lee sus líneas de lo escrito, así que nada se une a mano:

| Lo que escribes | La línea en Brainsty |
| :-- | :-- |
| Una tarjeta, `![Veterinaria](tisty:doc/…)` o `![…](tisty:task/…)` | **cita**, la más fuerte: «Rina» cita a «Veterinaria» |
| Un enlace en una frase, `[Veterinaria](tisty:doc/…)`, un `[[Veterinaria]]`, o el id de una tarea escrito tal cual | **mención** |
| `#vet`, o `tags: [vet]` | **etiqueta**, al nodo de la etiqueta |
| Un [adjunto](#adjuntos), `![La cartilla de Rina](cartilla-9d02e4b7c1f3a85e.pdf)` | **usa**, al archivo (en la Leyenda, *Usa un archivo*) |
| Una página en su libro, una parte en su tarea, una tarea y el documento donde [nació](#propiedades), un `[!IDEA]` e Ideas | **estructura** (en la Leyenda, *Parte de*) |

- Las líneas de una tarea salen de su descripción, su bitácora, sus pasos y su página. Las de un documento, de su texto y sus etiquetas.
- Un enlace a sí mismo no dibuja nada, y la tarjeta de un libro hacia una de sus propias páginas la ubica en vez de citarla.
- Lo que queda fuera: las tareas ocultas y las descartadas, con sus páginas, y tu Diario, aunque esté abierto a los agentes. Los documentos de Agentes están, pero llegan ocultos hasta **Mostrar AGENTS**.
- Las curvas ámbar de **Parecidos** no son una marca. Tisty las encuentra en la prosa que escribiste, con reglas, por palabras poco comunes que dos cosas comparten, errores de tipeo y una lista fija de palabras en español e inglés, nunca con IA. Para eso nunca lee código, tu Diario, tareas ocultas o descartadas ni los archivos de tus agentes.

## Adjuntos

Un archivo que arrastras queda guardado dentro de Tisty y se nombra con un sello de sus bytes. Se escribe como una imagen, con la etiqueta que ves:

```markdown
![Rina en su silla](rina-en-su-silla-3f9a1c2be8d47a60.jpg)

![La cartilla de Rina](cartilla-9d02e4b7c1f3a85e.pdf)
```

- Un adjunto se dibuja como lo que es: una imagen tal cual, un sonido o un video con su reproductor, y cualquier otro archivo, también una página `.html`, como una ficha con su tipo y su tamaño, que lo abre.
- El sello son de 8 a 16 caracteres hexadecimales en minúscula después del último guion, y el nombre entero va en minúsculas.
- Los documentos escritos por un Tisty anterior que dicen `attachments/ab/nombre` se siguen leyendo; cuando el documento se reescribe, queda solo el nombre.
- Cuando un documento se escribe en una carpeta, sus adjuntos van al lado y los enlaces apuntan a ellos.
- En Brainsty cada adjunto es un nodo de archivo, y el documento o la tarea que lo tiene se une a él con una línea **usa**.

## Referencias

Dos corchetes dobles nombran algo sin enlazarlo.

```markdown
Mira [[La cartilla de Rina]] y el paso [[#2]].
```

- `[[nombre]]` se dibuja como una ficha con el nombre.
- En la descripción o la bitácora de una tarea, `[[#2]]` muestra las palabras del segundo paso de esa tarea.
- En un documento, `[[#2]]` muestra las palabras de la segunda [etapa](#listas) del documento, contadas en el orden en que se leen, y un clic te lleva a ella.
- Un nombre vacío, o con un `[` o un salto de línea, no es referencia.
- En Brainsty un `[[nombre]]` es una **mención** del documento con ese título, encontrado por su título, así que lo alcanza aunque se haya escrito antes. `[[#2]]` no dibuja nada.

## Notas al pie

Una nota al pie del texto se llama con una etiqueta corta entre corchetes y con acento circunflejo, y se dice una vez en una línea propia:

```markdown
El veterinario lo confirmó[^vet].

[^vet]: Visita del 3 de marzo, con el examen de sangre.
```

- La llamada se dibuja como una etiqueta pequeña y elevada que lleva a la nota; la nota queda donde está escrita, con su etiqueta al lado.
- La etiqueta es cualquier palabra o número corto: `[^1]`, `[^vet]`.
- GitHub las lee igual.

## Bloques de código

Una valla de tres o más comillas invertidas (o virgulillas), el lenguaje detrás y, si quieres, un nombre:

````markdown
```bash title="respaldo.sh"
rsync -a ~/Tisty/ /Volumes/Respaldo/Tisty/
```
````

Cada lenguaje se colorea a su manera:

````markdown
```python title="paseos.py"
def kilometros(paseos):
    # Suma lo caminado en el mes
    return sum(p["km"] for p in paseos if p["hecho"])
```
````

````markdown
```javascript
const vacunas = ["antirrábica", "óctuple"];
for (const una of vacunas) console.log(`Pendiente: ${una}`);
```
````

````markdown
```json title="rina.json"
{ "nombre": "Rina", "edad": 4, "vacunas": ["antirrábica"], "chip": true }
```
````

````markdown
```sql
SELECT nombre, fecha FROM vacunas WHERE mascota = 'Rina' ORDER BY fecha DESC;
```
````

Dentro de una frase, el código va entre comillas invertidas:

```markdown
Corre `npm run guide` y abre `target/guide`.
```

- El nombre va en `title="…"`; una `"` dentro se escribe `\"`. Los demás lectores lo ignoran.
- Lo demás que otras herramientas escriben después del lenguaje, como `showLineNumbers`, se guarda tal cual; Tisty lee el lenguaje y el nombre.
- Para mostrar una valla dentro de un bloque, rodéalo con una valla más larga.
- Un bloque sangrado cuatro espacios también es código.
- Nada en el código es etiqueta, rotulador, icono ni emoji.

## Diagramas, fórmulas y widgets

Tres lenguajes se dibujan en vez de mostrarse como código: `mermaid` para diagramas, `math` para fórmulas y `widget` para una vista fija de HTML y CSS.

### Diagramas

Un bloque `mermaid` (o `mmd`) dibuja un diagrama: flujos, secuencias, clases, estados, diagramas de Gantt, tortas, cronogramas y los demás tipos que dibuja Mermaid.

````markdown
```mermaid
flowchart LR
  A{¿Llueve?} -->|sí| B[Llevar paraguas]
  A -->|no| C[Salir a caminar]
```
````

````markdown
```mermaid
sequenceDiagram
  Ana->>Luis: ¿Pagaste la cuota?
  Luis-->>Ana: Sí, ayer
```
````

````markdown
```mermaid
pie title Gastos del mes
  "Comida" : 40
  "Casa" : 35
  "Paseos" : 25
```
````

````markdown
```mermaid
gantt
  title Mudanza
  dateFormat YYYY-MM-DD
  Cajas  :a1, 2026-11-01, 5d
  Camión :a2, after a1, 1d
```
````

- En Tisty, el mapa mental, el esquema, el diagrama libre y el de clases se dibujan tal como en la ventana de diagramas, con un pequeño margen; los demás tipos, y un diagrama libre con iconos o imágenes, los dibuja el Mermaid oficial. Todos se ajustan al ancho de la página, se oscurecen cuando Tisty está en modo oscuro y un clic los abre en grande.
- Un `<br/>` o `<br>` dentro de un texto del diagrama corta la línea.
- Cuando el documento sale de Tisty como Markdown llano, un bloque `mmd` se escribe `mermaid`, la única palabra que GitHub dibuja.
- Uno demasiado grande para acomodarlo (más de 32 KiB, o mil cajas y flechas) o que no se entiende, se muestra como código.

#### La ventana de diagramas

En Tisty, en un documento que se puede escribir, un doble clic sobre un diagrama lo abre en su propia ventana, con el texto a un lado y el dibujo al otro. El mapa mental (`mindmap`), el esquema de base de datos (`erDiagram`), el diagrama libre (`flowchart` o `graph`) y el de clases (`classDiagram`) también se editan a mano sobre el dibujo; los demás tipos se editan en el texto. Al guardar, la ventana reescribe solo ese bloque, y sigue siendo Mermaid.

Lo que la ventana necesita recordar y Mermaid no tiene va en comentarios `%% tisty:` dentro del mismo bloque, que Mermaid no dibuja:

- En el diagrama libre y el de clases, una línea por forma o clase con dónde quedó: `%% tisty: A 40 40`. Un carril (`subgraph`) o un paquete (`namespace`) suma su ancho y su alto: `%% tisty: g1 20 240 200 120`.
- `%% tisty: auto`, en un diagrama libre, pide que se acomode solo después de cada cambio; mientras está, no se guarda el lugar de ninguna forma.
- En el esquema, una línea por tabla, con dónde quedó si se movió a mano y qué columnas son obligatorias.

````markdown
```mermaid
flowchart TD
  A[Pedido] --> B{¿Pagado?}
  B -->|sí| C[Enviar]
  subgraph g1 [Bodega]
    C
  end
  %% tisty: A 40 40
  %% tisty: B 20 140
  %% tisty: C 60 280
  %% tisty: g1 20 240 200 120
```
````

````markdown
```mermaid
erDiagram
  cliente {
    int id PK
    string nombre
  }
  pedido {
    int id PK
    int cliente_id FK
  }
  cliente ||--o{ pedido : hace
  %% tisty: cliente 60 60 required nombre
  %% tisty: pedido required cliente_id
```
````

- Quien escribe el bloque a mano o con un agente deja las líneas `%% tisty:` tal como están.
- Varias columnas obligatorias van separadas por espacios, sin comas: `required id cliente_id`.
- Al renombrar una tabla o una clase, su línea cambia con ella; la de algo que ya no existe se puede quitar.
- No hace falta inventar coordenadas: una forma, clase o tabla sin línea, o una tabla con una línea sin números, se acomoda sola junto a las demás.

### Fórmulas

Una fórmula dentro de una frase va entre dólares simples:

```markdown
La energía es $E=mc^2$ y el área de un círculo, $\pi r^2$.
```

Un bloque `math`, o una fórmula entre dólares dobles en una línea propia, va aparte:

````markdown
```math
\sum_{i=1}^{n} i = \frac{n(n+1)}{2}
```
````

```markdown
$$
\int_0^1 x\,dx = \tfrac{1}{2}
$$
```

````markdown
```math
\begin{pmatrix} a & b \\ c & d \end{pmatrix} \qquad |x| = \begin{cases} x & x \ge 0 \\ -x & x < 0 \end{cases}
```
````

- Un dígito justo después del dólar que cierra la vuelve un precio, no una fórmula: `$5 y $10` queda tal cual.
- `\$` es un signo de dólar.
- Pasados 8 KiB una fórmula se muestra como código; un comando que no conoce se salta.

### Widgets

Un bloque `widget` dibuja una vista fija, hecha solo de HTML y CSS; su nombre va en `title`. No ejecuta nada, nunca, ni nombra nada fuera de sí mismo, así que se ve igual donde se lea el documento. Trae estilos listos para usar: `stat`, `label`, `card`, `grid`, `two`, `head`, `badge` (con `ok`, `warn` y `bad`), `list`, `box` (con `done`), `gone`, `row`, `num`, `up` y `down`, además de tablas.

````markdown
```widget title="Rina este mes"
<div class="grid">
  <div class="stat"><small>Paseos</small><b>42</b><em class="up">+6</em></div>
  <div class="stat"><small>Kilómetros</small><b>61</b><em class="down">−3</em></div>
  <div class="stat"><small>Vacunas</small><b>al día</b><span class="badge ok">hecho</span></div>
</div>
```
````

````markdown
```widget title="Vasos de agua"
<div class="card">
  <div class="head"><h3>Hoy</h3><span class="badge ok">6 de 8</span></div>
  <details>
    <summary>Por hora</summary>
    <p>Dos antes del mediodía y cuatro después.</p>
  </details>
</div>
```
````

- Puede llevar texto, listas, tablas, `<details>`, barras `<meter>` y `<progress>`, dibujos `<svg>`, imágenes escritas dentro como `data:image/…` y un `<style>` propio.
- No lleva `<script>`, ni `onclick` u otro manejador, ni enlaces, botones o formularios, ni marcos, sonido o video, ni nada que venga de una dirección, ni en su HTML ni en su CSS.
- Un bloque con cualquier otra cosa, o de más de 512 KB, no es un widget: se muestra como su código, con lo que está mal, y no se dibuja nada de él. La llamada de un agente que lo escriba se rechaza.
- Un archivo `.html` adjunto es un archivo como cualquier otro, y se muestra como ficha; nada de lo que lleva un documento se ejecuta.

GitHub dibuja las tres vallas salvo `widget`, y también `$…$` y `$$…$$`.

## Tablas

```markdown
| Vacuna         | Puesta | Toca otra vez |
| :------------- | :----: | ------------: |
| Séxtuple       | marzo  |      12 meses |
| Antirrábica    | marzo  |      12 meses |
```

- Los dos puntos en la raya bajo el encabezado alinean una columna: `:---` a la izquierda, `:---:` al centro, `---:` a la derecha.
- El ancho de una columna viaja en esa raya: cuatro guiones o más lo fijan, diez píxeles por guion; con tres lo decide la página. Los demás lectores ignoran cuántos guiones hay. Cómo se cambia arrastrando está en [el editor](https://www.tisty.app/es/ayuda/editor-markdown/#tablas).
- Un `|` dentro de una celda se escribe `\|`.
- Una celda lleva una línea de palabras y marcas, no bloques.
- Una columna puede decir qué guarda, como cuenta la sección que sigue.

### Tipos de columna

Una palabra entre llaves al final del encabezado de una columna dice qué guarda la columna, y Tisty muestra, ordena y suma sus celdas según eso. Una columna sin llaves guarda texto.

```markdown
| Servicio | Categoría {select} | Precio {money CLP sum} | Próximo cobro {date} | Valoración {rating} | Activa {check} |
| -------- | ------------------ | ---------------------: | -------------------- | ------------------- | :------------: |
| Spotify  | Música             |                   6490 | 2026-11-14           | 5                   | [x]            |
| Duolingo | Educación          |                   7990 | 2026-12-01           | 2                   | [ ]            |
```

| Tipo | Una celda lleva | Tisty muestra |
| :-- | :-- | :-- |
| `{text}` | palabras, lo mismo que sin llaves | como está escrito |
| `{number}` | `3` `1.5` `-2` | el número, a la derecha |
| `{money CLP}` | `6490` | `$6.490`, como se escribe esa moneda |
| `{percent}` | `45` | `45%` |
| `{date}` | `2026-11-14` | la fecha |
| `{duration}` | `1h30m` `45m` | `1 h 30 min` |
| `{check}` | `[x]` o `[ ]` | ✓ o nada |
| `{select}` | una opción | la opción; las opciones son los valores de la propia columna |
| `{tags}` | `web, docs` | las etiquetas |
| `{rating}` | de `0` a `5` | ★★★★☆ |
| `{link}` | `[[Contrato de arriendo]]` o un documento enlazado con `/` | un enlace a ese documento |
| `{url}` | `https://…` | el enlace |
| `{email}` | `ana@correo.cl` | la dirección |
| `{phone}` | `+56 9 1234 5678` | el número |

- Una palabra después del tipo suma la columna al pie de la tabla: `sum`, `avg`, `min` o `max` para números, dinero, porcentajes, duraciones y valoraciones; `min` y `max` también para fechas; `count` para cualquier columna, y en una columna `{check}` cuenta las marcadas. El pie se dibuja, nunca se escribe en el archivo.
- `{money}` lleva el código de tres letras de la moneda: `{money EUR}`, `{money USD sum}`. Sin código muestra dos decimales y ningún símbolo.
- Los números se escriben con punto para los decimales y sin separador de miles: `6490`, `12.5`. Las fechas van siempre con año, mes y día: `2026-11-14`.
- Un valor que no está escrito como pide su tipo, como `pronto` en una columna de fechas, se muestra tal cual con una línea ondulada debajo. Nada se rechaza: el archivo dice lo que dice.
- Una palabra que Tisty no conoce, como `{importante}`, queda como parte del encabezado, con llaves y todo, igual que unas llaves pegadas a la palabra anterior, como en `Precio{money}`.
- Una tabla de más de 2.000 filas, o de más de 256 KB, se muestra como texto, con llaves y todo.
- GitHub y los demás lectores muestran las llaves tal cual. Al exportar a Markdown estándar o a Word se quitan, cada valor se escribe como lo muestra Tisty y el pie se agrega como última fila.

## Saltos de página

Una raya sola en su línea corta la hoja: en pantalla se ve como un corte, y al imprimir o en el PDF lo que sigue empieza en la hoja siguiente.

```markdown
Lo que sigue empieza en la hoja siguiente.

---

Esto ya está en la otra.
```

Deja una línea en blanco encima: justo debajo de una línea con palabras, `---` convierte esa línea en un título.

Con **Hojas** encendido, una hoja que se llena pasa sola a la siguiente, en pantalla igual que en papel; un salto se respeta siempre, con hojas o sin ellas. `Ctrl`/`⌘` + `Enter` escribe uno mientras escribes. Un `\newpage`, `\pagebreak` o `\clearpage` solo en su línea, y un salto de página escrito en una página web o en un documento de Word, entran como una raya.

## Comentarios y entidades

Una nota para ti que la página no muestra va entre `<!--` y `-->`, en una línea o en varias. Una entidad nombra un carácter difícil de escribir: `&copy;` es ©, `&amp;` es &, `&nbsp;` es un espacio que no se corta.

```markdown
Refuerzo en marzo. <!-- preguntar por la pastilla de garrapatas -->

&copy; 2026 Veterinaria de Rina
```

- Los dos quedan en el archivo tal como se escribieron; la página muestra lo que significan.
- Dentro de código son solo texto.

## Lo que queda fuera del lenguaje

Lo que llega de afuera se convierte en estas palabras al entrar: una página web pegada o importada, un documento de Word, una nota de Obsidian, el Markdown que manda un agente. Sus títulos, listas, enlaces, tablas, colores e imágenes pasan a las formas de esta página; un color fuera de la paleta pasa al rotulador más cercano, y lo que no tiene ninguna palabra queda como texto. El archivo de donde vino no se toca.

Solo el HTML que alguien escribe a mano en un documento queda tal como está escrito. El documento se sigue abriendo, editando y guardando entero, sin que se corte nada; la página dibuja esa parte como buenamente puede.

### Palabras de un Tisty anterior

Las versiones anteriores escribían los rotuladores como `<mark data-pen="green">`, los iconos como `<span data-ico="dog">` y los subrayados como `<u>`. Todo eso se convierte en las palabras de esta página cuando los documentos llegan, sin tocar ningún otro byte.

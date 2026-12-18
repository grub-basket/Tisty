# Herramientas MCP

Estas son las herramientas que `tisty mcp` le ofrece a un agente.
El agente las elige por su cuenta. Esta lista es para que sepas qué puede alcanzar.

- Todas funcionan solo en este equipo.
- La puerta viene abierta hasta que tú elijas. Así pasa en una instalación nueva, y al actualizar si nunca la cerraste.
- Mientras la mantengas cerrada desde **Configuración › Agentes › Puerta**, todo se rechaza.

Cada herramienta le dice además a la app donde corre el agente qué hace con tus cosas:

- si solo lee;
- si puede escribir encima o quitar algo que ya está;
- si hacerla dos veces cambia algo más.

Una app puede usarlo para preguntarte antes de las que escriben.

Las reglas detrás están en [[Qué puede hacer un agente|Qué-puede-hacer-un-agente]].

## Espacio y consulta

| Herramienta | Qué hace |
| :-- | :-- |
| `workspace_resume` | Cómo están las cosas al iniciar una sesión: tus listas y cuántas tareas abiertas tiene cada una, las tareas sin lista, carpetas y etiquetas más usadas; las tareas abiertas que apremian, por título y lista, para contártelas y leerlas con `workspace_read` (vencidas, por vencer, de hoy y atrasadas, cinco como máximo y el resto contado, sin las que un agente ya dio por hechas o descartadas ni las que ocultaste); lo que cambió desde su último `workspace_resume`, una línea por cambio con qué cambió, cuándo y quién, cinco de cada tipo, y el `cursor` trae el resto (`since`, un cursor, un instante o un día `YYYY-MM-DD`, repite lo que cambió después, de a 25, también lo suyo, sin mover su marca de visto); y la tarea abierta en que estaba, con su avance o el motivo por el que ya no está abierta. Nombra las tareas cerradas con un pull request o un issue aún abierto, para que anote en qué terminó cada uno. Nombra **Ideas** y cuántas ideas esperan o están marcadas. El día de tu [Revisión semanal](Tareas#revisión-semanal), indica cuánto espera en cada parada y cómo ayudarte |
| `workspace_search` | Encontrar cosas y consultar taxonomía sin abrir cuerpos enteros (`mode`: `search`, `source`, `project`, `folder`, `taxonomy`, `in_doc`, inferido si se omite). Busca tareas abiertas y archivadas juntas, diez de cada tipo por vez: títulos primero, luego lo más reciente, con la línea coincidente más nueva y nunca una nota reemplazada; cuando nada contiene todas las palabras, devuelve lo que tiene casi tantas como el mejor (al menos la mitad desde tres palabras) y lo indica, y nada si ninguno llega a la mitad. `mode: "project"` con `part_of` agrupa las partes abiertas de un proyecto en bloqueadas, en curso, esperándote y sin empezar. `mode: "folder"` lista los documentos de una carpeta con su tamaño en caracteres. `mode: "in_doc"` busca líneas dentro de un documento con contexto (`around`); un término con un dígito o `_` solo coincide con la palabra entera. `mode: "taxonomy"` (o `{}`) devuelve listas, carpetas y etiquetas con sus cuentas; `list: "inbox"` trae las tareas sin lista. `due` (`overdue`, `today`, `soon`) lista las tareas abiertas con la fecha límite pasada (o el día, si no tienen fecha límite), para hoy (su día o su fecha límite) o con fecha límite dentro de tres días, por fecha, con lo que un agente dio por hecho marcado como esperándote (`said_done` en false lo deja fuera y lo cuenta); una fecha límite de hoy se lee como «due today»; `for` (`person` o `agent`) deja las de ese dueño. Lo que ocultaste queda fuera. Las tareas descartadas que coinciden llegan aparte, tres como mucho, solo con título, día y motivo |
| `workspace_read` | Leer una `task` o un `doc` (nunca ambos), con `view`: `content` (por defecto), `card`, `links`, `marks`, `table`, `versions`, `trail` o `markdown`. En una tarea, `content` trae primero su estado, luego su página (esquema si pasa de 4000 caracteres), pasos (`[~]` si un agente dio por hecho uno tuyo) y notas posteriores al estado (`notes: 0` trae cada nota, también las de los pasos: enteras hasta 12 000 caracteres y, pasado eso, una línea por nota, o enteras por tramos con `chars`, hasta 40 000); `fields` pide un subconjunto de campos; `view: "trail"` trae su historial (con `only: "corrections"`, solo lo corregido), cada cambio con cuándo, quién y qué paso, los 40 más recientes con los anteriores contados, cada texto recortado a 300 caracteres y las rutas de tu disco ocultas. Una tarea en capas, y toda tarea hecha, llega como su índice: `up_next` (lo que Tisty calcula que sigue: un paso marcado importante o con un pull request fallido o un issue abierto, nombrando ese registro, después lo que está en curso y se movió al último, y después el primero sin empezar; o una parte abierta del agente, y una línea `Last worked:` cuando lo último que se movió no es eso), su estado, sus partes con su etapa, sus alertas, la primera línea de su estado (`(old)` si quedó viejo), su paso siguiente, sus correcciones y sus notas clave, las partes «Ready to say done» y la cuenta «Parts: X of N closed», las notas marcadas importantes, una línea «Corrected:» con lo corregido y «Written by:» con quién escribió en ella, las vueltas de una rutina, el `finished` de una tarea hecha, sus pasos cada uno con su `ref` y su etapa, y sus pull requests e issues abiertos. El índice es la primera lectura: `ref` abre un paso, con su página, sus notas y su propio historial, un registro, o una nota entera por su id; `view: "trail"` con el `ref` de un paso trae el historial entero de ese paso, notas incluidas, y rechaza el `ref` de un registro, remitiendo al de su paso; `full` suma las páginas de los pasos, primero las más útiles, y el historial, con la respuesta entera en 12 000 caracteres o en `chars` hasta 40 000, nombra con su `ref` y su tamaño hasta 25 páginas que no caben y cuenta las demás; el índice dice cuánto pesan las notas. En una tarea con partes, cada parte de `parts` trae sus pull requests con su etapa (`prs`), los fallidos y abiertos primero, hasta cinco por parte y ocho en total, y cuenta el resto en `prs_left`; el `ref` de un paso o registro de una parte, leído en su madre, se rechaza y nombra la parte donde leerlo. `ref` y `full` son para una tarea en capas o hecha. Toda tarea que la 1.56 crea o en la que escribe queda en capas; una tarea abierta en la que todavía no ha escrito los rechaza y se lee sin ellos. En un documento, `content` lee una sección (`section`, su `at` o el texto de su título), líneas (`from`/`to`) o un tramo (`chars`), devolviendo si pasa de 12 000 caracteres el esquema, en el texto una línea por título; **Ideas** llega idea por idea. `view: "card"` da títulos, páginas, enlaces entrantes, señales de orden y parecidos `guessed` (mira [[Parecidos|Red-de-Brainsty#parecidos]]), o el estado, pasos y partes de una tarea; `view: "links"` trae vecinos de un tipo (`cite`, `mention`, `structure`, `tag`, `uses`, `all`); `view: "marks"` trae solo resaltados o negritas; `view: "table"` lee filas, columnas y tipos de una tabla; `view: "markdown"` entrega el documento completo en Markdown estándar para Confluence, Jira, Notion, Linear o GitHub (mira abajo); `view: "versions"` lista sus [versiones anteriores](Documentos#versiones-anteriores) en este equipo y `version` lee una bajo aviso (las versiones `elsewhere` de otro equipo no se leen ni recuperan). Con `print` evita releer si nada cambió |
| `workspace_help` | Leer las guías de Tisty de forma progresiva (`kind`: `rules`, `markdown` o `help`). Omite `topic` para traer el índice compacto y luego pide solo el tema necesario (`rules`: `tasks`, `documents`, `tidying`, `ideas`, las recetas `plan`, `catch-up`, `handoff` y `tidy` que también usan los pedidos listos, las skills `tisty-idea`, `tisty-define`, `tisty-task`, `tisty-daily`, `tisty-handoff`, `tisty-consolidate`, `tisty-bug` y `tisty-report` (o sus nombres cortos, en el mismo orden: `idea`, `grill`, `kickoff`, `daily`, `handoff`, `compact`, `bug` y `report`), o `all`; `markdown` y `help` aceptan `lang`: `en` o `es`). Una página de `help` de más de 6.000 caracteres responde con su comienzo y una línea por sección: `page/<sección>` trae una y `page/whole` la página entera. Los temas de `markdown` `icons/<familia>`, `icons/<palabra>` e `icons/all` listan los nombres de los íconos |

**Los nombres anteriores**
Los 42 nombres anteriores (los 36 de una sola función y seis retirados antes) ahora pasan a estas 15 herramientas. Por ejemplo: `brain`, `catch_up`, `read`, `propose`, `write_doc`, `edit_doc`, `append_doc`, `flag_doc`, `say_done`, además de `find`, `docs`, `outline_doc`, `lists`, `tags` y `read_doc`.

- Si un agente todavía llama a un nombre anterior, recibe la herramienta y parámetros exactos de reemplazo, y no pasa nada más.
- `workspace_catch_up` y `workspace_guide` todavía responden como `workspace_resume` y `workspace_help`, y nombran la herramienta nueva, hasta que la 1.62 los quite.
- `task` y `doc` aceptan también un título exacto, cuando lo lleva uno solo; dos o más se rechazan y se listan. Para leer, ese puede estar cerrado o archivado; para escribir, una tarea tiene que seguir abierta y un documento archivado no cuenta. `doc: "Ideas"` es siempre la hoja Ideas.
- Cuando todas las filas de una lista comparten un campo, llega una sola vez junto a las filas.

Cómo las usa un agente en una sesión real está en [[Cómo trabaja un agente|Cómo-trabaja-un-agente]].

## Tareas

| Herramienta | Qué hace |
| :-- | :-- |
| `task_create` | Crear una tarea con `title` y `for`, de quién es: «agent» si la hace y comprueba el agente, «person» si solo puedes hacerla tú. Lleva pasos, `parts` (partes a un nivel), `part_of`, fechas, `repeat` (`week`, `2 weeks`, `month after done`) y `until`, recordatorios, prioridad, lista (`new_list: true` crea la que pediste), etiquetas y `source`, o hasta 32 tareas a la vez en `tasks`, cada una con sus campos. Una tarea creada desde una idea en **Ideas** lleva la idea en `source` y la saca de la hoja. Un trabajo que descartaste antes se frena salvo que indique `again`. Una parte sin lista va en la de su madre. La respuesta dice «Created the task…» |
| `task_update` | Actualizar metadatos de una tarea abierta: `title`, `description` (reemplaza la anterior), `date` y `deadline` (`null` los limpia), `add_reminders` y `remove_reminders` (horas de aviso), `priority` y `add_tags` / `remove_tags` (`priority: null` la quita), en cualquier tarea abierta, las tuyas solo cuando se lo pides, y la respuesta dice en `was` cómo estaban, `list` (con `new_list: true` cuando pediste una lista que aún no existe; un nombre muy parecido a una que ya tienes se rechaza), `part_of` (colgarla como parte o `null` para soltarla), `for` (`person` te pasa una suya, `agent` te pide una tuya, con `body` diciendo por qué) y `lead` (`true` cuando esta sesión toma la tarea, y lo dice si la llevaba otra sesión abierta, rechazado en las tuyas; `false` cuando la suelta; queda en el rastro) |
| `task_edit_steps` | Gestionar pasos y estado de una tarea abierta (`action`: `add`, `tick`, `untick`, `reword`, `remove`, `set_state`, `discard`, `undiscard`, `important`, `unimportant`, `move`). Un paso se nombra por su texto exacto o por el `ref` que muestra `workspace_read`. `discard` aparta un paso que no se hará, con `why`, y sigue a la vista; `undiscard` lo trae de vuelta. `add` y `move` aceptan `before`/`after`. `important` y `unimportant` aceptan también el id de una nota. `discard`, `important` y `unimportant` también toman refs de registros, así un pull request que quedó abierto en un paso descartado se descarta en la misma llamada. En una tarea tuya, `tick` deja la palabra del agente esperando tu confirmación. `tick` y `set_state` escriben entera la sección «Estado» en su página: lo hecho, lo que falta, decisiones vigentes y descartes. Solo la sesión que lleva la tarea marca y escribe su estado; una sesión que trabaja un paso que le dieron deja en su lugar un `task_note` con `step`. En `remove`, `to` pasa pasos abiertos a otra tarea y `to_person` entrega pasos solo tuyos a tu única tarea compañera (creada la primera vez), que nunca deja abierta la del agente |
| `task_note` | Agregar (`action: "add"`) a la bitácora de una tarea lo que cambia algo —una decisión, un descarte, un bloqueo— hasta 4000 caracteres (lo más largo va en la página de la tarea), con `replaces` para dejar sin efecto una nota previa de un agente (queda marcada como reemplazada); o reescribir (`action: "reword"`) una nota que escribió desde este mismo cliente, y la redacción anterior queda en el historial; una nota tuya o de otro cliente se rechaza. `important: true` deja la nota en el índice bajo «Marked important». `step` (su `ref` o su texto exacto) deja la nota en un paso: una sesión que trabaja un paso para quien lleva la tarea deja ahí sus notas y registros, y el paso queda en curso. Un registro sin paso nunca entra en lo que sigue; al anotar un pull request o un issue sin paso, mientras la tarea tiene pasos abiertos, se avisa. `record` anota o mueve un pull request, un issue o un pendiente: `kind` para anotarlo, `stage` (`open`, `failed`, `fixed`, `merged`, `solved`, `discarded`), `title`, `url`, `branch` y `commit` completo; `title` lo nombra y el cuerpo dice por qué, o sin `title` la primera línea del cuerpo es su título y el resto dice por qué. La misma `url` o su `ref` enviados otra vez lo mueven, y solo lo renombran con `title`. Una rama que aún no tiene pull request se anota con `repo` (`host/dueño/nombre`) en vez de `url`, sale como `[branch, no PR]` y toma su enlace al enviarla otra vez con su `branch`. Un pull request o una rama abiertos llevan una etiqueta del git de este equipo, según su último fetch. En una tarea cerrada, solo se mueve un registro abierto, a `failed`, `fixed`, `merged` o `discarded` |
| `task_resolve` | Dar una tarea abierta por terminada entera, con sus rondas, su revisión y sus correcciones (`outcome: "done"`, con prueba de verificación en `body` y `branch` o `pr` opcionales) o por no hacer (`outcome: "not_doing"`, con el motivo) —también las tuyas, siempre para que tú confirmes—, o pedir reabrir una tarea cerrada como hecha (`outcome: "reopen"`, con el porqué en `body`), que sigue cerrada hasta que eliges **Reabrir** o **Dejarla cerrada**. Para `done` y `not_doing`, una sesión que no lleva la tarea se rechaza hasta que la lee. Lo que aún está planeado, como otra ronda, se agrega antes como pasos con `task_edit_steps`. `done` se rechaza mientras un paso no esté marcado ni descartado, una parte suya siga abierta, un pendiente siga abierto o un pull request haya fallado; lo no publicado va primero, «Said done, not published…». Si el git de este equipo muestra sin publicar el trabajo de un registro, el primer `done` se rechaza y lo nombra: lo sube, o vuelve a decirla hecha con `why` (≤500 caracteres), que va en su prueba. `withdraw` retira una marca que dio desde la misma app en este equipo mientras la tarea sigue abierta y guarda `body` como nota, y `reopen` en una tarea abierta que marcó hace lo mismo; ninguno descarta una tarea. Nunca cierra ni borra |

## Documentos

| Herramienta | Qué hace |
| :-- | :-- |
| `doc_create` | Crear un documento nuevo (`body`, `folder` opcional, `page_of` para adjuntarlo como página a un nivel, o `translation_of` + `lang` para escribir otro idioma de un documento tuyo; uno que escribió otra persona se rechaza) |
| `doc_edit` | Editar o deshacer cambios en un documento o página de tarea (`mode`: `patch`, `append`, `rewrite`, `compact`, `digest_task_notes`, `restore`). `patch` cambia un pasaje (`old`, o `section`/`from`+`to` con `print`); `section` acepta el `at` del título o su texto, y un patch de sección cuyo `content` borra un subtítulo se rechaza salvo con `even_if_shorter`. Una dirección `tisty://` pegada se vuelve un enlace a su destino, con su título cuando llegó suelta. El primer `append` a `doc: "Ideas"` crea la hoja. `append` agrega al final o bajo un título; con un ID de tarea agrega bajo notas del agente; en **Ideas** cada párrafo o ítem se vuelve una nota adhesiva fechada (<=140 caracteres), y agregar una `> [!IDEA]` existente a otro documento la saca de Ideas; en un **Diario** abierto solo agrega al final de hoy, o de un día pasado que `under` nombra como `YYYY-MM-DD` (de este mes, o de uno con página), bajo hora y nombre del agente. `rewrite` reemplaza el cuerpo entero con `print`; `compact` ordena un documento que creció por sesiones (mira abajo). `digest_task_notes` junta todas las notas de agentes en la página de una tarea en un resumen fechado (<=6000 caracteres) conservando tus líneas. `restore` deshace la última edición que reemplazó texto, vuelve a una `version` listada por `workspace_read(view: "versions")`, o devuelve las notas reemplazadas por un resumen |
| `doc_edit_table` | Cambiar una tabla de un documento o página de tarea por filas y columnas (`action`: `set`, `add_row`, `remove_row`, `sort`, `set_type`, `rename_column`, `add_column`, `remove_column`) sin tocar Markdown crudo. Consulta la tabla antes con `workspace_read(view: "table")`. Un valor que su columna no sabe leer se conserva y se nombra en la respuesta |
| `doc_organize` | Organizar la biblioteca (`action`: `create_folder` hasta 6 niveles, `rename_folder` y `move_folder` (la carpeta `name` dentro de `folder`, o `""` para la raíz), `file` uno o varios documentos en una carpeta, `add_page` / `remove_page` / `reorder_pages` para páginas a un nivel (bajo la página de una tarea no se cuelga nada, ni ella bajo un documento), y `link_translation` / `unlink_translation` para juegos multiidioma) |
| `doc_annotate` | Gestionar estados fuera del texto (`action`: `archive`, `unarchive`, `flag`, `unflag`, `summarize`). `archive`/`unarchive` archiva o desarchiva un documento o página solo cuando lo pides. `flag` marca uno o varios documentos (o ideas sueltas en **Ideas** como `hoja#encabezado`, con un ◆ en cada nota y nunca la hoja entera) con el motivo (`duplicate_of`, `moved`, `superseded`, `wrong`, `obsolete`, `scratch`) y qué queda en su lugar: una marca, nunca un borrado. `unflag` quita una marca que dejó un agente; las tuyas las quitas tú. `summarize` deja un resumen solo para agentes (viaja con sincronización y respaldos, nunca sale por Folio ni `.tistyx`, oculto en la ventana) |

## Archivos

| Herramienta | Qué hace |
| :-- | :-- |
| `file_transfer` | Transferir archivos locales entre carpetas permitidas y Tisty (`action`: `attach` copia un archivo de hasta 650 MB en una tarea o documento; `import_doc` trae un archivo Markdown local como documento; `export_doc` saca un documento y sus adjuntos a una carpeta de este equipo) |

- Al traer un archivo Markdown se copia lo que su texto señala, pero solo lo que está en la carpeta de ese archivo o más abajo.
- Así, lo que se toma lo limita el archivo que nombraste, no lo que su texto pida.
- Las respuestas vuelven sin las rutas de tu disco.
- Un agente nombra lo que tocó por su título y su lista o carpeta, nunca por un identificador.

## El Diario

Tu [Diario](Documentos#diario) queda fuera de todas las herramientas hasta que lo abres a los agentes desde el propio Diario.

**Mientras está cerrado**

- `workspace_search`, `workspace_resume` y los documentos que se ofrecen con `@` lo dejan fuera.
- Una herramienta que recibe una de sus páginas responde como ante un documento que no existe.

**Abierto**

- Las herramientas de lectura lo leen.
- `doc_edit` (`mode: "append"`) agrega al final de hoy, o de un día pasado que `under` nombra.
- Toda herramienta que cambiaría, movería, marcaría o archivaría lo que escribiste ahí se rechaza.
- Ninguna puede empezar un diario.

Sus versiones anteriores no se leen nunca, ni con el Diario abierto.

## La carpeta Agentes

Los documentos de la carpeta [[Agentes|Carpeta-AGENTS]] son las reglas, skills y memorias de tus agentes.
Por MCP la carpeta se llama `AGENTS`, en cualquier idioma.
Un agente los lee como cualquier documento, con `workspace_search`, `workspace_read` y `file_transfer` (`action: "export_doc"`). Pero no los cambia por su cuenta:

- **`doc_edit` (`rewrite`, `patch` y `append`)** sobre uno de ellos no lo escribe.
  - Guarda el cambio aparte, como una propuesta, y la respuesta lo dice.
  - Tú la apruebas o la descartas en su ficha ([[Una propuesta de tu agente|Carpeta-AGENTS#una-propuesta-de-tu-agente]]).
  - Sobre la memoria propia del agente, ni eso: se rechaza.
- **`doc_create` con `agent`** propone algo nuevo: una regla, una skill con sus archivos, un hook o una memoria, con el texto del archivo en `body`.
  - No es un documento hasta que lo apruebas: espera en **Propuestas nuevas**, en la carpeta Agentes ([[Algo nuevo que te propone tu agente|Carpeta-AGENTS#algo-nuevo-que-te-propone-tu-agente]]).
  - El agente solo sugiere para quién es (`for`, `assistant`); tú eliges en la ficha, y Tisty arma la línea `agent:` con tu elección.
  - `workspace_read` con el id de la propuesta la devuelve con `approved: false` y `read_as`.
- **`workspace_read`** de un documento con una propuesta trae `proposal`, con `approved: false`, para que el agente sepa que lo que lee no es lo que llega a tus agentes.
- **Toda otra herramienta que los nombre se rechaza**, sin tocar nada. Son estas: `doc_create` dentro de `AGENTS` (sin `agent`), `doc_edit` (`compact`, `restore`), `doc_edit_table`, `doc_organize` (incluido `create_folder` dentro de `AGENTS` o con ese nombre), `doc_annotate` (todas sus acciones: `archive`, `unarchive`, `flag`, `unflag`, `summarize`) y `file_transfer` (`attach`, `import_doc`). Vale igual cuando el documento llega por `doc`, `docs`, `parent`, `page_of`, `translation_of`, `after`, `before`, `order`, `instead`, `of`, `folder` o `inside`.
- **La línea `agent:`**, la que dice a qué archivo va una regla, no la pone ni la cambia ningún agente, en ningún documento de ninguna carpeta.
- **Un documento de otro de tus equipos** el agente lo lee como datos.
  - La respuesta de `workspace_read` trae `of_computer`, de qué equipo es.
  - También trae `read_as`, que le dice que no es una regla suya para este equipo.
  - No puede proponer sobre él. Sobre los documentos de este equipo propone como siempre.
  - No hay ninguna herramienta nueva.

El rechazo siempre le dice cómo seguir: proponer el cambio, proponer algo nuevo o contarte qué cambiaría. Ninguna herramienta aplica, registra ni elige para quién es un archivo.

## Versiones anteriores de un documento

Un agente ve y recupera las mismas [versiones anteriores](Documentos#versiones-anteriores) que tú, con dos herramientas que ya usa.

- Solo ve las que guarda este equipo, porque las versiones no se sincronizan.
- Vaciarlas no tiene herramienta: eso es tuyo.

Por ejemplo, le pediste «vuelve “Paseos de Rina” a como estaba antes de tu cambio de esta mañana». Esto es lo que hace.

**1. Lista las versiones,** con `workspace_read` y `view: "versions"`:

```json
{ "doc": "k7w2pq9d-0003", "view": "versions" }
```

La respuesta trae la más nueva primero, cuántas guarda este equipo y su plazo en días (recortada aquí):

```json
{
  "title": "Paseos de Rina",
  "kept_here": 2,
  "kept_days": 30,
  "versions": [
    {
      "version": "a3f9c2e17b04",
      "written": "2026-11-18 10:42",
      "by": "Claude Code",
      "until": "2026-11-18 11:05",
      "bytes": 3120
    },
    {
      "version": "7d21e8b0c9aa",
      "written": "2026-11-17 19:10",
      "by": "the person",
      "until": "2026-11-18 10:42",
      "bytes": 2988
    }
  ]
}
```

- `written` es cuándo se escribió ese texto, y `until`, hasta cuándo lo dijo el documento.
- `version` es el comienzo de su huella, que basta para nombrarla.
- Con el id de una tarea, lista las versiones de su página.
- Llegan de a 40. `next` dice desde dónde pedir las más viejas con `cursor`.

**2. Lee la que busca,** con `workspace_read` y `version`:

```json
{ "doc": "k7w2pq9d-0003", "version": "7d21e8b0c9aa" }
```

- Vuelve su texto bajo un aviso, para que no la confunda con lo que el documento dice ahora: «This is a past version of "Paseos de Rina" …, not what it says now».
- No trae `print`, así que no sirve para escribir encima con `doc_edit`.
- Una versión larga se lee por partes, como cualquier documento.

**3. Vuelve a ella,** con `doc_edit` (`mode: "restore"`) y `version`:

```json
{ "doc": "k7w2pq9d-0003", "mode": "restore", "version": "7d21e8b0c9aa" }
```

- El documento vuelve a decir lo de esa versión, por encima de todo lo escrito después.
- No pide `even_if_more`, porque la versión se nombró a propósito.
- Lo que reemplaza queda guardado, y la respuesta lo cuenta en `went_back_to`.
- `doc_edit` (`mode: "restore"`) sin `version` deshace la vuelta.

**Una versión que guarda otro equipo** sale en la lista con `elsewhere` y el nombre de ese equipo:

```json
{
  "version": "c0ffee12ab34",
  "written": "2026-11-16 08:30",
  "by": "the person",
  "until": "2026-11-16 21:15",
  "bytes": 2950,
  "elsewhere": "Portátil de Mario"
}
```

Leerla o volver a ella se rechaza sin cambiar nada: «that version … was written over on Portátil de Mario, not on this machine».
El agente te dice en qué equipo está, para que la abras allá.

## Llevar un documento a otra herramienta

Tu agente puede llegar también a Confluence, Jira, Notion, Linear o GitHub.

1. Lee un documento de Tisty con `workspace_read` (`view: "markdown"`).
2. Se lo entrega a esa herramienta. El Markdown estándar le sirve a casi todas, y sus propias herramientas lo convierten a su formato.

No todo hace el viaje. Tisty lo dice en cada respuesta, para que el agente te avise antes de publicar:

- **Los archivos adjuntos** se quedan en Tisty.
  - `file_transfer` (`action: "export_doc"`) escribe el documento con ellos en una carpeta, y desde ahí la otra herramienta puede subirlos.
  - Nunca los deja dentro de la carpeta de un agente, como `~/.claude` o la que nombra `CLAUDE_CONFIG_DIR`, aunque esté en Documentos. Esa carpeta solo la escribe [[Agentes|Carpeta-AGENTS]].
- **Los diagramas** quedan como código Mermaid: GitHub, GitLab y Notion los dibujan; Confluence y Jira los muestran como código, salvo con una macro de Mermaid.
- **Los enlaces a otros documentos y tareas** quedan como texto.
- **Las páginas** van por separado: cada una se lee por su cuenta.
- **Los rotuladores, subrayados, iconos y secciones plegables** viajan como etiquetas HTML, que no todas las herramientas dibujan.
- **Un documento muy largo**, de más de 40 000 caracteres en Markdown estándar, no se entrega en la conversación: `file_transfer` (`action: "export_doc"`) lo escribe como archivos.
- **Un documento archivado, o marcado como que ya cumplió su vida,** lo dice primero, para que el agente te pregunte antes de llevarlo a otro lado.

## Ordenar lo que creció

Un agente actualiza lo que existe en vez de acumular páginas nuevas.
A veces un documento creció por sesiones: una página por revisión, planes de trabajo ya terminado, copias. Entonces puede compactarlo:

1. Lee todas las páginas.
2. Lleva lo que vale la pena a donde corresponde.
3. Marca con su motivo las páginas que salen.
4. Reescribe el documento de una vez: lo que vale hoy primero, las decisiones con su fecha y una historia de qué se movió adónde.

Nunca afirma como hecho lo que solo pudo leer en un texto viejo. Eso queda con su fecha y marcado como sin confirmar.

Tú decides sobre cada compactación:

- La ventana muestra **Compactado por … el …** en el documento, con **Deshacer** y **Conservar**.
- Deshacer deja el documento exactamente como estaba. También puedes pedirle al agente que lo restaure.
- Hasta que lo conserves o lo deshagas, el agente no escribe nada más en ese documento, salvo una compactación más para corregir la suya.
- Un documento que empezaste tú solo se compacta si lo pides en la conversación.
- Las páginas y copias que marcó siguen donde están, con su motivo, hasta que las borres, las archives o les quites la marca.
- Borrar o quitar la marca se hace una por una, o para todas las de un grupo con un clic.

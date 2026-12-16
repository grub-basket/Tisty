# Cómo trabaja un agente

Lo que más me cansaba de trabajar con agentes no era explicarles el problema.
Era recordarles, respuesta tras respuesta, que marcaran lo que hicieron y anotaran lo que descartaron.
Las instrucciones solas no alcanzaban. Así que ahora Tisty:

- le pregunta al agente cuando se olvida;
- le da una forma barata de dejar la tarea al día;
- enlaza lo que nombra;
- le sirve todo lo que guardas como un índice que puede recorrer sin leerlo entero.

Esta página sigue una sesión real de un agente, paso a paso.
Verás las llamadas que hace y un extracto de lo que Tisty le responde.

- Cómo conectar uno está en [[Agentes y MCP|Agentes-y-MCP]].
- Cada herramienta, en [[Herramientas MCP|Herramientas-MCP]].
- Lo que puede y no puede hacer, en [[Qué puede hacer un agente|Qué-puede-hacer-un-agente]].

## Lo que cambió con Brainsty

- **Busca y navega con una sola herramienta, `workspace_search`.**
  - Encuentra tareas y documentos por sus palabras, con el archivo junto a lo demás.
  - Lista carpetas y taxonomía.
  - Muestra un proyecto entero agrupado en bloqueado, en curso, esperándote y sin empezar.
- **Lee con una sola herramienta, `workspace_read`.**
  - Una tarea o un documento, entero o por partes, su ficha y vecinos, una tabla, solo lo resaltado o una versión anterior.
  - Si nada cambió desde su última lectura, solo eso.
- **Deja la tarea al día en una llamada.**
  - `task_edit_steps` (`action: "tick"`) marca los pasos y escribe el estado de la tarea.
  - El estado es una sección «Estado» de su página, que se reemplaza entera cada vez.
  - Al retomar, `workspace_read` le trae ese estado primero.
- **Tisty le pregunta si se olvida.**
  - En sus respuestas, a cualquier agente.
  - Con los hooks, al empezar, al terminar cada turno, después de un push o un merge, y antes de dejar algo fuera.
- **Lo que nombra queda enlazado.** Una tarea o un documento nombrado por su id, por su título exacto entre comillas o por una dirección `tisty://` pegada se vuelve un enlace al guardar, igual que si lo hubieras hecho tú.
- **Sabe qué hacer cuando se lo dices con tus palabras.**
  - Con las skills de Tisty encendidas, «Guarda esta idea» o «Deja esto listo para el próximo agente» le bastan.
  - Para lo segundo, `tisty-handoff` le dice que deje la tarea al día con `task_edit_steps` y `task_note`.
  - Al empezar una sesión, el hook le entrega las tareas abiertas. Las instrucciones propias de Tisty le dicen que empiece por `workspace_resume`.
  - Lo cuenta [[Hooks y skills|Hooks-y-skills]].

## Antes de empezar

En **Configuración › Agentes**:

1. En la pestaña **Conectados**, **Conectar** pone Tisty en la configuración del agente. Mira [[Agentes y MCP|Agentes-y-MCP]].
2. Ese mismo **Conectar** trae los hooks y las skills de Tisty, con un solo sí.
   - Los hooks llegan en Claude Code, Codex, Cursor, Antigravity CLI, Gemini CLI, GitHub Copilot, Qwen Code, Factory Droid, Devin Desktop u OpenCode.
   - **Elegir por partes** te permite dejar uno fuera.
   - Desde su próxima sesión, el agente los usa.
3. En un agente que conectaste antes, sus hooks se encienden con el interruptor de **Hooks**, al abrir su fila. Sobre las pestañas, **Hooks y skills para tus agentes** lo hace con todos a la vez.
4. En la pestaña **Puerta** hay dos interruptores, encendidos de entrada:
   - **Pedirle que deje su tarea al día**: la pregunta en las respuestas.
   - **Recordarle al empezar y al terminar cada turno**: los hooks de Tisty, sin quitarlos del archivo.

## Una sesión, paso a paso

Mario trabaja con Claude Code en la tarea «Pagos con la pasarela nueva», de la lista **Trabajo**. Tiene cuatro partes.

- Hoy toca «Webhook de confirmación», que todavía no empieza.
- La parte «Reembolsos» quedó bloqueada, esperando al proveedor.

### 1. Empieza sabiendo dónde quedó

Con los hooks, al empezar una sesión el agente recibe, sin tener que pedirlo:

- la tarea que se escribió por última vez desde esa sesión o esa carpeta;
- sus últimas tareas abiertas en este equipo, la más nueva primero;
- las tareas abiertas en el mismo proyecto desde otra carpeta, como otro worktree;
- cuántos pasos lleva cada una y el que sigue;
- si el estado de la tarea de esa carpeta es más viejo que sus últimas ediciones.

Así otro agente, u otra cuenta, sigue donde quedó el anterior, aunque su turno se haya cortado.

No recibe cómo está git ni lo que dejó otro equipo: el **Relevo entre tus equipos**, que hacía eso, está apagado en esta versión.

Así empieza la sesión de mañana, después del trabajo que cuenta esta página:

```json
"Your last open tasks here, newest first:
- \"Webhook de confirmación\" in Trabajo […], last written 2026-11-18 22:50 by Claude Code on this computer: under way, 1 of 3 steps ticked, up next \"Reintentos\"; state: **Hecho:** la firma HMAC se verifica…
- \"Reembolsos\" in Trabajo […], last written 2026-11-18 22:50 by Claude Code on this computer: blocked, 0 of 2 steps ticked, up next \"Reembolso total\"; state: Bloqueada: el proveedor…
Pressing for the person: 1 today, 28 late."
```

**Sin hooks, o para ver todo**
El agente llama a `workspace_resume`. Le trae:

- las listas, las carpetas y las etiquetas más usadas;
- lo que apremia;
- `last`, la tarea en que estaba, con cuánto avanzó: su etapa, sus pasos y la primera línea de su estado.

El inicio con hooks dice lo mismo con palabras.
(La etapa y el estado, aquí y en el inicio con hooks de arriba, llegaron después de esta sesión, y van con la forma que les da el código.)

```json
{ "last": { "title": "Reembolsos", "list": "Trabajo", "at": "2026-11-18 22:50",
            "stage": "blocked", "steps": [0, 2], "state": "Bloqueada: el proveedor habilita los reembolsos parciales…" },
  "pressing": [ { "title": "Comprar pintura para la reja del patio", "list": "Casa", "standing": "today" }, … ],
  "counts": { "open": 54, "late": 28, "today": 1, "docs": 62 } }
```

### 2. Busca con `workspace_search`

`workspace_search` con unas palabras busca a la vez en las tareas abiertas, en el archivo y en los documentos.

- Primero va lo que tiene las palabras en su título, y delante el título que dice justo esas palabras.
- Después, lo que se movió hace menos.
- Cada cosa trae la línea que las dice. Aquí la tarea calzó en uno de sus pasos.

```json
> workspace_search {"query": "webhook firma"}
{ "matches": [ { "title": "Webhook de confirmación", "list": "Trabajo", "status": "open", "part_of": "…", "in": "step", "line": "Verificar la firma" } ],
  "docs": [
    { "title": "Pasarela: notas de integración", "line": "El proveedor firma cada evento con HMAC. Las decisiones vigentes están en «Pagos: decisiones»." },
    { "title": "Pagos: decisiones", "line": "La firma se verifica antes de leer el cuerpo." }, … ],
  "docsTotal": 4 }
```

Si ninguna cosa tiene todas las palabras, trae lo que tiene casi tantas como la mejor y lo dice (`every_word: false`). Desde tres palabras, lo que tiene menos de la mitad queda fuera, y si es todo, lo dice.
`workspace_search` sin nada muestra tus listas, carpetas y etiquetas con sus cuentas.

### 3. Mira el proyecto entero

Con `part_of`, `workspace_search` agrupa las partes abiertas de una tarea según cómo van.
Una parte cuyo estado empieza con «Bloqueada:» cuenta como bloqueada.

```json
> workspace_search {"part_of": "…Pagos con la pasarela nueva…"}
{ "stages": { "blocked": 1, "under_way": 0, "waiting": 0, "not_started": 3 },
  "parts": [
    { "title": "Reembolsos", "stage": "blocked", "steps": [0, 2],
      "state": "Bloqueada: el proveedor habilita los reembolsos parciales en el ambiente de prueba recién el lunes." },
    { "title": "Webhook de confirmación", "stage": "not_started", "steps": [0, 3] }, … ] }
```

### 4. Lee la tarea, y del documento solo lo que importa

**La tarea**
`workspace_read` trae una tarea con su estado primero.
Una tarea escrita por esta versión llega como un índice: cada paso con su `ref` y su etapa. Si todavía no tiene estado, llega con uno armado a partir de ella:

```json
> workspace_read {"task": "…Webhook de confirmación…"}
{ "state": { "built": true, "done": 0, "of": 3 },
  "up_next": { "ref": "s-9fxm2p", "text": "Verificar la firma", "why": "todo" },
  "steps": [ { "ref": "s-9fxm2p", "text": "Verificar la firma", "stage": "todo" }, { "ref": "s-4k2s6j", "text": "Reintentos", "stage": "todo" }, … ] }
```

Encima del índice llega `up_next`: el paso que Tisty calcula que sigue, con su porqué. El agente nunca lo escribe.

1. Primero lo importante: un paso marcado como importante, o uno con un pull request fallido o un issue abierto, hasta que se arregla, se resuelve o se descarta.
2. Después lo que está en curso, primero lo que se movió al último.
3. Después el primer paso sin empezar.

Un paso hecho, dicho hecho o descartado nunca cuenta, y dentro de los otros niveles los pasos van en su orden.

```json
{ "up_next": { "ref": "s-4k2s6j", "text": "Reintentos", "why": "failed pr" } }
```

El texto de la misma respuesta lo dice en una línea: `Up next: s-4k2s6j "Reintentos" (failed pr)`.

Cuando la alerta sale de un registro, la línea lo nombra, con su número si lo tiene. Y cuando lo último que se movió, entre las alertas y lo que está en curso, no es lo que sigue, una línea `Last worked:` dice cuál es y cuándo.

En una tarea con partes, una parte abierta del agente compite en el nivel de su propio `up_next`, después de los pasos propios de ese nivel: `{ "up_next": { "part": "01J…", "text": "Docs", "why": "failed pr" } }`. Las tuyas, las ocultas y las que esperan tu palabra nunca siguen.

- **Partes:** `parts` lista cada parte con su etapa (`todo`, `doing`, `said`, `done`, `discarded`), sus pasos hechos (`steps`), sus alertas (`failed`, `issues`, `important`), de quién es (`for`) y si espera tu palabra (`waiting`). Las abiertas con alerta y la que sigue entran siempre; las terminadas van en un conteo, y `full` las lista. Cada parte trae también sus pull requests con su etapa (`prs`), los fallidos y abiertos primero, y cuenta en `prs_left` los que no cupieron. Una parte abierta trae la primera línea de su estado (`state_old` si quedó viejo), su paso `next`, sus correcciones y sus notas clave. El texto nombra bajo «Ready to say done» las partes con todos sus pasos marcados y cuenta «Parts: X of N closed».
- **Rutinas:** una vuelta abierta trae `turns`, con su número, las cumplidas, saltadas y desechadas, la racha y la vuelta anterior. Si esta vuelta aún no escribió el estado, llega rotulado «from an earlier turn».
- **Terminadas:** una tarea hecha llega como terminó, sin escribir nada: `finished` dice lo entregado, el PR y la rama con que cerró, sus pasos («unticked at close», nunca descartados) y lo que quedó abierto. Una desechada sigue llegando como su tarjeta corta.

**Después del índice**
El índice es la lectura con que empieza. Desde ahí, el agente pide solo lo que necesita:

- `ref` abre un paso, o una nota entera por su id. Un paso trae su página, sus notas y, al final, su propio historial en `trail`: quién lo planeó, lo marcó, lo descartó o lo dio por hecho, y cada etapa por la que pasaron sus registros, con cuándo. Lo que no cupo se cuenta en `trail_earlier`.
- `view: "trail"` con ese `ref` trae el historial entero del paso, notas incluidas. Sin `ref`, el de toda la tarea. `only: "corrections"` deja solo lo corregido.
- `full: true` suma las páginas de los pasos, primero las más útiles, y el historial, con la respuesta entera en 12 000 caracteres o en `chars` hasta 40 000. Hasta 25 páginas que no caben se nombran con su `ref` y su tamaño, y las demás se cuentan. Solo cuando necesita casi todas las páginas.
- En una madre, el `ref` de un paso o registro de una parte se rechaza y nombra la parte donde leerlo.

**La ficha de un documento**
Dice qué tiene y dónde, sin leerlo:

- sus secciones con sus líneas;
- quién lo menciona;
- en una sección de decisiones, las vigentes primero y la tachada al final, marcada como reemplazada.

```json
> workspace_read {"doc": "…Pagos: decisiones…", "view": "card"}
{ "decisions": [
    { "line": 6, "said": "El webhook se reintenta tres veces, con espera creciente." },
    { "line": 7, "said": "La firma se verifica antes de leer el cuerpo." },
    { "line": 5, "said": "Reintentar el webhook sin límite", "replaced": true } ],
  "mentioned_by": [ { "title": "Pasarela: notas de integración", "kind": "doc" }, … ], "mentioned_by_more": 15,
  "outline": [ { "title": "Decisiones", "line": 3, "to": 8 }, { "title": "Fuera de alcance", "line": 10, "to": 14 } ] }
```

**Lo que se parece**
La ficha de un documento o de una tarea trae también, aparte, lo que Tisty cree que se parece, en `guessed`.
Nadie lo enlazó. Por eso el agente lee los dos antes de unir o fusionar nada.

```json
> workspace_read {"task": "…Pedir presupuesto del techo…", "view": "card"}
{ "guessed": [ { "id": "…", "kind": "doc", "title": "Arreglos de la casa", "state": "open", "score": 0.42, "shared": ["presupuesto", "techo"], "method": "words" } ] }
"Guessed alike by Tisty, linked by no one: \"Arreglos de la casa\" […] (open) (shares presupuesto, techo)."
```

Cómo leer `shared` y `method`:

- En `shared`, una palabra sola la escribieron los dos.
- Una pareja `a≈b` es una palabra que cada lado escribió distinto.
- `method` dice cuál de las tres pistas los unió:
  - `words`, palabras en común;
  - `typo`, un error de tipeo o un plural, como `impresora≈imrpesora` o `vacuna≈vacunas`;
  - `dictionary`, una traducción del diccionario español–inglés de Tisty, como `pagar≈pay`.
- La frase de abajo dice lo mismo con palabras: «shares», «spelled almost the same:» o «alike by translation:».

Así el agente sabe que «Pagar la cuenta del agua» y «Pay the water bill» se parecen por el idioma, no porque alguien las haya unido. Las lee antes de decidir si son la misma tarea:

```json
> workspace_read {"task": "…Pagar la cuenta del agua…", "view": "card"}
{ "guessed": [ { "id": "…", "kind": "task", "title": "Pay the water bill", "state": "open", "score": 0.61, "shared": ["pagar≈pay", "agua≈water"], "method": "dictionary" } ] }
"Guessed alike by Tisty, linked by no one: \"Pay the water bill\" […] (open) (alike by translation: pagar≈pay, agua≈water)."
```

Los parecidos salen solo de la prosa. El código, el HTML, las rutas, las notas de avance de una tarea y los documentos de Agentes no cuentan.
Lo cuenta [[Parecidos|Red-de-Brainsty#parecidos]].

**Leer solo una parte**
Con la línea de cada sección, el agente lee solo la que necesita, con la misma herramienta que lee una tarea.
`workspace_read` con `doc` trae:

- el documento entero;
- una sección (`section`, por su `at` o su título);
- unas líneas (`from`, `to`);
- o un trozo a la vez (`chars`).

Otras vistas:

- Con `view: "marks"`, trae solo lo que el documento resalta o pone en negrita, agrupado por sección. En un documento de 24 KB, unos 2.300 bytes.
- Con `view: "versions"`, en vez del texto, lista sus versiones anteriores en este equipo.
  - `version` lee una, bajo un aviso de que no es lo que dice ahora.
  - `doc_edit` (`mode: "restore"`) con esa `version` vuelve a ella.
  - Nunca vacía el historial ni lee las versiones de tu Diario.

Lo cuentan [[Versiones anteriores|Documentos#versiones-anteriores]] y [[Herramientas MCP|Herramientas-MCP]].

**Releer cuesta casi nada.**

1. Cada lectura trae un `print`.
2. Si el agente vuelve a leer con ese `print` y nada cambió, Tisty le responde solo eso, con la hora de su lectura anterior.

La respuesta tiene esta forma (este extracto no viene de la sesión de arriba, sino del código de Tisty):

```json
> workspace_read {"task": "…", "print": "…"}
{ "id": "…", "status": "open", "unchanged": true, "print": "…" }
"Nothing on \"Webhook de confirmación\" in Trabajo […] changed since you read it, 2026-11-18 22:50: what you hold still stands. Without `print`, `workspace_read` brings it whole again."
```

- Medido sobre una tienda de 5.000 tareas, releer una tarea así cuesta 336 bytes en vez de 4.360, y un documento entero 332 en vez de 9.321.
- Si algo cambió, un paso marcado o una línea nueva, trae todo de nuevo.
- Una sección siempre llega con su texto.

### 5. Marca y deja el estado en una llamada

Al terminar un paso, el agente lo marca y escribe el estado de la tarea en la misma llamada.
El estado dice lo hecho, lo que falta, las decisiones vigentes y lo descartado.

```json
> task_edit_steps {"task": "…", "action": "tick", "steps": ["Verificar la firma"],
                   "state": "**Hecho:** la firma HMAC se verifica antes de leer el cuerpo…\n**Falta:** los reintentos y el registro de cada evento.\n**Decisiones vigentes:** tres reintentos con espera creciente.\n**Descartado:** reintentar sin límite."}
{ "ticked": 1, "left": 2, "up_next": "Reintentos", "stated": true,
  "said": "Ticked 1 step(s) on \"Webhook de confirmación\". 2 still unticked; up next: \"Reintentos\". Left its state on its page, under «Estado»." }
```

En la página de la tarea aparece la sección **Estado**, entre los pasos y las notas, con la fecha y el nombre del agente.
La lees tú igual que él. Cada escritura la reemplaza entera, así que nunca crece.

- Si escribiste una línea tuya bajo **Estado**, el agente tiene que conservarla. Un estado que la deja fuera se rechaza y no marca nada.
- Si después cambian los pasos o llegan notas, `workspace_read` avisa que el estado quedó viejo: «older than 3 later note(s)».
- El estado tiene lugar para unos 3.000 caracteres.

**Solo la sesión que lleva la tarea escribe su estado.**
Cuando una sesión lleva una tarea y le da un paso a otra, la que trabaja ese paso no lo marca ni escribe el estado.
Deja un `task_note` con `step`, y sus registros en ese paso, y el paso queda en curso.
La que la lleva marca, escribe el estado y dice que la tarea terminó. Una parte tiene sus propios pasos, registros y estado.
`task_update` (`lead: true`) toma la tarea, y la respuesta dice qué sesión la llevaba. Marcar mientras otra sesión abierta la lleva se rechaza una vez; tras leerla de nuevo, pasa como tomada. Quien la lleva y no escribió el estado en 60 minutos la pierde: la toma la siguiente sesión que escriba, y la respuesta lo dice.

### 6. Anota solo lo que cambia algo

La bitácora queda para lo que cambia algo: una decisión, algo descartado o un bloqueo.
Tisty nunca le pide «anota tu avance». Eso ya está en el estado.

Cuando una nota deja sin efecto otra anterior del agente:

1. La nueva lo dice con `replaces`.
2. La vieja queda en la historia, atenuada y marcada como reemplazada.
3. La vieja deja de llegar primero.

Una nota sobre un paso lo nombra en `step`, por su texto exacto o por el `ref` que muestra `workspace_read`.
Una decisión o un bloqueo que la próxima sesión debe ver primero va con `important: true`, y el índice lo lista.

Un paso que no se hará no se quita: el agente lo descarta con su porqué, y sigue a la vista.

> task_edit_steps {"task": "…", "action": "discard", "step": "Reintentar desde el teléfono", "why": "El proveedor reintenta por su cuenta"}

Un pull request, un issue que apareció en el camino o algo pendiente es un registro en `task_note`. Un pull request entra cuando se abre, con su enlace, su rama y su commit completo; `title` lo nombra o, si falta, la primera línea de la nota.

> task_note {"task": "…", "action": "add", "body": "Webhook de confirmación
Reintentos y firma", "record": {"kind": "pr", "stage": "open", "url": "https://github.com/acme/shop/pull/42", "branch": "feat/webhook", "commit": "…"}}

El mismo enlace enviado otra vez lo mueve, y solo lo renombra con `title`: `failed` con lo que falló, `fixed`, `merged` cuando el agente lo ve mergeado, o `discarded` con su porqué. Una rama que aún no tiene pull request entra igual, con `repo` en vez de `url`, sale como `[branch, no PR]` y toma su enlace cuando se abre el pull request.
Con la tarea ya cerrada, solo queda ese movimiento: un pull request abierto todavía puede terminar mergeado, fallido, arreglado o descartado, y la tarea sigue cerrada.
Un pull request que una nota solo enlazó, como antes de 1.56, sale aparte en `prs_linked`, sin etapa, hasta que se registra el mismo enlace.

### 7. Lo que nombra queda enlazado

```json
> task_note {"task": "…", "action": "add", "body": "Los reintentos van en la cola de trabajos que ya existe, como dice «Pagos: decisiones». La conciliación espera a esta parte: 01M7RJAQKHGE785QFPK3NHK1CV"}
{ "references": { "linked": [
    { "said": "Pagos: decisiones", "doc": "…", "title": "Pagos: decisiones" },
    { "said": "01M7RJAQKHGE785QFPK3NHK1CV", "task": "…", "title": "Conciliación diaria" } ] } }
```

La nota queda con dos enlaces: el mismo que harías tú con `[[` y el de una tarea.

Lo dudoso no se enlaza: se le devuelve al agente para que decida.
Un título de una sola palabra, como «Auto», puede estar en una frase sin querer nombrar nada:

```json
{ "references": { "maybe": [ { "said": "Auto", "could_be": [ { "doc": "…", "title": "Auto" } ] } ] } }
```

- Un id de tarea solo en su párrafo, en un documento, se vuelve la tarjeta de esa tarea.
- Los encabezados, las tablas, el código y las líneas que ya estaban no se tocan nunca.

### 8. Una imagen sin palabras recibe una pregunta

```json
> file_transfer {"action": "attach", "task": "…", "path": "…\\Pictures\\IMG_2041.jpg"}
{ "ask": { "said": "What does \"rina-ce960510.jpg\" show? The words in a picture's brackets are all an agent or a screen reader knows of it, and a file's name says nothing: write it between the brackets with `task_note` (`action: \"reword\"`)…" } }
```

El nombre de un archivo no cuenta como descripción.
Lo que el agente escribe entre los corchetes es lo único que otro agente, o un lector de pantalla, sabrá de esa imagen.

### 9. Si se le olvida, Tisty pregunta

El agente siguió con otras cosas: anotó en un documento y creó dos carpetas, sin volver a la tarea.
La tercera respuesta trae la pregunta:

```json
> doc_organize {"action": "create_folder", "name": "Pruebas", "folder": "Trabajo"}
{ "ask": { "title": "Webhook de confirmación", "left": 2,
  "said": "Is \"Webhook de confirmación\" up to date? You wrote 3 other things without writing on it, and 2 of 3 steps are still unticked, up next \"Reintentos\". Leave it in one `task_edit_steps`…" } }
```

- Pregunta una vez por tramo: a los diez minutos sin una palabra en la tarea, o a la tercera escritura en otra parte.
- Vuelve a preguntar solo después de que el agente escribe en esa tarea.

### 10. Al terminar el turno

Con los hooks, cuando un turno editó archivos y no escribió nada en Tisty, el turno vuelve al agente una vez:

```json
{ "decision": "block",
  "reason": "You edited files this turn and wrote nothing in Tisty. If this was work on a Tisty task, leave it in one `task_edit_steps` (`action: \"tick\"` or `\"set_state\"`): the steps you finished, if any, and `state` with what is done, what is left and the decisions in force. If another session leads that task (it gave you the step), leave instead a `task_note` with `step`, and your records on it: ticks, the state and saying it done are the lead's. If it was not work on a task, end your turn without writing anything." }
```

Si el agente lo deja pasar, el hook calla hasta que vuelva a llamar a Tisty. Un turno fuera de una tarea cuesta como mucho un turno extra.

También le devuelve el turno en otros dos casos:

- Una vez, cuando todos los pasos de su tarea están marcados o descartados, al menos uno marcado, y no la dijo hecha. Primero le pregunta si queda algo planeado, como otra ronda, una revisión o una corrección, para agregarlo como pasos con `task_edit_steps` (`action: "add"`). Solo con la tarea entera hecha y probada le pide un `task_resolve` (`outcome: "done"`) con la prueba.
- Después de un `git push`, un `gh pr create` o un `gh pr merge`, dice cuál pasó y le pide anotar el pull request en su tarea. En Claude Code, Devin y OpenCode, en el acto; en los demás, al terminar el turno.
  - Si esa tarea es una madre con partes abiertas, y ningún registro tiene aún ese pull request, nombra la parte en su lugar: la que la sesión leyó por última vez, o su única parte abierta, dicha como probable. Con varias partes abiertas, le pide la parte a la que pertenece y las nombra.

### 11. Lo que solo puedes hacer tú va en tu tarea

Una tarea es del agente o tuya, nunca de los dos. Si se mezclan, no termina nunca.
Por eso `task_create` pide `for`, «agent» o «person».

Cuando un paso del agente resulta tuyo, como probarlo a mano, publicar o mergear, lo pasa a tu tarea:

```json
> task_edit_steps {"task": "…", "action": "remove", "step": "Probar el pago en el teléfono", "to_person": true}
{ "to_person": true, "companion_made": true,
  "said": "Handed 1 step(s) to the person's task \"Webhook de confirmación: lo que te toca\", made for them now: it never holds yours open. 2 left on \"Webhook de confirmación\"; add a round still planned as steps, and call `task_resolve` (`outcome: \"done\"`) once the whole task is done." }
```

- Cada tarea tiene una sola compañera tuya, así que tus tareas siguen siendo pocas.
- Tu parte nunca deja abierta la del agente. Al confirmar la del agente, la tuya sigue ahí.
- Al terminar la tarea entera, con sus rondas, su revisión y sus correcciones, el agente llama a `task_resolve` (`outcome: "done"`) con la rama o el PR y cómo lo comprobó. No espera el merge: Tisty responde «Said done, not published…» con lo que aún no está publicado. Si el git de este equipo muestra el trabajo sin subir, el primer `done` se rechaza, hasta que lo sube o dice `why`.

Al final de la sesión, `workspace_search` con `part_of` ya muestra «Webhook de confirmación» **en curso**, con 1 de 3 pasos y la primera línea de su estado.

## Lo que ves tú

- **En la página de la tarea**, la sección **Estado** con la fecha y el agente. En las notas, los enlaces a «Pagos: decisiones» y a «Conciliación diaria».
- **En el documento**, «Pasarela: notas de integración» muestra la tarjeta de la parte que el agente citó.
- **En Enlazado desde**, «Pagos: decisiones» ahora nombra la tarea.
- **En la red de Brainsty**, las nuevas líneas entran a la base a los pocos segundos. Las ves la próxima vez que abres la red.
- **Nada se cierra sin ti.** Cuando el agente dice que una tarea está hecha, espera en **Por confirmar**.
- **Dos secciones en cada lista.**
  - **Te toca** junta lo tuyo, con su casilla de siempre.
  - **Lo hace el agente** junta lo suyo. Ahí solo confirmas o lo dejas pendiente.
  - La fila muestra las primeras líneas de su prueba, con la rama o el PR, así que no hace falta abrirla.
  - Con dos o más ya hechas aparece **Confirmar las N hechas**.
- **Tu parte enlazada.** Tu tarea compañera dice **espera a «…»** mientras el agente trabaja, y **tu parte de «…»** cuando ya terminó.
- **Retomar está apagado en esta versión.** La vista que reunía las tareas que un agente dejó a medias no está por ahora. Una tarea sigue guardando dónde quedó, y el siguiente agente lo lee.

## Paso desde las 36 herramientas anteriores

Los 42 nombres anteriores (los 36 de esa superficie y seis retirados antes) pasan a las 15 herramientas por dominio (`workspace_*`, `task_*`, `doc_*`, `file_transfer`).

- Un agente que todavía llama a un nombre anterior recibe la herramienta y parámetros exactos de reemplazo, y no pasa nada más.
- `workspace_catch_up` y `workspace_guide` todavía responden como `workspace_resume` y `workspace_help`, y nombran la herramienta nueva, hasta que la 1.62 los quite.
- Cuando todas las filas de una lista comparten un campo, como la lista o la tarea de la que son partes, llega una sola vez, en `each`.

## Lo que conviene saber

- **Agentes sin hooks.** Claude Desktop, DeepSeek Harness y los agentes que solo leen las skills de Tisty, como Kiro o Roo Code, no corren hooks.
  - Les llega solo la pregunta en las respuestas, y solo cuando llaman a Tisty.
  - A los que leen las skills de Tisty, las instrucciones propias de Tisty les dicen igual que empiecen por `workspace_resume`.
- **Con el plugin de Tisty** en Claude Code, los hooks los trae el plugin. Su fila dice **Los trae el plugin de Tisty**. Las skills son de Tisty, que las escribe ahí igual. Mira [[Hooks y skills|Hooks-y-skills]].
- **Trabajo que no edita archivos**, como planificar o investigar, no lo ve el hook del final del turno. Ahí queda la pregunta en las respuestas.
- **GitHub Copilot** puede gastar una solicitud premium en el turno que se le devuelve.
- **Cursor** también corre los hooks de Claude Code. Aunque se disparen los dos, el turno vuelve una sola vez.
- **Devin Desktop**: cuando corre los hooks de Claude Code, Tisty los responde como de Devin, y el turno también vuelve una sola vez.
- **Gemini CLI** corre los hooks solo en las carpetas en que confiaste.
- **Lo oculto queda fuera.**
  - Una tarea que ocultaste nunca se nombra: ni en una búsqueda, ni como vecina en una ficha, ni como parecido, ni en el inicio de una sesión.
  - Una que descartaste le llega solo como decidida que no se hace. Una búsqueda por sus palabras la muestra aparte, tres como mucho, con su título, su día y el motivo que quedó anotado. Una que descartó un agente, en una versión anterior, llega como descartada por un agente, no por ti.
  - Proponer de nuevo el mismo trabajo se frena, salvo que ponga `again`.
  - Tu Diario, mientras no lo abras a los agentes, tampoco se nombra.
- **Donde la enlazaste, lee «a task out of sight».**
  - Si un documento cita o menciona una de esas tareas, el agente lo lee con esas palabras en lugar del enlace, sin título ni id.
  - Si después reescribe el documento, Tisty pone de vuelta tu enlace tal como estaba, byte a byte. Lo oculto no se pierde porque el agente no lo vio.
- **En la carpeta Agentes solo propone.** Lee tus reglas y skills como cualquier documento, pero un cambio suyo queda como propuesta hasta que lo apruebas en la ficha. Lo cuenta [[Una propuesta de tu agente|Carpeta-AGENTS#una-propuesta-de-tu-agente]].
- **Con la puerta cerrada**, las herramientas rechazan todo y los hooks callan.
- **Lo que cuesta.**
  - Una nota tiene lugar para 4.000 caracteres y el estado para unos 3.000.
  - Si los enlaces la pasan de ese largo, queda sin enlazar en vez de rechazarse.
  - El inicio con hooks pesa unos 2.000 caracteres.

## Para seguir

- [[Agentes y MCP|Agentes-y-MCP]]: conectar un agente, los pedidos listos y lo que cuesta.
- [[Herramientas MCP|Herramientas-MCP]]: la lista completa.
- [[La red de Brainsty|Red-de-Brainsty]]: la misma red, dibujada para ti.
- [[Tareas en documentos|Tareas-en-documentos]]: las tarjetas que también deja tu agente.

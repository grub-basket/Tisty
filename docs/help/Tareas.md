# Tareas

En Tisty, una tarea no es una línea que tachas.
Es un pequeño árbol: su página, sus pasos, sus partes, sus archivos y los documentos que crecieron a su alrededor mientras trabajabas.
Cuando la terminas, no se poda: se va entera al [[archivo|El-archivo]].

## ¿Tarea o documento?

Tisty guarda dos tipos de cosas. Distinguirlas es buena parte de usarlo bien.

- **Una tarea es algo por hacer.** Termina, muchas veces pronto. La completas y pasa al archivo. Pero no desaparece: lo que escribiste en su página, sus pasos y sus notas se quedan. Meses después, una búsqueda la encuentra y te cuenta cómo lo resolviste. Una tarea es conocimiento con fecha.
- **Un documento es algo para guardar.** Un manual, una receta, las notas de un cliente o de una máquina, las actas de un año. Se lee una y otra vez, se corrige, se amplía y crece durante años. Rara vez termina.

Por eso una tarea tiene una página propia. Una tarea también es un documento: uno que termina.

**Un ejemplo: un spike**

Un **spike** es una investigación para saber cómo se puede hacer algo antes de hacerlo.

1. Empieza como una tarea: «Averiguar cómo sincronizar con OneDrive». En su página escribes lo que leíste, lo que probaste y lo que descartaste, sección por sección. Vuelves a corregirlo a medida que aprendes. Adjuntas lo que una descripción fija nunca podría contener: la grabación de la reunión, un video de la falla, el análisis del código, el PDF del proveedor.
2. Cuando el camino está claro, divides el trabajo en **partes**: «Iniciar sesión», «Subir archivos grandes», «Retomar una subida cortada». Cada parte es una tarea con sus propios pasos y notas.
3. Completas las partes una a una. Después, el spike. Pasa al archivo.
4. No se pierde nada. Un año después, buscas «¿cómo resolvimos las subidas a OneDrive?» y lo encuentras: su página, sus partes y cada paso, tal como quedaron.

```mermaid
flowchart TD
  A[Aparece algo] --> B{¿Lo vas a hacer,<br/>o a volver a leer?}
  B -->|Hacerlo| T[Una tarea]
  B -->|Volver a leerlo| D[Un documento]
  B -->|Todavía no lo sé| I[Una idea en<br/>Ideas]
  I -->|Convertir en tarea| T
  I -->|Anexar a un documento| D
  T --> P[Su página: notas, pasos,<br/>archivos, grabaciones]
  P --> S{¿Es mucho para una vez?}
  S -->|Sí| K[Divídela en partes]
  K --> C
  S -->|No| C[Complétala]
  C --> R[El archivo:<br/>la búsqueda te dice cómo lo resolviste]
  P -.->|Aprendiste algo que<br/>vas a necesitar de nuevo| D
  D --> G[Léelo, corrígelo y amplíalo<br/>durante años]
```

**La regla corta**

- Lo que vas a hacer es una tarea.
- Lo que vas a volver a consultar es un documento.
- Una receta no es una tarea con pasos. Un pendiente no es un documento.
- A veces una tarea te enseña algo que vas a necesitar de nuevo más allá de ella. Por ejemplo, el arreglo de una falla que vuelve, o cómo quiere un proveedor que le pidan. Guárdalo también en un documento.

**Antes de las dos, muchas veces hay una idea.**

Una idea es un pensamiento atrapado al vuelo, antes de saber si es algo que hacer o algo que guardar.

- Son pocas palabras: 140 caracteres como máximo.
- Lleva fecha y vive en la hoja Ideas.
- Espera a que la ordenes: se vuelve tarea, va al documento de su tema o se aparta.

Una nota es otra cosa: es la línea fechada en la bitácora de una tarea.

Lo que guarda una tarea cerrada, y cómo la encuentra el buscador, está en [[El archivo|El-archivo]].

## Captura: escribe como hablas

No hay formulario que rellenar.

1. Escribe la frase entera en la barra de arriba.
2. Mientras escribes, Tisty separa el día, la lista y la prioridad.
3. Te muestra lo que entendió como etiquetas, **antes** de guardar nada. Corriges cualquiera con un clic.

![Las tareas de hoy, en el tema oscuro: la barra Agregar una tarea con sus pistas, etiqueta, lista, prioridad, fechas tal como se dicen, cada martes y / para elegir; Vencidas, Por vencer y Atrasadas, cada tarea con su fecha, prioridad, lista y etiquetas; e Instalador: probar la actualización desde la versión anterior abierta al lado de la lista](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/es-tareas-hoy-dark.webp)

| Escribes | Entiende |
| :-- | :-- |
| `mañana 10am` | un día y una hora |
| `el viernes` | el próximo que venga |
| `cada martes` | algo que vuelve solo |
| `#casa` | una etiqueta: de qué va |
| `@trabajo` | una lista: dónde ocurre |
| `!planificar` | un cuadrante: hacer, planificar, delegar o prescindible |

Si una parte no se colorea, se queda en el título.
Lo que Tisty no sabe leer, lo deja tranquilo en vez de adivinar.
La referencia completa está en [[Lenguaje natural|Lenguaje-natural]].

Prueba con:

- `Vacuna de Rina el 3 de octubre !hacer #salud`
- `Sacar a Rina todos los días`
- `Revisar el informe el viernes @trabajo`

**Un archivo también se anota.**

Por ejemplo, la foto de un recibo o el PDF de un presupuesto.

1. Pega o suelta el archivo en la barra.
2. El archivo espera debajo de la barra.
3. Presiona `Enter`. Se crea la tarea con el archivo adjunto.

- Si escribiste algo, ese es el título de la tarea.
- Si no, el título es el nombre del archivo, sin su extensión.
- Un archivo de calendario que sueltas ahí sigue trayendo sus citas, como cuenta [Desde un calendario](#desde-un-calendario).

**También desde la barra lateral.**

Bajo **Tareas**, en la barra lateral, hay una línea: «Escribe y presiona Enter».

1. Escribe la frase, como en la barra de arriba.
2. Debajo aparece el día y la hora que entendió, antes de guardar nada.
3. Presiona `Enter`. La tarea se crea.

- `Esc` borra lo escrito.
- El botón **+ Nueva**, al lado de **Tareas**, abre la captura rápida.

## Captura rápida desde cualquier parte

1. Presiona `Ctrl` + `Shift` + `Space`, estés donde estés.
2. Se abre una ventanita para una tarea.
3. Escribe y presiona `Enter` para guardarla. Con `Esc` la cierras y sigues con lo tuyo.

- `Tab` la cambia a **Idea**, que va a [Ideas](Documentos#ideas).
- `Tab` también la cambia a **Diario**, que escribe en hoy en el [Diario](Documentos#diario).
- Si ese atajo ya lo usa otro programa, Tisty toma otro. Te dice cuál en **Configuración › Tareas y avisos**.

## Las vistas

Las vistas te muestran tus tareas de distintas maneras.

- **Hoy**: lo que pide el día, lo más urgente primero. Tiene estos tramos:
  - **Vencidas**: pasó su límite. Va en rojo.
  - **Por vencer**: faltan tres días o menos para su límite.
  - **Atrasadas**: pasó el día que planeaste. Va en ámbar.
  - **Para hoy**.
  - **En curso**: empezó y aún no llega a su límite. Va plegado, para que un proyecto largo no llene la lista todos los días.

  Cada fila dice cuándo vence («vence en 3 días», «vence mañana»). Si está atrasada, dice desde cuándo.

- **Próximo**: lo que viene.
- **Se repiten**: lo que vuelve por su cuenta.
- **Todas**: todo lo abierto, sin filtro. En la barra lateral, el primer icono de la fila de vistas, **Todas las tareas**, la abre sobre todas las listas.
- **Vencidas** y **Atrasadas**: solo lo vencido, o solo lo atrasado.
  - Cada una se abre desde su cuenta, entre las cuatro del día, arriba en la barra lateral.
  - Mientras estás en ella, aparece junto a Hoy.
  - Las otras dos cuentas, **para hoy** y **por venir**, abren Hoy y Próximo.
  - Una cuenta siempre se abre sobre todas las listas, aunque hubieras filtrado la vista a algunas.
  - Pasado 99, una cuenta dice **+99**. El número completo aparece al pasar el puntero.
- **◆ Por confirmar**: solo las tareas que un agente dio por hechas o dijo que no se harán. Esperan tu decisión.
  - Aparece después de **Todas**, con cuántas son, y solo mientras alguna espera.
  - También la abre la fila **◆ Por confirmar** bajo las cuatro cuentas del día, en la barra lateral, mientras alguna espera.
  - Cuenta solo las listas a las que filtraste la vista.
  - Cada fila dice lo que dijo el agente, firmado como elegiste en **Configuración › Agentes** para las filas.
  - Respondes ahí mismo. **Completar** la cierra (o **No lo haré**, si el agente dijo que no se haría). **Sigue pendiente** le quita la marca.
  - Con dos o más, **Confirmar las N** las toma todas: las hechas se cierran y las que no se harán se descartan. Una rutina se confirma de a una.
  - Confirmar una tarea madre da por hechas sus partes que el agente ya dijo listas.
  - Los pasos que un agente da por listos no están aquí: esperan en la página de la tarea.

**Lo que hace el agente, aparte**

En cada lista, las tareas que un agente anotó para sí van en **Lo hace el agente**, aparte de **Te toca**.

- Ahí una fila no tiene casilla.
- Muestra las primeras líneas de su prueba, con la rama o el pull request.
- La confirmas o la dejas pendiente.
- Con dos o más ya hechas, **Confirmar las N hechas** las confirma a la vez.

No hay premios por vaciar la lista.

**Cómo se reparte la ventana**

- La ventana tiene tres columnas como máximo: lo que estás mirando, la lista y la tarea que abriste.
- La lista se queda donde está. No se corre al centro del espacio que sobra, así que abrir una tarea no mueve nada.
- Si la ventana es lo bastante ancha, una columna te cuenta el resto del día: lo que viene en la semana, los cuatro cuadrantes con sus cuentas y las listas en uso. Cuenta todo tu almacén, y cada cifra es una entrada.
- Si estrechas la ventana, esa columna se aparta. Una tarea siempre le gana el espacio.
- Las cuatro cuentas del día quedan arriba en la barra lateral.

## Prioridades: la matriz de Eisenhower

Dos preguntas, cuatro casillas: ¿corre prisa? ¿Importa?
Es el método que se atribuye al presidente Dwight D. Eisenhower, y que Stephen Covey popularizó en *Los 7 hábitos de la gente altamente efectiva*.
Ordenas lo que tienes por urgente frente a importante. Cada cuadrante te dice qué hacer con ello.

![Prioridades: Hacer, Planificar, Delegar y Prescindible, con Urgente y No urgente arriba e Importante y No importante al costado, cada cuadro con su cuenta y sus tareas, y Lo que falta por clasificar · 61 junto al título](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/es-prioridades-light.webp)

| Cuadrante | Qué significa | Se escribe |
| :-- | :-- | :-- |
| **Hacer** | urgente e importante: hoy | `!hacer` |
| **Planificar** | importante, sin prisa: ponle fecha antes de que se vuelva urgente | `!planificar` (o `!decidir`, su nombre anterior) |
| **Delegar** | corre, pero no es tuyo | `!delegar` |
| **Prescindible** | ni corre ni importa; su botón «No haré ninguna» las descarta todas cuando estés seguro | `!prescindible` |

**Para poner una tarea en un cuadrante**

- Arrástrala a su cuadrante, o escríbelo en la frase.
- O toca el **+** de un cuadrante. Se abre la captura rápida con ese cuadrante ya puesto.

Lo que nadie ha clasificado espera en la bandeja de al lado, sin regañarte. La bandeja se abre como la dejaste.

Los cuadrantes no son una escala. Por eso `!1` no significa nada y se queda en el título.
`!urgente` solo tampoco es un cuadrante: sirve tanto para *hacer* como para *delegar*.

## Listas y etiquetas

Son dos formas de ordenar, y no compiten:

- Una **lista** dice dónde ocurre: `@casa`, `@trabajo`. Una tarea está en una sola.
- Una **etiqueta** dice de qué va: `#salud`, `#compras`. Una tarea lleva las que quieras.

**Para cambiar una lista**

1. Haz clic derecho sobre la lista, en la barra lateral.
2. Cambia su nombre, icono o color. También puedes archivarla cuando todo lo que tiene está cerrado, o eliminarla.

Las etiquetas se comparten con los [[documentos|Documentos]]. La pantalla de Etiquetas muestra las tareas bajo una etiqueta y, debajo, los documentos.

## Lo que guarda una tarea

Una tarea se abre al lado de la lista, no encima.

- Arriba ves sus fechas, su lista, sus etiquetas y su prioridad.
- Debajo está **su página**: un documento en Markdown como cualquier otro.

![La página de Instalador: probar la actualización desde la versión anterior: su lista, fecha, fecha límite, prioridad y etiquetas arriba; Description, Done when y Steps con tres de siete marcados; y a la derecha Partes, Lo que lleva y El trayecto, desde Nace hasta cada paso hecho](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/es-pagina-de-tarea-light.webp)

**La página**

La página nace con secciones para llenar: **Descripción**, **Para estar lista**, **Pasos**, **Notas** y **Al cerrarla**.
Cada una trae una pista en gris que se va al escribir.

- Se escribe como cualquier documento: mira [[El editor Markdown|Editor-Markdown]].
- Un archivo que pegas o arrastras en ella queda adjunto.
- El trayecto cuenta cada cambio.

**Para agregar, renombrar o quitar secciones**

1. Presiona **Secciones**. Ahora puedes escribir los títulos.
2. **Agregar una sección** suma una al final.
3. El botón junto a cada título quita esa sección, sin borrar lo escrito en ella.
4. Presiona **Listo** para volver a la página.

Fuera de ahí, los títulos no se escriben: el menú `/` no ofrece títulos, y un `#` escrito queda como texto.

**Ver el texto con sus marcas**

En la columna de la tarea, **Ver Markdown** muestra el texto con sus marcas. **Ver enriquecido** vuelve.

**Un recordatorio, o tu calendario**

En la fila de arriba también pones un recordatorio:

1. Toca **⏰ recordatorio**.
2. Elige cuándo.
3. Toca **Recuérdamelo**.

En una tarea con fecha o fecha límite, ahí mismo está **Guardar en mi calendario**. Mira [Reparto y recordatorios](Reparto-y-recordatorios#recordatorios).

**El historial y la bitácora**

Debajo de la página se pliega el **Historial**. Guarda lo que la tarea traía escrito de antes y lo que un agente anota en ella: su bitácora.

- La página no copia la bitácora. Encima de la página, a la derecha, **↓ Bitácora · 3 notas** te lleva hasta ahí, y la abre si la plegaste.
- Sin notas, ese botón no aparece.
- Un agente recibe la bitácora igual con `workspace_read`, junto con cuántas notas tiene.
- Una nota que un agente marcó como importante muestra **Importante**, y **quitar la marca** se la quita.

**A página completa**

Abierta a página completa, la tarea gana una columna con su propio trayecto: cuánto lleva abierta, cuánto está hecho y cada cambio por el que pasó.

**El enlace de una tarea**

Cada tarea tiene un enlace, para llegar a ella desde un documento, un chat u otra app.

1. Abre la tarea y presiona **⋯** al pie, o haz clic derecho en su fila de una lista o de la búsqueda.
2. Elige **Copiar enlace**. Tisty dice **Enlace copiado**.
3. Pégalo donde lo necesites.

- Pegado en un documento o en la página de una tarea de Tisty, queda como un enlace con el título de la tarea.
- Pegado en cualquier otro lugar, es la dirección: `tisty://task?id=01KA7B3VJ9RZ0Q8M5N2X4Y6W1T`. Abre Tisty en esa tarea.
- Con el teclado, `Shift` + `F10` o la tecla de menú sobre una fila abre el mismo menú.

**Fecha o fecha límite**

Una **fecha límite** no es lo mismo que un plan. `antes de`, `hasta` y `vence` abren una. Mira [Lenguaje natural](Lenguaje-natural#fecha-o-fecha-límite).

## Pasos y partes

**Los pasos**

Cada casilla que escribes en la página, `- [ ]`, es uno de sus pasos.

1. Lo marcas ahí mismo.
2. El trayecto guarda cuándo nació y cuándo se marcó.
3. Para sumar otro, toca **Agregar un paso**, bajo la lista.

Un paso que dejas vacío se quita solo.
Un paso es una línea. El registro guarda sus primeros cien caracteres.

**Cuando un paso necesita más: una parte**

1. Pasa el puntero sobre la casilla abierta del paso.
2. Presiona **↗**.
3. El paso se vuelve una tarea propia: una **parte** de esta.
4. En su lugar queda su tarjeta, con los pasos que lleva y su fecha.

- Un clic en la tarjeta la abre. Su círculo la marca hecha.
- Esa misma tarjeta cita una tarea en cualquier documento. Mira [Citar una tarea](Documentos#citar-una-tarea).

**Escribir una parte nueva en la página**

1. En la página, abre el menú `/`.
2. En **Tarea**, elige **Una tarea nueva**.
3. Escribe la parte como en la captura rápida.

Su tarjeta queda donde la escribiste.

**Lo que conviene saber de las partes**

- Una tarea con partes muestra **▣ 3/7** donde contaría sus pasos. Sus partes se pliegan debajo.
- Las despliega en cualquier vista. Las que esa vista deja fuera esperan plegadas bajo «3 más fuera de esta vista», hasta que las pidas.
- Una tarea con fecha, fecha límite y partes muestra una barra fina. Compara cuánto de su plazo pasó con cuántas de sus partes están cerradas. Dice **Va al día**, **Va lenta** o **No llega**. El tramo plegado **En curso** cuenta las que se están quedando atrás.
- En otras vistas, cada parte nombra a su tarea con **⌂**.
- Junto a la página, **Partes** recibe una nueva en su propia línea.
- **Es parte de otra…** busca por nombre la tarea a la que pertenece.
- **Soltarla** la separa.
- El trayecto de las dos cuenta cuándo se sumó una parte y cuándo se soltó.
- Si cierras una tarea con partes abiertas, Tisty te pide soltarlas en el mismo gesto. Deshacer las devuelve.
- Junto a la página, **Enlazado desde** dice qué documentos y qué otras tareas citan o mencionan esta. Mira [[Tareas en documentos|Tareas-en-documentos]].
- Una tarea creada desde un documento, o desde una idea de Ideas, muestra **Nació en** junto a su página. Un clic abre ese documento.

## Una tarea en capas

Una tarea que tu agente lleva en capas se abre como su **madre**: la tarea entera, con sus pasos, sus PR y sus issues colgando de ella.

**La madre**

- **Qué sigue** pone lo importante primero. En una tarea con partes, también puede seguir una parte abierta del agente, después de los pasos propios del mismo peso.
- **Pasos y sus etapas** muestra cada paso con su etapa: pendiente, en curso, por confirmar, hecho o descartado. Un paso descartado dice por qué, y los descartados se juntan aparte.
- **Partes**, en una tarea con partes: cada parte con su etapa, sus pasos hechos, sus alertas (PR fallidos, issues abiertos, marcada importante), si es tuya y si espera tu palabra. Las terminadas se cuentan aparte, y los pasos de la tarea nunca suman los de sus partes.
- **PR** reúne todos los PR de la tarea, cada uno con su paso y su estado, y debajo los de cada parte, agrupados por parte. Arriba cuenta los abiertos: los que no se mergearon ni se descartaron. Una rama que aún no tiene PR dice **rama, sin PR** y se cuenta aparte. Uno abierto dice cómo está en el git de este equipo, según su último fetch: subido, mergeado en main, commits sin subir o cambios sin commit.
- Junto a ella, **Páginas** lleva a cada paso, a la bitácora de la tarea, al historial y a cada PR. `Esc` sube un nivel.

**En una rutina**

- La madre muestra la vuelta abierta y una línea de vueltas: su número, las cumplidas, saltadas y desechadas, la racha, y la vuelta anterior con lo que dejó abierto.
- La página es de toda la rutina, así que un Estado que esta vuelta no escribió se marca como de una vuelta anterior.

**Cuando se cierra**

Una tarea cerrada se abre siempre como su madre cerrada, la haya llevado en capas o no, y leerla no escribe nada.
**Trabajo finalizado** junta lo entregado, sus PR, los issues resueltos y los que siguen abiertos, los pasos sin tildar al cerrar, los descartados con su porqué, lo que quedó abierto y lo que se llevó al documento vivo.
Una desechada dice **Desechada**, con su porqué o «Sin motivo». Su bitácora está en **Páginas**.

**La página de un paso**

Tiene **Bitácora**, **PR**, **Pendientes**, **Issues**, **Descartados** y **Referencias**, cada una solo cuando guarda algo.
Si el agente dio el paso por listo, ahí mismo eliges **Confirmar** o **Todavía no**.

**La bitácora y el historial**

- La **bitácora de la tarea** guarda lo que no es de un solo paso. Lo de un paso va en la página de ese paso.
- El **Historial** lo arma Tisty con los eventos de la tarea; nadie escribe en él. **Mostrar** lo filtra: toda la tarea, solo la tarea o un paso.

**Un PR**

1. Arriba está su registro: su paso, su estado, el porqué, el enlace, el repositorio, la rama y el commit.
2. Debajo, **Commits de la rama**: los lee ahora del git de este equipo, sin red, y no los guarda.
3. Encima de los commits, si se puede mergear:
   - **Se puede mergear en main**.
   - **Tiene conflictos con main**.
   - **Ya está en main**: lo que trae la rama ya entró por otro camino, como un squash.
   - **No se pudo calcular**: git no respondió a tiempo, o es anterior a la versión 2.38.

Al lado dice cuántos commits no están en la base y cuántas de sus líneas nuevas ya están en ella.

- Tisty prueba la mezcla aparte: tu repositorio no se toca.
- Leer los commits pide git instalado en este equipo. Tisty corre el primer git que está en una carpeta absoluta de tu PATH, nunca uno que traiga el repositorio.
- En un Mac, si no dejaste que Tisty entrara a la carpeta del repositorio, lo dice. **Abrir Ajustes del Sistema** te lleva a Privacidad y seguridad › Archivos y carpetas.
- Si la carpeta es de otro usuario, como en un disco externo o de red, git no la lee. Tisty muestra el comando que autoriza solo esa carpeta; nunca lo corre por ti ni autoriza todas.
- Si este equipo no tiene la carpeta del repositorio, **Elegir su carpeta…** la busca. Tisty la recuerda solo aquí, y solo si su origin es ese mismo repositorio.
- Si la rama ya no está, o el PR no tiene rama, queda solo su registro.
- Sin red no hay comentarios ni checks de GitHub o GitLab: el estado del CI está en el porqué que escribió el agente.

## Desde un calendario

Un archivo de calendario (`.ics` o `.ical`) trae sus citas y pendientes como tareas.

1. Arrastra el archivo a la ventana, fuera de un documento. Mientras lo arrastras, la ventana te dice dónde soltarlo. También puedes abrirlo con Tisty.
2. Se abre **Desde el calendario**. Muestra cada cita con cuándo, dónde, cómo se repite y su recordatorio.
3. Elige las que quieres y la lista donde van.
4. Tisty las crea como tareas.

**Lo que conviene saber**

- Respeta la zona horaria de cada evento, también las de Outlook.
- Respeta las repeticiones simples. Una serie que empezó hace tiempo entra en su próxima vez.
- Si el evento trae su propia alarma, esa es el recordatorio.
- Si no la trae: media hora antes de una cita con hora, o la víspera a las 18:00 de un día completo.
- Lo cancelado, lo ya hecho y lo que ya importaste se muestran, pero no se vuelven a crear.

**Para abrir un `.ics` con Tisty con doble clic**

Tienes que elegirlo tú:

- En Windows: clic derecho → Abrir con → Elegir otra aplicación → Tisty, con «Usar siempre».
- En el Mac: Obtener información → Abrir con → Tisty → Cambiar todo.

## Rutinas

Una rutina tiene una sola página para todas sus vueltas. Sus secciones son **Para qué**, **Cada vuelta** y **Esta vez**.

**Al completar una vuelta**

1. Las casillas de **Cada vuelta** se desmarcan solas.
2. La fecha avanza a la siguiente vuelta.
3. Lo que escribiste en **Esta vez** se guarda en **Vueltas**, plegado bajo la página. Queda con cuántos pasos marcaste y cuándo se cerró.
4. **Esta vez** queda en blanco para la próxima.

Lo que escribas en **Esta vez** es de la vuelta que corre.

## Revisión semanal

Sin un repaso cada tanto, lo capturado se acumula sin decidir.
**Revisión semanal** junta en una página lo que conviene mirar una vez por semana.
La abres en la fila de vistas de la barra lateral.

Tiene tres paradas. Cada parada se marca ✓ cuando ya no espera nada:

1. **Por decidir**: las tareas sin lista. Tienes **Abrir**, para darles lista o fecha, **Completar** y **No lo haré**. Si quedan ideas, **Abrir Ideas** te lleva a donde se ordenan.
2. **Marcados como pasados**: los documentos que un agente marcó, con su motivo. Puedes **Archivar**, **Borrarlo** o **Quitar la marca**.
3. **Hace tiempo que no abres**: los mismos de la Biblioteca, sin abrir en este equipo ni escribir en 60 días. Puedes **Abrir** o **Archivar**.

**Para que te avise cada semana**

1. Elige el día, la hora y la lista. Si no cambias nada, suena el viernes a las 17:00.
2. Toca **Avisarme cada semana**.
3. Tisty crea una tarea normal, **Revisión semanal**, que se repite cada semana.

- Suena aunque Tisty esté cerrado, como cualquier recordatorio.
- Tisty la reconoce por su etiqueta **#revisión-semanal**. Por eso puedes cambiarle el nombre.

**Al terminar**

**Terminar la revisión** completa la vuelta de esta semana. La siguiente nace con su aviso.

**Con tu agente**

El día que toca, tu agente se entera al ponerse al día y puede ofrecerte recorrerla contigo.

- Solo cuenta lo que espera en cada parada, y ayuda en lo que le pidas.
- No archiva, borra ni cierra nada por su cuenta.

![La Revisión semanal y sus tres paradas: Por decidir, 38, con Abrir Ideas, 38 por ordenar; Marcados como pasados, con su ✓ y Aquí no espera nada; y Hace tiempo que no abres, 17 documentos sin abrir ni escribir en 60 días, cada uno con Archivar](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/es-revision-semanal-light.webp)

## Terminar y descartar

**Para terminar una tarea**

1. Ponte sobre la fila de la tarea, en la lista.
2. Presiona `Ctrl`/`⌘` + `Enter`.
3. La tarea se va al [[archivo|El-archivo]] con todo lo que tiene.

Mientras escribes en su página, esas mismas teclas ponen un salto de página.

**Para terminarla con un resumen**

1. Toca **Cerrar con resumen**.
2. Escribe dos líneas de cómo salió.
3. La tarea se termina. Tus líneas van primero en **Al cerrarla**. En una rutina, quedan con su vuelta.

**Para descartarla**

**No lo haré** la aparta sin hacerla. También llega al archivo.

**Después de cerrarla**

- Su página se guarda con ella. Se lee, pero ya no se escribe: ni tú ni un agente.
- Si la reabres, vuelve.
- Si su trabajo falló, un agente puede pedirte que la reabras, diciendo por qué. Sigue cerrada y espera en **Por confirmar** con **Reabrir** y **Dejarla cerrada**. Mira [Pedir reabrir](Qué-puede-hacer-un-agente#pedir-reabrir-una-tarea-cerrada).

Las tareas que un agente da por hechas esperan en **Por confirmar**. Mira [[Qué puede hacer un agente|Qué-puede-hacer-un-agente]].

## Con tu agente

La misma tarea que guarda tu trabajo es la memoria del agente de IA que conectas por [[MCP|Agentes-y-MCP]].

- **Lo que anota es suyo para mantenerlo al día.** Describe la tarea, planifica los pasos y marca cada uno al terminarlo. Anota en la bitácora lo que aprende. Reparte un trabajo grande en partes.
- **Lo que la cierra sigue siendo tuyo.** En una tarea que escribiste tú, el agente trabaja como en un documento: la descripción, la página, los pasos abiertos, el título y la lista.
  - Un paso que da por listo espera a que lo marques tú.
  - El día lo mueve solo cuando se lo pides, y cerrar siempre es tuyo.
  - Mientras un paso espera, la fila lo cuenta aparte: **1/3 ◆1**. Al dejar el puntero encima, dice «1 por confirmar». Lo mismo hace **Lo que lleva**, en la página completa.
- **Tuya o suya, nunca de los dos.** Hay cosas que solo tú puedes hacer: probarlo a mano, publicar, hacer merge.
  - El agente te las pasa a una tarea tuya, una por tarea.
  - Esa tarea dice **espera a «…»** mientras él trabaja, y **tu parte de «…»** cuando terminó.
  - Nunca deja abierta la tarea del agente.
- **La página le dice cuándo parar.** *Para estar lista* dice cuándo termina la tarea. Los pasos sin marcar dicen qué falta. Así, la próxima sesión empieza ahí.
- **La bitácora evita que se repita.** Lo que se probó y se descartó queda con fecha. La próxima sesión, u otro agente, lo lee antes de volver a intentarlo.
- **Un ticket, una tarea.** La tarea queda anotada con su origen (un ticket, un hilo). Así, el mismo trabajo nunca se anota dos veces.
- **El archivo responde primero.** Antes de proponer nada, el agente busca en las tareas cerradas. «¿Cómo resolvimos esto?» vuelve con la línea que lo dice.

Más en [Un día con tu agente](Agentes-y-MCP#un-día-con-tu-agente).

## Tisto

Tisto es el castor de Tisty, el del lápiz detrás de la oreja.

- Cuando llevas unos cuantos caracteres en la barra para escribir una tarea, se asoma sobre ella y mira lo que escribes.
- Nunca tapa nada, y se va solo.

**Para trabajar sin él**

Apaga **Que Tisto se asome** en **Configuración › Aspecto y ventana**.

**El aviso al terminar**

Al terminar una tarea, o al apartarla con **No lo haré**, un aviso dice que queda en el archivo. Ofrece **Deshacer**, que la reabre.

- Sale con las tareas principales que cierras tú. No sale con sus partes ni con las que se repiten.
- Sale solo para la última que terminaste.
- Sale aunque Tisto no se asome.

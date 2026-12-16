# Paso a paso con tu agente de IA

Esta hoja es una página de la guía.
Cuenta cómo trabajar con un agente de IA en Tisty:

- cómo conectarlo;
- cómo darle o quitarle la voz;
- cómo hacer que no se le olvide anotar;
- cómo pasar el trabajo entre agentes y equipos;
- qué le enseñan las skills de Tisty;
- qué puede hacer y qué no;
- cómo pedirle las cosas.

## Conectarlo

1. Abre **Configuración › Agentes › Conectados**.
   Tisty encuentra los agentes que tienes instalados, como Claude Code, Codex, GitHub Copilot, Cursor o Gemini CLI.
   Junto a cada uno te dice cómo está:
   - **Conectado**: ya abre este Tisty.
   - **Sin conectar**: presiona **Conectar**. Escribe Tisty en la configuración de ese agente y solo toca su propia línea.
   - **Apunta a otro Tisty**: apunta a una copia que ya no está. **Corregir** te muestra qué va a escribir. Con tu sí, lo apunta aquí. La ventana también te avisa.
   - **Usa tu otra instalación de Tisty**: otra copia que sigue en este equipo, como la de la Store y la de winget a la vez. Las dos funcionan, así que nada cambia solo. **Corregir** la trae a esta si quieres.
   - **Escrito a tu manera**: tiene una entrada de Tisty que Tisty no puede comprobar. Tisty la deja como la escribiste.
   - **No se pudo leer**: Tisty no pudo leer su archivo, así que no lo toca.
   - **Puede que esté**: solo quedó su carpeta, así que quizás ya no está instalado.
   - **A mano**: guarda su configuración en un formato que Tisty no escribe. La fila te muestra qué pegar.
2. Para conectar de una vez todos los que esperan, presiona **Conectar los 3 detectados**. El número es el de los que haya.
   Si el tuyo no aparece, usa el buscador bajo la lista. Lo encuentra entre los agentes que Tisty conoce.
3. Antes de escribir nada, Tisty te muestra los archivos.
   Cada uno tiene una casilla, para que puedas dejarlo fuera.
   Lo que desmarcas queda apagado, con su interruptor bajo la fila del agente.
4. Cierra el agente del todo y ábrelo de nuevo.
   Lee su configuración al abrirse.

**Qué más llega al conectarlo**
Tisty le pone también sus hooks y las skills de Tisty, si ese agente los usa.
Quedan encendidos. Más abajo, esta página te los cuenta y dice qué agentes los usan.

- Codex corre los hooks solo después de que los apruebes en él con `/hooks`. Su fila te lo recuerda.
- En Factory Droid, Tisty no agrega hooks si con eso dejaría sin efecto hooks tuyos. La fila te dice qué mover.

¿Prefieres hacerlo a mano, con un plugin o dentro de WSL?
Cada forma está en [agentes y MCP](https://www.tisty.app/es/ayuda/agentes-y-mcp/).

## Darle o quitarle la voz

Tisty le deja una puerta a tu agente, y la manejas tú.
Viene abierta al instalar.

**Para cerrarla**
En **Configuración › Agentes › Puerta**, presiona **Quitarle la voz**.
Mientras está cerrada, todo lo que intente un agente se rechaza. No lee ni escribe nada.

**Para abrirla otra vez**
Presiona **Dejar que un agente anote**.

**Si un agente intenta entrar mientras está cerrada**
La ventana te avisa («Claude Code intentó entrar»).
**Dejarlo entrar** abre la puerta ahí mismo.

Nada escucha hasta que conectas un agente.
El agente arranca Tisty cuando lo necesita, en este equipo, sin puerto ni cuenta.

> [!WARNING]
> Lo que un agente lee se lo lleva al servicio con el que trabaja.
> Eso vale también para lo que le llega al empezar cada sesión con los hooks, más abajo.
> Más en [privacidad](https://www.tisty.app/es/ayuda/privacidad/).

## Que no se le olvide anotar

Un agente concentrado en el código se olvida de Tisty.
Hay dos ayudas.
Las dos se apagan en **Configuración › Agentes › Puerta**.

**Pedirle que deje su tarea al día.**
Esta llega a todos los agentes, pero solo cuando el agente llama a Tisty.

- Supón que el agente sigue trabajando, pero deja la tarea que abrió sin una palabra suya durante diez minutos, o mientras escribe otras tres cosas.
  Entonces la siguiente respuesta de Tisty le pide una vez que marque lo que hizo.
- Si marcó todos los pasos, Tisty primero le pregunta si queda algo planeado, como otra ronda, una revisión o una corrección, para que lo agregue como pasos.
  Luego, si la tarea entera está hecha, le pide que lo diga, con la prueba.

**Los hooks.**
Hacen que Tisty le hable a tu agente en ciertos momentos, aunque el agente nunca lo llame.
Los corren Claude Code, Codex, Cursor, Antigravity CLI, Gemini CLI, GitHub Copilot, Qwen Code, Factory Droid, Devin Desktop y OpenCode.
Funcionan desde la próxima sesión del agente, mientras la puerta esté abierta:

- Al empezar cada sesión, el agente recibe:
  - la tarea que se escribió por última vez desde esa sesión o esa carpeta;
  - sus últimas tareas abiertas en este equipo;
  - lo que se movió y lo que apremia.
- Si un turno editó archivos sin anotar nada en Tisty, los hooks le devuelven el turno una vez. Así marca lo que terminó.
- Si un turno dejó marcados todos los pasos de su tarea sin decir que la terminó, también se lo devuelven una vez. Primero le preguntan si queda algo planeado, para agregarlo como pasos, y solo después que la diga hecha. Nunca pasa con una tarea tuya.
- Después de un `git push`, un `gh pr create` o un `gh pr merge`, dicen cuál pasó y le piden anotar el pull request en su tarea, o la rama mientras no tenga pull request. En Claude Code, Devin Desktop y OpenCode, se lo piden al momento. En los demás, al terminar el turno.
  Si esa tarea tiene partes abiertas, nombran la parte en su lugar o, con varias, preguntan cuál y las nombran.
- Después de que dice que una tarea está hecha, si trabaja en una rama con commits que main no tiene, según el último `git fetch`, y ni la tarea, ni su madre ni sus partes anotan una rama o un pull request, y el agente no nombró ninguno al decirlo, le piden anotarla. En Claude Code, Devin Desktop y OpenCode.

Para poner los hooks, quitarlos o pausarlos:

- Llegan con el agente al conectarlo.
- En un agente que conectaste antes, abre su fila. El interruptor de **Hooks** te dice qué archivo va a escribir y los pone ahí. Ese mismo interruptor los saca.
- **Recordarle al empezar y al terminar cada turno** los pausa sin quitarlos.
- OpenCode los recibe como un plugin propio, `~/.config/opencode/plugins/tisty.js`.
- Los que dejó una versión anterior de Tisty se ponen al día al abrir Tisty, si no los cambiaste.

**Relevo entre tus equipos.**
Está apagado en esta versión.
Tisty ya no anota las sesiones de los agentes ni cómo está git al empezar una sesión, y no envía nada a tus otros equipos.

## Que sepa cómo trabajar: las skills de Tisty

Tisty trae ocho skills que le enseñan a tu agente a trabajar con él.
No hay comandos que aprender.
Le hablas con tus palabras, y tu agente sabe qué hacer.
La excepción es `tisty-consolidate`, que llamas por su nombre.

| Skill | Qué hace | Pídele a tu agente |
| --- | --- | --- |
| `tisty-idea` | Guarda una idea cuando se lo pides, con un nombre corto en Ideas que te la recuerda, y te da el enlace a la hoja. El detalle espera a que la definas | «Guarda esta idea» |
| `tisty-define` | Te entrevista sobre lo que quieres definir: una pregunta a la vez, con su recomendación, y primero lo importante. Al cerrar deja un documento claro con la definición y el plan que sale de lo que decidiste | «Entrevístame sobre esto» |
| `tisty-task` | Convierte un proyecto ya definido en una tarea con sus partes y suma su diseño a la definición, su único documento, cada uno enlazado al otro. Si la definición ya tiene plan, sigue desde ese plan | «Construyámoslo» |
| `tisty-bug` | Registra un bug cuando se lo pides, como una tarea con qué falla y cómo verlo. Si bloquea otra tarea, el estado de esa tarea lo dice. Nunca lo arregla | «Registra este bug» |
| `tisty-report` | Deja lo que se auditó o investigó en un documento que cualquiera puede leer, con cada hallazgo y su evidencia | «Escribe el informe de la auditoría» |
| `tisty-daily` | Te cuenta lo que hiciste hoy en pocas líneas por lista, o como le pidas, a partir de Tisty, y de las sesiones de hoy de tu agente cuando se las pides. Solo lee, salvo que le pidas anotarlo en tu diario | «¿Qué hice hoy?» |
| `tisty-handoff` | Deja el trabajo listo para la próxima sesión, en una tarea y nunca en un archivo suelto. Pone las rutas y los comandos entre comillas invertidas. En una tarea que lleva, escribe el **Estado** después de sus notas y registros, y compacta las notas largas leyendo la página entera justo antes | «Deja esto listo para el próximo agente» |
| `tisty-consolidate` | Ordena un documento: primero te da un diagnóstico, y no borra nada. Solo actúa cuando la nombras | «/tisty-consolidate Presupuesto 2027» |

Todas leen la conversación entera antes de escribir.
Guardan lo que importa con tus palabras:

- qué se decidió y por qué;
- qué se descartó;
- qué sigue abierto;
- el error exacto o la evidencia, tal como apareció.

Lo que nadie dijo, lo preguntan en vez de inventarlo.
`tisty-define` pregunta antes de crear una carpeta para la definición.
Cuando se lo pides, `tisty-daily` lee de las sesiones de hoy solo tus mensajes y las respuestas finales del agente, filtrados y con un límite.

**Cómo encenderlas.**
Llegan con el sí que conecta un agente.
Para revisarlas o encenderlas después:

1. En **Configuración › Agentes › Conectados**, abre la fila de un agente.
2. En **Skills**, presiona **Cambiar**.
   Se abre su ficha. Dice dónde van en este equipo y qué lee Tisty para escribirlas.
3. Presiona **Encender en este equipo**. Ese es su sí.

Tienen su propio sí y no necesitan la carpeta Agentes.
Tisty las escribe en la carpeta de skills de tus agentes:

- `~/.claude/skills`, para Claude Code;
- `~/.agents/skills`, la carpeta del estándar Agent Skills. La comparten Codex, Copilot, Gemini, DeepSeek Harness y Cursor, y también la leen OpenCode, Kilo Code, Factory Droid, Amp, Qwen Code, Roo Code, Windsurf y Devin Desktop;
- la carpeta `skills` de Kiro, Cline y Antigravity.

Algunas cosas que conviene saber:

- **Se actualizan solas** con cada versión de Tisty.
  Nunca pisan una skill tuya con el mismo nombre, ni una copia que cambiaste.
- **Valen solo en este equipo.**
  En otro equipo, lo decides allá.
  Si pausas Agentes, las skills siguen: tienen su propio interruptor.
- **En WSL**, cada distro aparece en **Configuración › Agentes › Conectados**, por ejemplo «Ubuntu · WSL».
  Tiene **Reglas y skills de Agentes** y **Skills de Tisty**, cada una con su propio sí.
  Tisty solo escribe hacia la distro y no trae nada de vuelta. Nunca toca sus hooks ni la memoria de los agentes.
  Si la distro está detenida, Tisty espera a que arranque.
  Tus propios hooks, más abajo, se registran en ella con su propio sí.
- **Apagar en este equipo** las saca de las carpetas de tus agentes, con un respaldo.
  No se eliminan: siguen en Tisty, listas para encenderlas otra vez.
- **Con el plugin de Tisty** en Claude Code, los hooks ya vienen en el plugin. Su fila dice **Los trae el plugin de Tisty**.
  Las skills, en cambio, las escribe Tisty igual.

**Un ejemplo.**
Yisset conecta Claude Code y deja marcados sus hooks y las skills.

- Al otro día, al empezar la sesión, el agente recibe sus tareas abiertas.
  Abre la que estaba haciendo, «Exportar el reporte mensual a CSV», y sigue desde su **Estado**.
- Antes de irse, Yisset le dice «Deja esto listo para el próximo agente».
  El agente marca los pasos, pone el estado al día y deja una nota con lo que descartó.
- Eso queda en la tarea.
  Otro día, en Codex, Yisset nombra la tarea por su título. Codex lee ahí mismo el estado y la nota.
- Si el plan se agota a mitad de un turno, Yisset abre Codex en la misma carpeta.
  Codex ya recibe esa tarea y si su estado es más viejo que las últimas ediciones.
- Codex no recibe cómo está git al empezar. Yisset hace commit y push antes de pasarse a otro equipo.

**Cambiar de agente a mitad de una tarea.**
Cuando un agente se queda sin plan a medio camino, o te cambias de cuenta o de equipo:

- Dile «Deja esto listo para el próximo agente». Marca los pasos y escribe dónde quedó la tarea.
- Haz tú el commit y el push de lo que haya en git. Tisty no lleva el trabajo que no subiste.
- Abre el siguiente agente. En la misma carpeta de este equipo, empieza con esa tarea. En otro equipo que sincronizas, nombra la tarea por su título.
- Cuando vuelve el mismo agente, el pedido `pick_up` le trae la tarea que estaba haciendo.
- Una marca de hecha o descartada se queda al cambiar: desde otra app u otro equipo no se puede retirar. La respondes tú, o se retira desde donde se dio.
- La vista **Retomar** está apagada en esta versión.

Todo, caso por caso y con las llamadas del agente, está en [hooks y skills](https://www.tisty.app/es/ayuda/hooks-y-skills/).

## Tus propios hooks

Además de los de Tisty, puedes escribir los tuyos.
Un hook tuyo es un script que tu agente corre en un momento que eliges.

1. En la barra lateral, ve a **Agentes › Global › Hooks** y presiona **+**.
   Dale un nombre y el tipo de script (`.ps1`, `.sh`, `.py` o `.js`).
   Elige el momento: al empezar una sesión, al enviar un mensaje, antes o después de una herramienta, o al terminar un turno.
   Después elige las herramientas y los agentes.
   Nace como **Solo este equipo**.
2. Escribe el script en su página, como cualquier documento.
3. Presiona **Registrar**. Te muestra el script entero y los archivos que va a tocar.
   **Sí, registrar** lo pone en cada agente elegido.
   - Es un sí por hook y por equipo. Si cambias su texto, vuelve a preguntarlo, en cada equipo.
   - Cada distro de WSL tiene su propia fila bajo el hook, con su propio sí. Ahí el script corre dentro de la distro, con su Linux.
4. Presiona **Verificar**. Dice, agente por agente, si el hook está en su archivo y si corre este Tisty.
   **Probarlo una vez** corre el script de verdad, con una muestra de lo que mandaría el agente. Te dice cómo terminó.

En su página, **Valoración** califica de 1 a 5 cómo corre, y muestra sus llamadas, las que detuvo y el tiempo que les sumó a tus agentes en los últimos 30 días.
**Medir el uso de hooks y skills**, en **Configuración › Agentes › Carpeta Agentes**, lo apaga.

El script recibe lo que manda el agente, más `TISTY_HOOK_EVENT` y `TISTY_HOOK_AGENT`.
Lo que pasa depende de cómo termina:

- con 0, deja pasar;
- con 2 antes de una herramienta, la detiene, y el agente lee lo que el script escribió en stderr;
- con 2 al terminar un turno, le devuelve el turno una vez con ese mismo texto, nunca dos veces seguidas.

Con la puerta cerrada, no corre.
Solo tú creas o cambias un hook, en Tisty. Ningún agente puede.
OpenCode corre solo los hooks de Tisty, así que los tuyos no se ofrecen ahí.

## Lo que lee: Brainsty

Tu agente no lee todo lo que guardas: lo recorre.

**Buscar**
Con `workspace_search` busca tareas y documentos por sus palabras.
Busca en el Archivo junto a lo demás, y pone primero lo que tiene esas palabras en su título.
Cuando las palabras están en una nota o en un paso de una tarea en capas, la respuesta dice cuál, para que abra solo eso.
También mira un proyecto entero agrupado en bloqueado, en curso, esperándote y sin empezar.
Una parte cuyo estado empieza con «Bloqueada:» cuenta como bloqueada.

**Leer**
Con `workspace_read` primero pide la ficha de un documento (`view: "card"`: sus secciones con sus líneas, quién lo cita y sus decisiones vigentes primero).
Después lee solo la sección que necesita, o solo lo que resaltaste o pusiste en negrita (`view: "marks"`).
La página de una tarea se lee igual, cada resaltado con su entrada.
Si vuelve a leer algo que no cambió, Tisty le dice solo eso, sin mandarle el texto otra vez.
Una tarea en capas llega como su índice, con lo que sigue arriba. El agente lee primero el índice, después un paso por su `ref`, con el historial de ese paso, y la tarea entera solo cuando necesita casi todo.
Lo calcula Tisty, nunca el agente: primero lo importante, después el paso en curso y después el primero sin empezar.
Lo importante es un paso que tú o el agente marcaron, o uno con un pull request fallido o un issue abierto, hasta que se arregla, se resuelve o se descarta.
También puede seguir una parte del agente, en su propio nivel, después de los pasos propios de ese nivel; una tuya, nunca.
Una tarea con partes las lista, cada una con su etapa, sus pasos hechos, la primera línea de su estado, lo que sigue en ella, sus alertas y sus pull requests. Cuenta cuántas están cerradas y nombra las que tienen todos sus pasos marcados, listas para decirlas hechas.
Las notas marcadas como importantes llegan aparte, por su primera línea, y una tarea madre lista también las de sus partes. También lo que se corrigió en la tarea: un paso reescrito o reabierto, una nota reemplazada, un pull request fallido.
Una rutina llega como su vuelta abierta, con una línea de sus vueltas; un estado que esta vuelta aún no escribió dice que es de una vuelta anterior.
Una tarea terminada llega como terminó: lo que entregó, sus pasos y lo que quedó abierto.

**Lo que se parece**
En la ficha le llega aparte, en `guessed`, lo que Tisty cree que se parece y nadie enlazó, con las palabras que lo dicen.
Lee los dos antes de unir nada.
Es la misma red que tú ves dibujada en **Brainsty: todo unido**, una página de esta guía.

**Al retomar una tarea**
Lo primero que le llega es su **Estado**, el que ves en su página, y solo las notas escritas después.
Si los pasos cambiaron o llegaron notas después del estado, Tisty le avisa que quedó viejo. El estado de una tarea madre envejece igual cuando se mueven sus partes.
Cada llamada, con un extracto de lo que Tisty responde, está en [cómo trabaja un agente](https://www.tisty.app/es/ayuda/como-trabaja-un-agente/).

## Lo que puede hacer

- Crear tareas con sus pasos, sus partes y su fecha, ponerles un recordatorio y anotar en su bitácora.
  Cada tarea es del agente o tuya, nunca de los dos.
  Lo que solo tú puedes hacer, como probarlo a mano, publicar o hacer merge, te lo pasa a una tarea tuya. Hay una por tarea, y nunca deja abierta la suya.
- Marcar los pasos que terminó.
  En la misma llamada, deja el **Estado** de la tarea en su página: lo hecho, lo que falta, lo decidido y lo descartado.
  Tú también lo lees, y la sesión siguiente parte de ahí.
  Solo la sesión que lleva la tarea marca y escribe su estado. Otra sesión que trabaja un paso para ella deja notas y registros en ese paso.
  Una sesión puede tomar la tarea, y Tisty le dice qué sesión la llevaba.
  Si la sesión que la lleva pasa una hora sin escribir el **Estado**, deja de llevarla, y otra sesión puede tomar la tarea.
- Descartar un paso que no se hará, con su porqué.
  Sigue a la vista, apartado con su motivo, y puede volver a traerlo.
  Un paso con notas, registros o página propia nunca se quita: se descarta.
- Marcar un paso o un registro como importante, para que vaya primero en lo que sigue, y quitarle la marca.
  También marca una nota que la próxima sesión debe ver: una decisión o un bloqueo. Tú ves **Importante** en la nota, y **quitar la marca** la quita.
- Anotar los pull requests, issues y pendientes de una tarea, cada uno en su paso.
  Un pull request entra cuando se abre, con su enlace, su rama y su último commit. Después, según lo vea el agente: fallido, arreglado, mergeado o descartado con su porqué.
  Una rama que aún no tiene pull request entra igual, con su repo, su rama y su commit. Hasta que se abre el pull request, dice **rama, sin PR**. Después toma su enlace y sigue siendo un solo registro.
  Uno abierto dice cómo está en el git de este equipo, según su último fetch: subido, mergeado en main o con commits sin subir.
  El registro guarda el enlace y el repo como se leen en la web, nunca una carpeta de tu computador.
  Tisty lee git solo donde conoce la carpeta del repo, que anota aparte en este equipo y no sincroniza.
  La aprende cuando el servidor del agente corre dentro de un clon del repo, cuando el hook ve un push, un pull request abierto o un registro escrito desde uno o cuando tú la eliges en la ventana. Si no la conoce, dice que no leyó git.
- Trabajar cualquier tarea como un documento, también las tuyas: su descripción, su página, su título, su lista y sus pasos abiertos.
- Cambiar el día, la fecha límite, los recordatorios, la prioridad y las etiquetas de cualquier tarea abierta, también tuya, cuando se lo pides.
  Te dice cómo estaba y cómo quedó, y el cambio queda en su historia.
- Ordenar los pasos abiertos de una tarea: agregar uno antes o después de otro, o moverlo.
- Poner una rutina al anotar una tarea, cuando se lo pides. Terminarla sigue siendo tuyo.
- Anotar en tus listas y crear una nueva cuando se lo pides. Que espere a que se lo pidas es una regla que se le da, no un candado. Un nombre demasiado parecido a una de tus listas se rechaza.
  Sin una lista que calce, lo que anota entra en la bandeja. Una parte va en la lista de su madre.
- Pasarte una tarea suya, con su motivo.
  Es tuya desde ese momento. Una franja «Te la pasó…» dice por qué, con **Entendido** y **Devolver**.
- Pedirte hacerse cargo de una tarea tuya, con su motivo.
  Sigue siendo tuya hasta que tocas **Que lo haga** o **Sigue siendo mía**. Con la segunda, no vuelve a pedirla.
- Escribir documentos, agregar a uno, corregir un pasaje o una tabla, y ordenarlos en carpetas y páginas.
- Nombrar una tarea o un documento por su título exacto entre comillas.
  Tisty lo convierte en un enlace, como cuando lo haces tú, y lo dudoso se lo devuelve para que decida.
  Un enlace de Tisty que pega también se vuelve un enlace, con su título cuando llegó suelto.
- Anotar ideas en Ideas cuando se lo pides, y ordenarlas contigo.
  Una idea que convierte en tarea o anexa a un documento sale de la hoja, como cuando lo haces tú.
- Marcar un documento o una idea que ya cumplió su vida, con el porqué.
  Tú lo borras, lo archivas o le quitas la marca.
- Decir que una tarea o un paso está listo.
  No mientras un paso no esté marcado ni descartado, una parte suya siga abierta, un pendiente siga abierto o un pull request haya fallado.
  Lo que aún no está publicado, como una rama sin pull request o commits sin subir, lo dice primero.
  Donde Tisty conoce la carpeta del repo y ahí git muestra el trabajo sin subir o sin commit, frena el primer intento. El agente lo sube, o dice por qué, y ese porqué queda junto a su prueba.
  La tarea queda en **Por confirmar** hasta que tú la terminas o la devuelves con **Sigue pendiente**.
  Los pasos te esperan con **Marcarlos** o **Todavía no**. Mientras tanto, la lista los cuenta aparte, con un ◆: **1/3 ◆1**.
  En cada lista sus tareas van en **Lo hace el agente**, aparte de **Te toca**, con las primeras líneas de su prueba y la rama o el pull request.
  Con dos o más ya hechas, **Confirmar las N hechas** las confirma a la vez.
  **◆ Por confirmar**, bajo los contadores del día, reúne todo lo que los agentes dieron por hecho o por descartado. Lo confirmas de a una o con **Confirmar las N**.
  Confirmar una tarea madre da por hechas sus partes que el agente ya dijo listas.
  Mientras no la confirmes, un agente retira solo una marca que dio desde la misma app en este equipo. Las demás quedan hasta que se retiran desde ahí o respondes tú.
  Una tarea que anotó por error la propone como descartada, y tú la confirmas.
- Pedir reabrir una tarea cerrada como hecha, diciendo por qué.
  Sigue cerrada, en **Por confirmar** con su motivo, hasta que tocas **Reabrir** o **Dejarla cerrada**.
- Buscar y leer lo que hay, incluido el Archivo.
- Leer tu Diario y agregar al final de hoy, o de un día pasado que nombres, con su firma.
  Solo si abres el Diario a los agentes desde el propio Diario, y se lo pides.

Todo lo que escribe va firmado con el nombre del programa por el que habló: «por Claude Code», «por Codex».
Tú eliges cómo se ve en **Configuración › Agentes › Cómo se ve su firma**.
Para la lista de tareas y para dentro de una tarea, elige si se ve su nombre, «por un agente» o solo un pequeño ◆. Ves una vista previa de cada uno.

## Lo que no puede

- Cerrar, reabrir, descartar ni borrar una tarea, ni borrar un documento o una idea.
- Escribir en una tarea ya cerrada, hecha o descartada, salvo dos cosas.
  Puede pedir reabrirla, como arriba, y su motivo va a la bitácora.
  Un pull request que quedó abierto todavía se puede anotar como mergeado, fallido, arreglado o descartado, porque un merge automático suele llegar después del cierre. La tarea sigue cerrada.
  Ahí no puede agregar un registro, otra nota ni un paso, volver un registro a abierto, ni tocar una tarea que ocultaste.
- Marcar un paso tuyo o terminar una tarea tuya.
  Solo dice que están listos, y tú tomas su palabra o no.
- Cambiar tus fechas, tu prioridad o tus etiquetas sin que se lo pidas, ni quedarse con una tarea tuya sin tu sí.
- Escribir por su cuenta en la carpeta Agentes.
  Un cambio a tus reglas o skills queda como propuesta. Solo llega a tus agentes si lo apruebas en la ficha.
  Lo cuenta **Agentes: las reglas de tus agentes**, una página de esta guía.
- Vaciar el historial de un documento ni leer las versiones anteriores de tu diario.
  Sí puede listar las versiones de un documento, leer una y volver a ella, como tú desde **Ver el historial**.
  Lo cuenta [la portada de esta guía](tisty:guide), en **Volver a lo que decía antes**.
- Leer una tarea que ocultaste.
  Una que descartaste la ve solo como tu decisión de no hacerla, con su título, el día y el motivo que quedó anotado. No la vuelve a proponer salvo que se lo pidas.
  Una que descartó un agente en una versión anterior la ve como descartada por un agente, no por ti.
  Donde enlazaste cualquiera de las dos, lee solo «a task out of sight».
- Terminar o cambiar una rutina.
- Reescribir una nota tuya o de otro agente. Agrega la suya al lado.
- Escribir encima de lo que cambiaste mientras él pensaba. Se le pide que vuelva a leer.
- Ver tu Diario mientras dice **Solo tú**, ni cambiar lo que escribiste en él cuando lo abres.

Para cerrar y borrar no hay herramienta. No es que esté escondida: es que no existe.
Lo demás se rechaza o queda como su palabra, y al agente se le dice por qué.
Todo, regla por regla, está en [qué puede hacer un agente](https://www.tisty.app/es/ayuda/que-puede-hacer-un-agente/).

## Cómo pedírselo

Háblale como a una persona: «anota esto como tarea para el viernes», «guarda esta decisión en el documento del proyecto», «¿cómo lo resolvimos la otra vez?».

Además, Tisty le entrega nueve pedidos listos.
Tu agente los muestra como comandos. En Claude Code están en el menú de `/`.

| Pedido | Qué hace |
| --- | --- |
| `pick_up` | Retoma donde quedó: lo que cambió y la tarea en la que estaba |
| `leave_off` | Deja la tarea lista para retomarla: pasos marcados y su estado |
| `plan_task` | Planifica un trabajo como una tarea con pasos |
| `solved_before` | Busca en el Archivo cómo se resolvió algo antes |
| `keep_decision` | Guarda una decisión en el documento de su tema |
| `brainstorm` | Hace una lluvia de ideas contigo y anota las que te quedas |
| `sort_ideas` | Ordena las ideas que esperan, sin cambiar nada hasta que lo digas |
| `tidy` | Revisa lo que guarda Tisty, una carpeta, una lista o un tema a la vez, y propone arreglos: resúmenes viejos, enlaces que no llevan a ninguna parte, documentos repetidos y estados que quedaron atrás. Hace solo lo que apruebas y nunca borra |
| `consolidate` | Corre la skill `tisty-consolidate` sobre un documento que nombras: primero el diagnóstico, después tu palabra y después una sola escritura. No borra nada |

Cada uno acepta una palabra detrás.
Por ejemplo, `/mcp__tisty__tidy Cocina` revisa solo la carpeta Cocina:

- tu agente te muestra lo que encontró, numerado y con el arreglo que haría;
- contestas «1 y 2», y hace solo esos dos;
- lo viejo nunca se borra: queda marcado, y lo borras tú.

Una pasada entera, llamada por llamada, está en [agentes y MCP](https://www.tisty.app/es/ayuda/agentes-y-mcp/).

Con las skills y los hooks de Tisty encendidos, casi no necesitas los comandos:

- al empezar una sesión, tu agente ya recibe sus tareas abiertas y se pone al día, que es lo que hace `pick_up`;
- «Deja esto listo para el próximo agente» hace lo de `leave_off`.

Para ordenar lo que guardas, sí escribe el pedido `tidy`.

Y con `@` le pasas un documento por su título.

## Lo que conviene evitar

- Pedirle que borre.
  Marca lo que ya cumplió su vida, y borrarlo es tuyo, de un clic.
- Esperar que cierre una tarea.
  Cuando dice que terminó, la tarea te espera en **Por confirmar**.
- Conectar el mismo agente de dos formas, con el plugin y desde Configuración.
  Vería cada herramienta dos veces.
- Olvidar reiniciar el agente después de conectarlo.
  Lee su configuración al abrirse. Los hooks, en cambio, corren desde su próxima sesión.

Lo que hace cada herramienta está en [herramientas MCP](https://www.tisty.app/es/ayuda/herramientas-mcp/).

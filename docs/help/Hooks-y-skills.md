# Hooks y skills

Conectar un agente le da las herramientas de Tisty, pero no la costumbre de usarlas.
Al empezar, no sabe dónde quedó. Al terminar, se le olvida anotar.
Para eso hay dos piezas más:

- Los **hooks** mantienen su avance al día. Al empezar una sesión, el agente recibe lo que dejó abierto. Al terminar un turno, se le recuerda anotar lo que hizo.
- Las **skills de Tisty** le enseñan a trabajar con Tisty: retomar, ordenar y dejar el trabajo listo para el próximo.

Ninguna de las dos es obligatoria.
Sin ellas, tu agente usa las mismas herramientas cuando se lo pides, y Tisty igual le pregunta si dejó su tarea al día.
Si prefieres trabajar sin agente, nada de esta página te hace falta.

Cómo conectar un agente está en [[Agentes y MCP|Agentes-y-MCP]]. Una sesión completa, llamada por llamada, en [[Cómo trabaja un agente|Cómo-trabaja-un-agente]].

## En corto

| | Hooks | Skills de Tisty |
| :-- | :-- | :-- |
| **Qué son** | Comandos que tu agente corre solo en algunos momentos de una sesión | Ocho carpetas con un `SKILL.md` que tu agente lee cuando lo que le pides calza con una |
| **Qué hacen** | Al empezar, le traen sus tareas abiertas. Si trabajó sin anotar en Tisty, le devuelven el turno una vez. Antes de guardar notas en un archivo propio, le preguntan una vez | Le enseñan a guardar ideas, definir un proyecto, convertirlo en tareas, registrar bugs, escribir informes, contarte lo que hiciste hoy, ordenar un documento y dejar el trabajo listo para la próxima sesión |
| **Qué agentes** | Claude Code, Codex, Cursor, Antigravity CLI, Gemini CLI, GitHub Copilot, Qwen Code, Factory Droid, Devin Desktop y OpenCode | Claude Code, Cursor, Codex, GitHub Copilot, Gemini CLI, DeepSeek Harness, OpenCode, Kilo Code, Factory Droid, Amp, Qwen Code, Roo Code, Windsurf, Devin Desktop, Kiro, Cline y Antigravity |
| **Cómo llegan** | Al conectar el agente, con un solo sí para la conexión, los hooks y las skills | Con ese mismo sí. Valen para todos los agentes del equipo |
| **Dónde los ves** | En **Configuración › Agentes › Conectados**, en la fila del agente | Ahí mismo, y en su propia ficha |
| **Cómo se detienen** | **Recordarle al empezar y al terminar cada turno**, en **Puerta**, los pausa en todos los agentes. El interruptor de **Hooks**, en la fila de un agente, los saca solo de ese | **Apagar en este equipo**, en su ficha. Siguen guardadas en Tisty |
| **Con el plugin de Tisty** | El plugin de Claude Code y la extensión de Gemini CLI traen los suyos, y Tisty no escribe otros | Tisty las escribe igual: desde la 1.7.0, el plugin no trae ninguna |

Las dos valen solo en el equipo donde las enciendes. En otro equipo, lo decides allá.

## Al abrir Tisty por primera vez

La bienvenida termina con una pregunta: **¿Usas agentes de IA?**
Antes de que respondas, te muestra:

- los agentes que encontró en este equipo;
- qué hace cada parte, en una línea;
- cada archivo que escribiría si dices que sí.

Puedes responder:

- **Sí, actívalos**: deja que los agentes usen Tisty. Conecta cada agente encontrado, con sus hooks y las skills de Tisty.
  - Después, **Listo** dice qué pasó con cada uno: «conectado con Tisty», «conectado; sus hooks ya los trae el plugin de Tisty» o, en Codex, «conectado; apruébalos en Codex con /hooks».
- **No, gracias**: no escribe nada.

Si no encontró ningún agente, la pregunta sale igual.
Con un sí, Tisty queda listo. Cuando instales un agente, lo conectas con un clic.

En los dos casos, lo cambias después en **Configuración › Agentes**.

## La fila de cada agente

Abre **Configuración › Agentes › Conectados**.
Arriba de la lista se explica una sola vez qué hace cada parte: la **Escucha**, los **hooks** y las **skills**.

Cada agente conectado tiene una fila de una línea, con las partes que tiene encendidas:

> **Claude Code** · Escucha · Hooks · Skills

**Los colores**
La fila solo lleva color cuando te pide algo:

- **Ámbar**: un punto junto al nombre y, debajo, qué hacer. Por ejemplo:
  - «Apruébalo en Codex con /hooks.»;
  - unos hooks que apuntan a otro Tisty, con **Corregir**;
  - unos a los que les falta el más nuevo, con **Actualizar**.
- **Rojo**: dos servidores de Tisty, o hooks que corren dos veces.

Lo demás no lleva color, como un agente recién conectado que aún no tiene sesiones.

**Al abrir la fila**
Al presionar la fila se abren sus tres partes, cada una con su archivo:

| Parte | Qué muestra | Cómo se apaga |
| :-- | :-- | :-- |
| **Escucha** | Tisty como servidor MCP, el archivo donde está escrito y lo que el agente escribió en Tisty | Su interruptor desconecta el agente, después de mostrarte los archivos. También quita sus hooks; las skills quedan en su carpeta |
| **Hooks** | Quién los escribió, dónde y cuándo corrieron por última vez | Su interruptor los quita solo de ese agente. Al encenderlo, te dice qué archivo va a escribir y los pone cuando aceptas |
| **Skills** | La carpeta donde están, qué otros agentes la leen y si están encendidas | **Cambiar** abre su ficha. Se encienden o se apagan para todos los agentes del equipo, porque una carpeta como `~/.agents/skills` la leen muchos agentes a la vez |

Por ejemplo: quieres todo en Claude Code y solo las skills en Codex. Abre Codex y apaga **Hooks**.

**Cuándo corrieron los hooks**
Bajo **Hooks**, una línea lo dice:

| La línea dice | Qué pasa |
| :-- | :-- |
| **Último uso** y una hora | La última sesión que empezó en este equipo corrió los hooks de Tisty |
| **Aún sin sesiones** | Los hooks están, pero ninguna sesión los ha corrido todavía. En Codex, corren cuando los apruebas con `/hooks`, y hasta entonces la fila te lo pide |
| **En pausa para todos los agentes en Puerta** | **Recordarle al empezar y al terminar cada turno** está apagado |

Además:

- Un agente dentro de WSL no muestra el último uso. Sus hooks lo anotan dentro de la distro.
- Cuando los hooks los trae el plugin o la extensión de Tisty, **Hooks** no tiene interruptor y lo dice: «Los trae la extensión de Tisty, así que Tisty no escribe los suyos.».
- Unos hooks que apagas, o que rechazaste en [Hooks y skills para tus agentes](#al-conectar-un-agente), no se vuelven a ofrecer. Los enciendes con su interruptor.

## Los hooks

### Qué hacen

**Al empezar una sesión**
El agente recibe un resumen de unos 2.000 caracteres. Le llega aunque no llame a Tisty. Trae:

- la tarea que se escribió por última vez desde esa sesión o esa carpeta;
- sus tres últimas tareas abiertas en este equipo, la más nueva primero;
- las tareas abiertas en el mismo proyecto desde otra carpeta, como otro worktree;
- de cada una, cuántos pasos lleva marcados y cuál sigue;
- lo que se movió desde entonces y lo que apremia;
- un aviso si el estado de la tarea de esa carpeta es más viejo que sus últimas ediciones. Así otro agente, u otra cuenta, puede seguir aunque el turno se haya cortado.

Al empezar no recibe cómo está git ni lo que dejó otro equipo: el **Relevo entre tus equipos**, que hacía eso, está apagado en esta versión.

**Al terminar un turno que editó archivos y no escribió nada en Tisty**

1. Tisty le devuelve el turno una vez.
2. Si era trabajo de una tarea, le pide que marque ahí los pasos terminados o deje el estado, en una sola llamada.
3. Si el agente lo deja pasar, el hook calla hasta que vuelva a llamar a Tisty.

**Cuando un turno dejó todos los pasos de su tarea marcados o descartados, al menos uno marcado**
Si no la dio por hecha, Tisty le devuelve el turno una vez, para que la informe como hecha, con la prueba.
Nunca lo hace con una tarea tuya.

**Después de un `git push`, un `gh pr create` o un `gh pr merge`**
Si el agente escribió en una tarea en esa sesión, o el pull request ya está anotado en una, dice cuál pasó y le pide anotar el pull request en su tarea, o la rama mientras no tenga pull request.

- En Claude Code, Devin Desktop y OpenCode pregunta en el acto.
- En los demás agentes, al terminar el turno, en un solo mensaje para todos.

**Después de que dice que una tarea está hecha**
En Claude Code, Devin Desktop y OpenCode: si la sesión trabaja en una rama que no es main, con commits que main no tiene según el último `git fetch`, y ni la tarea, ni su madre ni sus partes anotan una rama o un pull request, Tisty se lo dice al agente y le pide anotarla. No dice nada cuando la llamada que la da por hecha ya nombra la rama o el pull request.

**Antes de guardar notas en un archivo propio**
Le pregunta una vez si eso va en Tisty. Pasa en dos casos:

- cuando va a crear un archivo de texto fuera de un repo;
- cuando va a proponer por su cuenta una tarjeta de tarea en la aplicación de Claude, sin haber escrito antes en Tisty en esa sesión.

Lo cuenta la sección que sigue.

**Lo que el hook no ve**
El hook del final no ve el trabajo que no edita archivos, como planificar o investigar.
Ahí queda la pregunta que Tisty hace en sus propias respuestas, que le llega a cualquier agente.

Qué miran y qué guardan, en [[Privacidad]].

### Antes de guardar notas en un archivo propio

A veces un agente que tiene Tisty a mano deja el encargo para otro en un `.md`, donde nadie lo va a buscar.
Este hook le pregunta **antes**, una sola vez. Si insiste, lo deja pasar.

Según lo que va a dejar, Tisty le dice dónde va:

| Qué va a dejar | Dónde le dice Tisty que va |
| :-- | :-- |
| Algo que hacer: un encargo, un plan, lo que sigue otro día | Una tarea nueva, o una nota y el estado en la que ya existe |
| Algo para volver a leer: un análisis, un contrato, una decisión | Un documento: primero busca si ya hay uno y lo edita; si no, crea otro |
| Una tarjeta de tarea por su cuenta, en la aplicación de Claude | Una tarea en su lista, o una nota en la que ya existe |

**Qué mira.** Solo archivos de texto nuevos:

- los que terminan en `.md`, `.markdown`, `.txt`, `.rst`, `.adoc` u `.org`;
- los que se llaman `HANDOFF`, `NOTES`, `TODO`, `PLAN`, `PROMPT` o `BRIEF`, sin extensión.

Editar uno que ya existe no pregunta.
En un comando, mira solo dónde escribe lo que el propio comando dice, como `echo … > nota.md`, `cat > nota.md`, `tee` o `Set-Content`, también dentro de `powershell -Command "…"` y en una línea de Python como `python3.12 -Ic`, y qué archivo le pasa a `git` o `gh` como mensaje o cuerpo (`-F`, `--body-file`, `$(cat …)`).

**Qué no mira:**

- el código;
- los archivos dentro de una carpeta de proyecto, una con `.git`, `package.json`, `Cargo.toml` o similares;
- una bóveda de notas (`.obsidian`, `.logseq`), una carpeta temporal o de configuración, ni `node_modules`;
- el cuerpo o el título de un pull request, por su nombre (`pr-*`, `*-body.md`, `*.pr.md` o `*-title.txt`), o porque el mismo comando que lo escribe se lo pasa a `git` o `gh`;
- un `README`, una `LICENSE`, un `AGENTS.md` o un `requirements.txt`;
- los recordatorios, la lista de pasos del turno ni los subagentes.

Las notas que las sesiones se dejan entre ellas (`side-session-notes`) sí pregunta, aunque estén en una carpeta de configuración: otra sesión las lee después, y eso va en Tisty.
Esos cuatro nombres salen de los cuerpos de pull request de un solo equipo. Con otra costumbre, cuesta una pregunta por carpeta.

**Cuántas veces.** Una vez por sesión y carpeta, y en tres carpetas por sesión como mucho.
Si después el agente le pasa a `git` o `gh` un archivo por el que preguntó, se le devuelve la pregunta de esa carpeta y el archivo sale de la lista del fin del turno.

**En qué agentes.** En todos los que tienen los hooks de Tisty, con estos detalles:

- GitHub Copilot no ve los archivos escritos con `apply_patch`.
- Solo Claude Code tiene tarjetas de tarea.
- En Cursor, la pregunta sale de los hooks propios de Cursor, no de los de Claude Code, que Cursor también corre.
- Claude Desktop no tiene hooks, y un agente en la nube no corre los de tu equipo.

**Ejemplo.**
Marisol le pide a Claude Code un resumen de lo que falta, «para que lo siga Codex».

1. El agente va a crear `encargo.md` en sus Documentos.
2. El hook lo detiene una vez. Le recuerda que una nota que alguien va a leer después va en Tisty.
3. Entonces el agente crea en la lista Trabajo la tarea «Cerrar la migración de pagos», a su cargo, con dos pasos: «Probar los reintentos» y «Avisar al proveedor».
4. Le da el título a Marisol.

Si Marisol hubiera pedido justo ese archivo, el agente lo intenta de nuevo y el archivo se crea.

### Dónde se escriben

| Agente | Archivo |
| :-- | :-- |
| **Claude Code** | `~/.claude/settings.json` |
| **Codex** | `~/.codex/hooks.json` |
| **Cursor** | `~/.cursor/hooks.json` |
| **Antigravity CLI** | `~/.gemini/config/hooks.json`, bajo el nombre `tisty` |
| **Gemini CLI** | `~/.gemini/settings.json` |
| **GitHub Copilot** (su línea de comandos y las sesiones de Copilot en VS Code) | un archivo propio, `~/.copilot/hooks/tisty.json` |
| **Qwen Code** | `~/.qwen/settings.json` |
| **Factory Droid** | `~/.factory/hooks.json` |
| **Devin Desktop** | su `config.json`: `%APPDATA%\devin\config.json` en Windows, `~/.config/devin/config.json` en macOS y Linux |
| **OpenCode** | un plugin propio, `~/.config/opencode/plugins/tisty.js` |

Tisty escribe solo sus propias entradas. Deja el resto del archivo como está.
Guarda los mismos dos respaldos que al conectar:

- `.before-tisty`, la de antes de su primera escritura, vacía si el archivo no existía;
- `.before-tisty-last`, la de justo antes.

Al quitar los hooks, el archivo vuelve a quedar como estaba. Las dos copias se borran cuando ya no queda nada de Tisty en él. Si Tisty creó la carpeta de los hooks, también la borra cuando no queda nada más en ella.

Un archivo que no puede leer, no lo toca.
El de OpenCode es solo de Tisty. Si ya hay uno con ese nombre que Tisty no escribió, lo deja como está.

No hace falta reiniciar el agente: toma los hooks en su próxima sesión.

### Más de una carpeta de Copilot

Copilot lee sus hooks desde `COPILOT_HOME`, que por defecto es `~/.copilot`. Si usas otra, como `~/.copilot-work` para tu cuenta de trabajo, Tisty también la cuida:

1. Tisty la reconoce sola si está en tu carpeta de usuario, su nombre empieza por `.copilot-` y ya tiene archivos de Copilot (`config.json`, `mcp-config.json` o `session-state`). También la de `COPILOT_HOME`, si abriste Tisty con esa variable.
2. En **Configuración › Agentes › Conectados** aparece con su propia fila, «GitHub Copilot CLI · ~/.copilot-work». Ahí la conectas y se escriben sus hooks en `~/.copilot-work/hooks/tisty.json`.
3. Cada carpeta tiene su propio sí.

**Si la carpeta o su `hooks/` llevan a otro lugar por un enlace**, Tisty no escribe en ella. Si el enlace lleva a los hooks de `~/.copilot`, la fila te dice que ya recibe los de Tisty.

Lo mismo pasa dentro de cada distro de WSL que esté en marcha.

### Se mantienen al día

Cada vez que Tisty se abre con la puerta abierta, revisa los hooks que escribió en tus agentes.
En Claude Code y Gemini CLI, solo después del sí de las skills o el de Agentes.

**Si siguen tal como los dejó** una versión anterior:

1. Los pone al día ahí mismo.
2. Una tarjeta en la barra lateral lo dice: «Tisty puso al día sus hooks en Claude Code». «Los que cambiaste a mano siguen igual.»
3. En Codex agrega «Apruébalo en Codex con /hooks.», porque Codex vuelve a preguntar después de cada cambio.

**Si los cambiaste a mano**, no los toca.

- La fila dice, en ámbar, «Le faltan los hooks más nuevos de Tisty, que le ayudan a mantener su avance al día. Actualízalos para tenerlos.».
- **Actualizar** los vuelve a escribir todos como los de Tisty. Un tiempo o un filtro que les cambiaste vuelve al de Tisty.

### Cuando apuntan a otro Tisty

Los hooks guardan la ruta del Tisty que los puso.
Si mueves Tisty o cambias de instalador, siguen llamando al de antes.
La fila lo dice:

| La fila dice | Qué pasa |
| :-- | :-- |
| **Usan un Tisty que ya no existe** | «Sus hooks apuntan a `C:\…\tisty.exe`, que ya no existe». **Corregir** los apunta aquí |
| **Usan otro Tisty** | Ese otro sigue en este equipo. **Corregir** los apunta aquí, si quieres |
| **Escritos a tu manera** | «Corre Tisty con hooks escritos a tu manera. Tisty los deja como están y no agrega otros al lado.» |
| **No se pudo leer** | Tisty no pudo leer su archivo, así que no lo toca |

1. **Corregir** te muestra el archivo.
2. Espera tu **Sí, corregir**.
3. Solo cambia el programa al que llaman. Los matchers, los tiempos y un envoltorio tuyo quedan como estaban.

### Pausarlos o quitarlos

- **Para pausarlos en todos los agentes**: **Recordarle al empezar y al terminar cada turno**, en **Configuración › Agentes › Puerta**. No toca ningún archivo. Mientras tanto, **Hooks**, al abrir la fila de cada agente, dice «En pausa para todos los agentes en Puerta».
- **Para cerrar la puerta**: **Quitarle la voz**, en la misma **Puerta**. Con la puerta cerrada, los hooks también callan.
- **Para quitarlos de un agente**: el interruptor de **Hooks**, al abrir su fila, saca solo sus hooks. El de **Escucha** saca la conexión y los hooks de Tisty.
- **Si quedaron sin conexión**: una fila que no está conectada pero conserva los hooks de Tisty dice «Tisty no está conectado, pero sus hooks siguen en …», con **Quitarlos**.

### Cuando los trae el plugin o la extensión

El plugin de Tisty para Claude Code y la extensión de Tisty para Gemini CLI traen sus propios hooks, en sus propios archivos.

- **Cuando Tisty sabe que los traen**, no escribe ninguno, para que no corran dos veces. **Hooks**, al abrir la fila, dice «Los trae el plugin de Tisty, así que Tisty no escribe los suyos.».
- **En Gemini CLI**, la extensión cuenta mientras se cumplan tres cosas:
  - está instalada;
  - está activa para tu carpeta de usuario en `extension-enablement.json`;
  - sus hooks no están apagados en los ajustes de Gemini.
- **Si ya tenías los de Tisty** antes de instalar el plugin o la extensión, la fila te avisa: «El plugin de Tisty también los trae, así que corren dos veces. Quita estos para dejar los del plugin.», con **Quitarlos**.

**El plugin de Claude Code también conecta Claude Code con Tisty**

- Mientras está encendido, Tisty no escribe su propia entrada en `~/.claude.json`. La fila lo muestra conectado, y **Escucha**, al abrirla, dice «La trae el plugin de Tisty, así que Tisty no escribe la suya.».
- Si de antes están las dos, la fila avisa que Claude Code tiene dos servidores de Tisty y nombra el archivo. **Quitar la entrada de Tisty** la saca, y el archivo vuelve a quedar como estaba antes de Tisty.
- Dentro de una distro de WSL, Tisty no da a Claude Code por conectado a través del plugin. **Conectar** avisa que el plugin ya lo conecta y no escribe nada.

**Los registros del plugin y de la extensión**
Son archivos de tu agente. Tisty los lee solo después de uno de estos sí tuyos:

- el de las [skills de Tisty](#las-skills-de-tisty);
- el de la carpeta [[Agentes|Carpeta-AGENTS]];
- tu primer clic para conectar, completar o corregir ese agente, cuya pregunta los nombra.

Desde entonces los lee cada vez que revisa ese agente.
Para retirar ese último sí, apaga su **Escucha** o presiona **Dejar de leer el plugin** al abrir su fila.

## Tus propios hooks

Además de los de Tisty, puedes escribir los tuyos. Un hook tuyo es un script que tu agente corre en el momento que elijas.
Por ejemplo, uno que detiene un `rm -rf` antes de que corra.

### Crear uno

1. En la barra lateral, abre **Agentes › Global › Hooks** y presiona **+**.
2. **Nuevo hook** te pide:
   - el nombre;
   - el tipo de script: `.ps1`, `.sh`, `.py` o `.js`;
   - **Cuándo**: al empezar una sesión, al enviar un mensaje, antes o después de una herramienta, o al terminar un turno;
   - las herramientas: terminal, escribir archivos, MCP o cualquiera;
   - cuántos segundos puede tardar como máximo;
   - los agentes.

   **Solo este equipo** viene marcado, y así el hook nace en la carpeta de tu equipo. Si lo desmarcas, nace en Global, que comparten todos tus equipos.
3. **Crear** abre su página. **Editar** abre solo el script.
4. La ficha dice cuándo corre. **Cambiar**, a su lado, abre el mismo formulario para el momento, las herramientas, los segundos y los agentes. El nombre y el tipo de script no cambian.

Si otra mano deja una línea `hook-` que falta, se repite o no se entiende, el hook no se registra.

### Traer uno que ya tienes

**Nuevo hook › Traer uno de tus agentes** muestra los hooks que ya escribiste en los archivos de tus agentes en este equipo, sin los de Tisty.

- **Nada corre ni cambia** al abrir la lista o al traer uno: Tisty solo lee esos archivos.
- **Cada uno llega con su propio clic**, como un hook solo de este equipo, en espera. Corre solo cuando lo registras, después de leer el script entero.
- **Se puede traer** cuando su comando es un archivo de script (`.ps1`, `.sh`, `.py` o `.js`), solo o tras su programa, dentro de tu carpeta personal, con un momento y unas herramientas que Tisty escribe. Una línea de shell, una variable en su ruta o argumentos se muestran con su motivo y quedan donde están.
- **Un script que parece tener una credencial no se copia**, igual que con las reglas.
- **Te avisa** cuando el script vive en un plugin, una extensión o un repositorio clonado; cuando parece responderle al agente con lo que imprime, para decidir o darle contexto, porque Tisty solo lee su código de salida; y cuando busca archivos junto a él, porque Tisty corre una copia guardada en otra carpeta.
- **La entrada propia del agente queda** hasta que decidas otra cosa. Cuando el hook está registrado aquí y **Verificar** lo ve, su página ofrece **Quitar la entrada de Codex**, con el nombre del agente: muestra exactamente lo que sale del archivo del agente, y el resto del archivo queda igual. Tisty no lo ofrece cuando el script le responde al agente con lo que imprime o busca archivos junto a él, cuando la entrada cambió, se repite o corre en otro momento, o cuando el archivo es un enlace; la página dice por qué, y la quitas tú.
- **Tisty guarda la entrada que quitó** en este equipo. Cuando sacas el hook de los agentes, Tisty pregunta primero si la vuelve a poner tal como estaba, así el script nunca queda sin que nada lo corra: **Sí, volver a ponerla** o **No, dejarlo sin este script**. Si el hook deja de llegar a ese agente, o lo eliminas, Tisty la vuelve a poner solo antes de que salga su propia copia.

### Registrar

Un hook tuyo corre solo después de que lo registras.

1. Abre la página del hook. En la fila «Este equipo» están **Registrar** y **Verificar**. Cuando ya corre bien, queda solo **Verificar**.
2. **Registrar** te muestra el script entero y los archivos que va a tocar: «Registrar guard.ps1 en este equipo».
3. Toca **Sí, registrar**. Entonces:
   - Tisty guarda el script en este equipo, en su carpeta de datos;
   - en cada agente elegido pone una sola línea que lo llama, como `tisty run-hook --name guard.ps1 --agent codex`.

**El punto de cada hook**
En la barra lateral, un punto al lado de cada hook te dice cómo está:

- **Verde**: está registrado donde corre.
- **Amarillo**: falta registrarlo aquí o en una distro de WSL de este equipo.
- **Aro amarillo**: corre, pero el medidor tiene un aviso: se acerca a su plazo o hubo llamadas sin revisar. Ver [Cómo ha corrido](#cómo-ha-corrido).
- **Rojo**: algo falló. Por ejemplo, cambió desde que lo registraste.
- **Gris**: no corre aquí. Por ejemplo, es de otro equipo o la puerta de los agentes está cerrada.

Lo que conviene saber:

- **Es un sí por hook y por equipo.** **Aplicar aquí** nunca registra un hook, y en otro equipo se te pregunta de nuevo.
- **Si su texto cambia**, cada equipo sigue corriendo la versión que registraste ahí hasta que registres la nueva ahí. Su página dice «Cambió desde que lo registraste: este equipo corre la versión que registraste hasta que registres esta». Para detenerlo, usa **Quitarlo de los agentes**.
- **Si lo eliminas o lo archivas**, Tisty lo saca de cada agente.
- **Codex** lo corre solo después de que lo apruebes ahí: «Apruébalo en Codex con /hooks».
- **Antes de registrarlo, o al cambiar cuándo corre,** Tisty te avisa de lo que sabe sin leer el script, sin impedirte seguir:
  - si corre antes o después de cualquier herramienta con menos de 5 segundos: con el equipo ocupado se le puede acabar el tiempo, y la llamada pasa sin revisar;
  - si no encuentra en este equipo con qué correr ese tipo de script. El agente puede ver otro PATH.

| Agente | Dónde | Lo que no tiene |
| :-- | :-- | :-- |
| **Claude Code** | `~/.claude/settings.json` | |
| **Codex** | `~/.codex/hooks.json` | |
| **Cursor** | `~/.cursor/hooks.json` | |
| **GitHub Copilot** | `~/.copilot/hooks/tisty.json` | Herramientas MCP |
| **Antigravity CLI** | `~/.gemini/config/hooks.json`, bajo `tisty-` y el nombre | Al enviar un mensaje |
| **Gemini CLI** | `~/.gemini/settings.json` | |
| **Qwen Code** | `~/.qwen/settings.json` | |
| **Factory Droid** | `~/.factory/hooks.json` | |
| **Devin Desktop** | su `config.json` | |

- OpenCode corre solo los hooks de Tisty. Los tuyos no se ofrecen ahí.
- Copilot en otra carpeta, como `~/.copilot-work`, aparece como un agente más, «GitHub Copilot CLI · ~/.copilot-work», y su sí va aparte del de `~/.copilot`.
- En Factory Droid, un hook tuyo queda sin registrar por las mismas razones que los de Tisty, que cuenta [Casos que conviene conocer](#casos-que-conviene-conocer). **Verificar** te dice qué mover.

### Lo que recibe y lo que devuelve

Por su entrada, el script recibe lo mismo que manda el agente.
Además, dos variables de entorno le dicen en qué momento corre y para qué agente: `TISTY_HOOK_EVENT` y `TISTY_HOOK_AGENT`.

Según cómo termina:

- **Con 0**: deja pasar la llamada.
- **Con 2, antes de una herramienta**: la detiene. El agente lee lo que el script escribió en stderr. Tisty se lo pasa a cada agente en la forma que entiende.
- **Con 2, al terminar un turno**: le devuelve el turno al agente una vez, con lo que el script escribió en stderr, para que siga. Por ejemplo: «Tu respuesta salió en inglés: escríbela en español».
  - Al terminar el turno siguiente, el hook corre igual, pero ya no devuelve el turno. Así nunca queda dando vueltas.
  - A veces Tisty no puede saber si el agente ya siguió por un hook, porque el agente no lo dice ni nombra su sesión. Entonces deja terminar el turno.
- **Se le acaba el tiempo**: Tisty lo detiene, deja pasar la llamada y avisa:
  - siempre, con una línea en stderr;
  - una vez por sesión y por hook, con un aviso corto donde el agente lo pueda leer: antes de una herramienta, en Claude Code; después de una herramienta, en Claude Code y Devin; al empezar una sesión, en todos.
- **Cualquier otra cosa**, como un error o un intérprete que falta: deja pasar la llamada.

**Cuando no corre como está escrito**
Tisty además lo anota en el registro de este equipo, una vez por sesión y motivo.

- Pasa cuando no está registrado, cambió, le falta el intérprete, no arrancó o se le acabó el tiempo.
- Anota el nombre del hook, el agente, la distro si la hay y el motivo. Nunca el script ni lo que escribió.
- También anota cuando no logra sacar de sus agentes un hook que eliminaste.

**En Windows**, cada tipo corre con:

- `.ps1`: Windows PowerShell;
- `.sh`: el bash de Git, nunca el de WSL;
- `.py`: `py -3`;
- `.js`: Node.

Con la puerta de los agentes cerrada, no corre ninguno.

### En una distro de WSL

Tus hooks también pueden correr dentro de una distro de WSL, con su Linux.

**Para registrarlo ahí**
En la página del hook, cada distro de este equipo tiene su propia fila, como «Ubuntu · WSL», con su **Registrar** y su **Verificar**.

- Es otro sí, aparte del de este equipo.
- La fila aparece mientras el hook se pueda registrar aquí.
- Con **Sí, registrar**, Tisty guarda el script para esa distro, en LF y sin BOM. Escribe en los agentes de la distro la misma línea, con la distro al final: `tisty.exe run-hook --name guard.sh --agent claude-code --wsl <id>`.

**Cómo corre ahí**

- **Dentro de la distro**, en la carpeta donde trabaja el agente. Así ve las rutas `/home/...` y el git de la distro.
- **Con los intérpretes de Linux**: `.sh` con `bash`, `.py` con `python3`, `.js` con `node` y `.ps1` con `pwsh`.
- **Mientras corre**, una copia queda en `~/.cache/tisty/hooks`, y se borra al terminar.
- **El intérprete se busca en el PATH básico de la distro**, sin tu perfil ni las variables del agente. Por eso un `node` instalado con nvm no aparece. Si falta, deja pasar la llamada y lo dice.
- **Necesita los programas de Windows encendidos en la distro** (`[interop] enabled`), igual que los hooks de Tisty, que llaman a `tisty.exe` por `/mnt/c`.
- **Abrir la página del hook no pone en marcha la distro.** **Registrar** y **Verificar** sí.
- **Si cambias su texto**, la distro sigue corriendo la versión que registraste ahí hasta que registres la nueva ahí.
- **Si lo eliminas o lo archivas**, Tisty lo saca de los agentes de la distro.

### Verificar

**Verificar** te dice qué hay hoy en el archivo de cada agente:

- «Registrado, corre este Tisty»
- «No está en su archivo»
- «Corre otro Tisty»
- «Escrito a tu manera: queda como está»
- «No tiene ese momento»

**Probarlo una vez**

1. Toca **Probarlo una vez**. Corre el script de verdad, con una muestra de lo que mandaría el agente.
2. Corre en este equipo o, desde la fila de una distro, dentro de ella.
3. Después te dice cómo terminó y lo que escribió, por ejemplo:
   - «Terminó con 2: detiene la llamada», antes de una herramienta;
   - «Terminó con 2: devuelve el turno una vez», al terminar un turno.

Si todavía no lo has registrado, primero te muestra el script y te pide **Correrlo**.

Un agente puede ver otro PATH que Tisty. Por eso, lo que corre en la prueba puede no correr en el agente.

**Cuando un agente propone un script**

Un agente puede proponer por el MCP un cambio al script de un hook y, si se lo pides, a cuándo corre, con qué herramientas, para qué agentes y su plazo.

- Su línea `agent:`, su título y cada otra línea fuera del script siguen siendo tuyos. Ningún agente puede archivarlo, restaurar una versión anterior, registrarlo ni desregistrarlo.
- Si la propuesta cambia cuándo corre, la ficha lo muestra destacado, antes y después, arriba de las líneas comparadas.
- La propuesta espera en la ficha del hook, como la de una regla. La ficha siempre te avisa que el agente que propone puede ser uno de los que el hook revisa.
- Compara la propuesta con el script registrado en este equipo. Si todavía no hay uno registrado, la compara con el texto aprobado.
- Si la propuesta suma [señales del script](#cómo-ha-corrido) que el anterior no tenía, la ficha las nombra: «Este script suma señales que el anterior no tenía. Es solo un aviso:». Si no suma nada, no dice nada, y eso tampoco es una garantía.
- **Aprobar el cambio** no corre nada. Cada equipo y cada distro siguen corriendo el script que registraron hasta que registres el nuevo ahí.
- **Aprobar y registrar aquí** la aprueba y abre Registrar en este equipo, con el script entero.
- Mientras su texto siga siendo ese, la ficha del hook y Registrar dicen que vino de una propuesta de un agente, en cada equipo.

Un agente también puede proponerte un hook nuevo: queda en **Propuestas nuevas**, en la carpeta Agentes, hasta que lo apruebes ([[Algo nuevo que te propone tu agente|Carpeta-AGENTS#algo-nuevo-que-te-propone-tu-agente]]). Aprobarlo tampoco lo registra.

### Cómo ha corrido

Tisty mide cómo corren tus hooks y le pone a cada uno una nota de 1 a 5. Para eso cuenta sus llamadas y lee el script que registraste en este equipo, nunca lo que el agente le manda. Nunca lo cambia, lo salta ni le sube el plazo: eso lo decides tú.

**En la página del hook**
La fila **Valoración** dice, plegada:

- la nota, con cinco puntos y «3 de 5», y la línea de su lado más flojo, como «Suele tardar 0,4 s; 1 de cada 10 llamadas pasa de 2,0 s»;
- tres cifras de los últimos 30 días: las llamadas que corrieron, las que detuvo (en un hook al terminar un turno, los turnos que devolvió) y el tiempo que sumó a tus agentes, con el día desde el que hay datos;
- un gráfico con una barra por día: ámbar el día con llamadas sin revisar, un punto encima el día en que actuó y una raya donde empieza la versión que corre. Sale con al menos 3 días con llamadas.

**Detalles** abre el resto:

- cada parte de la nota, con su propia nota y una línea. La que tiene 3 o menos dice además qué hacer, como «Sube su plazo con Cambiar, o acelera el script»;
- las señales de su script, más abajo;
- dónde se le va el tiempo: las 3 herramientas que más suman y una línea con las demás;
- sus 3 llamadas más lentas, con «la detuvo» en las que detuvo o, en un hook al terminar un turno, «devolvió el turno»;
- lo que pasó sin revisar, por motivo, solo si hubo: se le acabó el plazo, la cortó el agente antes, terminó con un código que no es 0 ni 2, su script cambió, falta el intérprete o no arrancó. Ahí también van las que no corrieron porque tú lo decidiste, con la puerta de los agentes cerrada o un agente sin tu sí; esas no son avisos;
- por lugar y por versión, solo cuando hay más de uno: en este equipo y en una distro de WSL, o con llamadas de dos versiones. Las versiones van de la más reciente a la más antigua, cada una con su nota, o «sin nota» cuando sus llamadas de los últimos 30 días no alcanzan para una.

**Cuándo tiene nota**
La nota mira solo las llamadas de la versión que registraste, y espera a que esa versión lleve **8 horas de uso** (horas de reloj con al menos una llamada) y 100 llamadas que corrieron. Un hook que corre al empezar una sesión, al enviar un mensaje o al terminar un turno necesita 20.

- Antes dice «Sin nota aún · 3 de 8 horas de uso».
- Con menos de 20 llamadas en 30 días dice «Apenas se usa: 12 llamadas en 30 días».
- **Cada versión empieza de cero.** Cuando registras otro texto, aunque solo hayas retocado sus palabras, la nota vuelve a esperar. Mientras, «antes: 2» muestra la de la versión anterior, calculada solo con sus llamadas, para ver si el cambio ayudó.

**Sus cuatro partes**

| Parte | Peso | Qué mira |
| :-- | :-- | :-- |
| **Fiabilidad** | 35 % | Cuántas de las llamadas que debían correr pasaron sin revisar: 5 sin ninguna, 4 hasta el 0,5 %, 3 hasta el 2 %, 2 hasta el 10 % y 1 con más. Si una de esas publicó en un remoto, como un `git push`, no pasa de 2. Las que no corrieron porque tú lo decidiste no cuentan |
| **Efecto** | 25 % | Solo antes de una herramienta y al terminar un turno. Qué parte de sus llamadas es de herramientas donde detuvo alguna vez: 5 desde el 90 %, 4 desde el 70 %, 3 desde el 40 % y 2 con menos. Al terminar un turno, 5 si alguna vez devolvió el turno. Si nunca actuó en 500 llamadas (100 turnos) y 7 días, 2. Nunca baja de 2. En los demás momentos Tisty solo ve que corre, y esta parte no tiene nota |
| **Rapidez** | 20 % | Su tiempo lento, el que pasa 1 de cada 10 llamadas. Alrededor de una herramienta: 5 bajo 0,3 s, 4 bajo 1 s, 3 bajo 2 s, 2 bajo 5 s y 1 con más. En los demás momentos, los cortes son 1, 2, 5 y 10 s. Si llega al 80 % de su plazo, no pasa de 2 |
| **Lo que declara** | 20 % | Parte de 5 y resta, sin bajar de 1. Resta 1 por cada una de estas cosas: declara cualquier herramienta y actuó al menos 5 veces, siempre en una sola familia (terminal, escritura o MCP); un agente de su lista abrió sesiones en los últimos 7 días y nunca lo llamó, como Codex sin tu aprobación en `/hooks`; un agente lo llamó sin tu sí o desde una entrada sin registrar en los últimos 7 días; terminó con 2 donde eso no cambia nada; 1 de cada 5 veces que actuó, o más, no le dio motivo al agente en stderr; su script busca archivos junto a él. Resta 2 si su script parece responderle al agente con lo que imprime, porque Tisty solo lee su código de salida |

La nota es la media de las partes que tienen nota, con esos pesos y redondeada, pero nunca más que la parte más floja más 1. Así un lado flojo no se esconde detrás de los demás. Un guardián que nunca detiene nada tiene Efecto 2, así que su nota no pasa de 3.

**Las señales de su script**
Tisty lee el script registrado en este equipo cada vez que la ventana mira cómo corren tus hooks, y no guarda lo que lee. Lo que encuentra no da puntos: se muestra, y lo grave baja la nota.

| Señal | Qué cambia |
| :-- | :-- |
| Parece llevar una credencial | La nota no pasa de 1, y la línea se ve aunque **Detalles** esté cerrado |
| Descarga algo y lo ejecuta | La nota no pasa de 2 |
| Habla con la red | Solo se muestra |
| Lee donde se guardan credenciales | Solo se muestra |
| Vino de un plugin, una extensión o un repositorio clonado | Solo se muestra |

- Son reglas por palabras y pueden equivocarse. Un guardián que nombra `curl` en una regla se lee como que habla con la red.
- **Sin señales no quiere decir seguro.** Por eso, cuando no encuentra nada, dice «Nada llama la atención en su script. No es una garantía.».
- Un hook registrado solo en una distro de WSL no muestra señales.
- La nota de «antes» se calcula sin señales: el script de esa versión ya no está.

**Cuándo te avisa**

- **Lento**: con al menos 5 llamadas medidas, su tiempo lento llega al 80 % de su plazo. Con el equipo ocupado se cortará, y la llamada pasará sin revisar.
- **Sin revisar**: alguna llamada pasó sin revisar en los últimos 7 días.
- **Una nota de 2 o menos.**

Los dos primeros avisos salen en el punto del hook, con un aro amarillo. Los tres salen arriba de **Configuración › Agentes**, en una lista de los hooks que conviene revisar, con **Abrir** para ir a su página. La nota baja no toca el punto. **Ahora no** calla un aviso hasta que haya una llamada sin revisar nueva o cambie el motivo; el de la nota, hasta que cambie la nota o la versión.

**Qué hacer**
Si un hook es lento, haz su script más rápido o súbele el plazo en **Cambiar**. Si la cortó el agente, a Tisty no le alcanzó el tiempo para responder: suele pasar con el equipo muy ocupado o una distro de WSL que recién arranca.

Con la medición apagada, en [Apagar la medición](#apagar-la-medición), la fila no muestra la nota, las cifras ni **Detalles**. Los avisos de lento y sin revisar siguen.

## El uso de tus skills

Una skill que guardas en la carpeta [[Agentes|Carpeta-AGENTS]] dice en su ficha cuánto la usan tus agentes y cuánto contexto les cuesta:

```text
Uso           8 veces en 30 días · última ayer · el agente eligió 6, tú 2
En contexto   unos 45 tokens siempre · unos 1 200 más al usarla
```

- **Uso**: las veces que un agente la activó en los últimos 30 días, la última y quién la eligió: el agente solo, o tú al escribirla. Un uso que anotan dos hooks, como los del plugin y los de Tisty, cuenta una vez.
- **En contexto**: lo que el agente carga en cada sesión, su descripción, y lo que carga al usarla, el resto del texto. Es una cuenta aproximada, de unos 4 caracteres por token.
- En el grupo **Skills**, una línea como «3 skills sin uso en 30 días» las junta. Cada skill sin uso cuesta su descripción en todas las sesiones.
- No tienen nota. Para saber si una skill se activa cuando debe y mejora el resultado, existen herramientas que la evalúan con un modelo, como `claude plugin eval`.
- La ficha avisa cuando algo puede impedir que tus agentes la usen bien: su `name` no es el de su carpeta, su descripción pasa de 1024 caracteres, su cuerpo de 500 líneas, o en 30 días solo la elegiste tú y nunca el agente. Esto último no se dice de una skill que solo tú puedes llamar (`disable-model-invocation: true`), ni de una usada en un agente donde Tisty no ve su uso.

**Qué cuenta en cada agente**
Lo cuentan los hooks de Tisty, con unas entradas que Tisty escribe solo para esto. En un agente sin los hooks de Tisty, su uso no se cuenta.

| Agente | La eligió el agente | La escribiste tú |
| :-- | :-- | :-- |
| **Claude Code** | Su herramienta `Skill` | `/nombre`, por `UserPromptExpansion` |
| **Gemini CLI** | Su herramienta `activate_skill` | `/nombre` también pasa por esa herramienta, así que cuenta como elegida por el agente |
| **GitHub Copilot CLI** | Su herramienta `skill` | `/nombre` en su pantalla, no con `-p` |
| **Qwen Code** | Su herramienta `skill` | `/nombre`, por `UserPromptExpansion` |
| **OpenCode** | Su herramienta `skill`, desde el plugin de Tisty | No se cuenta |
| **Codex** | Cuando lee el `SKILL.md` por la terminal | `$nombre`, en cualquier parte del mensaje |

- **Leer un `SKILL.md` por la terminal**, con `cat`, `type`, `Get-Content` y otros, cuenta como elegida por el agente en cualquier agente con los hooks de Tisty.
- **En Codex y Copilot CLI**, Tisty mira cada mensaje que envías solo para buscar ese nombre, y lo anota solo si es una skill instalada. Nunca guarda el mensaje.
- **Dónde Tisty no lo ve.** Tisty ve el uso solo en los seis agentes de la tabla. Cualquier otro agente que lea la skill, como Cursor o Antigravity, aparece en la ficha: «Tisty no ve su uso en Antigravity». Ahí puede contar igual una lectura de su `SKILL.md` por la terminal, pero una lectura con la herramienta de archivos del propio agente no deja nada. Esas skills no cuentan como «sin uso». Tisty no lee las conversaciones de tus agentes para averiguarlo.

### Apagar la medición

Viene encendida. **Medir el uso de hooks y skills**, en **Configuración › Agentes › Carpeta Agentes**, la apaga en este equipo. Aparece cuando ya diste tu sí a Agentes; sin él, se apaga con `skill_use = false` en el `config.toml` de Tisty.

Apagada:

- Tisty quita de tus agentes las entradas que solo cuentan skills y deja de anotar su uso.
- La página de cada hook deja la nota, las cifras y **Detalles**. Los avisos de lento y sin revisar siguen, porque las líneas por llamada de cada hook se siguen guardando.
- Las fichas de tus skills dejan **Uso** y **En contexto**.
- El plugin de Tisty para Claude Code trae sus entradas fijas: siguen llamando a Tisty, que sale sin anotar nada.
- Lo ya anotado se queda en la caché de este equipo hasta que pasen sus 30 días, y entonces se borra.

Si el `config.toml` de Tisty no se puede leer, no se anota ningún uso.

## Las skills de Tisty

Una skill es una carpeta con un `SKILL.md`.
Tu agente siempre lee su descripción. El resto, solo cuando lo que le pides calza con ella.
Tisty trae ocho, dentro de la app:

| Skill | Qué le enseña a tu agente | Pídele a tu agente |
| :-- | :-- | :-- |
| `tisty-idea` | Guardar una idea cuando se lo pides, como un nombre corto en Ideas que te la trae de vuelta. El detalle queda para cuando la definas | «Guarda esta idea» |
| `tisty-define` | Entrevistarte sobre algo que quieres definir: una pregunta a la vez, cada una con su recomendación, y primero lo importante. Al cerrar, deja un documento de definición fácil de leer y el plan que sale de lo que decidiste | «Entrevístame sobre esto» |
| `tisty-task` | Convertir un proyecto definido en una tarea con sus partes y sumar su diseño a la definición, su único documento, cada uno enlazado al otro. Si la definición ya tiene plan, sigue desde ese plan | «Construyámoslo» |
| `tisty-bug` | Registrar un bug, cuando se lo pides, como una tarea bien armada: qué falla y cómo verlo. Si bloquea otra tarea, el estado de esa tarea lo dice. Nunca lo arregla | «Registra este bug» |
| `tisty-report` | Dejar lo auditado o investigado en un documento que cualquiera puede leer, con cada hallazgo y su evidencia | «Escribe el informe de la auditoría» |
| `tisty-daily` | Contarte lo que hiciste hoy, o el día que nombres, en pocas líneas por lista o como pidas, desde Tisty, y desde las sesiones de ese día de tu agente cuando se las pides. Solo lee, salvo que le pidas el diario | «¿Qué hice hoy?» |
| `tisty-handoff` | Dejar el trabajo listo para la próxima sesión, en una tarea y nunca en un archivo suelto | «Deja esto listo para el próximo agente» |
| `tisty-consolidate` | Ordenar un documento: primero un diagnóstico, y nada se borra. Solo corre cuando la nombras | «/tisty-consolidate Presupuesto 2027» |

**Cómo trabajan.**

- Antes de escribir, leen la conversación entera.
- Guardan lo que importa con tus palabras: qué se decidió y por qué, qué se descartó, qué sigue abierto, y el error o la evidencia tal como apareció.
- Lo que nadie dijo, lo preguntan en vez de inventarlo.
- Lo que dejaron en Tisty te lo nombran con un enlace que lo abre.
- Un agente que no lee skills recibe el mismo texto de Tisty cuando lo pide.

**Cómo pedirlas.**
Las frases de la tabla no tienen que ser exactas. Le hablas a tu agente con tus palabras.
Algunas tienen sus límites:

- `tisty-consolidate` la llamas por su nombre. En Claude Code solo corre así, como `/tisty-consolidate`.
- `tisty-idea` actúa solo cuando pides guardar una idea, nunca por su cuenta.
- `tisty-bug` actúa solo cuando pides registrar un bug. Si tu agente se topa con uno, te lo propone en una línea y espera.
- `tisty-report` deja el informe de algo ya investigado, nunca un informe de estado.
- `tisty-define` te pregunta antes de crear una carpeta para la definición.
- Cuando se lo pides, `tisty-daily` lee de las sesiones de hoy solo tus mensajes y las respuestas finales del agente, filtrados y con un tope.

**De la idea a la tarea.**
La cadena es idea → definición → tarea.

- Cada proyecto lleva una etiqueta, la misma en la idea, la definición, su plan, el documento y las tareas.
- Cuando se crea una tarea a partir de una idea, la idea sale de la hoja Ideas.
- El documento del proyecto nombra su tarea madre en una línea `with_task:`. Así se va al archivo cuando esa tarea se cierra, y vuelve si la reabres.

**«¿En qué estábamos?»** no tiene skill propia.
El hook del inicio ya le entrega al agente sus tareas abiertas. Las instrucciones de Tisty le dicen que empiece por ponerse al día con `workspace_resume`.

**Cada agente retoma lo suyo.**
Va a lo último que dejó él, no otro agente. Para seguir lo que dejó otro, nombra la tarea por su título.

**Skills retiradas.**
`tisty`, `tisty-catch-up` y `tisty-plan`, que pasó a ser `tisty-define`, se retiraron.
Tisty quita por su cuenta las copias que dejó en las carpetas de tus agentes, salvo las que cambiaste.

**No son los pedidos listos.**
Tisty también le entrega a tu agente [nueve pedidos](Agentes-y-MCP#pedidos-listos-y-menciones-con-) que se usan como comandos, como `/mcp__tisty__pick_up`.

- El pedido lo escribes tú. La skill la elige tu agente cuando le hablas con tus palabras.
- Hacen el mismo trabajo, con una diferencia en los nombres: el pedido `tidy` ordena lo que Tisty guarda, y `consolidate` corre la skill `tisty-consolidate`, que ordena un solo documento que nombras.

**No son documentos tuyos.**
Viven dentro de la app, no en tu almacén:

- no viajan a tus otros equipos;
- no salen en una búsqueda, en [[Brainsty|Red-de-Brainsty]], en el historial ni en una exportación;
- ningún agente puede nombrarlas ni cambiarlas por el MCP.

### Dónde van

| Agente | Carpeta |
| :-- | :-- |
| **Claude Code** | `~/.claude/skills/tisty-idea/`, `~/.claude/skills/tisty-define/`, `~/.claude/skills/tisty-task/`, `~/.claude/skills/tisty-bug/`, `~/.claude/skills/tisty-report/`, `~/.claude/skills/tisty-daily/`, `~/.claude/skills/tisty-handoff/`, `~/.claude/skills/tisty-consolidate/` |
| **Codex**, **GitHub Copilot**, **Gemini CLI**, **DeepSeek Harness** y **Cursor** | `~/.agents/skills/…`, una sola copia que leen todos |
| **OpenCode**, **Kilo Code**, **Factory Droid**, **Amp**, **Qwen Code**, **Roo Code**, **Windsurf** y **Devin Desktop** | la misma `~/.agents/skills/…`, que también leen |
| **Kiro** | `~/.kiro/skills/…` |
| **Cline** | `~/.cline/skills/…` |
| **Antigravity** | `~/.gemini/config/skills/…`, o `~/.gemini/antigravity/skills/…` cuando solo está esa carpeta de Antigravity |

`~` es tu carpeta de usuario: `C:\Users\tú` en Windows y `/Users/tú` en macOS.

- La ficha muestra solo las carpetas de los agentes que tienes en este equipo.
- La fila de la carpeta compartida nombra a cada agente que la lee, como «Codex · Copilot · OpenCode». Encenderlas o apagarlas ahí vale para todos ellos.
- Esto es solo para las ocho skills de Tisty. Tus propias skills de la carpeta [[Agentes|Carpeta-AGENTS]] se escriben para Claude Code, Codex, GitHub Copilot, Gemini CLI, Cursor y DeepSeek Harness, como cuenta esa página.

**Dentro de WSL.**
Cada distro que aparece en **Conectados** tiene su propia fila **Skills de Tisty**, con su propio sí.
Tisty escribe solo en la carpeta del usuario por defecto de esa distro, en LF. Nunca pone en marcha por su cuenta una distro detenida.

### Encenderlas

Llegan con el sí que conecta un agente, o con el de la bienvenida.
También puedes encenderlas desde su ficha:

1. Abre la fila de un agente.
2. En **Skills**, toca **Cambiar**. Se abre la ficha.

La ficha muestra:

- qué son;
- **Dónde van en este equipo**, con una fila por carpeta;
- **Cómo se usan**, plegado;
- al pie, de qué versión son las que tienes, como «De Tisty 1.50.0».

Su sí te dice antes qué va a hacer Tisty:

- escribir una carpeta por skill;
- leer los archivos que ya hay en esas carpetas, para no escribir nunca sobre uno tuyo;
- en Claude Code, leer el registro de su plugin, para saber si el plugin trae sus hooks.

3. Toca **Encender en este equipo**. Las escribe, y tu agente las ve desde su próxima sesión.

**No necesitan la carpeta Agentes.**
Aunque nunca hayas abierto [[Agentes|Carpeta-AGENTS]], o la tengas sin sincronizar, las skills llegan igual a todos los agentes de este equipo.
Su sí es aparte, y abarca menos.

### Lo que dice cada carpeta

| La ficha dice | Qué pasa |
| :-- | :-- |
| **Al día** | La copia de esa carpeta es la de esta versión de Tisty |
| **Por escribir** | Encendidas, se escribe en la próxima vuelta, como al abrir una versión nueva |
| **Una skill que no es de Tisty: se deja como está** | En esa carpeta ya hay una skill con el mismo nombre, o un archivo que Tisty no escribió. Esa skill entera queda fuera |
| **Cambiada fuera de Tisty: se deja como está** | Editaste o borraste un archivo de la copia de Tisty. Se queda como la dejaste, y ya no se actualiza |
| **La carpeta es un enlace: se deja como está** | La carpeta, alguna de las que la contienen o un archivo suyo es un enlace simbólico o un junction. Tisty no escribe a través de él |
| **No se puede leer: se deja como está** | Tisty no pudo leer o escribir un archivo de esa carpeta |

Al abrir la fila de cada agente, **Skills** lo resume:

- **Encendidas para todos los agentes** o **Apagadas para todos los agentes**;
- qué otros agentes leen esa carpeta;
- si algo no está bien, **Por poner al día**, **No todas al día** o **Aquí no**, con una línea que dice por qué.

**Si tienes una skill tuya con el mismo nombre**
Puede pasar en la carpeta **Agentes**, como con tu propia `tisty-handoff`.
La tuya gana en todos los agentes, siempre que este equipo ya haya dado su sí en Agentes: «Ya tienes en Agentes una skill llamada tisty-handoff, así que la de Tisty queda fuera.».

### Se actualizan solas

Cuando actualizas Tisty, la próxima vez que lo abres escribe la versión nueva de cada skill en las carpetas que están **Al día**.
Una copia que cambiaste, o una carpeta que no es de Tisty, no se toca.

### Apagarlas

**Apagar en este equipo**, en su ficha, te dice antes qué hace: «Apagarlas saca de las carpetas de tus agentes las copias intactas de Tisty, con respaldo, y las skills siguen en Tisty, listas para encenderlas otra vez. Una copia que cambiaste se queda en esta ficha.».

- **Apagar no es borrar.** Las skills siguen dentro de Tisty, y **Encender en este equipo** las vuelve a poner.
- **Nada las elimina.** No hay **Eliminar** ni en la ficha ni en la carpeta Agentes, y ningún agente puede quitarlas por el MCP.

### En la carpeta Agentes

Si usas la carpeta [[Agentes|Carpeta-AGENTS]], **Agentes › Global** muestra una fila fija bajo **De Tisty**: **Skills y hooks**.
Su punto dice cómo están:

- verde, cuando alguna de las dos está encendida;
- gris hueco, cuando están apagadas;
- ámbar, solo cuando un agente te pide algo, como aprobar sus hooks en Codex.

Tener hooks en algunos agentes y no en otros no es un aviso.

**Al hacer clic**
Se abre **Tisty en tus agentes**, un resumen de las dos partes, como «Hooks: en 4 de 6 agentes».
Muestra lo que te pide cada agente, y **Ver en Agentes** te lleva a **Conectados**.

- **No tiene menú.** No es un documento.
- **Traer no las trae.** Si encendiste las skills antes de abrir Agentes, sus copias aparecen como **propio de Tisty**, y nunca entran como documentos tuyos.
- **La pausa de Agentes no las alcanza.** Pausar un agente, o dejar de sincronizar toda la carpeta, vale para tus documentos. Las skills de Tisty siguen su propio sí.

### Con el plugin de Tisty

- **Claude Code.** Desde su 1.7.0, el plugin de Tisty no trae skills. Tisty las escribe en `~/.claude/skills` esté o no el plugin. Así cada una está una sola vez y siempre es la que sirve tu Tisty.
- **Un plugin anterior.** Un plugin de Tisty anterior a la 1.7.0, en Claude Code o Cursor, todavía trae skills propias, y tu agente también las muestra, como una segunda `tisty-handoff`.
  - La ficha lo dice: «Un plugin de Tisty anterior a la 1.7.0, en Claude Code o Cursor, trae skills propias: actualízalo para que cada una salga una sola vez.».
  - Al actualizar el plugin, se van.

## Al conectar un agente

**Conectar con Tisty**, en la fila de un agente, pregunta una sola vez y nombra las tres partes:

> **Conectar Claude Code con Tisty**
>
> Tisty le da a Claude Code su escucha: puede leer y escribir en tu Tisty.
> Pone las skills de Tisty, que lo potencian para crear tareas, documentos, diarios e ideas en Tisty.
> Y sus hooks, que ayudan a mantener el avance al día: al empezar, el agente recibe lo que dejó abierto y, al terminar, se le recuerda anotar lo hecho. Uno de ellos puede frenar una llamada para preguntarle si unas notas van en Tisty.
>
> Escribe en: `~/.claude.json` · `~/.claude/settings.json` · `~/.claude/skills`
>
> **Conectar** · **Ahora no** · **Elegir por partes**

- **Elegir por partes** muestra los hooks y las skills como casillas, con lo que hace cada uno. Es para quien quiera solo la escucha.
- **Conectar los 3 detectados** hace lo mismo con todos a la vez, también con los de WSL.
- **Si los hooks no se pueden agregar**, porque su archivo no se pudo leer o porque el plugin o la extensión ya los traen, el agente queda conectado igual y Tisty te lo dice. Nunca quedan hooks dos veces.
- **Si las skills no se pueden encender**, pasa lo mismo.
- A un agente sin hooks, como DeepSeek Harness o Kiro, se le ofrecen solo las skills.

Después, sal del agente del todo y ábrelo otra vez para que vea Tisty.

**Si ya tienes agentes conectados**
Si a alguno le faltan los hooks o las skills, **Configuración › Agentes** te los ofrece sobre las pestañas, en **Hooks y skills para tus agentes**.

- Es el mismo sí, y antes te muestra los archivos que va a escribir.
- **Ahora no**, o desmarcar una parte, hace que no se vuelva a ofrecer.

## Un caso de punta a punta

Yisset usa Codex, que conectó a Tisty hace meses, sin hooks. Hoy instala Claude Code en el mismo equipo.

1. **Conecta Claude Code.** En **Configuración › Agentes › Conectados**, presiona **Conectar con Tisty** en su fila, lee las tres partes y los archivos, y presiona **Conectar**. La fila dice «Escucha · Hooks · Skills» y, al abrirla, **Hooks** dice «Aún sin sesiones». Sale de Claude Code y lo abre otra vez.
2. **Le da un encargo.** Yisset le pide planear la exportación del informe mensual. El agente la anota como una tarea con cuatro pasos. Esa tarde lee el formato, marca el primer paso y deja el estado.
3. **«¿En qué estábamos?».** Al día siguiente, al abrir la sesión, el hook le entrega a Claude Code las tareas abiertas que escribió en este equipo. **Hooks**, en su fila, ya dice «Último uso: 09:12». Las instrucciones de Tisty le dicen al agente que empiece con `workspace_resume` y abra la tarea en que estaba. El estado va primero, con lo que se decidió el día anterior.
4. **Trabaja y marca.** Con la exportación lista, marca los dos pasos y deja el estado, todo en una sola llamada. Si se le hubiera olvidado, el hook le habría devuelto el turno una vez, porque editó archivos sin escribir nada en Tisty.
5. **«Deja esto listo para el próximo agente».** La skill `tisty-handoff` le pide dejarlo en la tarea, no en la conversación: el estado al día y una nota con lo que descartó, el paso siguiente y la rama.
6. **Codex sigue.** La fila de Codex dice «Escucha · Skills»: Yisset nunca le puso hooks, y lo deja así. Codex lee igual las skills de Tisty, porque quedaron en la carpeta compartida `~/.agents/skills`. Yisset nombra la tarea por su título, y Codex lee el estado y la nota de Claude Code antes de seguir.
7. **Semanas después, el plugin.** Yisset instala el plugin de Tisty en Claude Code. Su fila avisa «El plugin de Tisty también los trae, así que corren dos veces. Quita estos para dejar los del plugin.», y ella presiona **Quitarlos**. Las skills siguen donde las escribió Tisty, en `~/.claude/skills`: el plugin no trae ninguna.

Lo que ve en Tisty por el camino, la fila de la tarea, su estado y **Por confirmar**, está en [[Cómo trabaja un agente|Cómo-trabaja-un-agente]].

## Casos que conviene conocer

- **En otro equipo.** Los hooks y las skills se deciden en cada equipo: un sí en la casa no vale en el trabajo.
- **Antes de cualquier sí**, el de las skills o el de Agentes, Tisty no abre nada dentro de las carpetas de tus agentes, salvo los archivos donde se conecta y escribe sus hooks.
  - Del resto, solo mira qué archivos existen.
  - Los registros del plugin o de la extensión los lee solo a partir de tu primer clic para conectar, completar o corregir ese agente.
- **Con la puerta cerrada.** Las skills siguen en las carpetas de tus agentes, pero toda llamada a Tisty se rechaza y los hooks callan.
- **Sin carpeta de inicio.** Si el agente corre Tisty sin una carpeta de inicio que se pueda encontrar, el hook no corre y lo dice en stderr: «Tisty: the hook could not find this account's home folder, so it did not run.»
- **Codex** corre los hooks solo después de que los apruebes ahí: «Apruébalo en Codex con /hooks.». Cada vez que Tisty los cambia, Codex vuelve a preguntar.
- **Claude Desktop** no tiene hooks ni skills. Solo le llega la pregunta en las respuestas de Tisty.
- **DeepSeek Harness**, **Kilo Code**, **Amp**, **Roo Code**, **Windsurf**, **Kiro** y **Cline** no tienen hooks, pero reciben las skills.
- **Devin Desktop** tiene los hooks, en su `config.json`, y lee las skills de `~/.agents/skills`. Cuando corre los hooks de la configuración de Claude Code, Tisty los responde como de Devin, y devuelve un turno una sola vez.
- **Factory Droid.** Tisty no le agrega hooks mientras dejarían sin efecto hooks tuyos. La fila te dice cuál de estos casos es:
  - tienes hooks tuyos para uno de esos momentos en `~/.factory/settings.json`: muévelos a `~/.factory/hooks.json`;
  - Droid todavía lee el archivo antiguo, `~/.factory/hooks/hooks.json`;
  - un momento quedó como lista vacía en `~/.factory/hooks.json`.
- **OpenCode** corre los hooks de Tisty con su plugin, `~/.config/opencode/plugins/tisty.js`.
- **Gemini CLI** corre los hooks solo en las carpetas en que confiaste.
  - Su extensión de Tisty también los trae, y Tisty la reconoce igual que al plugin de Claude Code.
  - Mientras la extensión está encendida, Tisty no escribe sus hooks y la fila dice que los trae la extensión. No hay nada que agregar a mano.
  - Si la apagas para tu carpeta de usuario, deja de contar y Tisty escribe sus hooks.
- **Cursor** también corre los hooks de Claude Code. Aunque salten los dos, Tisty devuelve el turno una sola vez.
- **GitHub Copilot** puede gastar una petición premium en el turno devuelto.
- **Una build de desarrollo** de Tisty no trae skills. La ficha lo dice, y **Encender en este equipo** queda apagado.
- **Si Tisty perdió su registro**, por ejemplo al reinstalar el sistema, al encender las skills reconoce como suyas las copias idénticas, byte a byte, a las de esta versión. Cualquier otra sigue siendo tuya.

## Lo que leen y lo que viaja

**Los hooks:**

- Escriben solo sus entradas, en los archivos de [Dónde se escriben](#dónde-se-escriben).
- Al abrir Tisty y al abrir Configuración, con la puerta abierta, Tisty lee esos archivos y el de la conexión. Así ve si apuntan a este Tisty y están al día.
- Solo pone al día sus propias entradas que nadie cambió, y te lo dice.
- En Claude Code y Gemini CLI lee además los registros del plugin o de la extensión: con el sí de las skills o el de Agentes, o después de tu primer clic en ese agente.
- Lo que anotan de cada sesión, y la hora del último inicio de sesión, queda en la caché de este equipo y no se sincroniza.
- Lo que le entregan al agente al empezar, como los títulos de algunas tareas, viaja adonde viaje ese agente.
- Leen git solo en este equipo, nunca por la red, y no envían nada a tus otros equipos: el **Relevo entre tus equipos** está apagado en esta versión.

**Las skills:**

- Escriben solo una carpeta por skill.
- Leen los archivos de esas carpetas, para no escribir sobre uno tuyo, y en Claude Code el registro de su plugin, para saber si trae sus hooks.
- No abren nada más de tus agentes.

**Lo que mide Tisty:**

- De cada llamada de un hook tuyo, una línea en la caché de este equipo por 30 días: cuándo, en qué agente y herramienta, cómo terminó, cuánto tardó y si actuó. Nunca lo que entró ni lo que salió.
- De cada uso de una skill, una línea con su nombre, el agente, cuándo y quién la eligió. Nunca el mensaje.
- El script de cada hook tuyo se lee en este equipo para sus señales, y no se guarda nada de él.
- Nada de eso se sincroniza ni va en un respaldo o un paquete.

**Dónde se guarda tu sí**

- El sí de las skills se guarda en este equipo, en `data/agents/` dentro de la carpeta de Tisty.
- No viaja con la sincronización, los respaldos ni los paquetes.
- Los hooks no guardan un sí aparte. Tisty sabe si están porque lee su archivo.

Todo, archivo por archivo, está en [[Privacidad]].

## Para seguir

- [[Agentes y MCP|Agentes-y-MCP]]: conectar un agente, la puerta, los pedidos listos y lo que cuesta.
- [[Cómo trabaja un agente|Cómo-trabaja-un-agente]]: una sesión entera, llamada por llamada.
- [[Qué puede hacer un agente|Qué-puede-hacer-un-agente]]: su palabra sobre tus tareas y **Por confirmar**.
- [[Agentes: reglas, skills y memoria|Carpeta-AGENTS]]: tus propias reglas y skills, escritas una vez para todos tus agentes.
- [[Herramientas MCP|Herramientas-MCP]]: cada herramienta que usan las skills.

# Agentes y MCP

**Tisty es la memoria que tu agente de IA guarda entre sesiones.**
Sirve con GitHub Copilot, Claude Code, Codex, Cursor o cualquier agente que hable MCP.

- Tu agente anota aquí su trabajo, como tareas con pasos y bitácora.
- Guarda lo que aprende en documentos.
- La sesión siguiente empieza desde lo que cambió, no desde un chat en blanco.
- Todo pasa en este equipo, sin cuenta y sin pasar nada por la red.

**Tisty en sí no es IA y no tiene IA dentro.**
Cuando escribes «llamar al banco a las 3» y aparece una tarea, eso lo hacen reglas que corren en tu equipo.
No hay modelo, ni petición, ni nube. Eso no va a cambiar.

Pero si ya usas un agente, seguro le cuentas cosas que vale la pena guardar.
El grupo del colegio pide cartulina para el lunes. La factura vence el 30. El bug que acabas de arreglar, y cómo lo hiciste.
Por eso Tisty deja una puerta. Tú decides si usarla.

**El trabajo de tus agentes, a la vista.**
Con Tisty, un agente planifica en documentos y trabaja en tareas.

1. Escribe en Markdown el plan, lo que encontró y lo que decidió.
2. Divide el trabajo en tareas con pasos.
3. Marca cada paso a medida que avanza.

Nada queda enterrado en un chat. Cada etapa queda en Tisty, en tu equipo.
Puedes seguirla mientras ocurre y revisarla después.
Cuando el agente dice que una tarea está lista, eres tú quien la cierra.

![No más chats en blanco, abre la puerta MCP: tu agente crea tareas, anota bitácoras con fecha y hora, documenta lo que aprende y retoma donde quedó, mientras el contexto se queda en tu disco](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/web/es-05-agente.png)

## Cómo funciona la puerta

Tisty habla [MCP](https://modelcontextprotocol.io) a través de `tisty mcp`, por su propia entrada y salida estándar.
Ese `tisty` viene dentro de la app. Ya no es una línea de comandos. Para tu agente hace tres cosas:

- abre la puerta del agente, con `tisty mcp`;
- responde a los hooks de Tisty, con `tisty hook`;
- corre los hooks que creas en Agentes, con `tisty run-hook`.

Más en [[Línea de comandos|Línea-de-comandos]].

**Solo en este equipo.**
Sin puerto, sin cuenta y sin token. No es un servidor, y nada puede alcanzarlo desde la red.

**Nada escucha hasta que lo conectas.**
El agente arranca `tisty mcp` cuando lo necesita.

**Tú manejas la puerta.**

- Viene abierta hasta que tú elijas. Así pasa en una instalación nueva, y al actualizar si nunca la cerraste.
- Para cerrarla, ve a **Configuración › Agentes › Puerta** y toca **Quitarle la voz**.
- Antes te dice lo que pasa: «Ningún agente podrá anotar en Tisty.»
- Lo que el agente escribió se queda en su sitio. Los agentes conectados siguen conectados.
- Mientras está cerrada, todo lo que intente un agente se rechaza.
- **Conectados** te lo recuerda: «Aun así no anotarán nada hasta que abras la puerta.», con **Ir a Puerta**.
- Dejar entrar a un agente y echarlo quedan en tu registro.
- Que elegiste mantener la puerta cerrada queda en la configuración de este equipo.

**`tisty` desde cualquier terminal.**
Desde la 1.32.1, un Tisty estable también responde a `tisty` a secas desde cualquier terminal. Así un plugin puede arrancarlo por su nombre.

- Microsoft Store y Homebrew dejan ese nombre ahí por su cuenta.
- La copia del instalador en Windows agrega su propia carpeta a tu PATH mientras la puerta está abierta, y la saca cuando la cierras.
- Si tienes a la vez la copia de Microsoft Store y la del instalador, responde la más nueva.
- Un agente que ya estaba abierto necesita reiniciarse para notarlo.

## Conectar un agente

### Desde Configuración (lo más fácil)

1. Abre **Configuración › Agentes › Conectados**.
2. Tisty busca los agentes instalados en este equipo entre los que conoce.
3. Te dice cómo está cada uno.

Los agentes que conoce son Claude Code, Claude Desktop, Codex, GitHub Copilot CLI, Visual Studio Code, Cursor, Devin Desktop, Windsurf, Antigravity, Gemini CLI, Qwen Code, OpenCode, Kilo Code, Zed, Junie, Kiro, Warp, LM Studio, Amp, Augment, Factory Droid, Trae, Cline, Roo Code, BoltAI, Goose, Continue, DeepSeek Harness, Kimi Code CLI, OpenClaw, Mistral Vibe y Crush.

**Lo que puede decir cada fila**

- **Conectado**: abre este Tisty.
  - **Quitar** te pregunta antes: «Quitar Tisty de Claude Code», con los archivos que va a escribir bajo **Escribe en:**.
  - Con **Sí, quitar** saca su entrada y los hooks que Tisty puso.
- **Sin conectar**: **Conectar** escribe Tisty en su configuración, con la forma que ese agente lee.
  - Si el agente corre hooks, te muestra antes los archivos y los incluye.
  - Una casilla te deja dejarlos fuera.
- **Apunta a otro Tisty**: apunta a una copia que ya no está, como al pasar de la Microsoft Store a winget.
  - La fila dice cuál: «Apunta a `C:\…\tisty.exe`, que ya no existe».
  - **Corregir** te muestra qué va a escribir. Con **Sí, corregir**, lo apunta aquí.
- **Usa tu otra instalación de Tisty**: apunta a otra copia que sigue en este equipo, como con la Store y winget a la vez.
  - Las dos funcionan. Nada cambia solo y nada te lo pide.
  - Si quieres, **Corregir** lo trae a esta.
- **Puede que esté**: solo quedó su carpeta. Quizás se desinstaló.
- **Escrito a tu manera**: ya tiene una entrada de Tisty que Tisty no puede comprobar, como `npx`, un script tuyo o una ruta con una variable.
  - Dice: «Su entrada de Tisty dice npx. Tisty la deja como la escribiste.».
  - Si la quieres cambiar, **Quitar** la saca, con la misma pregunta.
- **No se pudo leer**: Tisty no pudo leer su archivo, así que no lo toca.
- **A mano**: agentes cuyo archivo Tisty no escribe.
  - Goose y Continue guardan su configuración en YAML. OpenClaw y Crush, en archivos con una forma propia.
  - La fila muestra qué agregar. Para OpenClaw, también su propio comando.
  - Tisty tampoco lee esos archivos. Por eso la fila sigue en **A mano** después de que lo agregas.

**Conectar varios de una vez**
El botón **Conectar los 3 detectados**, con los que haya, conecta de una vez todos los que esperan.

- Algunos archivos sirven a más de un agente. El de GitHub Copilot CLI también lo lee VS Code. El de Codex lo leen ChatGPT y Warp.
- Kimi Code CLI y Mistral Vibe se conectan como los demás. Tisty escribe su entrada en `~/.kimi/mcp.json` y en `~/.vibe/config.toml`.

**Después de conectar, reinicia el agente**
Un agente lee su configuración al abrirse.

1. Sal del agente del todo.
2. Ábrelo otra vez.

Si tiene ventana, cerrarla no basta. En Windows sigue abierto junto al reloj hasta que sales desde ahí. En un Mac, hasta **⌘Q**.

**Lo que Tisty toca en el archivo**

- Solo toca su propia entrada.
- Lo que le agregaste, como `env` o las herramientas que permitiste, se queda. El resto del archivo, también.
- La primera vez que escribe en un archivo, deja al lado la versión de antes como `.before-tisty`. Si el archivo no existía, esa copia queda vacía.
- La de justo antes de cada escritura queda como `.before-tisty-last`, también en el archivo de los hooks de Copilot.
- Al desconectar, el archivo vuelve a quedar como estaba, y si no existía, Tisty lo borra. Si lo cambiaste mientras tanto, saca solo lo que agregó.
- Cuando ya no queda nada de Tisty en el archivo, borra las dos copias.
- Si Tisty creó la carpeta del archivo, lo anota en `.before-tisty-folders` y, al borrar el archivo, borra también esa carpeta si no queda nada más en ella.
- Si el archivo es un enlace, Tisty escribe en el archivo al que lleva.
- Si está escrito de una forma que Tisty no sabría cambiar sin estropearlo, no lo cambia y te lo dice.

**Hooks**
Algunos agentes también corren hooks. Son comandos que el agente llama al empezar una sesión, antes y después de algunas herramientas y al terminar un turno.

- Los corren Claude Code, Codex, Cursor, Antigravity CLI, Gemini CLI, GitHub Copilot (su línea de comandos y las sesiones de Copilot en VS Code), Qwen Code, Factory Droid, Devin Desktop y OpenCode.
- Al conectar el agente, van incluidos.
- En uno que ya estaba conectado:
  1. Abre su fila.
  2. Enciende el interruptor de **Hooks**.
  3. Primero te dice qué archivo va a escribir. Cuando aceptas, pone ahí los hooks de Tisty.
- Dónde los escribe:
  - Claude Code: `~/.claude/settings.json`;
  - Codex: `~/.codex/hooks.json`;
  - Cursor: `~/.cursor/hooks.json`;
  - Antigravity CLI: `~/.gemini/config/hooks.json`;
  - Gemini CLI: `~/.gemini/settings.json`;
  - Qwen Code: `~/.qwen/settings.json`;
  - Factory Droid: `~/.factory/hooks.json`;
  - Devin Desktop: su `config.json`, `%APPDATA%\devin\config.json` en Windows y `~/.config/devin/config.json` en macOS y Linux;
  - GitHub Copilot: un archivo propio, `~/.copilot/hooks/tisty.json`;
  - OpenCode: un plugin, `~/.config/opencode/plugins/tisty.js`.
- Tres interruptores los apagan:
  - el de **Hooks** los saca de ese agente;
  - el de **Escucha** saca la conexión y solo los hooks de Tisty;
  - **Recordarle al empezar y al terminar cada turno**, en **Puerta**, los pausa en todos los agentes.
- Algunos agentes tienen sus particularidades:
  - Factory Droid: puede que tengas hooks tuyos en `~/.factory/settings.json` o en el archivo viejo `~/.factory/hooks/hooks.json`, y que los de Tisty los dejarían sin efecto. En ese caso Tisty no agrega ninguno, y la fila te dice qué mover.
  - Codex: los corre solo después de que los apruebas en él. La fila dice «Apruébalo en Codex con /hooks.». Hay que aprobarlos otra vez cada vez que Tisty los cambia, como al corregir a qué Tisty apuntan.
  - Cursor: también corre los hooks de la configuración de Claude Code. Aunque se disparen los dos, Tisty devuelve un turno una sola vez.
  - GitHub Copilot en otra carpeta: si abres Copilot con `COPILOT_HOME`, como `~/.copilot-work` para una cuenta de trabajo, esa carpeta tiene su propia fila, «GitHub Copilot CLI · ~/.copilot-work», con su conexión y sus hooks, y su propio sí. [[Hooks y skills|Hooks-y-skills#más-de-una-carpeta-de-copilot]] cuenta cuáles reconoce.
  - Devin Desktop: cuando corre los hooks de la configuración de Claude Code, Tisty los responde como de Devin.
  - Gemini CLI: los corre solo en las carpetas en que confiaste.
- En Claude Code y Gemini CLI, puede que ya los traiga el plugin o la extensión de Tisty.
  - Antes de escribirlos, Tisty lee el registro del plugin o de la extensión.
  - Si ya los trae, no escribe nada y te lo dice.
  - Desde ahí, **Hooks**, al abrir la fila, dice que los trae el plugin o la extensión.
  - Si además están los de Tisty, la fila te avisa que corren dos veces.
- Si apuntan a otro Tisty, la fila lo dice, con **Corregir**.
- Si los escribiste de una forma que Tisty no puede leer, como dentro de un script, la fila dice **Escritos a tu manera**. Tisty los deja como están y no agrega otros al lado.

Lo que hacen está en [Un día con tu agente](#un-día-con-tu-agente). Todo lo de los hooks, en [[Hooks y skills|Hooks-y-skills]].

**Relevo entre tus equipos**
Está apagado en esta versión: Tisty se compila sin él. No tiene ajuste en **Configuración › Agentes**, no se registran sesiones, el relevo no lee git y nada se envía a tus otros equipos. Un archivo que un equipo ya había enviado queda donde estaba y no se lee.

**Las skills de Tisty**
Con ellas, tu agente sabe qué hacer cuando le pides algo con tus palabras.

- Llegan con el sí que conecta un agente.
- Para cambiarlas:
  1. Abre la fila de un agente.
  2. Presiona **Cambiar**, en **Skills**. Se abre su ficha.
  3. **Encender en este equipo** escribe ocho skills en la carpeta de skills de cada agente de este equipo: `tisty-idea`, `tisty-define`, `tisty-task`, `tisty-bug`, `tisty-report`, `tisty-daily`, `tisty-handoff` y `tisty-consolidate`.
- Dónde las escribe:
  - `~/.claude/skills`, para Claude Code;
  - `~/.agents/skills`, la carpeta de [Agent Skills](https://agentskills.io) que comparten Codex, Copilot, Gemini, DeepSeek Harness y Cursor, y que también leen OpenCode, Kilo Code, Factory Droid, Amp, Qwen Code, Roo Code, Windsurf y Devin Desktop;
  - la carpeta `skills` de Kiro, Cline y Antigravity.
- Desde ahí bastan tus palabras: «Guarda esta idea», «Entrevístame sobre esto», «Registra este bug», «Escribe el informe de la auditoría» o «Deja esto listo para el próximo agente».
- Solo `tisty-consolidate` la llamas por su nombre.
- No necesitan la carpeta [[Agentes|Carpeta-AGENTS]] y se actualizan solas con cada versión de Tisty.
- **Apagar en este equipo** las saca sin eliminarlas.

**Al conectar uno**
Sus hooks y las skills de Tisty van incluidos, con un solo sí.

- **Elegir por partes** te permite dejar uno fuera.
- Un agente sin hooks, como DeepSeek Harness o Kiro, ve solo las skills.
- En un agente que ya estaba conectado, abre su fila: el interruptor de **Hooks** le pone sus hooks.
- Para todos los agentes que ya estaban conectados, **Hooks y skills para tus agentes**, un recuadro sobre las pestañas, los agrega en un solo paso.

Los casos, uno por uno, en [[Hooks y skills|Hooks-y-skills]].

**Conectarlo tú**
El botón **A mano**, en cada fila, te muestra cómo conectar ese agente tú: su propio comando cuando lo tiene, y las líneas exactas para su archivo.

- En las filas que solo van a mano, las escritas a tu manera y las que no se pudieron leer, ese botón dice **Cómo conectarlo**.
- El buscador bajo la lista hace lo mismo con un agente que Tisty conoce pero no encontró.

### Cuando un agente deja de encontrar Tisty

Un agente guarda la ruta del Tisty que conectaste.
Si mueves Tisty o cambias de instalador, esa ruta queda vieja.
Entonces el agente abre sus sesiones sin las herramientas de Tisty, muchas veces sin decirlo.

**Cómo te enteras**

- Con la puerta abierta, Tisty lo mira al abrir su ventana.
- Te lo dice al pie de la barra lateral: **Claude Code ya no encuentra Tisty**, o **Los hooks de Claude Code ya no encuentran Tisty**, o cuántos son.
- Con la barra plegada, queda un punto ámbar.
- **Ver y corregir** te lleva a **Agentes**.
- **Ahora no** calla ese aviso. Vuelve solo si algo cambia, y la lista sigue en Configuración.

**Cómo lo corriges**

1. Sobre las pestañas, **2 agentes por corregir** dice de cada uno:
   - si es su **conexión**, sus **hooks** o las dos cosas;
   - a qué apunta;
   - los archivos que se van a escribir, bajo **Escribe en:**.
2. **Corregir todo** los corrige a todos. Si hay uno solo, dice **Corregir**.
3. Para uno en particular, toca **Corregir** en su fila. Te muestra los mismos archivos y espera tu **Sí, corregir**.
4. Tisty cambia solo el programa de cada entrada. Los argumentos, `env`, los matchers y los tiempos de los hooks quedan como estaban.
5. Si uno falla, sigue con los demás y te dice el motivo.
6. Sal del todo de cada agente corregido y ábrelo otra vez.

**Lo que Corregir todo deja como está**

- Un agente que usa tu otra instalación de Tisty, porque quizás lo quieres así.
- Una entrada o unos hooks que escribiste a tu manera.
- Una skill que Tisty no reconoce como suya.

**Cuándo no avisa**

- Un agente que desinstalaste no sale en el aviso, aunque su archivo siga ahí.
- Claude Code y Codex son la excepción, porque otras apps usan su archivo:
  - Claude Code sigue contando mientras esté Claude Desktop, VS Code o Cursor;
  - Codex, mientras esté ChatGPT, Warp, VS Code o Cursor.
  - Si en ninguna lo usas, **Ahora no** calla el aviso.
- Si una ruta está en un disco externo o en la red, Tisty no dice que ya no existe. Puede que solo esté desconectado.

**Ejemplo.**
Marisol tiene las skills de Tisty encendidas y Claude Code con el plugin de Tisty.
De antes, también tiene los hooks que agregó desde Configuración, que apuntan a una carpeta que borró.

1. El recuadro dice **Claude Code · hooks** y «El plugin de Tisty ya trae sus hooks, así que estos se quitan. Tisty lee antes su registro (installed_plugins.json y settings.json) para comprobarlo.».
2. Presiona **Corregir**.
3. El resultado lo confirma: **Claude Code** · hooks quitados, los trae el plugin.

Así no corren dos veces.

### Con un plugin

Algunos agentes toman Tisty como plugin.
El plugin trae un pequeño lanzador. Esto es lo que hace:

1. Busca el Tisty instalado en este equipo: la copia de Microsoft Store, la del instalador, la app de Mac o Homebrew.
2. Si hay varias, usa la más nueva.
3. Arranca el `tisty mcp` de esa copia. Así lo que escribe el agente siempre coincide con tu app y tus datos.

Si Tisty no está instalado, el agente recibe una sola herramienta, `install_tisty`, que te dice cómo conseguirlo.
El lanzador necesita Node.js.

En Claude Code:

```console
/plugin install tisty --marketplace rgdevment/mcp-plugins
```

Cualquier otro agente que arranque un servidor con un comando, como Cursor, Cline o Claude Desktop, toma el mismo lanzador desde npm:

```json
{
  "mcpServers": {
    "tisty": { "command": "npx", "args": ["-y", "tisty-mcp"] }
  }
}
```

VS Code lee la misma entrada bajo `servers` en vez de `mcpServers`.

La primera vez descarga el lanzador y puede tardar un momento. Después arranca al instante.
Si Tisty está en un lugar poco común, pon en `TISTY_PATH` la ruta completa de su `tisty`.

Lo demás que trae el plugin depende de su versión:

- Desde la versión 1.4.0, el plugin también trae los hooks de Tisty a Claude Code, y la extensión de Gemini CLI los trae a Gemini CLI.
- De la 1.5.0 a la 1.6.2, el plugin trajo además las skills de Tisty.
- Desde la 1.7.0 no trae ninguna skill: Tisty se las escribe a Claude Code esté o no el plugin.
- Desde la 1.8.0, con Tisty 1.57 o posterior, sus hooks también cuentan cada skill que usa tu agente en Claude Code y Gemini CLI, como los hooks propios de Tisty.

Lo cuenta [Con el plugin de Tisty](Hooks-y-skills#con-el-plugin-de-tisty).

**Conecta cada agente de una sola forma.**
Con el plugin o desde **Configuración › Agentes**, no con las dos.
Si no, arranca dos veces el servidor de Tisty y ve cada herramienta repetida.

El código del plugin y sus issues están en [mcp-plugins](https://github.com/rgdevment/mcp-plugins).

Tisty también está en los directorios donde los agentes buscan servidores: el MCP Registry oficial como `io.github.rgdevment/tisty`, el [GitHub MCP Registry](https://github.com/mcp/rgdevment/tisty), [npm](https://www.npmjs.com/package/tisty-mcp), [Glama](https://glama.ai/mcp/servers/rgdevment/Tisty) y [MCP Market](https://mcpmarket.com/server/tisty).

### Agentes dentro de WSL

En Windows, un agente puede correr en una distro de Linux bajo WSL.
Ese agente lee su configuración en Linux, donde una ruta `C:\...` no existe.

**Para conectarlo**

1. Abre **Configuración › Agentes › Conectados**. Ahí ves tus distros.
2. Toca **Buscar en Ubuntu**. Tisty lee los archivos de esa distro, y la enciende si estaba apagada.
3. Tisty conecta sus agentes al mismo Tisty, con su ruta de Linux.

**Lo que pasa después**

- Una distro que ya buscaste se vuelve a mirar sola cuando presionas la pestaña **Conectados**.
- Al abrir la ventana, solo se mira si ya está encendida. Tisty nunca enciende una distro para mirarla.
- Un agente suyo que quedó apuntando a un Tisty que ya no está entra en el aviso, con el nombre de su distro: «Claude Code (Ubuntu · WSL)».
- Tisty también encuentra un agente instalado en la distro con npm (bajo nvm o `~/.npm-global`), bun, volta o cargo.
- Sus agentes se corrigen uno por uno, en su fila:

```console
$ claude mcp add --scope user tisty -- /mnt/c/Users/<tú>/AppData/Local/Programs/Tisty/tisty.exe mcp
```

Es el mismo Tisty, con las mismas tareas y documentos que en Windows.

**Cuándo Tisty no escribe nada**

- Si una distro tiene apagados los programas de Windows (`[interop] enabled = false` en `/etc/wsl.conf`), Tisty lo dice y no escribe nada ahí.
- Lo mismo con una copia de la Microsoft Store que tiene apagado su alias `tisty.exe` en **Configuración › Aplicaciones › Configuración avanzada de aplicaciones › Alias de ejecución de aplicaciones**. Ningún agente podría arrancarla, así que Tisty te pide encenderlo y no escribe nada.

**Reglas, skills y hooks en la distro**
Bajo cada distro que buscaste, dos filas esperan su propio sí en esa distro:

- **Reglas y skills de Agentes**: escribe en ella lo que Agentes escribe en este equipo, salvo los hooks y la memoria de los agentes. Nada vuelve desde ella.
- **Skills de Tisty**.

Bueno saber:

- Tisty escribe solo en la carpeta del usuario por defecto de la distro, en LF.
- Nunca pone en marcha una distro detenida para escribir. La fila dice que espera, u ofrece **Poner Ubuntu en marcha y escribir**.
- Tus propios hooks también llegan a una distro, cada uno con su propio sí ahí, y corren dentro de ella con su Linux. [En una distro de WSL](Hooks-y-skills#en-una-distro-de-wsl) cuenta cómo.

### A mano

Para un agente que Tisty no conoce, basta una línea, con la ruta completa del `tisty` que viene con la app.

1. Abre **Configuración › Agentes › Conectados › Cómo conectar uno**.
2. Ahí ves las dos formas de abajo, con esa ruta ya puesta para este equipo, listas para copiar. No hace falta tener nada en el PATH.

```console
$ <tu-agente> mcp add tisty -- <ruta-a-tisty> mcp
```

Por ejemplo, con Claude Code:

```console
$ claude mcp add --scope user tisty -- <ruta-a-tisty> mcp
```

Los clientes que se configuran con un archivo JSON usan la forma de siempre:

```json
{
  "mcpServers": {
    "tisty": { "command": "<ruta-a-tisty>", "args": ["mcp"] }
  }
}
```

3. Reinicia el agente.
4. Si cerraste la puerta, vuelve a abrirla en **Configuración › Agentes › Puerta**.

No tienes que acordarte de este último paso.
Cuando un agente intenta trabajar con Tisty con la puerta cerrada, la ventana te avisa («Claude Code intentó entrar»). **Dejarlo entrar** abre la puerta ahí mismo.
También te avisa cuando tus agentes están conectados pero todavía no pueden hacer nada porque la puerta está cerrada.

## Qué puede hacer, en corto

Tu agente puede:

- anotar una tarea con sus pasos y su fecha, y ponerle un recordatorio;
- agregar a la bitácora de una tarea;
- escribir y editar documentos, y ordenarlos en carpetas y páginas;
- guardar una copia de un archivo que le indiques;
- anotar ideas en Ideas y ordenarlas contigo;
- buscar y leer lo que hay;
- decir que una tarea está hecha, también una tuya, **para que tú lo confirmes**.

Cuando te cuenta lo que hizo, nombra una tarea o un documento como lo harías tú: por su título y dónde está, la lista o la carpeta.
Nunca te muestra un identificador.

**Lo que nunca puede hacer**

- **Nunca** puede cerrar ni borrar una tarea ni borrar un documento. Un día que pusiste tú lo mueve solo cuando se lo pides, y te dice cuál era.
- Un documento que ya cumplió su vida, lo marca. Tú lo borras, lo archivas o le quitas la marca.
- Una idea sale de Ideas solo cuando la anexa a un documento o la convierte en tarea, como lo harías tú. A una vieja, la marca igual.
- Tu [Diario](Documentos#diario) queda fuera de su vista hasta que lo abres desde el propio Diario. Aun así, solo agrega al final de hoy, o de un día pasado que nombres, con su firma, cuando se lo pides.
- En una tarea que escribiste tú trabaja como en un documento: la descripción, la página, los pasos abiertos, el título y la lista.
- Que un paso o la tarea entera están hechos es solo su palabra. Tú la tomas o no.

Las reglas completas están en [[Qué puede hacer un agente|Qué-puede-hacer-un-agente]], y cada herramienta en la [[referencia de herramientas|Herramientas-MCP]].
Las reglas, skills y memoria que lee cada agente, aunque no lo conectes, las guardas en la carpeta [[Agentes|Carpeta-AGENTS]].

## Pedidos listos y menciones con @

La memoria que Tisty guarda para tu agente está a un comando o a una `@`. No tienes que aprender nombres de herramientas.

**Nueve pedidos listos.**
Tisty le entrega a tu agente nueve pedidos, que este muestra como comandos.

- En Claude Code están en el menú de `/`. `/mcp__tisty__pick_up` y los demás los ejecutan.
- Otros agentes que toman pedidos de un servidor los muestran en su propio menú.

Los pedidos:

- **Retomar donde lo dejé** (`pick_up`): te trae lo que se movió desde la última vez que pasó el agente, y quién lo movió. Después, la tarea abierta en la que trabajó por última vez, con sus pasos, su página y sus últimas notas. No cambia nada.
- **Dejar esto listo para retomarlo** (`leave_off`): en una sola llamada marca los pasos terminados y deja el estado de la tarea.
  - El estado dice lo hecho, lo que falta y lo que sigue, las decisiones vigentes y lo descartado.
  - Anota solo lo que cambia algo, con su porqué.
  - Si todo está hecho, lo dice con la prueba.
  - Una decisión que dura más que la tarea va a su documento, con fecha y la que reemplaza tachada.
  - Si ningún documento cubre el tema, queda en el estado y te lo dice.
- **Planificar este trabajo como una tarea con pasos** (`plan_task`): una tarea con sus pasos, en la lista que le corresponde, una vez que nada abierto ni en el archivo lo cubre ya.
- **¿Cómo lo resolvimos antes?** (`solved_before`): busca en el archivo de tareas terminadas y en tus documentos antes de probar nada nuevo.
- **Guardar esta decisión en su documento** (`keep_decision`): la decisión que acabas de tomar va al único documento de su tema, en su lugar, y la que reemplaza queda tachada. Si ningún documento lo cubre, te pregunta dónde va.
- **Hacer una lluvia de ideas conmigo** (`brainstorm`): propone ideas cortas sobre un tema, numeradas. Dice cuáles ya están en Ideas o ya son una tarea o un documento. Anota en Ideas solo las que te quedas.
- **Ordenar mis Ideas** (`sort_ideas`): lee las ideas que esperan y te dice cuáles van juntas, cuáles serían una tarea y en qué lista, cuáles van a qué documento y cuáles están viejas. No cambia nada hasta que lo digas, y entonces hace solo eso.
- **Revisar lo que guarda Tisty y proponer arreglos** (`tidy`): el «dreaming» de Tisty, una pasada que corre solo cuando la pides.
  - Busca resúmenes de agentes que quedaron viejos porque el documento cambió, enlaces que no llevan a ninguna parte, documentos repetidos o mal ordenados y tareas cuyo estado quedó atrás.
  - Te muestra lo que encontró, numerado y con el arreglo que haría. Solo cambia lo que apruebas.
  - Nunca borra. Lo viejo queda marcado para que tú lo borres con un clic, lo guardes o le quites la marca.
  - Con una palabra detrás, como `/mcp__tisty__tidy Cocina`, revisa solo esa carpeta, lista o tema.
- **Poner un documento en orden** (`consolidate`): corre la skill `tisty-consolidate` sobre el documento que nombres, o pregunta cuál. Diagnostica, espera tu palabra y después lo ordena de forma que se lea en un minuto. No borra nada.

Cada uno toma una palabra detrás, como `/mcp__tisty__solved_before timeouts`. Si no le pones nada, trabaja con lo que se ha hablado en la conversación.

**Con las skills, no hace falta el comando**
Con las [skills de Tisty](Hooks-y-skills#las-skills-de-tisty) encendidas:

- Al empezar una sesión, el hook le entrega a tu agente sus tareas abiertas, y este empieza con `workspace_resume`. Eso es lo que hace `pick_up`.
- «Deja esto listo para el próximo agente» hace lo de `leave_off`.
- Para ordenar lo que guardas, escribe el pedido `tidy`. Para poner un documento en orden, `consolidate` corre la skill `tisty-consolidate`.

El pedido lo escribes tú. La skill la elige tu agente cuando le hablas con tus palabras.

**Una pasada de `tidy`, de principio a fin.**
Mario escribe `/mcp__tisty__tidy Cocina`.

1. El agente lee primero las reglas de orden (`workspace_help` con `kind: "rules"`, `topic: "tidying"`) y lo que se movió (`workspace_resume`).
2. Después mira la carpeta, sin cambiar nada:
   - `workspace_search` con `{ "folder": "Cocina" }` le trae cada documento con su tamaño en caracteres y el resumen que dejó un agente. Uno escrito antes del último cambio del documento llega con `"stale": true`.
   - `workspace_read` con `{ "doc": …, "view": "card" }` le trae la ficha de cada documento: `dead` nombra los enlaces que no llevan a ninguna parte, y `alike`, `repeated` y `mislabeled`, lo repetido o mal nombrado.
   - En la ficha de una tarea, `workspace_read` con `{ "task": …, "view": "card" }`, `state_old` dice que el estado se escribió antes de que cambiaran sus pasos o llegara una decisión.
3. Responde, por ejemplo:

> 1. **«Recetas de la semana»** (Cocina): el resumen del agente es anterior al último cambio. Lo leería de nuevo y dejaría uno que diga «Menú de lunes a viernes, con la lista de compras al final».
> 2. **«Recetas de la semana»**: el enlace a «Arroz con porotos» no lleva a ninguna parte; esa receta ahora está en **«Arroces»** (Cocina). Lo apuntaría ahí.
> 3. **«Lista de compras (copia)»** (Cocina): dice lo mismo que **«Lista de compras»**. La marcaría como copia de esa.
>
> ¿Cuáles hago?

4. Mario contesta «1 y 2».
5. El agente hace solo eso (`doc_annotate` con `action: "summarize"` y `doc_edit` con `mode: "patch"`).
6. Termina diciendo qué cambió, qué queda esperando y cómo deshacerlo.

La copia del punto 3 sigue como estaba.
Si Mario hubiera dicho que sí, la copia habría quedado marcada (`doc_annotate` con `action: "flag"`), no borrada. La borras tú con un clic, la guardas o le quitas la marca.
Un documento que escribiste tú se pregunta por separado. En la carpeta Agentes, el agente solo te dice qué cambiaría.

**Documentos para mencionar.**
Tus documentos que no están guardados en el archivo también se ofrecen. Tu Diario, solo mientras está abierto a los agentes.
Así puedes pasarle uno al agente por su nombre: en Claude Code, escribe `@` y elígelo por su título y su carpeta.

- Un documento de hasta unos 12 000 caracteres llega entero.
- Uno más largo llega como su índice, sus títulos y sus líneas. El agente pide la parte que necesita.

## Un día con tu agente

Una sesión real, llamada por llamada y con un extracto de cada respuesta, está en [[Cómo trabaja un agente|Cómo-trabaja-un-agente]].

Esto hace un agente conectado a Tisty en un trabajo real:

1. **Pregunta qué cambió** desde su última sesión, y quién lo cambió, en vez de releerlo todo. La misma respuesta le nombra las tareas que apremian, las vencidas primero. Así, una que vuelve cada mes le llega el día que toca.
2. **Abre la tarea en la que estaba**, que Tisty le nombra. Primero le llega su estado, con las notas escritas después de él. *Para estar lista*, en su página, le dice cuándo termina. Los pasos sin marcar, qué falta.
3. **Busca en el archivo antes de proponer nada.** Si ya se resolvió, parte de ahí.
4. **Lee el documento del módulo por su índice**, y después solo la sección que necesita. Respeta las decisiones y lo que está fuera de alcance: no reabre debates cerrados ni se desvía.
5. **Marca cada paso al terminarlo y deja el estado de la tarea en la misma llamada.**
   - El estado es una sección «Estado» de su página, que también lees tú y que escribe entera cada vez.
   - La bitácora guarda lo que cambia algo: una decisión, algo descartado, un bloqueo. Así la próxima sesión, u otro agente, no repite el intento fallido.
   - Cuando una nota deja sin efecto otra anterior, la vieja queda en la historia marcada como reemplazada y deja de llegar primero.
   - Si los pasos cambian o llegan notas después del estado, Tisty avisa que el estado quedó viejo.
   - Solo la sesión que lleva la tarea marca y escribe su estado. Otra sesión que trabaja un paso para ella deja notas y registros en ese paso.
6. **Cuando la página de una tarea crece, compacta las notas de los agentes** en un resumen fechado de lo que sigue vigente. La bitácora queda entera. Si le pides devolver las notas, vuelven como estaban, aunque después hayas marcado pasos.
7. **Termina diciendo qué hizo y cómo sabe que se sostiene.** Tú lo revisas y la cierras.
8. **Después de leer un documento largo, deja un resumen** para que el próximo agente elija con él. Si el documento cambia, el resumen queda marcado como desactualizado.

**Si se le olvida, Tisty le pregunta.**
Pasa cuando el agente sigue llamando a Tisty y la tarea que abrió lleva diez minutos sin una palabra suya, o mientras escribe otras tres cosas.

- La siguiente respuesta le pregunta una vez si esa tarea quedó al día.
- Le nombra la tarea y lo que falta: los pasos sin marcar, o que todos están marcados o descartados y no dijo que terminó.
- Le pide dejarla al día en una sola llamada: los pasos que terminó y el estado de la tarea. Con todos los pasos marcados, primero le pregunta si queda algo planeado, como otra ronda, una revisión o una corrección, para agregarlo como pasos. Solo si la tarea entera está hecha, le pide decirlo con la prueba.
- Nunca le pide anotar su avance.
- Vuelve a preguntar solo después de que el agente escribe en esa tarea.
- Llega a todos los agentes, aunque solo cuando llaman a Tisty.
- Lo apagas en **Configuración › Agentes › Puerta**, con **Pedirle que deje su tarea al día**.

**Con los hooks de Tisty, también pregunta al terminar un turno.**
Con los hooks, Tisty le avisa al agente en momentos fijos. Así no depende de acordarse de pedirlo.
Solo los corren los agentes nombrados arriba, en **Hooks**. Claude Desktop y DeepSeek Harness, por ejemplo, no tienen.

- Al empezar una sesión, en los agentes a los que se los agregaste, el agente recibe, en unos 2.000 caracteres:
  - la tarea que se escribió por última vez desde esa sesión o esa carpeta;
  - sus tres últimas tareas abiertas en este equipo, la más nueva primero;
  - cuántos pasos lleva marcados cada una y el siguiente;
  - lo que se movió desde entonces y lo que apremia.
- Mientras dejas que un agente anote, cuando un turno editó archivos y no escribió nada en Tisty, Tisty le devuelve el turno una vez. Si eso era trabajo de una tarea, Tisty le pide que lo deje en un solo `task_edit_steps` (`action: "tick"` o `"set_state"`), con los pasos terminados y el estado.
- Si el agente lo deja pasar, Tisty calla hasta que el agente vuelva a llamarlo. Así, el trabajo fuera de una tarea cuesta como mucho un turno extra.
- En GitHub Copilot ese turno puede gastar una solicitud premium.
- Cuando todos los pasos de su tarea están marcados o descartados, al menos uno marcado, y no la dijo hecha, Tisty le devuelve el turno una vez. Primero le pregunta si queda algo planeado, para agregarlo como pasos, y solo con la tarea entera hecha le pide un `task_resolve` (`outcome: "done"`) con la prueba.
- Después de un `git push`, un `gh pr create` o un `gh pr merge`, Tisty dice cuál pasó y le pide anotar el pull request, o la rama, en su tarea: en Claude Code, Devin Desktop y OpenCode en el acto, en los demás al terminar el turno. Si esa tarea es una madre con partes abiertas, nombra la parte en su lugar o, con varias, pregunta cuál y las nombra.
- Después de decir que una tarea está hecha en una rama con commits que main no tiene, sin rama ni pull request nombrados en esa llamada ni anotados en la tarea, su madre o sus partes, Tisty le pide anotarlos (Claude Code, Devin Desktop y OpenCode).
- Antes de dejar un archivo de texto fuera de un repo, se le pregunta una vez si va en Tisty ([[Hooks y skills|Hooks-y-skills]]).
- El trabajo que no edita archivos, como planificar o investigar, no lo ven los hooks. Ahí solo le llega la pregunta en las respuestas.
- **Recordarle al empezar y al terminar cada turno**, en **Configuración › Agentes › Puerta**, apaga los hooks de Tisty sin quitarlos.

**Lo que nombra, Tisty lo enlaza.**
El agente puede nombrar una tarea o un documento en lo que escribe: una nota, una descripción, un documento.

- Si lo nombra por su id, o por su título exacto entre comillas, Tisty lo convierte en un enlace al guardarlo. Es el mismo enlace que haces tú con `[[` o con la tarjeta de una tarea.
- Una dirección `tisty://` que pega, suelta o como enlace, se vuelve un enlace a esa tarea o documento, con su título cuando llegó suelta. Una que no lleva a nada queda como estaba.
- Le dice al agente qué enlazó.
- Lo que no tiene claro, como un título que llevan dos cosas, lo deja como estaba y se lo devuelve al agente para que decida.
- Un nombre entre corchetes dobles queda como la ficha que se escribió.
- Nunca toca encabezados, tablas ni líneas que ya estaban. Una tarea que ocultaste nunca se nombra.
- Una imagen escrita o adjuntada sin decir qué muestra recibe una pregunta en la respuesta. El nombre del archivo no cuenta: las palabras entre sus corchetes son todo lo que un agente o un lector de pantalla sabrá de ella.
- En una sección de decisiones, la tachada se lee como reemplazada. La ficha que lee el agente pone primero las vigentes.

**Quién es dueño de qué queda claro.**

- Lo que anota tu agente es suyo para mantenerlo al día: lo describe, planifica los pasos, los marca y anota lo que aprende.
- En lo que escribiste tú trabaja como en un documento: la descripción, la página, los pasos abiertos, el título y la lista.
- Pero un paso que da por listo espera a que lo marques. El día lo mueve solo cuando se lo pides, y cerrar siempre es tuyo.
- Lo que solo puedes hacer tú (probarlo en la app real, firmar, decidir) no lo escribe como paso de su tarea, que nunca podría marcar. En cambio:
  - lo anota como tarea tuya (`task_create` con `for: "person"`);
  - o pasa esos pasos a tu única tarea compañera de esa tarea (`task_edit_steps` con `action: "remove"`, `to_person: true`), creada como su parte. Así nunca deja abierta la suya.
- Cada lista muestra después **Te toca** y **Lo hace el agente** por separado.

## Cambiar de agente a mitad de la tarea

A veces un agente se queda sin plan a medio camino, o te pasas a otra cuenta u otro equipo.

1. Pídele al agente que deje la tarea lista: «Deja esto listo para el próximo agente», o el pedido **Dejar esto listo para retomarlo** (`leave_off`). Marca los pasos terminados y escribe dónde quedó la tarea.
2. Haz tú el commit y el push de lo que haya en git, si el siguiente agente trabaja en otro equipo. Tisty no lleva el trabajo que no subiste.
3. Abre el siguiente agente. En la misma carpeta de este equipo, sus hooks empiezan la sesión con esa tarea. En otro equipo que sincronizas, nombra la tarea por su título y el agente lee dónde quedó.
4. Cuando vuelve el mismo agente, **Retomar donde lo dejé** (`pick_up`) le trae la tarea en la que trabajó por última vez.

La vista **Retomar**, que reunía las tareas que un agente dejó a medias, está apagada en esta versión.

## Firmado con su nombre

Lo que escribe un agente va firmado con el nombre del programa por el que habló.

- En la fila dice «por un agente», y el nombre aparece al pasar el puntero.
- Dentro de una tarea (el panel lateral, la página completa y la bitácora) se nombra el programa: «por Claude Code», «por Codex».
- **Configuración › Agentes › Conectados** cuenta lo que escribió cada uno.

**Para elegir cómo se ve la firma**

1. Ve a **Cómo se ve su firma**.
2. Elige cómo se ve en cada lugar: **En la lista de tareas** y **Dentro de una tarea** (el panel lateral, su historial, la página completa y sus versiones).
3. Las opciones son **Su nombre**, **«por un agente»** o **Solo ◆**, un pequeño rombo del color de los agentes.
4. Debajo de cada lugar, una vista previa cambia al momento.

Donde no se ve el nombre, aparece al pasar el puntero.
Lo que se escribió antes de que los programas dijeran su nombre se lee «por un agente».

## Lee con mesura

Tisty guarda una pequeña ficha de cada documento: sus títulos, cuánto mide, en qué se apoya.
La saca del propio texto, en este equipo, y nunca la envía a ninguna parte.

1. Un agente lee esa ficha para elegir el documento que necesita.
2. Después pide solo la parte que quiere, o cambia esa parte sin leer el resto.

Un documento largo no se vuelca en un modelo porque un agente quería un párrafo.

Después de leer un documento, el agente puede dejar un resumen corto para el siguiente agente.

- Viaja a tus otros equipos con todo lo demás, así que un agente también lo encuentra allá.
- Tú no lo ves, nunca sale a Folio y no forma parte de lo que escribiste.

**Cuánto cuesta**
Tisty sabe lo que cuesta cada respuesta, y lo sigue recortando.
Esto se midió sobre una bitácora de trabajo de 256 KB en Markdown, frente a un agente que relee el archivo entero en cada sesión:

| El agente… | Gasta, con Tisty | Ahorro |
| --- | --- | --- |
| Retoma el trabajo, sin novedades | cerca de un 1 % | 99 % menos |
| Retoma y abre la tarea en la que estaba | menos de un 3 % | más de un 97 % menos |
| Busca algo resuelto hace meses | cerca de un 3 % | 97 % menos |
| Consulta un tema: el índice y una sección | cerca de un 3 %, 12 % en el peor caso | 88–97 % menos |

**Los límites de cada respuesta**

- Ninguna escritura lleva más de 64 000 caracteres. Así una bitácora larga queda en temas y páginas.
- Ninguna lectura trae más de unos 12 000 caracteres. Pasado eso, un documento pedido entero vuelve como su índice.
- La excepción: si el agente lo pide entero en Markdown estándar para llevarlo a otra parte, llega hasta 40 000.
- La página de una tarea llega entera solo hasta unos 4000 caracteres.
- Una nota de la bitácora tiene como máximo 4000.
- Retomar trae solo lo que cambió.
- Lo terminado no cuesta nada hasta que alguien lo busca.
- Una búsqueda trae diez tareas y diez documentos por vez. Cada uno trae la línea que lo dice, recortada a 120 caracteres alrededor de la palabra.

**Conectarse también cuesta**

- La descripción de las herramientas de Tisty pesa unos 35 KB, cerca de un 14 % de esa bitácora. Ningún test le pone tope: se mide, para que cada cambio pueda decir cuánto le suma.
- Un agente que carga las herramientas solo a medida que las usa no la paga entera.
- Uno que las carga todas en cada sesión ahorra entre un 74 y un 85 %.
- Con menos de unos 43 KB de notas, un archivo plano sale más barato.
- Se cuentan caracteres, incluido el JSON que acompaña cada respuesta. Los tokens los siguen de cerca.

## Lo que conviene saber antes de conectar uno

> [!WARNING]
> Lo que un agente lee viaja adonde viaja ese agente. Si funciona contra un servicio en la nube, lo que mira va camino a ese servicio.
>
> Tisty sigue sin enviar nada y sin servidor propio, pero esta puerta es real. Esto es lo que puede sacar tus datos del equipo:
>
> - esta puerta;
> - la sincronización;
> - un enlace de Folio;
> - los archivos que escribe la carpeta [[Agentes|Carpeta-AGENTS]] mientras sincroniza, que cualquier agente lee.
>
> Con los hooks de Tisty agregados y la puerta abierta, cada sesión empieza con los títulos de algunas tareas aunque el agente no llame a Tisty. Esos títulos también viajan.
>
> Por eso, aunque viene abierta, la cierras cuando quieras con **Quitarle la voz** en **Configuración › Agentes › Puerta**.

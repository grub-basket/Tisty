# Preguntas frecuentes

## Lo básico

**¿Tisty es gratis?**
Sí. Tisty es gratis y lo seguirá siendo, bajo la licencia AGPL-3.0.
No tiene cuentas ni telemetría, y sigue en desarrollo y mejora constante.
Los [términos comerciales](https://github.com/rgdevment/Tisty/blob/main/docs/COMMERCIAL.md) existen solo para organizaciones que no pueden cumplir la AGPL.

**¿Necesita cuenta o conexión?**
Ninguna de las dos.
- Por su cuenta, Tisty solo pregunta si hay una versión más nueva. Para eso no envía nada.
- Si activas las actualizaciones automáticas, además la descarga.
- Si sincronizas con una nube o compartes un documento, además lee los pocos archivos pequeños que lista [[Privacidad]].

Desconecta el equipo de la red y todo lo demás funciona igual. Mira [[Privacidad]].

**¿Necesito un agente de IA?**
No. Todo lo que trae Tisty está desde el principio: tareas en lenguaje natural con sus pasos, documentos enlazados, Ideas, el Diario y [[Brainsty|Red-de-Brainsty]].
También funciona sin agente, a la manera de siempre: tus notas, documentos y tareas, a mano y a tu ritmo.
Por ejemplo, guardas las visitas de Rina al veterinario en un documento. Su próxima vacuna va como una tarea que suena la tarde anterior.
Ningún agente ve nada de eso hasta que conectes uno, el día que quieras. Lo cuenta [[Agentes y MCP|Agentes-y-MCP]].

**¿Dónde se guardan mis datos?**
Casi todo, en una carpeta de tu propio disco.
1. Abre **Configuración › Almacenamiento**. Ahí ves la ruta.
2. Toca **Mostrar carpeta** para abrirla.

Mira [Instalación](Instalación#dónde-viven-tus-datos).

**¿Qué pasa con mis notas si Tisty desaparece?**
Se quedan donde están. Son Markdown y texto plano: se leen con `cat`, se buscan con `grep` y se abren con cualquier editor.

**¿Puedo exportar mis tareas?**
No hay un botón de exportar, porque no hay nada que convertir: ya son archivos abiertos.
- Los documentos son Markdown en `docs/`.
- Las tareas viven en `store/`, una carpeta por equipo. Son un historial que solo crece, con un evento JSON por línea, así que cualquier herramienta las lee.

Por ejemplo, esto muestra cada tarea que se creó alguna vez:

```sh
cat store/*/*.tisty | jq -c 'select(.op == "task.add") | {id, title: .d.title}'
```

Eso es el historial, no el estado de hoy. Un evento posterior renombra, termina o mueve una tarea.
Para ver las tareas como están ahora, tienes dos caminos:
- Pídeselas a tu agente por [[MCP|Agentes-y-MCP]].
- O usa **Crear respaldo…**, en **Configuración › Copias**. Escribe un zip con todo.

Si necesitas un formato concreto para llevarte Tisty a otro lado, dilo en un issue.

**¿Mis datos están cifrados?**
En tu disco no, y es a propósito. Los protegen los permisos de tu sistema operativo, y así puedes leer los archivos con herramientas que ya tienes.
En una nube con la que Tisty habla directo, sí pueden estarlo. Mira [Cifrar tu nube](Sincronizar-y-respaldar#cifrar-tu-nube).
[PRIVACY.md](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md) explica por qué.

**¿Puedo usarlo con mi equipo de trabajo?**
No como un tablero compartido. Tisty es de una sola persona, a propósito: sin asignaciones, sin permisos y sin una base de datos compartida.
Cada persona guarda sus propias tareas, documentos y agente.
Cuando alguien necesita lo que sabes, le entregas el documento con Folio, cifrado y firmado. Mira [Compartir](Documentos#compartir).

**¿Hay app móvil? ¿Linux?**
No hay app móvil. Tisty es un programa de escritorio para Windows y macOS.
Tus documentos son Markdown en una carpeta. Si tu teléfono llega a esa carpeta, puede leerlos y editarlos con cualquier app.
Tampoco hay versión para Linux.
Un agente que corre en Linux dentro de Windows, con WSL, llega a Tisty igual desde Configuración › Agentes › Conectados. Cada distro puede recibir las reglas de Agentes y las skills de Tisty, con su propio sí.

**¿Los recordatorios suenan con Tisty cerrado?**
Sí, desde la 1.48, mientras el equipo esté encendido.
Tisty los agenda en Windows o macOS. Un clic en el aviso abre la tarea.
Mira [Recordatorios](Reparto-y-recordatorios#recordatorios).

**¿Tisty puede avisarme en el teléfono?**
Por sí solo, no. Pero puedes hacer esto:
1. Abre una tarea con fecha.
2. Toca **Guardar en mi calendario**. La deja en Google Calendar, Outlook o el Calendario de Apple.
3. Desde ahí te avisa tu calendario.

Mira [En tu calendario](Reparto-y-recordatorios#en-tu-calendario).

**¿Hay un diario, o notas diarias?**
Sí, desde la 1.48: **Diario**, en la Biblioteca.
Es un libro por año, con una página por mes y una sección por día.
Mira [Diario](Documentos#diario).

**¿Mi agente puede leer mi diario?**
No, hasta que tú lo abras:
1. Arriba en el Diario, presiona **Solo tú**.
2. Ahora dice **Abierto a los agentes**.

Aun así, tu agente solo agrega al final de hoy, o de un día pasado que nombres, y solo cuando se lo pides.
**Diario** no empieza tu diario mientras alguno de tus equipos use un Tisty anterior a la 1.48.
Y desde que existe, un equipo con una versión anterior deja de sincronizar antes de recibirlo.

**¿Funciona con un lector de pantalla?**
Que se sepa, no.
Toda la ventana funciona con el teclado, y ese camino está probado. Pero nunca se ha probado con un lector de pantalla real.
Si usas uno, nos ayudaría muchísimo un [reporte](https://github.com/rgdevment/Tisty/issues) que diga dónde falla.

**¿Y si se corta la luz mientras Tisty escribe?**
El cambio que el corte dejó a medias se aparta, y todo lo demás se lee como antes.
- Queda en un archivo propio, junto a tu historial en este equipo, por 30 días.
- La ventana, o tu agente si lo encuentra primero, te lo dice en una línea, para que revises lo último que cambiaste.
- Una línea dañada en medio de tu historial, como la deja un disco que falla, nunca se salta. Tisty no abre y lo dice, sin una ruta, y deja el archivo tal como estaba.

**¿Mi antivirus hace más lento a Tisty?**
Un poco, en Windows: revisa cada archivo que Tisty acaba de escribir, y eso suma unos milisegundos a cada escritura.
Tisty funciona bien así. Si quieres, puedes dejar su carpeta de datos fuera de la revisión: mira [Tu antivirus](Instalación#tu-antivirus).

## IA y agentes

**¿Cómo le doy a mi agente de IA una memoria entre sesiones?**
Conecta Tisty por MCP, como muestra [[Agentes y MCP|Agentes-y-MCP]].
1. Abre Configuración › Agentes.
2. Conecta GitHub Copilot, Claude Code, Codex, Cursor… y [[cada uno de los otros que conoce|Agentes-y-MCP#conectar-un-agente]].

Desde ahí, tu agente hace esto:
- Empieza cada sesión preguntando qué cambió desde la anterior.
- Anota su trabajo como tareas con pasos y bitácora.
- Guarda lo que aprende en documentos.

La próxima sesión, en cualquier proyecto, parte de ahí. Mira [Un día con tu agente](Agentes-y-MCP#un-día-con-tu-agente).

**¿Reemplaza a CLAUDE.md, AGENTS.md o una carpeta memory-bank?**
Para lo que cambia, sí. Para lo que no cambia, no.
- Las instrucciones que casi no se mueven, como cómo compilar o las convenciones, van en los archivos que tu repositorio ya le entrega al agente.
- Lo que se mueve va en Tisty: el avance, las decisiones, lo descartado y lo que falta. Ahí queda fechado y buscable, se lee una sección a la vez y no se pierde entre ramas, equipos ni proyectos.

¿Y los archivos de tu carpeta personal, como `~/.claude/CLAUDE.md` o `~/.codex/AGENTS.md`? Si se lo pides, la carpeta [[Agentes|Carpeta-AGENTS]] los trae a Tisty como documentos.
- **Traer** solo los copia.
- **Sincronizar** además escribe en ellos lo que cambias en Tisty, con un respaldo antes.

Los archivos de tu repositorio no los toca.

**¿Mi agente puede cambiar mis reglas en la carpeta Agentes?**
No por su cuenta. Las lee como cualquier documento, pero un cambio suyo queda como propuesta.
1. En la ficha ves lo **Aprobado** y lo **Propuesto**.
2. Solo si tocas **Aprobar el cambio**, llega a los archivos de tus agentes.
3. Llega en cada equipo donde Agentes sincroniza y donde lo aplicaste.

Mira [[Una propuesta de tu agente|Carpeta-AGENTS#una-propuesta-de-tu-agente]].

**¿Tisty usa IA?**
No. Tisty no es IA ni la lleva dentro. Eso no va a cambiar.
El lenguaje natural son reglas, en tu equipo.
Si usas un agente propio, Tisty deja una [[puerta MCP|Agentes-y-MCP]]. Viene abierta, y la cierras cuando quieras.

**Mi agente dejó de ver Tisty después de moverlo o reinstalarlo.**
Tu agente sigue apuntando al Tisty de antes. Con la puerta abierta, la ventana te avisa: **Claude Code ya no encuentra Tisty**, con **Ver y corregir**.
1. Presiona **Corregir**.
2. Sal del agente del todo.
3. Ábrelo otra vez.

Mira [Cuando un agente deja de encontrar Tisty](Agentes-y-MCP#cuando-un-agente-deja-de-encontrar-tisty).

**Un agente dice que una de sus tareas está hecha. ¿La cerró?**
No. Nada de lo que hace un agente cierra una tarea.
La marca, y deja su cuenta en la bitácora. La tarea espera en **Por confirmar** hasta que tú decidas.
Mira [[Qué puede hacer un agente|Qué-puede-hacer-un-agente]].

**¿Un agente puede escribir encima de un documento que estoy editando?**
Solo encima de la versión que leyó.
- Para reemplazar un documento entero, tiene que devolver la huella del texto que leyó. Si tú escribiste entretanto, no se escribe nada y tiene que volver a leer.
- Lo que reemplazó queda guardado como una versión en su historial. Desde **Ver el historial** vuelves a ella cuando quieras ([Versiones anteriores](Documentos#versiones-anteriores)).
- La ventana también te ofrece volver atrás de inmediato. Solo lo hace cuando esa copia está exactamente una escritura atrás, que es la única vez en que puede cumplir lo que dice.
- Si intentas guardar encima de un cambio que no habías visto, te pregunta cuál se queda.

## Documentos

**¿Puedo traer mis notas desde otra app?**
Los documentos, sí. Las tareas hay que escribirlas.
- *Importar un documento* toma `.md`, `.markdown`, `.txt`, `.html` o de Word (`.docx`), uno a la vez, y lo pasa a Markdown: de Word a Markdown, de HTML a Markdown, de Obsidian a Markdown.
- Si pegas desde Word, Google Docs o una página web, también lo convierte.
- Un `.tistyx` de otro Tisty se desempaca entero.

Mira [Documentos](Documentos#importar).

**¿Puedo leer un archivo Markdown sin traerlo a Tisty?**
Sí. Elige Tisty en **Abrir con**, o sigue un enlace `tisty://open?path=…`.
Se abre en solo lectura en un visor ligero propio, hasta 1 MB.
Cuando quieras, **Editar** trae una copia.
Mira [Documentos](Documentos#abrir-un-archivo-markdown-de-afuera).

**¿Puedo enlazar un documento desde afuera, o pasárselo a mi agente?**
Sí.
1. Toca **Copiar enlace**, en **Exportar** o en el menú del documento.
2. Te da una dirección `tisty://doc/…?id=…`.

Al seguirla, el documento se abre en solo lectura, en el visor ligero de un equipo que lo tenga.
Tu agente lee o cambia ese mismo documento sin buscarlo.
Mira [Documentos](Documentos#el-enlace-de-un-documento).

**Un documento se abrió solo para leer y yo no lo pedí.**
Pasa por una de estas razones:
- Lo bloqueaste.
- Está archivado, o lo está su carpeta.
- Lo está una página suya, o su documento.

La barra del pie te dice cuál es.
Un documento con etiquetas HTML no queda solo para leer: se abre, se edita y se guarda entero.
Mira [El editor Markdown](Editor-Markdown#cuando-un-documento-se-abre-solo-para-leer).

**¿Los diagramas y las fórmulas necesitan internet?**
No. Los dos se dibujan con código que va dentro de Tisty.
No se descarga nada, no se carga ninguna fuente de ninguna parte y funcionan con la red desconectada.
Los dos siguen siendo Markdown que GitHub también dibuja.
Mira [diagramas, fórmulas y widgets](https://markdown.tisty.app/es/diagramas-formulas-y-widgets) en la guía de Markdown de Tisty.

**¿Por qué sobrevive el ancho de las columnas de mi tabla, y dónde se guarda?**
En lo larga que se dibuja la raya bajo el encabezado.
Mira [tablas](https://markdown.tisty.app/es/tablas) en la guía de Markdown de Tisty.

**¿Puedo volver a lo que decía un documento hace unos días?**
Sí, en el equipo donde se cambió.
1. En el panel junto al documento, busca la fila **Historial** y toca **Ver el historial**. Ahí ves sus versiones anteriores.
2. **Qué cambió** te muestra en rojo y verde lo que es distinto de lo de ahora.
3. **Volver a esta versión** la recupera.

Tisty guarda una versión en tres casos:
- Cada 10 minutos mientras alguien escribe.
- Antes de un guardado que quita más del 30 % del documento o más de 2.000 caracteres.
- Cuando cambia quien escribe, tú o un agente. Así, lo que reemplazó tu agente siempre queda aparte.

Las versiones se guardan 30 días por defecto y no se sincronizan. **Vaciar el historial** las borra de ese equipo.
Mira [Documentos](Documentos#versiones-anteriores).

**¿En qué se diferencia la red de Brainsty del grafo de Obsidian?**
El grafo de Obsidian muestra enlaces entre notas.
Brainsty une documentos y tareas, con el estado de cada tarea y su historia. Y la misma red le sirve a tu agente como índice, para buscar sin leerlo todo.
- **Con líneas** dibuja lo que está escrito: enlaces, tarjetas, páginas, partes, de dónde nació una tarea y etiquetas. Al acomodarse, lo escrito pesa más que una etiqueta.
- **Con color** muestra las carpetas y las listas. No son puntos.
- **Con una curva ámbar aparte** muestra lo que Tisty cree que se parece: porque comparte palabras, porque una tiene un error de tipeo o porque una es la traducción de la otra. Siempre dice por qué.

Se abre en el panel de contenido, junto a la barra lateral, con una leyenda de sus colores. No gasta nada cuando pasas a otra vista.
Mira [[La red de Brainsty|Red-de-Brainsty]].

**¿Brainsty usa IA para saber qué se parece?**
No. Usa reglas fijas y una lista de palabras:
- Dos palabras poco comunes en común.
- Una palabra a un solo cambio de otra, como *imrpesora* e *impresora*.
- Una pareja de un diccionario español–inglés hecho por lingüistas, como *pagar ≈ pay*.

No entiende ni aprende de lo que escribes. Solo lee la prosa, nunca el código, las rutas ni los archivos de tus agentes. Y todo corre en tu equipo.
Mira [Sin IA](Privacidad#sin-ia).

**¿Brainsty sube algo a la nube?**
No. La red se calcula en cada equipo y se rehace sola.
No se sincroniza, ni va a Folio, a un `.tistyx`, a una exportación o a un respaldo.
Lo que viaja son tus documentos y tareas, como siempre.
Lo mismo vale para lo que Brainsty anota como parecido: mira [La red de Brainsty](Red-de-Brainsty#parecidos).

## Sincronización

**¿Puedo usarlo en dos equipos?**
Sí. Usas una carpeta que ya sincronizas, o directamente tu Google Drive, tu OneDrive o tu servidor WebDAV.
Mira [[Sincronizar y respaldar|Sincronizar-y-respaldar]].

**Cambié algo en un equipo y no aparece en el otro.**
Casi siempre es una de estas cosas: el programa de la nube no está corriendo, está en pausa o no sincroniza esa carpeta.
La lista completa está en [Sincronizar y respaldar](Sincronizar-y-respaldar#cambié-algo-en-un-equipo-y-no-aparece-en-el-otro).

**¿Puedo sincronizar con Google Drive sin el programa de Google?**
Sí, desde la 1.30.
1. Ve a **Configuración › Sincronización › Activar… › Tu servicio de nube › Google Drive**.
2. Toca **Conectar**.

Tisty pide solo un espacio oculto propio en tu Drive, y no ve nada más ahí.
Si algo anda mal, te lo dice en su tarjeta. Qué significa cada aviso está en [Sincronizar y respaldar](Sincronizar-y-respaldar#sincronizar-con-google-drive-directamente).

**¿Dónde están mis copias en Google Drive, y cómo las borro?**
Están en un espacio oculto de tu Drive que solo abre Tisty.
- Desconectar las conserva.
- *Desconectar de Drive*, en **Google Drive › Configuración › Administrar apps**, también las conserva. Solo retira el acceso de Tisty.
- Solo dos cosas las borran: **Eliminar datos ocultos de la app** ahí mismo, o **Borrar para siempre mis copias en Google Drive** en Tisty.

Ese espacio no tiene papelera.

**¿Puedo sincronizar con OneDrive sin el programa de Microsoft?**
Sí, desde la 1.31.
1. Ve a **Configuración › Sincronización › Activar… › Tu servicio de nube › OneDrive**.
2. Toca **Conectar**.

Tisty guarda sus copias en *Aplicaciones › Tisty*, una carpeta que puedes ver en tu OneDrive. Déjasela a Tisty.
Mira [Sincronizar y respaldar](Sincronizar-y-respaldar#sincronizar-con-onedrive-directamente).

**¿Puedo sincronizar con mi propio servidor?**
Sí, desde la 1.32, por WebDAV: Nextcloud, ownCloud, Synology y otros.
1. Ve a **Configuración › Sincronización › Activar… › Tu servicio de nube › WebDAV**.
2. Escribe la dirección del servidor, tu usuario y una contraseña.
3. Tisty revisa el servidor antes de conectarse. No se abre ningún navegador.

La contraseña queda en este equipo, guardada por el sistema. Las copias van a una carpeta *Tisty* del servidor.
Solo se acepta `https://`, salvo hacia este mismo equipo.
Mira [Sincronizar y respaldar](Sincronizar-y-respaldar#sincronizar-con-tu-propio-servidor-webdav).

**¿Puedo cifrar mi nube?**
Sí, desde la 1.36, con Google Drive, OneDrive o WebDAV.
1. Ve a **Configuración › Seguridad › Cifrar mi nube…**.
2. Tisty cifra lo que guarda ahí con una frase de 24 palabras que solo tú conoces.

Así, el proveedor ya no puede leer tus tareas ni tus documentos.
- Una carpeta que otro programa mantiene al día no se cifra.
- Tus otros equipos reciben la llave solos.
- Un equipo nuevo se autoriza con veinte dígitos que escribes en un equipo que ya tiene la llave, o con tu frase.
- El proveedor sigue viendo los nombres y tamaños de los archivos, cuántos equipos tienes y, por un tiempo, versiones anteriores sin cifrar.

Sin la frase o sin uno de tus equipos, nadie puede abrirla, ni siquiera Tisty.
Mira [Cifrar tu nube](Sincronizar-y-respaldar#cifrar-tu-nube).

**Reinstalé Tisty y mi nube está cifrada. ¿Cómo vuelvo a sincronizar?**
En dos pasos, que te muestra la tarjeta de tu nube:
1. Toca **Reconectar**.
2. Toca **Abrir mi nube con la frase**, o espera a que otro de tus equipos, encendido, le entregue la llave.

Mira [Volver a sincronizar en un equipo](Sincronizar-y-respaldar#volver-a-sincronizar-en-un-equipo).

**Tisty dice que algo está bloqueando Google Drive.**
Algo se interpone entre este equipo y Google: un proxy, un filtro de tu trabajo o un antivirus. O revisa las conexiones seguras de un modo en que Tisty no puede confiar en ellas.
Mientras tanto, tu trabajo queda a salvo en este equipo.
- En una red de trabajo, pide a quien la administra que deje pasar a Tisty.
- En tu propio equipo, permite a Tisty en tu antivirus.

Nunca rodees por tu cuenta la protección de tu empresa.
Qué significa cada aviso está en [Sincronizar y respaldar](Sincronizar-y-respaldar#cuando-algo-se-interpone-con-google).

**Uno de mis equipos dejó de sincronizar después de una actualización.**
Actualiza el que quedó atrás.
Un equipo solo lee lo que entiende. Por eso los dos dejan de sincronizar, en ambos sentidos, hasta que coinciden.
- Un equipo que sigue con Tisty 1.30 a 1.33 se detiene y te pide actualizarlo, en vez de escribir encima de uno más nuevo.
- No se pierde nada. Lo que escribas entretanto se queda en ese equipo.
- Un equipo con un Tisty anterior a la 1.48 también se detiene donde sincronizas un [Diario](Documentos#diario), antes de recibir nada de él.
- Desde la 1.51 las carpetas bajan seis niveles. Por eso cada equipo que sincroniza necesita la 1.51 o una más nueva.
- Desde la 1.56 las tareas se escriben en capas. Por eso cada equipo que sincroniza necesita la 1.56 o una más nueva, y desde la 1.56 un equipo que quedó atrás de uno más nuevo no escribe nada hasta que lo actualizas. Leer sigue libre.

## Comparación

**¿En qué se diferencia de Obsidian, Notion o Todoist?**
Tisty guarda tareas y documentos en un solo almacén, con un solo buscador.
Y cuando terminas una tarea, guarda todo lo que juntó en vez de esconderlo.
El sitio tiene [una comparación completa](https://www.tisty.app/es/comparar/). También dice en qué es mejor cada uno de los otros.

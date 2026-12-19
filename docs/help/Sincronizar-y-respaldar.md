# Sincronizar y respaldar

Tisty trabaja siempre en este equipo. ¿Quieres tu trabajo también en otro? Dile dónde dejar las copias. Del resto se encarga solo.

No hay nada por medio: ni cuenta, ni servidor, ni servicio de nadie.

Si no sincronizas nada, sincronizar no abre ninguna conexión. Las pocas otras peticiones que hace Tisty están en [[Privacidad]].

## Elegir la carpeta

Tisty te ofrece dos caminos:

- **Google Drive, OneDrive, iCloud y Dropbox**, y en Windows también **Proton Drive, Tresorit, Filen, pCloud, Sync.com, Syncthing y Resilio Sync**: los que encuentre instalados, con la carpeta ya resuelta. Tresorit, Filen y pCloud se encuentran por la letra de unidad que monta su propio programa, así que esa unidad tiene que estar conectada. Syncthing y Resilio Sync se ofrecen cuando mantienen una sola carpeta al día con otro dispositivo; si tienen varias, elige la tuya con **cualquier otra carpeta**.
- **cualquier otra carpeta** que alcancen los dos equipos: un NAS, Syncthing, un disco externo que conectas los viernes.

> [!IMPORTANT]
> Quien sube y baja esa carpeta es **el programa de tu proveedor**, no Tisty. Si no está en marcha, tu trabajo espera en la carpeta hasta que lo esté. Sincronizar te da redundancia, no vuelta atrás en el tiempo: si borras una tarea, el borrado también viaja.

**Para ver si funciona**

En **Configuración › Sincronización** está **Sincronizar ahora**. Te dice a qué hora corrió y si llegó algo o quedó escrito en la carpeta.

**Sin ningún programa por medio**

Tres servicios se pueden conectar directo, sin ningún programa suyo en el equipo:

- Google Drive: mira [Sincronizar con Google Drive directamente](#sincronizar-con-google-drive-directamente).
- OneDrive, desde la 1.31: mira [Sincronizar con OneDrive directamente](#sincronizar-con-onedrive-directamente).
- Un servidor WebDAV tuyo, desde la 1.32: mira [Sincronizar con tu propio servidor WebDAV](#sincronizar-con-tu-propio-servidor-webdav).

Lo que Tisty guarda en cualquiera de esos tres también se puede cifrar: mira [Cifrar tu nube](#cifrar-tu-nube).

**Si un equipo deja una carpeta**

Escribe en ella una nota corta, `README - Tisty.txt`. Dice adónde se fueron sus copias y cómo volver. La quita cuando vuelve a elegir esa carpeta.

## Un lugar que ya guarda un Tisty

Abres Tisty en otro equipo y eliges una carpeta, o tu Google Drive, que ya guarda un Tisty. Lo que pasa depende de lo que haya en este equipo.

**Si este equipo está vacío**

Vacío quiere decir que todavía no guarda nada tuyo: solo la guía y las listas iniciales que Tisty pone la primera vez que se abre.

1. **Un equipo nuevo se une sin preguntar.** Tisty toma lo que ya guarda la carpeta o tu Google Drive. Si ya escribiste aquí tu frase de 24 palabras y la carpeta guarda el Tisty de otra persona, no toma nada solo: te pregunta (mira más abajo).
2. Antes guarda en un respaldo lo que tenía este equipo, dentro de la carpeta privada de Tisty.
3. Ves **«Trayendo tu Tisty desde …»**, con el nombre de la carpeta o de Google Drive, una barra en movimiento y los conteos a medida que llegan las cosas.
4. Llega primero la historia, con tus tareas. Después, los documentos. Al final, los adjuntos.

Mientras más guarda el lugar, más tarda esta primera vuelta.

No tienes que esperar: **Seguir trabajando mientras llega** te deja entrar a Tisty mientras la ronda sigue. El pie de la barra lateral sigue contando lo que llega.

Si cierras Tisty, sigue donde quedó la próxima vez.

**Si algo falla**

- Una ronda fallida suelta no te detiene: entras igual y las rondas siguientes lo siguen intentando.
- Solo cuando sigue fallando, Tisty se detiene a decir qué se interpone, con **Entrar de todos modos**.
- Si entraste antes de que terminara y la ronda no pudo terminar, el pie de la barra lateral dice por qué.

**Si este equipo ya tiene algo tuyo**

Algo tuyo es una tarea, un documento, una lista tuya o un cambio en la guía.

1. Tisty no toma nada solo. Te pregunta, nombrando el lugar:
   - **Fusionar las dos**
   - **Conservar esta máquina**
   - **Quedarme con lo de la carpeta** (con Google Drive, **Quedarme con lo de Google Drive**)
2. Elijas lo que elijas, antes se escribe un respaldo.
3. Si hay una sincronización en curso, tu elección espera a que termine.

**Si el lugar es de otra persona**

Un Tisty es siempre de una sola persona.

- Si ya escribiste aquí tu frase de 24 palabras y la carpeta guarda el Tisty de otra persona, Tisty no toma nada solo: te pregunta.
- Si lo que guarda el lugar responde a la frase de otra persona, **Fusionar las dos** no aparece.

**Si tu nube está cifrada**

Antes hay que autorizar al equipo nuevo: mira [Tus otros equipos](#tus-otros-equipos).

## Confirmar tus equipos

**Cada equipo firma lo que escribe.**

- Uno que ya conocías se reconoce solo cuando se actualiza.
- Uno nuevo (recién instalado o reinstalado) espera a que confirmes que es tuyo.

**Para confirmar uno nuevo**

1. Aparece un aviso en la barra lateral con el nombre de ese equipo. **Confirmar…** te muestra su código de veinte números.
2. En ese equipo, abre **Configuración › Seguridad**, en **Tus equipos**. **Mostrar en grande** deja el código fácil de leer desde lejos.
3. ¿Los códigos coinciden? **Sí, es el mismo** lo deja pasar y trae lo que escribió. Si no, **No coincide** lo deja fuera.

Se hace una vez en cada uno de tus otros equipos.

- Hasta entonces, no entra nada de lo que ese equipo escribe.
- Desde entonces, lo que no responda a su clave se rechaza, y Tisty te lo dice.

**Cambiar nombre**, en ese mismo lugar, elige cómo ven este equipo los demás. Si lo dejas vacío, vuelve al nombre del sistema.

## Cuando dos equipos escriben el mismo documento

Tisty une los cambios **bloque a bloque**.

Editas la introducción en un equipo. Alguien edita el párrafo final en el otro. Los dos cambios llegan sin preguntarte nada.

Solo un choque real se vuelve pregunta. La ventana te muestra las dos versiones una junto a otra, y te quedas con **Esta**, **La otra** o **Las dos**.

**Las versiones anteriores no viajan**

Las [versiones anteriores](Documentos#versiones-anteriores) de un documento se quedan en cada equipo:

- Cada equipo guarda lo que se reemplazó en él, también lo que reemplazó un cambio llegado de otro equipo.
- Cada uno las poda por su cuenta.
- Un equipo nuevo empieza sin ellas, aunque reciba todos tus documentos.

Por ejemplo:

1. Escribes «Paseos de Rina» en el Portátil de Mario en la mañana.
2. Lo corriges en la tarde, con tu escritorio apagado.
3. El texto de la mañana nunca llegó al escritorio. Ahí la lista lo muestra como **No está en este equipo; lo guarda Portátil de Mario**.
4. Se lee y se recupera en el portátil.

## El trabajo de un agente llega a tus otros equipos

Mientras Tisty está abierto, aunque esté en la bandeja, lo que un agente escribe en Tisty se sincroniza en pocos segundos. No espera la siguiente ronda.

- Si Tisty no está abierto, no viaja nada.
- Antes de dejar un equipo a mitad de una tarea, pídele a tu agente que deje la tarea lista y deja que Tisty sincronice antes de cerrarlo. Más en [Cambiar de agente a mitad de la tarea](Agentes-y-MCP#cambiar-de-agente-a-mitad-de-la-tarea).
- El código que no hayas commiteado y subido se queda en ese equipo.

## Adjuntos grandes

Por defecto, cada equipo lleva todos los adjuntos. Así cualquiera abre cualquier cosa sin red.

Para archivos de más de **25 MB**, **Configuración › Almacenamiento › Dónde se quedan los adjuntos grandes** ofrece otras dos formas:

- guardar solo lo que adjuntó este equipo y traer el resto cuando lo abres;
- dejarlos en la carpeta compartida y en ningún otro lugar.

Una copia local solo se suelta después de comprobar que la de la carpeta compartida tiene el mismo hash. Si la carpeta no está disponible, Tisty lo dice claramente.

## Respaldos

**Respalda a mano, sincronices o no**: una carpeta compartida no es un respaldo.

**Para crear un respaldo**

1. Abre **Configuración › Copias**.
2. Presiona **Crear respaldo…**. Escribe un zip con toda tu historia.
3. Guárdalo donde quieras.

**Para restaurarlo**

1. En la **Zona delicada** de esa misma página, presiona **Restaurar desde un archivo…**.
2. Antes de restaurar, te muestra lo que se pierde.
3. No sigue hasta que marcas **Entiendo que no se puede deshacer**.

**Lo que no entra en un respaldo**

Lo que anota el [Relevo entre tus equipos](Agentes-y-MCP) nunca entra en un respaldo, y restaurar uno no lo trae de vuelta. Antes de restaurar, este equipo vacía su archivo del relevo y sincroniza, para que no quede el archivo viejo.

**Las versiones anteriores sí van**

El zip lleva también las [versiones anteriores](Documentos#versiones-anteriores) de tus documentos que guarda este equipo. Es la única forma de llevarlas a otra máquina.

Restaurarlo cambia las de este equipo por las que trae, y su plazo de días vuelve a contar desde ese día.

## Sincronizar con Google Drive directamente

Desde la 1.30, Tisty puede sincronizar con tu propio Google Drive sin el programa de escritorio de Google.

Aquí es Tisty quien habla con Drive. Por eso, a diferencia de una carpeta, sabe cuándo algo anda mal y lo dice en la tarjeta de Google Drive, en **Configuración › Sincronización**.

Diga lo que diga la tarjeta, lo que escribes está a salvo en este equipo y sube en cuanto desaparece la causa.

### Conectarlo

1. Ve a **Configuración › Sincronización › Activar… › Tu servicio de nube › Google Drive › Conectar.**
2. Tu navegador se abre en la página de Google. Entra en tu cuenta y permite que Tisty guarde ahí sus copias.
3. Presiona **Empezar a subir**. La primera vez sube todo lo que tienes. Si cierras Tisty o se corta la red, sigue donde quedó.
4. Haz lo mismo en tu otro equipo, con la misma cuenta de Google.

Tisty pide solo un espacio oculto propio en tu Drive. Así que no puede ver nada más ahí, y sus copias no aparecen entre tus archivos.

**Si tu Drive ya tiene tu Tisty**

- En un equipo que todavía no guarda nada tuyo, la tarjeta dice **«Tu Google Drive ya tiene tu Tisty»** y el botón dice **Sincronizar**. No hay nada que subir primero: Tisty trae a este equipo lo que hay ahí.
- Un equipo que ya guarda trabajo propio primero te pregunta (mira [Un lugar que ya guarda un Tisty](#un-lugar-que-ya-guarda-un-tisty)).

**Si la ronda tarda**

Una ronda de sincronización que pasa del minuto dice en el botón **Sincronizar ahora** cuánto lleva: **Sincronizando desde hace 3 min…**. Así una primera vuelta larga nunca parece congelada.

**Solo desde la ventana**

Solo se puede conectar desde la ventana. Los agentes nunca tocan la red. Y una copia de Tisty compilada sin las credenciales de Google del proyecto no ofrece la nube.

**La revisión antes de conectar**

Antes de que entres en tu cuenta, y antes de que empiece un movimiento a Drive, Tisty revisa que Google responda.

- Si un proxy, un filtro de tu trabajo o un antivirus se interpone, si revisa las conexiones seguras, o si Google tiene problemas, Tisty te lo dice ahí en rojo, con palabras simples y con **Revisar de nuevo**.
- Si Google solo tardó en responder, te lo dice en gris, y que puedes conectarte igual.

Nunca te impide conectar, nunca rodea un proxy y nunca corre en una ronda de sincronización.

Si te interesa el detalle: es una petición a `www.googleapis.com` sin nada tuyo, que se abandona a los 10 segundos.

### Lo que viaja y lo que se queda

**Lo que sube**

- Tu historia, tus documentos y su configuración.
- Si usaste el [Relevo entre tus equipos](Agentes-y-MCP) en una versión anterior y enviaste un proyecto, también un archivo pequeño por equipo, con la rama y las cifras de git que dejaron sus agentes. Queda ahí sin leerse, porque el Relevo está apagado en esta versión. Tu nube puede guardar versiones anteriores de ese archivo.

**Los adjuntos**

- Se quedan en el equipo donde se agregaron. En otro, cada uno baja la primera vez que lo abres ahí.
- **Liberar espacio**, en Configuración › Almacenamiento, suelta los adjuntos que no abres hace tiempo. La próxima vez que abras uno, vuelve a bajar.
- Tienen un tope de 650 MB, en una tarea o en un documento, igual que con una carpeta. Y nada de más de 750 MB se trae desde la nube.

### Lo que dice la tarjeta

- **«Google ya no deja entrar a Tisty»**: se quitó el permiso, desde tu cuenta de Google o con **Quitar el acceso de Tisty en todos tus equipos**, venció o se perdió al reinstalar Tisty.
  - Presiona **Reconectar** y vuelve a entrar. Mientras tanto, todo queda a salvo en este equipo. Al terminar, Tisty sincroniza solo.
  - Si además tu nube está cifrada, la tarjeta te muestra los pasos: [Volver a sincronizar en un equipo](#volver-a-sincronizar-en-un-equipo).
  - Quitar el acceso en un equipo lo quita en todos, así que cada uno te lo va a pedir.
- **«Esta copia es de otra cuenta»**: entraste con una cuenta de Google distinta de la que esta copia ya usa para sincronizar. Tisty se detiene antes que mezclar dos cuentas.
  - Presiona **Cambiar cuenta** y entra con la que usaste antes.
  - Si de verdad quieres sincronizar con otra cuenta, múdate a ella (más abajo).
- **«Tu Google Drive está lleno»**: tu Drive no tiene más espacio. Tisty manda primero tus tareas. El resto, incluido lo que mandan tus otros equipos, espera hasta que liberes espacio en Drive o consigas más. **Ver espacio** abre la página de Google para eso.
- **«Tu nube llegó a su límite de hoy»**: cada equipo tiene su propia cuota diaria, para que ninguna copia pueda gastarse la cuota que Google le da al proyecto.
  - Es el equivalente a 2.000.000 de peticiones y 50 GB descargados.
  - Es por equipo, no por persona.
  - Cuando se agota, la sincronización sigue sola al día siguiente.
  - **Uso de hoy en la nube**, en **Liberar espacio** de Configuración › Almacenamiento, muestra cuánto queda.
- **«Google pidió esperar un poco»**: Google está frenando a todos por un momento. Tisty espera lo que Google pide y sigue solo. No hay nada que hacer.
- **«La nube está en pausa por ahora»**: el proyecto puede pausar la sincronización en todas las copias por un tiempo, si su cuota compartida con Google corre riesgo.
  - El aviso va firmado, así que nadie más puede mandarlo.
  - Se levanta solo.
  - **Apagar**, en la tarjeta, hace lo mismo solo en este equipo, hasta que lo vuelvas a encender.
- **«Google tiene problemas»**: el problema está del lado de Google. Tisty vuelve a intentarlo solo; no hay nada que hacer.
- **«No se pudo llegar a tu nube»**: Tisty no pudo hablar con Google.
  - Si este equipo no tiene conexión, solo dice eso, y todo sube en cuanto vuelve.
  - Si otra cosa se sigue interponiendo, debajo dice qué, en rojo: mira más abajo.

### Cuando algo se interpone con Google

Una ronda fallida es un tropiezo, y Tisty no dice nada.

**Cuando sigue fallando**

Las rondas siguen sin llegar a Google: una segunda seguida, o dos minutos después de que falló la primera. Entonces:

- La tarjeta dice qué se interpone, en rojo.
- Las mismas palabras aparecen después de **Sincronizar ahora**, al pie de la barra lateral y en una mudanza que quedó en espera.

Lo que se interpone puede cambiar de una ronda a otra. Sigue siendo una misma racha de fallos, y la tarjeta nombra lo último.

Una conexión que se corta a medio traspaso no cuenta como bloqueo: solo se reintenta.

En todos los casos, lo que escribes queda a salvo en este equipo y Tisty lo sigue intentando solo.

**Lo que puede decir, y qué hacer**

- **«Algo está bloqueando la conexión con Google Drive desde hace un rato: puede ser un proxy, un filtro de tu empresa o un antivirus.»**: algo entre este equipo y Google rechaza a Tisty.
  - En una red de trabajo o de estudio, pide a quien la administra que deje a Tisty llegar a `accounts.google.com`, `oauth2.googleapis.com` y `www.googleapis.com`.
  - En tu propio equipo, revisa si tu antivirus o tu firewall bloquean a Tisty, y permítelo ahí.
- **«Un filtro de tu red o un antivirus está revisando las conexiones seguras y Tisty no puede confiar en él.»**: algo abre las conexiones seguras para mirar dentro. Tisty solo manda tus copias por una conexión que puede comprobar que es de Google.
  - En una red de trabajo, pide que dejen pasar a Tisty, es decir, que lo dejen fuera de esa revisión.
  - En tu propio equipo, busca en tu antivirus la opción que revisa las conexiones seguras (HTTPS) y deja a Tisty fuera de ella.
- **«Google Drive está tardando en responder desde esta red.»**: la red está lenta o saturada. No hay nada que hacer. Si sigue así, probar otra red te dice si el problema es esta.

Tisty nunca rodea un proxy ni un filtro, y tú tampoco deberías: no apagues por tu cuenta la protección de tu empresa, pide que dejen pasar a Tisty.

Las mismas causas aparecen en rojo, con **Revisar de nuevo**, cuando conectas Google Drive o te mudas a él.

### Dejar Google Drive

**Para irte de Drive**

1. Presiona **Mudarme a otro lugar…**. Lleva tus copias a una carpeta o de vuelta solo a este equipo.
2. Tisty primero trae a casa todo lo que vivía solo en Drive.
3. Después les dice a tus otros equipos adónde te fuiste, para que cada uno te siga cuando sincronice.

No se borra nada en Drive a menos que lo pidas. **Borrar para siempre mis copias en Google Drive** las borra después. Como el espacio de Tisty en Drive no tiene papelera, no se pueden recuperar.

**Para detener solo un equipo**

Usa **Desconectar este equipo**, sin mudar los demás. Las copias se quedan en Drive.

### ¿Dónde están mis copias en Drive?

En un espacio oculto de tu Drive que es de Tisty. No aparecen entre tus archivos, y solo Tisty las abre.

- Para sacarlas, múdate a una carpeta desde Tisty.
- Desconectar las conserva. Si vuelves más adelante a la misma cuenta, las retoma.
- También las retoma después de *Desconectar de Drive* en **Google Drive › Configuración › Administrar apps**, que solo retira el acceso de Tisty.
- Solo **Eliminar datos ocultos de la app** ahí las borra, igual que **Borrar para siempre mis copias en Google Drive** en Tisty.

## Sincronizar con OneDrive directamente

Desde la 1.31, Tisty puede sincronizar de la misma forma con tu propio OneDrive personal, sin el programa de escritorio de Microsoft.

Funciona como Google Drive, más arriba: la misma primera ronda, la misma tarjeta en **Configuración › Sincronización**, la misma revisión del camino antes de que inicies sesión y la misma mudanza para dejarlo.

**Conectarlo**

1. Ve a **Configuración › Sincronización › Activar… › Tu servicio de nube › OneDrive › Conectar**.
2. Tu navegador se abre en la página de Microsoft. Entra en tu cuenta y permite que Tisty guarde ahí sus copias.

Tisty nunca ve tu contraseña.

**Dónde quedan las copias**

- En *Aplicaciones › Tisty* de tu OneDrive. A diferencia del espacio oculto de Google, es una carpeta que puedes ver.
- Déjasela a Tisty: lo que cambies ahí a mano se lee como un cambio de otro equipo.
- Borrarla manda tus copias a la papelera de reciclaje de OneDrive, desde donde se pueden restaurar.

**Las subidas largas**

Siguen donde se cortaron. Una escritura que falla a medias se vuelve a intentar.

**Soltarlo**

Está en la **Zona delicada** de **Configuración › Sincronización**:

- **Desconectar este equipo** olvida el acceso solo en ese equipo.
- **Quitar el acceso de Tisty en todos tus equipos** lo olvida aquí y abre tu cuenta de Microsoft en el navegador. Ahí quitas a Tisty de todos tus equipos a la vez.

Tus copias quedan en tu OneDrive.

**Si te interesa el detalle**

Antes de que inicies sesión, Tisty revisa que Microsoft responda, con una petición a `graph.microsoft.com` que no lleva nada tuyo. Igual que Drive, solo se puede conectar desde la ventana.

## Sincronizar con tu propio servidor WebDAV

Desde la 1.32, Tisty puede guardar sus copias en un servidor tuyo (Nextcloud, ownCloud, Synology y otros). Habla con él por WebDAV, sin ningún programa por medio y sin iniciar sesión en el navegador.

Funciona como Google Drive, más arriba: la misma primera ronda, la misma tarjeta en **Configuración › Sincronización** y la misma mudanza para dejarlo.

**Conectarlo**

1. Ve a **Configuración › Sincronización › Activar… › Tu servicio de nube › WebDAV**.
2. Escribe la **Dirección del servidor**, tu **Usuario** y una **Contraseña**.
3. Presiona **Conectar**.

Antes de guardar nada, Tisty revisa el servidor:

- Entra con lo que escribiste.
- Comprueba que el servidor no deje que dos equipos escriban uno encima del otro. Si lo deja, no se conecta nada.

Solo se aceptan direcciones `https://`, porque la contraseña viaja en cada petición. `http://` a secas se rechaza, salvo hacia este mismo equipo.

Igual que con Drive y OneDrive, si un proxy, un filtro del trabajo o un antivirus se interpone, Tisty te lo dice con palabras claras, ahí y en la tarjeta.

**La contraseña**

- Queda en este equipo, guardada por el sistema: en el llavero en macOS, en un archivo sellado para tu usuario en Windows.
- Nunca llega al registro, a un respaldo ni a un paquete.
- Mejor una contraseña de aplicación de tu servidor que la principal, porque ahí la puedes quitar cuando quieras.
- Si el servidor vuelve a pedirla, Tisty solo te pide la contraseña.

**Dónde quedan las copias**

En una carpeta *Tisty* dentro de la carpeta a la que apunta tu dirección. Tisty no toca nada fuera de ella.

Ahí la puedes ver. Déjasela a Tisty: lo que cambies ahí a mano se lee como un cambio de otro equipo.

**Tu servidor pone el límite y el ritmo**

- Lo que tenga libre es tu techo.
- Tisty busca cambios cada dos minutos.
- Los adjuntos también quedan siempre en este equipo, así que no se ofrece **Liberar espacio**.

**Soltarlo**

- En la **Zona delicada** de **Configuración › Sincronización**, **Desconectar este equipo** olvida la contraseña solo en ese equipo. Conserva tus copias, aquí y en el servidor.
- Para quitar el acceso en todos tus equipos, borra la contraseña de aplicación, o cambia la contraseña, en tu servidor.
- **Borrar para siempre mis copias en WebDAV** las borra del servidor, que las manda a su papelera si tiene una.

## Cifrar tu nube

![En tu disco, y en tu nube cifrado si quieres: 24 palabras que solo tú guardas cifran lo que va a tu nube, y fuera de tus equipos nadie lo lee, ni tu proveedor ni Tisty](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/web/es-09-datos.png)

Desde la 1.36, lo que Tisty guarda en tu Google Drive, tu OneDrive o tu servidor WebDAV se puede cifrar.

- La llave sale de una frase de 24 palabras que solo tú conoces.
- Quien vea esos archivos, tu proveedor incluido, ya no puede leer tus tareas ni tus documentos.
- Lo que tienes en tus equipos no cambia.
- Una carpeta que otro programa mantiene al día nunca se cifra.

### Activarlo

En **Configuración › Seguridad**, presiona **Cifrar mi nube…**. Antes de empezar, Tisty revisa tres cosas:

1. **Que tu frase esté anotada.** Si todavía no tienes una, **Crear mi frase** la crea en este equipo. **Guardar como PDF** te da una hoja para guardarla fuera de Tisty. Tres de sus palabras, escritas de vuelta, confirman que la anotaste.
2. **Que haya espacio en la nube.** Mientras cifra, tu nube ocupa el doble, hasta que se va la copia antigua.
3. **Que cada uno de tus equipos tenga un Tisty que conozca la nube cifrada**, la 1.36 o una posterior. Tisty nombra el equipo que se haya quedado atrás: actualízalo, o quítalo de tus equipos si ya no lo usas.

Después, **Cifrar mi nube** te muestra el avance.

- Puedes seguir trabajando, o cerrar Tisty y que siga donde quedó.
- Hasta el último paso, cancelar no pierde nada: lo de antes queda intacto.

**Cuando termina**

Dice **«Tu nube está cifrada»**. La copia antigua sin cifrar sigue en la nube hasta que pulses **Borrar la copia sin cifrar**.

- Borra solo los archivos cuya copia cifrada ya está ahí.
- Como no se deshace, te pide marcar **Entiendo que no se puede deshacer** antes.

Un archivo demasiado grande para que el proveedor lo acepte cifrado queda fuera y sigue como estaba.

### Tus otros equipos

**Uno que ya sincronizaba contigo recibe la llave solo**

Si tu nube lo deja entrar, la recibe sin que hagas nada. Si perdió el acceso, primero va **Reconectar**.

Espera un momento y la toma de otro de tus equipos que tenga Tisty abierto. Mientras tanto, no escribe nada sin cifrar.

**Un equipo nuevo se autoriza desde uno que ya lee la nube cifrada:**

1. En el equipo nuevo, elige **Autorizar desde otro equipo**. Te muestra veinte dígitos.
2. En el otro, abre **Configuración › Seguridad › Autorizar un equipo nuevo** y escríbelos.
3. De vuelta en el equipo nuevo, presiona **Ya los aceptó**. Mientras la llave va en camino, lo ves en curso.
4. Cuando llega, el equipo nuevo trae tu nube cifrada. La barra de abajo y Configuración › Seguridad dicen cuánto lleva.

Si no escribes nada, no se entrega nada.

**O con tu frase**

En el equipo nuevo, **Abrir mi nube con la frase** recibe tus 24 palabras. Ahí solo queda la llave de la nube, nunca la frase.

Si quieres que ese equipo también guarde la frase, está **Guardar mi frase en este equipo**, en **Tu identidad**.

Escríbelas solo ahí, en tu Tisty: nadie de Tisty ni de Folio te las pedirá, y si alguien te las pide, es un engaño.

**Después de autorizarlo**

Si luego el equipo nuevo se queda con el historial de tu nube:

- No te pregunta por tus otros equipos.
- El que recibió sus dígitos no vuelve a pedirlos.
- Cada uno de tus otros equipos te pide confirmar su código una vez, como con cualquier equipo nuevo, porque la llave sola no dice qué equipo es tuyo.

Elígelo dentro de la semana en que escribiste los dígitos. Pasado ese plazo, el que los recibió te lo pregunta una vez más.

### Volver a sincronizar en un equipo

Después de reinstalar Tisty, o si la nube le quitó el acceso, a un equipo pueden faltarle dos cosas para abrir una nube cifrada: el permiso de la nube y su llave.

Te las muestran como dos pasos, bajo **Para sincronizar en este equipo**:

- la tarjeta de tu nube, en **Configuración › Sincronización**;
- **Cifrar mis datos en la nube**, en **Configuración › Seguridad**.

**Los dos pasos**

1. **Reconecta Google Drive** (o la nube que uses), con **Reconectar**.
   - Se abre tu navegador y la tarjeta dice «Termina en tu navegador; Tisty espera aquí.», con **Cancelar**.
   - Después dice «Reconectado; preparando tu nube…».
   - Con WebDAV te pide la contraseña ahí mismo.
   - Hecho, queda ✓ **Google Drive está conectado**.
2. **Abre tu nube con tu frase de 24 palabras**, con **Abrir mi nube con la frase**.
   - Mientras falta el primero, dice «Se puede después de reconectar.».
   - Hecho, queda ✓ **Este equipo ya tiene la llave de tu nube**.

**El segundo, sin escribir la frase**

- En un equipo que ya era tuyo dice «O espera: tus otros equipos le entregan la llave a este, solos, apenas uno de ellos esté encendido.».
- En uno nuevo, «O autoriza este equipo desde otro de tus equipos que ya lea la nube cifrada, en Configuración › Seguridad.».

**Cuando están los dos**

Tisty sincroniza solo: no hace falta presionar **Sincronizar ahora**. Si lo presionas antes, te dice «Se intentó sincronizar, pero todavía no se puede. El aviso de arriba dice por qué.», y nada se pierde.

**Dos botones, las mismas 24 palabras**

Los dos piden las mismas 24 palabras, y hacen cosas distintas:

| | **Abrir mi nube con la frase** | **Guardar mi frase en este equipo** |
|---|---|---|
| **Dónde está** | En los pasos, en **Sincronización** y en **Seguridad** | **Configuración › Seguridad › Tu identidad** |
| **Qué queda en este equipo** | La llave de tu nube, nunca la frase | La frase, y con ella la llave |
| **Qué puedes hacer después** | Sincronizar | Sincronizar, **Ver la frase**, y cifrar o descifrar tu nube |

**Ejemplo.** Jaime reinstala Tisty en su portátil.

1. Sus tareas están, pero la tarjeta dice **Microsoft ya no deja entrar a Tisty** y muestra los dos pasos.
2. Presiona **Reconectar**, entra en su cuenta, y el paso 1 queda con su ✓.
3. Tiene el escritorio apagado, así que no espera la llave: presiona **Abrir mi nube con la frase** y escribe las 24 palabras de su hoja.
4. La tarjeta empieza a sincronizar sola.
5. Como ese portátil es el que usa para todo, va a **Seguridad › Tu identidad** y presiona **Guardar mi frase en este equipo**.
6. La escribe otra vez y lee «Este equipo ya guarda tu frase.».

### Lo que no oculta

- Tu proveedor guarda un tiempo versiones anteriores sin cifrar, en su historial y su papelera.
- Los nombres y tamaños de los archivos, cuándo cambian y cuántos equipos tienes siguen a la vista.

### Guarda bien la frase

La frase se guarda solo en el equipo donde la creaste y en los que tú pulses **Guardar mi frase en este equipo**. **Ver la frase**, en Configuración › Seguridad, te la vuelve a mostrar en ellos.

Un equipo que no la guarda lo dice: «Este equipo no guarda tu frase: la creaste en otro equipo, o Tisty se reinstaló en este. Tus tareas y documentos siguen aquí.».

Nunca pasa por las manos de nadie, así que nadie te la puede devolver. Sin ella o sin uno de tus equipos, nadie puede abrir tu nube, ni siquiera Tisty.

### Volver atrás

**Descifrar mi nube**, en el mismo lugar, vuelve a copiar todo sin cifrar y borra la copia cifrada.

Tus otros equipos se dan cuenta y siguen sincronizando sin que hagas nada en cada uno. Tu frase sigue siendo tuya.

## Mudarte a otro lugar

Cambiar dónde sincroniza Tisty es una mudanza, no un interruptor: todo lo que ya tienes tiene que viajar.

**Configuración › Sincronización › Mudarme a otro lugar…** lleva tus copias entre solo este equipo, una carpeta, Google Drive, OneDrive y tu servidor WebDAV.

**Antes de empezar**

1. La ventana te dice lo que va a pasar: qué baja, qué sube, si a tu Drive le cabe, y cuáles de tus otros equipos te van a seguir.
2. Marca **Entiendo que la mudanza tarda y que no se puede dejar a medias.**
3. Presiona **Mover mis copias**.

**Va en dos pasos**

1. Primero llega a este equipo todo lo que solo vive en el lugar que dejas: **Trayendo desde tu nube** o **Trayendo desde la carpeta**. Es porque después de la mudanza Tisty ya no lo lee.
2. Después todo va al nuevo lugar: **Subiendo a Google Drive** o **Copiando a la carpeta**, con su barra y lo que queda, **faltan 12 archivos**.

Cuando hacen falta los dos, la ventana muestra **Paso 1 de 2** y **Paso 2 de 2**.

**Si se detiene**

- Las pausas se dicen tal cual: **Google pidió una pausa; sigue a las 14:05**, **Sin conexión a internet**, o cuántos segundos faltan para reintentar.
- **Seguir** la retoma donde quedó.
- Nada cambia de lugar hasta que todo está ahí.

**Mientras tanto**

**Ocultar y seguir trabajando** deja el avance abajo en la barra lateral. Deja Tisty abierto hasta que termine.

**Al terminar**

Tus otros equipos se enteran de adónde te fuiste, y cada uno te sigue cuando sincroniza.

Los que nunca confirmaron este no lo hacen: abre Tisty en ellos y elige tú el nuevo lugar.

Si tienes el programa de escritorio de Google, elegir su carpeta es más rápido y no gasta nada de tu cupo diario.

## Después de una actualización

Cada evento lleva una versión, y un equipo solo lee lo que entiende.

**Cuando un equipo se actualiza antes que el otro**

- Si se actualiza a una versión que escribe algo nuevo, el otro deja de sincronizar **en ambos sentidos** hasta que también se actualice.
- No se pierde nada y nada llega a medio entender.
- Actualiza el que quedó atrás y los dos siguen donde estaban.

**El Diario**

El [Diario](Documentos#diario) sigue la misma regla:

- **Diario** no lo empieza mientras alguno de tus equipos use un Tisty anterior a la 1.48.
- Desde que existe, tu nube o tu carpeta le pide esa versión a todo equipo que llegue. Así, uno anterior se detiene antes de recibir nada de él.

**Un equipo con Tisty 1.30 a 1.33**

Desde la 1.34, un equipo que sigue con Tisty 1.30 a 1.33 y llega a tu nube o a tu carpeta se detiene. Te pide actualizarlo en vez de escribir encima de lo que dejó uno más nuevo.

- Mientras no lo hagas, ese equipo no sincroniza.
- Pero no pierdes nada: lo que tiene se queda donde estaba y se pone al día en cuanto lo actualices.
- Una copia de una tienda puede tardar un poco en recibir la versión nueva.

**Carpetas de seis niveles**

Desde la 1.51 las carpetas bajan seis niveles en vez de cuatro. Un equipo con un Tisty anterior deja de sincronizar hasta que lo actualizas; mientras tanto no se pierde nada.

**Tareas en capas**

Desde la 1.56 las tareas se escriben en [capas](Tareas): una tarea pasa al formato nuevo la primera vez que alguien escribe en ella.

- Antes de ese primer cambio, Tisty guarda una copia de tus tareas y documentos como estaban, en una carpeta `before-schema-20` junto a ellos. Se hace una sola vez, queda en este equipo y no se sincroniza ni va en un respaldo.
- Si no puede hacer esa copia, no escribe nada y te pide revisar que haya espacio libre.
- Un equipo que sigue con la 1.55 o una anterior y encuentra uno con la 1.56 deja de sincronizar y escribe solo hasta que lo actualizas. Mientras tanto no se pierde nada.
- Desde la 1.56, un equipo que encuentra un Tisty más nuevo al sincronizar no escribe tareas, documentos ni adjuntos, no recibe paquetes ni restaura un respaldo hasta que lo actualizas. Leer sigue libre, y también empezar de cero en este equipo y unirlo a [un lugar que ya guarda un Tisty](#un-lugar-que-ya-guarda-un-tisty): esas son las salidas.
- Apagar la sincronización no levanta ese freno. Lo levanta actualizar, o una sincronización posterior que lea la carpeta de cada otro equipo y no encuentre a nadie más nuevo.

## Cambié algo en un equipo y no aparece en el otro

**Con una carpeta**

Tisty escribe y lee en ella, y **quien la sube es el programa de tu proveedor**: Google Drive, OneDrive, iCloud, Dropbox, Syncthing.

Si ese programa no está corriendo, Tisty sigue guardando tu trabajo sin problema. Pero no tiene cómo saber que nadie lo está recogiendo.

**Con Google Drive, OneDrive o WebDAV directo**

Tisty te dice qué pasa en su propia tarjeta: mira [Lo que dice la tarjeta](#lo-que-dice-la-tarjeta).

**Revisa en este orden**

Los tres primeros cubren casi todos los casos.

1. **¿Está corriendo el programa de tu nube?** Busca su icono en la barra de menús, arriba a la derecha (macOS), o en la bandeja del sistema junto al reloj, incluidos los iconos ocultos (Windows). Si su inicio automático está apagado, basta un reinicio para que no arranque. Ábrelo y dale unos minutos.
2. **¿Está en pausa o con la sesión cerrada?** Un cliente abierto no siempre está sincronizando. Revisa en su propio panel que no diga en pausa, que la cuenta siga con la sesión iniciada y que no te hayas quedado sin espacio.
3. **¿Esa carpeta está entre las que sincroniza?** Muchos clientes te dejan elegir carpetas. Si la que le diste a Tisty quedó fuera de esa selección, todo funciona menos lo único que importa.
4. **¿El otro equipo está encendido?** Tiene que abrir Tisty para recoger los cambios. Mientras está apagado, tu trabajo espera en la carpeta.
5. **¿El otro equipo te está esperando?** En **Configuración › Seguridad › Tus equipos** aparece como **Esperando**. Confírmalo (arriba), revisando que su código de veinte números sea el mismo en los dos. Lo que escribió entretanto se queda en la carpeta y llega entero.
6. **Revísalo con tus propios ojos.** Configuración › Sincronización muestra dos fechas:
   - **mi última ronda**: cuándo Tisty leyó y escribió en la carpeta. *No* significa que algo se haya subido.
   - **lo último que llegó de otro equipo**.

   Si la segunda lleva días quieta y tus equipos están encendidos, el problema está ahí. **Abrir la carpeta** te la muestra: busca ahí tus archivos recientes y revisa con tu proveedor, desde su web por ejemplo, si también están allá arriba.

**Si todo eso está bien**

**Configuración › Sincronización › Más opciones › Volver a enviar todo** copia de nuevo a la carpeta todo lo de este equipo, sin preguntar si ya está ahí. Es justo lo que necesitas cuando un cliente de nube se saltó un archivo.

### ¿Por qué Tisty no me avisa solo?

Porque no puede saberlo.

Con una carpeta, Tisty no habla con ninguna nube. No tiene una cuenta tuya, ni credenciales, ni idea de qué proveedor (si es que hay alguno) está detrás de la carpeta.

Tampoco le pregunta al programa de tu proveedor. Por eso te muestra los datos que sí conoce, en vez de un veredicto que no puede respaldar.

### ¿Se pierde algo mientras tanto?

No.

- Tu trabajo está completo en el equipo donde lo hiciste.
- El registro solo agrega: nada se sobrescribe ni se descarta.
- En cuanto la carpeta vuelve a moverse, los dos equipos se ponen al día solos, aunque los dos hayan estado trabajando a la vez.

Si los dos escribieron la misma parte de un documento, tú eliges cuál se queda (mira [más arriba](#cuando-dos-equipos-escriben-el-mismo-documento)).

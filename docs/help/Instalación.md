# Instalación

Tisty funciona en **Windows** y **macOS**.
Hoy no hay versión para Linux ni app móvil.

## Requisitos del sistema

- **macOS** 13.3 (Ventura) o más nuevo, en una Mac con Apple Silicon o Intel.
- **Windows** 10, versión 1809 o más nueva, o Windows 11, con un procesador Intel o AMD de 64 bits (x64).
- **WebView2** 111 o más nuevo. Es la pieza de Windows que dibuja la ventana de Tisty. Viene con Windows y se actualiza solo. Si a tu equipo le falta, el instalador `.exe` lo agrega.

¿Usas un agente que corre en Linux dentro de Windows, con WSL? Usa el Tisty instalado en Windows. [[Agentes y MCP|Agentes-y-MCP]] cuenta cómo se conecta.

## Windows

Elige una de estas formas. También puedes usar la [descarga directa](#descarga-directa).

**Microsoft Store**
1. Abre [Tisty en la Microsoft Store](https://apps.microsoft.com/detail/9PGVWXD8X93N) e instálalo.
2. La Store lo mantiene actualizado.
3. Si quieres una actualización en el momento, pídela desde **Configuración › Ayuda y acerca de**.

**winget**
winget es el gestor de paquetes de Windows. Toma el instalador firmado de GitHub Releases y después se aparta, porque Tisty se actualiza solo.
1. Abre una terminal.
2. Escribe esto:

```console
> winget install rgdevment.Tisty
```

También sirven `winget upgrade rgdevment.Tisty` y `winget uninstall rgdevment.Tisty`. Este último lo quita como cualquier otra desinstalación.

## macOS

**Homebrew**
Homebrew carga un tap que no es suyo solo cuando confías en él. Por eso, la primera vez agregas el tap y lo marcas como confiable.
1. Abre la Terminal.
2. Escribe estas tres líneas:

```console
$ brew tap rgdevment/tap
$ brew trust rgdevment/tap
$ brew install --cask tisty
```

Después, Tisty se actualiza solo.
La fórmula `tisty-cli`, que instalaba solo la línea de comandos, ya no se publica desde la 1.31. Mira [[Línea de comandos|Línea-de-comandos]].

## Descarga directa

[GitHub Releases](https://github.com/rgdevment/Tisty/releases/latest) tiene los instaladores firmados:

- Windows: `.exe`
- macOS: `.dmg`, uno por chip: `aarch64` para Apple Silicon y `x86_64` para Intel.

¿No sabes cuál es tu chip? Ve al menú Apple › *Acerca de esta Mac*. Homebrew lo elige solo.

## ¿Las descargas están firmadas?

Sí.
- Las imágenes de macOS están firmadas y notarizadas por Apple.
- El instalador de Windows también está firmado.
- Además, Tisty se niega a instalar una actualización que no esté firmada con una clave compilada dentro de la copia que estás usando.

Qué licencia aplica a cada versión se explica en [DISTRIBUTION.md](https://github.com/rgdevment/Tisty/blob/main/docs/DISTRIBUTION.md).

## La primera vez que se abre

Tisty te pregunta hasta cuatro cosas:

1. **¿En qué idioma?**: inglés, español o francés. La ventana, la guía y el lenguaje natural lo siguen; en francés, la guía llega en inglés. Puedes cambiarlo cuando quieras en **Configuración › Aspecto y ventana**.
2. **¿Dónde quieres tus copias?**: tu Google Drive, OneDrive o servidor WebDAV, una carpeta para [[sincronizar|Sincronizar-y-respaldar]], o ninguna si usas un solo equipo.
3. **¿Cómo quieres que Tisty te llame?**: un alias opcional para firmar lo que compartes. **Ahora no** lo salta. No te lo pregunta si el Tisty al que te unes ya tiene uno.
4. **¿Usas agentes de IA?**: **Sí, actívalos** activa la escucha, las skills y los hooks de los agentes que encuentra en este equipo. **No, gracias** los deja como están. Puedes cambiarlo cuando quieras en **Configuración › Agentes**.

Después, **te escribe una guía y la abre**.
Hay una excepción: si el lugar que elegiste ya guarda tu Tisty, trae eso en su lugar.
La guía es un documento normal en tu propio almacén, en una carpeta propia. Es tuya: la lees, la editas o la tiras.
Te muestra desde dentro lo que cabe en un documento.
Para volver a ella, ve a **Configuración › Ayuda y acerca de** y toca **Abrir la guía**.

Todo lo demás tiene una respuesta obvia, que puedes cambiar después.
Tisty arranca con el equipo y espera sin estorbar.

## Configuración

Toca el engranaje al pie de la barra lateral. Configuración se abre en **Resumen**, que dice cómo está todo, y **Buscar un ajuste** encuentra cualquier ajuste por su nombre.
Sus diez páginas, en cuatro grupos, se describen una por una en [[Configuración]].

## Actualizaciones

**Cuándo revisa**
- Tisty revisa si hay una versión más nueva al abrirse, y después una vez al día. No envía nada para preguntar.
- Una copia de la Microsoft Store le pregunta a la Store al abrirse y cada seis horas.

**Si hay una versión nueva**
Aparece una línea en **Configuración › Ayuda y acerca de**, y **Resumen** la pone en **Por atender**.
- Una copia de la Microsoft Store la actualiza la Store. La línea trae un botón **Actualizar** cuando la Store se la ofrece a este equipo.
- Una copia dueña de su propia carpeta recibe un botón.

**Cuándo descarga**
Tisty no descarga nada hasta que presionas ese botón.
O hasta que activas **Instalar actualizaciones automáticamente**, en **Ayuda y acerca de**. Entonces las próximas versiones se descargan solas y se instalan al salir o al abrir Tisty, nunca mientras trabajas.
- Viene apagado.
- Tisty te lo ofrece justo después de actualizarse.
- No está en la copia de la Store.

**Si algo falla**
- Si una actualización falla, **Descargar desde la web** abre la sección de descarga de tisty.app.
- Si buscar o instalar una versión falla, el error sale en esa misma fila.

**Versiones candidatas**
Se activan con **Recibir versiones candidatas**, en **Ayuda y acerca de**.
En la copia de la Microsoft Store esa fila dice **No aplica aquí**. La Store mantiene esa copia al día y no ofrece candidatas.

Más detalle en [[Privacidad]].

**En Windows, cuando Tisty se cierra para actualizarse**
Si la Store o un instalador cierra Tisty para reemplazarlo, Windows lo vuelve a abrir solo.
- Si la ventana estaba a la vista, vuelve a la vista.
- Si estaba oculta en la bandeja, vuelve oculta.
- Lo que acababas de escribir en un documento o en la página de una tarea se conserva. Lo mismo pasa cuando Windows se apaga.

No lo reabren un fallo, un cuelgue ni un reinicio. Tampoco una copia que llevaba menos de un minuto abierta.

## Dónde viven tus datos

- **Windows:** `.tisty` en tu carpeta de usuario. Está oculta y cerrada para las demás cuentas del equipo. Para verla, activa **Elementos ocultos** en el menú **Ver** del Explorador de archivos.
- **macOS:** `Library/Application Support/tisty` y `Library/Caches/tisty`, en tu carpeta personal.

Para encontrarla rápido:
1. Abre **Configuración › Almacenamiento**. Ahí ves la ruta.
2. Toca **Mostrar carpeta** para abrirla.

## Tu antivirus

En Windows, el antivirus revisa cada archivo que Tisty acaba de escribir antes de que Tisty pueda abrirlo otra vez.
Eso suma unos milisegundos a cada escritura. En un equipo de prueba, cerca de 6,5 ms donde bastaría con 1.
Casi no se nota. Tisty funciona bien así.

Si escribes mucho, o varios agentes escriben a la vez, puedes dejar la carpeta de datos de Tisty fuera de la revisión:
- En **Seguridad de Windows › Protección antivirus y contra amenazas › Administrar la configuración › Agregar o quitar exclusiones**, agrega la carpeta `.tisty` de tu carpeta de usuario, o la que muestra **Configuración › Almacenamiento** si la moviste.
- O en PowerShell, como administrador: `Add-MpPreference -ExclusionPath "$env:USERPROFILE\.tisty"`. Si moviste la carpeta, pon su ruta.

Es opcional y tiene una contra: el antivirus deja de mirar esa carpeta y, con ella, los archivos que adjuntas o recibes en Tisty, que también viven ahí.
Con otro antivirus, busca sus exclusiones.

## Desinstalar

Desinstalar quita el programa y **deja tus tareas y documentos donde están**.
Así, si reinstalas, los encuentras como los dejaste.
Si quieres irte del todo, borra esa carpeta tú mismo.

**Si usas Agentes, los hooks o las skills de Tisty**
Lo que Tisty escribió en las carpetas de tus agentes se queda ahí.
Si no lo quieres, quítalo antes de desinstalar, desde **Configuración › Agentes**:
- Las skills, con **Apagar en este equipo**.
- Los hooks, con su interruptor bajo cada agente.
- Los archivos de Agentes, al eliminar sus documentos con **Quitar también**. Los que dejaste, con **Revisar** en la tarjeta Agentes.

Una copia que cambiaste se queda hasta que la quitas tú.
Lo cuentan [Hooks y skills](Hooks-y-skills) y [la carpeta Agentes](Carpeta-AGENTS#eliminar-una-regla-o-una-skill).

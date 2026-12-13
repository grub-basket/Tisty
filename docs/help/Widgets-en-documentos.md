# Widgets

Un widget es algo más que texto dentro de un documento.
Por ejemplo, un panel de cifras, un resumen o una tabla chica con los colores de Tisty.
Se queda como lo escribiste.

**Cómo se escribe**

Es un bloque de código cuyo lenguaje es `widget`.
Se dibuja como una vista fija: HTML y CSS, y nada más.

````markdown
```widget title="Paseos"
<div class="stat"><small>Este mes</small><b>42</b></div>
```
````

> [!NOTE]
> GitHub no dibuja widgets, así que esta página muestra el código. En Tisty, el bloque de arriba se dibuja como una tarjeta con su cifra.

Cada forma, con sus ejemplos dibujados como los dibuja Tisty, está en la guía de Markdown de Tisty: [diagramas, fórmulas y widgets](https://markdown.tisty.app/es/diagramas-formulas-y-widgets#widgets).

## Fijo, e igual en todas partes

- Un widget **no ejecuta nada, nunca**: ni script, ni `onclick`, ni botones o formularios.
- **No nombra nada fuera de sí mismo**: ni enlaces, ni imágenes, fuentes o estilos desde una dirección, ni marcos, sonido o video.
- Una imagen va dentro de él, como `data:image/…`.
- Se ve igual donde se lea el documento.

## Cuando un bloque no es un widget

Un bloque con cualquier otra cosa, o de más de 512 KB, no es un widget.

- Se muestra como su código, con lo que está mal.
- No se dibuja nada de él.
- Un agente que intente escribirlo recibe el motivo, y no se escribe nada.

## Clases listas

El widget trae los colores de Tisty y clases listas.
Con HTML sencillo ya se ve bien, sin escribir CSS.
Cada clase, con su ejemplo, está en la [guía de Markdown](https://markdown.tisty.app/es/diagramas-formulas-y-widgets#widgets).

## Ver el código

1. En la barra del widget, haz clic en **Ver código**.
2. Se abre en su ventana: el código a la izquierda y lo que dibuja a la derecha.
3. Escribe. Lo que escribes se dibuja al momento.
4. Se guarda en su bloque del documento o de la página de la tarea.

En un documento que no se puede escribir, el código solo se lee.

## Un `.html` es solo un archivo

Un archivo `.html` adjunto a un documento es un adjunto como cualquier otro.
Se ve como una tarjeta con su nombre y su tamaño.
Tisty nunca lo ejecuta ni lo dibuja.
Nada de lo que lleva un documento se ejecuta.

## En una ventana aparte

1. En un widget, haz clic en **Abrir aparte**. Se abre en una ventana propia.
2. En su barra, ajústalo a **Ajustar**, **Móvil**, **Tablet** o **Escritorio** (`Ctrl`/`⌘` + `1` a `4`).
3. En **Más** tienes **Recargar**, **Ver código**, **Ver en el documento**, **Probar en oscuro** y **Zoom al 100 %**.

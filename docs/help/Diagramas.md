# Diagramas

Un diagrama en Tisty es un bloque `mermaid` dentro de un documento.
Son unas pocas líneas de texto que Tisty dibuja. GitHub, Notion, Obsidian o un agente las leen igual.
Puedes escribirlas tú, pero no hace falta: la ventana de diagramas lo dibuja contigo y guarda el resultado como ese mismo texto.
En la página se dibuja claro u oscuro con la ventana, se redibuja cuando cambias la luz y se lee a cualquier ancho.

![La ventana de diagramas sobre la guía: las formas a la izquierda, el diagrama de flujo ¿Lo vas a hacer, o a volver a leer? al centro y, a la derecha, el texto Mermaid que se escribe en el documento, en vivo](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/es-diagrama-light.webp)

Cómo se escribe cada tipo de diagrama está en la guía de Markdown de Tisty: [diagramas, fórmulas y widgets](https://markdown.tisty.app/es/diagramas-formulas-y-widgets).

## Un diagrama nuevo

**Fuera de un documento**

1. En el **+** de la Biblioteca, o en el menú de una carpeta, elige **Diagrama nuevo**.
2. Escribe un nombre.
3. Elige el tipo: mapa mental, esquema de base de datos, diagrama libre, diagrama de clases, gráfico de barras, torta, Gantt u otro (texto Mermaid).
4. Tisty crea un documento normal con un ejemplo corto de ese tipo, o en blanco si es un diagrama libre.
5. Se abre la ventana.

El documento nace en la carpeta donde estás, o en la que elegiste en su menú.
Si estás fuera de toda carpeta, nace en la carpeta **Diagramas**, que se crea si falta.

**Dentro de un documento**

1. Escribe `/`.
2. Elige **Diagrama** y luego **Diagrama nuevo**.
3. El ejemplo se escribe donde estás y la ventana se abre sobre él.

- **Bloque Mermaid como texto**, en la misma lista, escribe un bloque con un ejemplo corto ya dibujado.
- En la vista Markdown, ese bloque llega vacío, para escribirlo a mano.
- En la vista Markdown, el botón **Diagrama** de la barra ofrece lo mismo sin pasar por el menú.

**Reutilizar uno**

1. Elige **Diagrama existente…**. Está en **Diagrama**, dentro del menú `/`, o en el botón **Diagrama** de la vista Markdown.
2. Se abre un buscador con los diagramas de todos tus documentos. Cada uno aparece con su documento, la sección donde está y su título, si lo tiene.
3. Escribe parte de cualquiera de ellos, o del tipo, para filtrarlos. El elegido se ve dibujado al lado.
4. Elígelo. Se escribe una copia.

Desde ahí cada uno es independiente: cambiar uno no cambia el otro.

## Abrir uno que ya existe

1. Pasa el puntero sobre un diagrama.
2. Presiona **Abrir en la ventana de diagramas**. También puedes hacer doble clic sobre él.

- Su texto Mermaid se cambia en la vista Markdown (`Ctrl`/`⌘` + `E`).
- Un clic simple sigue abriéndolo en grande, para mirarlo.
- La ventana solo se abre en documentos que puedes escribir.
- Cada diagrama tiene una sola ventana.

## La ventana

A un lado está el dibujo.
Al otro, **Lo que se escribe en el documento**: el texto Mermaid. Cambia en vivo con el dibujo, y también puedes escribirlo tú.

**Para moverte por el dibujo**

- La rueda del ratón, o arrastrar el fondo, mueve el dibujo.
- Con `Ctrl`/`⌘`, la rueda acerca y aleja donde está el puntero.
- **Acercar**, **Alejar** y **Ajustar** hacen lo mismo con botones.

**Para guardar**

Presiona **Guardar en «…»**, o `Ctrl`/`⌘` + `S`.
Escribe el diagrama de vuelta en su bloque y no toca nada más del documento.

**Si el documento cambió mientras la ventana estaba abierta**

La ventana te lo dice. Elige **Usar el del documento** o **Guardar el mío encima**.

**Si cierras con cambios sin guardar**

La ventana te pregunta antes.

## Dibujar a mano

Cuatro tipos se dibujan y se editan directamente sobre el dibujo.
Los demás (secuencias, Gantt, tortas…) se editan en el texto, con el dibujo al lado.

**Mapa mental**

- **+ Hija** y **+ Hermana**, o `Tab` y `Enter`, agregan ideas.
- `Supr` borra la idea elegida.
- Doble clic o `F2` le cambia el nombre.
- Arrastrar una idea sobre otra la cambia de padre, con su rama.
- El panel cambia su forma.
- La paleta trae las formas de una idea. Púlsala para sumar una hija de esa forma a la idea elegida, o arrástrala sobre otra idea.
- La barra deshace y rehace (`Ctrl`/`⌘` + `Z`), agrega una hija o una hermana, borra, y acerca, aleja o ajusta.

El mapa se sigue acomodando solo.

**Esquema de base de datos**

Funciona sobre el mismo lienzo que el diagrama libre.

1. Arrastra la **Tabla** de la paleta al lienzo, o presiónala.
2. Nace con su `id` y el nombre listo para escribir.
3. En el panel, agrega columnas con **+ Columna**.

- Doble clic en el título la renombra.
- Cada columna tiene tipo, claves PK, FK y UK, y puede ser **Obligatoria**.
- Cada tabla queda donde la dejas.

**Para relacionar tablas**

- Arrastra el punto de una columna a otra tabla.
- O arrástralo a un espacio vacío para crear una tabla ya relacionada.
- La relación va en ángulo recto, con cuántos hay en cada extremo.
- Doble clic en la relación le cambia el texto.

**La barra del esquema**

- Deshace y rehace, borra y alinea varias tablas.
- **Acomodar solo** las devuelve a su cuadrícula.
- Acerca, aleja o ajusta.

Al pie del panel, **Copiar como SQL** y **Copiar como DBML** llevan el esquema a otra herramienta.

**Diagrama libre** (el `flowchart` de Mermaid)

La paleta de la izquierda trae todas las formas que dibuja Mermaid.
Están agrupadas en Básico, Datos, Personas y sistemas, Procesos, Control y Notas. Baja para ver el resto.

1. Arrastra una forma al lienzo, o púlsala para ponerla en el medio.
2. Cada forma queda donde la dejas.
3. Arrastra uno de sus puntos a otra forma para unirlas. O a un espacio vacío, para crear una forma nueva ya unida.

- Las flechas van en ángulo recto entre los lados que se miran.
- Doble clic en una forma o en una flecha para cambiarle el texto.
- Un texto largo salta de línea y la forma crece para contenerlo. Un `<br/>` en el texto corta la línea.
- Con `Ctrl` o `⌘` + clic, o con `Shift` + arrastrar, eliges varias formas a la vez.
- `Supr` borra lo elegido.

**Los carriles**

Los **Carriles** de la paleta son columnas o filas.

- Se arrastran con todo lo que tienen adentro.
- Se agrandan desde sus bordes.
- Una forma que sueltas dentro pasa a ser parte de ese carril. Si la sueltas fuera, deja de serlo.

**La barra de arriba**

- Deshace y rehace (`Ctrl`/`⌘` + `Z`).
- Borra y duplica (`Ctrl`/`⌘` + `D`).
- Da color de relleno y de línea.
- Cambia el tipo de la flecha elegida.
- Alinea varias formas.
- Acerca, aleja o ajusta el diagrama a la ventana.

**Para que se ordene solo**

**Acomodar solo** ordena todo de nuevo hacia donde elijas: de arriba abajo, de izquierda a derecha, de abajo arriba o de derecha a izquierda.
**Acomodar solo en cada cambio** vuelve a ordenar el diagrama cada vez que cambia.

- Viene apagado de entrada.
- Mover una forma a mano lo apaga.
- Al apagarlo, cada forma queda donde está.

**El panel**

- Cambia el texto y la **Forma** de lo elegido, y su **Carril**.
- En una flecha, cambia la etiqueta y el tipo.
- En un carril, cambia su nombre. También trae **Deshacer el carril**, que deja sus formas sueltas.

**Diagrama de clases**

Funciona como el diagrama libre, sobre el mismo lienzo.

1. La paleta trae clase, interfaz, clase abstracta y enumeración. Arrástralas al lienzo o púlsalas.
2. Cada clase queda donde la dejas.
3. Arrastra el punto de una clase a otra para relacionarlas. O a un espacio vacío, para crear una clase ya relacionada.

- Cada relación se dibuja con su punta (herencia, realización, composición, agregación, asociación, dependencia) y su cantidad en cada extremo.
- Doble clic para renombrar una clase o ponerle etiqueta a una relación.

**Los paquetes**

Un **Paquete** (el `namespace` de Mermaid) es un carril.

- Nace con una clase adentro, porque Mermaid no acepta uno vacío.
- Se arrastra con sus clases y se agranda desde sus bordes.
- Una clase que sueltas dentro pasa al paquete.
- Si lo dejas vacío, el paquete se quita.

**La barra y el panel de clases**

- La barra cambia el tipo de la relación elegida sin darla vuelta.
- Además deshace, borra, da color, alinea, acomoda y hace zoom.
- En el panel, **+ Atributo** y **+ Método** agregan miembros. Cada uno tiene su **Visibilidad** (+, -, #, ~).
- En el panel también se elige el **Tipo de clase**.
- En una relación, el panel elige su tipo, la cantidad en cada extremo y la etiqueta.

**Cómo se ve fuera de la ventana**

La ventana lo vuelve a abrir tal como lo dejaste.
En la página de Tisty, el mapa mental, el esquema, el diagrama libre y el de clases se ven tal como en la ventana, con un pequeño margen.
Un diagrama libre con iconos o imágenes se ve como lo dibuja Mermaid.
En GitHub, Notion u Obsidian, el diagrama lo acomoda Mermaid.

**Si la ventana no puede conservarlo**

Un diagrama que la ventana no puede conservar sin cambiarlo, como un mapa mental con dos raíces, se abre igual.
Lo ves con el dibujo de Mermaid y su texto para editar.

Un diagrama de más de 32 KiB, o con más de unas 1.000 líneas y flechas, no se dibuja: se muestra como código.

**Detalle técnico**

Lo que solo la ventana necesita recordar, como dónde dejaste cada forma, va en líneas `%% tisty:` dentro del mismo bloque.
Mermaid trata esas líneas como comentarios.
Cómo son está en la [guía de Markdown](https://markdown.tisty.app/es/diagramas-formulas-y-widgets#la-ventana-de-diagramas).

## Exportar

**Exportar ▾**, en la cabecera de la ventana, y **Exportar**, en la barra del diagrama en la página, ofrecen lo mismo:

- **PNG transparente**, **PNG claro** o **PNG oscuro**.
- **JPG claro** o **JPG oscuro**.
- **SVG**, claro y sin fondo.
- **Copiar como imagen**, con el fondo del tema que estés usando, para pegarlo en un chat o en un correo.

**Cómo salen**

- Las imágenes salen al doble de su tamaño, para que se vean nítidas. Una muy grande sale algo menos, hasta donde el sistema puede pintarla.
- El archivo se llama como el documento. Desde su segundo diagrama lleva «-2», «-3»…
- El mapa mental, el esquema, el diagrama libre y las clases salen tal como los ves en la ventana, con tus tablas y tus formas donde las dejaste.
- Un diagrama libre con iconos o imágenes sale como lo dibuja Mermaid.
- Los demás tipos salen como los dibuja Mermaid.

## Con un agente

Un agente conectado por [[MCP|Agentes-y-MCP]] escribe diagramas como cualquier otro texto del documento: un bloque `mermaid`.
`workspace_help` (`kind: "markdown"`) le explica qué tipos abre la ventana.
También le explica que las líneas `%% tisty:` se conservan tal cual. Así no deshace lo que acomodaste.

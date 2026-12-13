# Traducir Tisty

Tisty habla inglés, español y francés. Puedes enseñarle tu idioma, y no hace falta saber programar.

Cada texto que muestra Tisty vive en archivos de texto, en una carpeta por idioma. Traducir es copiar la carpeta en inglés y escribir tu idioma dentro.

Puedes hacerlo todo en el navegador, con el editor web de GitHub. No hace falta instalar nada.

## En corto

| | |
| :-- | :-- |
| **Qué necesitas** | Una cuenta gratis de GitHub y un navegador |
| **Qué copias** | La carpeta `locales/en`, como `locales/` y el código de tu idioma |
| **Qué cambias primero** | El nombre del idioma, en `meta.json` |
| **Qué dejas como está** | Los nombres de la izquierda, y lo que va entre llaves dobles, como `{{name}}` |
| **Si dejas una línea en inglés** | Tisty la muestra en inglés hasta que alguien la traduzca |
| **Cómo lo envías** | Un pull request: el formulario de GitHub para proponer un cambio |

## La carpeta

La carpeta [`locales`](https://github.com/rgdevment/Tisty/tree/main/locales) tiene una carpeta por idioma: `en` para inglés, `es` para español y `fr` para francés. Cada una guarda:

| Archivo | Qué guarda |
| :-- | :-- |
| `meta.json` | El nombre del idioma, como lo muestra Configuración. |
| `app/` | Cada texto de la ventana: botones, menús, configuración y avisos. |
| `shell/` | Todo lo demás: los avisos que Tisty escribe por ti, los menús propios del equipo y las palabras que entiende la barra de captura, como «mañana», «cada lunes» o «a las 9». |

No hace falta traducir todo de una vez. Lo que dejes en inglés queda en inglés, y Tisty sigue funcionando.

## Cómo es un archivo

Un archivo es una lista de líneas como esta:

```json
"today": "Hoy",
"search": "Buscar",
```

A la izquierda, entre comillas, está el nombre con que Tisty encuentra el texto. Déjalo como está.

A la derecha, entre comillas, está el texto que lee una persona. Esa es la parte que traduces.

En alemán, esas dos líneas quedan así:

```json
"today": "Heute",
"search": "Suchen",
```

### Cinco reglas

- **Conserva las comillas, los dos puntos y las comas.** Si falta uno, el archivo deja de funcionar.
- **Deja como está lo que va entre llaves dobles.** En `"Hola, {{name}}"`, Tisty pone un nombre donde está `{{name}}`. Muévelo donde lo pida tu idioma, pero no lo traduzcas ni lo borres.
- **Deja `\n` como está.** Empieza una línea nueva.
- **Los plurales tienen una línea por forma.** `items_one` es para uno e `items_other` para varios. Si tu idioma tiene más formas, agrega `items_few` o `items_many` al lado.
- **Usa `\"` para las comillas dentro de un texto,** o usa las comillas de tu idioma, como « ».

Las palabras de la barra de captura, en `shell/nl.json`, son un texto por campo.
Las formas de decir lo mismo van en ese mismo texto, separadas por comas, con la palabra de siempre primero. Por ejemplo, esto acepta la palabra con tilde y sin ella:

```json
"wednesday": "miércoles, miercoles",
```

Escríbelas en minúsculas.

## Paso a paso, en el navegador

### 1. Haz tu copia de Tisty

1. Inicia sesión en [github.com](https://github.com). Si no tienes cuenta, crea una. Es gratis.
2. Abre [Tisty en GitHub](https://github.com/rgdevment/Tisty) y elige **Fork**, arriba a la derecha.
3. Elige **Create fork**. Es tu copia, y no cambia nada en Tisty.

### 2. Abre el editor web

1. En tu copia, presiona la tecla `.`. Se abre el editor web de GitHub, con los archivos a la izquierda.
2. Abre la carpeta `locales`.

### 3. Copia la carpeta en inglés

1. Haz clic derecho en la carpeta `en` y elige **Copy**.
2. Haz clic derecho en la carpeta `locales` y elige **Paste**. Aparece una carpeta llamada `en copy`.
3. Haz clic derecho en `en copy`, elige **Rename** y escribe el código de tu idioma.

| Idioma | Carpeta |
| :-- | :-- |
| Alemán | `de` |
| Portugués | `pt` |
| Portugués de Brasil | `pt-BR` |
| Español de Chile | `es-CL` |

Si no sabes el código de tu idioma, búscalo como «ISO 639» con el nombre de tu idioma.

Una variante regional, como `es-CL`, solo necesita lo que cambia respecto de `es`.
Cada archivo tiene que estar de todos modos, aunque un archivo que no cambias puede quedar solo con `{}`.

### 4. Traduce

1. Abre `meta.json` y escribe el nombre de tu idioma como lo escriben quienes lo hablan: `{ "name": "Deutsch" }`.
2. Abre los archivos de `app` y `shell`, y traduce el texto a la derecha de cada línea.

Lo que escribes queda en este navegador hasta el paso 5. No hace falta terminar: puedes enviar lo que tienes y seguir otro día.

### 5. Envía tus cambios a tu copia

1. A la izquierda, elige **Source Control**, el ícono de tres puntos unidos por líneas.
2. En el cuadro del mensaje, escribe una línea como esta, en inglés: `feat(i18n): translate Tisty into German`. Tisty solo acepta esa forma: un tipo, dos puntos y lo que cambió.
3. Elige **Commit & Push**.

Si la línea queda con otra forma, dilo en el pull request. Quien mantiene Tisty lo corrige.

### 6. Abre el pull request

1. Vuelve a tu copia en github.com y elige **Contribute › Open pull request**.
2. En el título, escribe la misma línea de antes.
3. El cuadro de abajo trae títulos en inglés. Bajo **What it changes**, di qué tradujiste y qué dejaste en inglés. Bajo **How it was tested**, di si lo viste en Tisty.
4. Deja marcado **Allow edits by maintainers**. Así, quien mantiene Tisty puede corregir un detalle sin preguntarte.
5. Elige **Create pull request**.

### 7. Firma el CLA la primera vez

La primera vez, un bot te pide firmar el CLA, el acuerdo que deja entrar tu trabajo a Tisty. Responde en el pull request con esta línea exacta:

```text
I have read the CLA Document and I hereby sign the CLA
```

Lo haces una sola vez. Qué significa está en [CONTRIBUTING](https://github.com/rgdevment/Tisty/blob/main/CONTRIBUTING.md#the-cla), en inglés.

## Si las revisiones encuentran algo

Cuando abres el pull request, GitHub revisa tu carpeta.
En tu primer pull request, las revisiones pueden esperar a que quien mantiene Tisty las deje correr. Es normal.
Si algo falta o sobra, la revisión te lo dice en palabras simples, con el archivo y la línea. Por ejemplo:
- Un archivo que falta.
- Un nombre de la izquierda que el inglés no tiene.
- Un `{{name}}` que se perdió.

Para corregirlo:

1. Abre otra vez tu copia en el editor web, con la tecla `.`.
2. Corrige la línea y envíala como en el paso 5.

El pull request recoge el cambio solo.

## Verlo en Tisty

Tus archivos entran a Tisty cuando se compila. Por eso no los ves en el Tisty que instalaste.

- **Si no programas:** dilo en el pull request. Quien mantiene Tisty lo compila y te cuenta lo que vio.
- **Si programas:** [CONTRIBUTING](https://github.com/rgdevment/Tisty/blob/main/CONTRIBUTING.md#translations), en inglés, dice cómo compilarlo y verlo.

Una vez compilado, tu idioma aparece en **Configuración › Aspecto y ventana › Idioma**, con el nombre que escribiste en `meta.json`.

## Lo que queda en inglés y español

Las páginas de ayuda, como esta, y la guía dentro de la app están solo en inglés y español por ahora. En cualquier otro idioma, la guía llega en inglés.

## Preguntas

Hay dos formularios, que puedes llenar en inglés o en español:

- [New translation](https://github.com/rgdevment/Tisty/issues/new?template=translation_new.yml): di qué idioma empiezas, para que nadie lo haga dos veces, o pide ayuda con GitHub. Es opcional: puedes abrir el pull request de una vez.
- [Translation fix](https://github.com/rgdevment/Tisty/issues/new?template=translation_fix.yml): un texto que se lee mal en un idioma que Tisty ya tiene, si prefieres señalarlo en vez de cambiarlo tú.

Si participas, sigues el [código de conducta](https://github.com/rgdevment/Tisty/blob/main/CODE_OF_CONDUCT.md). Está en inglés.

# Cerebro

Cerebro dibuja la vista de cerebro: un grafo de las tareas y los documentos de la persona, unidos por los enlaces que Tisty guarda entre ellos. La vista solo lee; no cambia nada.

## De dónde salen las uniones

- Cada tarea y cada documento es un nodo. Las uniones son los enlaces de Tisty: lo que un texto cita o menciona, lo que es parte de otra cosa, las etiquetas compartidas y lo que una tarea usa.
- Tisty enlaza lo que nombras con exactitud: un id solo, o un título entre comillas que lleve una sola cosa. Lo dudoso no se enlaza.
- `workspace_read` con `view: "links"` trae los vecinos de una tarea o un documento, por tipo de unión.

## Cómo ayudar a la persona

- Para que algo aparezca unido en la vista, nómbralo con exactitud al escribir, o ponlo como parte de la tarea o el documento que corresponde.
- No crees tareas ni documentos solo para unir otros: la vista muestra lo que la persona guarda, no lo adorna.
- Lo que ves en la vista lo ves también con las herramientas de Tisty; la vista no guarda nada aparte.

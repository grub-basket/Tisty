# Cerveau

Cerveau dessine la vue cerveau : un graphe des tâches et des documents de la personne, reliés par les liens que Tisty garde entre eux. La vue ne fait que lire ; elle ne change rien.

## D'où viennent les liens

- Chaque tâche et chaque document est un nœud. Les liens sont ceux de Tisty : ce qu'un texte cite ou mentionne, ce qui fait partie d'autre chose, les étiquettes partagées et ce qu'une tâche utilise.
- Tisty relie ce que tu nommes exactement : un id seul, ou un titre entre guillemets que porte une seule chose. Ce qui est douteux n'est pas relié.
- `workspace_read` avec `view: "links"` apporte les voisins d'une tâche ou d'un document, par type de lien.

## Aider la personne

- Pour qu'une chose apparaisse reliée dans la vue, nomme-la exactement en écrivant, ou mets-la comme partie de la tâche ou du document auquel elle appartient.
- Ne crée pas de tâches ni de documents seulement pour en relier d'autres : la vue montre ce que la personne garde, elle ne l'embellit pas.
- Ce que tu vois dans la vue, tu le vois aussi avec les outils de Tisty ; la vue ne garde rien à part.

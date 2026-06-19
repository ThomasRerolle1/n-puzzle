//à ce stade du projet tout est à faire.>


[x] Générer des puzzles
[x] Imprimer les puzzles dans le terminal

Pour l'instant nous imaginons à quoi pourrai ressembler ce projet:

En première instance, on doit coder le resolveur.
Mais à côté de ca il serai interressant de coder un testeur qui pourrai déplacer les tuiles pour 
vérifier en temps réél.



Le programme pourrait donner une suite d'instruction sous forme numéraire. Les tuiles ne pouvant aller
que dans une direction, le mouvement est self implied.

Pour tester si un coup est légal on regarde le chemin que doit emprunter la tuile et si c'est possible.

-> Première étape coder le mouvement.
-> Boite noire (l'algorythme de résolution est surement un backtraking)


pour l'algorythme A*
C'est un algorythme de recherche de chemin informé qui trouve le chemin le plus court entre
un état initial et un état but en utilisant une heuristique pour guider la recherche.

A chaque étape il évalue: f(n) = g(n) + h(n)

avec g(n) Coût réél depuis l'état initial jusqu'à n avec n le noeud actuel (il calcule le nombre de mouvements)
avec h(n)  Heuristique: estimation du cout restant pour arriver au but
    il existe beaucoup d'heuristiques differentes.
    1. Distance de Manhattan

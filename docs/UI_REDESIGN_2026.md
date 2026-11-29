# Interface SystemWorks — refonte violette (29 novembre 2026)

Le tableau de bord conserve les mesures, leurs états indisponibles, l’analyse, les réparations guidées et la navigation existants. La présentation donne la priorité à l’état du PC, puis aux quatre ressources et aux trois actions rapides. Le fond violet et les halos magenta/bleu reprennent la référence visuelle fournie par le propriétaire, sans copier ses cartes, icônes, textes ou fichiers.

## Réalisation

- `ui/redesign.css` définit les couleurs, la profondeur, les états de survol, le clavier, les deux thèmes et les tailles 800/1440 px. Les effets utilisent CSS uniquement et respectent la réduction du mouvement.
- Le bandeau emploie `scopeArtwork()`, une illustration SVG déjà présente dans `ui/icons.js` et créée pour SystemWorks. Les cartes continuent à afficher les données réelles, y compris les mesures indisponibles.
- Les accès rapides sont des boutons natifs et ouvrent les centres existants.
- Le contrôle de couleur forcée et le thème clair conservent un contraste lisible.

## Recherche des ressources

Consultés : [Aceternity UI](https://ui.aceternity.com/components), [Magic UI](https://magicui.design/), [Uiverse](https://uiverse.io/), [React Bits](https://reactbits.dev/), [Three.js](https://threejs.org/examples/), [GSAP](https://gsap.com/), [Poly Pizza](https://poly.pizza/), [CGTrader](https://www.cgtrader.com/free-3d-models), [LottieFiles](https://lottiefiles.com/) et [Rive](https://rive.app/community/). Aucun code, modèle, animation ou image de ces services n’a été importé : plusieurs composants demandent React, et les droits des ressources communautaires se vérifient œuvre par œuvre. La refonte n’ajoute donc aucune dépendance ni notice tierce.

## Validation

Exécuter `npm test` dans `tests/ui` avec un Chromium compatible. Les captures de contrôle ont été réalisées à 800 et 1440 px dans les thèmes sombre et clair avec les données synthétiques des tests. Les mesures et les interactions doivent être revalidées dans l’exécutable Tauri après compilation.

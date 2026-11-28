# Parcours visuel et clavier

Réutiliser depuis la racine le verrou Playwright de `tests/ui`.

```sh
npm ci --prefix tests/ui --ignore-scripts
npm exec --prefix tests/ui -- playwright install chromium
node --test tests/visual/dashboard.test.mjs
```

Pour utiliser un Chromium compatible déjà présent, définir
`PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH`. Ce test intercepte toutes les requêtes
et sert exclusivement les fichiers du dossier `ui` avec la CSP de Tauri.

Huit combinaisons couvrent FR/EN, thèmes clair/sombre, 800 × 820 à DPR 1,5 et
1225 × 864 à DPR 1. Le test vérifie l’absence de débordement horizontal, le
lien d’évitement, le focus après navigation clavier et l’ouverture des
éléments de preuve d’une alerte critique en Free. Aucun capteur ni aucune
réparation ne sont appelés. La mesure DPR émule la densité d’affichage dans
Chromium. La mise à l’échelle Windows, la restitution du clavier et de
Narrateur dans WebView2 restent à vérifier sur l’application installée.

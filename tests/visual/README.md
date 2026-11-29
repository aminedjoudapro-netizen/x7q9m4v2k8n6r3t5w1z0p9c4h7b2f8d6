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

Douze cas supplémentaires parcourent les modes simple et avancé à 1280 × 720, 1366 × 768, 1920 × 1080 et 2560 × 1440, à 100, 125 et 150 %. Chaque cas divise la résolution par le facteur pour calculer la fenêtre en pixels CSS et configure le DPR correspondant. Les assertions vérifient le rail, les commandes de la barre supérieure, le bouton d’analyse, le débordement et la CSP. Définir `SYSTEMWORKS_CAPTURE_DIR` pour conserver les 24 captures synthétiques de ces fenêtres.

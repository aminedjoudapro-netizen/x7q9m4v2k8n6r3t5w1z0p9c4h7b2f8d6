# Tests de l’historique et de la récupération

Depuis la racine du dépôt, avec Node.js 20 ou ultérieur et npm.

```sh
npm ci --prefix tests/ui --ignore-scripts
npm exec --prefix tests/ui -- playwright install chromium
npm test --prefix tests/ui
```

Sur Linux, si les bibliothèques système de Chromium manquent, utiliser la commande d’installation Playwright avec l’option `--with-deps` ou fournir un Chromium compatible avec `PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH`. Les résultats locaux vont dans `work/ui-tests/`, hors Git.

Les tests chargent les fichiers de production de `ui/` depuis un domaine intercepté dans Chromium. La CSP vient de `tauri.conf.json`. Chaque scénario refuse les requêtes hors des ressources embarquées, vérifie les violations de CSP et surveille les erreurs JavaScript. Le pont Tauri simulé utilise uniquement des rapports synthétiques en mémoire. Le scénario de restauration simule une erreur de lecture avant confirmation et le rechargement d’une sauvegarde après consentement.

Les parcours FR et EN à 800 et 1 440 px vérifient la navigation au clavier, le retour au bouton du rapport, l’état vide, les détails des anciens rapports sans traduction, le débordement horizontal, l’annulation par bouton et par Échap et le consentement explicite. Les textes techniques anglais d’un rapport affiché en français portent `lang="en"` pour les lecteurs d’écran. Le retour se place sur le bouton du rapport consulté dans l’historique. Si cette entrée a disparu, le titre de l’historique reçoit le focus.

Playwright 1.62.1 (Apache-2.0, [microsoft/playwright](https://github.com/microsoft/playwright)) est une dépendance de test verrouillée dans ce dossier. Il fournit des frappes clavier, un moteur Chromium et des assertions DOM reproductibles, sans impact sur les dépendances ou la consommation du client installé. Exécuter `npm audit --prefix tests/ui` pour consulter les avis applicables aux dépendances de test.

La validation dans l’application empaquetée reste à faire sur Windows avec WebView2 et un profil jetable. Elle couvre le pont IPC réel, la restitution de focus avec le navigateur et Narrateur, ainsi que la lecture et la restauration réelles de l’historique de test.

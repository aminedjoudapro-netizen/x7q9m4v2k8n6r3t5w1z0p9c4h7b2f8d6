# Tests de l’historique, de la récupération et de la recherche

Depuis la racine du dépôt, avec Node.js 20 ou ultérieur et npm.

```sh
npm ci --prefix tests/ui --ignore-scripts
npm exec --prefix tests/ui -- playwright install chromium
npm test --prefix tests/ui
```

Sur Linux, si les bibliothèques système de Chromium manquent, utiliser la commande d’installation Playwright avec l’option `--with-deps` ou fournir un Chromium compatible avec `PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH`. Les résultats locaux vont dans `work/ui-tests/`, hors Git.

Les tests chargent les fichiers de production de `ui/` depuis un domaine intercepté dans Chromium. La CSP vient de `tauri.conf.json`. Chaque scénario refuse les requêtes hors des ressources embarquées, vérifie les violations de CSP et surveille les erreurs JavaScript. Le pont Tauri simulé utilise uniquement des rapports synthétiques en mémoire. Le scénario de restauration simule une erreur de lecture avant confirmation et le rechargement d’une sauvegarde après consentement.

Les parcours FR et EN à 800 et 1 440 px vérifient la navigation au clavier, le retour au bouton du rapport, l’état vide, les détails des anciens rapports sans traduction, le débordement horizontal, l’annulation par bouton et par Échap et le consentement explicite. Les textes techniques anglais d’un rapport affiché en français portent `lang="en"` pour les lecteurs d’écran. Le retour se place sur le bouton du rapport consulté dans l’historique. Si cette entrée a disparu, le titre de l’historique reçoit le focus.

Les tests d’extraits vérifient la langue des titres et recommandations dans le tableau de bord et celle des titres de constats et noms de vérifications dans la recherche. Les jeux de données incluent un rapport ancien sans traduction, un rapport bilingue, des traductions partielles ou vides et une recommandation absente. Les tests ouvrent les constats au clavier, filtrent la recherche et vérifient le focus dans les détails.

Playwright 1.62.1 (Apache-2.0, [microsoft/playwright](https://github.com/microsoft/playwright)) est une dépendance de test verrouillée dans ce dossier. Il fournit des frappes clavier, un moteur Chromium et des assertions DOM reproductibles, sans impact sur les dépendances ou la consommation du client installé. Exécuter `npm audit --prefix tests/ui` pour consulter les avis applicables aux dépendances de test.

La validation dans l’application empaquetée reste à faire sur Windows avec WebView2 et un profil jetable. Elle couvre le pont IPC réel, la restitution de focus, ainsi que la lecture et la restauration réelles de l’historique de test. Les assertions Playwright établissent la langue dans le DOM et le nom accessible. Avec Narrateur et les voix française et anglaise installées, vérifier la prononciation des résultats et le changement de voix au sein d’un bouton mêlant les deux langues.

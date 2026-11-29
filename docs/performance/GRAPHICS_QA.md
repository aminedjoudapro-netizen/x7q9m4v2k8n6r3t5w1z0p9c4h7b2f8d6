# Qualification graphique Windows — 29 novembre 2026

## Méthode

`tests/ui/measure-graphics.mjs` ouvre SystemWorks dans Edge avec les sources locales et les données synthétiques de la fixture. Il mesure durant 20 à 120 secondes les temps CPU de la famille de processus Edge, sa mémoire de travail cumulée, le tas JavaScript du renderer, le nombre de nœuds DOM, le débordement horizontal et les intervalles `requestAnimationFrame` pendant trois secondes avec des mouvements de pointeur synthétiques. Le navigateur est fermé après chaque mesure.

Exemple, depuis `tests/ui` :

```powershell
$env:PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH='C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'
node measure-graphics.mjs --seconds 20 --tier auto --width 1440
node measure-graphics.mjs --seconds 20 --tier low --width 800
node measure-graphics.mjs --seconds 20 --tier high --width 1440
node measure-graphics.mjs --seconds 20 --tier off --width 1440
```

Ces chiffres ne représentent pas la consommation exclusive de Tauri. Le CPU et la mémoire incluent les processus de navigateur nécessaires au test. L'intervalle rAF mesure la cadence observée sur cette machine, pas le coût de rendu de chaque image ; il faut comparer les mêmes conditions. Les rapports de mesure sont locaux et ne contiennent aucun identifiant de PC.

## Base observée avant intégration de la scène

Révision `1ff719c`, Edge `158.0.4370.45`, fenêtre 1440 × 820, 20,01 s, mode auto : scène absente, 331 nœuds DOM, 3,12 Mio de tas JavaScript renderer, 410,76 Mio de mémoire Edge totale, 3,38 % du CPU de la machine (27,06 % d'un cœur), intervalle rAF médian 6,9 ms et P95 7 ms, aucun intervalle supérieur à 32 ms, aucun débordement horizontal. Les données proviennent de l'exécution réelle du script ; cette base sert seulement à mesurer l'écart après intégration.

## Contrôles requis après intégration

Exécuter les quatre modes graphiques et la préférence de réduction des animations à 800 et 1440 px. Vérifier un GPU intégré, un GPU inconnu et un type de disque inconnu sans illustration trompeuse. Après chaque navigation, la scène précédente doit être retirée et ses observateurs déconnectés. Les cartes doivent conserver leurs pourcentages réels et un accès clavier aux détails.

## Mesures sur la première intégration

Révision `ce564e8` (même code de rendu que `65e6bb7`), Edge 158, 1440 × 820, 20 secondes par mode, exécutions séquentielles :

| Mode | CPU famille Edge, % machine | Mémoire de travail Edge | Tas JS renderer | Scène | Intervalle rAF P95 |
|---|---:|---:|---:|---|---:|
| Désactivé | 4,01 % | 409,70 Mio | 3,08 Mio | absente | 7,0 ms |
| Économe | 6,17 % | 418,08 Mio | 3,11 Mio | basique | 7,1 ms |
| Automatique | 8,73 % | 435,27 Mio | 3,03 Mio | équilibrée | 7,1 ms |
| Élevé | 12,75 % | 499,18 Mio | 2,23 Mio | animée | 7,1 ms |

Aucun intervalle rAF de plus de 32 ms ni débordement horizontal dans ces quatre runs. Le mode Auto consomme environ 4,72 points de CPU machine et 25,57 Mio de mémoire Edge de plus que le mode désactivé ; le mode Élevé, 8,74 points et 89,48 Mio. Un run séparé à 800 px en mode Élevé avec réduction du mouvement a basculé la scène en mode économe, sans débordement ; son CPU mesuré était 0,09 % et ne se compare pas directement aux runs 1440 px. Ces mesures ont conduit à abaisser la cadence et la résolution du fond Auto après la révision mesurée. Une nouvelle mesure du réglage réduit est nécessaire.

Les 60 tests UI (48 existants et 12 nouveaux) ont réussi aux largeurs 800 et 1440 px après intégration. La capture 800 px a révélé que le petit libellé `Image d’exemple` était coupé dans certaines cartes. La révision `d84d32e` limite sa largeur et le répartit sur deux lignes ; la nouvelle capture 800 px montre le texte entier.

# Contrat IPC Tauri

Depuis la racine du dépôt, avec Python 3.11 ou plus récent.

```sh
python3 tools/ipc-contract/check_ipc_contract.py .
python3 tools/ipc-contract/test_ipc_contract.py -v
```

Le contrôle hors ligne lit la configuration et vérifie la capability locale de
la fenêtre `main`, les quatre permissions, leur correspondance avec le
manifeste et le handler Rust, ainsi que la CSP de production. Les tests copient
les fichiers versionnés dans des répertoires temporaires et modifient uniquement
ces copies. Un écart renvoie le code 1 et identifie la partie à revoir.

Le protocole d’actifs doit rester désactivé et Tauri doit pouvoir compléter la
CSP. Pour ces deux options, le contrôle accepte les noms camelCase et leurs
alias à tirets. Déclarer les deux noms d’une même option est une erreur, même
si les valeurs sont identiques.

Le garde-fou suit la forme actuelle du projet. Une capability réorganisée, un
fichier de permission ou une directive CSP supplémentaire peuvent être signalés
même avec un périmètre équivalent ou plus strict. Les listes Rust sont lues
sous leur forme littérale actuelle. Une refactorisation de leur syntaxe demande
une revue du contrôleur. La CSP de développement, les substitutions apportées
par l'environnement de compilation et le comportement de WebView2 restent à
valider séparément. Les paramètres et le consentement des commandes relèvent
des tests d'intégration Windows.

# Contrat IPC Tauri

Depuis la racine du dépôt, avec Python 3.11 ou plus récent.

```sh
python3 tools/ipc-contract/check_ipc_contract.py .
python3 tools/ipc-contract/test_ipc_contract.py -v
```

Le contrôle hors ligne lit la configuration et vérifie la capability locale de
la fenêtre `main`, les permissions, leur correspondance avec le
manifeste et le handler Rust, ainsi que la CSP de production. Les tests copient
les fichiers versionnés dans des répertoires temporaires et modifient uniquement
ces copies. Un écart renvoie le code 1 et identifie la partie à revoir.

Le contrôle accepte le contrat historique de quatre commandes et la version
Compte. La version Compte ajoute uniquement `account`, avec la permission
`allow-account` dans la capability locale de `main`, une définition générée
non étendue et l’enregistrement correspondant dans le manifeste et le handler.
La signature attend un argument `request` de type `serde_json::Value` et
accepte un handle Tauri injecté. Les permissions de shell, de lecture arbitraire
des fichiers et toute permission supplémentaire font échouer le contrôle.

Pour vérifier une intégration qui doit déjà exposer Compte, utiliser la variante
qui exige la présence de la commande dans chaque déclaration.

```sh
python3 tools/ipc-contract/check_ipc_contract.py . --require-account
```

Le contrat Refonte complète le contrat Compte avec `performance_sample()`, `optimization_snapshot()` et
`dns_repair({confirmed: boolean})`. Il exige leur présence conjointe dans la
capability locale, le manifeste, le handler et les trois fichiers de permissions
générés. Le seul paramètre provenant du frontend est `confirmed` pour le DNS.
Les trois commandes acceptent un handle Tauri injecté. Le contrôle continue
d’accepter les deux contrats précédents par défaut et rejette un contrat
Refonte partiellement déclaré.

```sh
python3 tools/ipc-contract/check_ipc_contract.py . --require-editions
```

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
des tests d'intégration Windows, dont la validation du contenu du JSON
`account`, le traitement local du compte et les refus d’accès. Les signatures
Rust sont lues statiquement. L’autorisation native et le consentement effectif
relèvent des tests décrits dans [tests/editions](../../tests/editions/README.md).

Le profil `--require-maintenance` exige les douze commandes du client transmis, y compris les deux actions de maintenance. Il vérifie également les paramètres de `scan`, `service_repair` et `cleanup_staging`. Le mode automatique reconnaît ces groupes dans les permissions déclarées et contrôle leur enregistrement complet. Utiliser le profil strict pour la branche actuelle.

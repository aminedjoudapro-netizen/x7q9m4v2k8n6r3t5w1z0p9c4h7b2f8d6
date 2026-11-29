# Validation des éditions et des garde-fous

Depuis la racine du dépôt, utiliser Python 3.11+ et Node.js 20+.

```sh
python3 -B tools/ipc-contract/test_ipc_contract.py -v
node --test tests/editions/*.test.mjs
```

Les appels directs simulés couvrent l’absence, l’invalidité et l’expiration
d’une licence, une édition insuffisante, une édition prétendue par le
frontend, le consentement DNS et les sept éditions. Les entrées
invalides sont des états de fixture. Le pont ne décode aucun jeton et les
effets restent des compteurs en mémoire. Le scénario visuel vérifie l’accès
gratuit aux alertes critiques à partir des vrais fichiers d’interface.
[Parcours visuel](../visual/README.md)

À partir du contrat natif Refonte, exécuter également le contrôle strict.

```sh
python3 -B tools/ipc-contract/check_ipc_contract.py . --require-editions
SYSTEMWORKS_REQUIRE_EDITION_CONTRACT=1 node --test tests/editions/native-policy.test.mjs
```

Le contrôle de source lit la matrice réellement versionnée et vérifie dans
les répartiteurs que le consentement et la licence émanant du stockage local
précèdent l’appel aux opérations. Il suit la forme actuelle de ces fonctions.
Une refactorisation du dispatch peut demander une adaptation du test. Sur
les révisions historiques, seuls ces tests structurels sont ignorés.

## Pont WebView2 Windows

Utiliser un compte Windows de laboratoire et un binaire de test construit
depuis la révision qui passe `--require-editions`. Préparer des profils
jetables distincts avec absence de preuve, preuve invalide ou expirée, puis
des preuves de test valides pour chacune des six éditions payantes. Préparer une preuve
expirée avec une échéance passée naturellement, sans modifier l’horloge.
Réutiliser les dépendances Playwright verrouillées de `tests/ui`.

Démarrer manuellement le client avec `--validation-profile` et un endpoint
CDP réservé à la boucle locale sur un port libre du poste de laboratoire.
Fermer la session de débogage après la validation.

```powershell
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-address=127.0.0.1 --remote-debugging-port=9327'
Start-Process .\target\release\SystemWorks.exe -ArgumentList '--validation-profile'
$env:SYSTEMWORKS_TEST_CDP = 'http://127.0.0.1:9327'
$env:SYSTEMWORKS_TEST_EDITION = 'Free'
node --test tests/editions/webview2.test.mjs
```

Relancer avec l’édition attendue pour chaque profil de test. La suite se
connecte uniquement à une fenêtre Tauri locale, lit le compte puis invoque
directement `performance_sample` et `optimization_snapshot`. En Free, le client doit refuser avec
`edition_required`, même si les arguments prétendent représenter
Professional. Pour une édition payante valide, le résultat doit respecter le
contrat de mesures, y compris les capteurs indisponibles, et le classement
des cinq plus grands ensembles de travail accessibles au maximum. L’état du compte
peut initialiser le magasin du profil de validation.

Les appels natifs à `dns_repair` restent exclus de cette suite, car une
régression pourrait provoquer un vidage réel du cache. Les refus de cette
commande doivent être confirmés au niveau natif avec un double de test
sans effet système. Toute qualification Windows reste à effectuer sur le
poste de laboratoire. Aucun workflow hébergé n’est requis.

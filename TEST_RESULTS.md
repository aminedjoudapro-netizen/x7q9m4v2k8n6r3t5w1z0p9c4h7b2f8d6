# Preuves et qualification

La précédente livraison dispose du rapport docs/validation/refonte-windows.md et des résultats de la PR 48. Lors de la livraison commerciale, 44 tests UI, 15 tests Node éditions, 40 tests IPC et 23 tests paquet ont été exécutés. Les résultats et limites natifs sont décrits dans la PR 48.

Les journaux locaux de la maintenance indiquent une suite Rust terminée et 46 tests UI réussis, ainsi que deux tests du plan de service réussis. Ces journaux précèdent certaines modifications. Ils ne prouvent pas la validation de tout le HEAD transmis. Le Cloud doit exécuter les suites sur son SHA et consigner commande, environnement et résultat.

Restent notamment à qualifier sur la nouvelle branche : intervention sur service, nettoyage de staging, scans complets et personnalisés, matrice élargie des droits, rendu de toutes les pages et compatibilité Windows 11. Les tests de modifications sensibles passent en VM.

## Tranche Cloud du 29 novembre · #54

Révision applicative `8b6eca98fa4e2f0eb660eadfdae9e53b4b4f3096`, issue de `63984f3`. Debian 13 x86-64, Rust/Cargo 1.100.0, Python 3.12.14, Node 24.22.3, Playwright 1.62.1 et Chromium 156.0.8078.79. Sur la révision de départ, 48/48 parcours UI passaient, mais 9/40 tests du contrôleur IPC échouaient. Commandes d’installation et de reproduction dans BUILD.md.

| Contrôle exécuté | Résultat sur la tranche |
|---|---|
| `tools/validate-cloud.sh --windows-gnu` | Succès de bout en bout. Les lignes suivantes détaillent les suites. |
| `check_ipc_contract.py . --require-maintenance` et `test_ipc_contract.py` | 12 commandes conformes, 43/43 tests. |
| `check_package.py .` et `test_package.py` | 23/23. Deux exécutables clients déclarés, trois notices, 243 composants et 457 membres ZIP. |
| Contrats de conception, simulation de facturation, éditions Node | 10/10, 2/2 et 15/15 exécutés. Un test additionnel WebView2 ignoré faute d’instance Windows réelle. |
| Rust portable, verrous de chaque crate | Corrélation 15/15 avec doctest, export expurgé 9/9. |
| `npm test --prefix tests/ui -- --workers=2` | 56/56 parcours avec pont synthétique, y compris le scan standard après avoir choisi un scan personnalisé en avancé, le retour de focus, la langue des preuves, le consentement et les anciens rapports. |
| `node --test tests/visual/dashboard.test.mjs` | 20/20. Les huit parcours historiques FR/EN et les douze combinaisons résolution/échelle passent. 24 captures des deux modes générées localement. L’examen à 1280 × 720 / 125 % a conduit à corriger le nom rogné dans le rail et à ajouter une assertion de largeur. |
| `cargo build --locked --release --target x86_64-pc-windows-gnu` puis `cargo test --locked --release --no-run --target x86_64-pc-windows-gnu` | Client PE32+ x64 et exécutables des tests liés avec MinGW-w64. |
| Tests des exécutables Windows sous Wine 10.0 | 66 tests de bibliothèque, 2 du client et 4 scénarios de récupération réussis. 3 tests de télémétrie ou de benchmark matériel explicitement ignorés. Les trois tests de nettoyage passent, y compris le lien physique et le refus en présence d’un écrivain. |
| `cargo-deny --locked check --show-stats` 0.22.2 et `npm audit --prefix tests/ui` | RustSec, licences et sources sans erreur. Six avertissements pour des versions multiples de crates. npm indique zéro avis connu pour les dépendances de test au moment du contrôle. |

L’exécution Wine utilise `cargo test --locked --release --target x86_64-pc-windows-gnu -- --test-threads=1` avec `CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER` pointant vers Wine 64 et un `WINEPREFIX` jetable initialisé. Une première exécution avant la fin de la configuration du profil a échoué dans neuf cas de compte/essai. Après initialisation du même profil et sans modification applicative, ces neuf cas passent dans la suite complète. Ce résultat qualifie l’émulation. Les trois tests de matériel, le comportement de NTFS, le runtime WebView2, MSVC, l’installateur et les interventions Windows réelles relèvent de la recette VM. [Audit et recette Bureau](docs/validation/audit-relais-52.md)

# Compilation et validation

Installer Rust MSVC, Visual Studio Build Tools C++, Windows SDK, WebView2, PowerShell 7.2+, Node.js et Python. Les versions et dépendances applicatives sont verrouillées dans les fichiers Cargo et npm.

Depuis la racine : cargo test --locked --release puis cargo build --locked --release. La clé publique de signature choisie au build doit correspondre à l’environnement documenté dans docs/OFFLINE_LICENSE.md. Les clés privées restent hors dépôt.

Interface : npm ci --prefix tests/ui puis npm test --prefix tests/ui. PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH permet d’utiliser Edge local. Vérifications complémentaires dans tools/ipc-contract, tools/package-audit et tests/editions. Voir TEST_RESULTS.md pour les résultats historiques.

Livraison locale validée : pwsh -File tools/release-local.ps1. Le script compile, teste, vérifie le hash et gère le remplacement différé si le fichier du Bureau est ouvert. Sauvegarder la version actuelle avant la livraison. Vérifier aussi l’interface et l’installateur. Les contrôles sensibles doivent être exercés dans un environnement isolé.

Le workflow .github/workflows/windows-validation.yml exige un déclenchement manuel et la confirmation du coût nul. Aucun runner avec accès administrateur au poste principal ne doit être ajouté.

## Vérifier une branche dans le Cloud Linux

Avec Bash, Rust 1.100.0, Python 3.11+ avec `jsonschema`, Node 20+ et Chromium, exécuter depuis la racine. Les fichiers produits sous `work/` restent locaux.

```sh
npm ci --prefix tests/ui --ignore-scripts --no-audit
export PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH="$(command -v chromium)"
export SYSTEMWORKS_CAPTURE_DIR="$PWD/work/ui-captures"
tools/validate-cloud.sh
```

Pour compiler aussi le client PE x64 et ses exécutables de tests depuis Linux, installer la cible Rust `x86_64-pc-windows-gnu` et les outils MinGW-w64 x64 (GCC, binutils, en-têtes et bibliothèques), puis lancer `tools/validate-cloud.sh --windows-gnu`. Les captures proviennent du frontend embarqué avec un pont synthétique. La construction MSVC, l’exécution Windows et la livraison Bureau suivent la procédure en tête du document.

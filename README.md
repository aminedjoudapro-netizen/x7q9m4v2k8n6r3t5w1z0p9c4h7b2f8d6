# SystemWorks

Application Windows locale de diagnostic matériel et système. Cette version de développement permet d’exécuter une analyse en lecture seule, d’inspecter ses preuves, de consulter vingt rapports récents et de restaurer une génération précédente d’historique lorsque celle-ci est disponible. Interface français/anglais. Le modèle commercial et les réparations privilégiées restent en développement.

## Utiliser l’application

Après compilation, ouvrir target/release/SystemWorks.exe sur Windows x64 avec le runtime Microsoft Edge WebView2 présent. L’installateur par utilisateur se trouve dans dist/ après packaging. Pour un rapport ponctuel en JSON, exécuter sw-report.exe depuis un terminal. La CLI ne modifie pas l’historique du bureau. Le rapport peut contenir des informations sur le poste.

Dans le tableau de bord, lancer l’analyse. Une information indisponible signifie que la sonde ne fournit pas cette valeur. Dans les diagnostics, lire les détails et la portée d’une observation avant toute intervention. Les événements répétés peuvent justifier une investigation sans prouver la cause. L’écran de récupération permet de confirmer la restauration de la génération précédente. Cette opération concerne uniquement les rapports SystemWorks.

## Construire depuis les sources

Prérequis utilisés : Rust stable MSVC x64 1.100.0, Visual Studio Build Tools C++ x64, Windows SDK et runtime Evergreen WebView2. Python 3.11+ pour la nomenclature et NSIS 3.13 pour l’installateur. Le graphe Rust est verrouillé. L’interface est embarquée directement, sans serveur, compilation npm ni compte utilisateur en ligne.

```powershell
cargo fetch --locked --target x86_64-pc-windows-msvc
cargo test --release --locked
cargo build --release --locked
python tools/notices.py
New-Item -Force -ItemType Directory dist
makensis packaging/setup.nsi
```

Le magasin de rapports du bureau se trouve sous %LOCALAPPDATA%/local.systemworks.desktop/reports. La désinstallation conserve les rapports du compte. L’utilisateur peut les supprimer après sauvegarde si souhaité. Les informations de l’application, y compris son magasin WebView2, sont locales.

Consulter [l’état de validation](STATUS.md), [les tests](TESTING.md), [les évaluations open source](docs/OPEN_SOURCE_EVALUATION.md), [le catalogue de réparation](docs/REPAIR_CATALOG.md) et [la feuille de route](ROADMAP.md).

## Livraison locale sur le Bureau

La commande PowerShell 7 `pwsh -File tools/release-local.ps1` teste, compile et dépose SystemWorks.exe directement sur le Bureau Windows du compte courant. Le script compare les empreintes avant et après remplacement. Si le programme est verrouillé, fermer sa fenêtre et relancer la livraison. Les rapports de l’utilisateur restent dans le profil local.

# Validation Windows

Le workflow `Validation Windows` s’exécute sur demande depuis `main` après intégration. Il audite le graphe verrouillé avec `deny.toml`, puis teste et compile SystemWorks en profil release pour `x86_64-pc-windows-msvc`. L’audit contrôle les avis RustSec, les licences, les sources et les restrictions de dépendances. Une erreur d’audit fait échouer le workflow et les étapes Windows continuent pour fournir leur propre résultat.

Le job dispose de 30 minutes. Un nouveau job remplace le précédent. Le jeton GitHub permet uniquement de lire le dépôt et le checkout retire les identifiants après récupération. Les résultats figurent dans le journal Actions. Aucun binaire, cache ni rapport de poste n’est téléversé.

## Confirmer le coût avant lancement

- **Runner standard (`github-hosted`)**. Dans les paramètres de facturation du propriétaire du dépôt, vérifier le quota de calcul inclus restant et sa consommation en cours. Confirmer qu’un job `windows-2025` de 30 minutes au maximum, avec le tarif Windows et les arrondis applicables, reste entièrement couvert. Vérifier qu’un budget bloquant empêche la consommation payante. Une simple alerte de budget ne bloque pas la facturation. [Usage Actions](https://docs.github.com/en/actions/concepts/billing-and-usage), [tarifs des runners](https://docs.github.com/en/billing/reference/actions-runner-pricing), [budgets](https://docs.github.com/en/billing/how-tos/set-up-budgets).
- **Runner dédié (`self-hosted`)**. Vérifier que l’infrastructure existante n’engendre aucun coût supplémentaire et que la politique GitHub applicable autorise son usage. Choisir un runner Windows x64 éphémère dédié à SystemWorks, enregistré pour le dépôt et étiqueté `systemworks-ci` en plus de ses labels par défaut. Prévoir Git, PowerShell 7, `tar.exe`, Rustup, Visual Studio 2022 ou ultérieur avec les outils C++ x64 et le SDK Windows. Utiliser un runner Actions de version 2.327.1 ou ultérieure. Le compte d’exécution doit être non privilégié et dépourvu de données personnelles et d’identifiants persistants. [Runners auto-hébergés](https://docs.github.com/en/actions/hosting-your-own-runners/managing-self-hosted-runners/about-self-hosted-runners), [prérequis de checkout v7](https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/README.md).

Après vérification, ouvrir **Actions → Validation Windows → Run workflow** sur `main`, sélectionner le runner contrôlé et cocher `zero_cost_confirmed`. La confirmation est désactivée par défaut et doit être renouvelée pour chaque exécution. Reporter le lien du run et les résultats à l’équipe. [Déclenchement manuel](https://docs.github.com/en/actions/managing-workflow-runs-and-deployments/managing-workflow-runs/manually-running-a-workflow).

## Provenance

- `actions/checkout` est épinglée au commit `3d3c42e5aac5ba805825da76410c181273ba90b1` de la release officielle v7.0.1. [Release](https://github.com/actions/checkout/releases/tag/v7.0.1).
- Rust 1.100.0 MSVC x64 est installé depuis la distribution officielle Rustup, conformément à la recette du projet. L’image hébergée Windows Server 2025 reçoit les mises à jour de GitHub. Le journal indique la version du SDK réellement chargée. [Distribution Rust](https://static.rust-lang.org/dist/channel-rust-1.100.0.toml), [image Windows Server 2025](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md).
- L’archive Windows x64 de `cargo-deny` 0.22.2 provient de la release Embark Studios et son SHA-256 est vérifié avant extraction. Les avis RustSec sont actualisés à chaque audit. [Release et empreintes](https://github.com/EmbarkStudios/cargo-deny/releases/tag/0.22.2).

## Vérifications de la PR

Sous Linux, le YAML a été validé par actionlint 1.7.12 et les scripts inclus par le parseur de PowerShell 7.7.0. Les empreintes des archives de validation et de l’archive Windows de `cargo-deny` ont été vérifiées.

L’audit `cargo-deny --locked check --show-stats` exécuté sous Linux a contrôlé le graphe Windows MSVC sélectionné par `deny.toml` en 10,2 secondes. Les quatre contrôles sont passés. La politique signale cinq bibliothèques présentes en plusieurs versions et aucun avis RustSec sur le graphe contrôlé.

La compilation et les tests sur Windows restent à exécuter. L’intégration Cloud a reçu un HTTP 403 lors de la vérification des permissions Actions, des runners dédiés et de la facturation. Faute de preuve de coût additionnel nul, aucun workflow n’a été lancé.

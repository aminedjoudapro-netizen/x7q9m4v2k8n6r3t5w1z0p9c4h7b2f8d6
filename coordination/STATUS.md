# Relais local et Cloud

Le dépôt privé aminedjoudapro-netizen/x7q9m4v2k8n6r3t5w1z0p9c4h7b2f8d6 est la référence commune. La branche main contient les sources du client Rust/Tauri, les collecteurs réels Windows, le tableau de bord bilingue, la récupération bornée, Cargo.lock, la politique de licences et la recette de construction. Les captures, profils de test, rapports personnels et clés restent locaux.

| Responsable | Périmètre attribué | Fichiers réservés par mission |
|---|---|---|
| Direction locale | IPC, stockage, intégration, versionnement, installateur et validation Windows | src/main.rs, src/lib.rs, src/recovery.rs, packaging/, manifestes et verrous |
| Local diagnostic | Espace libre réellement insuffisant sur le volume Windows, preuve bilingue | src/storage_diagnostic.rs |
| Local réparation | Tests d’interruption, refus et récupération sur fichiers jetables | tests/recovery_scenarios.rs |
| Local tests et performances | Banc CLI Windows, mesures et validation d’un vrai rapport | tools/benchmark.ps1, docs/validation/windows-cli.md |
| Direction Cloud | Pilotage des trois missions Cloud, revue et communication par issue centrale | coordination via commentaires GitHub |
| Cloud interface | Tests UI reproductibles et accessibilité de l’historique | tests/ui/, ui/reports.js, styles ciblés |
| Cloud analyse | Moteur de corrélation pur, sans dépendance système ni accès au poste | crates/correlation/ |
| Cloud sécurité et CI | Chaîne de compilation et contrôle des dépendances avec plafond financier nul | .github/workflows/, docs/ci/ |

Prendre une mission exclusivement via son issue. La prise en charge Cloud est confirmée par un commentaire signé du compte exécutant, accompagné de la branche et du label in-progress. Une issue ready peut être récupérée dès que le deuxième environnement dispose d’un accès en lecture et écriture au dépôt. Son démarrage effectif dépend de sa session et de ses autorisations.

Les décisions partagées vont dans CODEX-COORDINATION. Les détails d’avancement restent dans chaque issue. Vérifier les commentaires, PR et SHA à l’ouverture de toute session active et après chaque livraison. Le responsable local tranche les conflits et accepte les PR uniquement après revue et vérification des résultats.

### Reprise locale de la refonte

Codex Cloud a épuisé son quota. La direction locale reprend les missions 40 à 43 et la revue des contributions 36 à 39 dans `local/redesign-integration`. Les quatre vues utilisent les commandes natives de mesure et de réparation. L’accès gratuit conserve les preuves de diagnostic. La qualification de la purge DNS sur une VM jetable et les essais sur Windows 11 restent ouverts.

## Relais du 29 novembre 2026

Le Cloud redevient responsable du développement principal. PROJECT_STATUS.md et HANDOFF.md font autorité pour ce relais. Mission GitHub 52, branche local/verified-windows-maintenance, PR brouillon 53. La PR 48 reste ouverte. Aucun démarrage Cloud n’a été confirmé.

**Prise en charge confirmée.** La branche `cloud/52-audit-accueil` porte la première tranche #54 de la mission #52. L’audit, les résultats et les cas à vérifier sur Windows sont versionnés. [Rapport de transmission](../docs/validation/audit-relais-52.md) · [Mission](https://github.com/aminedjoudapro-netizen/x7q9m4v2k8n6r3t5w1z0p9c4h7b2f8d6/issues/52)

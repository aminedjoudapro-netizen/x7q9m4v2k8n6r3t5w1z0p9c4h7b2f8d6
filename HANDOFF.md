# Transmission à Codex Cloud

Lire CLOUD_BRIEF.md, PROJECT_STATUS.md, TASKS.md, BUILD.md, TEST_RESULTS.md, AGENTS.md, coordination/ARCHITECTURE.md et l’issue CODEX-COORDINATION.

Le Bureau devient coordinateur et validateur Windows. Le Cloud réalise l’audit et le développement principal. Le budget additionnel reste nul. Le modèle et le niveau de raisonnement doivent être choisis dans la configuration Cloud disponible. Le Bureau ne peut pas imposer une capacité indisponible.

Partir de local/verified-windows-maintenance pour inspecter les travaux hérités, comparer à main et à la PR 48. Créer une branche distincte pour chaque livraison. Récupérer une mission via son issue, décrire le résultat et les tests exécutés, puis ouvrir une PR. La validation native, les mesures réelles et la livraison Bureau sont coordonnées ici.

Les images fournies par le propriétaire restent locales. Direction visuelle : simplicité de PC Manager, cohérence de Linear, organisation des actions de maintenance de CleanMyMac et lisibilité de Malwarebytes. Identité originale SystemWorks, mode simple par défaut, détails techniques progressifs, couleurs sobres, absence de chiffres inventés.

Le Cloud doit signaler les tests qui nécessitent Windows interactif, une VM ou du matériel physique. Les scripts locaux et les profils de validation préservent le poste utilisateur. Les Actions restent à déclenchement manuel avec vérification du coût additionnel nul.

## Travaux dans les espaces locaux
- verified-windows, commit 8c9712e, 4 chemins modifiés ou non suivis. Vérifier avant récupération.
- real-telemetry, commit 3f7b944, 1 chemins modifiés ou non suivis. Vérifier avant récupération.
- gaming-history, commit 8c9712e, 3 chemins modifiés ou non suivis. Vérifier avant récupération.
- subscription-polish, commit 43958bf, 0 chemins modifiés ou non suivis. Vérifier avant récupération.

### Retour de la première tranche Cloud

Mission #52 en cours, livraison #54 sur `cloud/52-audit-accueil` depuis `63984f3`. Le rapport donne les écarts de #48 et #53 ainsi que les scénarios à exécuter en VM. La revue croisée demandée porte sur la présentation des preuves, les contrôles incomplets, le consentement, la récupération et le comportement si le tray est indisponible. [Audit](docs/validation/audit-relais-52.md) · [Résultats](TEST_RESULTS.md)

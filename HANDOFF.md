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

## Démarrage du nouveau Cloud

Adresse actuelle https://github.com/aminedjoudapro-netizen/x7q9m4v2k8n6r3t5w1z0p9c4h7b2f8d6. Dépôt privé, accès GitHub autorisé requis. Partir de local/publication-preparation et consulter PUBLICATION_AUDIT.md avant toute publication. Le journal local privé d’audit ne doit jamais être ajouté au dépôt.

Le Bureau possède la qualification MSVC/WebView2, les moteurs natifs d’intervention et la livraison. Le Cloud possède l’interface, ses parcours, l’infrastructure commerciale et les travaux déléguables. Confirmer dans CODEX-COORDINATION les fichiers réservés avant modification. Ne pas lancer une intervention sensible sur le poste réel. La priorité immédiate de diffusion est l’expurgation complète des données personnelles historiques. La refonte UX et les modules manquants sont détaillés dans TASKS.md et CLOUD_BRIEF.md.

## Distribution à 0 €

Dépôt public confirmé par le propriétaire. Lire docs/DISTRIBUTION_ZERO_COST.md. Priorité Cloud : manifeste et génération MSIX, compatibilité Tauri/WebView2, droits natifs et sept offres. Aucun achat ni soumission Store autorisé. Le Bureau qualifie sur Windows/VM les paquets et les moteurs.

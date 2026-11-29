# État du projet au 29 novembre 2026

Dépôt privé aminedjoudapro-netizen/SystemWorks. Branche principale main. Branche de développement local/verified-windows-maintenance. La PR 48 contient la précédente livraison commerciale. La branche de développement conserve aussi des travaux de maintenance non qualifiés pour livraison.

Le client existant utilise Rust, Tauri 2, Windows API et JavaScript/CSS sans framework. Cargo.lock et tests/ui/package-lock.json verrouillent les dépendances. Les comptes sont locaux. Les licences Ed25519 sont vérifiées côté Rust. Les sept offres existent, le paiement est un simulateur propriétaire hors ligne. Le suivi multiposte et un serveur de facturation sont absents.

La dernière version livrée porte le SHA-256 889AABDD3C9550ABE2F6ABE21ABEE621C4A07A011B2FC9D9351B65C114F83A9D. Elle fournit des scans Windows, les procédures guidées, la restauration de l’historique, les mesures matérielles, les abonnements, les essais signés et la surveillance native facultative. Les essais documentés sont dans docs/validation et docs/COMMERCIAL.md.

Les changements suivants sont transmis comme travaux à revoir : niveaux de scan, contrôles Windows supplémentaires, corrélation des arrêts, plan de démarrage des services, suppression de doublons temporaires internes, RAM/réseau enrichis et catégories Particuliers/Entreprises. Le succès de tests existants ne vaut pas qualification de l’ensemble de ces modifications. Examiner TEST_RESULTS.md et chaque diff.

Les autres worktrees locaux peuvent contenir des travaux partiels. Leur statut sera inventorié dans HANDOFF.md. Ne jamais remplacer le binaire du Bureau à partir de cette branche avant validation.

## Première livraison Cloud · #54

La mission #52 a démarré sur `cloud/52-audit-accueil`. Le commit applicatif `8b6eca9` introduit l’accueil Simple / Avancé et les premiers correctifs du relais. La PR #48 est déjà incluse dans #53. Le binaire de référence du Bureau reste celui identifié ci-dessus jusqu’à sa décision de livraison. [Audit et qualification](docs/validation/audit-relais-52.md) · [Résultats Cloud](TEST_RESULTS.md)

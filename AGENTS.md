# Développement SystemWorks

Maximum trois sous-agents, profondeur un. Utiliser des worktrees et branches dédiés. Le responsable principal maintient Cargo.toml, Cargo.lock, stockage, IPC, packaging, politiques de sécurité et notices. L’ingénieur Windows possède src/windows.rs et le catalogue. L’ingénieur fiabilité possède src/hardware.rs et les benchmarks. L’ingénieur produit possède ui/ et les tests de parcours.

Documenter les changements d’interface avant intégration. Demander une revue croisée sur les preuves d’un diagnostic, les erreurs et les états indisponibles. Tout ajout de dépendance implique revue de provenance, version, avis, licences, coût d’exécution et bénéfice observé.

Utiliser un utilisateur standard. Simuler les pannes dans des répertoires jetables ou en VM. Toute action modifiant Windows nécessite l’autorisation prévue dans le catalogue. Garder les clés privées, rapports personnels et résultats contenant des identifiants de poste hors Git.

## Organisation GitHub commune

Huit rôles prévus : quatre locaux et quatre Cloud. Le maximum de trois sous-agents s’applique à chaque directeur et chaque sous-agent travaille sans descendance. Le périmètre actif des trois agents locaux est désormais diagnostic, réparation et tests/performances. Le design et les futures évolutions UI sont délégués au Cloud. Les propriétaires et chemins actifs dans coordination/STATUS.md priment sur la répartition historique du premier lot.

Toute session Cloud commence par lire ce fichier, coordination/STATUS.md, coordination/ARCHITECTURE.md et les derniers commentaires de CODEX-COORDINATION. Réclamer une issue ready, publier la branche, passer à in-progress, et annoncer les dépendances et blocages. Une branche par issue, PR vers main, référence Closes #N, résultats réels des tests, puis label review. La direction locale revoit et valide avant fusion. Un seul label de progression à la fois. Local/cloud indiquent l’équipe responsable, critical la priorité. Ne jamais pousser directement sur main depuis une mission. Aux reprises de session, relire les décisions et les PR en attente. Aucun achat, aucune activation de service payant ni publication commerciale.

À chaque livraison locale validée, exécuter tools/release-local.ps1 dans le projet du Bureau. Vérifier la concordance SHA-256 du binaire de production locale avec celui du Bureau, et signaler un verrouillage par une instance ouverte. Cette étape appartient au directeur local ; le Cloud ne publie aucun exécutable sur le poste.

## Organisation active depuis le 29 novembre 2026

La nouvelle organisation remplace la répartition historique des huit rôles. Codex Bureau prépare, coordonne, vérifie sur Windows et livre. Codex Cloud dirige l’audit et le développement, avec objectif de répartition 99 % Cloud et 1 % Bureau. Aucun sous-agent Bureau par défaut. Lire HANDOFF.md et CLOUD_BRIEF.md. La refonte UX complète est la priorité Cloud. Les prix et les fonctionnalités existantes sont préservés. Les tests sensibles sont qualifiés sur VM avant intervention sur le poste réel.

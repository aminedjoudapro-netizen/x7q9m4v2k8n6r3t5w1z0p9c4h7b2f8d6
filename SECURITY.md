# Sécurité du lot local

L’application se lance sous le compte courant. Le paquet demande le niveau utilisateur. Les appels Win32 portent sur des observations, sans pilote ni opération d’administration. La restauration écrit uniquement dans le répertoire de rapports SystemWorks. Les diagnostics se font sans envoi vers un service distant.

Deux vulnérabilités de dépendances ont été identifiées dans le premier verrou, RUSTSEC-2026-0594 (cookie) et RUSTSEC-2026-0592 (url). Le verrou final inclut cookie 0.18.3 et url 2.5.9. La base utilisée au 28 novembre 2026 est fixée à 3eebb903ba6c43f60c57dc0e15fa61eef06231d1. Le résultat brut du second contrôle figure dans docs/validation/cargo-audit.json.

Les avis de maintenance concernant chrono et proc-macro-error ainsi que l’avis de sûreté glib sont dans le verrou multiplateforme. Vérifier leur présence dans la cible avec cargo tree --target x86_64-pc-windows-msvc -i NOM. Refaire le contrôle avant chaque livraison. Le paquet Windows ne livre pas GTK. Le rapport cargo-deny est limité aux sources et licences pour Windows.

Le dépôt n’accepte pas de rapport contenant des journaux personnels non expurgés, des jetons ou des clés privées. Signaler en privé au propriétaire le commit, l’impact et la configuration testée. Les limites de sécurité et les essais restant à réaliser figurent dans docs/THREAT_MODEL.md et docs/RELEASE_CHECKLIST.md.

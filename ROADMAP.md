# Phases de la nouvelle organisation

| Phase | Livrable attendu |
|---|---|
| 0 | Sauvegarde locale, dépôt privé, cahier des charges et transmission Cloud |
| 1 | Audit complet du code, de la sécurité, des droits et des fonctions annoncées |
| 2 | Correction des défauts critiques et validation des travaux hérités |
| 3 | Conception des parcours simples et avancés et système de design |
| 4 | Refonte complète des écrans et vérification visuelle |
| 5 | Moteurs de maintenance, optimisation, gaming et sécurité manquants |
| 6 | Infrastructure commerciale et multiposte préparée pour validation |
| 7 | Performances, sécurité et tests approfondis |
| 8 | Installation, mises à jour, retour arrière et livraison Windows |
| 9 | Qualification finale avant commercialisation |

TASKS.md détaille les travaux. PROJECT_STATUS.md indique les capacités actuelles. La première tranche Cloud (#54) couvre l’audit du relais, les premiers correctifs et le nouvel accueil simple/avancé. Les phases de qualification Windows et de développement des centres restent ouvertes.

<details><summary>Plan historique à réconcilier pendant l’audit</summary>

# Phases et critères d’acceptation

| Phase | Critère mesurable de sortie | État |
|---|---|---|
| 0 · Initialisation | Dépôt privé, trois worktrees spécialisés, étude des quinze candidats, modèle de menace et architecture relus | Premier lot constitué. Étude commerciale exploratoire à approfondir par offre et marché. |
| 1 · Fondations | Binaire compilé sur Windows, scan sans élévation, quatre commandes limitées, preuves visibles, historique conservé à la relance | Implémentation locale. Qualification indépendante Windows 11 et accessibilité complète attendues. |
| 2 · Diagnostic | Positifs et négatifs étiquetés par famille, taux de faux positifs et couverture documentés en VM | Contrôles natifs disponibles. Les événements observés n’établissent pas une cause racine. |
| 3 · Réparation vérifiée | Pour chaque procédure, refus sans consentement, préconditions vérifiées, sauvegarde, test de résultat et essai de panne/rollback | Restauration du magasin SystemWorks. Les réparations du système Windows attendent le banc de VM. |
| 4 · Prévention | Mesure sur 24 h du CPU, de la RAM et de l’utilité des alertes. Annulation et arrêt propres | À développer. |
| 5 · Distribution commerciale | Installation, mise à niveau signée et désinstallation en VM propre. Tests de signatures, expiration, droits et appareils hors ligne | Installateur de développement. Activation, administration des licences et mises à jour signées à développer. |
| 6 · Administration privée | Deux endpoints isolés, rôles testés, journaux d’audit, révocation, exercice déconnecté | À développer. |
| 7 · Finalisation | Validation multi-machines des procédures, revue sécurité et licences, régression, accessibilité FR/EN, autorisation du propriétaire | À qualifier avant publication. |

Le prix est une donnée de configuration dans commercial/plans.json. Les sept offres sont des hypothèses commerciales. Seules les capacités réellement disponibles dans le lot local sont présentées dans le produit. Le projet n’ouvre aucun paiement.

Pour l’activation future, prévoir un outil d’émission hors client et un vérificateur de signatures reconnu. Lier les droits à un identifiant d’appareil approuvé, limiter les appareils, vérifier les dates et documenter les limites de révocation et de manipulation d’horloge hors ligne. Aucune clé privée de production dans le dépôt.

</details>

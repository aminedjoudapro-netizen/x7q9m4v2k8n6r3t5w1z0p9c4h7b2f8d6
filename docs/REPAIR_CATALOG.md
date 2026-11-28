# Catalogue des réparations

## Récupérer l'historique de SystemWorks

**Disponible pour les données applicatives.** La récupération est prévue pour un historique local manquant ou illisible quand SystemWorks dispose d'une copie précédente valide.

| Étape | Comportement |
| --- | --- |
| Détecter | L'application lit le document principal et contrôle le schéma, la structure des rapports et l'empreinte SHA-256 de leur sérialisation. Un répertoire neuf peut encore être dépourvu d'historique. |
| Évaluer | Une sauvegarde antérieure doit être présente, lisible dans les limites de taille et valide. Une erreur de lecture du système de fichiers appelle une intervention manuelle. Un autre processus détenant le verrou reporte l'opération. |
| Proposer | L'historique revient à l'état de la dernière copie valide. Les rapports postérieurs risquent de manquer. Le risque est limité aux fichiers d'historique du compte. |
| Autoriser et protéger | Le moteur exige une confirmation. Il conserve la copie précédente et, si possible, les octets de l'historique endommagé avant de le remplacer. Le répertoire et les noms de fichier sont choisis par l'application. |
| Exécuter | Le moteur restaure la copie antérieure sous verrou exclusif, avec fichier temporaire, synchronisation des données puis remplacement. |
| Vérifier | Le moteur relit le résultat sur disque, le compare octet pour octet à la sauvegarde et contrôle de nouveau schéma et empreinte. |
| Limite | Une empreinte locale détecte des modifications accidentelles. Un processus ayant les mêmes droits peut recalculer l'empreinte. Le fichier endommagé est conservé pour examen. Il n'existe pas de bouton de réinstallation de cette copie endommagée. |

Le moteur de récupération et ses tests dans des dossiers temporaires se trouvent dans `src/recovery.rs`. Un principal sain, une autorisation absente ou des copies toutes invalides excluent le remplacement. L'archive retient au plus 20 rapports. L'entrée est limitée à 4 Mio par document.

## Intégrité des fichiers Windows et du magasin de composants

**Procédure candidate, exclusivement à qualifier dans une VM Windows jetable.** La version actuelle de SystemWorks n'offre aucune action SFC ou DISM. Le pilote doit se dérouler sans réseau, avec un média Windows Microsoft déjà disponible, une version compatible et un instantané du disque système. Ce poste de développement n'a subi aucune intervention de ce type. Les étapes ci-dessous sont un protocole de validation à venir.

| Étape | Protocole du banc d'essai |
| --- | --- |
| Préconditions | VM hors domaine, instantané restaurable et testé, espace disque suffisant, cible et source Windows identifiées (édition, architecture, langue, niveau de maintenance). Conserver l'identifiant du build et celui de l'instantané. Exclure les mises à jour ou redémarrages en cours. |
| Diagnostic initial | Consigner le symptôme reproductible et son résultat sur une VM témoin saine. Interroger le magasin avec DISM ScanHealth et les fichiers protégés avec SFC VerifyOnly. Préserver les extraits pertinents de DISM.log et CBS.log. CheckHealth seul peut restituer un indicateur établi antérieurement. |
| Jeu de cas | Utiliser une image de laboratoire préparée et étiquetée avec une anomalie connue, fournie par le responsable du banc. Comparer avec un témoin sain identique et un cas où la source de réparation est absente ou incompatible. Aucune injection de panne sur un poste de travail. |
| Risque et autorisation | La procédure élevée peut remplacer des composants protégés, prendre plusieurs minutes et nécessiter un redémarrage. Afficher la cible, la source, le risque, les fichiers de preuve et les conditions d'arrêt, puis recueillir le consentement. |
| Sauvegarde | Vérifier qu'un clone ou un instantané indépendant restaure effectivement la VM et que les journaux antérieurs peuvent être relus. Le répertoire de l'application ou un simple point de restauration ne constituent pas une sauvegarde intégrale du système. |
| Exécution prévue | Le technicien lance DISM RestoreHealth avec la source locale approuvée et LimitAccess pour un magasin déclaré réparable. Lorsque le magasin est cohérent, il lance SFC Scannow si le contrôle des fichiers protégés le justifie. En cas d'état non réparable ou de source incompatible, arrêter et enregistrer la cause. |
| Verdict indépendant | Recommencer ScanHealth puis VerifyOnly dans une nouvelle session. Contrôler les résultats dans les journaux correspondant à cette exécution, puis rejouer le test fonctionnel initial. Si un redémarrage est requis, attendre et répéter ces contrôles. Les codes de sortie seuls n'établissent pas le succès. |
| Régression et restauration | Rejouer le test témoin et confirmer les fonctions essentielles de la VM. Un magasin sain accompagné d'un symptôme persistant donne « réparation partielle » ou « intervention manuelle ». Toute régression déclenche la restauration de l'instantané puis une vérification du redémarrage, des intégrités et des fonctions de référence. |
| Rapport | Conserver les conditions, la preuve initiale, les contrôles avant/après, les références de journaux, le temps, les redémarrages, le résultat de restauration et la limite de confiance. Un journal indisponible ou une vérification interrompue excluent le statut « réparation vérifiée ». |

Chaque futur test exécutable devra faire porter au composant privilégié une liste fermée d'opérations et de sources de confiance. Le protocole ne justifie aucune commande fournie par le texte d'un journal ou par l'interface. [Réparation d'une image Windows](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/repair-a-windows-image?view=windows-11) · [SFC et DISM](https://support.microsoft.com/en-us/windows/experience/backup-recovery/use-the-system-file-checker-tool-to-repair-missing-or-corrupted-system-files)

## Services, pilotes, réseau et Windows Update

**Diagnostic disponible.** Les événements et états affichés orientent l'enquête dans l'Observateur d'événements, le Gestionnaire de périphériques et l'historique Windows Update. Un service arrêté à la demande, un périphérique désactivé volontairement ou une machine isolée peuvent être dans l'état prévu par leur administrateur. Une modification requiert une preuve supplémentaire de causalité.

| Famille candidate | Préconditions et sauvegarde | Contrôle de résultat et retour |
| --- | --- | --- |
| Service | Preuve liée à un service déterminé et configuration de référence propre à l'édition et à la politique de l'organisation. Conserver état initial et configuration autorisée. | Vérifier le service et sa fonction dépendante après la période d'observation. Replacer la configuration initiale en cas de régression, sous autorisation. |
| Réseau et DNS | Confirmer l'interface, les profils DHCP/statiques, les routes, les résolveurs, la politique et l'accès de secours. Exporter les champs concernés. | Vérifier la résolution du nom de test approuvé et le service attendu après modification. Prévoir une restauration locale si la connexion est perdue. |
| Pilote | Associer le problème PnP au périphérique, qualifier le paquet signé officiel et son applicabilité au matériel et au build. Disposer du précédent paquet et d'un accès de récupération. | Confirmer le code PnP et tester la fonction réelle après redémarrage. La disponibilité effective de l'ancienne version doit être vérifiée avant toute installation. |
| Windows Update | Identifier KB et code d'erreur, distinguer l'échec ancien d'une nouvelle tentative réussie et vérifier la stratégie d'entreprise. Choisir une sauvegarde adaptée à l'intervention précise. | Examiner l'état de la KB après redémarrage et le fonctionnement de Windows Update. Une purge générique des composants ne fait pas partie du catalogue. |

Aucune de ces quatre familles ne possède une action exécutable dans cette version.

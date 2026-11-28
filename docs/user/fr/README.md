# Guide d’utilisation hors ligne de SystemWorks

[Lire le guide en anglais](../en/README.md)

Ce guide couvre le client Windows de développement 0.1. Les analyses sont gratuites et peuvent être lancées hors connexion, sans créer de compte. Si vous utilisez une version antérieure à l’intégration du menu Compte, suivez les sections sur l’analyse, l’historique et la récupération.

## Lancer une analyse gratuite

1. Sur Windows x64, avec le runtime Microsoft Edge WebView2 déjà installé, ouvrez **SystemWorks** depuis le menu Démarrer si l’application est installée. Si vous disposez du binaire seul, ouvrez `SystemWorks.exe`.
2. Dans **Vue d’ensemble**, sélectionnez **Lancer une analyse**. L’analyse lit les données de diagnostic Windows et les mesures matérielles sous votre compte Windows habituel.
3. Attendez le message **Analyse terminée et enregistrée**. SystemWorks conserve jusqu’à vingt rapports dans l’historique local de ce compte Windows.

## Lire les résultats et retrouver un rapport

- Dans **Diagnostics**, ouvrez les lignes de **Constats et recommandations** et de **Vérifications Windows** pour consulter les éléments observés, la confiance, les recommandations ou l’état du contrôle. Un constat signale une observation. La cause peut rester indéterminée.
- Le statut **À examiner** est prioritaire. Sinon, **Couverture partielle** s’affiche si la liste des contrôles est vide ou si un contrôle a un état autre que **Vérifié**.
- **Matériel** présente le dernier relevé. Une mesure marquée **Indisponible** n’a pas pu être fournie.
- Dans **Historique**, sélectionnez une analyse par date. **Retour à l’historique** replace le focus sur le bouton du rapport si l’entrée est encore disponible.

## Utiliser le clavier et régler l’affichage

- Utilisez **Tab** et **Maj + Tab** pour avancer et reculer entre les contrôles. Sur un bouton ou un détail de diagnostic, appuyez sur **Entrée** ou **Espace**.
- Appuyez sur **Ctrl + K** pour ouvrir **Rechercher**. Saisissez le nom d’une page ou un terme du dernier bilan. Utilisez les flèches pour parcourir les résultats, **Entrée** pour ouvrir le résultat choisi et **Échap** pour fermer la recherche.
- Dans **Paramètres**, choisissez **Langue de l’interface**, **Thème** ou **Animations réduites**. Certains textes techniques d’anciens rapports restent dans leur langue d’origine.

## Vérifier et restaurer l’historique

1. Ouvrez **Récupération**. Si l’état est indisponible, sélectionnez **Vérifier de nouveau**. Au premier lancement, l’état **Historique absent** est normal avant la première analyse enregistrée.
2. Si **Sauvegarde valide disponible** s’affiche, sélectionnez **Restaurer l’historique**. Cette opération remplace le fichier d’historique actif par la dernière sauvegarde valide. Les analyses postérieures à cette sauvegarde peuvent manquer dans l’historique restauré.
3. Choisissez **Annuler** ou appuyez sur **Échap** pour fermer la boîte de dialogue. Pour continuer, choisissez **Confirmer la restauration**. Après le message **Historique restauré et vérifié**, ouvrez **Historique** pour consulter les rapports récupérés.

Si les détails indiquent que l’historique est occupé, fermez les autres fenêtres de SystemWorks puis sélectionnez **Vérifier de nouveau**. Si l’erreur persiste, relevez le message et les détails utiles pour l’assistance. [Fonctionnement de la récupération](../../REPAIR_CATALOG.md)

## Garder vos données privées

Les analyses et leurs résultats restent sur l’appareil. SystemWorks enregistre les rapports du bureau en JSON lisible dans `%LOCALAPPDATA%\local.systemworks.desktop\reports`. Les personnes ayant accès au profil Windows peuvent lire ces fichiers. La désinstallation conserve le dossier de rapports.

Pour demander de l’aide, transmettez seulement les éléments nécessaires, comme le nom du contrôle, son état et le code d’erreur utile. Relisez les extraits et les captures avant de les partager. Un rapport complet ou une sauvegarde peut révéler la configuration du poste. Gardez les rapports bruts, mots de passe, photos de profil, licences et identifiants d’appareil hors des publications publiques. [Données locales et modèle de menace](../../THREAT_MODEL.md)

Si vous disposez de `sw-report.exe`, vous pouvez l’ouvrir depuis PowerShell dans le dossier du fichier avec `.\sw-report.exe`. La commande affiche un rapport JSON dans le terminal et celui-ci doit être traité comme un rapport privé. L’historique de l’application reste géré depuis le client graphique. [Interface du rapport JSON](../../INTERFACES.md)

## Utiliser le menu Compte

Dans une version qui intègre le menu Compte, **Espace invité** ou votre avatar apparaît au bas de la barre latérale. Le menu a été validé sur Windows 10 x64. La qualification sous Windows 11 reste à faire.

- Invité. Ouvrez **Espace invité** au bas de la barre latérale. Les analyses gratuites restent accessibles sans inscription.
- Compte local. Choisissez **Créer un compte**, puis renseignez l’identifiant, le nom d’affichage et le mot de passe. Le profil est créé pour le compte Windows courant et fonctionne hors ligne. Utilisez **Se connecter** et **Se déconnecter** pour ouvrir et fermer la session SystemWorks.
- Mot de passe. Une fois connecté, ouvrez **Sécurité du compte**, saisissez le mot de passe actuel, puis saisissez et confirmez le nouveau. Sélectionnez **Modifier le mot de passe**. La récupération par courriel est hors du périmètre du compte local.
- Avatar. Dans **Mon profil**, utilisez **Choisir une image** ou **Retirer la photo**, puis **Enregistrer**. Le menu utilise les initiales lorsque le profil ne possède pas de photo.
- Licence par appareil. Choisissez **Activer une licence** depuis l’espace invité ou depuis **Abonnement et facturation**. Collez le texte signé fourni pour votre installation ou utilisez **Importer un fichier de licence**, puis sélectionnez **Activer une licence** dans le formulaire. La vérification porte sur la signature, la période de validité et l’identifiant local de l’installation. Pour revenir à l’offre gratuite, connectez-vous, ouvrez **Gestion des appareils**, puis choisissez **Retirer l’activation** et **Confirmer le retrait**.
- Facturation. **Abonnement et facturation** affiche l’offre et la date d’expiration éventuelle. Les paiements et la génération de factures restent hors de l’application.

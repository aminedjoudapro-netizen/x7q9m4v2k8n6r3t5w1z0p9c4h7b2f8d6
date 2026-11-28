# Contrat commun local et Cloud

L’architecture du produit se trouve dans [ARCHITECTURE.md](../ARCHITECTURE.md) et les quatre commandes IPC dans [docs/INTERFACES.md](../docs/INTERFACES.md). Les changements de format sont proposés dans CODEX-COORDINATION avant modification. Les champs additionnels doivent rester compatibles avec les rapports historiques. Une valeur de capteur absente vaut null.

Les collecteurs Win32 et le magasin de récupération appartiennent au côté local. L’interface Cloud consomme des rapports via le pont Tauri existant. Ses fixtures sont explicitement synthétiques et réservées aux tests. La future bibliothèque de corrélation travaille sur des observations normalisées passées en argument. Elle produit un identifiant de règle, les identifiants d’éléments de preuve, la fenêtre de temps, la confiance et les limites de causalité. Le raccordement au collecteur relève d’une PR d’intégration distincte.

La CI valide la compilation Windows et les tests du verrou, sans génération de release, déploiement ni publication de binaire sur Internet. Interdire les clés persistantes dans les jobs, réserver les écritures au strict nécessaire, épingler les actions par SHA et éviter toute exécution de code de PR dans un contexte privilégié. Les runners autorisés et le budget disponible doivent être vérifiés avant activation.

Une mission ne peut modifier des fichiers réservés par une autre mission qu’après accord explicite dans son issue. Les branches partent de main à jour. Les environnements partagent décisions, patchs et preuves de validation via GitHub, jamais des accès au poste utilisateur.

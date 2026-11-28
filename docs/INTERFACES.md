# Interfaces disponibles

| Entrée | Résultat | Effet |
|---|---|---|
| scan() | timestamp RFC 3339 UTC, hardware, diagnostics | Mesures locales, puis sauvegarde dans l’historique. Une erreur de persistance rejette la commande. |
| history() | Tableau, plus récent en premier | Lecture validée et bornée. Premier lancement avec magasin vide autorisé. |
| recovery_status() | state et can_repair | Inspecte le fichier courant et la sauvegarde sans modifier leur contenu. |
| repair_history({confirmed:true}) | État après contrôle | Restaure la génération précédente lorsque le fichier courant est absent ou invalide. |
| sw-report.exe | JSON sur stdout, erreurs sur stderr | Même collecte que le bureau, sans écriture d’historique. |

Un capteur inaccessible vaut null. Les octets sont des nombres entiers. Les pourcentages se rapportent à la fenêtre d’échantillonnage du collecteur. findings contient titre, preuve, gravité, confiance et action recommandée. checks expose la couverture et les contrôles indisponibles.

Les quatre commandes sont réservées à la fenêtre locale main par la politique Tauri. Aucun argument IPC n’accepte un chemin ou une commande système.

## Compte

La cinquième commande locale account reçoit un objet request. Les actions state, register, login, logout, profile et password utilisent le magasin de profils du compte Windows. Les actions activate, renameDevice et deactivate utilisent le magasin de licence de cette installation. La désactivation exige confirmed:true ; le renommage et la désactivation exigent une session. La réponse décrit le profil, la version, le plan, son expiration et cet appareil. Les données de test natives sont isolées avec --validation-profile. Le moteur ne traite pas de carte bancaire.

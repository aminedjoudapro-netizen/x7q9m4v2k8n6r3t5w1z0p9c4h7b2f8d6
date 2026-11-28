# Modèle de menace initial

| Entrée ou frontière | Risque | Mesure et limite |
|---|---|---|
| Texte Windows vers WebView | Contenu de journal ou nom d’appareil interprété comme HTML | Texte inséré dans le DOM, scripts locaux, CSP, navigation restreinte par les permissions. Vérifier à chaque ajout de vue. |
| WebView vers Rust | Opération arbitraire ou confused deputy | Quatre commandes typées dans une capability locale à main, aucun plugin shell, aucun argument chemin. |
| Historique sur disque | Corruption, troncature, concurrence, épuisement mémoire | Verrou exclusif, octets bornés, enveloppe versionnée, somme de contrôle, génération précédente et relecture après restauration. |
| Même utilisateur local | Altération, suppression ou lecture des données | Héritage des autorisations du profil. Un acteur disposant du compte peut remplacer les deux générations. Historique en clair, aucune preuve cryptographique d’auteur. |
| Dépendances et paquets | Version vulnérable, remplacement de source, droits incomplets | Versions épinglées, audit RustSec, politique cargo-deny et notices. Le condensat d’une archive établit l’intégrité par rapport au verrou. |
| Installateur | Substitution avant exécution, privilèges inutiles | Installateur par utilisateur. Empreinte livrée séparément dans le lot. Signature éditeur et chaîne de mise à jour à valider avant vente. |
| Prochain agent privilégié | Injection dans une procédure de réparation ou usurpation IPC | Aucun assistant privilégié distribué à ce stade. Protocole, authentification, annulation et essais VM requis avant son introduction. |

Les rapports peuvent divulguer configuration matérielle et état du poste. L’export CLI doit être traité comme une donnée locale potentiellement sensible. Aucune télémétrie applicative ni serveur d’administration dans le lot.

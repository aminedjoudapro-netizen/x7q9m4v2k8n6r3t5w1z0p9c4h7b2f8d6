# Système de design SystemWorks

## Identité et disposition

Le ruban « S » est redessiné en SVG d’après le visuel SystemWorks fourni. Le fichier `ui/logo.svg` porte le symbole seul. Le mot-symbole est composé en Segoe UI Variable, avec Segoe UI puis la police système en repli. Les glyphes fonctionnels et l’illustration de l’analyse sont dessinés pour SystemWorks dans `ui/icons.js`. Les fichiers de polices et les collections d’icônes externes restent hors du paquet.

La fenêtre conserve les commandes et l’ancrage natifs de Windows. Dans le contenu, une barre latérale persistante maintient les destinations visibles, et la barre supérieure donne le contexte courant et l’accès à la recherche. Les libellés de la barre latérale peuvent être masqués. Aux largeurs étroites, la barre offre un rail d’icônes et les panneaux passent en colonnes empilées.

Le thème sombre violet constitue le réglage initial. Le thème clair et l’option Windows sont disponibles dans Paramètres. Les pages ont des ambiances distinctes (diagnostic turquoise, réparation cuivre, matériel bleu, optimisation violet, gaming magenta) sans modifier la signification des données. Le tableau de bord emploie des illustrations matérielles en couches et des pourcentages textuels. Le fond WebGL2 est facultatif ; le dégradé CSS reste toujours disponible.

| Rôle | Sombre | Clair |
| --- | --- | --- |
| Fond | `#1D0636` | `#F2F6FC` |
| Surface | `#2D1351` | `#FFFFFF` |
| Texte | `#FFF8FF` | `#14243C` |
| Texte secondaire | `#DED0EA` | `#49627E` |
| Bouton principal | dégradé violet et bleu | `#2059C5` |
| Focus clavier | `#F3B6FF` | `#1356B9` |
| Succès | `#8CDFBC` | `#146B4A` |
| À examiner | `#FFD291` | `#804310` |
| Erreur | `#FFA2AB` | `#912840` |

## Parcours

- **Vue d’ensemble**. Lance une analyse à la demande, donne le dernier bilan enregistré, montre les ressources système et remet les constats en contexte. Les incidents et bilans récents ouvrent leurs détails.
- **Diagnostics**. Sépare les constats et recommandations des vérifications Windows. Les lignes se développent pour afficher les preuves, le statut, la confiance ou les détails fournis.
- **Matériel**. Montre le processeur, la mémoire et le stockage lors du dernier relevé, ainsi que l’adaptateur d’affichage actif et la température si disponible. Le graphique navigable au clavier utilise les vingt derniers bilans au maximum. Chaque repère représente un relevé. Une donnée absente laisse une interruption dans la série.
- **Historique**. Donne accès aux rapports locaux et aux valeurs mesurées lors de chaque analyse.
- **Récupération**. Présente l’état des rapports actifs et la possibilité de restaurer une sauvegarde valide. La boîte de confirmation précise les conséquences pour les rapports postérieurs à la sauvegarde, avec le bouton d’annulation sélectionné par défaut.
- **Paramètres**. La langue de l’interface, le thème, la réduction des animations et l’état du rail sont enregistrés dans le profil local de la WebView.

Le regroupement du bilan donne priorité aux constats de gravité avertissement, erreur ou critique et aux contrôles à examiner. Si aucun n’est présent et qu’une vérification est indisponible, partielle ou absente, le bilan indique une couverture partielle. Si toutes les vérifications présentes ont abouti, le statut indique que les contrôles ont pris fin. Les mesures absentes affichent « Indisponible » et les arcs restent neutres.

Les valeurs de mémoire et de stockage proviennent des mêmes couples utilisés/total ou libres/total que les détails. Les unités de taille sont binaires. Le processeur est un instantané. Les valeurs de stockage concernent le volume Windows et l’espace accessible au compte qui exécute l’application. Les résultats utilisent la traduction fournie par le moteur lorsqu’elle existe. Les textes natifs et les anciens rapports peuvent conserver leur langue d’origine.

## Accessibilité et validation

La navigation utilise des boutons nommés, un repère de destination active, un lien d’accès direct au contenu et un indicateur de focus. Les dialogues natifs gèrent l’échappement et le retour au contrôle d’origine. Dans la recherche, Ctrl+K ouvre la palette, les flèches parcourent les résultats et Entrée ouvre le résultat sélectionné. Les statuts combinent couleur et libellé. Les préférences système de mouvement réduit et de contraste forcé ont des règles CSS dédiées. L’interface française et anglaise est centralisée dans `ui/messages.js`.

La validation d’une nouvelle vue couvre les deux thèmes, les libellés français et anglais, un parcours clavier, les données absentes et les fenêtres étroites. Contrôler le contenu et les déclencheurs aux dimensions cibles dans la WebView de l’application. Tester les cas de restauration uniquement avec un historique de test. La préférence graphique offre Auto, Élevée, Économe et Désactivée. Auto limite le fond à 8 images/s à 30 % de la résolution après une mesure montrant un coût CPU sensible à 15 images/s ; Élevée vise 30 images/s. Économe et Désactivée ne créent pas de contexte WebGL. Le mouvement réduit supprime les animations décoratives. Une scène hors écran suspend ses animations.

Les quatre dessins matériels n’identifient pas un modèle par son apparence. Le nom et les pourcentages viennent du dernier rapport. Le GPU intégré reçoit un dessin de puce, jamais une carte à ventilateurs. Un type de disque non confirmé garde un dessin générique marqué « Image d’exemple ». Les détails techniques restent accessibles dans la page Matériel.

## Menu du compte

Le bouton de compte est ancré au bas de la navigation. Il réunit l’avatar, le nom et l’offre issue de la licence locale. Lorsque le rail est réduit, l’avatar conserve son libellé accessible. Les groupes du menu séparent le compte, les préférences et l’assistance. La touche Échap restaure le focus sur le bouton. Les flèches, Début et Fin déplacent le focus entre les actions du menu. Un clic extérieur ferme le menu.

Le profil accepte une image PNG, JPEG ou WebP locale. Le type de fichier et les dimensions déclarées sont vérifiés avant décodage. L’aperçu est recadré et exporté en PNG de 128 × 128 px. Les comptes sans photo affichent leurs initiales. Les formulaires de compte, d’appareil et de licence utilisent des dialogues. Les réglages d’apparence et de langue réutilisent la page Paramètres. Le résumé d’assistance contient uniquement la version de l’application, la plateforme et la langue de l’interface.

Les icônes du menu proviennent de Lucide 1.81.0, révision 9fcde889d8ed0c6f739cff76e086c27e072e83ec. Les avis ISC et MIT sont inclus dans ui/LUCIDE-LICENSE.txt. [Source officielle](https://github.com/lucide-icons/lucide/tree/9fcde889d8ed0c6f739cff76e086c27e072e83ec)

## Abonnements et accès premium

« Abonnements » dans la barre latérale et « Abonnement et facturation » dans le menu du compte ouvrent la même page. Le sélecteur met en avant le tarif mensuel ou annuel. Les deux tarifs restent consultables sur chaque carte et dans le comparatif. Le tableau défile dans une zone indépendante accessible au clavier. La licence active et les droits comparés proviennent du moteur. Les fonctions en préparation sont signalées et les quotas d’appareils non définis sont indiqués comme restant à confirmer.

L’écran présente les tarifs provisoires de commercial/plans.json. L’action principale ouvre le formulaire existant d’activation hors ligne. Les vues payantes restent consultables et expliquent l’accès requis, la fonctionnalité et le chemin vers les abonnements. Un bouton d’essai apparaît uniquement lorsque le moteur confirme l’éligibilité de ce poste pour cette fonctionnalité, avec la durée et le périmètre de lecture. L’historique affiche les éditions et dates d’expiration fournies par le moteur.

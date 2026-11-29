# Choix open source de SystemWorks 0.1

Le dépôt contient un client Windows local en Rust, une interface WebView2 et deux collecteurs natifs. Les évaluations détaillées couvrent les quinze projets demandés. Elles distinguent les dépôts consultés, les outils de développement et les bibliothèques effectivement résolues pour Windows x64.

| Domaine | Évaluation et choix |
|---|---|
| Diagnostic et réparation | [Dossier Windows](research/windows.md). Les appels Win32 typés de windows-sys fournissent les mesures du système. Les procédures Microsoft servent de documentation technique. |
| Matériel et performances | [Dossier matériel](research/hardware.md). Le collecteur livré utilise les API utilisateur Windows. Aucun pilote tiers ne figure dans le paquet. |
| Interface et validation visuelle | [Dossier interface](research/ui.md). Tauri héberge les ressources locales. L’interface emploie les composants HTML natifs, sans chaîne npm à exécuter sur le poste. |
| Audit du verrou Rust | RustSec/cargo-audit 0.23.0 et cargo-deny 0.22.2 sont des outils de développement exécutés séparément. Les deux distributions Windows ont été contrôlées par SHA-256 avant leur exécution. |

## RustSec et cargo-deny

| Critère | RustSec/rustsec | EmbarkStudios/cargo-deny |
|---|---|---|
| Qualité et maintenance | Workspace Rust, format d’avis public et CLI versionnée. Release cargo-audit/v0.23.0 du 10 novembre 2026. | Contrôles séparés des licences, origines, avis et doublons. Version 0.22.2 publiée le 27 novembre 2026. |
| Windows et architecture | Exécutable upstream MSVC x64 exécuté sur le verrou local avec une copie figée de la base. | Exécutable MSVC x64 exécuté contre la résolution de la cible Windows. La politique est versionnée dans deny.toml. |
| Dépendances et intégration | La CLI dépend d’un Cargo.lock et de la base communautaire. Aucun agent ni réseau requis chez le client. | Dépend de Cargo et des métadonnées de paquets. Complexité supérieure liée aux exceptions et à la résolution par cible. |
| Sécurité | Le premier audit a identifié RUSTSEC-2026-0594 et RUSTSEC-2026-0592. Mise à niveau vers cookie 0.18.3 et url 2.5.9, puis réanalyse. Les avis non maintenus et de sûreté mémoire sont traités séparément dans SECURITY.md. | Le premier passage a rejeté cinq paquets MPL. Autorisation par paquet et version après revue, sources exactes fournies. Une déclaration SPDX ne suffit pas à établir les droits de l’ensemble d’un binaire. |
| Licence | MIT ou Apache-2.0. Outil utilisé hors distribution. | MIT ou Apache-2.0. Outil utilisé hors distribution. |
| Performances et ressources | Lecture du verrou et du clone d’avis. Exécutable 15 371 776 octets. Zéro processus dans le client livré. | Lecture du graphe, des licences et des métadonnées. Exécutable 9 144 320 octets. Zéro processus dans le client livré. |
| Limite de preuve | Les avis publiés couvrent les vulnérabilités connues de la base consultée. Aucun audit indépendant du code complet de l’outil. | Le contrôle des sources vérifie le registre admis. Il ne prouve pas l’innocuité du code d’une crate. Les alertes propres à l’outil doivent être revues à chaque mise à jour. |

[Code et version de cargo-audit](https://github.com/RustSec/rustsec/releases/tag/cargo-audit%2Fv0.23.0) · [Code et version de cargo-deny](https://github.com/EmbarkStudios/cargo-deny/releases/tag/0.22.2) · [Base d’avis utilisée](https://github.com/RustSec/advisory-db/tree/3eebb903ba6c43f60c57dc0e15fa61eef06231d1)

| Distribution de développement | SHA-256 publié par l’API de release et vérifié |
|---|---|
| cargo-audit Windows x64 0.23.0 zip | aafeb61206730029601a72e669a12231f8674427e6248d02f6cb382cb36d56b4 |
| cargo-deny Windows x64 0.22.2 tar.gz | da696b3647f5a661d599807cadb13ed120e56fb421ee3ef113082c274194572c |

## Provenance et distribution

Cargo.lock fixe les versions et empreintes transitives. Les dépendances directes sont épinglées dans Cargo.toml. tools/notices.py recalcule les empreintes des archives du graphe Windows, produit la nomenclature CycloneDX et conserve les textes tiers. Le registre utilisé est crates.io. Aucune dépendance de branche Git flottante.

Pour les composants livrés, consulter [les notices](../THIRD_PARTY_NOTICES.md), [les obligations par licence](../LICENSES.md), [la nomenclature Windows](SBOM.cdx.json), les résultats d’audit dans validation/ et les mesures des collecteurs dans PERFORMANCE.md. L’installateur contient les mêmes notices et sources MPL que le dépôt.

## Lot Compte

ring 0.17.14 (Apache-2.0 AND ISC) fournit Ed25519, PBKDF2-HMAC-SHA256 et le générateur aléatoire. png 0.18.1 valide et décode les avatars bornés, base64 0.22.1 représente les petites charges binaires. Le profil sérialisé utilise serde 1.0.229 et la protection locale DPAPI de Windows. Les versions et archives figurent au verrou et dans la SBOM. Le validateur de licences est intégré au client ; l’outil d’émission est exclu du paquet. Les dix fonctions du menu réutilisent une sélection d’icônes Lucide 1.81.0 à la révision 9fcde889d8ed0c6f739cff76e086c27e072e83ec. Le texte des licences ISC et MIT est inclus dans les ressources et dans les notices. [Licence Lucide](https://lucide.dev/license)

## Refonte graphique 2026

Les références [Aceternity UI](https://ui.aceternity.com/components), [Magic UI](https://magicui.design/), [React Bits](https://reactbits.dev/), [Uiverse](https://uiverse.io/), [Three.js](https://github.com/mrdoob/three.js/blob/master/LICENSE), [GSAP](https://gsap.com/standard-license/), [Codrops](https://tympanus.net/codrops/hub/), [Sketchfab](https://sketchfab.com/licenses) et [LottieFiles](https://lottiefiles.com/page/license) ont été étudiées. Aucun de leurs codes ou médias n’est livré dans cette itération. Three.js est MIT mais ajouterait du poids pour une scène circonscrite ; GSAP utilise une licence standard propre, et les droits des modèles et animations communautaires varient selon chaque œuvre. Des contenus Sketchfab sous licence éditoriale ne conviennent pas à un produit commercial. Les conditions du service LottieFiles et celles des fichiers publics ne sont pas identiques ; aucune ressource n’est reprise sans revue individuelle.

Les formes CPU, GPU, RAM, stockage, carte mère et les animations de `ui/hardware-art.*`, `ui/graphics.*` et `ui/ambient.*` sont créées dans le projet. Le fond WebGL2 utilise un shader GLSL local sans bibliothèque. Coût supplémentaire et nouvelle obligation de licence : 0. Les performances doivent être suivies sur Windows réel et aux quatre niveaux graphiques avant chaque livraison.

# Contrats de la refonte SystemWorks

Le tableau ci-dessous fixe la responsabilité de chaque composant. La référence
décrit une composition originale à décliner dans l’identité SystemWorks.
[Architecture du produit](../../ARCHITECTURE.md) · [Contrat des interfaces existantes](../../docs/INTERFACES.md) · [Référence de la refonte](https://github.com/aminedjoudapro-netizen/x7q9m4v2k8n6r3t5w1z0p9c4h7b2f8d6/blob/local/major-foundations/coordination/REFONTE.md)

| Composant | Données et comportement | Responsable |
| --- | --- | --- |
| Rail et compte | Navigation groupée, route active annoncée, compte en bas et état délivré par le pont existant. | #41 |
| Accueil | Salutation, date du dernier scan et quatre cartes CPU, mémoire, volume Windows et GPU. Jauges segmentées avec valeur numérique accessible et texte distinct pour une mesure indisponible. | #41 |
| Santé et raccourcis | Synthèse qualitative accompagnée de sa raison. Les raccourcis donnent accès aux résultats et aux centres en conservant les parcours clavier. | #41, #42 |
| Centres | Réparation, optimisation, surveillance et gaming. Les preuves, les procédures manuelles et le résultat d’une action apparaissent dans des sections identifiables. | #42 |
| Autorisation, collecte et action | Le client Rust valide les droits et le consentement avant la mesure ou l’action. Le collecteur produit les mesures et décide de leur disponibilité. | Direction locale |
| Vérification | Tests des appels directs, des refus, de la protection du contrat IPC et du rendu bilingue. | #43 |

## Flux de données et historique

- Le tableau de bord et l’historique lisent `scan` et `history`. Les rapports
  déjà conservés restent lisibles. Les champs absents ou `null` affichent une
  indisponibilité. La valeur zéro reste une mesure lorsqu’elle est fournie.
  L’absence de `diagnostics.procedures` produit une liste vide à l’affichage.
- Les comparaisons utilisent des mesures du même indicateur, de la même unité
  et du même périmètre. Les horodatages affichés distinguent les mesures du
  dernier scan d’une nouvelle fenêtre `performance_sample`. Toute évolution
  historique requiert deux observations compatibles.
- Les procédures présentes dans le résultat du scan sont des conseils
  manuels. L’interface expose leur preuve et leurs étapes dans la langue
  disponible. Une commande native suit son propre contrat et le consentement
  du parcours correspondant. Un événement réseau isolé ne justifie pas
  un vidage du cache DNS.
- Le contrat garde `plan` comme libellé historique signé. `edition` et
  `features` décrivent l’état calculé par le client. Une version qui ne les
  fournit pas conserve les parcours gratuits et présente les nouvelles
  fonctions comme indisponibles.
  [Contrat de compte et de licence](../../docs/ACCOUNT.md)

## Santé et accessibilité

Un constat prioritaire reste visible en premier. Si la couverture est
également partielle, sa raison est affichée séparément. Sans constat
prioritaire, l’absence de scan, de contrôle exploitable ou la présence d’un
contrôle partiel ou indisponible mène à **Couverture insuffisante**. Une série
de contrôles renseignés sans constat prioritaire mène à **Aucun constat sur
les contrôles réalisés**. La UI associe un texte et une raison à chaque état
de santé. Les informations restent lisibles indépendamment de la couleur.

Les liens et boutons utilisent leur sémantique native. La navigation doit
rendre la destination et le focus visibles, restaurer le focus à la fermeture
d’une boîte de dialogue et indiquer les résultats asynchrones via une région
d’état. La langue du document et les fragments historiques conservent leur
description. Vérifier FR et EN à 800 et 1 440 px, les deux thèmes, les jauges
en présence et en absence de mesure, le mode mouvement réduit et le clavier.
La validation de la mise à l’échelle native et du lecteur d’écran revient au
parcours Windows. [Contrôles d’interface existants](../../tests/ui/README.md)

## Raccordement

L’intégration des centres appelle `repairCenter`, `optimizationCenter`,
`monitoringCenter` et `gamingCenter` dans `ui/modules/centers.js` avec
`{ report, language, edition, features, invoke, onScan }`. Chaque composant rend un
élément autonome. `onScan` est facultatif. Les composants affichent les
résultats rendus par le pont. Les options `edition` et `features` aident à présenter les
conditions d’accès. La vérification exécutable dépend du client Rust.

## Droits par édition

| Parcours | Free | Plus | Professional |
| --- | --- | --- | --- |
| Analyse locale, alertes critiques, constats, preuves et historique | Accessible | Accessible | Accessible |
| Conseils manuels et récupération de l’historique selon son état | Accessible | Accessible | Accessible |
| Nouvelle mesure `performance_sample()` | Refus natif attendu | Licence valide requise | Licence valide requise |
| Action `dns_repair({confirmed:true})` | Refus natif attendu | Licence valide et consentement requis | Licence valide et consentement requis |
| Instantané `optimization_snapshot()` | Refus natif attendu | Licence valide requise | Licence valide requise |
| Droit `advanced_correlation` | Indisponible | Indisponible | Déclaré par la politique native |

Un profil invité et l’état du compte n’infèrent aucun droit. Le pont refuse
les demandes qui ne satisfont pas la politique native avant toute collecte
ou modification. L’affichage d’un centre ou d’une alerte reste accessible
quel que soit le résultat de cette vérification.

À la révision native `362330a`, les plans signés Standard, Advanced et Plus
correspondent à Plus. Professional, Business Standard, Business Premium et
Enterprise correspondent à Professional. Une absence de droit reconnu
correspond à Free. `features` est un tableau de noms. Professional seul
expose `advanced_correlation`, qui indique le droit déclaré. La disponibilité
du moteur dans une version donnée relève de son raccordement.
[Politique native des éditions](https://github.com/aminedjoudapro-netizen/x7q9m4v2k8n6r3t5w1z0p9c4h7b2f8d6/blob/362330a/commercial/editions.json) · [Vérification des droits](https://github.com/aminedjoudapro-netizen/x7q9m4v2k8n6r3t5w1z0p9c4h7b2f8d6/blob/362330a/src/entitlements.rs)

Le catalogue utilise `findingId` et `procedureId`. Chaque entrée contient
`mode: "manual"`, une raison tirée de la preuve, la confiance,
les préconditions, les étapes et la vérification. Les blocs de langue
conservent la preuve historique lorsqu’une traduction manque.
[Catalogue natif](https://github.com/aminedjoudapro-netizen/x7q9m4v2k8n6r3t5w1z0p9c4h7b2f8d6/blob/c197074/src/repair_evidence.rs)

Un échantillon natif sans fenêtre mesurée renvoie les trois champs à
`null`. Pour DNS, le résultat contient `beforeCount` et `afterCount`,
éventuellement `null`, et `rollbackAvailable: false`. L’état `verified`
exige l’observation indépendante d’un cache vide après action.
`already_clear` indique que le contrôle initial a suffi. `partial` et
`failed` gardent la raison et les décomptes réellement connus. L’état
exécutable ne conclut pas que le problème de réseau a été corrigé.
[Échantillonnage natif](https://github.com/aminedjoudapro-netizen/x7q9m4v2k8n6r3t5w1z0p9c4h7b2f8d6/blob/c197074/src/performance_sample.rs) · [Résultat DNS](https://github.com/aminedjoudapro-netizen/x7q9m4v2k8n6r3t5w1z0p9c4h7b2f8d6/blob/c197074/src/dns_repair.rs)

`optimization_snapshot()` renvoie le nombre de processus lisibles et
indisponibles et jusqu’à cinq entrées de mémoire résidente, classées par
octets décroissants. La mémoire résidente peut inclure des pages partagées.
L’interface affiche les noms dans la vue locale uniquement et limite la
comparaison aux observations mesurées. Elle réserve une action explicite
à la collecte. [Instantané natif](https://github.com/aminedjoudapro-netizen/x7q9m4v2k8n6r3t5w1z0p9c4h7b2f8d6/blob/362330a/src/process_pressure.rs)

## Validation du contrat

Le schéma et les exemples de ce dossier portent sur les interfaces de données.
Les valeurs de `examples.json` sont exclusivement synthétiques. Les fichiers
d’exemple ne sont pas embarqués dans le client.

Depuis la racine du dépôt, exécuter avec Python 3.11 ou ultérieur et
`jsonschema` 4 déjà installé. La vérification s’effectue hors ligne.

```sh
python3 -B coordination/design/test_contract.py -v
```

La suite couvre les dates de rapport, les ajouts compatibles, les deux langues
des procédures, les valeurs bornées et la distinction entre zéro et mesure
indisponible. La paire groupe/index identifie un cœur par fenêtre. Sa
singularité et la cohérence des résultats DNS sont vérifiées séparément du
schéma. Les refus d’autorisation
et le comportement natif sous Windows relèvent de #43 et de la validation
locale.

# Qualification des réparations Windows

## Résultats du 28 novembre 2026

Base examinée : `362330aba788fb933ff27372b5711c67d3db2c7b`. Les tests ont tourné sous Windows 10 Pro x64, build 19045, Rust 1.100.0. Un projet de test temporaire référence directement les trois modules de ce commit et leurs dépendances verrouillées. Les **13 tests ciblés ont réussi** en 0,39 seconde, compilation exclue.

| Périmètre | Résultat et preuve | Limite |
| --- | --- | --- |
| Catalogue des diagnostics | 3 tests couvrent 13 identifiants de constats, 9 guides bilingues, le refus des entrées sans preuve et la lecture d’anciens rapports. Le collecteur ajoute le constat d’espace libre avant de produire `diagnostics.procedures`. | La sortie contient des guides manuels à faible risque. La confiance transmise concerne l’observation. La cause reste indéterminée. |
| Vidage du cache client DNS | 5 tests exercent le refus, la sonde indisponible, le cache déjà vide, le succès vérifié par une deuxième lecture, la vérification partielle, le refus Windows et le dépassement du délai. Le parseur exige un comptage numérique borné. | Les sondes et le vidage ont été injectés en mémoire. Seul le refus public `repair(false)` a été exercé directement. La passe n’a vidé aucun cache de l’hôte. |
| Historique SystemWorks | 5 tests manipulent de vrais fichiers applicatifs temporaires. Ils contrôlent la copie antérieure, la relecture octet pour octet, l’empreinte des nombres décimaux, l’exclusion des écritures concurrentes, les générations trop grandes et les copies invalides. | La restauration ramène l’historique à la génération sauvegardée. Les pilotes, le registre et les fichiers de Windows sont hors périmètre. |
| SFC et DISM | Documentation de qualification disponible. | Aucune commande de réparation SFC ou DISM dans le produit examiné. Aucune exécution sur un système endommagé n’a été validée dans cette passe. |

Pour reproduire les tests inclus au dépôt, exécuter les commandes suivantes depuis le commit indiqué, sur Windows avec les dépendances en cache. Les résultats ci-dessus correspondent à la passe ciblée des trois modules.

```powershell
cargo test --lib --locked --offline repair_evidence::
cargo test --lib --locked --offline dns_repair::
cargo test --lib --locked --offline recovery::
```

## Banc commun en machine virtuelle

Utiliser une VM Windows jetable, un instantané dont le retour a déjà été vérifié et un compte de laboratoire. Consigner édition, build, architecture, version du binaire, état initial, heure UTC et droits effectifs. Retenir un témoin sain et un cas étiqueté par scénario. Capturer les résultats avant et après dans le dossier du banc. Utiliser des données, noms DNS et journaux de laboratoire. Aucun accès aux données personnelles ni changement des paramètres du poste de développement n’est requis.

## DNS — vérifier une intervention réelle

Le produit invoque l’outil Windows de vidage du cache après confirmation et contrôle du droit d’édition par la commande Tauri. Le jeton courant doit disposer des droits nécessaires. Une purge retire temporairement des entrées positives et négatives. Après la purge, la résolution dépend du résolveur accessible. Le cache se reconstruit au fil des requêtes, sans restauration individuelle des entrées. [Microsoft — commandes IPConfig](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/ipconfig) · [Microsoft — lecture du cache DNS](https://learn.microsoft.com/en-us/powershell/module/dnsclient/get-dnsclientcache)

1. Connecter la VM à un réseau isolé muni d’un résolveur maîtrisé. Préparer un nom de laboratoire à durée de vie suffisante. Confirmer la réponse attendue directement sur le résolveur et consigner le symptôme observé depuis la VM. Un simple constat d’interface sans adresse IP ne qualifie pas une intervention DNS.
2. Renseigner le cache par une résolution normale dans la VM. Confirmer par une lecture indépendante que le nom témoin est présent et relever le nombre d’entrées immédiatement avant l’action. Pour un essai de donnée périmée, changer uniquement la réponse du résolveur de laboratoire après cette mesure, puis comparer la réponse directe et la réponse en cache.
3. Essayer successivement le refus de consentement et une édition sans droit, dans l’interface puis dans le chemin de commande prévu par le produit. Attendre un refus avant toute purge. Ne pas continuer le même scénario si l’entrée témoin a expiré entre deux mesures.
4. Repartir d’un instantané comparable et d’une édition autorisée. Confirmer une seule intervention dans l’interface. Relever `state`, `reason`, `beforeCount`, `afterCount`, la durée et le comportement du client. Aucun nom résolu n’est nécessaire dans le rapport partagé.
5. Avant d’effectuer une nouvelle résolution, vérifier séparément le cache. Puis interroger le nom de laboratoire via le client DNS, comparer à la réponse de référence et enregistrer le résultat fonctionnel. Les requêtes de contrôle fonctionnel peuvent elles-mêmes repeupler le cache et doivent suivre sa mesure.
6. Répéter avec un cache déjà vide, du trafic qui le repeuple, un accès refusé et une sonde indisponible. L’instantané de VM sert à rétablir l’état initial du banc entre essais.

| Observation | Verdict attendu |
| --- | --- |
| La première sonde retourne zéro | `already_clear`. Aucun processus de vidage. |
| La première sonde est indisponible | `failed / precheck_unavailable`. Aucune action de vidage. |
| La commande réussit, puis une sonde indépendante lit zéro | `verified / empty_cache_observed` pour l’état du cache à cet instant. La résolution du symptôme reste une mesure distincte. |
| Des entrées persistent ou la seconde lecture échoue | `partial` avec le nombre après intervention ou `null`, selon le cas. Une entrée provenant du fichier Hosts ou une activité concurrente peuvent empêcher une observation à zéro. |
| L’outil est refusé ou ne démarre pas | `failed`. Si l’exécution a démarré mais son résultat reste inconnu après le délai, `partial / execution_unconfirmed`. |

## SFC et DISM — protocole à qualifier

Cette famille relève d’une intervention manuelle de technicien dans la VM. Préparer un support Microsoft de réparation compatible avec l’édition, la langue, l’architecture et le niveau de maintenance testés, sans téléchargement requis. Vérifier l’espace libre et l’absence d’opération de maintenance ou de redémarrage en attente. Préserver les données du cas et vérifier le démarrage de l’instantané témoin. [Microsoft — réparer une image Windows](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/repair-a-windows-image?view=windows-11) · [Microsoft — contrôle des fichiers protégés](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/sfc)

| Étape | Preuve et critère |
| --- | --- |
| Préparer les cas | Une VM saine, une image de laboratoire portant un défaut connu du magasin, une image portant un défaut connu de fichier protégé et un cas avec source de réparation indisponible. Utiliser des images préparées par le responsable du banc. Les causes attendues sont étiquetées avant l’essai. |
| Confirmer le symptôme | Définir un test fonctionnel reproductible. Relever les résultats de DISM ScanHealth, SFC VerifyOnly et les extraits horodatés pertinents de DISM.log et CBS.log. CheckHealth seul lit un état déjà enregistré et ne suffit pas à réexaminer l’image. |
| Autoriser l’intervention | Présenter le diagnostic, les preuves, la source locale proposée, la durée possible et le risque de remplacement de composants protégés. Le technicien consigne le consentement et vérifie que le retour à l’instantané fonctionne. |
| Exécuter dans la VM | Pour un magasin déclaré réparable, utiliser DISM RestoreHealth avec la source validée et LimitAccess. Après contrôle du magasin, utiliser SFC Scannow si l’intégrité des fichiers protégés le justifie. En cas de source incompatible ou d’image non réparable, arrêter et conserver l’erreur. |
| Vérifier | Rouvrir une session, ou redémarrer si demandé. Répéter ScanHealth, VerifyOnly et le test fonctionnel initial. Rattacher les journaux à cette exécution et vérifier que la VM témoin conserve sa fonction. Un code de sortie seul ne qualifie pas la réparation. |
| Décider | Vérification d’intégrité et fonction initiale rétablies : réussite du cas testé. Fonction encore défaillante : résultat partiel. Vérification incomplète, source manquante ou anomalie non expliquée : intervention manuelle. Régression : restaurer l’instantané et répéter le contrôle du démarrage et du scénario témoin. |

La qualification doit publier par build le nombre de cas exécutés, les résultats attendus et obtenus, les faux positifs sur témoins, les durées, les régressions et le nombre de retours vérifiés. Aucun taux de réussite clinique ou commercial ne peut être déduit des tests synthétiques de cette passe.

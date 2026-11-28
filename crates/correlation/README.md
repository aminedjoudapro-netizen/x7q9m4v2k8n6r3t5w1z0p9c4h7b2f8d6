# Corrélation temporelle des incidents Windows

`correlate` reçoit un lot d’observations normalisées d’un seul poste et renvoie des associations accompagnées de leurs preuves. La bibliothèque Rust utilise uniquement la bibliothèque standard. Elle s’installe et se teste indépendamment du client SystemWorks.

## Contrat d’entrée

| Type | Observation en provenance du journal Système |
|---|---|
| `UnexpectedRestart` | Fournisseur `Microsoft-Windows-Kernel-Power`, événement 41 |
| `BugCheck` | Fournisseur `Microsoft-Windows-WER-SystemErrorReporting`, événement 1001 |
| `Other` | Événement étranger à cette règle |

Chaque observation porte une référence source opaque et non vide et, lorsqu’il est disponible, son instant de création dans le journal en millisecondes Unix UTC. La référence doit distinguer les journaux et leurs générations si leurs numéros d’enregistrement peuvent se répéter. Les compteurs et dates de scan des rapports actuels ne fournissent pas les informations nécessaires. Une future intégration devra fournir les heures de création de chaque enregistrement. [Événements de redémarrage Windows (Microsoft Learn)](https://learn.microsoft.com/en-us/troubleshoot/windows-server/performance/troubleshoot-unexpected-reboots-system-event-logs)

## Règle et sortie

`events.restart_near_bugcheck` associe un redémarrage inattendu à un bugcheck si chacun est l’élément le plus proche de l’autre et si l’écart absolu est inférieur ou égal à 120 secondes. La fenêtre est un choix initial de diagnostic. Les égalités et les doublons d’heure entre événements concurrents sont écartés. Une preuve ne peut appartenir qu’à une association, et les associations sont retournées par heure de redémarrage croissante, indépendamment de l’ordre d’entrée.

Chaque association donne les deux références de preuve, l’écart en millisecondes, l’identifiant et la fenêtre de la règle, un niveau de confiance faible et la limite d’interprétation. La proximité seule ne permet d’établir ni une session de démarrage commune, ni l’ordre des incidents sous-jacents, ni une cause. L’absence d’association peut aussi refléter des événements non collectés ou publiés tardivement. La revue sur Windows devra s’appuyer sur des événements individuels et, si disponibles, les identifiants de démarrage, codes d’arrêt et informations des vidages.

Le résultat dénombre les références manquantes, les doublons exacts excédentaires, les identifiants conflictuels et les observations pertinentes sans heure après dédoublonnage. Un conflit sur le type ou l’horodatage invalide tout le groupe correspondant à l’identifiant. Les tris et recherches binaires coûtent `O(n log n)` comparaisons et `O(n)` mémoire, résultat inclus. Les identifiants sont empruntés aux entrées.

## Tests et mesure

Depuis la racine de SystemWorks, avec Rust 1.88 ou plus récent.

```sh
cargo fmt --manifest-path crates/correlation/Cargo.toml --all --check
cargo test --manifest-path crates/correlation/Cargo.toml --locked --offline
cargo clippy --manifest-path crates/correlation/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo test --manifest-path crates/correlation/Cargo.toml --release --locked --offline --test scale -- --nocapture
```

Les huit tests ont réussi avec Rust 1.88.0 et 1.100.1 sur Linux x86_64. Les contrôles de formatage et de Clippy ont réussi avec 1.100.1. Sept processus de test optimisés sous Rust 1.100.1 et sur Intel Xeon Platinum 8573C ont traité chacun 10 000 observations synthétiques désordonnées et vérifié le contenu précis des 2 500 associations attendues.

| Mesure | Minimum | Médiane | Maximum |
|---|---:|---:|---:|
| Durée de `correlate` | 1 100 µs | 1 245 µs | 1 456 µs |
| Pic RSS du processus de test | 2 996 Kio | 3 040 Kio | 3 064 Kio |

Le chronomètre exclut la création du jeu d’entrée et les assertions. Le pic RSS provient de `VmHWM` dans `/proc/self/status` et comprend le processus de test, le jeu synthétique et ses résultats. Ces valeurs mesurent ce lot sous Linux. La collecte des événements, la pertinence de la fenêtre sur des incidents réels et la consommation du client intégré nécessitent une validation Windows.

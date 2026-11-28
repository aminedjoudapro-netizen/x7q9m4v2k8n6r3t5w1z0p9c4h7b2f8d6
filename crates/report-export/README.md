# Résumé expurgé de diagnostic

`export_summary(report_json: &[u8]) -> Result<String, ExportError>` reçoit le JSON UTF-8 d’un seul rapport SystemWorks et produit un résumé ASCII compact en mémoire. Pour une future intégration, sérialiser le rapport sélectionné côté Rust, appeler l’API et présenter exclusivement le résumé résultant pour aperçu ou enregistrement. Les variantes d’erreur permettent d’afficher des messages localisés sans révéler le rapport.

## Contrat v1

La sortie suit le [schéma JSON v1](schema/summary-v1.schema.json). Les noms de champs, le nom du schéma et sa version sont des constantes. Tous les autres nombres sont calculés à partir d’un catalogue fermé.

| Champ | Contenu |
|---|---|
| `checks.ok`, `checks.review`, `checks.partial`, `checks.unavailable` | Nombre de contrôles reconnus avec chacun de ces états |
| `checks.invalid` | Nombre de contrôles reconnus en doublon ou dont l’état est absent, non textuel ou hors catalogue |
| `checks.missing` | Nombre de contrôles du catalogue sans observation |
| `findings.observed` | Nombre de constats reconnus et distincts, borné à 13 |

Les compteurs de contrôles totalisent exactement 13 emplacements. Le catalogue correspond aux cinq services suivis, aux cinq contrôles d’événements, à deux contrôles réseau et au contrôle Plug-and-Play. Le contrôle de secours `services.scm` indique l’échec d’ouverture du gestionnaire de services. S’il est seul et `unavailable`, les cinq services sont indisponibles. S’il est en doublon, a un autre état ou coexiste avec un état individuel de service, les cinq emplacements deviennent invalides pour éviter d’imputer une couverture incertaine. Le catalogue des constats reprend les contrôles susceptibles d’émettre un constat et le manque d’espace Windows. L’absence d’un constat ne suffit pas à établir que son contrôle a été exécuté avec succès.

Les identifiants internes servent uniquement à reconnaître les entrées. Les champs de matériel, le texte libre, les horodatages, les liens, les valeurs détaillées, les noms, chemins, numéros de série et identifiants d’appareil restent dans le rapport local. Les nombres entrants peuvent eux-mêmes contenir un identifiant d’enregistrement, un code, une adresse encodée ou une capacité qui distingue un poste. Tous les chiffres exportés proviennent de la version ou des décomptes sur le catalogue. La provenance du rapport reste à établir par l’intégration, et la combinaison des états reste liée à la situation diagnostiquée.

Les sections `diagnostics`, `checks` et `findings` absentes ou nulles sont traitées comme manquantes. Les champs supplémentaires et les identifiants hors catalogue sont ignorés. Un document invalide, une section de type inattendu ou un membre non objet dans un tableau provoque une erreur. Les doublons des clés lues sont rejetés. Les erreurs ne contiennent que des messages constants.

## Bornes et dépendances

- La limite du rapport entier est de 4 Mio, vérifiée avant lecture. Chaque tableau diagnostique est limité à 256 Kio et 128 entrées.
- L’analyse JSON vérifie la syntaxe et emprunte les sections et lignes à l’entrée avec `serde_json::value::RawValue`. La projection laisse les valeurs non sélectionnées dans le tampon d’entrée. La taille de chaque tableau est vérifiée avant de construire son vecteur temporaire de références. La limite d’entrées s’applique ensuite avant de lire leurs champs. Seuls les identifiants et états sélectionnés sont décodés en chaînes temporaires.
- `serde` 1.0.229 avec `derive` définit la projection et le type de sortie. `serde_json` 1.0.154 avec `raw_value` fournit les références empruntées. Les deux sont disponibles sous MIT ou Apache-2.0. Les onze paquets externes du verrou de la crate concordent avec le verrou racine par nom, version, source et checksum. Le manifeste et le verrou racine sont hors du périmètre de cette bibliothèque. [serde sur crates.io](https://crates.io/crates/serde/1.0.229), [serde_json sur crates.io](https://crates.io/crates/serde_json/1.0.154)

## Validation

Depuis la racine de SystemWorks.

```sh
cargo fmt --manifest-path crates/report-export/Cargo.toml --all --check
cargo test --manifest-path crates/report-export/Cargo.toml --locked --offline
cargo clippy --manifest-path crates/report-export/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo run --manifest-path crates/report-export/Cargo.toml --release --locked --offline --example benchmark
```

Les dépendances doivent être présentes dans le cache Cargo pour une validation hors ligne. Les neuf tests ont réussi sous Linux x86_64 avec Rust 1.88.0 et 1.100.1, dont un passage en profil optimisé sur 1.100.1. Le formatage, Clippy et rustdoc ont réussi avec 1.100.1. Le schéma Draft 2020-12 a été vérifié avec `jsonschema` et le golden ainsi que trois témoins négatifs.

Sept processus en mode optimisé avec Rust 1.100.1 et un Intel Xeon Platinum 8573C ont chacun traité 1 000 rapports synthétiques, soit 1 740 532 octets d’entrée. Chaque résultat de 162 octets a été comparé au golden.

| Mesure sur 1 000 rapports | Minimum | Médiane | Maximum |
|---|---:|---:|---:|
| Export et comparaison au golden | 5,951 ms | 6,876 ms | 9,649 ms |
| Pic RSS du processus | 4 000 Kio | 4 028 Kio | 4 044 Kio |

Le chronomètre démarre après la génération des rapports. Le pic RSS, lu dans `VmHWM`, comprend l’ensemble du processus et son jeu d’entrée en mémoire. Lors du raccordement au client Windows, valider la sélection du rapport, la présentation du résumé dans les deux langues et les octets effectivement enregistrés.

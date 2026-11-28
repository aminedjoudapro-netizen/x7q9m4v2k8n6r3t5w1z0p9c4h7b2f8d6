# Contrôle hors ligne du paquet Windows

Depuis la racine du dépôt, utiliser Python 3.11 ou ultérieur.

```sh
python -B tools/package-audit/check_package.py .
python -B tools/package-audit/test_package.py -v
```

Le contrôle lit les entrées `File` de `packaging/setup.nsi`. La section d’installation doit copier exactement `SystemWorks.exe`, `sw-report.exe`, `THIRD_PARTY_NOTICES.md`, `THIRD_PARTY_LICENSES.zip` et `SBOM.cdx.json` dans `$INSTDIR`. La recette doit générer `Uninstall.exe`. La casse et les séparateurs des chemins relatifs sont comparés selon une convention Windows. Les doublons, motifs glob, options NSIS sur `File`, variables de chemin et fichiers supplémentaires provoquent un échec. Cela couvre l’ajout direct d’un outil d’administration, d’un pilote, d’une clé privée ou de données de test.

Les lignes de la table des notices doivent correspondre aux composants et licences déclarés du SBOM CycloneDX. Les empreintes du SBOM et les fichiers `.crate` MPL du ZIP sont comparés à `Cargo.lock`. Les textes NSIS, WebView2 et les autres notices supplémentaires sont comparés à leur texte source avec normalisation des fins de ligne. Si Lucide est présent dans l’interface, sa notice archivée doit correspondre à `ui/LUCIDE-LICENSE.txt`. Le ZIP est lu sans extraction. Le contrôle rejette les chemins ambigus, les doublons de casse, les fichiers étrangers à la nomenclature et les textes de licence contenant un marqueur de clé privée PEM. Les limites sont de 32 Mio pour le ZIP sur disque, 4 096 membres, 8 Mio par membre et 64 Mio décompressés au total.

## Portée de la vérification

Le contrôle interprète la forme actuelle de la recette sans exécuter NSIS. Les seuls en-têtes autorisés sont les deux standards `LogicLib.nsh` et `FileFunc.nsh`. Un fichier local du même nom impose une revue. Les macros hors de la structure de `CheckLocation`, les autres directives de préprocesseur, les continuations et les commentaires de bloc imposent aussi une revue. La provenance des outils NSIS, de leurs en-têtes et de leurs plugins intégrés reste à vérifier dans l’environnement de compilation.

Le contrôle fonctionne sur les sources avant compilation. Il vérifie la cohérence des entrées déclarées et des notices livrées. La présence et le contenu PE des binaires compilés, le graphe Cargo effectivement lié, l’exhaustivité juridique des notices et la recherche de secrets dans des binaires relèvent de vérifications distinctes. Contrôler sous Windows le contenu du paquet produit, le comportement de l’installateur et du désinstalleur avec un profil isolé, et les empreintes du lot final selon la procédure de livraison locale.

## Résultats de la PR

Sous Linux, le contrôle passe sur une copie de `main` à `b81d295` avec deux exécutables déclarés, trois fichiers de notices, 239 composants et 445 membres ZIP. Il passe aussi sur une copie de la branche Compte à `b054d1d` avec 243 composants et 457 membres ZIP, dont la notice Lucide. Les 23 tests synthétiques passent en 3,4 s avec Python 3.12.14. Ils couvrent notamment la casse Windows, les chemins relatifs, les fichiers interdits, les directives de préprocesseur inattendues, les notices manquantes et les archives surdimensionnées. Aucune installation ni compilation Windows n’a été effectuée.

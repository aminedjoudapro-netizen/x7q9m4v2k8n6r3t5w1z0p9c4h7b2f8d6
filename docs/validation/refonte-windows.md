# Validation de la refonte sur Windows 10 Professionnel

Binaire x64 compilé localement, WebView2 158.0.4370.45. SHA-256 de l’exécutable livré le 28 novembre 2026 : `DB2C1F7EE9599BB72AC4ADA25BA6A88EB758D452D9C08A3A0B36851F4965E981`.

| Essai exécuté | Résultat |
|---|---|
| Cargo release verrouillé | 50 réussites, deux benchmarks ignorés dans cette suite |
| Interface Playwright sur Edge, deux tailles, FR et EN | 38 réussites |
| Catalogue, restrictions et comportement visuel | 17 réussites |
| Contrat IPC, schéma des données et audit du paquet | 38, 10 et 23 tests réussis |
| Export expurgé, bibliothèque isolée | 9 tests réussis |
| Exécutable réel, profil de validation | Analyse enregistrée, trois tailles de fenêtre, dix destinations du rail accessibles |
| Droits réels du client | Refus des commandes payantes en Free, licence Plus puis Professional, lecture CPU/GPU et processus, retrait de licence |
| Compte local | Photo, rotation du mot de passe, changement de nom de l’appareil, dix entrées du menu et déconnexion |
| Paquet NSIS | Compilation locale et inventaire vérifié, 243 composants de la nomenclature |

## Mesures sur la même machine

L’ensemble de travail cumule les processus de la fenêtre et de WebView2. Les pages partagées peuvent être comptées plusieurs fois. La mémoire a été relevée à la fin de chaque fenêtre. Le CPU est la fraction moyenne de la capacité totale de la machine.

| Activité | Fenêtre | Mémoire | CPU |
|---|---:|---:|---:|
| Repos avant refonte | 20,39 s | 316,66 Mio | 0,230 % |
| Repos après refonte | 20,16 s | 338,04 Mio | 0,048 % |
| Analyse réelle | 3,10 s | 357,63 Mio | 4,922 % |
| Surveillance active | 17,30 s | 361,69 Mio | 0,260 % |

L’écart de mémoire observé au repos est de +21,38 Mio. Les fenêtres d’analyse et de surveillance comprennent le coût de lecture des compteurs. Une exécution par scénario ne permet pas de conclure à une évolution générale du CPU. Aucun relevé historique comparable n’est disponible pour la surveillance active.

La purge réelle du cache DNS reste à qualifier sur une VM jetable. Windows 11, les FPS par jeu, la télémétrie thermique sans source fiable et l’installation sur une machine vierge restent hors du périmètre vérifié. Les captures contiennent des données locales et restent sur le poste.

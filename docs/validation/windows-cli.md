# Benchmark Windows du CLI de diagnostic

## Reproduction

Utiliser PowerShell 7.2 ou ultérieur sous Windows et un compte standard. Depuis la racine du dépôt, compiler le CLI en mode optimisé, puis exécuter le benchmark.

```powershell
cargo build --locked --release --bin sw-report
pwsh -NoProfile -File ./tools/benchmark.ps1 -Runs 30 -TimeoutSeconds 30
```

`-Executable` permet de désigner un autre emplacement du binaire compilé. `-Runs` fixe le nombre d'exécutions séquentielles. Chaque exécution démarre son propre processus. La première fait partie de la distribution. Conserver le même binaire, la cadence, le nombre d'exécutions, l'alimentation et les conditions de charge pour comparer deux séries. En mode normal, le script produit un seul objet JSON composé de mesures agrégées. Un échec arrête la série avec le code de sortie 1, un identifiant générique et, le cas échéant, le numéro de l'exécution concernée.

## Mesures et confidentialité

| Champ JSON | Définition |
|---|---|
| `runs` et `reports_validated` | Nombre d'exécutions et nombre de rapports conformes. Ils doivent correspondre pour obtenir un résultat. |
| `wall_ms` | Durée du lancement à la fin du processus, relevée avec l'horloge monotone. La validation du JSON est effectuée après le relevé. [Stopwatch](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.stopwatch) |
| `cpu_ms` | Temps CPU cumulé en modes utilisateur et noyau du seul processus CLI, en millisecondes. Les traitements concurrents du CLI peuvent cumuler du temps sur plusieurs cœurs. [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes) |
| `peak_working_set_mib` | Maximum de mémoire résidente suivi par Windows pendant la durée de vie du CLI, converti en Mio. Le compteur est lu après la sortie à l'aide du handle conservé. Il peut inclure des pages partagées. [PROCESS_MEMORY_COUNTERS](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters) |

Les valeurs `p50` et `p95` sont calculées au rang supérieur sur la série triée. `max` est la valeur la plus élevée observée. Les sorties standard et d'erreur du CLI sont capturées simultanément en mémoire, sans fichier de rapport ni transmission réseau. Le benchmark vérifie la sortie réussie et silencieuse sur stderr, l'horodatage RFC 3339 en UTC, les champs matériels et leurs types, les bornes et relations des mesures, les contrôles et les constats en anglais et en français. Les valeurs matérielles indisponibles sont acceptées lorsqu'elles sont `null`. Un tableau de constats vide est valide. Les valeurs, identifiants, preuves et horodatages individuels des rapports restent dans la mémoire du processus de test.

## Conditions et limites

L'essai local du 28 novembre 2026 utilise Windows 10 Pro x64 build `19045.6466`, PowerShell `7.6.9`, un compte standard, 8 processeurs logiques et environ 14,93 Gio de RAM utilisable. Le binaire est un build `release` x64 de SystemWorks 0.1.0. SHA-256 `226b895df2ce9cbeabb5c534e556748f0f42279120e88ea6f954112576988da3`. Le poste servait aux travaux de développement et les caches de Windows sont restés en service. Cette mesure couvre le CLI en analyse active, avec le collecteur matériel et les vérifications Windows. Le coût de l'interface, du WebView et de PowerShell, l'utilisation au repos, la répétabilité sur Windows 11 et la qualification des réparations sont hors de cette série.

## Résultats observés

Les 30 exécutions ont abouti et leurs 30 rapports ont satisfait le contrôle du schéma.

| Indicateur | p50 | p95 | Maximum |
|---|---:|---:|---:|
| Durée du processus | 2 669,692 ms | 7 270,867 ms | 7 591,219 ms |
| Temps CPU du processus | 1 031,250 ms | 1 203,125 ms | 1 218,750 ms |
| Pic de mémoire résidente | 13,496 Mio | 15,770 Mio | 16,695 Mio |

Des essais locaux avec un exécutable de test jetable ont confirmé le rejet d'un schéma incomplet, de stderr non vide, d'un code de sortie non nul et d'un dépassement du délai, ainsi que l'arrêt du processus ayant dépassé le délai. Un chemin d'exécutable absent a également été rejeté. Les messages capturés lors de ces essais excluaient la chaîne synthétique imprimée par l'exécutable et le nom du fichier absent.

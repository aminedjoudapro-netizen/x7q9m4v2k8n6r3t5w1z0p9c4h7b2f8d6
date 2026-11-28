# Performance du moteur matériel

## Champs et périmètre

| Mesure | Source et interprétation |
|---|---|
| Modèle CPU et processeurs logiques | Libellé `ProcessorNameString` du processeur logique 0 dans le registre matériel et nombre de processeurs logiques actifs tous groupes. [RegGetValueW](https://learn.microsoft.com/en-us/windows/win32/api/winreg/nf-winreg-reggetvaluew), [GetActiveProcessorCount](https://learn.microsoft.com/en-us/windows/win32/api/processtopologyapi/nf-processtopologyapi-getactiveprocessorcount) |
| Usage CPU | Pour un groupe, delta du temps noyau et utilisateur, avec déduction du delta d'inactivité déjà compris dans le temps noyau. Pour plusieurs groupes, compteur local `Processor Information(_Total)\% Processor Time` lorsqu'il est accessible. [GetSystemTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes), [Compteurs Windows](https://learn.microsoft.com/en-us/windows/win32/perfctrs/about-performance-counters) |
| Fréquence CPU | Moyenne entière du `CurrentMhz` signalé par Windows sur les processeurs logiques actifs, pour un groupe pris en charge. Il s'agit d'une fréquence issue de la gestion d'énergie de Windows. [ProcessorInformation](https://learn.microsoft.com/en-us/windows/win32/api/powerbase/nf-powerbase-callntpowerinformation), [PROCESSOR_POWER_INFORMATION](https://learn.microsoft.com/en-us/windows/win32/power/processor-power-information-str) |
| RAM physique | Capacité utilisable rapportée par Windows, occupation calculée par différence avec la RAM disponible. Les octets sont transmis en entier 64 bits. [GlobalMemoryStatusEx](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-globalmemorystatusex) |
| Volume Windows | Capacité et espace disponible pour le compte appelant, y compris les quotas éventuels, et point de montage lorsqu'il est résolu. Le volume est celui du répertoire Windows. [GetSystemWindowsDirectoryW](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemwindowsdirectoryw), [GetDiskFreeSpaceExW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getdiskfreespaceexw) |
| Modèles de disques | Noms conviviaux ou descriptions PnP des périphériques présents de classe `DiskDrive`. La liste peut contenir des disques virtuels et concerne l'ensemble de la machine. Elle ne fournit ni les numéros de série ni la correspondance entre disque physique et volume Windows. [Classes de périphériques](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/system-defined-device-setup-classes-available-to-vendors), [Propriétés PnP](https://learn.microsoft.com/en-us/windows/win32/api/setupapi/nf-setupapi-setupdigetdeviceregistrypropertyw) |
| Débits disque | Octets par seconde en lecture et écriture pour le volume logique Windows s'il est monté sur une lettre et fournit les compteurs `LogicalDisk`. Une valeur de zéro est un débit mesuré. [PdhAddEnglishCounterW](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhaddenglishcounterw), [PdhGetFormattedCounterValue](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhgetformattedcountervalue) |
| Adaptateur graphique | Libellé de l'adaptateur principal attaché au bureau de la session en cours. Une session distante ou virtuelle peut exposer un adaptateur différent du matériel installé. [EnumDisplayDevicesW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-enumdisplaydevicesw) |
| Batterie | Présence et pourcentage de charge selon le statut d'alimentation Windows. La charge peut être indisponible sur une machine dépourvue de batterie. [SYSTEM_POWER_STATUS](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-system_power_status) |

Une valeur optionnelle indisponible prend la valeur JSON `null`. Le contrat prévoit `temperature_c`, actuellement toujours `null`. L'occupation GPU, sa VRAM, l'usure de la batterie, le SMART, la télémétrie NVMe, la pression mémoire, les processus responsables des ralentissements et les alertes de surveillance relèvent d'étapes ultérieures.

## Cadence et exécution

La collecte se fait à la demande. L'interface exécute la collecte hors du fil graphique. Le collecteur utilise les API du système en mode utilisateur, sans sous-processus, pilote ou réseau. Les compteurs PDH reposent sur deux relevés espacés d'au moins une seconde. Si la requête PDH est indisponible, `GetSystemTimes` conserve une fenêtre de 150 ms sur les postes à un seul groupe de processeurs. Les mesures individuelles restent exploitables quand un autre collecteur échoue. La seconde d'attente est du temps écoulé, tandis que le temps CPU est relevé séparément. [Cadence des compteurs Windows](https://learn.microsoft.com/en-us/windows/win32/perfctrs/about-performance-counters), [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes)

## Validation locale du collecteur

Essai du 28 novembre 2026 sur Windows 10 Pro x64 build `19045.6466`, AMD Ryzen 5 PRO 2400G, 8 processeurs logiques et environ 14,93 Gio de RAM utilisable. Le processus s'exécutait sous un jeton utilisateur non élevé. La machine servait aussi aux tâches de développement. Aucune charge dédiée n'a été injectée.

Depuis la racine du dépôt, exécuter le benchmark ignoré par la suite normale.

```powershell
cargo test --locked --release hardware_snapshot_benchmark -- --ignored --nocapture
```

Le test collecte 30 instantanés séquentiels, mesure chaque appel à `snapshot()` à l'aide de l'horloge monotone et rapporte le premier appel du processus, le minimum, la médiane, le 95e percentile au rang supérieur, le maximum et le temps CPU utilisateur + noyau du processus par différence de deux appels à `GetProcessTimes`. La commande s'exécute après compilation. L'essai ne refroidit pas les caches de Windows. Le relevé de certaines API peut varier avec l'activité simultanée de la machine.

| Premier appel | Minimum | Médiane | p95 | Maximum | Total écoulé | CPU du processus |
|---:|---:|---:|---:|---:|---:|---:|
| 2,949 s | 1,008 s | 1,042 s | 1,232 s | 2,949 s | 33,936 s | 1,078 s |

L'essai a exécuté le test de référence en compilant le module seul dans un harnais Cargo avec les mêmes versions de dépendances. Le benchmark a retrouvé le nom, l'utilisation et la fréquence CPU, la RAM, la capacité du volume, les noms de disques, le nom de l'adaptateur graphique et les deux débits dans les 30 instantanés. Un relevé sous le même compte a donné deux noms de disques, des débits positifs et aucune batterie. Un premier essai de la fonction pendant des compilations concurrentes a donné une médiane de 1,30 s, un p95 de 2,40 s et un maximum de 4,30 s. Les cas avec plusieurs groupes de processeurs, volume sans lettre, quota actif, session sans bureau, batterie et Windows 11 x64 restent à vérifier.

## Mesures du produit à établir

| Indicateur | Objectif du cahier des charges | État |
|---|---|---|
| Taille installateur | Idéalement < 150 Mo | À relever sur l'artefact de distribution validé. |
| Taille installée | Idéalement < 500 Mo | À relever après installation, avec sauvegardes, historiques et outils comptés séparément. |
| Service de surveillance au repos | 30 à 80 Mo RAM si possible | Le collecteur actuel s'exécute à la demande. Le budget concerne le futur service continu. |
| CPU au repos | < 0,5 % sur la configuration de référence | Le temps du benchmark correspond à une série d'analyses actives. La mesure au repos de l'application entière reste à effectuer. |
| Démarrage et réactivité de l'interface | Temps de lancement et d'affichage initial, aucune attente prolongée du fil graphique | Mesurer l'application graphique avec ses processus WebView sur Windows 11 x64. |

Consigner la version de Windows, du navigateur embarqué, l'architecture, la RAM, le stockage, le mode d'alimentation, le temps écoulé depuis l'ouverture de session et le type de compte. Relever séparément la taille de l'installateur, la taille du dossier installé et les données créées après utilisation. Calculer le temps CPU et la mémoire de l'application avec ses processus enfants sur une fenêtre de 60 secondes au repos, après stabilisation. Mesurer ensuite une analyse manuelle avec la même instrumentation et relever son délai médian et son p95. Conserver les valeurs brutes et préciser l'unité et le dénominateur CPU.

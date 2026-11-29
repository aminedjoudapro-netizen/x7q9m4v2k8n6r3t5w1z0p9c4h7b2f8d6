# Preuves et qualification

La précédente livraison dispose du rapport docs/validation/refonte-windows.md et des résultats de la PR 48. Lors de la livraison commerciale, 44 tests UI, 15 tests Node éditions, 40 tests IPC et 23 tests paquet ont été exécutés. Les résultats et limites natifs sont décrits dans la PR 48.

Les journaux locaux de la maintenance indiquent une suite Rust terminée et 46 tests UI réussis, ainsi que deux tests du plan de service réussis. Ces journaux précèdent certaines modifications. Ils ne prouvent pas la validation de tout le HEAD transmis. Le Cloud doit exécuter les suites sur son SHA et consigner commande, environnement et résultat.

Restent notamment à qualifier sur la nouvelle branche : intervention sur service, nettoyage de staging, scans complets et personnalisés, matrice élargie des droits, rendu de toutes les pages et compatibilité Windows 11. Les tests de modifications sensibles passent en VM.

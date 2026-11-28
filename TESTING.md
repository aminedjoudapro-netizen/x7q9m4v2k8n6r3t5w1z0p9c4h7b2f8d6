# Validation

Depuis un terminal développeur MSVC x64 disposant de rc.exe dans PATH, exécuter cargo test --release --locked puis cargo build --release --locked. Le test ignoré du collecteur matériel est un benchmark explicite décrit dans docs/PERFORMANCE.md. Les tests de récupération créent des fichiers temporaires dédiés. Les fautes synthétiques ne sont pas injectées dans Windows.

Les preuves de comparaison avec les utilitaires Windows et les mesures réelles figurent dans docs/research/windows.md et docs/PERFORMANCE.md. Les premières vérifications graphiques avec données synthétiques ont couvert le consentement, l’annulation, les erreurs, les thèmes et plusieurs résolutions. Les procédures de test UI reproductibles font partie d’une mission Cloud.

Tous les essais sur le matériel local sont limités au poste Windows 10 x64 disponible. Le succès d’un test unitaire ne valide pas une procédure SFC/DISM, une mise à jour ni une restauration de Windows. Utiliser les critères de docs/RELEASE_CHECKLIST.md avant diffusion.

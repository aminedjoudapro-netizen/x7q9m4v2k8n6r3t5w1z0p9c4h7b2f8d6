# Acceptation avant diffusion

- Construire à partir du commit revu, avec Cargo.lock, sans secret ni rapport de poste dans les archives.
- Vérifier les empreintes, la cible, les notices, les droits WebView2Loader et toutes les conditions de distribution. Contrôler les avis publiés depuis le précédent audit.
- En VM propre Windows 11 x64 sous utilisateur standard, vérifier première installation, démarrage hors ligne avec runtime présent, message si le runtime manque, relance, mise à niveau et désinstallation.
- Tester au moins un refus d’accès, un capteur absent, l’historique corrompu, la sauvegarde absente et l’échec d’écriture. Vérifier les octets restaurés.
- Mesurer démarrage à froid, RAM de l’arbre WebView2, CPU au repos et lors de l’analyse, volume disque et durée d’analyse sur plusieurs machines.
- Valider lecteur d’écran, clavier, DPI, FR/EN, Windows 11, puis les autres cibles annoncées.
- Avant commercialisation, résoudre disponibilité de marque, droits des actifs, signature Authenticode, avis de confidentialité, CGU et modèle commercial. Aucune clé de signature de production dans Git.
- Diffusion externe d’un binaire ou lancement commercial soumis à l’accord du propriétaire.

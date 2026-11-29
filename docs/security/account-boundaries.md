# Frontières de sécurité du compte local

Revue statique du code intégré à `main` au commit `1d92d9c`. Le compte est
facultatif. Les diagnostics gratuits restent accessibles en invité. La licence
concerne l’installation du client dans le profil Windows courant. L’émetteur
des licences travaille dans un environnement séparé. [Parcours Compte](../ACCOUNT.md) · [Modèle de menace général](../THREAT_MODEL.md)

## Protections et vérifications par frontière

### WebView vers le client Rust

La capability de la fenêtre locale `main` expose `account(request: JSON)`.
Le client choisit les dossiers de profil et de licence. Le moteur de comptes
valide les champs autorisés pour chaque action. Le répartiteur séparé des
actions de licence lit les champs attendus et impose une session pour le
renommage ou le retrait. L’activation d’une preuve signée est accessible en
invité. Le retrait exige `confirmed: true`. [Capability](../../tauri.conf.json) · [Répartiteur natif](../../src/main.rs) · [Validation des requêtes](../../src/account.rs)

Le contrôle IPC vérifie la déclaration et la portée de la commande. Les tests
UI vérifient les menus et le consentement avec un pont simulé. La revue
locale de #34 a exercé ces parcours dans WebView2. Ajouter des assertions
automatisées au niveau IPC pour le refus en invité et sans confirmation,
ainsi que la conservation du jeton et de l’identité. Le répartiteur des
actions de licence devrait partager la validation stricte des objets du moteur
de comptes. Ajouter des témoins synthétiques avec des champs inconnus ou du
mauvais type et vérifier le refus avant mutation du profil ou du jeton.
[Tests du contrat](../../tools/ipc-contract/test_ipc_contract.py) · [Parcours UI Compte](../../tests/ui/account.spec.mjs)

### Profil Windows, DPAPI et disponibilité

Le magasin du profil utilise DPAPI dans le contexte de l’utilisateur Windows
courant, avec l’interface DPAPI désactivée. Le document scellé contient le
profil et un vérificateur PBKDF2-HMAC-SHA-256 à 600 000 itérations, avec un
sel propre à chaque jeu d’identifiants. Un verrou de fichier sérialise les
accès. Les écritures créent un fichier temporaire, synchronisent son contenu
et remplacent le fichier actif. Une lecture impossible ou un document
invalide rend une erreur. Les tests de contention et de corruption vérifient
la préservation des données. La frontière de protection reste l’identité
Windows. Le processus de l’utilisateur courant reçoit les données déchiffrées
nécessaires aux opérations. Le magasin de profil utilise les autorisations
du dossier Windows. [Protection, magasin et tests Windows](../../src/account.rs)

Compléter les tests avec un second compte Windows de laboratoire, un
répertoire temporaire non accessible et une interruption contrôlée sur une
copie du profil. Vérifier le refus, la préservation du dernier état valide
et la reprise documentée. Le moteur d’historique des rapports est un magasin
distinct. La récupération de rapports ne couvre pas ces profils. [Interface du compte](../ACCOUNT.md) · [Récupération des rapports](../REPAIR_CATALOG.md)

### Session et tentatives de connexion

La session vit dans le processus, sans délai d’inactivité. La déconnexion
l’efface. À chaque action de
compte liée à une session, le magasin vérifie le chemin du profil et la version
des identifiants représentée par le sel. Un changement de mot de passe exige
l’ancien mot de passe, crée un sel frais et invalide les autres sessions à
leur prochaine vérification. Le compteur d’échecs persiste par profil, avec
un compartiment commun pour les identifiants inconnus et un délai évalué à
partir de l’horloge locale. Les tests couvrent deux instances de session, la
rotation des identifiants et la persistance de la limite de tentatives. [Sessions et tests d’identifiants](../../src/account.rs)

Le répartiteur traite la déconnexion avant une lecture optionnelle de la
licence. Pour les autres opérations de profil, un échec de lecture de la
licence peut bloquer l’action avant l’écriture du profil. La lecture d’état
peut initialiser l’identité d’installation. Ajouter un test natif avec un
magasin de licence temporairement indisponible. Vérifier la déconnexion
effective, la préservation du profil et la reprise d’une opération ordinaire
après rétablissement du magasin. [Ordre des opérations natives](../../src/main.rs)

### Installation, édition et expiration

L’identité d’installation est issue de 16 octets aléatoires conservés dans le
profil de données. Le client vérifie la signature Ed25519 et l’édition
autorisée, la correspondance de cette identité et l’expiration RFC 3339 en
UTC. L’échéance est exclusive. Une preuve absente ou invalide donne Free
lorsque le magasin, l’identité et la clé de confiance sont utilisables.
L’état et le renommage relisent la preuve existante avec l’heure locale.
L’activation vérifie la preuve soumise et le retrait supprime la preuve
locale de l’installation. Les tests couvrent l’identité stable,
la mauvaise identité, la clé incorrecte, l’édition, l’échéance et une
activation invalide qui préserve l’activation valide précédente.
[Vérification et tests de licence](../../src/licensing.rs)

L’identité est attachée au dossier de données du compte Windows. Une
restauration de ce dossier peut restaurer l’identité. L’heure du poste sert
de référence locale. Hors ligne, l’expiration et les mises à jour de
confiance sont les seuls points de réévaluation de la validité en l’absence
de révocation instantanée. Ajouter un test natif
avec l’heure injectée autour de l’échéance pour les futures fonctions
soumises à licence, et faire vérifier l’autorisation dans Rust au moment de l’action.
L’édition rendue dans l’interface représente le dernier état reçu.
[Stockage et limites hors ligne](../OFFLINE_LICENSE.md) · [Affichage de l’édition](../../ui/account.js)

### Désactivation et clé du propriétaire

Le retrait confirmé efface la preuve locale et conserve l’identité et le nom
de l’installation. Un jeton encore valide autorise une nouvelle activation
pour cette même identité. La session d’un profil local autorise la gestion
de l’activation partagée par les profils du même compte Windows. Compléter
les tests avec deux profils fictifs pour vérifier que cette portée correspond
à l’interface et que le refus de retrait laisse le jeton intact.
[Retrait natif](../../src/main.rs) · [Magasin de licence et tests](../../src/licensing.rs)

Le client contient une clé publique. L’outil propriétaire crée la clé privée
PKCS#8 non chiffrée dans le dossier local du propriétaire. À la création, une
DACL protégée accorde l’accès au SID du propriétaire sur le nouveau dossier
et le nouveau fichier. Une clé déjà présente est relue après contrôle du type
et de la taille du fichier. Le chemin de lecture ne revérifie pas la DACL
effective du dossier ou du fichier existant. Avant distribution, ajouter un
test Windows sur un profil propriétaire jetable pour la création sans écrasement, les ACL
effectives et la réouverture après sauvegarde. L’inspection du paquet final
doit confirmer la présence des seuls binaires clients et la provenance de la
clé publique. La rotation réclame un nouveau client et la réémission des
licences. [Outil propriétaire](../../src/bin/sw-license-admin.rs) · [Procédure de confiance](../OFFLINE_LICENSE.md) · [Recette NSIS](../../packaging/setup.nsi)

## Validation

Cette revue Cloud a vérifié les chemins, les références aux tests et le code
versionné en lecture seule. Les essais Windows mentionnés dans les PR de
livraison relèvent de l’équipe locale. Les cas complémentaires de cette page
sont des validations défensives à réaliser sur des données et profils de test.
[Validation locale du client Compte](https://github.com/aminedjoudapro-netizen/x7q9m4v2k8n6r3t5w1z0p9c4h7b2f8d6/pull/34#issuecomment-7243148955)

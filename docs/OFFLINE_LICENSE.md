# Licences hors ligne de SystemWorks

Le client vérifie les licences Ed25519 en local. Le propriétaire émet les licences depuis un outil séparé, `sw-license-admin.exe`. Le client contient la clé publique de confiance. Le programme d'installation du client doit rester limité aux binaires client et CLI de diagnostics. La signature et l'activation utilisent uniquement les fichiers locaux. [API Ed25519 de ring](https://docs.rs/ring/0.17.14/ring/signature/struct.Ed25519KeyPair.html)

## Préparer une clé propriétaire

Exécuter les commandes sous le compte Windows du propriétaire depuis la racine du projet. La première commande d'administration qui crée une clé est `generate-key`. Choisir un nom distinct pour chaque environnement. `staging` est réservé aux essais.

```powershell
cargo build --release --locked --bin sw-license-admin
$admin = Join-Path $PWD 'target/release/sw-license-admin.exe'
& $admin generate-key staging
if ($LASTEXITCODE -ne 0) { throw 'Création de clé échouée' }
```

Le fichier PKCS#8 non chiffré est créé dans le dossier local Windows connu `SystemWorks-Owner`, indépendant de l'arbre Git. Par exemple, la clé `staging` se trouve dans `%LOCALAPPDATA%\SystemWorks-Owner\key-staging.pk8`. La création atomique du fichier réserve son nom. Une seconde demande portant ce nom échoue en préservant son contenu. Réutiliser la clé existante avec `public-key staging` si le poste a déjà été provisionné. Le fichier et le nouveau dossier sont créés avec une DACL protégée qui accorde l'accès au seul SID du compte courant. L'outil imprime uniquement la clé publique au format base64url. Gérer la sauvegarde privée avec les protections du compte ou un coffre choisi par le propriétaire. Une clé perdue doit être remplacée, puis les clients doivent recevoir une nouvelle version et leurs licences être réémises. [Dossiers connus Windows](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shgetknownfolderpath), [descripteurs de sécurité Windows](https://learn.microsoft.com/en-us/windows/win32/secauthz/security-descriptors)

## Construire un client qui reconnaît cette clé

Une clé de développement de secours est fournie pour les compilations ordinaires. Son secret a uniquement existé en mémoire lors de sa création et est indisponible pour émettre des licences. Pour construire un client utilisable avec la clé du propriétaire, lire sa clé publique depuis le binaire administrateur et fournir la valeur à Cargo dans la même session.

```powershell
$admin = Join-Path $PWD 'target/release/sw-license-admin.exe'
$public = & $admin public-key staging
if ($LASTEXITCODE -ne 0 -or $public -cnotmatch '^[A-Za-z0-9_-]{43}$') {
    throw 'Clé publique indisponible'
}
$env:SYSTEMWORKS_LICENSE_PUBLIC_KEY_B64 = $public
try {
    cargo build --release --locked --bin SystemWorks --bin sw-report
    if ($LASTEXITCODE -ne 0) { throw 'Compilation échouée' }
    # Exécuter la recette de packaging locale habituelle dans cette session.
} finally {
    Remove-Item Env:SYSTEMWORKS_LICENSE_PUBLIC_KEY_B64 -ErrorAction SilentlyContinue
}
```

Cargo suit l'entrée `option_env!` et recompile le module lorsque la valeur change. Une compilation ultérieure sans la variable utilise de nouveau la clé de secours. Une valeur fournie invalide provoque une erreur de confiance à l'exécution. Pour une distribution de production, conserver la provenance de la clé publique du propriétaire et tester une activation avec un client issu de l'artefact final avant livraison.

## Émettre et activer

1. Relever l'identifiant d'appareil affiché par le client. Il contient 22 caractères base64url et provient de 16 octets aléatoires issus du générateur du système. Il reste stable tant que le stockage local du client est conservé.
2. Signer le jeton sur le poste propriétaire. Les éditions signables sont Standard, Advanced, Professional, Business Standard, Business Premium et Enterprise. Une date d'expiration RFC 3339 en UTC est obligatoire et doit être future. Les dates ci-dessous sont des exemples.

   ```powershell
   $token = & $admin issue staging '<identifiant-appareil>' 'Professional' '2027-11-28T18:00:00Z'
   if ($LASTEXITCODE -ne 0) { throw 'Émission échouée' }
   ```

3. Remettre le jeton au détenteur de cet appareil. Il peut le coller dans SystemWorks ou l'importer depuis un fichier texte contenant le jeton sur une ligne. Le client vérifie la signature, l'édition, l'expiration et l'identifiant avant de modifier l'activation. Un jeton invalide n'écrase pas une activation existante.

Un jeton prend la forme `SWL1.<charge-base64url>.<signature-base64url>`, sans padding et au maximum 2 048 octets. `SWL1.<charge-base64url>` forme le message exact signé. La charge UTF-8 contient les champs JSON `deviceId`, `plan` et `expires`. Les espaces Unicode et le BOM UTF-8 décodé sont tolérés aux extrémités du texte fourni. Le jeton signé est lisible et contient l'identifiant d'appareil aléatoire, l'édition et l'expiration. Éviter de le copier dans les journaux, les tickets ou le dépôt.

## Stockage et limites

Le client garde le jeton signé et son identifiant dans son dossier d'application. Un fichier temporaire créé sans écrasement est synchronisé puis renommé sur le même volume. Un verrou sérialise les opérations. Les états relus vérifient de nouveau la signature et l'expiration. Une preuve absente, invalide, expirée ou liée à un autre identifiant donne l'édition Free. Renommer l'appareil conserve l'identifiant et la licence. Désactiver retire le jeton local après consentement dans l'interface. Une copie encore valide peut être réactivée sur ce même identifiant.

L'identifiant représente une installation et un profil de données. Une réinstallation sans ces données crée un autre identifiant. Une copie complète ou une restauration du dossier peut rétablir l'identifiant original. Le poste peut changer son horloge ou modifier son exécutable. La vérification hors ligne ne permet pas la révocation immédiate, l'application d'un quota multiposte global ni une heure indépendante. Une rotation de clé publique exige un nouveau build. Aucun compte réseau, fournisseur de paiement ni service payant n'intervient.

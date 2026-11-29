# Distribution sans dépense

Exigence permanente : aucun certificat payant, abonnement de signature, compte payant ou paiement en production. Le client EXE de développement est conservé. Le dépôt public ne signifie pas publication du logiciel au Store.

La signature MSIX est effectuée gratuitement par Microsoft après certification Store. Inscription individuelle gratuite annoncée par Microsoft, sous réserve du pays, du parcours de vérification et des conditions du compte. L’âge et le statut du propriétaire restent à vérifier avant inscription. Aucune inscription n’est effectuée ici.

Sources officielles :
- https://learn.microsoft.com/windows/apps/package-and-deploy/code-signing-options
- https://learn.microsoft.com/windows/apps/publish/partner-center/open-a-developer-account
- https://learn.microsoft.com/windows/apps/package-and-deploy/app-capability-declarations
- https://learn.microsoft.com/windows/msix/desktop/desktop-to-uwp-prepare
- https://learn.microsoft.com/windows/msix/desktop/desktop-to-uwp-manual-conversion

## Architecture à qualifier

Rust/Tauri reste un processus Win32 full trust, empaqueté avec runFullTrust. Prévoir une identité et un Publisher attribués par Partner Center, des ressources PNG, le manifeste MSIX et MakeAppx du SDK Windows. Le chargement de WebView2 doit être qualifié sur machine vierge avec stratégie Evergreen et message de dépendance explicite.

Le registre et le système de fichiers peuvent être virtualisés par MSIX. Migrer le démarrage facultatif vers StartupTask, vérifier les chemins de données et la conservation des comptes/licences lors des mises à jour. La surveillance native reste sans privilèges élevés. Les services empaquetés et l’élévation sont soumis aux versions Windows, capacités restreintes et acceptation Microsoft. allowElevation ne peut pas être supposé accordé à un compte individuel.

SFC, DISM et toute intervention nécessitant une élévation exigent une architecture approuvée et une qualification VM. Conserver une distribution EXE de développement et étudier un compagnon Win32 gratuit distribué directement si une capacité essentielle est refusée. Un EXE non signé reste soumis aux avertissements Windows. Aucun contournement des protections.

Les sept offres restent définies dans commercial/. La signature du paquet n’attribue aucune licence commerciale. Les paiements, règles Store relatives à la facturation, renouvellements et éventuelles commissions sont à qualifier avant commercialisation.

## État de validation

MakeAppx du SDK Windows est présent. Aucun compte Store ni identité Publisher confirmé, aucun certificat acquis. Installation, désinstallation et mises à jour MSIX restent à tester dans une VM avec identité de test et confiance de test locale. Ne pas installer un certificat de test sur le poste principal. Aucun paquet n’est soumis au Store.

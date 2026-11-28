# Facturation en bac à sable

Ce module se lance avec Python depuis le dépôt. La commande `python -B -m unittest discover -s commercial/sandbox` teste les devis et les événements. Les commandes restent en mémoire. La taxe passée au simulateur sert exclusivement aux scénarios de test.

Pour la production, le serveur devra établir le devis à partir du catalogue versionné, de la juridiction fiscale et des conditions applicables. Il conservera le total accepté et la version des conditions. Un prestataire hébergera le formulaire bancaire. Au retour du client, la commande restera en attente jusqu’à vérification serveur du webhook signé, du mode de production, de la référence, du montant et de la devise. Chaque identifiant d’événement devra être traité une seule fois dans une transaction persistante.

Seule la confirmation vérifiée autorisera un travail de signature Ed25519 rattaché à la commande, à l’appareil et à la période acquittée. Le client vérifiera la licence. Un renouvellement créera une nouvelle échéance et une nouvelle licence. Une résiliation interrompra les échéances futures. Un refus ou une annulation conservera les droits déjà payés jusqu’à expiration. Le mode hors ligne limite la révocation immédiate.

Le fournisseur, le contrat marchand, les commissions, la gestion des taxes, les conditions de vente et l’hébergement du serveur de vérification restent à définir avant toute mise en production. Le simulateur est indépendant du client installé et des clés de licence.

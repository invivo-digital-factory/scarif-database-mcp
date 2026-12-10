# language: fr
@anonymization
Fonctionnalité: Pseudonymisation de textes en ligne de commande
  Un outil local, qui ne compile pas scarif, pseudonymise du texte libre avec le secret et la table de correspondance que
  scarif a déjà configurés sur le poste : il envoie sur l'entrée standard un JSON {"texts": [...]} à la sous-commande
  « pseudonymize » et lit sur la sortie standard un JSON {"texts": [{"pseudonymized": ..., "typed": ...}, ...]}.
  « pseudonymized » suit le même chemin que le texte libre des résultats du serveur ; « typed » remplace chaque donnée
  détectée par son type, sans dépendre d'aucune clé. Une entrée invalide ne produit aucune sortie.
  Les valeurs « canari » des exemples sont inventées pour ne désigner personne.

  Contexte:
    Étant donné un répertoire de données neuf

  Règle: Une donnée détectée est pseudonymisée comme dans les résultats du serveur et remplacée par son type dans la version typée

    Scénario: Un texte avec une adresse e-mail et un téléphone reçoit ses pseudonymes et sa version typée
      Quand l'outil local envoie sur l'entrée standard :
        """
        {"texts": ["Contact : ylwenna.kervadec@canary-mail.fr, tél 06 41 27 83 95."]}
        """
      Alors la sortie contient 1 texte
      Et le texte 1 pseudonymisé ne contient ni "ylwenna.kervadec@canary-mail.fr" ni "06 41 27 83 95"
      Et le texte 1 pseudonymisé est celui que le serveur donne pour le texte libre
      Et le texte 1 typé vaut "Contact : EMAIL, tél PHONE."

    Scénario: Un texte sans donnée personnelle reste identique dans les deux versions
      Quand l'outil local envoie sur l'entrée standard :
        """
        {"texts": ["Le déploiement du service est terminé."]}
        """
      Alors le texte 1 pseudonymisé vaut "Le déploiement du service est terminé."
      Et le texte 1 typé vaut "Le déploiement du service est terminé."

  Règle: La sortie garde la longueur et l'ordre de l'entrée

    Scénario: Trois textes, dont un vide, ressortent dans le même ordre
      Quand l'outil local envoie sur l'entrée standard :
        """
        {"texts": ["écrire à ylwenna.kervadec@canary-mail.fr", "", "appeler le 06 41 27 83 95"]}
        """
      Alors la sortie contient 3 textes
      Et le texte 1 typé vaut "écrire à EMAIL"
      Et le texte 2 typé vaut ""
      Et le texte 2 pseudonymisé vaut ""
      Et le texte 3 typé vaut "appeler le PHONE"

    Scénario: Une liste vide donne une liste vide
      Quand l'outil local envoie sur l'entrée standard :
        """
        {"texts": []}
        """
      Alors la sortie contient 0 texte

    Scénario: La même adresse écrite deux fois dans un lot reçoit le même pseudonyme
      Quand l'outil local envoie sur l'entrée standard :
        """
        {"texts": ["ylwenna.kervadec@canary-mail.fr", "écrire à ylwenna.kervadec@canary-mail.fr"]}
        """
      Alors le texte 2 pseudonymisé se termine par le texte 1 pseudonymisé

  Règle: La version typée ne dépend d'aucune clé

    Scénario: Deux postes aux secrets différents donnent des pseudonymes différents mais la même version typée
      Étant donné un second poste avec son propre répertoire de données
      Quand l'outil local envoie sur l'entrée standard :
        """
        {"texts": ["Contact : ylwenna.kervadec@canary-mail.fr, tél 06 41 27 83 95."]}
        """
      Et l'outil local envoie la même entrée au second poste
      Alors le texte 1 pseudonymisé du second poste diffère de celui du premier
      Et le texte 1 typé du second poste est celui du premier

  Règle: Une entrée invalide ou un magasin inutilisable échoue sans rien écrire sur la sortie standard

    Plan du Scénario: L'entrée <entrée> est refusée avec un message
      Quand l'outil local envoie sur l'entrée standard l'entrée brute <entrée>
      Alors l'exécution échoue avec un message et sans sortie

      Exemples:
        | entrée                  |
        | pas du json             |
        | {}                      |
        | []                      |
        | {"texts": 1}            |
        | {"texts": ["a", 2]}     |
        | {"texts": null}         |

    Plan du Scénario: Une entrée refusée ne recopie pas sa valeur personnelle dans le message
      Quand l'outil local envoie sur l'entrée standard l'entrée brute <entrée>
      Alors l'exécution échoue avec un message et sans sortie
      Et le message ne contient pas "<valeur>"

      Exemples:
        | entrée                                         | valeur                          |
        | {"texts": "ylwenna.kervadec@canary-mail.fr"}   | ylwenna.kervadec@canary-mail.fr |
        | "ylwenna.kervadec@canary-mail.fr"              | ylwenna.kervadec@canary-mail.fr |
        | {"texts": ["ok", 33641278395]}                 | 33641278395                     |

    Scénario: Un magasin sans son secret refuse de servir et oriente vers la purge
      Étant donné un magasin dont le secret a disparu
      Quand l'outil local envoie sur l'entrée standard l'entrée brute {"texts": ["a"]}
      Alors l'exécution échoue avec un message et sans sortie
      Et le message conseille "scarif-database-mcp mapping purge"

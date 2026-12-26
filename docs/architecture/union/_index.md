# Unions, COG-CC, HECTOR et Union-Admin — index

> **Conception v2 — hors gel, non normatif.** Ces documents prolongent la [doc conceptuelle gelée v1](../GEL-DOC-CONCEPTUELLE-v1.md) sans la modifier. En cas de conflit, la doc gelée prime. Une notion ne devient normative que par un amendement `A-NNN` (ou un gel v2), écrit avant le code (C-82).

<!-- @id arch.union.index -->
<!-- @role design-index -->
<!-- @layer 5-8+zones -->
<!-- @human Point d'entrée de la conception des Unions (fédérations privées), des centres de commandement COG-CC, de l'IA HECTOR et de l'annuaire Union-Admin -->
<!-- @do navigate_union_design -->

## Contexte

- La v1 gelée décrit des COG **souverains** (un propriétaire, une racine) réunis dans une **Fédération** publique (candidat → invité → membre → blacklisté)
- Besoin nouveau : des **organisations** avec beaucoup d'utilisateurs qui changent de poste ou travaillent à distance, sur un réseau privé sécurisé, avec une administration centrale (équivalent Active Directory) **sans renoncer au socle de sécurité COG**
- Statut : conception en cours, implémentation à venir

## Portée / Scope

- **Dans le périmètre** : les trois échelles (Union, COG-CC, COG poste), l'IA HECTOR, l'annuaire Union-Admin et son client COG-Admin, la compatibilité avec les postes Windows
- **Hors périmètre** : changement de la Fédération publique v1, formats binaires définitifs (codes Sceau, natures), attribués seulement par amendement

## Documents

| Document | Contenu |
|---|---|
| [Vue globale des Unions](UNION-VUE-GLOBALE.md) | Trois échelles, place dans le modèle v1, confiance, réseau, propagation des politiques |
| [COG-CC](COG-CC.md) | Centre de commandement : ≥ 6 COG, quorum, rôles, base répliquée, intégrité collective |
| [COG-Gateway](COG-GATEWAY.md) | Pare-feu de l'Union : sortie sans compromission, navigation, Fédération, liaisons inter-Unions |
| [HECTOR](HECTOR.md) | Framework IA du COG-CC : superviseur, relève, traitants, confinement, procédures |
| [Union-Admin](UNION-ADMIN.md) | Annuaire et authentification « AD maison » en Rust, client COG-Admin, compatibilité Windows |
| [Union-Files](UNION-FILES.md) | Synchronisation des fichiers entre COG, droits par Union-Admin, défense contre la propagation |
| [COG-Auth](COG-AUTH.md) | Authentificateur (type Google Authenticator) : approbations signées, TOTP de compatibilité |
| [Registre des décisions](UNION-DECISIONS.md) | Décisions du propriétaire, propositions, questions ouvertes |
| [Synthèse consolidée](UNION-SYNTHESE.md) | Invariants candidats au gel v2, carte des services, chaîne de décision, formats à attribuer, chemin vers le gel |
| [Revue des failles](UNION-REVUE-FAILLES.md) | Failles et manquements (AL-F01..F15), recommandations, questions AL-Q42..Q51 |

## Lexique

- **Union** : fédération **privée** de COG d'une organisation, sur un réseau sécurisé, administrée par un ou plusieurs COG-CC ; un COG qui la rejoint **cède tout ou partie de son autonomie** à cette autorité centrale (AL-D54 ; anciennement « Alliance »)
- **COG-CC** (centre de commandement) : groupe d'au moins 6 COG qui forme le **quorum administratif** d'une Union et fait tourner les services `Union-*`
- **COG poste** : COG utilisé par un ou plusieurs utilisateurs de l'Union ; porte le client **COG-Admin**
- **HECTOR** : framework IA qui pilote à moitié un COG-CC ; remplace MAIA sur les COG du CC
- **Union-Admin** : service d'annuaire, d'authentification et de politiques de l'Union (côté COG-CC)
- **COG-Admin** : client d'Union-Admin sur chaque COG poste
- **COG-Gateway** : **pare-feu de l'Union** ; permet d'en sortir sans compromission (navigation sur Internet, Fédération publique) , porte le télétravail et relie plusieurs Unions en privé (VPN) ; polyvalente, au moins une par Union ; gouvernée par le CC, jamais membre du CC
- **Union liée** : autre Union reconnue à une cérémonie de liaison ; chacune est inscrite dans la base de l'autre, mise à jour automatique entre COG-CC
- **Compte d'union** : identité d'un utilisateur dans l'Union, indépendante du poste utilisé
- **Services `Union-*`** : services propres aux COG-CC (Union-Admin et suivants)
- **COG-Auth** : application d'authentification de l'utilisateur, à la manière de Google Authenticator ; approbations signées par la clé de l'appareil, codes TOTP pour la compatibilité
- **Union-MAIA** : service `Union-*` de MAIA au niveau de l'Union ; base de connaissances **métier** de l'organisation, en Fiches signées ; MAIA la lit sans y écrire ; aucune donnée personnelle ; distinct de la mémoire MAIA du poste (AL-D39)
- **Union-Files** : synchronisation des fichiers entre COG de l'Union, droits tirés d'Union-Admin ; le CC tient l'index, le contenu circule de COG à COG

## Conventions de ce dossier

- **Décidé (propriétaire)** : énoncé du propriétaire du projet, repris tel quel
- **Proposé** : proposition de conception, à valider ; chaque proposition renvoie au [registre](UNION-DECISIONS.md)
- **Question** `AL-Qnn` : point ouvert ; **décision** `AL-Dnn` : point tranché
- Les valeurs chiffrées marquées « proposé » sont des défauts de travail, pas des engagements

---

Date de mise a jour : 2026-10-25

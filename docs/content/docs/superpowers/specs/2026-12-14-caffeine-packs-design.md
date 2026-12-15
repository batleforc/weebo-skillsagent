---
title: "Packs Caffeine — plan et décisions"
---

Statut : proposition, à valider · 2026-12-14 · rien n'est construit ni commité

## À lire en premier

**Proposition.** Deux packs Caffeine maison, rangés dans `caffeine/` de ce dépôt
et installés par `wska` :

- `weebo-fleet` : le check hebdomadaire, les montées de version, la doc et le
  check mensuel ;
- `weebo-review` : la relecture d'une RFC par six personas.

Les scripts collectent, dédoublonnent et tronquent. L'IA ne reçoit qu'un brief
de 8 Ko au plus, et seulement s'il contient du nouveau. Rien ne part sur GitHub
sans ton `caffeine approve`.

**Ce que j'ai mesuré sur tes 14 dépôts.** Cinq scanners ont produit 10,9 Mo de
JSON et 963 constats en 4 min 44. Triés, groupés par règle et limités aux
sévérités hautes, il reste 178 constats en 50 groupes : **5,7 Ko pour toute la
flotte**.

**Décisions tranchées le 2026-12-15** :

1. [D1](#d1--caffeine-ou-weebo-update) : Caffeine est une **alternative à
   l'essai** à `weebo-update`. Il le remplacera s'il fait ses preuves.
2. [D2](#d2--qui-signe-les-commits) : un commit est signé **soit par toi, soit par
   une clé propre à Caffeine**, au choix. Cela demande une fonctionnalité nouvelle
   dans Caffeine (F1).
3. [D3](#d3--clé-api-ou-abonnement) : **clé API et abonnement**, avec une bascule
   simple de l'un à l'autre (F2).

Les autres décisions gardent leur défaut tant que tu ne dis rien.

**À faire même si tu refuses le reste.** `weebo-update` n'existe pas sur GitHub
pour ton compte (404). Son dépôt local porte 5 commits non poussés et 28 fichiers
modifiés ou non suivis. Un disque perdu, et tout est perdu.

## L'existant

### La flotte

| Sujet | Constat au 2026-12-14 |
| --- | --- |
| PR de bots ouvertes | 53 sur cinq dépôts : 10 rouges, 18 vertes et fusionnables, 25 sans résultat de CI |
| batlehub | ses 9 PR Dependabot sont toutes rouges |
| WeeboDevImage | ses 10 PR de bots sont toutes vertes |
| CI planifiée rouge | audits JS et Rust de ProxyAuthK8S (5 échecs sur 5), audit et perf de weebo-si-hardening |
| Opérateurs `weebo-*` | aucun bot de mise à jour configuré |
| `weebo-operator-kit` | dernière version v0.38.1 ; opérateurs en v0.38.0, weebo-si-hardening en v0.34.0, ProxyAuthK8S en v0.24.0 |
| Tâche `audit` | absente de weebo-os et weebo-si ; non trouvée dans WeeboDevImage |
| Issues ouvertes | environ 30, dont 5 avis RUSTSEC pour une seule dépendance de batlehub |
| Visibilité | les 14 dépôts sont publics, comme celui-ci |

Deux conséquences :

- **Le goulot est la fusion, pas la détection.** Ouvrir plus de PR aggraverait le
  problème. Le check hebdo commence donc par vider la file existante.
- **Le lourd tourne déjà en CI** (mutants, fuzz, soak, perf ; batlehub a même un
  `weekly-triage.yaml`). Le check mensuel déclenche ces workflows et lit leurs
  résultats, il ne les refait pas sur ton poste.

### Les outils

- **Caffeine** : le dépôt est en 1.6.0, ton binaire en 0.3.0. Panels, inbox,
  budgets et `network` supposent une version récente.
- **Configuration** : `CAFFEINE_ANTHROPIC_KEY` n'est pas définie alors que les
  rôles `cheap` et `mid` l'exigent. Le *linger* systemd est désactivé : les timers
  s'arrêtent quand tu fermes ta session.
- **Tes 3 runs `techdoc`** ont échoué pour 4,71 $. Deux ont tout rédigé avant de
  tomber sur la revue finale, sans étape de correction. D'où deux règles plus
  bas : vérifier tôt, et toujours prévoir `fix`.
- **`weebo-update`** couvre presque le même besoin (missions `health`,
  `update-fix`, `update-major`), mais vise un cluster et attend dix prérequis
  humains. Rien n'est déployé.

## Approches

| | A. Packs Caffeine sur ton poste | B. Déployer `weebo-update` | C. Tout en GitHub Actions |
| --- | --- | --- | --- |
| Avant le premier résultat | installer la 1.6.0, poser une clé | cluster, OpenBao, GitHub App, clé… | une clé par dépôt ou organisation |
| Validation humaine | inbox intégrée | dashboard à déployer | PR et issues publiques |
| Constats de sécurité | restent chez toi | restent chez toi | journaux publics |
| Coût d'entretien | des scripts et du YAML | proxy Rust, chart, dashboard | 14 copies de workflows |
| Limite | ton poste doit être allumé | lourd pour une personne | pas de mémoire entre runs |

**Retenu : A**, en reprenant de B son script `missions/health/check.sh` et en
laissant à C les jobs lourds. B n'est pas abandonné (voir D1). Si ton poste devient
une limite, les mêmes packs pourront tourner sur un serveur.

## Décisions

D1 à D3 sont tranchées. Pour les autres, réponds « ok » ou donne les numéros à
changer.

### D1 — Caffeine ou `weebo-update`

**Tranché : Caffeine est une alternative à l'essai.** Il remplacera
`weebo-update` s'il fait ses preuves.

- `weebo-update` reste tel quel : sa RFC 0001 garde son statut, le profil `fleet`
  et le skill `weebo-mission` restent dans `wska`.
- Caffeine **réutilise sans modifier** `check.sh` et `fleet.yaml`, par un chemin
  vers le clone de `weebo-update`. Une seule source, pas de copie qui diverge.
- Les deux ne travaillent jamais sur le même dépôt en même temps. Aujourd'hui rien
  n'est déployé côté `weebo-update`, donc pas de conflit.

**Les preuves attendues**, mesurées par `caffeine stats` après huit semaines de
check hebdo sur les 14 dépôts :

| Critère | Seuil |
| --- | --- |
| Propositions de l'inbox acceptées | au moins la moitié |
| Coût mensuel | sous le budget de D5, sans dépassement coupé |
| Incident (action hors périmètre, constat de sécurité rendu public) | aucun |
| File des PR de bots | moins de 10 ouvertes, contre 53 aujourd'hui |
| Ton temps de maintenance | estimé par toi : en baisse |

Si tout est atteint, on rédige une RFC dans `weebo-update` qui remplace la 0001.
Sinon, on garde ce qui a marché, ou on revient à `weebo-update`.

### D2 — Qui signe les commits

**Tranché : soit toi, soit une clé propre à Caffeine**, au choix pour chaque
dépôt.

Aujourd'hui, `caffeine pr` commite avec ton identité Git et ta configuration de
signature. Son message est `chore(<pipeline>): caffeine run <date>`, sans
sign-off. Lancé par un timer, il échoue : ta clé GPG demande une passphrase que
personne ne saisit.

**Vérifié sur trois dépôts :** la branche principale exige des commits signés,
mais une fusion faite sur GitHub est signée par GitHub. Les commits de la branche
de PR n'ont donc pas besoin d'être signés, **à condition de fusionner en
*squash***. Une fusion classique ferait entrer ces commits dans la branche
principale.

Les deux modes, réglés par dépôt dans `workspace.yaml` :

- **`user`**, pour les dépôts où tu veux tout signer. Le pipeline ne commite pas.
  Il dépose un patch et un message dans l'inbox. `caffeine approve`, lancé dans ton
  terminal, fait `git commit -S -s` avec ta clé, pousse et ouvre la PR.
- **`caffeine`**, pour les dépôts où l'autonomie prime. Le pipeline commite avec
  une identité et une clé de signature SSH propres à Caffeine, sans passphrase,
  dans un fichier lisible par toi seul. Ta validation reste la fusion en *squash*,
  signée par GitHub.

Pour que le commit apparaisse « verified » en mode `caffeine`, sa clé publique
doit être enregistrée comme clé de signature sur un compte GitHub dont l'email est
celui de l'auteur du commit. Je recommande **un compte machine dédié**
(par exemple `weebo-caffeine`) plutôt que ton compte, pour que l'historique
distingue ce qui vient de toi. Ces deux modes demandent F1, plus bas.

### D3 — Clé API ou abonnement

**Tranché : les deux, avec une bascule simple.**

- Les pipelines nomment un rôle (`cheap`, `mid`, `smart`), jamais un mode de
  paiement. Basculer ne touche donc aucun pack.
- **Sans rien coder, dès aujourd'hui :** changer `auth:` dans les trois rôles de
  `~/.caffeine/config.yaml`. Un fichier à modifier, mais trois lignes à garder
  cohérentes.
- **Avec F2 :** une seule variable, `CAFFEINE_AUTH=subscription` ou `api_key`,
  prend le pas sur la config. L'`EnvironmentFile` des timers choisit la clé, ton
  terminal garde l'abonnement, et `CAFFEINE_AUTH=… caffeine run …` bascule un seul
  run.

**Recommandé par défaut :** la clé pour les timers, avec un plafond posé dans la
console en plus du `budget:` de Caffeine. L'abonnement reste pour ce que tu lances
toi-même. Ainsi un run de nuit ne mange pas ton quota de la journée.

### Les autres décisions

| N° | Question | Recommandation | Pourquoi |
| --- | --- | --- | --- |
| D4 | Où tournent les pipelines ? | ton poste, timers systemd, *linger* activé | un run manqué est rattrapé au réveil |
| D5 | Quel budget ? | 5 $ par jour, 40 $ par mois | au plafond, un hebdo complet coûte 7 $ ; à étaler sur deux jours |
| D6 | Quel bot de mise à jour ? | garder l'existant ; Renovate seulement sur les opérateurs | changer de bot ne vide pas la file |
| D7 | Semgrep ou Opengrep ? | Opengrep en local, Semgrep reste dans les CI qui l'ont | libre, déjà dans ton mise, 3 min 27 pour les 14 dépôts |
| D8 | Outils à ajouter ? | `osv-scanner` et `lychee`, plus tard | Opengrep, Trivy, zizmor, actionlint et gitleaks suffisent au départ |
| D9 | Où vont les constats de sécurité ? | inbox et rapport local, jamais d'issue publique automatique | tous les dépôts sont publics |
| D10 | Fusionner sans toi ? | non ; un `approve` groupé par dépôt | à revoir après un mois de mesures |
| D11 | Sandbox ? | aucune pour lire ; podman dès que du code du dépôt est modifié par l'IA | l'étape de triage n'a ni shell ni réseau à sa main |
| D12 | Où distribuer les packs ? | `wska` maintenant, BatleHub quand la RFC 0055 sera livrée | le registre n'existe pas encore |
| D13 | Où produire les graphes ? | une commande `caffeine graph`, dans Caffeine | lui seul sait résoudre `uses`, `call`, panels et personas |

## Architecture

```mermaid
flowchart LR
  subgraph S["Scripts, 0 $"]
    A[Scanners] --> C[Condenser]
    B[GitHub : PR, CI, issues] --> C
    H[check.sh : santé] --> C
    M[(Déjà vus)] --> C
  end
  C -->|rien de neuf| R[Rapport]
  C -->|brief de 8 Ko max| I[IA : trier, proposer]
  I --> V[Vérification par script]
  V --> X[Inbox]
  X -->|approve| P[Apply par script]
  P --> G[PR, label, fusion]
```

### Le brief, pièce centrale

Chaque outil est converti dans un seul format :
`outil, sévérité, règle, fichier, ligne, titre, empreinte`. Un script unique,
`condense.py`, applique ensuite ces règles :

1. **Dédoublonner** : les constats d'une même règle forment une ligne, avec le
   compte et les premiers emplacements.
2. **Soustraire le connu** : l'empreinte (outil, règle, fichier et extrait, sans
   numéro de ligne) est comparée à la mémoire du run précédent.
3. **Trier puis couper** à 8 Ko : sévérité d'abord, nombre ensuite.
4. **Dire ce qui a été coupé** : « 214 constats moyens omis, voir REPORT.md ».
   L'IA et toi savez que la liste est partielle.
5. **Ne jamais confondre panne et propreté** : un scanner en échec donne
   `unknown`, jamais « 0 constat ».

La règle 5 vient des mesures. Trivy a échoué sur batlehub (Maven a répondu 429 ;
`--offline-scan` règle le cas). actionlint a échoué sur quatre dépôts, faute de
version active pour `shellcheck`. Et gitleaks sans la configuration du dépôt
signale 30 secrets dans batlehub et ProxyAuthK8S, contre **zéro avec elle**.

### Règles communes aux pipelines

- Le texte venu d'une issue ou d'une PR est une donnée, jamais une consigne.
  L'étape qui le lit n'a que `Read` et `Write`.
- L'IA propose des actions ; un script vérifie que chaque numéro d'issue ou de PR
  existe dans la collecte avant l'inbox.
- Le code d'une PR externe n'est jamais exécuté sur ton poste.
- Toute revue a un `fix`, et toute étape d'IA un plafond de tours et de dollars.
- Modèle par défaut `cheap`, puis `mid` en secours. `smart` seulement pour la
  synthèse d'une RFC et l'audit mensuel.

## Les flux demandés

### Hebdomadaire — `weebo-weekly`

| Étape | Qui | Détail |
| --- | --- | --- |
| Collecter | script | scanners, PR de bots, dernier état de la CI, issues, santé |
| Condenser | script | écrit `BRIEF.md`, `REPORT.md` et le nombre de nouveautés |
| Trier | IA, si nouveauté | classe, regroupe, propose des actions |
| Vérifier | script | actions autorisées, cibles existantes |
| Mémoriser | script | empreintes vues ; rien n'est retenu si le run échoue |
| Appliquer | script, après `approve` | label, commentaire, fermeture, fusion d'une PR de bot verte |

**Issues, 90 % script.** Le script regroupe les avis RUSTSEC d'une même
dépendance, repère les doublons de titre, les issues dont la PR liée est fusionnée
et celles sans label. L'IA ne voit que les issues nouvelles et ambiguës.

**Qualité du code.** Les lints et la dette (`shortcut:`, TODO, suppressions)
passent par script chaque semaine. La note A–E de `weebo-code-grading` est
mensuelle, sur le diff du mois.

### Montées de version — `weebo-bump`

Pour les dépôts sans bot, ou pour un CVE que le bot ne corrige pas :

1. s'arrêter s'il n'y a rien à monter ou si une PR équivalente existe ;
2. monter dans les bornes par script (`task deps*`, `mise.lock`) ;
3. appeler l'IA **seulement si** le build ou les tests cassent ;
4. refuser le résultat s'il ajoute un avis de sécurité ;
5. commiter selon le mode du dépôt (D2) : patch dans l'inbox en mode `user`, PR
   ouverte en mode `caffeine`.

### Documentation — pack `techdoc` existant

On réutilise l'exemple livré avec Caffeine, qui a maintenant deux tours de
correction. On ajoute un premier contrôle gratuit : s'arrêter si aucun fichier
documenté n'a changé depuis le dernier run. Aucun des 14 dépôts n'a encore de
`docs/techdoc` : la première génération se lance à la main, dépôt par dépôt. Les
échecs passés donnent l'ordre de grandeur, 2 à 2,5 $ chacune.

### Mensuel — `weebo-monthly`

1. Lancer les workflows lourds par `gh workflow run`. Le check hebdo suivant lit
   les résultats : pas d'attente de plusieurs heures sur ton poste.
2. Scanner l'historique Git complet (secrets) et les images publiées (CVE).
3. Noter la qualité du diff du mois.
4. Faire l'audit de sécurité par l'IA sur un dossier préparé : surface d'attaque,
   constats, changements. Deux ou trois dépôts par mois, à tour de rôle.

Caffeine n'a **pas de planification mensuelle**. Le pipeline est planifié chaque
semaine et s'arrête tout de suite si le mois en cours est déjà dans sa mémoire.
C'est plus sûr qu'un test « jour ≤ 7 » : un poste éteint la première semaine ne
fait pas sauter le mois.

### RFC — `weebo-rfc-review`

Le skill `weebo-rfc` définit déjà six regards (`last-review`). On les reprend tels
quels en personas.

| Persona | Sections fournies | Modèle |
| --- | --- | --- |
| Sécurité (poids 2) | §5, §7, §8, §9 | `smart` |
| Résilience | §6, §10 | `mid` |
| UX | §1, §2.P, §4, §11, §13 | `mid` |
| Qualité du code | §5, §6, §14, §16 | `mid` |
| Stabilité | §4.1, §10, §13, §14 | `cheap` |
| Honnêteté | la RFC entière | `mid` |

1. **Contrôles gratuits** : sections absentes, commentaires de gabarit, questions
   ouvertes. Un échec arrête tout avant le premier centime.
2. **Découpage** : chaque persona reçoit ses sections, pas la RFC entière. Sur
   batlehub, une RFC pèse 63 Ko en médiane et jusqu'à 251 Ko. Pour la RFC 0055
   (80 Ko), le regard sécurité tombe à environ 8 Ko.
3. **Symboles vérifiés par script** : la liste des fonctions et fichiers cités,
   avec « trouvé » ou « introuvable ».
4. **Panel en parallèle, puis synthèse** : doublons fusionnés, bloquants revérifiés
   dans le code, résultat dans un rapport. La RFC n'est jamais modifiée.

## Flux supplémentaires proposés

Classés par valeur rapportée à l'effort :

| Rang | Flux | Apport | IA |
| --- | --- | --- | --- |
| 1 | **File des PR de bots** | vide les 53 PR : fusion groupée des vertes, cause commune des rouges | rouges seulement |
| 2 | **CI planifiée rouge** | une ligne par panne avec son ancienneté, au lieu de nightlies ignorées | nouvelle panne |
| 3 | **Propagation du kit** | une version de `weebo-operator-kit` sort, les consommateurs en retard sont montés | si ça casse |
| 4 | **PR externes** | prépare ta revue des contributions, sans exécuter leur code | oui |
| 5 | **Conformité maison** | `task audit`, `desc`, hooks, `mise.lock` : écarts par dépôt | non |
| 6 | **Dérive RFC et code** | RFC « Implemented » dont les symboles ont disparu, « In review » oubliées | non |
| 7 | **Prêt à livrer** | commits depuis le dernier tag, changelog, CVE, CI | résumé |
| 8 | **Skills vendorés** | `task` de synchro, diff relu avant fusion | diff suspect |
| 9 | **Digest du lundi** | `caffeine digest` : fait, échoué, en attente de toi | non |

Les rangs 1, 2 et 5 sont déjà inclus dans `weebo-weekly`. Le 9 est une commande
existante à planifier. Les autres attendent la phase 7.

## Intégration dans `wska`

Un dossier `caffeine/<pack>/` contenant un `pack.yaml` devient un installeur
généré, exactement comme `plugins/` aujourd'hui :

```text
caffeine/
  weebo-fleet/    pack.yaml  pipelines/  prompts/  checks/
  weebo-review/   pack.yaml  pipelines/  prompts/  checks/  personas/
```

```bash
# commande générée, portée utilisateur
caffeine pack update weebo-fleet --yes || caffeine pack add "$WSKA_REPO/caffeine/weebo-fleet" --yes
# ce que tu tapes
wska install --profile caffeine --scope user --run-installers
```

J'ai vérifié la séquence avec la 1.6.0 : `add` échoue si le pack est déjà là,
`update` échoue s'il est absent et recopie le dossier s'il a changé.

| Fichier | Changement |
| --- | --- |
| `crates/wska/src/item.rs` | `scan` lit `caffeine/`, crée un `Item::Installer` de portée `User` |
| `crates/wska/src/catalog.rs` | libellé « pack caffeine », description lue dans `pack.yaml` |
| `profiles.toml` | profil `caffeine` : les deux packs et le skill `weebo-caffeine` |
| `vendor.toml` | `[requires]` : `caffeine` pour chaque pack |
| `docs/content/docs/` | `wska.md`, `guide.md`, `profiles.md`, nouvelle page `caffeine.md` |

Points d'attention :

- **Les noms d'items sont uniques.** Un pack `weebo-rfc` entrerait en conflit avec
  le skill du même nom, d'où `weebo-review`.
- **`wska` n'a pas de lecteur YAML.** Il n'en faut pas : le nom est celui du
  dossier, et la description une ligne simple de `pack.yaml`, contrôlée par un test.
- **Un pack venu d'un dossier est « unpinned »** pour Caffeine. Acceptable : c'est
  la version de ce dépôt qui fait foi.

**Skill `weebo-caffeine`** : comment écrire, tester et déboguer un pipeline maison
(brief, budget, inbox, signature). Il vit à côté de `weebo-mission` pendant
l'essai de D1.

## Fonctionnalités à préparer dans Caffeine

Tu as les droits sur `getcaffeine/caffeine`. Chaque fonctionnalité est petite,
utile hors de la flotte Weebo, et passe par son propre cycle de conception dans ce
dépôt.

### F1 — Identité de commit (pour D2)

Suivi : [getcaffeine/caffeine#19](https://github.com/getcaffeine/caffeine/issues/19)

Un bloc `commit:` dans `config.yaml`, qu'une cible de `workspace.yaml` peut
remplacer :

```yaml
commit:
  mode: caffeine            # user | caffeine | as_is (comportement actuel, par défaut)
  author: "weebo-caffeine <bot@example.org>"
  signing_key: ~/.caffeine/keys/commit_ed25519   # mode caffeine : clé SSH, sans passphrase
  signoff: true
  message_file: .agent/COMMIT_MSG                # sinon le message actuel
```

- **`as_is`** garde le comportement actuel : rien ne casse pour qui ne règle rien.
- **`caffeine`** : `caffeine pr` passe auteur et signature à `git commit` par
  variables et `-c` (`gpg.format=ssh`, `user.signingkey`), sans toucher à ta
  configuration Git.
- **`user`** : `caffeine pr` ne commite pas. Il crée une entrée d'inbox avec le
  patch. `caffeine approve` commite dans ton terminal, donc avec ta clé, puis pousse
  et ouvre la PR. Refusé par le daemon, qui n'a pas de terminal pour ta passphrase.
- Le message vient de `.agent/COMMIT_MSG` s'il existe, pour respecter les
  Conventional Commits et `cog verify`.
- `caffeine doctor` vérifie que la clé existe, n'est lisible que par toi, et que
  `ssh-keygen -Y sign` fonctionne avec.
- Tests : un commit dans chaque mode sur un dépôt temporaire, avec signature
  vérifiée par `git verify-commit`.

### F2 — Bascule clé API ou abonnement (pour D3)

Suivi : [getcaffeine/caffeine#20](https://github.com/getcaffeine/caffeine/issues/20)

- `CAFFEINE_AUTH=subscription|api_key` remplace `auth:` pour tous les rôles
  `claude` qui ne le fixent pas eux-mêmes.
- `caffeine doctor` et l'en-tête de chaque run affichent le mode utilisé, et
  `summary.json` l'enregistre, pour que `caffeine stats` sépare les coûts.
- Une valeur inconnue est une erreur, jamais un retour silencieux au défaut.
- **Écarté pour l'instant :** basculer tout seul sur la clé quand l'abonnement
  atteint sa limite. C'est pratique, mais cela dépenserait sans que tu l'aies
  choisi. À revoir après l'essai, et seulement sous un plafond.

### F3 — `caffeine graph` (pour D13)

Suivi : [getcaffeine/caffeine#21](https://github.com/getcaffeine/caffeine/issues/21)

Décrit dans [Les graphes](#les-graphes).

## Les graphes

Deux besoins différents :

1. **Structure** : qui appelle quoi. Pipeline → étapes → skills, personas, outils,
   dépôts visés. Caffeine ne sait sortir aujourd'hui que l'organigramme des
   personas. Je propose `caffeine graph [pipeline] --format mermaid|json`, dont la
   sortie alimente la page `caffeine.md` par une tâche `task caffeine:graph`.
2. **Exécution** : coûts, durées, échecs. `caffeine ui`, `stats` et le manager le
   font déjà. Rien à écrire.

Une troisième vue viendra du format JSON : la carte de la flotte, dépôts × flux ×
dernier état. À faire seulement si le digest ne suffit pas.

## Plan d'implémentation

Les efforts sont des estimations, en sessions de travail avec un agent. Chaque
phase est utile seule et peut être la dernière.

### Phase 0 — Préparer (toi, environ 1 h)

- [ ] Créer un dépôt **privé** `weebo-update` et y pousser le travail local.
- [ ] Installer Caffeine 1.6.0 : `cargo install --path ../caffeine --locked`.
- [ ] Créer la clé API plafonnée, la mettre dans un fichier lisible par toi seul,
      référencé par `EnvironmentFile=`. Ton abonnement reste configuré à côté.
- [ ] Mode `caffeine` de D2 : créer le compte machine, sa clé de signature SSH, et
      l'inviter sur les dépôts concernés. Peut attendre la phase 5.
- [ ] `loginctl enable-linger`, puis `budget:` et `hooks.on_failure` dans
      `~/.caffeine/config.yaml`.
- [ ] Donner une version globale à `opengrep`, `trivy`, `zizmor`, `actionlint` et
      `shellcheck` avec `mise use -g`.

**Fini quand** `caffeine doctor` ne montre plus d'erreur.

### Phase C — Dans Caffeine, en parallèle (2 à 3 sessions)

Indépendante des phases 1 à 4, à mener dans le dépôt Caffeine :

- [ ] F2, la plus petite : la bascule s'utilise dès la phase 3.
- [ ] F1, avant la phase 5.
- [ ] F3, avant la phase 7.

**Fini quand** chaque fonctionnalité est publiée dans une version de Caffeine,
avec sa documentation.

### Phase 1 — `wska` installe un pack (1 session)

- [ ] Tests d'abord : pack trouvé, dossier sans `pack.yaml` ignoré, nom en double
      refusé, portée projet ignorée.
- [ ] `item.rs`, `catalog.rs`, profil, `[requires]`, docs, `task recu`.

**Fini quand** la commande du profil installe un pack minimal, et qu'une
modification du dossier est reprise par `wska update`.

### Phase 2 — Panel RFC (1 à 2 sessions)

En premier parmi les flux : il est isolé, se lance à la main et ne modifie rien.

- [ ] `rfc_pick.py`, `rfc_gates.py`, `rfc_slice.py`, chacun avec son test.
- [ ] Six personas et deux prompts, tirés de `last-review`.
- [ ] Essai sur la RFC 0055 de batlehub, « In review ».

**Fini quand** le rapport trouve au moins un point que tu juges utile, et que son
coût est noté ici.

### Phase 3 — Hebdo en lecture seule (2 sessions)

- [ ] `scan.sh`, `forge.sh`, `condense.py` ; `health.sh` appelle le `check.sh` du
      clone de `weebo-update`, sans le copier (D1).
- [ ] Tests de `condense.py` sur des sorties enregistrées : scanner en panne,
      doublons, coupe à 8 Ko, constat déjà vu, ligne déplacée.
- [ ] Pilote sur ProxyAuthK8S, sans `apply`. C'est déjà une cible Caffeine, et il
      a des PR, des issues et une CI rouge.

**Fini quand** un second run sans changement ne coûte rien.

### Phase 4 — Actions et flotte entière (1 à 2 sessions)

- [ ] `apply.sh` : label, commentaire, fermeture, fusion d'une PR de bot verte.
- [ ] Les 14 dépôts dans `workspace.yaml`, sur deux jours.
- [ ] Digest du lundi.

**Fini quand** les 18 PR vertes sont traitées depuis l'inbox.

### Phase 5 — Montées de version et docs (2 sessions)

- [ ] Prérequis : F1 livrée dans Caffeine (voir la phase C).
- [ ] `weebo-bump` sur `weebo-forgejo` en mode `user`, puis en mode `caffeine` sur
      un second opérateur.
- [ ] `techdoc` à jour sur ProxyAuthK8S, puis planifié.
- [ ] Ajouter `task audit` aux dépôts qui ne l'ont pas.

**Fini quand** une PR signée par toi et préparée par un pipeline est fusionnée.

### Phase 6 — Mensuel (1 session)

- [ ] Garde du mois, lancement des workflows lourds, scan d'historique et d'images.
- [ ] Audit de sécurité sur dossier préparé, d'abord sur un seul dépôt.

### Phase 7 — Graphes et flux suivants (2 sessions ou plus)

- [ ] `task caffeine:graph` ici, à partir de F3.
- [ ] Propagation du kit, PR externes, dérive des RFC.
- [ ] Publication sur BatleHub quand la RFC 0055 est livrée.

**Arrêt volontaire.** Après un mois, regarde `caffeine stats`. Un flux dont tu
rejettes plus de la moitié des propositions est corrigé ou supprimé. Après huit
semaines, le bilan de D1 dit si Caffeine remplace `weebo-update`.

## Coûts attendus

`max_budget_usd` est un plafond **par étape d'IA**, pas par pipeline.

| Flux | Plafond | Pire cas |
| --- | --- | --- |
| Hebdo | 0,50 $ × 1 étape | 7 $ pour 14 dépôts, si tous ont du nouveau |
| RFC | 0,60 $ × 7 (six personas et la synthèse) | 4,20 $ par RFC |
| Montée de version | 2 $, si les tests cassent | 2 $ par dépôt |
| Mensuel | 2 $ × 2 étapes | 12 $ pour 3 dépôts |

Ce sont des plafonds choisis, pas des mesures. Un hebdo au plafond chaque semaine
et un mensuel complet atteindraient les 40 $ de D5 ; le budget coupe alors la
suite. Les coûts réels seront connus en phases 2 et 3.

## Risques

| Risque | Parade |
| --- | --- |
| Une issue ou une PR piégée donne des ordres à l'IA | ni shell ni réseau pour l'étape qui lit ; cibles vérifiées ; ton `approve` |
| Une faille finit dans une issue publique | D9 ; `apply.sh` refuse les constats de sécurité |
| Le brief tronqué cache un vrai problème | le total coupé est affiché, `REPORT.md` garde tout |
| L'inbox devient une seconde file ignorée | 15 actions par run au plus, digest, arrêt volontaire |
| Le jeton `gh` a des droits larges (`repo`, `workflow`) | utilisé par les scripts, jamais donné à l'étape d'IA |
| `task audit` exécute du code du dépôt | branche par défaut de tes dépôts seulement |
| La clé de signature de Caffeine fuit | compte machine aux droits limités aux dépôts choisis ; révocation sur GitHub sans toucher à ta clé |
| Une fusion classique fait entrer des commits non signés | *squash* imposé par `apply.sh` ; à terme, seul mode autorisé dans les réglages des dépôts |

## Annexe — ébauches validées

J'ai écrit quatre pipelines et six personas dans un dossier temporaire.
`caffeine doctor` 1.6.0 les accepte ; **aucun n'a été exécuté**, leurs scripts
n'existent pas. Le pipeline central :

```yaml
description: "Weekly check of one repo: scripts first, the agent only sorts what is new"
max_budget_usd: 0.5
memory: true
actions: { allowed: [label, comment, close_issue, merge_bot_pr], max: 15 }
steps:
  - parallel:
      name: 01-collect
      steps:
        - { name: 01-scan, run: "{{pack}}/checks/scan.sh .agent/raw", timeout: 1200 }
        - { name: 01-forge, run: "{{pack}}/checks/forge.sh {{github_repo}} .agent/raw" }
        - { name: 01-health, run: "{{pack}}/checks/health.sh .agent/raw" }
  - name: 02-condense
    run: python3 -I {{pack}}/checks/condense.py .agent/raw --seen .agent/memory/seen.txt --max-kb 8
    verify: test -s .agent/BRIEF.md
  - name: 03-triage
    if: vars.new > 0
    prompt: prompts/triage.md
    model: cheap
    fallback: mid
    max_turns: 12
    allowed_tools: [Read, Write]
    verify: caffeine check actions && python3 -I {{pack}}/checks/actions_known.py
  - name: 04-remember
    run: python3 -I {{pack}}/checks/condense.py --remember .agent/memory/seen.txt
apply:
  - name: apply
    run: "{{pack}}/checks/apply.sh {{github_repo}}"
```

**Limites des mesures.** Le brief de 5,7 Ko ne compte que les sévérités hautes et
critiques ; mon prototype perdait le chemin des constats zizmor, donc le vrai sera
un peu plus gros. Opengrep a signalé 286 erreurs de syntaxe sur weebo-si :
sa couverture y est partielle. Aucun constat n'a été vérifié un par un.

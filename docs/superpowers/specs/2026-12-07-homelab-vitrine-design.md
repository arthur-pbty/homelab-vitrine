# homelab.arthurp.fr — conception

## Intention

Un site qui montre le homelab d'Arthur Puechberty : le matériel, l'infrastructure, les services et les projets qu'il y
héberge, **en train de tourner**. Il doit marcher pour trois publics :

- **Les gens de l'informatique** : se dire « waw » devant l'ampleur et la qualité de ce qui a été monté seul
  (hyperviseur, pare-feu, DNS récursif, reverse proxy, GPU en passthrough, sites codés en Rust, documentation complète).
- **Les recruteurs** : voir des compétences réelles et vérifiables (système, réseau, sécurité, développement,
  documentation), avec des liens vers le code et les sites en ligne.
- **Les proches qui n'y connaissent rien** : comprendre en dix secondes que c'est un gros truc
  (gros chiffres, phrases simples, chaque terme expliqué une fois).

## Objectifs

1. Une page d'accueil longue, au style du portfolio, avec les sections :
   - **Accroche** : une phrase **calculée** (« Un serveur chez moi qui fait tourner N services… ») et l'état en direct
     (« ● X allumés sur Y installés · serveur allumé depuis N jours »).
   - **Chiffres clés** : services installés, sites codés, cœurs, Go de RAM, To de stockage, GPU, disponibilité.
   - **C'est quoi un homelab ?** : trois phrases pour les non-initiés.
   - **Le schéma** : Internet → box → pare-feu OPNsense → DNS/reverse proxy → services (SVG généré côté serveur).
   - **Le matériel** : une carte par machine (rôle, caractéristiques principales).
   - **Les services** : une carte par service (nom, à quoi il sert, catégorie, état en direct).
   - **Mes sites codés** : hub, portfolio, links, contact, clock, gestion-sites-static, regates, avec leur lien et leur dépôt.
   - **Les coulisses** : choix techniques et ce qu'ils apportent (sécurité, DNS, sauvegardes, réinstallation documentée).
2. Des données **en direct**, rafraîchies chaque minute :
   - **Proxmox** (source principale, lecture seule) : état de chaque VM/LXC (allumé ou éteint, depuis quand),
     charge CPU et RAM de pve0, durée depuis le dernier démarrage du serveur.
   - **Uptime Kuma** (bonus, quand il tourne) : disponibilité des services surveillés.
3. Le site fonctionne sans Proxmox ni Uptime Kuma : il affiche alors tout le contenu écrit, sans les chiffres en direct,
   avec une mention discrète « état en direct indisponible ».

## Non-objectifs

- Pas d'interface d'administration : le contenu vit dans le dépôt (fichiers TOML).
- Pas de génération depuis les notes Obsidian (trop d'informations sensibles, format non prévu pour ça).
- Pas de graphiques d'historique (CPU sur 30 jours…) en v1 : seulement l'instant présent.
- Pas de commande sur le homelab : le site lit, il n'agit jamais.

## Anti-objectifs (échec même si « ça marche »)

- **Publier de quoi attaquer le homelab** : aucune adresse IP (publique ou interne), aucun numéro de série,
  aucune version exacte de logiciel, aucune liste des services ouverts sur Internet, aucun nom d'hôte interne,
  aucun port. Le jeton Proxmox n'apparaît jamais dans le dépôt, les pages ni les journaux.
- **Afficher quelque chose qui n'est pas fait ou pas vrai** : pas de projet futur présenté comme fait,
  pas de « tous les services sont en ligne » quand certains sont éteints. Les services éteints (mode 16 Go
  en attendant la seconde barrette de RAM) sont présentés comme tels, avec la raison.
- Un site cassé ou vide quand Proxmox ou Uptime Kuma ne répond pas.
- Interroger Proxmox à chaque visite (le site doit tenir une affluence sans charger le serveur).

## Contraintes

- Rust, même famille que regates : binaire unique axum + maud, fichiers statiques embarqués et versionnés
  (`?v=<empreinte>`), image distroless, `read_only`, `cap_drop: ALL`.
- Style du portfolio : papier `#f9f6ee`, encre `#1e252b`, bleu `#2447d8`, corail `#f28f70`, menthe `#dcebe2`,
  jaune `#e7ec7b`, brume `#dfe7f7` ; DM Sans, DM Mono, Space Grotesk (reprises de regates) ; mode clair et sombre.
- Français partout, vocabulaire technique expliqué au moins une fois (infobulle ou phrase).
- L'image se construit sur le PC puis `docker save | docker load` dans le LXC docker (2 cœurs, 2 Go).
- Adresse `homelab.arthurp.fr`, port publié `8087`, dépôt public `arthur-pbty/homelab-vitrine`.

## Approches envisagées

| | Approche | Verdict |
|---|---|---|
| A | Contenu écrit à la main seulement | Simple, mais vitrine figée qui vieillit |
| **B** | Contenu écrit à la main + état en direct (Proxmox en lecture seule, Uptime Kuma en bonus) | **Retenue** par Arthur : le visiteur voit le système tourner |
| C | Généré depuis les notes Obsidian | Écartée : notes absentes du serveur, format inadapté, risque de fuite |

## Sources en direct

- **Proxmox VE** (API `api2/json` de pve0, jointe depuis le LXC docker par le réseau local ; adresse donnée en configuration, hors dépôt) :
  - jeton d'API d'un utilisateur dédié avec le rôle **PVEAuditor** (lecture seule), créé par Arthur ;
  - `nodes/pve0/status` (CPU, RAM, durée de fonctionnement), `nodes/pve0/qemu` et `nodes/pve0/lxc`
    (VMID, statut, durée de fonctionnement de chaque invité) ;
  - certificat auto-signé : on vérifie son **empreinte SHA-256** (donnée en configuration), on n'accepte pas
    n'importe quel certificat ;
  - le jeton et l'empreinte sont des variables d'environnement dans un `.env` du LXC docker, hors dépôt,
    saisies par Arthur.
- **Uptime Kuma** : page de statut publique existante `homelab` (`/api/status-page/homelab` et
  `/api/status-page/heartbeat/homelab`), sans authentification. Arrêté en mode 16 Go : absent → section masquée.
- Une tâche de fond interroge les deux sources **toutes les 60 secondes**, garde le dernier état en mémoire ;
  les pages sont servies depuis la mémoire. Un petit script rafraîchit les chiffres en direct dans la page
  via `/etat.json` (qui ne contient que des données publiables : VMID → allumé/éteint/durée, agrégats CPU/RAM).

## Contenu écrit (dans le dépôt)

- `content/machines.toml` : chaque machine (nom affiché, rôle, caractéristiques publiables : modèle, CPU, RAM,
  stockage, GPU ; pas de série).
- `content/services.toml` : chaque service (VMID pour le relier à Proxmox, nom, à quoi il sert en une phrase,
  catégorie : réseau, données, médias, outils, domotique, développement).
- `content/sites.toml` : les sites codés (nom, URL publique, dépôt GitHub, technologie, une phrase).
- `content/coulisses.toml` : les choix techniques réellement en place (pare-feu OPNsense, DNS récursif Unbound +
  Pi-hole, reverse proxy Caddy avec certificat joker, VPN WireGuard, passthrough GPU, transcodage QuickSync,
  documentation de réinstallation complète…), chacun avec ce qu'il apporte en clair.
- Un VMID présent dans Proxmox mais absent de `services.toml` est compté dans les totaux, jamais affiché par son nom.

## Ce qui reste au choix du développeur

Découpage des modules, format exact de `/etat.json`, mise en page détaillée, forme du schéma SVG,
fréquence d'appel du script côté page (≤ 1 par minute).

## Suite prévue (hors de ce document)

Relier tous les sites d'Arthur entre eux, homelab compris.

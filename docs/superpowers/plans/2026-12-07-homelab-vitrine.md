# homelab.arthurp.fr — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Un site Rust qui présente le homelab d'Arthur (matériel, infrastructure, services, sites codés) avec l'état en direct lu dans Proxmox (lecture seule) et Uptime Kuma (bonus).

**Architecture:** Un binaire axum sert des pages maud construites depuis le contenu TOML embarqué ; une tâche de fond interroge Proxmox et Uptime Kuma toutes les 60 s et garde un `Etat` en mémoire ; `/etat.json` expose uniquement des données publiables pour le rafraîchissement côté page.

**Tech Stack:** Rust (axum 0.8, maud 0.27, tokio, reqwest 0.12 rustls, rustls 0.23, sha2, serde, toml, include_dir), JS sans dépendance, image distroless.

**Spec:** `docs/superpowers/specs/2026-12-07-homelab-vitrine-design.md`

## Global Constraints

- Français partout ; termes techniques expliqués au moins une fois.
- Aucune IP, numéro de série, version exacte, port, nom d'hôte interne ni liste des services ouverts sur Internet dans les pages, `/etat.json`, le dépôt ou les journaux. Le jeton Proxmox n'est jamais journalisé.
- Style du portfolio (couleurs `#f9f6ee #1e252b #2447d8 #f28f70 #dcebe2 #e7ec7b #dfe7f7`, DM Sans / DM Mono / Space Grotesk), clair et sombre ; fichiers statiques versionnés `?v=<empreinte>` (comme regates).
- Proxmox : `PVE_URL` (obligatoire, hors dépôt), `PVE_NODE` (défaut `pve0`), `PVE_TOKEN` (`user@pve!nom=secret`), `PVE_FINGERPRINT` (SHA-256 hex, avec ou sans `:`). Absents → pas d'état en direct, site normal.
- Uptime Kuma : `KUMA_URL` (défaut `https://uptimekuma.arthurp.fr`), page `homelab`. Injoignable → section masquée.
- Interrogation des sources toutes les 60 s au plus, jamais par visite ; délai de 10 s par requête.
- Image construite sur le PC, port publié `8087`, `read_only`, `cap_drop: ALL`, dépôt public `arthur-pbty/homelab-vitrine`.
- Commits sans ligne Co-Authored-By (consigne d'Arthur).

## Review Focus

1. **Proxmox injoignable ou jeton refusé** (401, délai, certificat différent) : la page répond 200 avec tout le contenu écrit et « état en direct indisponible », `/etat.json` répond `{"disponible":false}`.
2. **Certificat qui ne correspond pas à l'empreinte** : la connexion est refusée (jamais de repli sur « accepter tout »).
3. **VMID dans Proxmox absent de `services.toml`** (nouveau conteneur) : compté dans les totaux, jamais nommé ; un service du TOML absent de Proxmox est affiché « pas encore installé », pas « éteint ».
4. **Fuite d'information** : aucune chaîne de type IP (`\d+\.\d+\.\d+\.\d+`), aucune adresse ni port du réseau local, numéro de série, `pveversion`/`kversion` dans le HTML, `/etat.json` ou `content/`.
5. **Uptime Kuma arrêté** (cas actuel, mode 16 Go) : aucune erreur visible, pas de chiffre de disponibilité inventé.

---

### Task 1: Squelette du serveur, assets et image Docker

**Files:**
- Create: `Cargo.toml`, `src/lib.rs`, `src/main.rs`, `src/assets.rs`, `assets/` (CSS, fonts copiés de `~/Documents/projects/regates/assets`), `Dockerfile`, `compose.yaml`, `.dockerignore`, `.gitignore`, `README.md`
- Test: `tests/server.rs`

**Interfaces:**
- Produces: `pub fn app(state: AppState) -> Router` ; `#[derive(Clone, Default)] pub struct AppState { pub site: Arc<RwLock<Option<Site>>>, pub etat: Arc<RwLock<Etat>> }` (Site/Etat : placeholders vides remplacés aux tâches 3 et 5) ; `assets::url(path) -> String`, `assets::empreinte(&[u8]) -> String` (repris de regates) ; constante `CSP` sans tuiles externes (`img-src 'self' data:`).

- [ ] **Step 1:** Écrire `tests/server.rs` : `GET /assets/css/site.css` → 200 `text/css; charset=utf-8` + `immutable` ; `GET /healthz` → 200 `ok` ; `GET /nexiste-pas` → 404 ; en-têtes `content-security-policy`, `x-content-type-options: nosniff`, `x-frame-options: DENY`, `referrer-policy` présents.
- [ ] **Step 2:** `cargo test --test server` → échec de compilation (crate vide).
- [ ] **Step 3:** Écrire le squelette (copie adaptée de regates : `assets.rs`, middleware `securite`, binaire `arthur-homelab`, `BIND_ADDR` défaut `127.0.0.1:8080`), Dockerfile distroless sans `/data`, `compose.yaml` port `8087:8080`, `env_file: { path: .env, required: false }`.
- [ ] **Step 4:** `cargo test --test server` → PASS.
- [ ] **Step 5:** Commit « Squelette du serveur ».

### Task 2: Contenu écrit et garde-fous anti-fuite

**Files:**
- Create: `src/contenu.rs`, `content/machines.toml`, `content/services.toml`, `content/sites.toml`, `content/coulisses.toml`
- Test: `tests/contenu.rs`

**Interfaces:**
- Produces: `Machine { nom, role, caracteristiques: Vec<String>, en_service: bool }`, `Service { vmid: u32, nom, usage, categorie: Categorie, kind: Kind /* Vm|Lxc */ }`, `Categorie { Reseau, Donnees, Medias, Outils, Domotique, Developpement }` avec `libelle()`, `SiteCode { nom, url, depot, techno, phrase }`, `Coulisse { titre, quoi, apport }`, `Contenu { machines, services, sites, coulisses }`, `pub fn contenu() -> anyhow::Result<Contenu>` (include_dir sur `content/`), `pub fn suspect(texte: &str) -> Option<String>` (renvoie le motif interdit trouvé).

- [ ] **Step 1:** Tests : `contenu()` charge ≥ 20 services et 7 sites ; VMID uniques ; `suspect("172.16.4.2")`, `suspect("203.0.113.7")`, `suspect("hote:9443")`, `suspect("CZC1509L9P")` (série : majuscules+chiffres ≥ 8 avec au moins 3 chiffres), `suspect("VE 9.3.1")` (version `\d+\.\d+\.\d+`) → `Some` ; `suspect("Open 5.70")`, `suspect("i7-10700")`, `suspect("RTX A2000")`, `suspect("16 Go")` → `None` ; aucun fichier de `content/` ne déclenche `suspect`.
- [ ] **Step 2:** `cargo test --test contenu` → échec (module absent).
- [ ] **Step 3:** Implémenter et rédiger le contenu depuis les notes du homelab (lecture des fiches `programme/*.md` et `machine/**/*.md`), uniquement des faits en place : les 20 invités Proxmox (VMID 100–103, 200–203, 300–310, 406 ; la VM workstation 204 n'existe pas dans Proxmox et n'est pas incluse), machines pve0, nas0, nas1 (temporaire), switch, box ; les 7 sites ; coulisses : OPNsense en VM, DNS récursif Unbound + filtrage Pi-hole, Caddy + certificat joker (DNS-01), VPN WireGuard, passthrough GPU (configuré), transcodage QuickSync, NAS en NFS, documentation de réinstallation complète, images Rust construites hors serveur.
- [ ] **Step 4:** `cargo test --test contenu` → PASS.
- [ ] **Step 5:** Commit « Contenu du homelab ».

### Task 3: Lecture de Proxmox (parse + client à empreinte)

**Files:**
- Create: `src/proxmox.rs`, `src/etat.rs`, `scripts/fixtures.sh`, `tests/fixtures/pve_status.json`, `tests/fixtures/pve_lxc.json`, `tests/fixtures/pve_qemu.json`
- Test: `tests/proxmox.rs`

**Interfaces:**
- Produces: `Invite { vmid: u32, allume: bool, depuis_s: u64, kind: Kind }`, `Noeud { cpu: f64 /* 0..1 */, ram_utilisee: u64, ram_totale: u64, coeurs: u32, depuis_s: u64 }`, `parse_status(&str) -> Result<Noeud>`, `parse_invites(&str, Kind) -> Result<Vec<Invite>>`, `struct Etat { disponible: bool, noeud: Option<Noeud>, invites: Vec<Invite>, kuma: Option<Kuma>, mis_a_jour: Option<DateTime<Utc>> }` (Default = indisponible), `pub fn client_epingle(fingerprint_hex: &str) -> Result<reqwest::Client>`, `pub async fn lire(client, url, node, token) -> Result<(Noeud, Vec<Invite>)>` (en-tête `Authorization: PVEAPIToken=<token>`).

- [ ] **Step 1:** `scripts/fixtures.sh` : `ssh root@pve0 pvesh get /nodes/pve0/{status,lxc,qemu} --output-format json`, enveloppé dans `{"data": …}`, ne gardant que `cpu, uptime, memory{total,used}, cpuinfo{cpus,cores}` pour status et `vmid, status, uptime, type` pour les invités (pas de nom, pas de version, pas de série). Lancer, committer les fixtures.
- [ ] **Step 2:** Tests : `parse_status` → `coeurs == 16`, `ram_totale > 15e9`, `0.0 <= cpu <= 1.0` ; `parse_invites(lxc)` → 18 invités, `parse_invites(qemu)` → 2 dont VMID 100 allumé ; invité arrêté → `allume == false`, `depuis_s == 0` ; JSON invalide → `Err`. Empreinte : avec `rcgen` (dev-dependency), serveur TLS local `tokio-rustls` (dev-dependency) sur un port éphémère avec un certificat auto-signé : `client_epingle(<bonne empreinte>)` → requête OK ; `client_epingle(<autre empreinte>)` → erreur ; `client_epingle("pas-hex")` → `Err`.
- [ ] **Step 3:** `cargo test --test proxmox` → échec.
- [ ] **Step 4:** Implémenter : vérificateur rustls `ServerCertVerifier` qui compare le SHA-256 du certificat final à l'empreinte (insensible à la casse et aux `:`), signatures vérifiées avec le fournisseur ring par défaut ; client reqwest `use_preconfigured_tls`, délai 10 s.
- [ ] **Step 5:** `cargo test --test proxmox` → PASS.
- [ ] **Step 6:** Commit « Lecture de Proxmox avec certificat épinglé ».

### Task 4: Uptime Kuma (bonus)

**Files:**
- Create: `src/kuma.rs`, `tests/fixtures/kuma_page.json`, `tests/fixtures/kuma_heartbeat.json`
- Test: `tests/kuma.rs`

**Interfaces:**
- Produces: `Kuma { sondes: Vec<Sonde> }`, `Sonde { nom: String, en_ligne: bool, dispo_24h: Option<f64> }`, `parse(page: &str, heartbeat: &str) -> Result<Kuma>`, `pub async fn lire(client, base) -> Result<Kuma>` (`/api/status-page/homelab` puis `/api/status-page/heartbeat/homelab`).

- [ ] **Step 1:** Fixtures au format Uptime Kuma 2 (`publicGroupList[].monitorList[]{id,name}` ; `heartbeatList{"<id>":[{status,time}]}` ; `uptimeList{"<id>_24": 0.998}`), écrites à la main (Kuma est arrêté) avec des noms de services existants. Ruling à noter si le format réel diffère quand Kuma sera rallumé.
- [ ] **Step 2:** Tests : sonde dont le dernier battement a `status == 1` → `en_ligne` ; `dispo_24h` lu depuis `<id>_24` ; sonde sans battement → `en_ligne == false`, `dispo_24h == None` ; JSON invalide → `Err`.
- [ ] **Step 3:** `cargo test --test kuma` → échec. **Step 4:** Implémenter. **Step 5:** PASS. **Step 6:** Commit « Lecture d'Uptime Kuma ».

### Task 5: Boucle de mise à jour et `/etat.json`

**Files:**
- Create: `src/collecte.rs` ; Modify: `src/lib.rs`, `src/main.rs`
- Test: `tests/etat.rs`

**Interfaces:**
- Consumes: `proxmox::lire`, `kuma::lire`, `Contenu`.
- Produces: `pub fn publiable(etat: &Etat, contenu: &Contenu) -> serde_json::Value` (`{disponible, cpu_pct, ram_pct, ram_go, depuis_jours, allumes, installes, services: {"<vmid>": {"allume": bool, "depuis_h": u64}}, mis_a_jour}` — uniquement les VMID présents dans `services.toml`) ; `pub async fn boucle(state: AppState, config: Config)` (toutes les 60 s ; échec Proxmox → `etat.disponible = false` en gardant le reste ; échec Kuma → `kuma = None`) ; route `GET /etat.json` (`Cache-Control: no-store`).

- [ ] **Step 1:** Tests : `Etat::default()` → `/etat.json` = `{"disponible":false}` (200) ; état construit depuis les fixtures → `installes == 20`, `allumes == 10`, VMID inconnu du contenu absent de `services` mais compté dans `installes` ; la sortie ne déclenche jamais `contenu::suspect` ; `Config::depuis_env` sans `PVE_TOKEN` → Proxmox désactivé.
- [ ] **Step 2:** → échec. **Step 3:** Implémenter ; `main.rs` lance `boucle` sauf si `COLLECTE=0`. **Step 4:** PASS. **Step 5:** Commit « État en direct ».

### Task 6: Pages

**Files:**
- Create: `src/pages/{mod.rs,composants.rs,accueil.rs,schema.rs}`, `src/site.rs`, `assets/js/direct.js` ; Modify: `assets/css/site.css`, `src/lib.rs`
- Test: `tests/pages.rs`

**Interfaces:**
- Consumes: `Contenu`, `Etat`, `publiable`.
- Produces: `pub fn accueil(contenu: &Contenu, etat: &Etat) -> String` rendu à chaque requête depuis la mémoire (pas de cache de page côté serveur, `Cache-Control: public, max-age=60`).

- [ ] **Step 1:** Tests (contenu réel + état des fixtures, et état par défaut) :
  - phrase d'accroche calculée contenant `20` (services installés) ; état en direct « 10 allumés sur 20 » ;
  - état indisponible → page 200 contenant « état en direct indisponible », sans « allumés sur » ;
  - service du contenu éteint dans Proxmox → libellé « en pause » + raison (RAM) ; service du contenu absent de Proxmox → « pas encore installé » ;
  - les 7 sites présents avec leur lien ; section Uptime Kuma absente quand `kuma == None` ;
  - le HTML complet ne déclenche pas `contenu::suspect` ; liens statiques versionnés `?v=`.
- [ ] **Step 2:** → échec. **Step 3:** Implémenter les sections de la spec (accroche, chiffres, « C'est quoi ? », schéma SVG serveur Internet → box → OPNsense → Pi-hole/Unbound + Caddy → services par catégorie, matériel, services avec pastille d'état, sites codés, coulisses) ; `direct.js` met à jour les pastilles et chiffres via `/etat.json` toutes les 60 s, sans rien casser si la requête échoue. **Step 4:** PASS + `cargo clippy --all-targets -- -D warnings`. **Step 5:** Vérification visuelle (navigateur intégré, clair/sombre, large/mobile) avec `COLLECTE=0` puis avec les fixtures. **Step 6:** Commit « Pages du site ».

### Task 7: Déploiement

- [ ] **Step 1:** Créer le dépôt public `arthur-pbty/homelab-vitrine` et pousser (relecture : aucune donnée sensible dans `git ls-files`).
- [ ] **Step 2:** Arthur crée dans Proxmox l'utilisateur `vitrine@pve`, le rôle **PVEAuditor** sur `/`, et un jeton `vitrine` sans séparation de privilèges réduite (`privsep=0`) ; Claude donne les commandes `pveum`, Arthur les lance et colle lui-même `PVE_TOKEN` dans `/opt/homelab-vitrine/.env` (droits 600). Claude remplit `PVE_FINGERPRINT` (empreinte de `/etc/pve/local/pveproxy-ssl.pem` ou `pve-ssl.pem`).
- [ ] **Step 3:** Construire l'image sur le PC, `docker save | docker load` dans le LXC 200, `git clone` dans `/opt/homelab-vitrine`, `docker compose up -d --no-build`.
- [ ] **Step 4:** Caddy `@homelab` → LXC docker port `8087` (copie `Caddyfile.bak-homelab`, validation, rechargement), Pi-hole `homelab.arthurp.fr` → Caddy.
- [ ] **Step 5:** Vérifier : `/etat.json` `disponible: true` dans le LXC, page complète via Caddy ; journaux sans jeton.
- [ ] **Step 6:** Proposer les notes (fiche `programme/homelab-vitrine.md`, docker, caddy, pihole, README, guide CNAME) ; rappeler à Arthur le CNAME OVH `homelab`.

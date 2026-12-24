# Homelab

[homelab.arthurp.fr](https://homelab.arthurp.fr) : le homelab d'Arthur Puechberty, en direct. Matériel, infrastructure, services et sites codés, avec l'état des machines lu dans Proxmox et la disponibilité des services lue dans Vigie.

## Fonctionnalités

- Chiffres clés, machines, services hébergés, sites codés et coulisses du homelab.
- État en direct (charge, mémoire, durée de fonctionnement) et disponibilité des services, rafraîchis en JavaScript.
- Rien de sensible n'est publié : ni adresse IP, ni version, ni numéro de série.
- Pages Mentions légales et Confidentialité, schéma de l'infrastructure, image de partage et sitemap.

## Langues

Le français est à la racine, l'anglais sous `/en/` (`/en/legal-notice`, `/en/privacy`). Le contenu de `content/*.toml` porte ses traductions dans des champs `_en` (un test vérifie qu'aucun texte n'en manque). Chaque page indique ses deux versions (`hreflang` fr, en et x-default), envoie l'en-tête `Content-Language` et propose un bouton FR/EN ; un bandeau suggère l'autre langue selon le navigateur, sans redirection, et sa fermeture est gardée dans le stockage local (`lang-hint-dismissed`).

## Organisation

- `content/` : le contenu éditable (`chiffres.toml`, `machines.toml`, `services.toml`, `sites.toml`, `coulisses.toml`), en français et en anglais. `content/pages/<slug>.toml` : la page de chaque service, avec ses images dans `assets/captures/`.
- `src/` : serveur Axum et gabarits Maud (`pages/`), lecture de Proxmox (jeton en lecture seule) et de Vigie, qui répond au format d'Uptime Kuma (`kuma.rs`), module `langue.rs`.
- `assets/` : CSS, JavaScript, polices et images de partage, embarqués dans le binaire.
- `tests/` : contenu, pages, serveur, lecture de Proxmox et de Kuma (avec fixtures).
- `docs/superpowers/` : conception et plans.

## Configuration

Variables d'environnement (fichier `.env`, jamais versionné) :

| Variable | Rôle |
| --- | --- |
| `PVE_URL`, `PVE_NODE` | adresse de l'API Proxmox et nom du nœud |
| `PVE_TOKEN` | jeton API Proxmox en lecture seule |
| `PVE_FINGERPRINT` | empreinte du certificat Proxmox |
| `KUMA_URL` | page de statut de Vigie, au format d'Uptime Kuma |
| `COLLECTE` | `0` pour ne pas interroger Proxmox ni Vigie (développement) |
| `BIND_ADDR` | adresse d'écoute |

## Développer

```bash
COLLECTE=0 BIND_ADDR=127.0.0.1:8087 cargo run   # http://127.0.0.1:8087
cargo test
```

## Déployer

```bash
docker compose up -d --build   # port 8087, conteneur en lecture seule
```

En production, l'image est construite sur le PC puis chargée dans le LXC Docker du homelab (`docker save | docker load`), derrière Caddy.

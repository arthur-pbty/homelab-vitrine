# homelab-vitrine

[homelab.arthurp.fr](https://homelab.arthurp.fr) : le homelab d'Arthur Puechberty (matériel, infrastructure, services,
sites codés), avec l'état en direct lu dans Proxmox (jeton en lecture seule) et Uptime Kuma.

Un binaire Rust (axum) ; contenu dans `content/`, rien de sensible (pas d'IP, de version ni de numéro de série).

```bash
docker compose up -d --build   # http://localhost:8087
```

Variables (fichier `.env`, hors dépôt) : `PVE_URL`, `PVE_NODE`, `PVE_TOKEN`, `PVE_FINGERPRINT`, `KUMA_URL`.

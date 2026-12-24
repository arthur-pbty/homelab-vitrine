# Une page par service : conception et plan

Validé par Arthur le 24 décembre 2026 : 26 pages, en français et en anglais, captures masquées. Captures relues et mise en ligne validées le même jour.

## Pourquoi
Montrer le homelab aux recruteurs, aux gens de l'informatique et aux proches : à quoi sert chaque service, comment il
marche, à quoi il ressemble.

## Ce qui est construit
- `/services/<slug>` et `/en/services/<slug>` pour 26 services (les 24 actuels, plus Forgejo et Proxmox Backup Server).
- Chaque carte de l'accueil mène à sa page.
- Plan d'une page : nom, phrase et état en direct ; à quoi ça sert ; comment ça marche (schéma du trajet) ; chez moi ;
  captures agrandissables ; lien vers le projet officiel ou le code ; service précédent et suivant.
- Les 11 sites gardent leur lien, sans nouvelle page.

## Règles
- Aucune adresse IP, version, port, nom d'appareil, photo, mail, contact, note ni mot de passe, dans le texte ou l'image.
- Seulement ce qui est vrai et vérifié dans les fiches ou sur le service.
- Services sans interface web : schéma ou extrait de terminal nettoyé.
- Rien n’est mis en ligne avant que les captures soient relues : la forge recopie sur GitHub, qui est public.

## Approches
- **Retenue** : un fichier de contenu par service, un seul gabarit. Cohérent, traductions vérifiées par les tests.
- Écartées : une page écrite à la main par service (26 gabarits à maintenir) ; génération depuis les fiches privées (risque de fuite).

## Tâches
1. `content/pages/<slug>.toml` et son type `PageService` ; `slug` dans `services.toml`.
2. Gabarit `src/pages/service.rs`, routes, 404, sitemap, `hreflang`, cartes cliquables.
3. Captures masquées dans `assets/captures/<slug>-<n>.webp`, relues une par une.
4. Textes des 26 services dans les deux langues.
5. Tests : 26 pages dans les deux langues, traductions complètes, anti-fuite sur tout le contenu, captures existantes avec
   texte de remplacement, slug inconnu en 404, sitemap complet. Contrôle visuel ordinateur et téléphone.

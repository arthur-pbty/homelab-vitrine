(() => {
  'use strict';
  // Bandeau qui propose l'autre langue quand celle du navigateur ne correspond pas à la page.
  // Jamais de redirection : on propose seulement. Le refus est gardé dans le stockage local.
  const hint = document.querySelector('[data-lang-hint]');
  if (hint) {
    const KEY = 'lang-hint-dismissed';
    let dismissed = false;
    try { dismissed = localStorage.getItem(KEY) === '1'; } catch (_) { /* stockage indisponible */ }
    const preferred = ((navigator.languages && navigator.languages[0]) || navigator.language || '').toLowerCase();
    const target = hint.dataset.langHint;
    const wants = target === 'fr' ? preferred.startsWith('fr') : preferred !== '' && !preferred.startsWith('fr');
    if (wants && !dismissed) {
      hint.hidden = false;
      hint.querySelector('button').addEventListener('click', () => {
        hint.hidden = true;
        try { localStorage.setItem(KEY, '1'); } catch (_) { /* stockage indisponible */ }
      });
    }
  }
})();
// Rafraîchit l'état en direct (pastilles et chiffres) toutes les 60 secondes via /etat.json.
// En cas d'erreur, la page garde simplement les dernières valeurs affichées.
(function () {
  'use strict';
  // Textes dans la langue de la page (anglais sous /en/).
  var EN = document.documentElement.lang === 'en';
  var t = function (fr, en) { return EN ? en : fr; };
  var pct = function (x) { return EN ? x.toFixed(1) + '%' : x.toFixed(1).replace('.', ',') + '\u00a0%'; };
  var duree = function (h) {
    if (h >= 48) return Math.floor(h / 24) + t('\u00a0jours', '\u00a0days');
    if (h >= 24) return t('1\u00a0jour', '1\u00a0day');
    if (h >= 2) return h + t('\u00a0heures', '\u00a0hours');
    if (h >= 1) return t('1\u00a0heure', '1\u00a0hour');
    return t("moins d'une heure", 'less than an hour');
  };
  function pastille(el, classe, texte) {
    el.className = 'pastille ' + classe;
    el.textContent = texte;
  }
  function appliquer(e) {
    var resume = document.querySelector('[data-direct="resume"]');
    if (!e.disponible) return; // on garde l'affichage du serveur
    document.querySelectorAll('[data-vmid]').forEach(function (el) {
      var s = e.services[el.getAttribute('data-vmid')];
      if (!s) pastille(el, 'absent', t('pas encore installé', 'not installed yet'));
      else if (s.allume) pastille(el, 'allume', t('allumé depuis ', 'up for ') + duree(s.depuis_h));
      else pastille(el, 'pause', t('en pause', 'paused'));
    });
    var a = document.querySelector('[data-direct="allumes"]');
    if (a) a.textContent = e.allumes;
    if (resume) {
      resume.textContent = '';
      var p = document.createElement('span');
      p.className = 'pastille allume';
      p.textContent = t('en direct', 'live');
      var b = document.createElement('b');
      b.textContent = e.allumes + t(' allumés sur ', ' running out of ') + e.installes;
      resume.append(p, ' ', b, t('\u00a0· serveur allumé depuis ', '\u00a0· server up for ') + duree(e.depuis_jours * 24) +
        t('\u00a0· processeur à ', '\u00a0· processor at ') + (e.cpu_pct < 1 ? t('moins de 1\u00a0%', 'less than 1%') : pct(e.cpu_pct)) + t('\u00a0· mémoire à ', '\u00a0· memory at ') + pct(e.ram_pct));
    }
  }
  function rafraichir() {
    fetch('/etat.json', { cache: 'no-store' })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (e) { if (e) appliquer(e); })
      .catch(function () {});
  }
  setInterval(rafraichir, 60000);
})();
// Pages des services : une capture s'agrandit d'un clic. Sans JavaScript, le lien ouvre l'image.
(function () {
  'use strict';
  var liens = document.querySelectorAll('[data-agrandir]');
  if (!liens.length || typeof HTMLDialogElement === 'undefined') return;
  var boite = document.createElement('dialog');
  boite.className = 'visionneuse';
  var fermer = document.createElement('button');
  fermer.type = 'button';
  fermer.textContent = '×';
  fermer.setAttribute('aria-label', document.documentElement.lang === 'en' ? 'Close' : 'Fermer');
  var image = document.createElement('img');
  boite.append(image, fermer);
  document.body.append(boite);
  boite.addEventListener('click', function () { boite.close(); });
  liens.forEach(function (a) {
    a.addEventListener('click', function (e) {
      if (e.ctrlKey || e.metaKey || e.shiftKey) return;
      e.preventDefault();
      image.src = a.href;
      image.alt = a.querySelector('img').alt;
      boite.showModal();
    });
  });
})();

// Rafraîchit l'état en direct (pastilles et chiffres) toutes les 60 secondes via /etat.json.
// En cas d'erreur, la page garde simplement les dernières valeurs affichées.
(function () {
  'use strict';
  var pct = function (x) { return x.toFixed(1).replace('.', ',') + ' %'; };
  var duree = function (h) {
    if (h >= 48) return Math.floor(h / 24) + ' jours';
    if (h >= 24) return '1 jour';
    if (h >= 2) return h + ' heures';
    if (h >= 1) return '1 heure';
    return "moins d'une heure";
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
      if (!s) pastille(el, 'absent', 'pas encore installé');
      else if (s.allume) pastille(el, 'allume', 'allumé depuis ' + duree(s.depuis_h));
      else pastille(el, 'pause', 'en pause');
    });
    var a = document.querySelector('[data-direct="allumes"]');
    if (a) a.textContent = e.allumes;
    if (resume) {
      resume.textContent = '';
      var p = document.createElement('span');
      p.className = 'pastille allume';
      p.textContent = 'en direct';
      var b = document.createElement('b');
      b.textContent = e.allumes + ' allumés sur ' + e.installes;
      resume.append(p, ' ', b, ' · serveur allumé depuis ' + duree(e.depuis_jours * 24) +
        ' · processeur à ' + (e.cpu_pct < 1 ? 'moins de 1 %' : pct(e.cpu_pct)) + ' · mémoire à ' + pct(e.ram_pct));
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

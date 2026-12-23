//! Langue d'une page : français à la racine, anglais sous /en/.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Langue {
    Fr,
    En,
}

impl Langue {
    /// Choisit le texte dans la langue de la page.
    pub fn t<'a>(self, fr: &'a str, en: &'a str) -> &'a str {
        match self {
            Langue::Fr => fr,
            Langue::En => en,
        }
    }

    /// Texte du contenu : la traduction anglaise si elle existe, sinon le français.
    pub fn champ<'a>(self, fr: &'a str, en: &'a Option<String>) -> &'a str {
        match (self, en) {
            (Langue::En, Some(en)) => en,
            _ => fr,
        }
    }

    /// Préfixe des adresses : "" ou "/en".
    pub fn prefixe(self) -> &'static str {
        self.t("", "/en")
    }

    pub fn code(self) -> &'static str {
        self.t("fr", "en")
    }

    /// Adresse d'un de mes sites (« https://x.arthurp.fr ») dans la langue de la page.
    pub fn site(self, url: &str) -> String {
        match self {
            Langue::Fr => url.to_string(),
            Langue::En => format!("{}/en/", url.trim_end_matches('/')),
        }
    }
}

/// Espace insécable avant « ? ! ; : » % € · » et après « « », pour qu'une ligne ne commence jamais par un signe seul.
/// Vaut pour les deux langues : les pages anglaises citent aussi des textes français.
/// Seul le texte change : les balises, les scripts et le code restent tels quels.
pub fn insecables(html: &str) -> String {
    let mut sortie = String::with_capacity(html.len() + html.len() / 50);
    let mut reste = html;
    while let Some(i) = reste.find('<') {
        texte_insecable(&reste[..i], &mut sortie);
        reste = &reste[i..];
        let bloc = ["script", "style", "pre", "code", "textarea"]
            .into_iter()
            .find(|b| reste[1..].strip_prefix(b).is_some_and(|r| r.starts_with([' ', '>'])));
        // Un bloc de script ou de code est copié jusqu'à sa balise de fin, une balise ordinaire jusqu'à son « > ».
        let fin = bloc.and_then(|b| reste.find(&format!("</{b}>"))).or_else(|| reste.find('>').map(|f| f + 1)).unwrap_or(reste.len());
        sortie.push_str(&reste[..fin]);
        reste = &reste[fin..];
    }
    texte_insecable(reste, &mut sortie);
    sortie
}

fn texte_insecable(texte: &str, sortie: &mut String) {
    let mut lettres = texte.chars().peekable();
    let mut avant = ' ';
    while let Some(c) = lettres.next() {
        let colle = c == ' ' && (avant == '«' || lettres.peek().is_some_and(|s| "?!;:»%€·".contains(*s)));
        sortie.push(if colle { '\u{a0}' } else { c });
        avant = c;
    }
}

#[cfg(test)]
mod tests_typographie {
    use super::insecables;

    #[test]
    fn espace_insecable_avant_les_signes_doubles() {
        let i = "\u{a0}";
        assert_eq!(insecables("<p>On en parle ? Oui ! 15 % : « ici »</p>"), format!("<p>On en parle{i}? Oui{i}! 15{i}%{i}: «{i}ici{i}»</p>"));
        assert_eq!(insecables("<p>Voile · Rust · Linux</p>"), format!("<p>Voile{i}· Rust{i}· Linux</p>"));
    }

    #[test]
    fn balises_scripts_et_code_intacts() {
        for html in [r#"<a title="Quoi ?" href="/x">a</a>"#, "<script>a ? b : c</script>", "<pre>a ? b</pre>", "<p><code>x : y</code></p>", "<style>a :hover{}</style>", "a < b"] {
            assert_eq!(insecables(html), html);
        }
        assert_eq!(insecables("<codes>a ?</codes>"), "<codes>a\u{a0}?</codes>");
        assert_eq!(insecables(r#"<script async src="/a.js"></script><p>Mesure : rien</p>"#), "<script async src=\"/a.js\"></script><p>Mesure\u{a0}: rien</p>");
    }
}

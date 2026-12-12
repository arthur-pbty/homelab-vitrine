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

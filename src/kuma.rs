//! Uptime Kuma (bonus) : état des sondes de la page de statut publique.

#[derive(Clone, Debug, PartialEq)]
pub struct Sonde {
    pub nom: String,
    pub en_ligne: bool,
    pub dispo_24h: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kuma {
    pub sondes: Vec<Sonde>,
}

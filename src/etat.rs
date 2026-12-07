//! État en direct gardé en mémoire, mis à jour par la tâche de fond.

use crate::kuma::Kuma;
use crate::proxmox::{Invite, Noeud};
use chrono::{DateTime, Utc};

#[derive(Clone, Debug, Default)]
pub struct Etat {
    /// Vrai quand la dernière lecture de Proxmox a réussi.
    pub disponible: bool,
    pub noeud: Option<Noeud>,
    pub invites: Vec<Invite>,
    pub kuma: Option<Kuma>,
    pub mis_a_jour: Option<DateTime<Utc>>,
}

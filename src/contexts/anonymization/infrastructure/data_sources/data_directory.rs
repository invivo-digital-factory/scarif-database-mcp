use std::path::{Path, PathBuf};

use crate::common::AppConfig;
use crate::contexts::anonymization::domain::services::pseudonymizer::Pseudonymizer;
use crate::contexts::anonymization::domain::types::GeneratorConfig;
use crate::contexts::anonymization::infrastructure::errors::DataDirectoryError;

pub use jaqen::infrastructure::data_sources::data_directory::{SECRET_FILE, STORE_FILE};

const PURGE_REMEDY: &str = "run `scarif-database-mcp mapping purge` to start a new mapping";

const DIRECTORY_NAME: &str = "scarif-database-mcp";
const LEGACY_DIRECTORY_NAME: &str = "pg-pseudo-mcp";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDirectory {
    pub path: PathBuf,
    pub preferred: PathBuf,
    pub legacy: bool,
    pub conflict: bool,
}

pub fn data_dir(config: &AppConfig) -> Result<PathBuf, DataDirectoryError> {
    resolve_data_dir(config).map(|directory| directory.path)
}

pub fn resolve_data_dir(config: &AppConfig) -> Result<DataDirectory, DataDirectoryError> {
    if let Some(dir) = &config.data_dir {
        return Ok(DataDirectory {
            path: dir.clone(),
            preferred: dir.clone(),
            legacy: false,
            conflict: false,
        });
    }
    let root = config
        .data_home
        .as_ref()
        .ok_or(DataDirectoryError::NoDataDir)?;
    Ok(keep_existing_legacy(
        root.join(DIRECTORY_NAME),
        root.join(LEGACY_DIRECTORY_NAME),
    ))
}

pub fn keep_existing_legacy(preferred: PathBuf, legacy: PathBuf) -> DataDirectory {
    let preferred_exists = preferred.exists();
    if legacy.exists() && (!preferred_exists || legacy.join(SECRET_FILE).exists()) {
        return DataDirectory {
            path: legacy,
            preferred,
            legacy: true,
            conflict: preferred_exists,
        };
    }
    DataDirectory {
        path: preferred.clone(),
        preferred,
        legacy: false,
        conflict: false,
    }
}

pub fn open_pseudonymizer(
    data_dir: &Path,
    config: GeneratorConfig,
) -> Result<Pseudonymizer, DataDirectoryError> {
    jaqen::composition::pseudonymize::open_pseudonymizer(data_dir, config)
        .map_err(|error| DataDirectoryError::Open(error.with_remedy(PURGE_REMEDY)))
}

#[cfg(test)]
mod unit {
    use super::*;
    use crate::contexts::anonymization::domain::types::{GeneratorConfig, Kind};

    #[test]
    fn le_nouveau_dossier_est_utilise_quand_il_existe_meme_si_l_ancien_existe() {
        let root = tempfile::tempdir().unwrap();
        let preferred = root.path().join("scarif-database-mcp");
        let legacy = root.path().join("pg-pseudo-mcp");
        std::fs::create_dir(&preferred).unwrap();
        std::fs::create_dir(&legacy).unwrap();
        let resolved = keep_existing_legacy(preferred.clone(), legacy);
        assert_eq!(resolved.path, preferred);
        assert!(!resolved.legacy);
    }

    #[test]
    fn le_dossier_par_defaut_est_le_nouveau_quand_aucun_n_existe() {
        let root = tempfile::tempdir().unwrap();
        let preferred = root.path().join("scarif-database-mcp");
        let resolved = keep_existing_legacy(preferred.clone(), root.path().join("pg-pseudo-mcp"));
        assert_eq!(resolved.path, preferred);
        assert!(!resolved.legacy);
    }

    #[test]
    fn l_ancien_dossier_est_conserve_sans_rien_creer_ni_deplacer() {
        let root = tempfile::tempdir().unwrap();
        let preferred = root.path().join("scarif-database-mcp");
        let legacy = root.path().join("pg-pseudo-mcp");
        std::fs::create_dir(&legacy).unwrap();
        let resolved = keep_existing_legacy(preferred.clone(), legacy.clone());
        assert_eq!(resolved.path, legacy);
        assert_eq!(resolved.preferred, preferred);
        assert!(resolved.legacy);
        assert!(!preferred.exists());
    }

    #[test]
    fn un_pseudonyme_connu_reste_identique_en_reutilisant_l_ancien_dossier() {
        let root = tempfile::tempdir().unwrap();
        let preferred = root.path().join("scarif-database-mcp");
        let legacy = root.path().join("pg-pseudo-mcp");
        let first = open_pseudonymizer(&legacy, GeneratorConfig::default()).unwrap();
        let known = first.pseudonymize(Kind::Email, "alice@example.org").text;
        drop(first);
        let resolved = keep_existing_legacy(preferred.clone(), legacy);
        let again = open_pseudonymizer(&resolved.path, GeneratorConfig::default()).unwrap();
        assert_eq!(
            again.pseudonymize(Kind::Email, "alice@example.org").text,
            known
        );
        assert!(!preferred.exists());
    }

    fn known_pseudonym(dir: &Path) -> String {
        open_pseudonymizer(dir, GeneratorConfig::default())
            .unwrap()
            .pseudonymize(Kind::Email, "alice@example.org")
            .text
    }

    #[test]
    fn un_nouveau_dossier_cree_par_erreur_avec_son_propre_secret_ne_remplace_pas_l_ancien() {
        let root = tempfile::tempdir().unwrap();
        let preferred = root.path().join("scarif-database-mcp");
        let legacy = root.path().join("pg-pseudo-mcp");
        let known = known_pseudonym(&legacy);
        let accidental = known_pseudonym(&preferred);
        assert_ne!(accidental, known);
        let resolved = keep_existing_legacy(preferred.clone(), legacy.clone());
        assert_eq!(resolved.path, legacy);
        assert!(resolved.legacy && resolved.conflict);
        assert_eq!(known_pseudonym(&resolved.path), known);
    }

    #[test]
    fn un_nouveau_dossier_vide_ne_remplace_pas_l_ancien_qui_porte_le_secret() {
        let root = tempfile::tempdir().unwrap();
        let preferred = root.path().join("scarif-database-mcp");
        let legacy = root.path().join("pg-pseudo-mcp");
        let known = known_pseudonym(&legacy);
        std::fs::create_dir(&preferred).unwrap();
        let resolved = keep_existing_legacy(preferred.clone(), legacy.clone());
        assert_eq!(resolved.path, legacy);
        assert!(resolved.legacy && resolved.conflict);
        assert_eq!(known_pseudonym(&resolved.path), known);
        assert!(!preferred.join(SECRET_FILE).exists());
    }

    #[test]
    fn le_nouveau_dossier_seul_est_utilise() {
        let root = tempfile::tempdir().unwrap();
        let preferred = root.path().join("scarif-database-mcp");
        let known = known_pseudonym(&preferred);
        let resolved = keep_existing_legacy(preferred.clone(), root.path().join("pg-pseudo-mcp"));
        assert_eq!(resolved.path, preferred);
        assert!(!resolved.legacy && !resolved.conflict);
        assert_eq!(known_pseudonym(&resolved.path), known);
    }

    #[test]
    fn un_dossier_explicite_l_emporte_meme_quand_les_deux_dossiers_portent_un_secret() {
        let root = tempfile::tempdir().unwrap();
        known_pseudonym(&root.path().join("scarif-database-mcp"));
        known_pseudonym(&root.path().join("pg-pseudo-mcp"));
        let explicit = root.path().join("explicit");
        let config = AppConfig {
            data_dir: Some(explicit.clone()),
            data_home: Some(root.path().to_path_buf()),
            ..AppConfig::default()
        };
        let resolved = resolve_data_dir(&config).unwrap();
        assert_eq!(resolved.path, explicit);
        assert!(!resolved.legacy);
    }

    #[test]
    fn sans_dossier_explicite_ni_racine_de_donnees_aucun_dossier_n_est_resolu() {
        assert!(matches!(
            resolve_data_dir(&AppConfig::default()),
            Err(DataDirectoryError::NoDataDir)
        ));
    }

    #[test]
    fn la_racine_des_donnees_mene_au_meme_dossier_que_la_resolution_par_projet() {
        let base = directories::BaseDirs::new().unwrap();
        for name in [DIRECTORY_NAME, LEGACY_DIRECTORY_NAME] {
            let project = directories::ProjectDirs::from("", "", name).unwrap();
            assert_eq!(base.data_dir().join(name), project.data_dir());
        }
    }

    #[test]
    fn un_dossier_explicite_n_est_jamais_remplace() {
        let config = AppConfig {
            data_dir: Some(PathBuf::from("/explicit")),
            ..AppConfig::default()
        };
        let resolved = resolve_data_dir(&config).unwrap();
        assert_eq!(resolved.path, PathBuf::from("/explicit"));
        assert!(!resolved.legacy);
    }
}

pub mod stubs;

pub mod config {
    use std::str::FromStr;

    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ApauConfig;

    impl ApauConfig {
        pub fn new() -> ApauConfig {
            ApauConfig
        }
    }

    impl Default for ApauConfig {
        fn default() -> Self {
            Self::new()
        }
    }
}

pub mod fs {
    use std::path::PathBuf;

    use directories::ProjectDirs;

    use crate::stubs::APP_ID;

    fn get_project_dir() -> Option<ProjectDirs> {
        let app_id = APP_ID.split('.').collect::<Vec<&str>>();
        if let Some(proj_dirs) = ProjectDirs::from(app_id[0], app_id[1], app_id[2]) {
            return Some(proj_dirs);
        }
        None
    }

    pub(crate) fn load_user_config_path() -> Option<PathBuf> {
        match get_project_dir() {
            Some(proj_dirs) => {
                let config_file = proj_dirs.config_dir().join("config.toml");
                if !config_file.exists() {
                    return None;
                }
                Some(config_file)
            }
            None => None,
        }
    }

    pub(crate) fn string_to_config(config_string: &str) -> super::config::ApauConfig {
        toml::from_str(config_string).expect("Bad config file, can't parse.")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn should_load_config_from_xdg_path() {
            let path = load_user_config_path();
            println!("WIP: {:?}", path);
            assert!(path.is_some());
        }
    }
}

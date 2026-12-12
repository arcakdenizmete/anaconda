use std::{collections::HashSet, fs, path::{Path, PathBuf}};

#[derive(Default)]
pub struct ModuleLoader {
    loaded: HashSet<PathBuf>,
}

impl ModuleLoader {
    pub fn load(&mut self, name: &str, roots: &[PathBuf]) -> Result<(PathBuf, String), String> {
        if name.is_empty() || name.contains("..") || name.starts_with('/') {
            return Err(format!("Invalid module path: {name}"));
        }

        for root in roots {
            for extension in ["ana", "anac"] {
                let path = root.join(format!("{name}.{extension}"));
                if path.is_file() {
                    let canonical = path.canonicalize().map_err(|e| e.to_string())?;
                    if !self.loaded.insert(canonical.clone()) {
                        return Err(format!("Circular or duplicate module import: {name}"));
                    }
                    let source = fs::read_to_string(&canonical).map_err(|e| e.to_string())?;
                    return Ok((canonical, source));
                }
            }
        }

        Err(format!("Module not found: {name}"))
    }

    pub fn roots_for(input: &Path) -> Vec<PathBuf> {
        let mut roots = vec![PathBuf::from(".")];
        if let Some(parent) = input.parent() {
            roots.insert(0, parent.to_path_buf());
        }
        roots
    }
}

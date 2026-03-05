use egui_commonmark::CommonMarkCache;
use std::path::PathBuf;
use walkdir::WalkDir;

pub struct App {
    pub content: String,
    pub file_path: Option<PathBuf>,
    pub dirty: bool,
    pub show_preview: bool,
    pub cache: CommonMarkCache,
    pub vault_path: Option<PathBuf>,
    pub vault_files: Vec<PathBuf>, // sorted list of .md files in vault
}

impl Default for App {
    fn default() -> Self {
        Self {
            content: String::new(),
            file_path: None,
            dirty: false,
            show_preview: true,
            cache: CommonMarkCache::default(),
            vault_path: None,
            vault_files: Vec::new(),
        }
    }
}

impl App {
    // ── Vault ─────────────────────────────────────────────────────────────────

    pub fn open_vault(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            self.vault_path = Some(path);
            self.refresh_vault_files();
        }
    }

    /// Walk the vault directory and collect all .md files, sorted by path.
    pub fn refresh_vault_files(&mut self) {
        let Some(vault) = &self.vault_path else {
            return;
        };

        self.vault_files = WalkDir::new(vault)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_type().is_file()
                    && e.path().extension().and_then(|s| s.to_str()) == Some("md")
            })
            .map(|e| e.path().to_path_buf())
            .collect();

        self.vault_files.sort();
    }

    // ── File I/O ───────────────────────────────────────────────────────────────

    pub fn open_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md", "txt"])
            .pick_file()
        {
            self.load_file(path);
        }
    }

    /// Load a file by path directly — used by both the dialog and the file tree.
    pub fn load_file(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                self.content = text;
                self.file_path = Some(path);
                self.dirty = false;
                self.cache = CommonMarkCache::default();
            }
            Err(e) => eprintln!("Failed to open file: {e}"),
        }
    }

    pub fn save_file(&mut self) {
        if let Some(path) = &self.file_path {
            match std::fs::write(path, &self.content) {
                Ok(_) => self.dirty = false,
                Err(e) => eprintln!("Failed to save file: {e}"),
            }
        } else {
            self.save_file_as();
        }
    }

    pub fn save_file_as(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md"])
            .set_file_name("untitled.md")
            .save_file()
        {
            self.file_path = Some(path);
            self.save_file();
        }
    }

    // ── Helpers ────────────────────────────────────────────────────────────────

    pub fn title(&self) -> String {
        let name = self
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled");

        if self.dirty {
            format!("● {name} — Ferrite")
        } else {
            format!("{name} — Ferrite")
        }
    }
}